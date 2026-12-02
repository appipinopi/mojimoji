//! Windows 10 / 11 向けプラットフォーム実装。
//!
//! Win32 API を直接使用し、イベント駆動（`GetMessageW`）で常駐するため
//! アイドル時の CPU 使用率は実質 0% となる。

use std::cell::RefCell;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::time::Instant;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, COLORREF, ERROR_ALREADY_EXISTS, HANDLE, HGLOBAL, HWND, LPARAM,
    LRESULT, POINT, RECT, WAIT_OBJECT_0, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontIndirectW, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW,
    EndPaint, FillRect, GetDC, GetMonitorInfoW, GetTextExtentPoint32W, InvalidateRect,
    MonitorFromPoint, ReleaseDC, SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER, DT_SINGLELINE, DT_VCENTER,
    FF_DONTCARE, FW_MEDIUM, HBRUSH, HFONT, HGDIOBJ, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, EVENT_MODIFY_STATE, INFINITE,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationTextPattern, UIA_TextPatternId,
};
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_STANDARD_CLASSES, ICC_UPDOWN_CLASS, INITCOMMONCONTROLSEX,
    UDM_SETBUDDY, UDM_SETRANGE32,
};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, SendInput, UnregisterHotKey, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_KEYUP, MOD_ALT, MOD_CONTROL, VIRTUAL_KEY, VK_C, VK_CONTROL, VK_ESCAPE,
};
use windows::Win32::UI::Shell::{
    ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallNextHookEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DialogBoxParamW, DispatchMessageW, EndDialog, EnumChildWindows, GetClientRect,
    GetCursorPos, GetDlgItem, GetDlgItemTextW, GetForegroundWindow, KillTimer, LoadIconW,
    MsgWaitForMultipleObjects, PeekMessageW, PostMessageW, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, SendDlgItemMessageW, SendMessageW, SetDlgItemTextW,
    SetForegroundWindow, SetLayeredWindowAttributes, SetTimer, SetWindowPos, SetWindowsHookExW,
    ShowWindow, SystemParametersInfoW, TrackPopupMenu, TranslateMessage, UnhookWindowsHookEx,
    BM_GETCHECK, BM_SETCHECK, HHOOK, HWND_TOPMOST, IDI_APPLICATION, LWA_ALPHA, MF_CHECKED,
    MF_STRING, MF_UNCHECKED, MSG, MSLLHOOKSTRUCT, NONCLIENTMETRICSW, PM_REMOVE, QS_ALLINPUT,
    SPI_GETNONCLIENTMETRICS, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNORMAL,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP, WM_COMMAND, WM_DESTROY,
    WM_DPICHANGED, WM_HOTKEY, WM_INITDIALOG, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_PAINT,
    WM_QUIT, WM_RBUTTONUP, WM_SETFONT, WM_SYSKEYDOWN, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use super::PlatformBackend;
use crate::config::Config;
use crate::counter::{format_display, CountProfile};

const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
const WM_SELECTION_DETECTED: u32 = WM_APP + 2;
const WM_HIDE_TOOLTIP: u32 = WM_APP + 3;

const TRAY_ICON_ID: u32 = 1;
const HOTKEY_DEMO_ID: i32 = 1;
const TOOLTIP_TIMER_ID: usize = 1;
const CF_UNICODETEXT_FMT: u32 = 13;

const DEFAULT_MIN_DRAG_MS: u64 = 80;

const MENU_CMD_TOGGLE_PAUSE: usize = 1001;
const MENU_CMD_EXIT: usize = 1002;
const MENU_CMD_OPEN_CONFIG: usize = 1003;
const MENU_CMD_SETTINGS: usize = 1004;

// 設定ダイアログのリソース ID / コントロール ID（assets/dialog.rc と一致）
const IDD_SETTINGS: u16 = 100;
const IDC_OK: i32 = 1;
const IDC_CANCEL: i32 = 2;
const IDC_ENABLED: i32 = 101;
const IDC_DURATION: i32 = 102;
const IDC_DURATION_SPIN: i32 = 103;
const IDC_PROF_DEFAULT: i32 = 110;
const IDC_PROF_XPOST: i32 = 111;
const IDC_PROF_GENKO: i32 = 112;
const IDC_PROF_BYTES: i32 = 113;
const IDC_PROF_NOSPACE: i32 = 114;
const IDC_PROF_READING: i32 = 115;
const IDC_OFFSET_X: i32 = 120;
const IDC_OFFSET_Y: i32 = 121;
const IDC_MIN_DRAG: i32 = 122;
const IDC_RESET_DEFAULT: i32 = 130;
const BST_CHECKED_VAL: usize = 1;
const BST_UNCHECKED_VAL: usize = 0;

thread_local! {
    static APP_STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy)]
struct DragStart {
    x: i32,
    y: i32,
    time: Instant,
    hwnd: HWND,
}

struct AppState {
    tray_hwnd: HWND,
    tooltip_hwnd: HWND,
    tooltip_text: String,
    last_selected_text: String,
    paused: bool,
    font: HFONT,
    bg_brush: HBRUSH,
    taskbar_created_msg: u32,
    mouse_hook: Option<HHOOK>,
    keyboard_hook: Option<HHOOK>,
    drag_start: Option<DragStart>,
    min_drag_px: i32,
    min_drag_ms: u64,
    display_duration_ms: u32,
    offset_x: i32,
    offset_y: i32,
    profiles: Vec<CountProfile>,
    config: Config,
    config_path: Option<PathBuf>,
    uia: Option<IUIAutomation>,
    single_instance_mutex: HANDLE,
    dlg_font: Option<HFONT>,
}

