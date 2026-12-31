#![windows_subsystem = "windows"]

mod glide;
mod overlay;
mod shape;

use glide::{Glide, Input, feel};
use overlay::{Eye, Overlay};
use shape::{Artist, Look, ARROW, CROSS, GLASS, HAND, HELP, LOADER, MOVE, NO, RESIZE_NESW, RESIZE_NS, RESIZE_NWSE, RESIZE_WE, TEXT, UP};
use std::ptr::{null, null_mut};
use std::os::windows::process::CommandExt;
use std::time::Instant;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Input::*;
use windows_sys::Win32::UI::Magnification::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::w;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--guard" {
        guard(args[2].parse().unwrap_or(0));
        return;
    }

    unsafe {
        let _only_one = CreateMutexW(null(), 0, w!("Local\\GlideUltraCursor"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let guard = std::env::current_exe().and_then(|exe| {
            std::process::Command::new(exe)
                .args(["--guard", &std::process::id().to_string()])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
        });
        if guard.is_err() {
            return;
        }

        let instance = GetModuleHandleW(null());
        let class = w!("GlideUltraCursor");
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(DefWindowProcW),
            lpszClassName: class,
            hInstance: instance,
            ..std::mem::zeroed()
        });

        let mut effects = Overlay::new(class, null(), instance);
        let mut tags = Overlay::new(class, null(), instance);
        let mut dots = Overlay::new(class, null(), instance);
        let mut cursor = Overlay::new(class, w!("Glide Ultra"), instance);
        if cursor.hwnd.is_null() {
            return;
        }

        let eye = Eye::new([effects.hwnd, tags.hwnd, dots.hwnd, cursor.hwnd]);
        if MagInitialize() == 0 {
            return;
        }
        MagShowSystemCursor(0);

        let known = [
            (IDC_ARROW, ARROW), (IDC_APPSTARTING, ARROW), (IDC_HAND, HAND),
            (IDC_IBEAM, TEXT), (IDC_WAIT, LOADER), (IDC_SIZEWE, RESIZE_WE),
            (IDC_SIZENS, RESIZE_NS), (IDC_SIZENWSE, RESIZE_NWSE),
            (IDC_SIZENESW, RESIZE_NESW), (IDC_SIZEALL, MOVE),
            (IDC_NO, NO), (IDC_CROSS, CROSS), (IDC_HELP, HELP), (IDC_UPARROW, UP),
        ].map(|(id, shape)| (LoadCursorW(null_mut(), id), shape));

        let mouse = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: RIDEV_INPUTSINK, hwndTarget: cursor.hwnd };
        RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32);
        RegisterHotKey(cursor.hwnd, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'G' as u32);
        RegisterHotKey(cursor.hwnd, 2, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'Q' as u32);

        let mut artist = Artist::new();
        let mut glide = Glide::new(0.0, 0.0);
        let start = Instant::now();
        let mut last = 0.0f64;
        let mut enabled = true;
        let mut visible = false;
        let mut dark = false;
        let mut running = true;

        while running {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT || (msg.message == WM_HOTKEY && msg.wParam == 2) {
                    running = false;
                    break;
                }
                if msg.message == WM_HOTKEY && msg.wParam == 1 {
                    enabled = !enabled;
                    if !enabled {
                        cursor.hide();
                        MagShowSystemCursor(1);
                        visible = false;
                    } else {
                        MagShowSystemCursor(0);
                    }
                }
                DispatchMessageW(&msg);
            }
            if !running { break; }

            if !enabled {
                MsgWaitForMultipleObjects(0, null(), 0, 80, QS_ALLINPUT);
                continue;
            }

            let mut info: CURSORINFO = std::mem::zeroed();
            info.cbSize = size_of::<CURSORINFO>() as u32;
            if GetCursorInfo(&mut info) == 0 || info.flags != CURSOR_SHOWING || info.hCursor.is_null() {
                cursor.hide();
                MagShowSystemCursor(1);
                visible = false;
                MsgWaitForMultipleObjects(0, null(), 0, 40, QS_ALLINPUT);
                continue;
            }

            let Some(shape) = known.iter().find(|(handle, _)| *handle == info.hCursor).map(|(_, shape)| *shape) else {
                cursor.hide();
                MagShowSystemCursor(1);
                visible = false;
                MsgWaitForMultipleObjects(0, null(), 0, 40, QS_ALLINPUT);
                continue;
            };

            let at = info.ptScreenPos;
            let scale = scale_at(at);
            let behind = eye.latest();
            let radius = (105.0 * scale).ceil() as i32 + 24;
            eye.look(at.x - radius, at.y - radius, radius * 2, radius * 2, !glide.at_rest());
            if let Some(brightness) = behind.brightness(at.x + 8, at.y + 8, (20.0 * scale) as i32) {
                dark = brightness < if dark { 140 } else { 115 };
            }

            let buttons = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].map(|key| GetAsyncKeyState(key as i32) as u16);
            let held = buttons.iter().any(|state| state & 0x8000 != 0);
            let clicked = buttons.iter().any(|state| state & 1 != 0);
            let now = start.elapsed().as_secs_f64();
            let dt = (now - last).clamp(0.001, 0.04);
            last = now;

            if !visible {
                glide = Glide::new(at.x as f64, at.y as f64);
                visible = true;
            }
            let size = 1.0;
            let feel = feel(1, GLASS, true, 1.0);
            let input = Input {
                x: at.x as f64, y: at.y as f64, clicked, held, shape,
                scale: scale as f64, calm: false, size, dark,
            };
            glide.step(&input, &feel, dt);

            let c = scale * glide.size.x as f32;
            let corner = (
                (glide.x.x as f32 - shape::ORIGIN * c).floor(),
                (glide.y.x as f32 - shape::ORIGIN * c).floor(),
            );
            let side = (shape::SIZE * c).ceil() as i32 + 2;
            let look = Look {
                material: GLASS,
                scale: c,
                time: now as f32,
                behind: Some(&behind),
                corner,
            };
            cursor.paint(corner.0 as i32, corner.1 as i32, side, side, |picture| {
                artist.draw(
                    picture,
                    &glide,
                    (glide.x.x as f32 - corner.0, glide.y.x as f32 - corner.1),
                    &look,
                );
            });
            cursor.stay_on_top();
            if MagShowSystemCursor(0) == 0 {
                cursor.hide();
                MagShowSystemCursor(1);
                visible = false;
            }
            if glide.at_rest() {
                MsgWaitForMultipleObjects(0, null(), 0, 35, QS_ALLINPUT);
            } else if DwmFlush() != 0 {
                Sleep(8);
            }
        }

        cursor.hide();
        effects.hide();
        tags.hide();
        dots.hide();
        UnregisterHotKey(cursor.hwnd, 1);
        UnregisterHotKey(cursor.hwnd, 2);
        MagShowSystemCursor(1);
        MagUninitialize();
    }
}

fn guard(pid: u32) {
    unsafe {
        let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if !process.is_null() {
            WaitForSingleObject(process, INFINITE);
            CloseHandle(process);
        }
        MagInitialize();
        MagShowSystemCursor(1);
        MagUninitialize();
    }
}

unsafe fn scale_at(at: POINT) -> f32 {
    unsafe {
        let monitor = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
        let (mut x, mut y) = (96u32, 96u32);
        if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) == 0 {
            x as f32 / 96.0
        } else {
            1.0
        }
    }
}
