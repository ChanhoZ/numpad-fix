//! 넘패드고정 (numpad-fix)
//!
//! 넘패드를 항상 숫자 키로 쓰고, Shift+넘패드도 숫자 키 조합으로 보낸다.
//!
//! 왜 필요한가:
//!   넘버락이 켜진 상태에서 Shift+넘패드를 누르면 Windows 가 Shift 를 몰래 떼고
//!   넘패드를 방향키(End·↓·…)로 바꿔 보낸다. 그래서 게임(와우 등)에서
//!   Shift+Num1 이 SHIFT-NUMPAD1 이 아니라 END 로 들어간다.
//!
//! 어떻게 고치나:
//!   1) 넘버락을 항상 꺼 둔다 — 꺼져 있으면 Windows 가 Shift 를 건드리지 않는다.
//!      NumLock 키는 막고, 다른 경로로 켜지면 타이머가 다시 끈다.
//!      화면을 잠그면 잠금 화면에서 넘패드로 PIN 을 칠 수 있게 원래 상태로 돌려 둔다.
//!   2) 저수준 키보드 훅으로 넘패드 키를 스캔코드로 알아보고, 원래 숫자 키
//!      (VK_NUMPAD0~9, VK_DECIMAL)로 바꿔 보낸다. Shift·Ctrl·Alt 는 그대로 남는다.
//!      전용 방향키·Home·End 는 확장 키라서 건드리지 않는다.
//!
//! 스레드:
//!   - 훅 스레드: 훅을 걸고 메시지만 돈다. 다른 일을 하지 않는다 — 훅 콜백이 늦으면
//!     Windows 가 훅을 알림 없이 떼어 내므로(LowLevelHooksTimeout), 트레이 처리와 떨어뜨린다.
//!   - 주 스레드: 트레이 아이콘·메뉴·타이머·잠금 알림.

#![windows_subsystem = "windows"]

use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicU32, Ordering::Relaxed};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "numpad-fix";
/// 설정 저장 자리 — 지금은 언어 설정 하나뿐이다
const SETTINGS_KEY: &str = r"Software\numpad-fix";
const LANG_VALUE: &str = "Language";
const MUTEX_NAME: &str = "Local\\numpad-fix-single-instance";

/// 우리가 보낸 키에 다는 표식 — 훅이 자기가 보낸 키를 다시 바꾸지 않게 한다.
/// 「주입됨」 플래그로 가르지 않는 이유: 화상 키보드·원격 도구가 보낸 넘패드 키는 바꿔야 한다.
const MARK: usize = 0x4E55_4D50; // "NUMP"

const WM_TRAY: u32 = WM_APP + 1;
const TIMER_NUMLOCK: usize = 1;
const TIMER_TRAY_RETRY: usize = 2;
const TIMER_REHOOK: usize = 3;
/// 훅을 다시 거는 주기 — 시스템이 떼어 버렸어도 이 시간 안에 되살아난다
const REHOOK_MS: u32 = 15_000;
const NUMLOCK_CHECK_MS: u32 = 500;
const TRAY_RETRY_MS: u32 = 2000;
/// 넘버락을 바꾼 직후에는 이만큼 다시 바꾸지 않는다 — 상태를 늦게 읽어 왔다 갔다 하는 것을 막는다
const NUMLOCK_SETTLE: Duration = Duration::from_secs(2);

const ID_TOGGLE: usize = 1;
const ID_STARTUP: usize = 2;
const ID_EXIT: usize = 3;
const ID_LANG_AUTO: usize = 10;
const ID_LANG_EN: usize = 11;
const ID_LANG_KO: usize = 12;

static TRAY_ON_PNG: &[u8] = include_bytes!("../assets/tray-on.png");
static TRAY_OFF_PNG: &[u8] = include_bytes!("../assets/tray-off.png");

/// 넘패드 키 11개: (스캔코드, 보낼 가상키). 스캔코드는 넘버락 상태와 상관없이 같다.
const NUMPAD: [(u32, u16); 11] = [
    (0x52, VK_NUMPAD0),
    (0x4F, VK_NUMPAD1),
    (0x50, VK_NUMPAD2),
    (0x51, VK_NUMPAD3),
    (0x4B, VK_NUMPAD4),
    (0x4C, VK_NUMPAD5),
    (0x4D, VK_NUMPAD6),
    (0x47, VK_NUMPAD7),
    (0x48, VK_NUMPAD8),
    (0x49, VK_NUMPAD9),
    (0x53, VK_DECIMAL),
];