/// Windows 用バックエンド。
#[derive(Debug, Default)]
pub struct WindowsBackend;

impl PlatformBackend for WindowsBackend {
    fn run_event_loop(&mut self) -> Result<(), String> {
        let mutex_name = to_wide("Local\\mojimoji-single-instance");
        // SAFETY: 二重起動防止用の名前付き Mutex を作成する。
        let single_instance_mutex =
            unsafe { CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) }
                .map_err(|e| format!("CreateMutexW failed: {e}"))?;
        // SAFETY: 直前の CreateMutexW 呼び出しのエラーコードを取得する。
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            let activate_name = to_wide("Local\\mojimoji-activate");
            // SAFETY: 既存インスタンスのアクティベートイベントをシグナル状態にして即終了する。
            unsafe {
                if let Ok(ev) =
                    OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(activate_name.as_ptr()))
                {
                    let _ = SetEvent(ev);
                    let _ = CloseHandle(ev);
                }
                let _ = CloseHandle(single_instance_mutex);
            }
            return Ok(());
        }

        // SAFETY: プロセス起動直後に PerMonitorV2 DPI 対応を有効化する。
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }

        // SAFETY: UpDown コントロール (msctls_updown32) 等を使用するため Common Controls を初期化する。
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_UPDOWN_CLASS | ICC_STANDARD_CLASSES,
        };
        unsafe {
            let _ = InitCommonControlsEx(&icc);
        }

        // SAFETY: メインスレッドで COM (STA) を初期化する（UI Automation 用）。
        let com_initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() };

        let hinstance = {
            // SAFETY: モジュールハンドル取得は現在のプロセスに対して常に安全。
            unsafe { GetModuleHandleW(None) }
                .map_err(|e| format!("GetModuleHandleW failed: {e}"))?
        };

        let tray_class_name = to_wide("MojimojiTrayWindow");
        let tooltip_class_name = to_wide("MojimojiTooltipWindow");

        let tray_wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: PCWSTR(tray_class_name.as_ptr()),
            ..Default::default()
        };

        let tooltip_wc = WNDCLASSW {
            lpfnWndProc: Some(tooltip_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: PCWSTR(tooltip_class_name.as_ptr()),
            ..Default::default()
        };

        // SAFETY: 有効な WNDCLASSW 構造体を渡してウィンドウクラスを登録する。
        unsafe {
            RegisterClassW(&tray_wc);
            RegisterClassW(&tooltip_wc);
        }

        // SAFETY: 非表示のメッセージ受信用ウィンドウを作成する。
        let tray_hwnd = unsafe {
            CreateWindowExW(
                Default::default(),
                PCWSTR(tray_class_name.as_ptr()),
                PCWSTR(to_wide("mojimoji").as_ptr()),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                hinstance,
                None,
            )
        }
        .map_err(|e| format!("CreateWindowExW (tray) failed: {e}"))?;

        // SAFETY: 枠なし・最前面・クリックスルー・非フォーカス・タスクバー非表示のウィンドウを事前生成する。
        let tooltip_hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_TRANSPARENT
                    | WS_EX_LAYERED,
                PCWSTR(tooltip_class_name.as_ptr()),
                PCWSTR(to_wide("mojimoji_tooltip").as_ptr()),
                WS_POPUP,
                0,
                0,
                120,
                32,
                None,
                None,
                hinstance,
                None,
            )
        }
        .map_err(|e| format!("CreateWindowExW (tooltip) failed: {e}"))?;

        // SAFETY: WS_EX_LAYERED ウィンドウには SetLayeredWindowAttributes を必ず呼ぶ。
        unsafe {
            let _ = SetLayeredWindowAttributes(tooltip_hwnd, COLORREF(0), 255, LWA_ALPHA);
        }

        let font = create_tooltip_font(96);
        // SAFETY: 起動時に 1 回だけ背景ブラシを生成する。
        let bg_brush = unsafe { CreateSolidBrush(COLORREF(0x0024_2020)) };
        // SAFETY: explorer.exe 再起動時のトレイアイコン再登録用メッセージを登録する。
        let taskbar_created_msg =
            unsafe { RegisterWindowMessageW(PCWSTR(to_wide("TaskbarCreated").as_ptr())) };

        // SAFETY: UI Automation インスタンスを作成する（失敗時はクリップボードフォールバックのみ使用）。
        let uia: Option<IUIAutomation> =
            unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok() };

        let (cfg, config_path) = Config::load_or_create();

        APP_STATE.with(|cell| {
            *cell.borrow_mut() = Some(AppState {
                tray_hwnd,
                tooltip_hwnd,
                tooltip_text: String::new(),
                last_selected_text: String::new(),
                paused: false,
                font,
                bg_brush,
                taskbar_created_msg,
                mouse_hook: None,
                keyboard_hook: None,
                drag_start: None,
                min_drag_px: cfg.min_drag_distance,
                min_drag_ms: DEFAULT_MIN_DRAG_MS,
                display_duration_ms: cfg.display_duration_ms as u32,
                offset_x: cfg.offset_x,
                offset_y: cfg.offset_y,
                profiles: cfg.parsed_profiles(),
                config: cfg.clone(),
                config_path,
                uia,
                single_instance_mutex,
                dlg_font: None,
            });
        });

        apply_config(&cfg);

        add_tray_icon(tray_hwnd)?;
        install_mouse_hook();

        // 動作確認用ホットキー: Ctrl+Alt+M（失敗時はログ出力して継続）
        // SAFETY: 有効な tray_hwnd に対してホットキーを登録する。
        let hotkey_ok = unsafe {
            RegisterHotKey(
                tray_hwnd,
                HOTKEY_DEMO_ID,
                MOD_CONTROL | MOD_ALT,
                b'M' as u32,
            )
        };
        if let Err(err) = hotkey_ok {
            eprintln!("RegisterHotKey(Ctrl+Alt+M) failed (continuing without hotkey): {err}");
        }

        let activate_name = to_wide("Local\\mojimoji-activate");
        let quit_name = to_wide("Local\\mojimoji-quit");
        // SAFETY: イベント駆動待機用の名前付きイベントを作成する。
        let activate_ev =
            unsafe { CreateEventW(None, false, false, PCWSTR(activate_name.as_ptr())) }
                .map_err(|e| format!("CreateEventW(activate) failed: {e}"))?;
        // SAFETY: 終了要求待機用の名前付きイベントを作成する。
        let quit_ev = unsafe { CreateEventW(None, false, false, PCWSTR(quit_name.as_ptr())) }
            .map_err(|e| format!("CreateEventW(quit) failed: {e}"))?;

        let wait_handles = [activate_ev, quit_ev];
        let mut msg = MSG::default();
        'event_loop: loop {
            // SAFETY: 2つの名前付きイベントとウィンドウメッセージを INFINITE 待機する（ポーリングなし）。
            let wait_res = unsafe {
                MsgWaitForMultipleObjects(Some(&wait_handles), false, INFINITE, QS_ALLINPUT)
            };
            if wait_res == WAIT_OBJECT_0 {
                show_already_running_balloon(tray_hwnd);
            } else if wait_res.0 == WAIT_OBJECT_0.0 + 1 {
                // SAFETY: 外部の終了イベント受信時はトレイアイコンを削除してから PostQuitMessage する。
                unsafe {
                    remove_tray_icon(tray_hwnd);
                    PostQuitMessage(0);
                }
                break 'event_loop;
            } else if wait_res.0 == WAIT_OBJECT_0.0 + 2 {
                // SAFETY: キューに溜まっているウィンドウメッセージをすべて処理する。
                unsafe {
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        if msg.message == WM_QUIT {
                            break 'event_loop;
                        }
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            } else {
                break 'event_loop;
            }
        }

        // SAFETY: イベントハンドルを解放する。
        unsafe {
            let _ = CloseHandle(activate_ev);
            let _ = CloseHandle(quit_ev);
        }

        on_tooltip_hidden();
        uninstall_mouse_hook();

        // SAFETY: 終了時にホットキー・トレイアイコン・GDI リソース・ウィンドウをクリーンアップする。
        unsafe {
            let _ = UnregisterHotKey(tray_hwnd, HOTKEY_DEMO_ID);
            remove_tray_icon(tray_hwnd);
            APP_STATE.with(|cell| {
                if let Some(state) = cell.borrow_mut().take() {
                    let _ = DeleteObject(HGDIOBJ(state.font.0));
                    let _ = DeleteObject(HGDIOBJ(state.bg_brush.0));
                    let _ = CloseHandle(state.single_instance_mutex);
                }
            });
            let _ = DestroyWindow(tooltip_hwnd);
            let _ = DestroyWindow(tray_hwnd);
        }

        if com_initialized {
            // SAFETY: CoInitializeEx が成功した場合のみ CoUninitialize を呼ぶ。
            unsafe { CoUninitialize() };
        }

        Ok(())
    }

    fn show_tooltip(&self, text: &str, x: i32, y: i32) {
        show_tooltip(text, x, y);
    }

    fn get_selected_text(&self) -> Option<String> {
        capture_selected_text()
    }
}

