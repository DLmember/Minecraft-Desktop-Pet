#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod console_view;
mod online;
mod settings;
mod theme;

use console_view::ConsoleView;
use gpui::*;

#[cfg(target_os = "windows")]
fn ensure_single_instance() -> bool {
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    unsafe {
        let name: Vec<u16> = "Local\\MinecraftDesktopPetGpuiConsole\0"
            .encode_utf16()
            .collect();
        let mutex = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            let title: Vec<u16> = "Minecraft 桌宠 · 控制台\0".encode_utf16().collect();
            let existing = FindWindowW(std::ptr::null(), title.as_ptr());
            if !existing.is_null() {
                ShowWindow(existing, SW_RESTORE);
                SetForegroundWindow(existing);
            }
            return false;
        }
        // Keep handle alive until process exits.
        std::mem::forget(mutex);
        true
    }
}

#[cfg(not(target_os = "windows"))]
fn ensure_single_instance() -> bool {
    true
}

fn main() {
    if !ensure_single_instance() {
        return;
    }

    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1060.0), px(700.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(880.0), px(580.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("Minecraft 桌宠 · 控制台".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(ConsoleView::new))
            .expect("failed to open GPUI console window");
        cx.activate(true);
    });
}