static ENABLED: AtomicBool = AtomicBool::new(false);
/// 화면이 잠겨 있는 동안 — 넘버락을 건드리지 않는다
static LOCKED: AtomicBool = AtomicBool::new(false);
/// 켜기 직전의 넘버락 상태 — 끄거나 종료하거나 화면을 잠글 때 되돌린다
static ORIG_NUMLOCK: AtomicBool = AtomicBool::new(false);
/// 우리가 숫자 키로 「눌림」을 보낸 넘패드 키. 「뗌」도 숫자 키로 짝지어 보낸다.
static HELD: [AtomicBool; 11] = [const { AtomicBool::new(false) }; 11];
/// 바꾸지 않고 그대로 통과시킨 「눌림」 — 꺼 둔 동안 누른 키. 뗌도 그대로 통과시킨다.
static PASSED: [AtomicBool; 11] = [const { AtomicBool::new(false) }; 11];
/// 지금 훅을 들고 있는 스레드 (스레드 ID, 핸들)
static HOOK_THREAD: Mutex<Option<(u32, JoinHandle<()>)>> = Mutex::new(None);
static ICON_ON: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(null_mut());
static ICON_OFF: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(null_mut());
static WM_TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static TRAY_ADDED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// 주 스레드에서 마지막으로 넘버락을 바꾼 때
    static LAST_NUMLOCK_TOGGLE: Cell<Option<Instant>> = const { Cell::new(None) };
}

// ── 언어 ─────────────────────────────────────────────────
//
// 기본은 Windows 표시 언어를 따른다(한국어면 한국어, 그 밖에는 영어).
// 트레이 메뉴에서 고르면 HKCU\Software\numpad-fix 의 Language 값에 저장한다.

const LANG_AUTO: u8 = 0;
const LANG_EN: u8 = 1;
const LANG_KO: u8 = 2;
/// 사용자가 고른 언어 설정 (자동·영어·한국어)
static LANG_SETTING: AtomicU8 = AtomicU8::new(LANG_AUTO);

fn system_is_korean() -> bool {
    // LANGID 의 아래 10비트가 기본 언어 — 0x12 가 한국어
    unsafe { GetUserDefaultUILanguage() & 0x3ff == 0x12 }
}

fn korean() -> bool {
    match LANG_SETTING.load(Relaxed) {
        LANG_EN => false,
        LANG_KO => true,
        _ => system_is_korean(),
    }
}

/// 화면에 보이는 문구
#[derive(Clone, Copy)]
enum Msg {
    AppName,
    TipOn,
    TipOff,
    MenuOn,
    MenuStartup,
    MenuLanguage,
    LangAuto,
    MenuExit,
    AlreadyRunning,
    StartupFailed,
    HookFailed,
}

fn t(m: Msg) -> &'static str {
    use Msg::*;
    if korean() {
        match m {
            AppName => "넘패드고정",
            TipOn => "넘패드고정 — 켜짐 (넘패드는 항상 숫자)",
            TipOff => "넘패드고정 — 꺼짐",
            MenuOn => "켜짐",
            MenuStartup => "윈도우 시작 시 실행",
            MenuLanguage => "언어 (Language)",
            LangAuto => "자동 (Windows 언어)",
            MenuExit => "종료",
            AlreadyRunning => "이미 실행 중입니다. 작업표시줄 트레이(숨긴 아이콘 ^ 포함)의 아이콘을 확인해 주세요.",
            StartupFailed => "시작프로그램 설정을 바꾸지 못했습니다.",
            HookFailed => "키보드 훅을 걸지 못했습니다. 프로그램을 종료합니다.",
        }
    } else {
        match m {
            AppName => "numpad-fix",
            TipOn => "numpad-fix — On (numpad always types digits)",
            TipOff => "numpad-fix — Off",
            MenuOn => "On",
            MenuStartup => "Run at Windows startup",
            MenuLanguage => "Language (언어)",
            LangAuto => "Automatic (Windows language)",
            MenuExit => "Exit",
            AlreadyRunning => "numpad-fix is already running. Look for its icon in the system tray (including hidden icons ^).",
            StartupFailed => "Could not change the startup setting.",
            HookFailed => "Could not install the keyboard hook. The program will exit.",
        }
    }
}