/// 指定座標付近にフキダシを表示する（3 秒後に自動で消える）。
pub fn show_tooltip(text: &str, x: i32, y: i32) {
    if text.is_empty() {
        return;
    }

    APP_STATE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let Some(state) = borrow.as_mut() else {
            return;
        };
        if state.paused {
            return;
        }

        state.tooltip_text = text.to_string();
        let hwnd = state.tooltip_hwnd;
        let font = state.font;
        let duration_ms = state.display_duration_ms;
        let offset_x = state.offset_x;
        let offset_y = state.offset_y;

        // SAFETY: 連打時に早く消えないよう、必ず先に KillTimer してから再 SetTimer する。
        unsafe {
            let _ = KillTimer(hwnd, TOOLTIP_TIMER_ID);
        }

        let (width, height) = measure_tooltip_size(hwnd, font, text);
        let (pos_x, pos_y) = clamp_to_monitor(x + offset_x, y + offset_y, width, height);

        // SAFETY: 事前生成済みの tooltip_hwnd を最前面・非アクティブで表示し、タイマーを設定する。
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                pos_x,
                pos_y,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            SetTimer(hwnd, TOOLTIP_TIMER_ID, duration_ms, None);
            let _ = InvalidateRect(hwnd, None, true);
        }
    });

    on_tooltip_shown();
}

/// フキダシを即座に非表示にする。
pub fn hide_tooltip() {
    APP_STATE.with(|cell| {
        if let Some(state) = cell.borrow().as_ref() {
            // SAFETY: 有効な tooltip_hwnd のタイマーを停止し非表示にする。
            unsafe {
                let _ = KillTimer(state.tooltip_hwnd, TOOLTIP_TIMER_ID);
                let _ = ShowWindow(state.tooltip_hwnd, SW_HIDE);
            }
        }
    });
    on_tooltip_hidden();
}

