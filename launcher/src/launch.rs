//! Orquestração da execução do `larp.exe`: valida pasta do jogo + motor +
//! assinatura de DLLs, sincroniza `options.ini` / `settings.ini` / `menu_style.ini`
//! / `controls.ini`, aplica variáveis `LARP_*` que não travam o menu F10 e
//! redireciona `logs\play.log`.

use std::fs::File;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::config::Launcher;
use crate::{larp_cfg, nvidia, setup};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Variáveis que travam opções no menu F10 ou bloqueiam edição in-game quando
/// definidas pelo ambiente: o launcher as grava nos arquivos do LARP e NÃO as
/// envia por `LARP_*`.
#[cfg(test)]
pub const VARS_QUE_TRAVAM_F10: &[&str] = &[
    "LARP_LANGUAGE",
    "LARP_RESOLUTION",
    "LARP_FRAME_RATE",
    "LARP_UPSCALER",
    "LARP_UPSCALER_SCALE",
    "LARP_SHARPENING",
    "LARP_HUD_PLACEMENT",
    "LARP_HUD_SCALE",
    "LARP_EXPOSURE",
    "LARP_FRAME_GENERATION",
    "LARP_FRAME_GENERATOR",
    "LARP_REFLEX",
    "LARP_TEXTURE_DETAIL",
    "LARP_CVV",
    "LARP_FIRST_PERSON",
    "LARP_DISPLAY_MODE",
    "LARP_STRETCH",
    "LARP_PROMPTS",
    "LARP_DS_TRIGGERS",
    "LARP_MFG_UNLOCKER",
    "LARP_PERF_OVERLAY",
    "LARP_NO_ADVISOR",
    "LARP_MOUSE_SENS",
    "LARP_MOUSE_INVERT_Y",
    "LARP_WHEEL_SCROLL_INVERT",
    "LARP_VEHICLE_AUTO_CENTER",
    "LARP_KEYBOARD_DRIVING",
];

pub fn game_running() -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };

    // SAFETY: snapshot Win32 fechado antes do retorno.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap as isize == -1 {
            return false;
        }
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = false;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let end = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
                if name.eq_ignore_ascii_case("larp.exe") || name.eq_ignore_ascii_case("victory.exe") {
                    found = true;
                    break;
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        found
    }
}