fn load_lang_setting() {
    let v = match reg_get_sz(SETTINGS_KEY, LANG_VALUE).as_deref() {
        Some("en") => LANG_EN,
        Some("ko") => LANG_KO,
        _ => LANG_AUTO,
    };
    LANG_SETTING.store(v, Relaxed);
}

fn save_lang_setting(v: u8) {
    LANG_SETTING.store(v, Relaxed);
    // 저장에 실패해도 이번 실행에는 바뀐 언어로 보인다 — 다음 실행에 기본으로 돌아갈 뿐이라 알리지 않는다
    match v {
        LANG_EN => {
            reg_set_sz(SETTINGS_KEY, LANG_VALUE, "en");
        }
        LANG_KO => {
            reg_set_sz(SETTINGS_KEY, LANG_VALUE, "ko");
        }
        _ => {
            // 「자동」은 기본값이라 저장하지 않는다 — 값과, 비었으면 설정 키까지 지워 아무것도 남기지 않는다
            let key = wide(SETTINGS_KEY);
            let name = wide(LANG_VALUE);
            unsafe {
                RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr());
                RegDeleteKeyW(HKEY_CURRENT_USER, key.as_ptr()); // 하위 키가 있으면 지워지지 않는다
            }
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// 고정 길이 UTF-16 칸(트레이 툴팁 등)에 문자열을 채운다
fn fill_wide(dst: &mut [u16], s: &str) {
    let mut i = 0;
    for c in s.encode_utf16() {
        if i + 1 >= dst.len() {
            break;
        }
        dst[i] = c;
        i += 1;
    }
    dst[i] = 0;
}

fn message_box(hwnd: HWND, text: &str, icon: MESSAGEBOX_STYLE) {
    let text = wide(text);
    let title = wide(t(Msg::AppName));
    unsafe {
        MessageBoxW(hwnd, text.as_ptr(), title.as_ptr(), icon);
    }
}

// ── 키 보내기 ────────────────────────────────────────────

/// 키 하나를 보낸다. 보냈으면 true (관리자 창 등에 막히면 false)
fn send_key(vk: u16, scan: u16, up: bool, extended: bool) -> bool {
    let mut flags = if up { KEYEVENTF_KEYUP } else { 0 };
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: MARK },
        },
    };
    unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) == 1 }
}

/// 넘버락이 켜져 있는가.
/// 새 스레드에서 읽는다 — GetKeyState 는 「그 스레드가 키 메시지를 읽은 시점」의 값이라,
/// 키 메시지를 받지 않는 주 스레드에서 읽으면 낡은 값일 수 있다. 새 스레드는 현재 값으로 시작한다.
fn numlock_on() -> bool {
    std::thread::spawn(|| unsafe { GetKeyState(VK_NUMLOCK as i32) & 1 != 0 })
        .join()
        .unwrap_or(false)
}

/// 넘버락을 원하는 상태로 맞춘다. force=false 면 방금 바꾼 지 얼마 안 됐을 때 건너뛴다.
fn set_numlock(on: bool, force: bool) {
    if !force {
        let recent = LAST_NUMLOCK_TOGGLE.with(|t| t.get().is_some_and(|i| i.elapsed() < NUMLOCK_SETTLE));
        if recent {
            return;
        }
    }
    if numlock_on() != on {
        // NumLock 은 확장 키(스캔코드 0x45 + 확장 플래그)로 보낸다 — Pause 와 헷갈리지 않게
        send_key(VK_NUMLOCK, 0x45, false, true);
        send_key(VK_NUMLOCK, 0x45, true, true);
        LAST_NUMLOCK_TOGGLE.with(|t| t.set(Some(Instant::now())));
    }
}

/// 우리가 눌러 둔 숫자 키를 전부 뗀다 (종료할 때)
fn release_held() {
    for (i, held) in HELD.iter().enumerate() {
        if held.swap(false, Relaxed) {
            let (sc, vk) = NUMPAD[i];
            send_key(vk, sc as u16, true, false);
        }
    }
}

