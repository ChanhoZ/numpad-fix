; 넘패드고정 (numpad-fix)
; 넘패드를 항상 숫자 키로 쓰고, Shift+넘패드도 숫자 키 조합으로 보낸다.
;
; 왜 필요한가:
;   넘버락이 켜진 상태에서 Shift+넘패드를 누르면 Windows가 Shift를 몰래 떼고
;   넘패드를 방향키(End·↓·…)로 바꿔 보낸다. 그래서 게임(와우 등)에서
;   Shift+Num1 이 SHIFT-NUMPAD1 이 아니라 END 로 들어간다.
;
; 어떻게 고치나:
;   1) 넘버락을 항상 꺼 둔다 — 꺼져 있으면 Windows가 Shift를 건드리지 않는다.
;      NumLock 키를 눌러도 다시 켜지지 않는다.
;   2) 꺼진 넘패드가 보내는 방향키 신호를 가로채 원래 숫자 키로 바꿔 보낸다.
;      Shift·Ctrl·Alt 는 손가락이 누른 그대로 남는다.
;
; 트레이 아이콘 메뉴: 켜기/끄기(아이콘 더블클릭도 같다) · 윈도우 시작 시 실행 · 종료
; 끄거나 종료하면 넘버락을 시작 전 상태로 되돌린다.

#Requires AutoHotkey v2.0
#SingleInstance Force

;@Ahk2Exe-SetName 넘패드고정
;@Ahk2Exe-SetDescription 넘패드를 항상 숫자로, Shift+넘패드도 숫자 조합으로
;@Ahk2Exe-SetVersion 1.0.0

APP_NAME := "넘패드고정"
STARTUP_LINK := A_Startup "\" APP_NAME ".lnk"
MENU_ON := "켜짐"
MENU_STARTUP := "윈도우 시작 시 실행"

; 시작 전 넘버락 상태 — 끄거나 종료할 때 되돌린다
global OrigNumLock := GetKeyState("NumLock", "T")
global Enabled := false

; 넘버락이 꺼진 넘패드 키 이름 → 원래 숫자 키 (가상키 코드, 스캔코드)
NumMap := Map(
    "NumpadIns",   [0x60, 0x52],   ; 0
    "NumpadEnd",   [0x61, 0x4F],   ; 1
    "NumpadDown",  [0x62, 0x50],   ; 2
    "NumpadPgDn",  [0x63, 0x51],   ; 3
    "NumpadLeft",  [0x64, 0x4B],   ; 4
    "NumpadClear", [0x65, 0x4C],   ; 5
    "NumpadRight", [0x66, 0x4D],   ; 6
    "NumpadHome",  [0x67, 0x47],   ; 7
    "NumpadUp",    [0x68, 0x48],   ; 8
    "NumpadPgUp",  [0x69, 0x49],   ; 9
    "NumpadDel",   [0x6E, 0x53]    ; .
)

; AutoHotkey 의 Send 는 넘패드 키를 보낼 때 Shift 를 스스로 만지는 경우가 있어
; Windows 함수로 직접 보낸다
KeyDown(vk, sc, *) => DllCall("keybd_event", "UChar", vk, "UChar", sc, "UInt", 0, "UPtr", 0)
KeyUp(vk, sc, *)   => DllCall("keybd_event", "UChar", vk, "UChar", sc, "UInt", 2, "UPtr", 0)

; * = Shift 등 조합키를 누르고 있어도 걸린다 (빠뜨리면 Shift+넘패드에서 안 걸린다)
for name, v in NumMap {
    Hotkey "*" name,       KeyDown.Bind(v[1], v[2])
    Hotkey "*" name " up", KeyUp.Bind(v[1], v[2])
}

; ── 켜기·끄기 ─────────────────────────────────────────────

SetEnabled(on) {
    global Enabled
    Enabled := on
    if on {
        SetNumLockState "AlwaysOff"
        Suspend false
        A_TrayMenu.Check(MENU_ON)
        A_IconTip := APP_NAME " — 켜짐 (넘패드는 항상 숫자)"
    } else {
        Suspend true
        ; Always 고정을 풀고 시작 전 상태로 되돌린다 — NumLock 키가 다시 평소대로 동작한다
        SetNumLockState OrigNumLock ? "On" : "Off"
        A_TrayMenu.Uncheck(MENU_ON)
        A_IconTip := APP_NAME " — 꺼짐"
    }
}

ToggleEnabled(*) {
    SetEnabled(!Enabled)
}

; ── 윈도우 시작 시 실행 (시작프로그램 폴더의 바로가기) ─────────

StartupOn() => FileExist(STARTUP_LINK) != ""

RefreshStartupCheck() {
    if StartupOn()
        A_TrayMenu.Check(MENU_STARTUP)
    else
        A_TrayMenu.Uncheck(MENU_STARTUP)
}

ToggleStartup(*) {
    try {
        if StartupOn()
            FileDelete STARTUP_LINK
        else
            FileCreateShortcut A_ScriptFullPath, STARTUP_LINK, A_ScriptDir, , APP_NAME
    } catch as e {
        MsgBox "시작프로그램 설정을 바꾸지 못했습니다.`n`n" e.Message, APP_NAME, "Icon!"
    }
    RefreshStartupCheck()
}

; 실행 파일을 다른 폴더로 옮긴 뒤 실행하면, 바로가기가 옛 경로를 가리키지 않게 고쳐 둔다
if StartupOn() {
    try {
        FileGetShortcut STARTUP_LINK, &target
        if (target != A_ScriptFullPath)
            FileCreateShortcut A_ScriptFullPath, STARTUP_LINK, A_ScriptDir, , APP_NAME
    }
}

; ── 트레이 메뉴 ───────────────────────────────────────────

A_TrayMenu.Delete()
A_TrayMenu.Add(MENU_ON, ToggleEnabled)
A_TrayMenu.Add(MENU_STARTUP, ToggleStartup)
A_TrayMenu.Add()
A_TrayMenu.Add("종료", (*) => ExitApp())
A_TrayMenu.Default := MENU_ON      ; 아이콘 더블클릭 = 켜기/끄기
A_TrayMenu.ClickCount := 2

; 종료할 때 넘버락을 시작 전 상태로 되돌린다
OnExit((*) => SetNumLockState(OrigNumLock ? "On" : "Off"))

RefreshStartupCheck()
SetEnabled(true)
