use once_cell::sync::Lazy;
use std::sync::Mutex;
use windows::core::{s, PCSTR};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_UNKNOWN, D3D_DRIVER_TYPE_WARP,
    D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use crate::rig::{Prim, RigFrame, Uniforms};

const SHADER_SRC: &str = include_str!("cat.hlsl");

pub struct Surface {
    pub w: i32,
    pub h: i32,
    pub dc: HDC,
    pub bits: *mut u8,
    dib: HBITMAP,
    old: HGDIOBJ,
}

unsafe impl Send for Surface {}

impl Surface {
    pub fn new(w: i32, h: i32) -> Self {
        unsafe {
            let dc = CreateCompatibleDC(HDC::default());
            let mut bi = BITMAPINFO::default();
            bi.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            };
            let mut ptr = std::ptr::null_mut();
            let dib = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut ptr, None, 0).expect("CreateDIBSection failed");
            let old = SelectObject(dc, dib);
            Self { w, h, dc, bits: ptr as *mut u8, dib, old }
        }
    }
    pub fn clear(&mut self) {
        unsafe { std::ptr::write_bytes(self.bits, 0, (self.w * self.h * 4) as usize); }
    }
    pub fn pixels(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.bits, (self.w * self.h * 4) as usize) }
    }
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            let _ = GdiFlush();
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.dib);
            let _ = DeleteDC(self.dc);
        }
    }
}

struct Target {
    w: i32,
    h: i32,
    tex: ID3D11Texture2D,
    rtv: ID3D11RenderTargetView,
    staging: ID3D11Texture2D,
    used: u64,
}

pub struct Renderer {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    cb_u: ID3D11Buffer,
    cb_p: ID3D11Buffer,
    targets: Vec<Target>,
    clock: u64,
}

unsafe impl Send for Renderer {}

pub static RENDERER: Lazy<Mutex<Renderer>> = Lazy::new(|| Mutex::new(Renderer::new()));

unsafe fn pick_best_gpu() -> Option<IDXGIAdapter1> {
    let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
    let mut best: Option<IDXGIAdapter1> = None;
    let mut best_score: u64 = 0;

    let mut i = 0;
    while let Ok(adapter) = factory.EnumAdapters1(i) {
        i += 1;
        let Ok(desc) = adapter.GetDesc1() else { continue; };
        if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
            continue;
        }
        let name = String::from_utf16_lossy(&desc.Description);
        let vram = desc.DedicatedVideoMemory as u64;
        let bonus = if desc.VendorId == 0x10DE || name.contains("P106") || name.contains("NVIDIA") {
            100_000_000_000
        } else {
            0
        };
        let score = vram + bonus;
        if score > best_score {
            best_score = score;
            best = Some(adapter);
        }
    }
    best
}