// ── 키보드 훅 (훅 스레드) ─────────────────────────────────

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        // 우리가 보낸 키는 건드리지 않는다
        if k.dwExtraInfo != MARK {
            let injected = k.flags & LLKHF_INJECTED != 0;
            let extended = k.flags & LLKHF_EXTENDED != 0;
            let up = k.flags & LLKHF_UP != 0;

            // NumLock 키는 켜 둔 동안 아무 일도 안 한다 (사람이 누른 것만 막는다)
            if k.vkCode == VK_NUMLOCK as u32 && !injected && ENABLED.load(Relaxed) {
                return 1;
            }
            if !extended {
                if let Some(i) = NUMPAD.iter().position(|&(sc, _)| sc == k.scanCode) {
                    let (sc, vk) = NUMPAD[i];
                    if up {
                        if HELD[i].swap(false, Relaxed) {
                            // 숫자 키로 보낸 눌림의 짝 — 뗌도 숫자 키로
                            if send_key(vk, sc as u16, true, false) {
                                return 1;
                            }
                        } else {
                            // 그대로 통과시킨 눌림의 짝 — 뗌도 그대로
                            PASSED[i].store(false, Relaxed);
                        }
                    } else if PASSED[i].load(Relaxed) {
                        // 꺼 둔 동안 눌러 놓은 키의 자동 반복 — 뗄 때까지 그대로 통과
                    } else if ENABLED.load(Relaxed) {
                        // 보내기에 실패하면(관리자 창 등) 원래 키를 막지 않는다 — 키가 사라지지 않게
                        if send_key(vk, sc as u16, false, false) {
                            HELD[i].store(true, Relaxed);
                            return 1;
                        }
                    } else {
                        PASSED[i].store(true, Relaxed);
                    }
                }
            }
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) }
}

/// 훅을 건 스레드를 하나 띄운다. 훅을 못 걸었으면 None
fn spawn_hook_thread() -> Option<(u32, JoinHandle<()>)> {
    let (tx, rx) = std::sync::mpsc::channel::<Option<u32>>();
    let handle = std::thread::spawn(move || unsafe {
        // 바쁠 때도 훅이 제시간에 답하게 우선순위를 올린다 — 이 스레드는 키가 올 때만 깨어난다
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        let mut msg: MSG = std::mem::zeroed();
        // 메시지 큐를 확실히 만들어 둔다 — 없으면 끝내라는 WM_QUIT 을 못 받는다
        PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
        let hinst = GetModuleHandleW(null());
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hinst, 0);
        if hook.is_null() {
            let _ = tx.send(None);
            return;
        }
        let _ = tx.send(Some(GetCurrentThreadId()));
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(hook);
    });
    match rx.recv() {
        Ok(Some(id)) => Some((id, handle)),
        _ => {
            let _ = handle.join();
            None
        }
    }
}

/// 훅 스레드에 끝내라고 알리고 끝날 때까지 기다린다.
/// 알림을 끝내 못 보내면 기다리지 않고 놓아 준다 — 주 스레드가 영영 멈추는 것보다 낫다
fn quit_hook_thread(t: (u32, JoinHandle<()>)) {
    for _ in 0..5 {
        if unsafe { PostThreadMessageW(t.0, WM_QUIT, 0, 0) } != 0 {
            let _ = t.1.join();
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// 훅을 (다시) 건다. 새 훅을 먼저 걸고 옛 훅을 뗀다 — 그 사이 키가 빠지지 않게.
/// 새 훅이 체인 맨 앞에 붙어 넘패드 키를 먼저 바꿔 버리므로 둘이 겹쳐도 두 번 바뀌지 않는다.
///
/// 다시 거는 이유: Windows 7 이후로는 저수준 훅이 제시간(LowLevelHooksTimeout)에
/// 답하지 못하면 시스템이 그 훅을 **알리지 않고 떼어 버린다**. 로그인 직후처럼 PC 가
/// 바쁠 때 한 번 늦으면, 넘버락만 꺼진 채 넘패드가 방향키로 들어오는 상태가 된다
/// (2026-12-01 재부팅 뒤 실제로 났다). 떼어졌는지 알 방법이 없으므로 주기적으로 다시 건다.
/// 훅을 못 걸었으면 false — 옛 훅이 있었으면 그대로 둔다
fn install_hook() -> bool {
    let Some(new) = spawn_hook_thread() else {
        return false;
    };
    let old = HOOK_THREAD.lock().unwrap().replace(new);
    if let Some(old) = old {
        quit_hook_thread(old);
    }
    true
}

fn stop_hook_thread() {
    let old = HOOK_THREAD.lock().unwrap().take();
    if let Some(old) = old {
        quit_hook_thread(old);
    }
}

// ── 윈도우 시작 시 실행 (HKCU\...\Run) ──────────────────────

fn exe_command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\"", exe.display()))
}

