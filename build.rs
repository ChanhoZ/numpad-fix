// exe 에 아이콘·버전 정보·매니페스트를 넣는다.
//
// 버전 번호는 Cargo.toml 한 곳에서만 정한다 — 여기서 그 값으로 .rc 파일을 만들어 컴파일한다.
// 리소스 컴파일러(rc.exe)는 Windows SDK 에 들어 있어서 MSVC 빌드(GitHub Actions)에서만 넣는다.
// SDK 가 없는 PC 에서 GNU 대상으로 빌드하면 리소스 없이 빌드된다(동작은 같고 exe 아이콘만 기본 모양).

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        println!("cargo:warning=MSVC 대상이 아니라 아이콘·버전 정보 리소스를 넣지 않습니다");
        return;
    }

    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let major = env::var("CARGO_PKG_VERSION_MAJOR").unwrap();
    let minor = env::var("CARGO_PKG_VERSION_MINOR").unwrap();
    let patch = env::var("CARGO_PKG_VERSION_PATCH").unwrap();
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    // rc 파일 안의 경로는 슬래시로 쓴다 — 백슬래시는 rc 문자열에서 이스케이프로 먹힌다
    let ico = root.join("assets/app.ico").display().to_string().replace('\\', "/");
    let manifest = root.join("assets/app.manifest").display().to_string().replace('\\', "/");

    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{ico}"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "FileDescription", "numpad-fix — keeps the numpad typing digits"
      VALUE "ProductName", "numpad-fix"
      VALUE "FileVersion", "{version}"
      VALUE "ProductVersion", "{version}"
      VALUE "OriginalFilename", "numpad-fix.exe"
      VALUE "InternalName", "numpad-fix"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    );
    let rc_path = out.join("app.rc");
    fs::write(&rc_path, rc).unwrap();
    embed_resource::compile(&rc_path, embed_resource::NONE)
        .manifest_required()
        .unwrap();
}