pub fn env_vars_para_execucao(
    cfg: &Launcher,
    engine_dir: &Path,
    cache_dir: &Path,
    data_dir: &Path,
    logs_dir: &Path,
) -> Vec<(String, String)> {
    let mut vars = Vec::new();
    let mut push = |k: &str, v: String| vars.push((k.to_owned(), v));

    push("LARP_GAME_DIR", cfg.game_dir.clone());
    push("LARP_CACHE_DIR", cache_dir.to_string_lossy().into_owned());
    push("VKD3D_SHADER_CACHE_PATH", cache_dir.to_string_lossy().into_owned());
    push("LARP_DATA_DIR", data_dir.to_string_lossy().into_owned());

    push("LARP_FG_BACKEND", cfg.fg_backend.clone());
    push("LARP_FG_HUDLESS", if cfg.fg_hudless { "1" } else { "0" }.to_owned());
    push("LARP_SKIP_INTRO", if cfg.skip_intro { "1" } else { "0" }.to_owned());
    push("LARP_SKIP_BINK", cfg.skip_bink.clone());
    push("LARP_PRELOAD_THREADS", cfg.preload_threads.clone());

    // LARP_CONTROLS só é enviado se explicitamente fixado (mnk ou pad).
    if matches!(cfg.controls.as_str(), "mnk" | "pad") {
        push("LARP_CONTROLS", cfg.controls.clone());
    }
    if cfg.mouse_camera == "direct" {
        push("LARP_MOUSE_CAMERA", "direct".to_owned());
    }
    if !cfg.map_mouse {
        push("LARP_MAP_MOUSE", "0".to_owned());
    }
    if cfg.ds_trigger_rumble {
        push("LARP_DS_TRIGGER_RUMBLE", "1".to_owned());
    }
    if cfg.ds_lightbar != "default" && !cfg.ds_lightbar.trim().is_empty() {
        push("LARP_DS_LIGHTBAR", cfg.ds_lightbar.trim().to_owned());
    }

    if cfg.hdr {
        push("LARP_HDR", "1".to_owned());
        push("LARP_HDR_PAPER_WHITE", cfg.hdr_paper_white.to_string());
        if cfg.hdr_max_nits >= 200 {
            push("LARP_HDR_MAX_NITS", cfg.hdr_max_nits.to_string());
        }
    }

    let shared_engine_dir = crate::config::base_dir().join("engine");
    let dlss_dir = if engine_dir.join("dlss").is_dir() {
        engine_dir.join("dlss")
    } else {
        shared_engine_dir.join("dlss")
    };
    if dlss_dir.is_dir() && nvidia::check_dlss_any(&dlss_dir).is_ok() {
        push("LARP_DLSS_PATH", dlss_dir.to_string_lossy().into_owned());
        if nvidia::check(&dlss_dir).is_ok() && cfg.fg_backend == "streamline" {
            push("LARP_STREAMLINE_DIR", dlss_dir.to_string_lossy().into_owned());
        }
    }
    let fsr_dir = if engine_dir.join("fsr").is_dir() {
        engine_dir.join("fsr")
    } else {
        shared_engine_dir.join("fsr")
    };
    if fsr_dir.is_dir() {
        push("LARP_FSR_PATH", fsr_dir.to_string_lossy().into_owned());
    }
    if !cfg.neural_plugin_path.trim().is_empty() {
        push("LARP_DITTOSR_PATH", cfg.neural_plugin_path.trim().to_owned());
    } else if engine_dir.join("dittosr").is_dir() {
        push("LARP_DITTOSR_PATH", engine_dir.join("dittosr").to_string_lossy().into_owned());
    } else if shared_engine_dir.join("dittosr").is_dir() {
        push("LARP_DITTOSR_PATH", shared_engine_dir.join("dittosr").to_string_lossy().into_owned());
    }

    if cfg.pipeline_wait_ms > 0 {
        push("LARP_PIPELINE_WAIT_MS", cfg.pipeline_wait_ms.to_string());
    }
    if cfg.sim_vram_mb > 0 {
        push("LARP_SIM_VRAM_MB", cfg.sim_vram_mb.to_string());
    }
    if !cfg.leave_out.trim().is_empty() {
        push("LARP_LEAVE_OUT", cfg.leave_out.trim().to_owned());
    }
    if cfg.disable_watchdog {
        push("LARP_TITLE_WATCHDOG", "0".to_owned());
    }
    if cfg.dred_enabled {
        push("LARP_D3D12_DRED", "1".to_owned());
    }
    if matches!(cfg.perfil.as_str(), "rx580_turbo_720p" | "rx580_o3_desempenho" | "rx580_qualidade_1080p") {
        push("LARP_BARRIER_ACCESS", "1".to_owned());
    }
    if cfg.telemetry_enabled {
        let jsonl = logs_dir.join("telemetry.jsonl");
        push("LARP_TELEMETRY_JSONL", jsonl.to_string_lossy().into_owned());
        push("LARP_TELEMETRY_INTERVAL_MS", "500".to_owned());
    }

    // acontese-amdlegacy: variáveis do motor para a RX 580 (o ambiente medido), lidas de
    // rx580_env.txt ao lado do launcher. Vêm por último: vencem as de cima.
    vars.extend(env_rx580(&crate::config::base_dir().join(ARQ_ENV_RX580), logs_dir));
    // Compatibilidade com motores antigos escolhidos manualmente.
    vars.extend([
        ("LARP_NO_MODS".to_owned(), "1".to_owned()),
        ("LARP_TRAINER".to_owned(), "0".to_owned()),
        ("DARNER_TRAINER".to_owned(), "0".to_owned()),
    ]);
    vars
}