fn startup_value() -> Option<String> {
    reg_get_sz(RUN_KEY, RUN_VALUE)
}

/// HKCU 아래 문자열 값을 읽는다. 없으면 None
fn reg_get_sz(subkey: &str, value: &str) -> Option<String> {
    let key = wide(subkey);
    let name = wide(value);
    let mut buf = [0u16; 1024];
    let mut len = (buf.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if rc != ERROR_SUCCESS {
        return None;
    }
    let n = (len as usize / 2).min(buf.len());
    // 첫 NUL 에서 자른다
    let end = buf[..n].iter().position(|&c| c == 0).unwrap_or(n);
    Some(String::from_utf16_lossy(&buf[..end]))
}

/// HKCU 아래 문자열 값을 쓴다. 키가 없으면 만든다
fn reg_set_sz(subkey: &str, value: &str, data: &str) -> bool {
    let key = wide(subkey);
    let name = wide(value);
    let data = wide(data);
    let rc = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            REG_SZ,
            data.as_ptr().cast(),
            (data.len() * 2) as u32,
        )
    };
    rc == ERROR_SUCCESS
}

fn set_startup(on: bool) -> bool {
    if on {
        let Some(cmd) = exe_command() else { return false };
        reg_set_sz(RUN_KEY, RUN_VALUE, &cmd)
    } else {
        let key = wide(RUN_KEY);
        let name = wide(RUN_VALUE);
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) == ERROR_SUCCESS }
    }
}

// ── 트레이 (주 스레드) ────────────────────────────────────

fn load_png_icon(png: &[u8]) -> HICON {
    unsafe {
        let size = GetSystemMetrics(SM_CXSMICON);
        let icon = CreateIconFromResourceEx(png.as_ptr(), png.len() as u32, TRUE, 0x0003_0000, size, size, LR_DEFAULTCOLOR);
        if icon.is_null() { LoadIconW(null_mut(), IDI_APPLICATION) } else { icon }
    }
}

fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid
}