impl Renderer {
    pub fn new() -> Self {
        unsafe {
            let mut dev = None;
            let mut ctx = None;
            let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;

            let mut created = false;
            if let Some(adapter) = pick_best_gpu() {
                if D3D11CreateDevice(
                    &adapter,
                    D3D_DRIVER_TYPE_UNKNOWN,
                    HMODULE::default(),
                    flags,
                    None,
                    D3D11_SDK_VERSION,
                    Some(&mut dev),
                    None,
                    Some(&mut ctx),
                )
                .is_ok()
                {
                    created = true;
                }
            }

            if !created {
                if D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), flags, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).is_err() {
                    D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, HMODULE::default(), flags, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).expect("D3D11CreateDevice failed");
                }
            }

            let dev = dev.unwrap();
            let ctx = ctx.unwrap();

            let vs_blob = Self::compile(s!("vs"), s!("vs_4_0"));
            let ps_blob = Self::compile(s!("fs"), s!("ps_4_0"));

            let mut vs = None;
            let vs_slice = std::slice::from_raw_parts(vs_blob.GetBufferPointer() as *const u8, vs_blob.GetBufferSize());
            dev.CreateVertexShader(vs_slice, None, Some(&mut vs)).unwrap();

            let mut ps = None;
            let ps_slice = std::slice::from_raw_parts(ps_blob.GetBufferPointer() as *const u8, ps_blob.GetBufferSize());
            dev.CreatePixelShader(ps_slice, None, Some(&mut ps)).unwrap();

            let cb_u = Self::make_buffer(&dev, std::mem::size_of::<Uniforms>());
            let cb_p = Self::make_buffer(&dev, std::mem::size_of::<Prim>() * 100);

            Self { dev, ctx, vs: vs.unwrap(), ps: ps.unwrap(), cb_u, cb_p, targets: Vec::new(), clock: 0 }
        }
    }

    unsafe fn compile(entry: PCSTR, target: PCSTR) -> windows::Win32::Graphics::Direct3D::ID3DBlob {
        let mut blob = None;
        let mut err = None;
        let res = D3DCompile(
            SHADER_SRC.as_ptr() as *const _, SHADER_SRC.len(), s!("cat.hlsl"),
            None, None, entry, target, 1 << 15, 0, &mut blob, Some(&mut err),
        );
        if res.is_err() {
            if let Some(e) = err {
                let msg = std::ffi::CStr::from_ptr(e.GetBufferPointer() as *const i8).to_string_lossy();
                panic!("HLSL compile error: {msg}");
            }
            panic!("HLSL compile failed");
        }
        blob.unwrap()
    }

    unsafe fn make_buffer(dev: &ID3D11Device, size: usize) -> ID3D11Buffer {
        let desc = D3D11_BUFFER_DESC {
            ByteWidth: ((size + 15) / 16 * 16) as u32,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            ..Default::default()
        };
        let mut buf = None;
        dev.CreateBuffer(&desc, None, Some(&mut buf)).unwrap();
        buf.unwrap()
    }

    fn target_for(&mut self, w: i32, h: i32) -> usize {
        if let Some(idx) = self.targets.iter().position(|t| t.w == w && t.h == h) {
            self.clock += 1;
            self.targets[idx].used = self.clock;
            return idx;
        }
        if self.targets.len() >= 6 {
            self.targets.sort_by_key(|t| t.used);
            self.targets.remove(0);
        }
        unsafe {
            let mut desc = D3D11_TEXTURE2D_DESC {
                Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                ..Default::default()
            };
            let mut tex = None;
            self.dev.CreateTexture2D(&desc, None, Some(&mut tex)).unwrap();
            let tex = tex.unwrap();

            desc.Usage = D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            let mut staging = None;
            self.dev.CreateTexture2D(&desc, None, Some(&mut staging)).unwrap();

            let mut rtv = None;
            self.dev.CreateRenderTargetView(&tex, None, Some(&mut rtv)).unwrap();

            self.clock += 1;
            self.targets.push(Target { w, h, tex, rtv: rtv.unwrap(), staging: staging.unwrap(), used: self.clock });
            self.targets.len() - 1
        }
    }

    pub fn draw(&mut self, f: &RigFrame, to: &mut Surface, scale: f32, ox: f32, oy: f32) {
        let mut u = f.u;
        let n = f.prims.len().min(100);
        u.view.x = scale;
        u.view.y = to.h as f32;
        u.view.z = n as f32;
        u.head_c.x -= ox;
        u.head_c.y -= oy;

        let mut pr = [Prim::default(); 100];
        for (i, q) in f.prims.iter().take(n).enumerate() {
            let mut p = *q;
            p.a.x -= ox; p.a.y -= oy; p.b.x -= ox; p.b.y -= oy;
            p.sh.x -= ox; p.sh.y -= oy; p.sh.z -= ox; p.sh.w -= oy;
            pr[i] = p;
        }

        let idx = self.target_for(to.w, to.h);
        let t = &self.targets[idx];

        unsafe {
            self.ctx.UpdateSubresource(&self.cb_u, 0, None, &u as *const _ as *const _, 0, 0);
            self.ctx.UpdateSubresource(&self.cb_p, 0, None, pr.as_ptr() as *const _, 0, 0);

            let rtv = Some(t.rtv.clone());
            self.ctx.OMSetRenderTargets(Some(&[rtv]), None);

            let vp = D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: to.w as f32, Height: to.h as f32, MinDepth: 0.0, MaxDepth: 1.0 };
            self.ctx.RSSetViewports(Some(&[vp]));
            self.ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            self.ctx.VSSetShader(&self.vs, None);
            self.ctx.PSSetShader(&self.ps, None);
            let cbs = [Some(self.cb_u.clone()), Some(self.cb_p.clone())];
            self.ctx.PSSetConstantBuffers(0, Some(&cbs));
            self.ctx.Draw(3, 0);

            self.ctx.CopyResource(&t.staging, &t.tex);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            if self.ctx.Map(&t.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).is_ok() {
                let row_bytes = (to.w * 4) as usize;
                for y in 0..to.h as usize {
                    let src = (mapped.pData as *const u8).add(y * mapped.RowPitch as usize);
                    let dst = to.bits.add(y * row_bytes);
                    std::ptr::copy_nonoverlapping(src, dst, row_bytes);
                }
                self.ctx.Unmap(&t.staging, 0);
            }
        }
    }
}