/// フキダシ表示中のみ Esc キー検知用の `WH_KEYBOARD_LL` をフックする。
fn on_tooltip_shown() {
    APP_STATE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let Some(state) = borrow.as_mut() else {
            return;
        };
        if state.keyboard_hook.is_some() {
            return;
        }
        // SAFETY: 表示中のみ一時的に低レベルキーボードフックを登録する。
        if let Ok(hook) =
            unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook_proc), None, 0) }
        {
            state.keyboard_hook = Some(hook);
        }
    });
}

/// フキダシ非表示時に `WH_KEYBOARD_LL` を必ずアンフックする。
fn on_tooltip_hidden() {
    APP_STATE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let Some(state) = borrow.as_mut() else {
            return;
        };
        if let Some(hook) = state.keyboard_hook.take() {
            // SAFETY: 登録済みの低レベルキーボードフックを解除する。
            unsafe {
                let _ = UnhookWindowsHookEx(hook);
            }
        }
    });
}

unsafe extern "system" fn keyboard_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam.0 as u32;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            // SAFETY: code >= 0 のとき lparam は有効な KBDLLHOOKSTRUCT（先頭フィールドは vkCode: u32）へのポインタ。
            let vk_code = unsafe { *(lparam.0 as *const u32) };
            if vk_code == VK_ESCAPE.0 as u32 {
                let tray = APP_STATE.with(|cell| cell.borrow().as_ref().map(|s| s.tray_hwnd));
                if let Some(tray_hwnd) = tray {
                    // SAFETY: Esc キー自体は他アプリへ通過させつつ、非同期でフキダシを即座に閉じる。
                    unsafe {
                        let _ = PostMessageW(tray_hwnd, WM_HIDE_TOOLTIP, WPARAM(0), LPARAM(0));
                    }
                }
            }
        }
    }
    // SAFETY: 次のフックへ処理を渡す（Esc キーの入力イベントをブロックしない）。
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn clamp_to_monitor(x: i32, y: i32, width: i32, height: i32) -> (i32, i32) {
    let pt = POINT { x, y };
    // SAFETY: 指定座標に最も近いモニタの作業領域を取得し、負座標を含むマルチモニタ上でクランプする。
    unsafe {
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut info).as_bool() {
            let work = info.rcWork;
            let clamped_x = x.clamp(work.left, (work.right - width).max(work.left));
            let clamped_y = y.clamp(work.top, (work.bottom - height).max(work.top));
            return (clamped_x, clamped_y);
        }
    }
    (x, y)
}

fn measure_tooltip_size(hwnd: HWND, font: HFONT, text: &str) -> (i32, i32) {
    let wide = to_wide(text);
    // SAFETY: hwnd の DC と既存フォントを使用してテキスト描画サイズを計測する。
    unsafe {
        let hdc = GetDC(hwnd);
        let old_font = SelectObject(hdc, HGDIOBJ(font.0));
        let mut size = windows::Win32::Foundation::SIZE::default();
        let _ = GetTextExtentPoint32W(hdc, &wide[..wide.len().saturating_sub(1)], &mut size);
        SelectObject(hdc, old_font);
        ReleaseDC(hwnd, hdc);

        let padding_x = 20;
        let padding_y = 12;
        ((size.cx + padding_x).max(60), (size.cy + padding_y).max(28))
    }
}

fn create_tooltip_font(dpi: u32) -> HFONT {
    let face = to_wide("Yu Gothic UI");
    let height = -((14 * dpi as i32) / 96).max(10);
    // SAFETY: 標準的な GDI フォントを作成する。
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            FW_MEDIUM.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            PCWSTR(face.as_ptr()),
        )
    }
}

fn install_mouse_hook() {
    APP_STATE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let Some(state) = borrow.as_mut() else {
            return;
        };
        if state.mouse_hook.is_some() || state.paused {
            return;
        }
        // SAFETY: グローバル低レベルマウスフックを登録する。
        if let Ok(hook) = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), None, 0) }
        {
            state.mouse_hook = Some(hook);
        }
    });
}

fn uninstall_mouse_hook() {
    APP_STATE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let Some(state) = borrow.as_mut() else {
            return;
        };
        if let Some(hook) = state.mouse_hook.take() {
            // SAFETY: 登録済みの低レベルマウスフックを解除する。
            unsafe {
                let _ = UnhookWindowsHookEx(hook);
            }
        }
        state.drag_start = None;
    });
}

unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam.0 as u32;
        // SAFETY: code >= 0 のとき lparam は有効な MSLLHOOKSTRUCT へのポインタ。
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        let pt = info.pt;

        match msg {
            WM_LBUTTONDOWN => {
                // SAFETY: 押下時のフォアグラウンドウィンドウを記録する。
                let fg = unsafe { GetForegroundWindow() };
                APP_STATE.with(|cell| {
                    if let Some(state) = cell.borrow_mut().as_mut() {
                        state.drag_start = Some(DragStart {
                            x: pt.x,
                            y: pt.y,
                            time: Instant::now(),
                            hwnd: fg,
                        });
                    }
                });
            }
            WM_LBUTTONUP => {
                let detected = APP_STATE.with(|cell| {
                    let mut borrow = cell.borrow_mut();
                    let state = borrow.as_mut()?;
                    let start = state.drag_start.take()?;
                    if state.paused {
                        return None;
                    }
                    let dx = (pt.x - start.x).abs();
                    let dy = (pt.y - start.y).abs();
                    let elapsed = start.time.elapsed().as_millis() as u64;
                    if dx.max(dy) >= state.min_drag_px && elapsed >= state.min_drag_ms {
                        // SAFETY: 解放時のフォアグラウンドウィンドウを取得し、アプリ切替がないか確認する。
                        let fg_now = unsafe { GetForegroundWindow() };
                        if fg_now == start.hwnd
                            && fg_now != state.tray_hwnd
                            && fg_now != state.tooltip_hwnd
                        {
                            return Some((state.tray_hwnd, pt.x, pt.y));
                        }
                    }
                    None
                });

                if let Some((tray_hwnd, x, y)) = detected {
                    // フックコールバック内では重い処理をせず、メッセージループ側へ非同期に投げる。
                    // SAFETY: 有効な tray_hwnd へ WM_SELECTION_DETECTED をポストする。
                    unsafe {
                        let _ = PostMessageW(
                            tray_hwnd,
                            WM_SELECTION_DETECTED,
                            WPARAM(x as isize as usize),
                            LPARAM(y as isize),
                        );
                    }
                }
            }
            _ => {}
        }
    }

    // SAFETY: 次のフックへ処理を渡す。
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn capture_selected_text() -> Option<String> {
    if let Some(text) = try_get_text_via_uia() {
        if !text.is_empty() {
            return Some(text);
        }
    }
    try_get_text_via_clipboard()
}