/// 트레이 아이콘을 올리거나 고친다. 처음 올리기에 실패하면(로그인 직후 탐색기가 바쁠 때 등) 다시 시도한다.
fn tray_update(hwnd: HWND, add: bool) {
    let on = ENABLED.load(Relaxed);
    let mut nid = tray_data(hwnd);
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = if on { ICON_ON.load(Relaxed) } else { ICON_OFF.load(Relaxed) };
    fill_wide(&mut nid.szTip, t(if on { Msg::TipOn } else { Msg::TipOff }));
    unsafe {
        if add || !TRAY_ADDED.load(Relaxed) {
            if Shell_NotifyIconW(NIM_ADD, &nid) != 0 {
                TRAY_ADDED.store(true, Relaxed);
                KillTimer(hwnd, TIMER_TRAY_RETRY);
            } else {
                TRAY_ADDED.store(false, Relaxed);
                SetTimer(hwnd, TIMER_TRAY_RETRY, TRAY_RETRY_MS, None);
            }
        } else {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }
}

fn tray_remove(hwnd: HWND) {
    let nid = tray_data(hwnd);
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
    TRAY_ADDED.store(false, Relaxed);
}

fn set_enabled(hwnd: HWND, on: bool) {
    if on && !ENABLED.load(Relaxed) {
        // 켜기 직전 상태를 기억해 둔다 — 끌 때 이 상태로 되돌린다
        ORIG_NUMLOCK.store(numlock_on(), Relaxed);
    }
    ENABLED.store(on, Relaxed);
    if !LOCKED.load(Relaxed) {
        if on {
            // 켤 때마다 훅도 새로 건다 — 트레이에서 껐다 켜면 떼어진 훅이 바로 되살아난다
            // (시작할 때는 main 이 건 직후라 한 번 더 걸게 되지만 해롭지 않다)
            install_hook();
            set_numlock(false, true);
        } else {
            // 끄면 넘버락을 켜기 전 상태로 되돌린다 — NumLock 키도 다시 평소대로 동작한다
            set_numlock(ORIG_NUMLOCK.load(Relaxed), true);
        }
    }
    tray_update(hwnd, false);
}

fn show_menu(hwnd: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        let checked = |b: bool| if b { MF_CHECKED } else { MF_UNCHECKED };
        let t_toggle = wide(t(Msg::MenuOn));
        let t_startup = wide(t(Msg::MenuStartup));
        let t_language = wide(t(Msg::MenuLanguage));
        let t_exit = wide(t(Msg::MenuExit));
        // 언어 하위 메뉴 — 언어 이름은 그 언어로 쓴다(어느 언어로 보고 있든 찾을 수 있게)
        let t_auto = wide(t(Msg::LangAuto));
        let t_en = wide("English");
        let t_ko = wide("한국어");
        let lang_menu = CreatePopupMenu();
        AppendMenuW(lang_menu, MF_STRING, ID_LANG_AUTO, t_auto.as_ptr());
        AppendMenuW(lang_menu, MF_STRING, ID_LANG_EN, t_en.as_ptr());
        AppendMenuW(lang_menu, MF_STRING, ID_LANG_KO, t_ko.as_ptr());
        // 고른 항목에 동그라미 표시 — 문서에 있는 방법(CheckMenuRadioItem)으로 단다
        let cur_id = match LANG_SETTING.load(Relaxed) {
            LANG_EN => ID_LANG_EN,
            LANG_KO => ID_LANG_KO,
            _ => ID_LANG_AUTO,
        };
        CheckMenuRadioItem(lang_menu, ID_LANG_AUTO as u32, ID_LANG_KO as u32, cur_id as u32, MF_BYCOMMAND);

        AppendMenuW(menu, MF_STRING | checked(ENABLED.load(Relaxed)), ID_TOGGLE, t_toggle.as_ptr());
        AppendMenuW(menu, MF_STRING | checked(startup_value().is_some()), ID_STARTUP, t_startup.as_ptr());
        AppendMenuW(menu, MF_STRING | MF_POPUP, lang_menu as usize, t_language.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, ID_EXIT, t_exit.as_ptr());
        SetMenuDefaultItem(menu, ID_TOGGLE as u32, FALSE as u32);

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        // 메뉴 바깥을 누르면 닫히게 하는 공식 요령: 앞으로 가져온 뒤 띄우고, 끝나면 빈 메시지
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu); // 붙어 있는 하위 메뉴도 함께 지워진다

        match cmd as usize {
            ID_TOGGLE => set_enabled(hwnd, !ENABLED.load(Relaxed)),
            ID_STARTUP => {
                let want = startup_value().is_none();
                if !set_startup(want) {
                    message_box(hwnd, t(Msg::StartupFailed), MB_ICONWARNING);
                }
            }
            id @ (ID_LANG_AUTO | ID_LANG_EN | ID_LANG_KO) => {
                save_lang_setting(match id {
                    ID_LANG_EN => LANG_EN,
                    ID_LANG_KO => LANG_KO,
                    _ => LANG_AUTO,
                });
                tray_update(hwnd, false); // 툴팁을 새 언어로
            }
            ID_EXIT => {
                DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

fn cleanup(hwnd: HWND) {
    // 훅을 먼저 멈춘 뒤 눌린 키를 뗀다 — 순서가 바뀌면 그 사이 들어온 키가 다시 눌림으로 남는다
    stop_hook_thread();
    release_held();
    let was_enabled = ENABLED.swap(false, Relaxed);
    if was_enabled && !LOCKED.load(Relaxed) {
        set_numlock(ORIG_NUMLOCK.load(Relaxed), true);
    }
    tray_remove(hwnd);
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TRAY => {
            match lparam as u32 {
                WM_RBUTTONUP | WM_CONTEXTMENU => show_menu(hwnd),
                WM_LBUTTONDBLCLK => set_enabled(hwnd, !ENABLED.load(Relaxed)),
                _ => {}
            }
            0
        }
        WM_TIMER if wparam == TIMER_NUMLOCK => {
            // 다른 프로그램 등 훅 밖에서 넘버락이 켜지면 다시 끈다
            if ENABLED.load(Relaxed) && !LOCKED.load(Relaxed) {
                set_numlock(false, false);
            }
            0
        }
        WM_TIMER if wparam == TIMER_REHOOK => {
            if ENABLED.load(Relaxed) && !LOCKED.load(Relaxed) {
                install_hook();
            }
            0
        }
        WM_TIMER if wparam == TIMER_TRAY_RETRY => {
            tray_update(hwnd, true);
            0
        }
        WM_WTSSESSION_CHANGE => {
            match wparam as u32 {
                WTS_SESSION_LOCK => {
                    // 잠금 화면에는 훅이 닿지 않는다 — 넘패드로 PIN 을 칠 수 있게 넘버락을 원래대로
                    LOCKED.store(true, Relaxed);
                    if ENABLED.load(Relaxed) {
                        set_numlock(ORIG_NUMLOCK.load(Relaxed), true);
                    }
                }
                WTS_SESSION_UNLOCK => {
                    LOCKED.store(false, Relaxed);
                    if ENABLED.load(Relaxed) {
                        install_hook();
                        set_numlock(false, true);
                    }
                }
                _ => {}
            }
            0
        }
        WM_ENDSESSION if wparam != 0 => {
            cleanup(hwnd);
            0
        }
        WM_DESTROY => {
            cleanup(hwnd);
            unsafe { PostQuitMessage(0) };
            0
        }
        _ if msg != 0 && msg == WM_TASKBAR_CREATED.load(Relaxed) => {
            // 탐색기가 다시 시작되면 트레이 아이콘을 다시 올린다
            tray_update(hwnd, true);
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn main() {
    unsafe {
        // 한 번에 하나만 돈다. 관리자 권한으로 먼저 뜬 쪽의 뮤텍스는 일반 권한에서 열지 못해
        // NULL + ERROR_ACCESS_DENIED 가 오는데, 그것도 「이미 실행 중」이다.
        let mutex_name = wide(MUTEX_NAME);
        let mutex = CreateMutexW(null(), FALSE, mutex_name.as_ptr());
        let err = GetLastError();
        load_lang_setting();
        if mutex.is_null() || err == ERROR_ALREADY_EXISTS {
            message_box(null_mut(), t(Msg::AlreadyRunning), MB_ICONINFORMATION);
            return;
        }

        let hinst = GetModuleHandleW(null());
        let class = wide("numpad-fix-window");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst,
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        let title = wide("numpad-fix");
        // 보이지 않는 창 — 트레이 메시지·타이머·잠금 알림을 받는 자리
        let hwnd = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), hinst, null());
        if hwnd.is_null() {
            return;
        }

        let tb = wide("TaskbarCreated");
        let tb_msg = RegisterWindowMessageW(tb.as_ptr());
        WM_TASKBAR_CREATED.store(tb_msg, Relaxed);
        // 관리자 권한으로 돌 때도 탐색기의 「작업표시줄 다시 생김」 알림을 받게 한다
        ChangeWindowMessageFilterEx(hwnd, tb_msg, MSGFLT_ALLOW, null_mut());
        ICON_ON.store(load_png_icon(TRAY_ON_PNG), Relaxed);
        ICON_OFF.store(load_png_icon(TRAY_OFF_PNG), Relaxed);

        // 실행 파일을 옮긴 뒤 실행하면, 자동 시작 항목이 옛 경로를 가리키지 않게 고친다
        if let (Some(v), Some(cmd)) = (startup_value(), exe_command()) {
            if !v.eq_ignore_ascii_case(&cmd) {
                set_startup(true);
            }
        }

        if !install_hook() {
            message_box(hwnd, t(Msg::HookFailed), MB_ICONERROR);
            DestroyWindow(hwnd);
            return;
        }

        WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        tray_update(hwnd, true);
        set_enabled(hwnd, true);
        SetTimer(hwnd, TIMER_NUMLOCK, NUMLOCK_CHECK_MS, None);
        SetTimer(hwnd, TIMER_REHOOK, REHOOK_MS, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CloseHandle(mutex);
    }
}
