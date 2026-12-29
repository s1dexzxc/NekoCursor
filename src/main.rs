#![windows_subsystem = "windows"]

#[no_mangle]
pub static NvOptimusEnablement: u32 = 1;

mod effects;
mod follower;
mod maths;
mod model;
mod native;
mod overlay;
mod poses;
mod renderer;
mod rig;
mod sounds;
mod style;
mod studio;
mod toys;

use eframe::egui;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowLongW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW,
    SetForegroundWindow, ShowWindow, GWL_STYLE, SW_HIDE, SW_RESTORE, SW_SHOW, WM_NULL, WS_CAPTION,
};
use crate::effects::render_head_icon;
use crate::model::AppModel;
use crate::native::restore_pointer;
use crate::overlay::start_overlay;
use crate::studio::StudioApp;

static STUDIO_HWND: AtomicIsize = AtomicIsize::new(0);
static IS_HIDDEN: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn enum_find_main(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == lparam.0 as u32 && IsWindowVisible(hwnd).as_bool() {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if (style & WS_CAPTION.0) == WS_CAPTION.0 {
            STUDIO_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
            return BOOL(0);
        }
    }
    BOOL(1)
}

fn find_main_hwnd() -> Option<HWND> {
    let raw = STUDIO_HWND.load(Ordering::Relaxed);
    if raw != 0 {
        return Some(HWND(raw as *mut _));
    }
    unsafe {
        let pid = GetCurrentProcessId();
        let _ = EnumWindows(Some(enum_find_main), LPARAM(pid as isize));
    }
    let found = STUDIO_HWND.load(Ordering::Relaxed);
    if found != 0 { Some(HWND(found as *mut _)) } else { None }
}

fn hide_to_tray() {
    if let Some(hwnd) = find_main_hwnd() {
        IS_HIDDEN.store(true, Ordering::Relaxed);
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}

fn show_from_tray(ctx: &egui::Context) {
    IS_HIDDEN.store(false, Ordering::Relaxed);
    if let Some(hwnd) = find_main_hwnd() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
            let _ = PostMessageW(hwnd, WM_NULL, None, None);
        }
    }
    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    ctx.request_repaint();
}

struct MainApp {
    studio: StudioApp,
    tray: TrayIcon,
    icon_rx: Receiver<Icon>,
    hide_on_start: bool,
}

impl eframe::App for MainApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let _ = find_main_hwnd();
        if self.hide_on_start {
            self.hide_on_start = false;
            hide_to_tray();
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            hide_to_tray();
            return;
        }
        while let Ok(ic) = self.icon_rx.try_recv() {
            let _ = self.tray.set_icon(Some(ic));
        }
        if IS_HIDDEN.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(80));
            return;
        }
        self.studio.update(ctx, frame);
    }
}

fn main() -> eframe::Result<()> {
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_pointer(true);
        prev_hook(info);
    }));

    let model = Arc::new(Mutex::new(AppModel::load()));
    let (hide_on_start, ru) = {
        let m = model.lock().unwrap();
        (std::env::args().any(|a| a == "--minimized") || m.set.start_minimized, m.set.lang == "ru")
    };
    start_overlay(model.clone());

    let menu = Menu::new();
    let item_toggle = MenuItem::new(if ru { "Включить / выключить" } else { "Turn on / off" }, true, None);
    let item_yarn = MenuItem::new(if ru { "Бросить / убрать клубок" } else { "Throw / hide yarn" }, true, None);
    let item_open = MenuItem::new(if ru { "Настройки..." } else { "Customize..." }, true, None);
    let item_quit = MenuItem::new(if ru { "Выход" } else { "Quit" }, true, None);
    let _ = menu.append(&item_toggle);
    let _ = menu.append(&item_yarn);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_open);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_quit);

    let init_style = model.lock().unwrap().current();
    let head_rgba = render_head_icon(&init_style, 32);
    let win_icon = egui::IconData {
        rgba: head_rgba.clone(),
        width: 32,
        height: 32,
    };
    let icon = Icon::from_rgba(head_rgba, 32, 32).expect("tray icon");

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("NekoCursor")
        .with_icon(icon)
        .build()
        .expect("TrayIconBuilder failed");

    let mut last_tray_style = format!("{:?}", init_style);
    let toggle_id = item_toggle.id().clone();
    let yarn_id = item_yarn.id().clone();
    let open_id = item_open.id().clone();
    let quit_id = item_quit.id().clone();

    let (icon_tx, icon_rx) = mpsc::channel::<Icon>();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1040.0, 680.0])
            .with_min_inner_size([920.0, 600.0])
            .with_icon(std::sync::Arc::new(win_icon))
            .with_title("NekoCursor"),
        ..Default::default()
    };

    let res = eframe::run_native(
        "NekoCursor",
        options,
        Box::new(move |cc| {
            let ctx = cc.egui_ctx.clone();
            let m_tray = model.clone();

            std::thread::spawn(move || loop {
                while let Ok(ev) = MenuEvent::receiver().try_recv() {
                    if ev.id == toggle_id {
                        let mut m = m_tray.lock().unwrap();
                        m.set.enabled = !m.set.enabled;
                        m.save();
                    } else if ev.id == yarn_id {
                        m_tray.lock().unwrap().toggle_yarn_req = true;
                    } else if ev.id == open_id {
                        show_from_tray(&ctx);
                    } else if ev.id == quit_id {
                        m_tray.lock().unwrap().set.enabled = false;
                        restore_pointer(true);
                        std::thread::sleep(std::time::Duration::from_millis(40));
                        restore_pointer(true);
                        std::process::exit(0);
                    }
                }
                while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                        show_from_tray(&ctx);
                    }
                }
                let cur = m_tray.lock().unwrap().current();
                let key = format!("{:?}", cur);
                if key != last_tray_style {
                    last_tray_style = key;
                    let rgba = render_head_icon(&cur, 32);
                    if let Ok(ic) = Icon::from_rgba(rgba, 32, 32) {
                        let _ = icon_tx.send(ic);
                        ctx.request_repaint();
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            });

            Ok(Box::new(MainApp {
                studio: StudioApp::new(cc, model),
                tray,
                icon_rx,
                hide_on_start,
            }))
        }),
    );

    restore_pointer(true);
    res
}
