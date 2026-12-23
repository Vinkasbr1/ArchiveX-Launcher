//! Metadados de versão do executável, compilados pelo Windows SDK.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/archivex.ico");
    println!("cargo:rerun-if-env-changed=PATH");
    println!("cargo:rerun-if-env-changed=ProgramFiles(x86)");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let versao = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let partes: Vec<u32> = versao.split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect();
    let numero = |i: usize| partes.get(i).copied().unwrap_or(0);
    let (a, b, c) = (numero(0), numero(1), numero(2));
    let saida = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());
    let rc = saida.join("archivex.rc");
    let ico_abs = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default())
        .join("assets")
        .join("archivex.ico");
    let ico_line = if ico_abs.is_file() {
        format!("1 ICON \"{}\"\n", ico_abs.display().to_string().replace('\\', "\\\\"))
    } else {
        String::new()
    };
    // Só ASCII no .rc (o rc.exe lê na página de código do sistema).
    let texto = format!(
        r#"{ico_line}1 VERSIONINFO
FILEVERSION {a},{b},{c},0
PRODUCTVERSION {a},{b},{c},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "041604B0"
    BEGIN
      VALUE "CompanyName", "ArchiveX"
      VALUE "FileDescription", "ArchiveX Launcher"
      VALUE "FileVersion", "{versao}"
      VALUE "InternalName", "ArchiveX"
      VALUE "LegalCopyright", "GPL-3.0-or-later"
      VALUE "OriginalFilename", "ArchiveX.exe"
      VALUE "ProductName", "ArchiveX"
      VALUE "ProductVersion", "{versao}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0416, 1200
  END
END
"#
    );
    if std::fs::write(&rc, texto).is_err() {
        return;
    }
    let res = saida.join("archivex.res");
    let Some(compilador) = achar_rc() else {
        println!("cargo:warning=rc.exe (Windows SDK) não encontrado: o executável sai sem metadados de versão");
        return;
    };
    let ok = Command::new(&compilador).arg("/nologo").arg("/fo").arg(&res).arg(&rc).status().is_ok_and(|s| s.success());
    if ok {
        println!("cargo:rustc-link-arg-bins={}", res.display());
    } else {
        println!("cargo:warning=o rc.exe falhou: o executável sai sem metadados de versão");
    }
}

/// O rc.exe do PATH (o vcvars64 põe) ou o do Windows SDK mais novo instalado.
fn achar_rc() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let programas = std::env::var_os("ProgramFiles(x86)")?;
    let base = Path::new(&programas).join("Windows Kits").join("10").join("bin");
    let mut versoes: Vec<PathBuf> = std::fs::read_dir(base)
        .ok()?
        .flatten()
        .map(|e| e.path().join("x64").join("rc.exe"))
        .filter(|p| p.is_file())
        .collect();
    versoes.sort();
    versoes.pop()
}
