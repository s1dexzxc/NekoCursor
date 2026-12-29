use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Media::timeBeginPeriod;
use windows::Win32::UI::WindowsAndMessaging::*;
use crate::effects::{paint_paw_print, paint_yarn_ball, render_live};
use crate::follower::{Follower, MouseSample, P2};
use crate::maths::{cos, hypot64, random, sin};
use crate::model::AppModel;
use crate::native::{
    cursor_busy, cursor_pos, fullscreen_game, in_menu, key_down, last_input_time, mouse_swapped,
    replace_pointer, restore_pointer, scale_at, work_area, LayeredWindow, VolumeReader,
};
use crate::poses::Act;
use crate::rig::Rig;

static HOOK_EVENTS: AtomicI32 = AtomicI32::new(0);
static HOOK_SCROLL: AtomicI32 = AtomicI32::new(0);

static YARN_GRAB: AtomicBool = AtomicBool::new(false);
static YARN_GONE: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn mouse_wheel_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam.0 as u32;
        if msg == WM_MOUSEMOVE {
            return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
        }
        HOOK_EVENTS.fetch_add(1, Ordering::Relaxed);
        if msg == WM_MOUSEWHEEL || msg == WM_MOUSEHWHEEL {
            let info = *(lparam.0 as *const MSLLHOOKSTRUCT);
            let delta = (info.mouseData >> 16) as i16;
            HOOK_SCROLL.fetch_add(delta as i32, Ordering::Relaxed);
        }
    }
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

unsafe extern "system" fn neko_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn yarn_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_LBUTTONDOWN { YARN_GRAB.store(true, Ordering::Relaxed); }
    else if msg == WM_RBUTTONDOWN { YARN_GONE.store(true, Ordering::Relaxed); return LRESULT(0); }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

struct PawMark {
    win: LayeredWindow,
    x: i32,
    y: i32,
    age: f64,
    life: f64,
}

struct YarnBall {
    win: Option<LayeredWindow>,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    spin: f64,
    lx: f64,
    ly: f64,
    scale: f64,
    grabbed: bool,
    red: bool,
}

impl YarnBall {
    fn new() -> Self {
        Self { win: None, x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, spin: 0.0, lx: 0.0, ly: 0.0, scale: 1.0, grabbed: false, red: true }
    }
    fn present(&self) -> bool { self.win.is_some() }
    fn moving(&self) -> bool { self.win.is_some() && (self.grabbed || hypot64(self.vx, self.vy) > 3.0) }