fn try_get_text_via_uia() -> Option<String> {
    APP_STATE.with(|cell| {
        let borrow = cell.borrow();
        let uia = borrow.as_ref()?.uia.as_ref()?;
        // SAFETY: UI Automation COM インターフェースを通じてフォーカス要素の選択テキストを取得する。
        unsafe {
            let focused = uia.GetFocusedElement().ok()?;
            let pattern_obj = focused.GetCurrentPattern(UIA_TextPatternId).ok()?;
            let text_pattern: IUIAutomationTextPattern =
                windows::core::Interface::cast(&pattern_obj).ok()?;
            let selection = text_pattern.GetSelection().ok()?;
            let len = selection.Length().ok()?;
            if len <= 0 {
                return None;
            }
            let range = selection.GetElement(0).ok()?;
            let bstr = range.GetText(-1).ok()?;
            Some(bstr.to_string())
        }
    })
}

fn try_get_text_via_clipboard() -> Option<String> {
    let previous = read_clipboard_unicode();
    send_ctrl_c();
    std::thread::sleep(std::time::Duration::from_millis(35));
    let copied = read_clipboard_unicode();

    // 元のクリップボード内容を best-effort で復元する
    if let Some(prev_text) = previous {
        write_clipboard_unicode(&prev_text);
    }

    copied
}

fn send_ctrl_c() {
    let make_key =
        |vk: VIRTUAL_KEY, flags: windows::Win32::UI::Input::KeyboardAndMouse::KEYBD_EVENT_FLAGS| {
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            }
        };
    let inputs = [
        make_key(VK_CONTROL, Default::default()),
        make_key(VK_C, Default::default()),
        make_key(VK_C, KEYEVENTF_KEYUP),
        make_key(VK_CONTROL, KEYEVENTF_KEYUP),
    ];
    // SAFETY: Ctrl+C のキー入力を送信する。
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

fn read_clipboard_unicode() -> Option<String> {
    // SAFETY: クリップボードを開いて CF_UNICODETEXT を読み取り、必ず閉じる。
    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT_FMT).ok()?;
            let hglobal = HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(hglobal);
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn write_clipboard_unicode(text: &str) {
    let wide = to_wide(text);
    let byte_len = wide.len() * std::mem::size_of::<u16>();
    // SAFETY: グローバルメモリを確保して UTF-16 文字列を書き込み、クリップボードへ設定する。
    unsafe {
        let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, byte_len) else {
            return;
        };
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            return;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        let _ = GlobalUnlock(hmem);

        if OpenClipboard(None).is_ok() {
            let _ = EmptyClipboard();
            let _ = SetClipboardData(
                CF_UNICODETEXT_FMT,
                windows::Win32::Foundation::HANDLE(hmem.0),
            );
            let _ = CloseClipboard();
        }
    }
}

fn add_tray_icon(hwnd: HWND) -> Result<(), String> {
    // SAFETY: 標準アプリケーションアイコンを読み込む。
    let hicon = unsafe { LoadIconW(None, IDI_APPLICATION) }
        .map_err(|e| format!("LoadIconW failed: {e}"))?;

    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAY_CALLBACK,
        hIcon: hicon,
        ..Default::default()
    };

    let tip = to_wide("mojimoji - ドラッグするだけで、文字数がわかる。");
    let copy_len = tip.len().min(nid.szTip.len());
    nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);

    // SAFETY: 有効な NOTIFYICONDATAW を渡してトレイアイコンを登録する。
    let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &nid) };
    if !ok.as_bool() {
        return Err("Shell_NotifyIconW(NIM_ADD) failed".to_string());
    }
    Ok(())
}

fn remove_tray_icon(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        ..Default::default()
    };
    // SAFETY: 登録済みのトレイアイコンを削除する。
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

