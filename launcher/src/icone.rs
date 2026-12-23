//! Atalhos do lançador na Área de Trabalho e no Menu Iniciar, e o executável de início direto.

use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, IPersistFile};
use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellLink};
use windows::core::{GUID, HSTRING, Interface};

const NOME_DO_ATALHO: &str = "Acontese AMD Legacy.lnk";
const MAGIC_DIRETO: &[u8; 16] = b"ACONTESE_DIRETO1";
const MAX_ALVO_DIRETO: u32 = 32_768;

fn texto(p: &Path) -> HSTRING {
    HSTRING::from(p.to_string_lossy().as_ref())
}

/// Uma pasta conhecida do Windows (área de trabalho, Menu Iniciar).
fn pasta_conhecida(id: &GUID) -> Option<PathBuf> {
    // SAFETY: o caminho que o shell devolve é copiado e liberado com CoTaskMemFree.
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}

/// Cria os atalhos do lançador no Windows.
pub fn criar_atalhos(exe: &Path) -> Result<Vec<PathBuf>, String> {
    let mut feitos = Vec::new();
    for pasta in [FOLDERID_Desktop, FOLDERID_Programs] {
        let base = pasta_conhecida(&pasta).ok_or("não achei a pasta do atalho")?;
        feitos.push(criar_atalho_em(&base, exe)?);
    }
    Ok(feitos)
}

fn criar_atalho_em(base: &Path, exe: &Path) -> Result<PathBuf, String> {
    let lnk = base.join(NOME_DO_ATALHO);
    // SAFETY: objetos COM nossos, na thread de quem chama (a da janela é STA, iniciada no `ui::run`).
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(|e| e.to_string())?;
        link.SetPath(&texto(exe)).map_err(|e| e.to_string())?;
        if let Some(dir) = exe.parent() {
            let _ = link.SetWorkingDirectory(&texto(dir));
        }
        let _ = link.SetDescription(&HSTRING::from("Acontese AMD Legacy"));
        let arquivo: IPersistFile = link.cast().map_err(|e| e.to_string())?;
        arquivo.Save(&texto(&lnk), true).map_err(|e| format!("não deu para gravar {}: {e}", lnk.display()))?;
    }
    Ok(lnk)
}

fn remover_prefixo_unc(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        p
    }
}

/// Se `exe` for um executável direto criado pelo launcher, devolve o caminho do launcher original.
pub fn ler_alvo_exe_direto(exe: &Path) -> Option<PathBuf> {
    use std::io::{Read, Seek, SeekFrom};

    let mut f = std::fs::File::open(exe).ok()?;
    let file_len = f.metadata().ok()?.len();
    if file_len < 21 {
        return None;
    }
    f.seek(SeekFrom::End(-20)).ok()?;
    let mut tail = [0u8; 20];
    f.read_exact(&mut tail).ok()?;
    if &tail[4..20] != MAGIC_DIRETO {
        return None;
    }
    let len = u32::from_le_bytes(tail[0..4].try_into().ok()?);
    if len == 0 || len > MAX_ALVO_DIRETO || file_len < 20 + u64::from(len) {
        return None;
    }
    f.seek(SeekFrom::End(-(20 + i64::from(len)))).ok()?;
    let mut buf = vec![0u8; len as usize];
    f.read_exact(&mut buf).ok()?;
    let s = String::from_utf8(buf).ok()?;
    if s.trim().is_empty() {
        return None;
    }
    Some(PathBuf::from(s))
}