/// Desligam as camadas Vulkan do OBS e do RTSS só no processo do jogo.
const CAMADAS_DESLIGAVEIS: [&str; 2] = ["DISABLE_VULKAN_OBS_CAPTURE", "DISABLE_RTSS_LAYER"];

/// Arquivo com as variáveis extras do motor (`CHAVE=valor` por linha, `#` comenta). Só `LARP_`, `VKD3D_`, `DXVK_` e
/// as duas de [`CAMADAS_DESLIGAVEIS`];
/// `{logs}` vira a pasta de logs e `{launcher}` a pasta do launcher.
pub const ARQ_ENV_RX580: &str = "rx580_env.txt";

pub fn env_rx580(arquivo: &Path, logs_dir: &Path) -> Vec<(String, String)> {
    let Ok(texto) = std::fs::read_to_string(arquivo) else { return Vec::new() };
    let logs = logs_dir.to_string_lossy();
    let base = crate::config::base_dir();
    let base = base.to_string_lossy();
    let mut out = Vec::new();
    for linha in texto.lines() {
        let linha = linha.trim().trim_start_matches('\u{feff}');
        if linha.is_empty() || linha.starts_with('#') || linha.starts_with(';') {
            continue;
        }
        let Some((k, v)) = linha.split_once('=') else { continue };
        let k = k.trim();
        let valido = CAMADAS_DESLIGAVEIS.contains(&k)
            || ["LARP_", "VKD3D_", "DXVK_"].iter().any(|p| k.starts_with(p))
                && k.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        if !valido || matches!(k, "LARP_NO_MODS" | "LARP_TRAINER") {
            continue;
        }
        let v = v.trim().replace("{logs}", &logs).replace("{launcher}", &base);
        out.retain(|(chave, _): &(String, String)| chave != k);
        out.push((k.to_owned(), v));
    }
    out
}

/// DLLs de proxy liberadas ao lado do motor só se o SHA-256 estiver em motor_confiavel.txt (`<sha256> <nome>`), que
/// o deploy do acontese-amdlegacy gera para as DLLs que ele mesmo compilou (vkd3d-proton e DXVK).
fn proxy_confiavel(dll: &Path) -> bool {
    let lista = crate::config::base_dir().join("motor_confiavel.txt");
    let Ok(texto) = std::fs::read_to_string(lista) else { return false };
    let Ok(sha) = nvidia::sha256_file(dll) else { return false };
    let nome = dll.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    texto.lines().any(|l| {
        let mut partes = l.split_whitespace();
        matches!((partes.next(), partes.next()), (Some(h), Some(n)) if h.eq_ignore_ascii_case(&sha) && n.eq_ignore_ascii_case(&nome))
    })
}

/// O tamanho de render como o larp calcula (larp-gpu dlss.rs `render_size`/`sized`, com a correção do
/// acontese-amdlegacy): cada lado a escala do de saída, na linha mais próxima da grade de 16 que não passe do de
/// saída; e uma linha a mais de largura quando ela sai exatamente metade da saída e a altura não (o par de
/// "performance", 640x368 de 1280x720 e 960x544 de 1920x1080, deixava a cena branca).
pub fn render_do_larp(saida: (u32, u32), escala: f64) -> (u32, u32) {
    let lado = |s: u32| {
        let linhas = (f64::from(s) * escala / 16.0 + 0.5).floor() as u32;
        linhas.min(s / 16).max(1) * 16
    };
    let (mut w, h) = (lado(saida.0), lado(saida.1));
    if w * 2 == saida.0 && h * 2 != saida.1 && w + 16 <= saida.0 {
        w += 16;
    }
    (w, h)
}

