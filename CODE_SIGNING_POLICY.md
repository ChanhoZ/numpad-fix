# 코드 서명 정책 (Code signing policy)

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

## 팀 역할 (Team roles)

이 프로젝트는 한 사람이 관리합니다.

- 커미터·리뷰어 (Committers and reviewers): [ChanhoZ](https://github.com/ChanhoZ)
- 서명 승인자 (Approvers): [ChanhoZ](https://github.com/ChanhoZ)

저장소 소유자가 아닌 사람이 보낸 변경(풀 리퀘스트)은 위 리뷰어가 검토한 뒤에만 합칩니다. 모든 서명 요청은 승인자가 직접 승인합니다.

## 무엇에 서명하나

- 이 저장소의 소스에서 GitHub Actions(`.github/workflows/build.yml`)가 빌드한 `numpad-fix.exe`에만 서명합니다.
- 서명은 `v*` 태그를 단 릴리스에서만 요청하고, 요청마다 승인자가 승인합니다.
- 다른 프로젝트의 바이너리에는 서명하지 않습니다.

## 개인정보 (Privacy policy)

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

이 프로그램은 사용자나 설치·운영하는 사람이 특별히 요청하지 않는 한, 어떤 정보도 다른 네트워크 시스템으로 보내지 않습니다. 네트워크 기능이 아예 없습니다.

## 시스템에 바꾸는 것

이 프로그램이 컴퓨터 설정에 손대는 것은 아래 두 가지뿐이고, 둘 다 README에 적혀 있습니다.

- **넘버락 상태** — 켜 둔 동안 넘버락을 꺼 둡니다. 끄거나 종료하면 켜기 직전 상태로 돌려놓습니다.
- **자동 시작 등록** — 트레이 메뉴의 「윈도우 시작 시 실행」을 사용자가 직접 체크했을 때만 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`에 `numpad-fix` 값을 씁니다. 체크를 풀면 지웁니다.