/// Gera um `.exe` portátil em `destino` que abre o jogo direto via `launcher_exe --play`
/// usando sempre as configurações atuais do launcher.
pub fn criar_exe_direto(launcher_exe: &Path, destino: &Path) -> Result<PathBuf, String> {
    if !launcher_exe.is_file() {
        return Err(format!("Executável do launcher não encontrado em {}", launcher_exe.display()));
    }
    let launcher_real = ler_alvo_exe_direto(launcher_exe).unwrap_or_else(|| launcher_exe.to_path_buf());
    if !launcher_real.is_file() {
        return Err(format!("Launcher original não encontrado em {}", launcher_real.display()));
    }

    let mut dest = destino.to_path_buf();
    let tem_ext_exe = dest
        .extension()
        .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("exe"));
    if !tem_ext_exe {
        let mut os = dest.into_os_string();
        os.push(".exe");
        dest = PathBuf::from(os);
    }

    let launcher_real_abs = remover_prefixo_unc(
        std::fs::canonicalize(&launcher_real)
            .map_err(|e| format!("não deu para resolver {}: {e}", launcher_real.display()))?,
    );
    let launcher_exe_abs = std::fs::canonicalize(launcher_exe)
        .map(remover_prefixo_unc)
        .unwrap_or_else(|_| launcher_exe.to_path_buf());

    let mesmo_arquivo = |a: &Path, b: &Path| {
        if let (Ok(ca), Ok(cb)) = (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
            remover_prefixo_unc(ca) == remover_prefixo_unc(cb)
        } else {
            a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy())
        }
    };
    if mesmo_arquivo(&dest, &launcher_real_abs) || mesmo_arquivo(&dest, &launcher_exe_abs) {
        return Err("Escolha um nome ou pasta diferente do executável do launcher.".to_owned());
    }

    if let Some(pai) = dest.parent()
        && !pai.as_os_str().is_empty()
    {
        std::fs::create_dir_all(pai).map_err(|e| format!("não deu para criar {}: {e}", pai.display()))?;
    }

    let bytes = std::fs::read(launcher_exe)
        .map_err(|e| format!("não deu para ler {}: {e}", launcher_exe.display()))?;
    let mut base_len = bytes.len();
    if bytes.len() >= 20 && &bytes[bytes.len() - 16..] == MAGIC_DIRETO {
        let old_len = u32::from_le_bytes(bytes[bytes.len() - 20..bytes.len() - 16].try_into().unwrap()) as usize;
        if old_len > 0 && 20 + old_len <= bytes.len() {
            base_len = bytes.len() - 20 - old_len;
        }
    }

    let alvo_str = launcher_real_abs.to_string_lossy();
    let alvo_bytes = alvo_str.as_bytes();
    if alvo_bytes.is_empty() || alvo_bytes.len() > MAX_ALVO_DIRETO as usize {
        return Err("Caminho do launcher muito longo para embutir no executável.".to_owned());
    }

    let mut out = Vec::with_capacity(base_len + alvo_bytes.len() + 20);
    out.extend_from_slice(&bytes[..base_len]);
    out.extend_from_slice(alvo_bytes);
    out.extend_from_slice(&(alvo_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(MAGIC_DIRETO);

    std::fs::write(&dest, &out)
        .map_err(|e| format!("não deu para gravar {}: {e}", dest.display()))?;
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::criar_atalho_em;

    fn com() {
        use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
        // SAFETY: COM na thread do teste.
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    }

    /// Um atalho numa pasta temporária (a área de trabalho do usuário não é tocada).
    #[test]
    fn atalho_numa_pasta() {
        com();
        let pasta = std::env::temp_dir().join(format!("acontese-atalho-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let exe = std::env::current_exe().unwrap();
        let lnk = criar_atalho_em(&pasta, &exe).unwrap();
        assert!(std::fs::metadata(&lnk).is_ok_and(|m| m.len() > 0));
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn exe_direto_roundtrip_e_sem_encadear() {
        use super::{criar_exe_direto, ler_alvo_exe_direto, remover_prefixo_unc};

        let base = std::env::temp_dir().join(format!("acontese-direto-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();

        let launcher = base.join("Acontese-RX580.exe");
        std::fs::write(&launcher, b"MZ-PAYLOAD-FICTICIO-123456").unwrap();
        assert!(ler_alvo_exe_direto(&launcher).is_none());

        let direto = base.join("Jogar-GTA6-Direto.exe");
        let salvo = criar_exe_direto(&launcher, &direto).unwrap();
        assert_eq!(salvo, direto);

        let esperado = remover_prefixo_unc(std::fs::canonicalize(&launcher).unwrap());
        assert_eq!(ler_alvo_exe_direto(&direto).as_deref(), Some(esperado.as_path()));

        // Gerar a partir de outro executável direto não encadeia nem duplica o trailer.
        let copia2 = base.join("OutroNome");
        let salvo2 = criar_exe_direto(&direto, &copia2).unwrap();
        assert_eq!(salvo2, base.join("OutroNome.exe"));
        assert_eq!(ler_alvo_exe_direto(&salvo2).as_deref(), Some(esperado.as_path()));
        assert_eq!(
            std::fs::metadata(&salvo2).unwrap().len(),
            std::fs::metadata(&direto).unwrap().len()
        );

        // Sobrescrever o próprio launcher é recusado.
        assert!(criar_exe_direto(&launcher, &launcher).is_err());
        assert!(criar_exe_direto(&direto, &launcher).is_err());

        let _ = std::fs::remove_dir_all(&base);
    }
}