/// Avisos para a RX 580, do que já se viu nos testes. O da tela branca do modo performance saiu: o motor deste
/// lançador já corrige o tamanho de render.
pub fn avisos_rx580(cfg: &Launcher, vendor: crate::hardware::GpuVendor) -> Vec<String> {
    let mut av = Vec::new();
    if vendor != crate::hardware::GpuVendor::Amd {
        return av;
    }
    if matches!(cfg.texture_detail.as_str(), "full" | "1 level down") {
        av.push(format!(
            "Texturas \"{}\": em 8 GB o perfil RX 580 usa \"2 levels down\" (sem isso a memória da placa enche e as texturas somem).",
            cfg.texture_detail
        ));
    }
    let altas: Vec<String> = ["texture_quality", "texture_streaming_quality"]
        .iter()
        .filter_map(|k| cfg.game_extras.get(*k).filter(|v| matches!(v.as_str(), "high" | "ultra")).map(|v| format!("{k} = {v}")))
        .collect();
    if !altas.is_empty() {
        av.push(format!("Texturas altas ({}): mais memória de vídeo numa placa de 8 GB.", altas.join(", ")));
    }
    av
}

fn confirmar_avisos(avisos: &[String]) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO, MessageBoxW,
    };
    let texto = format!(
        "Antes de abrir, na RX 580:\n\n• {}\n\nOs perfis \"RX 580 Qualidade (1080p)\" e \"RX 580 Desempenho (720p)\" na tela inicial voltam aos ajustes validados.\n\nAbrir mesmo assim?",
        avisos.join("\n\n• ")
    );
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (t, c) = (wide(&texto), wide("Acontese RX 580"));
    // SAFETY: textos terminados em zero válidos durante a chamada.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_TOPMOST | MB_SETFOREGROUND)
            == IDYES
    }
}

pub fn play(cfg: &Launcher, vendor: crate::hardware::GpuVendor) -> Result<String, String> {
    let avisos = avisos_rx580(cfg, vendor);
    if !avisos.is_empty() && !confirmar_avisos(&avisos) {
        return Err("Abertura cancelada para rever as opções.".to_owned());
    }
    play_ou_simular(cfg, vendor, false)
}

