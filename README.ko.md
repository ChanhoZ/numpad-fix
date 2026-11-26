# 넘패드고정 (numpad-fix)

[English](README.md) | **한국어**

넘패드를 **항상 숫자 키로** 쓰고, **Shift+넘패드도 숫자 키 조합**(`SHIFT-NUMPAD1` 등)으로 보내 주는 Windows용 작은 트레이 프로그램입니다. Rust로 만든 단독 실행 파일이라 따로 설치할 것이 없습니다.

**만든 계기:** 월드 오브 워크래프트를 하다가 착안했습니다. 와우에서 Shift+넘패드 단축키가 아무리 해도 걸리지 않고 `END`·`DOWN` 같은 방향키로 들어갔는데, 넘패드고정을 켜 두면 Shift+넘패드 조합을 다른 키처럼 단축키로 쓸 수 있습니다.

## 어떤 문제를 고치나

넘버락이 켜진 상태에서 Shift+넘패드를 누르면 Windows가 Shift를 몰래 떼고 넘패드를 방향키(End·↓·PgDn…)로 바꿔 보냅니다. 그래서 게임에서 Shift+Num1을 누르면 `SHIFT-NUMPAD1`이 아니라 `END`로 들어가고, 방향키에 걸어 둔 단축키와 부딪힙니다.

## 어떻게 고치나

1. 넘버락을 항상 꺼 둡니다. 꺼져 있으면 Windows가 Shift를 건드리지 않습니다. NumLock 키는 막고, 다른 프로그램이 켜면 곧 다시 끕니다.
2. 넘패드 키를 키보드 신호(스캔코드)로 알아보고 원래 숫자 키로 바꿔 보냅니다. Shift·Ctrl·Alt는 손가락이 누른 그대로 남습니다. 키보드의 전용 방향키·Home·End는 건드리지 않습니다.

키 하나를 누르면 키 하나가 나가는 1:1 바꾸기입니다. 매크로(키 하나로 여러 동작)는 없습니다.

## 쓰는 법

1. [Releases](../../releases)에서 `numpad-fix.exe`를 받아 원하는 폴더에 두고 실행합니다.
2. 작업표시줄 트레이에 아이콘이 생깁니다(파란색 = 켜짐, 회색 = 꺼짐). Windows 11에서는 처음에 숨긴 아이콘(`^`) 안에 들어갈 수 있으니, 끌어서 작업표시줄로 꺼내 두면 편합니다. 우클릭 메뉴:
   - **켜짐** — 켜기/끄기 (아이콘 더블클릭도 같습니다). 끄면 넘버락이 켜기 직전 상태로 돌아가고 NumLock 키가 평소대로 동작합니다.
   - **윈도우 시작 시 실행** — 체크하면 로그인할 때 자동으로 켜집니다(`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`에 등록).
   - **언어 (Language)** — 자동(Windows 표시 언어를 따름: 한국어 Windows면 한국어, 그 밖에는 영어), English, 한국어 중에서 고릅니다. English나 한국어를 고르면 `HKCU\Software\numpad-fix`에 저장되고, 자동을 고르면 다시 지워집니다.
   - **종료**
3. 자동 시작은 **마지막으로 실행한 exe 위치**를 따라갑니다. exe를 옮겼으면 새 위치에서 한 번 실행하세요. 반대로 다른 폴더의 exe를 시험 삼아 실행하면 자동 시작도 그쪽으로 바뀝니다.

## 알아 둘 점

- **넘버락 표시등은 켜 둔 동안 늘 꺼져 있습니다.** 그래도 넘패드는 숫자로 입력됩니다.
- **넘패드를 방향키·Home·End로 쓰던 기능은 켜 둔 동안 쓸 수 없습니다.** 필요할 때는 트레이에서 잠깐 끄세요.
- **화면을 잠그면 넘버락을 켜기 직전 상태로 돌려 둡니다.** 잠금 화면에서 넘패드로 PIN을 칠 수 있게 하려는 것이고, 잠금을 풀면 다시 끕니다.
- **관리자 권한으로 실행한 프로그램 창에서는 넘패드가 방향키로 들어갑니다.** Windows가 일반 프로그램이 관리자 창의 키 입력을 바꾸지 못하게 막기 때문입니다. 그런 창을 쓸 때는 트레이에서 잠깐 끄세요.
- **작업 관리자 등으로 강제 종료하면** 넘버락이 꺼진 채로 남습니다. NumLock 키를 한 번 누르면 돌아옵니다.
- **네트워크를 쓰지 않습니다.** 어떤 정보도 밖으로 보내지 않습니다.
- 게임사 정책에 대한 공식 보증은 아닙니다. 1:1 키 바꾸기는 일반적으로 허용되는 범위로 알려져 있습니다.

## 지우는 법

설치 과정이 없어서 지우는 것도 간단합니다.

1. 트레이 메뉴에서 **윈도우 시작 시 실행**의 체크를 풉니다(자동 시작 등록을 지웁니다).
2. **언어 (Language)** 에서 **자동**을 고릅니다. 저장해 둔 언어 설정을 지웁니다.
3. **종료**를 누릅니다. 넘버락이 켜기 직전 상태로 돌아갑니다.
4. `numpad-fix.exe` 파일을 지웁니다.

체크를 풀지 않고 exe부터 지웠다면, `Win+R` → `regedit` → `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`에서 `numpad-fix` 값을 지우세요. 작업 관리자의 「시작 앱」 탭에서 꺼도 됩니다. 언어 설정이 남아 있다면 `HKEY_CURRENT_USER\Software\numpad-fix` 키입니다.

## 코드 서명 정책 (Code signing policy)

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/). 팀 역할·서명 대상·개인정보 정책은 [`CODE_SIGNING_POLICY.md`](CODE_SIGNING_POLICY.md)(영문)에 있습니다.

## 직접 빌드하기

Rust(1.85 이상)와 Visual Studio C++ 빌드 도구, Windows SDK가 필요합니다. SDK의 리소스 컴파일러(`rc.exe`)를 못 찾으면 빌드가 실패합니다 — exe에 아이콘·버전 정보·매니페스트를 넣기 때문입니다.

```
cargo build --release
```

결과물은 `target/release/numpad-fix.exe`입니다. 릴리스 파일은 GitHub Actions가 이 저장소의 소스에서 그대로 빌드합니다(`.github/workflows/build.yml`). 릴리스에 함께 올라가는 `numpad-fix.exe.sha256`으로 받은 파일이 같은지 확인할 수 있습니다.

## 라이선스

MIT — `LICENSE` 파일을 보세요.