fn show_tray_menu(hwnd: HWND) {
    let paused = APP_STATE.with(|cell| cell.borrow().as_ref().is_some_and(|s| s.paused));
    let pause_flag = if paused { MF_CHECKED } else { MF_UNCHECKED };
    let pause_label = to_wide(if paused { "再開" } else { "一時停止" });
    let settings_label = to_wide("設定...");
    let config_label = to_wide("設定ファイルを開く");
    let exit_label = to_wide("終了");

    // SAFETY: ポップアップメニューを構築してカーソル位置に表示し、終了後に破棄する。
    unsafe {
        let Ok(hmenu) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(
            hmenu,
            MF_STRING | pause_flag,
            MENU_CMD_TOGGLE_PAUSE,
            PCWSTR(pause_label.as_ptr()),
        );
        let _ = AppendMenuW(
            hmenu,
            MF_STRING,
            MENU_CMD_SETTINGS,
            PCWSTR(settings_label.as_ptr()),
        );
        let _ = AppendMenuW(
            hmenu,
            MF_STRING,
            MENU_CMD_OPEN_CONFIG,
            PCWSTR(config_label.as_ptr()),
        );
        let _ = AppendMenuW(hmenu, MF_STRING, MENU_CMD_EXIT, PCWSTR(exit_label.as_ptr()));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            hmenu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(hmenu);
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let is_taskbar_created = APP_STATE.with(|cell| {
        cell.borrow()
            .as_ref()
            .is_some_and(|s| s.taskbar_created_msg != 0 && msg == s.taskbar_created_msg)
    });
    if is_taskbar_created {
        let _ = add_tray_icon(hwnd);
        return LRESULT(0);
    }

    match msg {
        WM_TRAY_CALLBACK => {
            let event = lparam.0 as u32;
            if event == WM_RBUTTONUP || event == WM_LBUTTONUP {
                show_tray_menu(hwnd);
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let cmd = wparam.0 & 0xFFFF;
            match cmd {
                MENU_CMD_TOGGLE_PAUSE => {
                    let now_paused = APP_STATE.with(|cell| {
                        let mut borrow = cell.borrow_mut();
                        let Some(state) = borrow.as_mut() else {
                            return false;
                        };
                        state.paused = !state.paused;
                        state.paused
                    });
                    if now_paused {
                        hide_tooltip();
                        on_tooltip_hidden();
                        uninstall_mouse_hook();
                    } else {
                        install_mouse_hook();
                    }
                }
                MENU_CMD_SETTINGS => {
                    open_settings_dialog(hwnd);
                }
                MENU_CMD_OPEN_CONFIG => {
                    let info = APP_STATE.with(|cell| {
                        cell.borrow()
                            .as_ref()
                            .and_then(|s| s.config_path.clone().map(|p| (p, s.config.clone())))
                    });
                    if let Some((path, cfg)) = info {
                        if !path.exists() {
                            if let Err(err) = cfg.save_at(&path) {
                                eprintln!("Failed to recreate config.json: {err}");
                                return LRESULT(0);
                            }
                        }
                        let op = to_wide("open");
                        let file = to_wide(&path.to_string_lossy());
                        // SAFETY: ShellExecuteW でデフォルトエディタにより config.json を開く。
                        unsafe {
                            ShellExecuteW(
                                hwnd,
                                PCWSTR(op.as_ptr()),
                                PCWSTR(file.as_ptr()),
                                None,
                                None,
                                SW_SHOWNORMAL,
                            );
                        }
                    }
                }
                MENU_CMD_EXIT => {
                    // SAFETY: メッセージループを終了する。
                    unsafe { PostQuitMessage(0) };
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_HIDE_TOOLTIP => {
            hide_tooltip();
            LRESULT(0)
        }
        WM_SELECTION_DETECTED => {
            let x = wparam.0 as isize as i32;
            let y = lparam.0 as i32;
            if let Some(selected) = capture_selected_text() {
                let profiles_opt = APP_STATE.with(|cell| {
                    let mut borrow = cell.borrow_mut();
                    let state = borrow.as_mut()?;
                    if selected.is_empty() || selected == state.last_selected_text {
                        return None;
                    }
                    state.last_selected_text = selected.clone();
                    Some(state.profiles.clone())
                });
                if let Some(profiles) = profiles_opt {
                    if let Some(display) = format_display(&selected, &profiles) {
                        show_tooltip(&display, x, y);
                    }
                }
            }
            LRESULT(0)
        }
        WM_HOTKEY => {
            if wparam.0 as i32 == HOTKEY_DEMO_ID {
                let mut pt = POINT::default();
                // SAFETY: 現在のマウスカーソル座標を取得する。
                unsafe {
                    let _ = GetCursorPos(&mut pt);
                }
                let sample = "あ".repeat(142);
                if let Some(text) = format_display(&sample, &[CountProfile::Default]) {
                    show_tooltip(&text, pt.x, pt.y);
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            // SAFETY: ウィンドウ破棄時にメッセージループを終了する。
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => {
            // SAFETY: 未処理のメッセージをデフォルトプロシージャへ委譲する。
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
    }
}

unsafe extern "system" fn tooltip_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TIMER => {
            if wparam.0 == TOOLTIP_TIMER_ID {
                hide_tooltip();
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam.0 & 0xFFFF) as u32;
            let new_font = create_tooltip_font(new_dpi);
            APP_STATE.with(|cell| {
                if let Some(state) = cell.borrow_mut().as_mut() {
                    let old_font = std::mem::replace(&mut state.font, new_font);
                    // SAFETY: 古いフォントを解放する。
                    unsafe {
                        let _ = DeleteObject(HGDIOBJ(old_font.0));
                    }
                }
            });
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            // SAFETY: WM_PAINT の標準的な BeginPaint / EndPaint ペアで描画する。
            unsafe {
                let hdc = BeginPaint(hwnd, &mut ps);
                let mut rect = RECT::default();
                let _ = GetClientRect(hwnd, &mut rect);

                let (text, font, bg_brush) = APP_STATE.with(|cell| {
                    cell.borrow()
                        .as_ref()
                        .map(|s| (s.tooltip_text.clone(), s.font, s.bg_brush))
                        .unwrap_or_default()
                });

                if !bg_brush.is_invalid() {
                    FillRect(hdc, &rect, bg_brush);
                }

                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, COLORREF(0x00FF_FFFF));

                let old_font = SelectObject(hdc, HGDIOBJ(font.0));
                let mut wide = to_wide(&text);
                let wide_len = wide.len().saturating_sub(1);
                DrawTextW(
                    hdc,
                    &mut wide[..wide_len],
                    &mut rect,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );

                SelectObject(hdc, old_font);
                let _ = EndPaint(hwnd, &ps);
            }
            LRESULT(0)
        }
        _ => {
            // SAFETY: 未処理のメッセージをデフォルトプロシージャへ委譲する。
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
    }
}

fn apply_config(cfg: &Config) {
    let was_paused = APP_STATE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let Some(state) = borrow.as_mut() else {
            return false;
        };
        state.config = cfg.clone();
        state.paused = !cfg.enabled;
        state.min_drag_px = cfg.min_drag_distance;
        state.display_duration_ms = cfg.display_duration_ms as u32;
        state.offset_x = cfg.offset_x;
        state.offset_y = cfg.offset_y;
        state.profiles = cfg.parsed_profiles();
        state.paused
    });

    if was_paused {
        hide_tooltip();
        uninstall_mouse_hook();
    } else {
        install_mouse_hook();
    }
}

fn open_settings_dialog(parent_hwnd: HWND) {
    debug_log("open_settings_dialog: entered");
    let was_paused = APP_STATE.with(|cell| cell.borrow().as_ref().is_some_and(|s| s.paused));
    // ダイアログ表示中はグローバルマウスフックを外す
    uninstall_mouse_hook();

    // SAFETY: 既存プロセスのメインスレッド上でネイティブモーダルダイアログを表示する。
    unsafe {
        match GetModuleHandleW(None) {
            Ok(hinstance) => {
                let ret = DialogBoxParamW(
                    hinstance,
                    PCWSTR(IDD_SETTINGS as usize as *const u16),
                    parent_hwnd,
                    Some(settings_dlg_proc),
                    LPARAM(0),
                );
                let err = GetLastError();
                debug_log(&format!(
                    "DialogBoxParamW returned: ret={ret}, last_error={}",
                    err.0
                ));
                if ret == -1 {
                    eprintln!(
                        "DialogBoxParamW failed: ret={ret}, last_error={:?} (1812=ERROR_RESOURCE_DATA_NOT_FOUND, 1813=ERROR_RESOURCE_TYPE_NOT_FOUND, 1814=ERROR_RESOURCE_NAME_NOT_FOUND)",
                        err.0
                    );
                }
            }
            Err(err) => {
                debug_log(&format!("GetModuleHandleW failed: {err}"));
                eprintln!("GetModuleHandleW failed before DialogBoxParamW: {err}");
            }
        }
    }

    let now_paused = APP_STATE.with(|cell| cell.borrow().as_ref().is_some_and(|s| s.paused));
    if !was_paused && !now_paused {
        install_mouse_hook();
    }
}

fn create_message_font() -> Option<HFONT> {
    let mut ncm = NONCLIENTMETRICSW {
        cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    // SAFETY: システムの標準メッセージフォントを取得して HFONT を生成する。
    unsafe {
        if SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            ncm.cbSize,
            Some(&mut ncm as *mut _ as *mut std::ffi::c_void),
            Default::default(),
        )
        .is_ok()
        {
            let font = CreateFontIndirectW(&ncm.lfMessageFont);
            if !font.is_invalid() {
                return Some(font);
            }
        }
    }
    None
}

unsafe extern "system" fn set_child_font_proc(
    hwnd: HWND,
    lparam: LPARAM,
) -> windows::Win32::Foundation::BOOL {
    // SAFETY: EnumChildWindows から渡された有効な子ウィンドウにフォントを設定する。
    unsafe {
        let _ = SendMessageW(hwnd, WM_SETFONT, WPARAM(lparam.0 as usize), LPARAM(1));
    }
    windows::Win32::Foundation::BOOL(1)
}

fn populate_dialog_from_config(dlg: HWND, cfg: &Config) {
    let set_check = |id: i32, checked: bool| {
        let val = if checked {
            BST_CHECKED_VAL
        } else {
            BST_UNCHECKED_VAL
        };
        // SAFETY: ダイアログ内のチェックボックス状態を設定する。
        unsafe {
            let _ = SendDlgItemMessageW(dlg, id, BM_SETCHECK, WPARAM(val), LPARAM(0));
        }
    };

    set_check(IDC_ENABLED, cfg.enabled);
    set_check(
        IDC_PROF_DEFAULT,
        cfg.profiles.iter().any(|p| p == "default"),
    );
    set_check(IDC_PROF_XPOST, cfg.profiles.iter().any(|p| p == "x_post"));
    set_check(IDC_PROF_GENKO, cfg.profiles.iter().any(|p| p == "genko"));
    set_check(IDC_PROF_BYTES, cfg.profiles.iter().any(|p| p == "bytes"));
    set_check(
        IDC_PROF_NOSPACE,
        cfg.profiles.iter().any(|p| p == "no_space"),
    );
    set_check(
        IDC_PROF_READING,
        cfg.profiles.iter().any(|p| p == "reading"),
    );

    // SAFETY: ダイアログ内のエディットコントロールに文字列を設定する。
    unsafe {
        let _ = SetDlgItemTextW(
            dlg,
            IDC_DURATION,
            PCWSTR(to_wide(&cfg.display_duration_ms.to_string()).as_ptr()),
        );
        let _ = SetDlgItemTextW(
            dlg,
            IDC_OFFSET_X,
            PCWSTR(to_wide(&cfg.offset_x.to_string()).as_ptr()),
        );
        let _ = SetDlgItemTextW(
            dlg,
            IDC_OFFSET_Y,
            PCWSTR(to_wide(&cfg.offset_y.to_string()).as_ptr()),
        );
        let _ = SetDlgItemTextW(
            dlg,
            IDC_MIN_DRAG,
            PCWSTR(to_wide(&cfg.min_drag_distance.to_string()).as_ptr()),
        );
    }
}

fn read_dialog_to_config(dlg: HWND) -> Config {
    let default_cfg = Config::default();
    let is_checked = |id: i32| -> bool {
        // SAFETY: チェックボックスの状態を取得する。
        unsafe {
            SendDlgItemMessageW(dlg, id, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 as usize
                == BST_CHECKED_VAL
        }
    };
    let get_text = |id: i32| -> String {
        let mut buf = [0u16; 64];
        // SAFETY: エディットコントロールのテキストを取得する。
        let len = unsafe { GetDlgItemTextW(dlg, id, &mut buf) } as usize;
        String::from_utf16_lossy(&buf[..len])
    };

    let mut profiles = Vec::new();
    for (id, name) in [
        (IDC_PROF_DEFAULT, "default"),
        (IDC_PROF_XPOST, "x_post"),
        (IDC_PROF_GENKO, "genko"),
        (IDC_PROF_BYTES, "bytes"),
        (IDC_PROF_NOSPACE, "no_space"),
        (IDC_PROF_READING, "reading"),
    ] {
        if is_checked(id) {
            profiles.push(name.to_string());
        }
    }

    Config {
        enabled: is_checked(IDC_ENABLED),
        display_duration_ms: get_text(IDC_DURATION)
            .trim()
            .parse::<u64>()
            .unwrap_or(default_cfg.display_duration_ms),
        profiles,
        offset_x: get_text(IDC_OFFSET_X)
            .trim()
            .parse::<i32>()
            .unwrap_or(default_cfg.offset_x),
        offset_y: get_text(IDC_OFFSET_Y)
            .trim()
            .parse::<i32>()
            .unwrap_or(default_cfg.offset_y),
        min_drag_distance: get_text(IDC_MIN_DRAG)
            .trim()
            .parse::<i32>()
            .unwrap_or(default_cfg.min_drag_distance),
    }
    .sanitized()
}

unsafe extern "system" fn settings_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    _lparam: LPARAM,
) -> isize {
    match msg {
        WM_INITDIALOG => {
            debug_log("settings_dlg_proc: WM_INITDIALOG entered");
            if let Some(font) = create_message_font() {
                APP_STATE.with(|cell| {
                    if let Some(state) = cell.borrow_mut().as_mut() {
                        state.dlg_font = Some(font);
                    }
                });
                // SAFETY: ダイアログおよび全子コントロールにシステムメッセージフォントを設定する。
                unsafe {
                    let _ =
                        EnumChildWindows(hwnd, Some(set_child_font_proc), LPARAM(font.0 as isize));
                }
            }

            // SAFETY: スピナーとエディットを紐づけ、範囲を 500..60000 に設定する。
            unsafe {
                if let Ok(spin) = GetDlgItem(hwnd, IDC_DURATION_SPIN) {
                    if let Ok(buddy) = GetDlgItem(hwnd, IDC_DURATION) {
                        let _ =
                            SendMessageW(spin, UDM_SETBUDDY, WPARAM(buddy.0 as usize), LPARAM(0));
                    }
                    let _ = SendMessageW(spin, UDM_SETRANGE32, WPARAM(500), LPARAM(60_000));
                }
            }

            let cfg = APP_STATE.with(|cell| {
                cell.borrow()
                    .as_ref()
                    .map(|s| s.config.clone())
                    .unwrap_or_default()
            });
            populate_dialog_from_config(hwnd, &cfg);
            1
        }
        WM_COMMAND => {
            let cmd = (wparam.0 & 0xFFFF) as i32;
            match cmd {
                IDC_OK => {
                    let new_cfg = read_dialog_to_config(hwnd);
                    if let Err(err) = new_cfg.save() {
                        eprintln!("Failed to save config: {err}");
                    }
                    apply_config(&new_cfg);
                    // SAFETY: OK でダイアログを閉じる。
                    unsafe {
                        let _ = EndDialog(hwnd, IDC_OK as isize);
                    }
                    1
                }
                IDC_CANCEL => {
                    // SAFETY: キャンセルでダイアログを閉じる。
                    unsafe {
                        let _ = EndDialog(hwnd, IDC_CANCEL as isize);
                    }
                    1
                }
                IDC_RESET_DEFAULT => {
                    populate_dialog_from_config(hwnd, &Config::default());
                    1
                }
                _ => 0,
            }
        }
        WM_DESTROY => {
            APP_STATE.with(|cell| {
                if let Some(state) = cell.borrow_mut().as_mut() {
                    if let Some(font) = state.dlg_font.take() {
                        // SAFETY: ダイアログ用フォントを解放する。
                        unsafe {
                            let _ = DeleteObject(HGDIOBJ(font.0));
                        }
                    }
                }
            });
            0
        }
        _ => 0,
    }
}

fn debug_log(msg: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("mojimoji.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{msg}");
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn show_already_running_balloon(hwnd: HWND) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_INFO,
        dwInfoFlags: NIIF_INFO,
        ..Default::default()
    };

    let title = to_wide("mojimoji");
    let msg = to_wide("mojimoji は既に起動しています");
    let title_len = title.len().min(nid.szInfoTitle.len());
    let msg_len = msg.len().min(nid.szInfo.len());
    nid.szInfoTitle[..title_len].copy_from_slice(&title[..title_len]);
    nid.szInfo[..msg_len].copy_from_slice(&msg[..msg_len]);

    // SAFETY: トレイアイコンのバルーン通知で二重起動を知らせる。
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}