/// `simular`: confere tudo e devolve o comando e o ambiente, sem gravar os .ini nem abrir o jogo.
pub fn play_ou_simular(cfg: &Launcher, vendor: crate::hardware::GpuVendor, simular: bool) -> Result<String, String> {
    let pasta_status = setup::validar_pasta_jogo(&cfg.game_dir);
    if !pasta_status.ok() {
        return Err(pasta_status.mensagem());
    }
    let game_exe = crate::instalacao::detectar(&cfg.game_dir)
        .ok_or("selecione uma instalação do jogo com manifesto válido")?
        .executavel;
    let engine = cfg.engine_path_for(vendor);
    if !engine.is_file() {
        return Err(format!(
            "Não achei o motor LarpCity em {}. Baixe ou aponte o larp.exe nas configurações.",
            engine.display()
        ));
    }
    let engine_dir = cfg.engine_dir_for(vendor);

    // Política #2: nenhuma DLL de proxy não validada ao lado do motor.
    for proxy in [
        "winmm.dll",
        "version.dll",
        "dxgi.dll",
        "d3d12.dll",
        "xinput1_4.dll",
        "dinput8.dll",
        "winhttp.dll",
    ] {
        if engine_dir.join(proxy).exists() && !proxy_confiavel(&engine_dir.join(proxy)) {
            return Err(format!(
                "Arquivo de proxy não permitido ao lado do motor: {}",
                engine_dir.join(proxy).display()
            ));
        }
    }

    let d3d12_dir = engine_dir.join("D3D12");
    if d3d12_dir.exists() {
        nvidia::check_d3d12(&d3d12_dir).map_err(|e| format!("Pasta D3D12 inválida: {e}"))?;
    }

    if cfg.mfg_unlocker && !cfg.mfg_sha256.trim().is_empty() {
        let mfg_dll = engine_dir.join("mfg").join("winmm.dll");
        if mfg_dll.is_file() {
            let actual = nvidia::sha256_file(&mfg_dll)?;
            let expected = cfg.mfg_sha256.trim().to_ascii_lowercase();
            if actual != expected {
                return Err(format!(
                    "SHA-256 de mfg\\winmm.dll não confere ({actual} != {expected})"
                ));
            }
        }
    }

    let cache_dir = cfg.cache_path();
    let data_dir = cfg.data_path();
    let logs_dir = cfg.logs_path();
    if simular {
        let settings = larp_cfg::settings_ini_path(cfg).ok_or("não foi possível identificar a pasta de configurações do jogo")?;
        let mut plano = format!(
            "comando: {} run {} --execute --{}\r\ncwd: {}\r\n",
            engine.display(),
            game_exe.display(),
            if cfg.skip_intro { " -skipToIIS" } else { "" },
            crate::config::base_dir().display()
        );
        plano.push_str(&format!("settings.ini: {}\r\n", settings.display()));
        for a in avisos_rx580(cfg, vendor) {
            plano.push_str(&format!("AVISO: {a}\r\n"));
        }
        for (k, v) in env_vars_para_execucao(cfg, &engine_dir, &cache_dir, &data_dir, &logs_dir) {
            plano.push_str(&format!("env: {k}={v}\r\n"));
        }
        return Ok(plano);
    }

    larp_cfg::sincronizar_para_larp(cfg)?;

    std::fs::create_dir_all(&cache_dir).map_err(|e| format!("erro criando cache: {e}"))?;
    std::fs::create_dir_all(&data_dir).map_err(|e| format!("erro criando data: {e}"))?;
    std::fs::create_dir_all(&logs_dir).map_err(|e| format!("erro criando logs: {e}"))?;

    if cfg.telemetry_enabled {
        let _ = std::fs::remove_file(logs_dir.join("telemetry.jsonl"));
    }

    let log_path = logs_dir.join("play.log");
    let log_file = File::create(&log_path)
        .map_err(|e| format!("não deu para abrir {}: {e}", log_path.display()))?;
    let err_file = log_file
        .try_clone()
        .map_err(|e| format!("erro clonando handle do log: {e}"))?;

    let mut cmd = Command::new(&engine);
    cmd.current_dir(crate::config::base_dir())
        .arg("run")
        .arg(&game_exe)
        .arg("--execute")
        .arg("--");
    if cfg.skip_intro {
        cmd.arg("-skipToIIS");
    }

    // Ambiente limpo para LARP_*: nenhuma variável herdada trava o menu F10.
    for (k, _) in std::env::vars_os() {
        let ks = k.to_string_lossy();
        if ks.starts_with("LARP_") {
            cmd.env_remove(&k);
        }
    }

    for (k, v) in env_vars_para_execucao(cfg, &engine_dir, &cache_dir, &data_dir, &logs_dir) {
        cmd.env(k, v);
    }

    cmd.stdout(Stdio::from(log_file))
        .stderr(Stdio::from(err_file))
        .creation_flags(CREATE_NO_WINDOW);

    let filho = cmd
        .spawn()
        .map_err(|e| format!("não deu para iniciar {}: {e}", engine.display()))?;

    // acontese-amdlegacy: a vigia (guarda de RAM, monitor, detector de tela branca e cópia dos logs numa pasta por
    // rodada) entra junto, se vigia_lancador.ps1 estiver ao lado do launcher.
    let vigia = crate::config::base_dir().join("vigia_lancador.ps1");
    if vigia.is_file() {
        let _ = Command::new("powershell.exe")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"])
            .arg(&vigia)
            .arg("-LarpPid")
            .arg(filho.id().to_string())
            .arg("-LogsLancador")
            .arg(&logs_dir)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }

    let motor_tag = if cfg.usando_motor_amd(vendor) { "AMD WIP" } else { "NVIDIA" };
    Ok(format!("Jogo iniciado via LarpCity {motor_tag} ({}). Log em {}", cfg.console, log_path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Os mesmos casos do teste do larp (dlss.rs `sized`).
    #[test]
    fn render_igual_ao_do_larp() {
        assert_eq!(render_do_larp((1920, 1080), 0.5), (976, 544));
        assert_eq!(render_do_larp((1280, 720), 0.5), (656, 368));
        assert_eq!(render_do_larp((2560, 1440), 0.5), (1280, 720));
        assert_eq!(render_do_larp((1280, 720), 1.0 / 3.0), (432, 240));
        assert_eq!(render_do_larp((1280, 720), 0.58), (736, 416));
    }

    #[test]
    fn avisos_da_rx580() {
        use crate::hardware::GpuVendor;
        let mut cfg = Launcher::default();
        cfg.upscaler = "fsr".to_owned();
        cfg.resolution = "1280x720".to_owned();
        cfg.texture_detail = "2 levels down".to_owned();
        cfg.upscaler_mode = "ultra performance".to_owned();
        assert!(avisos_rx580(&cfg, GpuVendor::Amd).is_empty());
        cfg.upscaler_mode = "performance".to_owned();
        assert!(avisos_rx580(&cfg, GpuVendor::Amd).is_empty());
        cfg.texture_detail = "1 level down".to_owned();
        cfg.game_extras.insert("texture_quality".to_owned(), "high".to_owned());
        assert_eq!(avisos_rx580(&cfg, GpuVendor::Amd).len(), 2);
        assert!(avisos_rx580(&cfg, GpuVendor::Nvidia).is_empty());
    }

    #[test]
    fn perfil_rx580_sem_avisos() {
        for p in [crate::profiles::Perfil::Rx580Desempenho, crate::profiles::Perfil::Rx580Qualidade] {
            let mut cfg = Launcher::default();
            crate::profiles::aplicar(&mut cfg, p, None);
            assert!(avisos_rx580(&cfg, crate::hardware::GpuVendor::Amd).is_empty(), "{p:?}");
            let gente = if p == crate::profiles::Perfil::Rx580Qualidade { "high" } else { "low" };
            assert_eq!(cfg.game_extras.get("people_texture_limit").map(String::as_str), Some(gente));
        }
    }

    #[test]
    fn nenhuma_variavel_que_trava_f10_e_emitida() {
        let mut cfg = Launcher::default();
        cfg.game_dir = "instalacao-de-teste".to_owned();
        cfg.console = "series-s".to_owned();
        cfg.resolution = "2560x1440".to_owned();
        cfg.frame_generation = "2x".to_owned();
        cfg.prompts = "playstation".to_owned();
        cfg.display_mode = "borderless".to_owned();
        cfg.stretch = true;
        cfg.ds_triggers = true;
        cfg.mfg_unlocker = true;
        cfg.perf_overlay = true;
        cfg.advisor = false;
        cfg.mouse_sens = 1.5;
        cfg.mouse_invert_y = true;
        cfg.wheel_invert = true;
        cfg.keyboard_driving = true;
        cfg.vehicle_auto_center = "auto".to_owned();
        cfg.hdr = true;
        cfg.hdr_max_nits = 1000;
        cfg.disable_watchdog = true;

        let p = Path::new("dados-de-teste");
        let vars = env_vars_para_execucao(&cfg, p, p, p, p);
        for (k, _) in &vars {
            assert!(
                !VARS_QUE_TRAVAM_F10.contains(&k.as_str()),
                "variável {k} travaria o menu F10 in-game!"
            );
        }
        assert!(vars.iter().all(|(k, _)| k != "LARP_CONTROLS"));
        for (chave, esperado) in [("LARP_NO_MODS", "1"), ("LARP_TRAINER", "0"), ("DARNER_TRAINER", "0")] {
            assert_eq!(vars.iter().find(|(k, _)| k == chave).map(|(_, v)| v.as_str()), Some(esperado));
        }
        assert!(vars.iter().any(|(k, v)| k == "LARP_HDR" && v == "1"));
        assert!(vars.iter().any(|(k, v)| k == "LARP_TITLE_WATCHDOG" && v == "0"));
    }
}
