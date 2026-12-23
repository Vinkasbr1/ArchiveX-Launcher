//! Migrador 1-clique de saves (com backup automático) de instalações antigas
//! (`AconteseNvidia v1.0 / acontecese\dados`, `VIctory / Darner`) para o caminho
//! oficial do LARP (`<data_dir>\<título>\storage`).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct FonteSaves {
    pub origem: PathBuf,
    pub arquivos: usize,
    pub tamanho_bytes: u64,
}

/// Procura pastas de saves legados conhecidas ao lado do launcher ou da pasta do jogo.
pub fn detectar_saves_legados(data_atual: &Path, game_dir: &str) -> Vec<FonteSaves> {
    let Some(titulo) = crate::instalacao::titulo(game_dir, data_atual) else { return Vec::new() };
    let exe_dir = crate::config::exe_dir();
    let destino_can = std::fs::canonicalize(data_atual.join(&titulo)).ok();
    let mut candidatos = vec![
        exe_dir.join("acontese").join("dados").join(&titulo),
        exe_dir.join("acontese").join("dados"),
        exe_dir.join("dados").join(&titulo),
        exe_dir.join("saves"),
        exe_dir.join("data").join(&titulo),
        crate::config::base_dir().join("data").join(&titulo),
    ];
    if !game_dir.trim().is_empty() {
        let g = Path::new(game_dir);
        candidatos.push(g.join("acontese").join("dados").join(&titulo));
        candidatos.push(g.join("data").join(&titulo));
    }

    let mut encontrados = Vec::new();
    for cand in candidatos {
        if !cand.is_dir() {
            continue;
        }
        if let (Some(dc), Ok(cc)) = (&destino_can, std::fs::canonicalize(&cand))
            && (*dc == cc || dc.starts_with(&cc) || cc.starts_with(dc))
        {
            continue;
        }
        let (arquivos, tamanho_bytes) = contar_arquivos(&cand, 0);
        if arquivos > 0 && !encontrados.iter().any(|f: &FonteSaves| f.origem == cand) {
            encontrados.push(FonteSaves {
                origem: cand,
                arquivos,
                tamanho_bytes,
            });
        }
    }
    encontrados
}

pub fn migrar_para_larp(origem: &Path, data_atual: &Path, titulo: &str) -> Result<String, String> {
    if !origem.is_dir() {
        return Err(format!("pasta de saves não encontrada: {}", origem.display()));
    }
    let destino = data_atual.join(titulo);
    if let (Ok(sc), Ok(dc)) = (std::fs::canonicalize(origem), std::fs::canonicalize(&destino))
        && (dc == sc || dc.starts_with(&sc))
    {
        return Err("a pasta de destino fica dentro da pasta de origem; migração cancelada para evitar loop.".to_owned());
    }
    if destino.exists() {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let backup = data_atual.join(format!("{titulo}_backup_{ts}"));
        copiar_recursivo(&destino, &backup, 0)?;
    }
    let copiados = copiar_recursivo(origem, &destino, 0)?;
    Ok(format!("{copiados} arquivo(s) migrado(s) com backup automático para {}", destino.display()))
}

const MAX_PROFUNDIDADE: usize = 16;

fn contar_arquivos(dir: &Path, depth: usize) -> (usize, u64) {
    if depth >= MAX_PROFUNDIDADE {
        return (0, 0);
    }
    let mut count = 0usize;
    let mut bytes = 0u64;
    let Ok(entries) = std::fs::read_dir(dir) else { return (0, 0) };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let (c, b) = contar_arquivos(&p, depth + 1);
            count += c;
            bytes += b;
        } else if let Ok(m) = entry.metadata() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            // Ignora settings.ini isolado sem saves reais
            if name != "settings.ini" {
                count += 1;
                bytes += m.len();
            }
        }
    }
    (count, bytes)
}

fn copiar_recursivo(src: &Path, dst: &Path, depth: usize) -> Result<usize, String> {
    if depth >= MAX_PROFUNDIDADE {
        return Ok(0);
    }
    std::fs::create_dir_all(dst).map_err(|e| format!("não deu para criar {}: {e}", dst.display()))?;
    let mut count = 0usize;
    let entries = std::fs::read_dir(src).map_err(|e| format!("não deu para ler {}: {e}", src.display()))?;
    for entry in entries.flatten() {
        let p = entry.path();
        let out = dst.join(entry.file_name());
        if p.is_dir() {
            count += copiar_recursivo(&p, &out, depth + 1)?;
        } else {
            std::fs::copy(&p, &out)
                .map_err(|e| format!("erro copiando {} para {}: {e}", p.display(), out.display()))?;
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_saves_with_automatic_backup() {
        let titulo = "01020304";
        let root = std::env::temp_dir().join(format!("acontese-saves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let src = root.join("old_v10").join(titulo).join("storage");
        let data = root.join("new_data");
        let existing_dst = data.join(titulo).join("storage");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&existing_dst).unwrap();
        std::fs::write(src.join("save01.dat"), b"NEW_SAVE").unwrap();
        std::fs::write(existing_dst.join("save01.dat"), b"OLD_SAVE").unwrap();

        let msg = migrar_para_larp(&root.join("old_v10").join(titulo), &data, titulo).unwrap();
        assert!(msg.contains("1 arquivo(s)"));
        assert_eq!(std::fs::read(existing_dst.join("save01.dat")).unwrap(), b"NEW_SAVE");
        let has_backup = std::fs::read_dir(&data)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("01020304_backup_"));
        assert!(has_backup);
        let _ = std::fs::remove_dir_all(&root);
    }
}
