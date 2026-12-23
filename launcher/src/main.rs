//! Acontese AMD Legacy — lançador portátil em Rust nativo (Win32 e Direct2D)
//! para o motor LARP.
//!
//! Uso:
//! - Sem argumentos: abre a interface gráfica (ou o Assistente de Primeiros Passos).
//! - `--play`: inicia o jogo diretamente com as configurações salvas.
//! - `--criar-exe-direto <destino>`: grava um executável que abre o jogo direto por este lançador.
//! - `--gerar-chave <pasta>` / `--assinar <zip> <priv.bin>` / `--conferir <zip>`:
//!   ferramentas de assinatura ECDSA P-256 para Releases do GitHub.

#![windows_subsystem = "windows"]

mod atualizar;
mod changelog;
mod config;
mod dialog;
mod discord;
mod hardware;
mod icone;
mod instalacao;
mod json;
mod larp_cfg;
mod launch;
mod net;
mod nvidia;
mod profiles;
mod saves;
mod setup;
mod telemetry;
mod ui;

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|a| {
        matches!(
            a.as_str(),
            "--abrir-launcher" | "--gerar-chave" | "--assinar" | "--conferir" | "--criar-exe-direto"
        )
    }) && let Ok(atual) = std::env::current_exe()
        && let Some(alvo) = icone::ler_alvo_exe_direto(&atual)
    {
        if !alvo.is_file() {
            message_box(&format!(
                "Não achei o launcher original em:\n{}\n\nAbra o ArchiveX e gere o executável direto novamente.",
                alvo.display()
            ));
            std::process::exit(1);
        }
        let mut cmd = std::process::Command::new(&alvo);
        if let Some(dir) = alvo.parent() {
            cmd.current_dir(dir);
        }
        if args.iter().any(|a| a == "--simular") {
            cmd.args(&args[1..]);
            match cmd.status() {
                Ok(st) => std::process::exit(st.code().unwrap_or(1)),
                Err(e) => {
                    message_box(&format!("Não deu para executar {}: {e}", alvo.display()));
                    std::process::exit(1);
                }
            }
        }
        cmd.arg("--play");
        for a in &args[1..] {
            if a != "--play" {
                cmd.arg(a);
            }
        }
        if let Err(e) = cmd.spawn() {
            message_box(&format!("Não deu para iniciar {}: {e}", alvo.display()));
            std::process::exit(1);
        }
        return;
    }

    let mut cfg = config::Launcher::load();
    let so_simular = args.iter().any(|a| a == "--simular");
    let preparado = setup::preparar_primeiro_uso(&mut cfg);
    let jogar = args.iter().any(|a| a == "--play");
    let abre_janela = !args.iter().skip(1).any(|a| {
        matches!(a.as_str(), "--play" | "--simular" | "--gerar-chave" | "--assinar" | "--conferir" | "--criar-exe-direto")
    });
    if (jogar || abre_janela)
        && !so_simular
        && let Err(e) = config::Launcher::conferir_gravacao()
    {
        message_box(&e);
        if jogar {
            std::process::exit(1);
        }
    }
    if (preparado || cfg.perfil_migrado) && (jogar || abre_janela) && !so_simular {
        let _ = cfg.save();
        // Grava o perfil novo nos .ini antes que a interface leia os da última partida.
        if cfg.perfil_migrado {
            let _ = larp_cfg::sincronizar_para_larp(&cfg);
        }
    }

    if jogar {
        let vendor = hardware::detectar(&cfg.engine_path(), &cfg.logs_path()).vendor;
        if let Err(e) = launch::play(&cfg, vendor) {
            message_box(&e);
            std::process::exit(1);
        }
        return;
    }

    // acontese-amdlegacy: `--simular <arquivo>` grava o comando e o ambiente que o Jogar usaria, sem abrir o jogo.
    if let Some(i) = args.iter().position(|a| a == "--simular") {
        let saida = args.get(i + 1).cloned().unwrap_or_else(|| "simulacao.txt".to_owned());
        let hw = hardware::detectar(&cfg.engine_path(), &cfg.logs_path());
        // `--gravar-ini`: também faz o que a interface faz (lê o settings.ini e grava os .ini do LARP), para testar
        // numa pasta de dados de cópia.
        if args.iter().any(|a| a == "--gravar-ini") {
            let mut c = cfg.clone();
            if !c.perfil_migrado {
                larp_cfg::importar_de_settings(&mut c);
            }
            if let Err(e) = larp_cfg::sincronizar_para_larp(&c) {
                let _ = std::fs::write(&saida, format!("ERRO gravando ini: {e}\r\n"));
                return;
            }
        }
        let texto = match launch::play_ou_simular(&cfg, hw.vendor, true) {
            Ok(p) => format!("vendor: {:?}\r\nmotor: {}\r\n{p}", hw.vendor, cfg.engine_path_for(hw.vendor).display()),
            Err(e) => format!("ERRO: {e}\r\n"),
        };
        let _ = std::fs::write(&saida, texto);
        return;
    }

    if let Some(i) = args.iter().position(|a| a == "--gerar-chave") {
        let Some(pasta) = args.get(i + 1) else { return };
        match atualizar::gerar_chave(Path::new(pasta)) {
            Ok((privada, publica)) => message_box(&format!(
                "Chaves ECDSA P-256 criadas.\n\nPRIVADA (nunca publicar):\n{}\n\nPÚBLICA:\n{}",
                privada.display(),
                publica.display()
            )),
            Err(e) => {
                message_box(&e);
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(i) = args.iter().position(|a| a == "--assinar") {
        let (Some(zip), Some(chave)) = (args.get(i + 1), args.get(i + 2)) else {
            std::process::exit(2);
        };
        match atualizar::assinar_pacote(Path::new(zip), Path::new(chave)) {
            Ok(_) => std::process::exit(0),
            Err(e) => {
                let _ = std::fs::write(format!("{zip}.sig.erro.txt"), e);
                std::process::exit(1);
            }
        }
    }

    if let Some(i) = args.iter().position(|a| a == "--conferir") {
        let Some(zip) = args.get(i + 1) else {
            std::process::exit(2);
        };
        match atualizar::conferir_pacote(Path::new(zip)) {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                let _ = std::fs::write(format!("{zip}.sig.erro.txt"), e);
                std::process::exit(1);
            }
        }
    }

    if let Some(i) = args.iter().position(|a| a == "--criar-exe-direto") {
        let Some(destino) = args.get(i + 1) else {
            std::process::exit(2);
        };
        let exe = std::env::current_exe().unwrap_or_else(|_| config::exe_dir().join(config::NOME_EXE));
        match icone::criar_exe_direto(&exe, Path::new(destino)) {
            Ok(_) => std::process::exit(0),
            Err(e) => {
                message_box(&e);
                std::process::exit(1);
            }
        }
    }

    atualizar::limpar_restos(&cfg.engine_path());
    if !config::file().exists() {
        let _ = cfg.save();
    }
    let atualizado = args
        .iter()
        .position(|a| a == "--atualizado")
        .and_then(|i| args.get(i + 1))
        .cloned();
    ui::run(cfg, atualizado);
}

pub(crate) fn message_box(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("ArchiveX"));
    // SAFETY: textos NUL-terminated válidos durante a chamada.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONWARNING) };
}