    fn toss(&mut self, red: bool) {
        let p = cursor_pos();
        self.scale = scale_at(p);
        YARN_GONE.store(false, Ordering::Relaxed);
        YARN_GRAB.store(false, Ordering::Relaxed);
        if self.win.is_none() {
            self.win = Some(LayeredWindow::new(true, w!("NekoCursorYarn"), Some(yarn_wnd_proc)));
        }
        self.x = p.x as f64;
        self.y = p.y as f64;
        self.lx = self.x;
        self.ly = self.y;
        let dir = if random(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
        self.vx = random(380.0, 620.0) * dir * self.scale;
        self.vy = random(-300.0, 300.0) * self.scale;
        self.paint(red);
        if let Some(w) = &self.win { w.show(true); w.raise(); }
    }

    fn remove(&mut self) {
        self.win = None;
        self.grabbed = false;
    }

    fn step(&mut self, dt: f64, p: POINT, held: bool, red: bool) {
        if self.win.is_none() { return; }
        if YARN_GONE.swap(false, Ordering::Relaxed) { self.remove(); return; }
        if YARN_GRAB.swap(false, Ordering::Relaxed) { self.grabbed = true; self.vx = 0.0; self.vy = 0.0; }
        let px = (p.x as f64 - self.lx) / dt;
        let py = (p.y as f64 - self.ly) / dt;
        let r = 17.0 * self.scale;
        self.lx = p.x as f64;
        self.ly = p.y as f64;
        let was = self.moving();

        if self.grabbed {
            if held {
                self.vx += (px - self.vx) * 0.35;
                self.vy += (py - self.vy) * 0.35;
                self.spin += (p.x as f64 - self.x) / r;
                self.x = p.x as f64;
                self.y = p.y as f64;
            } else {
                self.grabbed = false;
                let s = hypot64(self.vx, self.vy);
                let top = 1600.0 * self.scale;
                if s > top { self.vx *= top / s; self.vy *= top / s; }
            }
        } else {
            let (ox, oy) = (self.x - p.x as f64, self.y - p.y as f64);
            let d = hypot64(ox, oy);
            let sp = hypot64(px, py);
            if !held && d < r + 4.0 && sp > 420.0 * self.scale {
                let n = d.max(1.0);
                let push = (sp * 0.45).min(700.0 * self.scale);
                self.vx = ox / n * push * 0.4 + px / sp * push;
                self.vy = oy / n * push * 0.4 + py / sp * push;
            }
            self.x += self.vx * dt;
            self.y += self.vy * dt;
            self.spin += self.vx * dt / r;
            let f = (-1.5 * dt).exp();
            self.vx *= f;
            self.vy *= f;
            if hypot64(self.vx, self.vy) < 3.0 { self.vx = 0.0; self.vy = 0.0; }

            let (wl, wt, wr, wb) = work_area(POINT { x: self.x as i32, y: self.y as i32 });
            if self.x < wl + r { self.x = wl + r; self.vx = self.vx.abs() * 0.7; }
            if self.x > wr - r { self.x = wr - r; self.vx = -self.vx.abs() * 0.7; }
            if self.y < wt + r { self.y = wt + r; self.vy = self.vy.abs() * 0.7; }
            if self.y > wb - r { self.y = wb - r; self.vy = -self.vy.abs() * 0.7; }
        }
        if self.moving() || was || self.red != red {
            self.paint(red);
        }
    }

    fn paint(&mut self, red: bool) {
        self.red = red;
        let n = (64.0 * self.scale) as i32;
        let (x, y, spin, sc) = (self.x, self.y, self.spin as f32, self.scale as f32);
        if let Some(w) = &mut self.win {
            let c = w.canvas(n, n);
            paint_yarn_ball(c, sc, spin, if red { "C23A54" } else { "E5B437" });
            w.present((x - n as f64 * 0.5) as i32, (y - n as f64 * 0.5) as i32, 1.0);
        }
    }
}

pub fn start_overlay(model: Arc<Mutex<AppModel>>) {
    thread::spawn(move || {
        unsafe { timeBeginPeriod(1); }
        let mut win = LayeredWindow::new(false, w!("NekoCursorLayer"), Some(neko_wnd_proc));
        let mut hook: Option<HHOOK> = None;

        let mut yarn = YarnBall::new();
        let mut prints: Vec<PawMark> = Vec::new();
        let mut last_print_pos;
        let mut paw_side = 1.0f64;

        let mut follower = Follower::default();
        let mut at = cursor_pos();
        let mut s_dpi = scale_at(at);
        follower.jump(P2::new(at.x as f64 / s_dpi + 60.0, -(at.y as f64) / s_dpi + 30.0));
        last_print_pos = follower.pos;
        win.canvas(8, 8).clear();
        win.present(at.x, at.y, 0.0);
        win.show(true);

        let mut vol_reader = VolumeReader::new();
        let mut volume = vol_reader.read();
        let mut said = None;
        let mut busy = false;
        let mut menu = false;
        let mut typing = false;
        let mut away = false;
        let mut swapped = false;
        let mut prev_l = false;
        let mut prev_r = false;
        let mut prev_m = false;
        let mut last_input = 0u32;
        let mut pointer_state = String::from("own");
        let mut slow = 1.0f64;
        let mut raise = 0.0f64;
        let mut fade = 1.0f64;

        let clock = Instant::now();
        let mut before = 0.0f64;

        loop {
            let frame_start = Instant::now();
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            let (enabled, hide_ptr, show_dot, hide_typing, naps, paw_prints, size_pct, opacity, toy_pref, style, red, toggle_yarn) = {
                let mut m = model.lock().unwrap();
                let ty = m.toggle_yarn_req;
                m.toggle_yarn_req = false;
                m.has_yarn = yarn.present();
                (
                    m.set.enabled, m.set.hide_pointer, m.set.show_dot, m.set.hide_typing,
                    m.set.naps, m.set.paw_prints, m.set.size, m.set.opacity, m.set.toy, m.current(),
                    m.set.look == "dark", ty,
                )
            };

            if !enabled {
                if let Some(h) = hook.take() {
                    unsafe { let _ = UnhookWindowsHookEx(h); }
                }
                restore_pointer(false);
                pointer_state = "own".to_string();
                win.present(at.x, at.y, 0.0);
                if yarn.present() { yarn.remove(); }
                prints.clear();
                thread::sleep(Duration::from_millis(60));
                before = clock.elapsed().as_secs_f64();
                continue;
            }

            if hook.is_none() {
                hook = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_wheel_proc), HINSTANCE::default(), 0).ok() };
            }

            if toggle_yarn {
                if yarn.present() { yarn.remove(); } else { yarn.toss(red); }
            }

            let now = clock.elapsed().as_secs_f64();
            let dt = (now - before).clamp(0.001, 0.05);
            before = now;
            slow += dt;
            raise += dt;
            at = cursor_pos();

            if slow > 0.2 {
                slow = 0.0;
                swapped = mouse_swapped();
                let s2 = scale_at(at);
                if (s2 - s_dpi).abs() > 0.01 {
                    follower.jump(P2::new(follower.pos.x * s_dpi / s2, follower.pos.y * s_dpi / s2));
                    s_dpi = s2;
                }
                let v = vol_reader.read();
                if let (Some(a), Some(b)) = (v, volume) {
                    if (a - b).abs() > 0.004 { said = Some(a); }
                }
                volume = v;
                busy = cursor_busy();
                menu = in_menu();
                away = fullscreen_game();
                if !away { win.raise(); }
            }

            let li = last_input_time();
            let ev = HOOK_EVENTS.swap(0, Ordering::Relaxed);
            let typed = li != last_input && ev == 0;
            last_input = li;

            let cur_l = key_down(if swapped { 0x02 } else { 0x01 });
            let cur_r = key_down(if swapped { 0x01 } else { 0x02 });
            let cur_m = key_down(0x04);
            let l_cnt = if cur_l && !prev_l { 1 } else { 0 };
            let r_cnt = if cur_r && !prev_r { 1 } else { 0 };
            let o_cnt = if cur_m && !prev_m { 1 } else { 0 };
            prev_l = cur_l;
            prev_r = cur_r;
            prev_m = cur_m;

            let scr = HOOK_SCROLL.swap(0, Ordering::Relaxed) as f64 / 120.0 * 6.0;

            let m = MouseSample {
                p: P2::new(at.x as f64 / s_dpi, -(at.y as f64) / s_dpi),
                left: cur_l,
                right: cur_r,
                other: cur_m,
                left_clicks: l_cnt,
                right_clicks: r_cnt,
                other_clicks: o_cnt,
                scroll: scr,
                volume: said.take(),
                busy,
                small: menu,
                typed,
            };

            if typed && hide_typing && follower.idle > 0.3 { typing = true; }
            if !hide_typing { typing = false; }

            let k = size_pct / 100.0;
            follower.size = k;
            follower.allow_sleep = naps;
            follower.toy = toy_pref;
            let was = follower.pos;
            follower.step(dt, m);

            if let Some(cue) = follower.cue {
                model.lock().unwrap().sound(cue);
            }
            if follower.idle < 0.05 || (follower.calm > 30.0 && follower.anim.act == Act::Play) {
                typing = false;
            }

            if paw_prints && fade > 0.5 && follower.anim.act == Act::Run {
                let d_step = hypot64(follower.pos.x - last_print_pos.x, follower.pos.y - last_print_pos.y);
                if d_step > 34.0 * k {
                    last_print_pos = follower.pos;
                    paw_side = -paw_side;
                    let h = follower.anim.heading;
                    let sc = (s_dpi * k * 0.85) as f32;
                    let sz = (24.0 * sc).ceil() as i32;
                    let px = (follower.pos.x * s_dpi + (-sin(h) as f64) * 7.0 * paw_side * s_dpi * k) as i32 - sz / 2;
                    let py = (-follower.pos.y * s_dpi + (cos(h) as f64) * 4.0 * paw_side * s_dpi * k) as i32 - sz / 2;
                    let mut pw = LayeredWindow::new(false, w!("NekoCursorPaw"), Some(neko_wnd_proc));
                    let c = pw.canvas(sz, sz);
                    paint_paw_print(c, sc, -h + std::f32::consts::FRAC_PI_2, &style.accent);
                    pw.present(px, py, 0.65 * opacity);
                    pw.show(true);
                    prints.push(PawMark { win: pw, x: px, y: py, age: 0.0, life: 1.3 });
                    if prints.len() > 14 { prints.remove(0); }
                }
            } else if follower.anim.act != Act::Run {
                last_print_pos = follower.pos;
            }

            for p in &mut prints {
                p.age += dt;
                let a = ((1.0 - p.age / p.life).max(0.0)) * 0.65 * opacity;
                p.win.present(p.x, p.y, a);
            }
            prints.retain(|p| p.age < p.life);

            let want_ptr = if !hide_ptr || away {
                "own".to_string()
            } else {
                format!("{}{:.2}", if show_dot && !typing { "dot" } else { "none" }, s_dpi)
            };
            if want_ptr != pointer_state || (want_ptr != "own" && raise > 2.0) {
                if want_ptr == "own" {
                    restore_pointer(false);
                } else {
                    replace_pointer(want_ptr.starts_with("dot"), s_dpi);
                }
                pointer_state = want_ptr;
            }
            if raise > 2.0 { raise = 0.0; }

            fade += ((if typing || away { 0.0 } else { 1.0 }) - fade) * (1.0 - (-10.0 * dt).exp());
            let z = s_dpi * k * follower.shrink;
            let x0 = follower.pos.x * s_dpi - Rig::ORIGIN_X as f64 * z;
            let y0 = -follower.pos.y * s_dpi + Rig::ORIGIN_Y as f64 * z;
            let left = x0.floor() as i32;
            let bottom = y0.ceil() as i32;
            let w = (Rig::CANVAS_W as f64 * z).ceil() as i32 + 1;
            let h = (Rig::CANVAS_H as f64 * z).ceil() as i32 + 1;

            if fade > 0.01 {
                let c = win.canvas(w, h);
                render_live(c, &follower.anim, &style, z as f32, ((left as f64 - x0) / z) as f32, ((y0 - bottom as f64) / z) as f32, false);
                win.present(left, bottom - h, fade * opacity);
            } else {
                win.present(left, bottom - h, 0.0);
            }

            yarn.step(dt, at, m.left, red);

            let quiet = follower.idle > 1.5 && hypot64(follower.pos.x - was.x, follower.pos.y - was.y) < 0.05 && !yarn.moving() && follower.anim.act != Act::Play && prints.is_empty();
            let target_ms = if (follower.anim.act == Act::Sleep && follower.idle > 45.0) || fade < 0.01 {
                55
            } else if quiet {
                28
            } else {
                16
            };
            let elapsed = frame_start.elapsed();
            if elapsed < Duration::from_millis(target_ms) {
                thread::sleep(Duration::from_millis(target_ms) - elapsed);
            }
        }
    });
}
