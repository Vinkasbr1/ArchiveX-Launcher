//! Configuração portátil em `AconteseAMDLegacy.toml` (TOML simples sem
//! dependências externas) e resolução de caminhos relativos à pasta do `.exe`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Launcher {
    // Caminhos
    pub game_dir: String,
    pub engine: String,
    pub engine_channel: String,
    pub data_dir: String,
    pub cache_dir: String,
    pub logs_dir: String,
    pub capa: String,
    pub wizard_done: bool,
    pub modo_avancado: bool,

    // Idioma, Perfil e Console
    pub language: String,
    pub perfil: String,
    pub console: String,
    pub stream_budget: String,
    pub card_budget: String,

    // Vídeo, Upscaling & Frame Generation
    pub resolution: String,
    pub display_mode: String,
    pub stretch: bool,
    pub frame_rate: String,
    pub sync_interval: String,
    pub upscaler: String,
    pub upscaler_mode: String,
    pub scaling_mode: String,
    pub upscaler_sharpening: String,
    pub taa: String,
    pub frame_generation: String,
    pub frame_generator: String,
    pub fg_backend: String,
    pub fg_hudless: bool,
    pub reflex: String,
    pub texture_detail: String,
    pub mfg_unlocker: bool,
    pub mfg_sha256: String,
    pub hdr: bool,
    pub hdr_max_nits: u32,
    pub hdr_paper_white: u32,
    pub exposure: f32,
    pub gamma: String,
    pub motion_blur: String,
    pub motion_blur_limit: String,
    pub motion_blur_scale: String,
    pub hud_placement: String,
    pub hud_scale: String,
    pub perf_overlay: bool,
    pub advisor: bool,
    pub menu_style: String,
    pub menu_see: String,
    pub menu_text: String,
    pub pipeline_wait_ms: u32,
    pub nvapi_cvv: bool,
    pub neural_plugin_path: String,

    // Controles & Imersão
    pub controls: String,
    pub prompts: String,
    pub mouse_camera: String,
    pub mouse_sens: f32,
    pub mouse_invert_y: bool,
    pub wheel_invert: bool,
    pub map_mouse: bool,
    pub keyboard_driving: bool,
    pub vehicle_auto_center: String,
    pub first_person: bool,
    pub ds_triggers: bool,
    pub ds_trigger_rumble: bool,
    pub ds_lightbar: String,

    // Extras
    pub skip_intro: bool,
    pub skip_bink: String,
    pub discord_rpc: bool,
    pub discord_app_id: String,

    // Telemetria & Avançado
    pub telemetry_enabled: bool,
    pub dred_enabled: bool,
    pub disable_watchdog: bool,
    pub preload_threads: String,
    pub sim_vram_mb: u32,
    pub leave_out: String,

    // Ajustes avançados do jogo (página [untested] de settings.ini)
    pub game_extras: BTreeMap<String, String>,

    /// O carregamento trocou o perfil: os .ini da última partida ainda têm o anterior. Não vai para o TOML.
    pub perfil_migrado: bool,
}

impl Default for Launcher {
    fn default() -> Self {
        let base = base_dir();
        Self {
            game_dir: String::new(),
            engine: base.join("engine").join("larp.exe").to_string_lossy().into_owned(),
            engine_channel: "auto".to_owned(),
            data_dir: base.join("data").to_string_lossy().into_owned(),
            cache_dir: base.join("cache").to_string_lossy().into_owned(),
            logs_dir: base.join("logs").to_string_lossy().into_owned(),
            capa: String::new(),
            wizard_done: false,
            modo_avancado: false,

            language: "pt-BR".to_owned(),
            perfil: "auto".to_owned(),
            console: "series-x".to_owned(),
            stream_budget: "default".to_owned(),
            card_budget: "default".to_owned(),

            resolution: "1920x1080".to_owned(),
            display_mode: "borderless".to_owned(),
            stretch: false,
            frame_rate: "60".to_owned(),
            sync_interval: "default".to_owned(),
            upscaler: "default".to_owned(),
            upscaler_mode: "performance".to_owned(),
            scaling_mode: "default".to_owned(),
            upscaler_sharpening: "off".to_owned(),
            taa: "default".to_owned(),
            frame_generation: "off".to_owned(),
            frame_generator: "default".to_owned(),
            fg_backend: "ngx".to_owned(),
            fg_hudless: true,
            reflex: "on".to_owned(),
            texture_detail: "full".to_owned(),
            mfg_unlocker: false,
            mfg_sha256: String::new(),
            hdr: false,
            hdr_max_nits: 0,
            hdr_paper_white: 150,
            exposure: 0.0,
            gamma: "default".to_owned(),
            motion_blur: "default".to_owned(),
            motion_blur_limit: "default".to_owned(),
            motion_blur_scale: "default".to_owned(),
            hud_placement: "default".to_owned(),
            hud_scale: "default".to_owned(),
            perf_overlay: false,
            advisor: true,
            menu_style: "new".to_owned(),
            menu_see: "20".to_owned(),
            menu_text: "small".to_owned(),
            pipeline_wait_ms: 8,
            nvapi_cvv: false,
            neural_plugin_path: String::new(),

            controls: "auto".to_owned(),
            prompts: "auto".to_owned(),
            mouse_camera: "stick".to_owned(),
            mouse_sens: 1.0,
            mouse_invert_y: false,
            wheel_invert: false,
            map_mouse: true,
            keyboard_driving: false,
            vehicle_auto_center: "1".to_owned(),
            first_person: false,
            ds_triggers: true,
            ds_trigger_rumble: false,
            ds_lightbar: "default".to_owned(),

            skip_intro: true,
            skip_bink: "0".to_owned(),
            discord_rpc: false,
            discord_app_id: String::new(),

            telemetry_enabled: true,
            dred_enabled: false,
            disable_watchdog: false,
            preload_threads: "high".to_owned(),
            sim_vram_mb: 0,
            leave_out: String::new(),
            game_extras: BTreeMap::new(),
            perfil_migrado: false,
        }
    }
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub const NOME_EXE: &str = concat!(env!("CARGO_BIN_NAME"), ".exe");
const NOME_TOML: &str = "ArchiveX.toml";
const TOML_LEGADO: &str = "AconteseAMDLegacy.toml";

/// Subpasta, ao lado do executável, com o motor, a calibração e os dados do lançador.
pub const PASTA_BASE: &str = "ArchiveX";
const PASTA_BASE_LEGADO: &str = "AconteseAMDLegacy";

/// A pasta de trabalho do lançador: a subpasta `ArchiveX` ao lado do executável (ou legado, se existir).
pub fn base_dir() -> PathBuf {
    base_em(&exe_dir())
}

fn base_em(pasta_exe: &Path) -> PathBuf {
    let sub = pasta_exe.join(PASTA_BASE);
    if sub.is_dir() {
        return sub;
    }
    let leg = pasta_exe.join(PASTA_BASE_LEGADO);
    if leg.is_dir() { leg } else { pasta_exe.to_path_buf() }
}

pub fn file() -> PathBuf {
    base_dir().join(NOME_TOML)
}

impl Launcher {
    pub fn load() -> Self {
        Self::carregar(&exe_dir())
    }

    /// O TOML da pasta de trabalho; sem ele, o de uma versão anterior ao lado do executável (a próxima gravação vai
    /// para a pasta de trabalho). O motor da versão anterior não é herdado: vale o que veio no pacote.
    fn carregar(pasta_exe: &Path) -> Self {
        let base = base_em(pasta_exe);
        if base == pasta_exe || base.join(NOME_TOML).exists() || base.join(TOML_LEGADO).exists() {
            return Self::carregar_da_pasta(&base);
        }
        let mut cfg = Self::carregar_da_pasta(pasta_exe);
        if !pasta_exe.join(NOME_TOML).exists() && !pasta_exe.join(TOML_LEGADO).exists() {
            return cfg;
        }
        let padrao = Self::default();
        // Na versão anterior, um caminho vazio ou relativo partia da pasta do executável.
        let ancorar = |raw: &str, pasta: &str| {
            let raw = raw.trim();
            pasta_exe.join(if raw.is_empty() { pasta } else { raw })
        };
        let motor = ancorar(&cfg.engine, "engine");
        if motor.starts_with(pasta_exe.join("engine")) || !motor.is_file() {
            cfg.engine = padrao.engine;
            cfg.engine_channel = padrao.engine_channel;
        }
        cfg.data_dir = ancorar(&cfg.data_dir, "data").to_string_lossy().into_owned();
        // O cache começa do zero: o motor novo não deve reaproveitar shaders traduzidos pelo anterior.
        cfg.cache_dir = padrao.cache_dir;
        cfg.logs_dir = padrao.logs_dir;
        cfg
    }

    fn carregar_da_pasta(pasta: &Path) -> Self {
        let texto = std::fs::read_to_string(pasta.join(NOME_TOML)).or_else(|erro| {
            if erro.kind() == std::io::ErrorKind::NotFound {
                std::fs::read_to_string(pasta.join(TOML_LEGADO))
            } else {
                Err(erro)
            }
        });
        Self::carregar_toml(&texto.unwrap_or_default())
    }

    fn carregar_toml(texto: &str) -> Self {
        let mut cfg = Self::default();
        cfg.apply_toml(texto);
        // Usa o perfil RX 580 Qualidade (1080p) em instalações novas e migra os presets antigos, inclusive o
        // "Onda 2" de 720p que ele substitui.
        if matches!(
            cfg.perfil.as_str(),
            "auto" | "rx580" | "rx580_o2_qualidade" | "vram8" | "vram12" | "vram16" | "max_fps"
        ) {
            crate::profiles::aplicar(&mut cfg, crate::profiles::Perfil::Rx580Qualidade, None);
            cfg.perfil_migrado = true;
        }
        cfg
    }

    /// Confere se dá para gravar na pasta de trabalho; o erro já orienta quem extraiu numa pasta protegida.
    pub fn conferir_gravacao() -> Result<(), String> {
        conferir_gravacao_em(&base_dir())
    }

    pub fn save(&self) -> Result<(), String> {
        self.salvar_em(&file())
    }

    fn salvar_em(&self, path: &Path) -> Result<(), String> {
        let tmp = path.with_extension(format!("toml.{}.tmp", std::process::id()));
        std::fs::write(&tmp, self.to_toml())
            .map_err(|e| format!("não deu para gravar {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path)
            .map_err(|e| format!("não deu para atualizar {}: {e}", path.display()))
    }

    pub fn engine_nvidia_padrao() -> PathBuf {
        base_dir().join("engine").join("larp.exe")
    }

    pub fn engine_amd_padrao() -> PathBuf {
        base_dir().join("engine").join("amd").join("larp.exe")
    }

    pub fn engine_path(&self) -> PathBuf {
        resolve_path(&self.engine, Self::engine_nvidia_padrao())
    }

    /// Escolhe `engine\amd\larp.exe` ou `engine\larp.exe` automaticamente pela GPU
    /// (ou conforme `engine_channel`), preservando um executável customizado pelo usuário.
    pub fn engine_path_for(&self, vendor: crate::hardware::GpuVendor) -> PathBuf {
        selecionar_motor(
            &self.engine,
            &self.engine_channel,
            vendor,
            &Self::engine_nvidia_padrao(),
            &Self::engine_amd_padrao(),
            &self.engine_path(),
        )
    }

    pub fn engine_dir(&self) -> PathBuf {
        self.engine_path()
            .parent()
            .map_or_else(|| base_dir().join("engine"), Path::to_path_buf)
    }

    pub fn engine_dir_for(&self, vendor: crate::hardware::GpuVendor) -> PathBuf {
        self.engine_path_for(vendor)
            .parent()
            .map_or_else(|| base_dir().join("engine"), Path::to_path_buf)
    }

    pub fn usando_motor_amd(&self, vendor: crate::hardware::GpuVendor) -> bool {
        let p = self.engine_path_for(vendor);
        let pasta_amd = p
            .parent()
            .and_then(|d| d.file_name())
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("amd"));
        let nome_amd = p
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.to_ascii_lowercase().contains("amd"));
        pasta_amd || nome_amd
    }

    pub fn data_path(&self) -> PathBuf {
        resolve_path(&self.data_dir, base_dir().join("data"))
    }

    pub fn cache_path(&self) -> PathBuf {
        resolve_path(&self.cache_dir, base_dir().join("cache"))
    }

    pub fn logs_path(&self) -> PathBuf {
        resolve_path(&self.logs_dir, base_dir().join("logs"))
    }

    pub fn to_toml(&self) -> String {
        let mut out = String::with_capacity(2048);
        out.push_str("# ArchiveX - configuracao portatil\r\n");
        let push_str = |o: &mut String, k: &str, v: &str| {
            let esc = v.replace('\\', "\\\\").replace('"', "\\\"");
            o.push_str(&format!("{k} = \"{esc}\"\r\n"));
        };
        let push_bool = |o: &mut String, k: &str, v: bool| {
            o.push_str(&format!("{k} = {v}\r\n"));
        };
        let push_u32 = |o: &mut String, k: &str, v: u32| {
            o.push_str(&format!("{k} = {v}\r\n"));
        };
        let push_f32 = |o: &mut String, k: &str, v: f32| {
            o.push_str(&format!("{k} = {v:.2}\r\n"));
        };

        push_str(&mut out, "game_dir", &self.game_dir);
        // Os caminhos de dentro da pasta de trabalho ficam relativos, para ela poder mudar de lugar.
        let base = base_dir();
        push_str(&mut out, "engine", &relativo_a(&base, &self.engine));
        push_str(&mut out, "engine_channel", &self.engine_channel);
        push_str(&mut out, "data_dir", &relativo_a(&base, &self.data_dir));
        push_str(&mut out, "cache_dir", &relativo_a(&base, &self.cache_dir));
        push_str(&mut out, "logs_dir", &relativo_a(&base, &self.logs_dir));
        push_str(&mut out, "capa", &self.capa);
        push_bool(&mut out, "wizard_done", self.wizard_done);
        push_bool(&mut out, "modo_avancado", self.modo_avancado);

        push_str(&mut out, "language", &self.language);
        push_str(&mut out, "perfil", &self.perfil);
        push_str(&mut out, "console", &self.console);
        push_str(&mut out, "stream_budget", &self.stream_budget);
        push_str(&mut out, "card_budget", &self.card_budget);

        push_str(&mut out, "resolution", &self.resolution);
        push_str(&mut out, "display_mode", &self.display_mode);
        push_bool(&mut out, "stretch", self.stretch);
        push_str(&mut out, "frame_rate", &self.frame_rate);
        push_str(&mut out, "sync_interval", &self.sync_interval);
        push_str(&mut out, "upscaler", &self.upscaler);
        push_str(&mut out, "upscaler_mode", &self.upscaler_mode);
        push_str(&mut out, "scaling_mode", &self.scaling_mode);
        push_str(&mut out, "upscaler_sharpening", &self.upscaler_sharpening);
        push_str(&mut out, "taa", &self.taa);
        push_str(&mut out, "frame_generation", &self.frame_generation);
        push_str(&mut out, "frame_generator", &self.frame_generator);
        push_str(&mut out, "fg_backend", &self.fg_backend);
        push_bool(&mut out, "fg_hudless", self.fg_hudless);
        push_str(&mut out, "reflex", &self.reflex);
        push_str(&mut out, "texture_detail", &self.texture_detail);
        push_bool(&mut out, "mfg_unlocker", self.mfg_unlocker);
        push_str(&mut out, "mfg_sha256", &self.mfg_sha256);
        push_bool(&mut out, "hdr", self.hdr);
        push_u32(&mut out, "hdr_max_nits", self.hdr_max_nits);
        push_u32(&mut out, "hdr_paper_white", self.hdr_paper_white);
        push_f32(&mut out, "exposure", self.exposure);
        push_str(&mut out, "gamma", &self.gamma);
        push_str(&mut out, "motion_blur", &self.motion_blur);
        push_str(&mut out, "motion_blur_limit", &self.motion_blur_limit);
        push_str(&mut out, "motion_blur_scale", &self.motion_blur_scale);
        push_str(&mut out, "hud_placement", &self.hud_placement);
        push_str(&mut out, "hud_scale", &self.hud_scale);
        push_bool(&mut out, "perf_overlay", self.perf_overlay);
        push_bool(&mut out, "advisor", self.advisor);
        push_str(&mut out, "menu_style", &self.menu_style);
        push_str(&mut out, "menu_see", &self.menu_see);
        push_str(&mut out, "menu_text", &self.menu_text);
        push_u32(&mut out, "pipeline_wait_ms", self.pipeline_wait_ms);
        push_bool(&mut out, "nvapi_cvv", self.nvapi_cvv);
        push_str(&mut out, "neural_plugin_path", &self.neural_plugin_path);

        push_str(&mut out, "controls", &self.controls);
        push_str(&mut out, "prompts", &self.prompts);
        push_str(&mut out, "mouse_camera", &self.mouse_camera);
        push_f32(&mut out, "mouse_sens", self.mouse_sens);
        push_bool(&mut out, "mouse_invert_y", self.mouse_invert_y);
        push_bool(&mut out, "wheel_invert", self.wheel_invert);
        push_bool(&mut out, "map_mouse", self.map_mouse);
        push_bool(&mut out, "keyboard_driving", self.keyboard_driving);
        push_str(&mut out, "vehicle_auto_center", &self.vehicle_auto_center);
        push_bool(&mut out, "first_person", self.first_person);
        push_bool(&mut out, "ds_triggers", self.ds_triggers);
        push_bool(&mut out, "ds_trigger_rumble", self.ds_trigger_rumble);
        push_str(&mut out, "ds_lightbar", &self.ds_lightbar);

        push_bool(&mut out, "skip_intro", self.skip_intro);
        push_str(&mut out, "skip_bink", &self.skip_bink);
        push_bool(&mut out, "discord_rpc", self.discord_rpc);
        push_str(&mut out, "discord_app_id", &self.discord_app_id);

        push_bool(&mut out, "telemetry_enabled", self.telemetry_enabled);
        push_bool(&mut out, "dred_enabled", self.dred_enabled);
        push_bool(&mut out, "disable_watchdog", self.disable_watchdog);
        push_str(&mut out, "preload_threads", &self.preload_threads);
        push_u32(&mut out, "sim_vram_mb", self.sim_vram_mb);
        push_str(&mut out, "leave_out", &self.leave_out);
        for (k, v) in &self.game_extras {
            if !v.trim().is_empty() && v != "default" {
                let key = format!("extra.{k}");
                push_str(&mut out, &key, v);
            }
        }
        out
    }

    pub fn apply_toml(&mut self, text: &str) {
        let map = parse_kv(text);
        let get_s = |k: &str| map.get(k).cloned();
        let get_b = |k: &str| map.get(k).and_then(|v| match v.as_str() { "true" => Some(true), "false" => Some(false), _ => None });
        let get_u = |k: &str| map.get(k).and_then(|v| v.parse::<u32>().ok());
        let get_f = |k: &str| map.get(k).and_then(|v| v.parse::<f32>().ok());

        if let Some(v) = get_s("game_dir") { self.game_dir = v; }
        if let Some(v) = get_s("engine") {
            let trimmed = v.trim();
            if trimmed.to_ascii_lowercase().ends_with("victory.exe") {
                self.engine = r"engine\larp.exe".to_owned();
            } else {
                self.engine = v;
            }
        }
        if let Some(v) = get_s("engine_channel") {
            let norm = v.trim().to_ascii_lowercase();
            self.engine_channel = match norm.as_str() {
                "nvidia" | "amd" | "auto" => norm,
                _ => "auto".to_owned(),
            };
        }
        if let Some(v) = get_s("data_dir") { self.data_dir = v; }
        if let Some(v) = get_s("cache_dir") { self.cache_dir = v; }
        if let Some(v) = get_s("logs_dir") { self.logs_dir = v; }
        if let Some(v) = get_s("capa") { self.capa = v; }
        if let Some(v) = get_b("wizard_done") { self.wizard_done = v; }
        if let Some(v) = get_b("modo_avancado") { self.modo_avancado = v; }

        if let Some(v) = get_s("language") { self.language = v; }
        if let Some(v) = get_s("perfil") { self.perfil = v; }
        if let Some(v) = get_s("console") { self.console = v; }
        if let Some(v) = get_s("stream_budget") { self.stream_budget = v; }
        if let Some(v) = get_s("card_budget") { self.card_budget = v; }

        if let Some(v) = get_s("resolution") { self.resolution = v; }
        if let Some(v) = get_s("display_mode") {
            self.display_mode = if v == "fullscreen" { "borderless".to_owned() } else { v };
        }
        if let Some(v) = get_b("stretch") { self.stretch = v; }
        if let Some(v) = get_s("frame_rate") { self.frame_rate = v; }
        if let Some(v) = get_s("sync_interval") { self.sync_interval = v; }
        if let Some(v) = get_s("upscaler") { self.upscaler = v; }
        if let Some(v) = get_s("upscaler_mode") { self.upscaler_mode = v; }
        if let Some(v) = get_s("scaling_mode") { self.scaling_mode = v; }
        if let Some(v) = get_s("upscaler_sharpening") { self.upscaler_sharpening = v; }
        if let Some(v) = get_s("taa") { self.taa = v; }
        if let Some(v) = get_s("frame_generation") { self.frame_generation = v; }
        if let Some(v) = get_s("frame_generator") { self.frame_generator = v; }
        if let Some(v) = get_s("fg_backend") { self.fg_backend = v; }
        if let Some(v) = get_b("fg_hudless") { self.fg_hudless = v; }
        if let Some(v) = get_s("reflex") { self.reflex = v; }
        if let Some(v) = get_s("texture_detail") { self.texture_detail = v; }
        if let Some(v) = get_b("mfg_unlocker") { self.mfg_unlocker = v; }
        if let Some(v) = get_s("mfg_sha256") { self.mfg_sha256 = v; }
        if let Some(v) = get_b("hdr") { self.hdr = v; }
        if let Some(v) = get_u("hdr_max_nits") { self.hdr_max_nits = v; }
        if let Some(v) = get_u("hdr_paper_white") { self.hdr_paper_white = v; }
        if let Some(v) = get_f("exposure") { self.exposure = v.clamp(-2.0, 2.0); }
        if let Some(v) = get_s("gamma") { self.gamma = v; }
        if let Some(v) = get_s("motion_blur") { self.motion_blur = v; }
        if let Some(v) = get_s("motion_blur_limit") { self.motion_blur_limit = v; }
        if let Some(v) = get_s("motion_blur_scale") { self.motion_blur_scale = v; }
        if let Some(v) = get_s("hud_placement") { self.hud_placement = v; }
        if let Some(v) = get_s("hud_scale") { self.hud_scale = v; }
        if let Some(v) = get_b("perf_overlay") { self.perf_overlay = v; }
        if let Some(v) = get_b("advisor") { self.advisor = v; }
        if let Some(v) = get_s("menu_style") { self.menu_style = v; }
        if let Some(v) = get_s("menu_see") { self.menu_see = v; }
        if let Some(v) = get_s("menu_text") { self.menu_text = v; }
        if let Some(v) = get_u("pipeline_wait_ms") { self.pipeline_wait_ms = v; }
        if let Some(v) = get_b("nvapi_cvv") { self.nvapi_cvv = v; }
        if let Some(v) = get_s("neural_plugin_path") { self.neural_plugin_path = v; }

        if let Some(v) = get_s("controls") { self.controls = v; }
        if let Some(v) = get_s("prompts") { self.prompts = v; }
        if let Some(v) = get_s("mouse_camera") { self.mouse_camera = v; }
        if let Some(v) = get_f("mouse_sens") { self.mouse_sens = v.clamp(0.1, 10.0); }
        if let Some(v) = get_b("mouse_invert_y") { self.mouse_invert_y = v; }
        if let Some(v) = get_b("wheel_invert") { self.wheel_invert = v; }
        if let Some(v) = get_b("map_mouse") { self.map_mouse = v; }
        if let Some(v) = get_b("keyboard_driving") { self.keyboard_driving = v; }
        if let Some(v) = get_s("vehicle_auto_center") {
            self.vehicle_auto_center = match v.trim().to_ascii_lowercase().as_str() {
                "true" | "1" | "on" => "1".to_owned(),
                "false" | "0" | "off" => "0".to_owned(),
                "auto" => "auto".to_owned(),
                _ => v,
            };
        }
        if let Some(v) = get_b("first_person") { self.first_person = v; }
        if let Some(v) = get_b("ds_triggers") { self.ds_triggers = v; }
        if let Some(v) = get_b("ds_trigger_rumble") { self.ds_trigger_rumble = v; }
        if let Some(v) = get_s("ds_lightbar") { self.ds_lightbar = v; }

        if let Some(v) = get_b("skip_intro") { self.skip_intro = v; }
        if let Some(v) = get_s("skip_bink") { self.skip_bink = v; }
        if let Some(v) = get_b("discord_rpc") { self.discord_rpc = v; }
        if let Some(v) = get_s("discord_app_id") { self.discord_app_id = v; }

        if let Some(v) = get_b("telemetry_enabled") { self.telemetry_enabled = v; }
        if let Some(v) = get_b("dred_enabled") { self.dred_enabled = v; }
        if let Some(v) = get_b("disable_watchdog") { self.disable_watchdog = v; }
        if let Some(v) = get_s("preload_threads") { self.preload_threads = v; }
        if let Some(v) = get_u("sim_vram_mb") { self.sim_vram_mb = v; }
        if let Some(v) = get_s("leave_out") { self.leave_out = v; }
        for (k, v) in &map {
            if let Some(extra_key) = k.strip_prefix("extra.")
                && !extra_key.is_empty()
                && !v.trim().is_empty()
                && v != "default"
            {
                self.game_extras.insert(extra_key.to_owned(), v.clone());
            }
        }
    }
}

fn resolve_path(raw: &str, fallback: PathBuf) -> PathBuf {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return fallback;
    }
    let p = PathBuf::from(trimmed);
    if p.is_absolute() { p } else { base_dir().join(p) }
}

fn relativo_a(base: &Path, raw: &str) -> String {
    match Path::new(raw.trim()).strip_prefix(base) {
        Ok(resto) if !resto.as_os_str().is_empty() => resto.to_string_lossy().into_owned(),
        _ => raw.to_owned(),
    }
}

fn conferir_gravacao_em(pasta: &Path) -> Result<(), String> {
    let teste = pasta.join(format!(".gravacao-{}.tmp", std::process::id()));
    std::fs::write(&teste, b"ok").map_err(|e| {
        format!(
            "Não dá para gravar em:\n{}\n({e})\n\nAs configurações e os saves ficam nessa pasta. Extraia o pacote numa pasta em que a sua conta possa gravar e escolha a pasta do jogo no assistente.",
            pasta.display()
        )
    })?;
    let _ = std::fs::remove_file(&teste);
    Ok(())
}

fn mesmo_caminho(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| {
        p.to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_ascii_lowercase()
    };
    norm(a) == norm(b)
}

pub(crate) fn selecionar_motor(
    raw_engine: &str,
    channel: &str,
    vendor: crate::hardware::GpuVendor,
    nv: &Path,
    amd: &Path,
    custom: &Path,
) -> PathBuf {
    let trimmed = raw_engine.trim();
    if !trimmed.is_empty() && !mesmo_caminho(custom, nv) && !mesmo_caminho(custom, amd) {
        return custom.to_path_buf();
    }
    let prefer_amd = match channel {
        "amd" => true,
        "nvidia" => false,
        _ => vendor == crate::hardware::GpuVendor::Amd,
    };
    if prefer_amd {
        if amd.is_file() {
            amd.to_path_buf()
        } else if nv.is_file() {
            nv.to_path_buf()
        } else {
            amd.to_path_buf()
        }
    } else if nv.is_file() {
        nv.to_path_buf()
    } else if amd.is_file() {
        amd.to_path_buf()
    } else {
        nv.to_path_buf()
    }
}

fn parse_kv(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let k = k.trim().to_owned();
        let v = strip_toml_value(v.trim());
        map.insert(k, v);
    }
    map
}

fn strip_toml_value(v: &str) -> String {
    if let Some(inner) = v.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        out
    } else if let Some(inner) = v.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        inner.to_owned()
    } else {
        v.split('#').next().unwrap_or("").trim().to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_round_trip_preserves_fields() {
        let mut cfg = Launcher::default();
        cfg.game_dir = r"G:\Games\Title 1.0.2.1".to_owned();
        cfg.wizard_done = true;
        cfg.perfil = "vram12".to_owned();
        cfg.resolution = "3440x1440".to_owned();
        cfg.upscaler = "dlss".to_owned();
        cfg.frame_generation = "2x".to_owned();
        cfg.exposure = -0.5;
        cfg.pipeline_wait_ms = 12;
        cfg.language = "en".to_owned();
        cfg.stretch = true;
        cfg.card_budget = "8192".to_owned();
        cfg.taa = "0".to_owned();
        cfg.vehicle_auto_center = "auto".to_owned();
        cfg.disable_watchdog = true;
        cfg.game_extras.insert("shadow_soft_shadows".to_owned(), "low".to_owned());
        cfg.game_extras.insert("water_quality".to_owned(), "high".to_owned());

        let serialized = cfg.to_toml();
        let mut restored = Launcher::default();
        restored.apply_toml(&serialized);
        // Os caminhos da pasta de trabalho voltam relativos e apontam para o mesmo lugar.
        assert_eq!(restored.engine, r"engine\larp.exe");
        assert_eq!((restored.data_dir.as_str(), restored.cache_dir.as_str(), restored.logs_dir.as_str()), ("data", "cache", "logs"));
        assert_eq!(restored.engine_path(), cfg.engine_path());
        assert_eq!(restored.data_path(), cfg.data_path());
        (restored.engine, restored.data_dir) = (cfg.engine.clone(), cfg.data_dir.clone());
        (restored.cache_dir, restored.logs_dir) = (cfg.cache_dir.clone(), cfg.logs_dir.clone());
        assert_eq!(restored, cfg);
    }

    #[test]
    fn so_o_que_esta_na_pasta_de_trabalho_vira_relativo() {
        let base = Path::new(r"D:\Jogos\GTA\AconteseAMDLegacy");
        assert_eq!(relativo_a(base, r"D:\Jogos\GTA\AconteseAMDLegacy\data"), "data");
        assert_eq!(relativo_a(base, r"D:\Jogos\GTA\AconteseAMDLegacyVelho\data"), r"D:\Jogos\GTA\AconteseAMDLegacyVelho\data");
        assert_eq!(relativo_a(base, r"E:\saves"), r"E:\saves");
        assert_eq!(relativo_a(base, r"D:\Jogos\GTA\AconteseAMDLegacy"), r"D:\Jogos\GTA\AconteseAMDLegacy");
        assert_eq!(relativo_a(base, ""), "");
    }

    #[test]
    fn pasta_sem_gravacao_da_erro_com_o_caminho() {
        let pasta = std::env::temp_dir().join(format!("acontese-gravacao-{}", std::process::id()));
        let erro = conferir_gravacao_em(&pasta).unwrap_err();
        assert!(erro.contains(&pasta.display().to_string()));
        std::fs::create_dir_all(&pasta).unwrap();
        conferir_gravacao_em(&pasta).unwrap();
        assert_eq!(std::fs::read_dir(&pasta).unwrap().count(), 0);
        std::fs::remove_dir(pasta).unwrap();
    }

    #[test]
    fn toml_compatibilidade_legada_display_mode_e_auto_center() {
        let legacy = "\
display_mode = \"fullscreen\"\r\n\
vehicle_auto_center = false\r\n";
        let mut cfg = Launcher::default();
        cfg.apply_toml(legacy);
        assert_eq!(cfg.display_mode, "borderless");
        assert_eq!(cfg.vehicle_auto_center, "0");

        cfg.apply_toml("vehicle_auto_center = true\n");
        assert_eq!(cfg.vehicle_auto_center, "1");
    }

    #[test]
    fn migra_toml_legado_preservando_o_original() {
        let pasta = std::env::temp_dir().join(format!("acontese-migracao-nome-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let legado = pasta.join(TOML_LEGADO);
        let novo = pasta.join(NOME_TOML);
        let anterior = "perfil = 'custom'\nresolution = '1600x900'\n";
        std::fs::write(&legado, anterior).unwrap();
        let mut cfg = Launcher::carregar_da_pasta(&pasta);
        assert_eq!(cfg.resolution, "1600x900");
        assert!(!novo.exists());
        cfg.salvar_em(&novo).unwrap();
        cfg.resolution = "1280x720".to_owned();
        cfg.salvar_em(&novo).unwrap();
        assert_eq!(Launcher::carregar_da_pasta(&pasta).resolution, "1280x720");
        assert_eq!(std::fs::read_to_string(&legado).unwrap(), anterior);
        std::fs::remove_file(novo).unwrap();
        std::fs::remove_file(legado).unwrap();
        std::fs::remove_dir(pasta).unwrap();
    }

    #[test]
    fn subpasta_vira_a_base_e_herda_o_toml_antigo_sem_o_motor() {
        let pasta = std::env::temp_dir().join(format!("acontese-base-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).unwrap();
        assert_eq!(base_em(&pasta), pasta);
        let motor = pasta.join("engine").join("amd").join("larp.exe");
        let saves = pasta.join("data");
        std::fs::write(
            pasta.join(NOME_TOML),
            format!("perfil = 'custom'\nresolution = '1600x900'\nengine = '{}'\ndata_dir = '{}'\ncache_dir = '{}'\n", motor.display(), saves.display(), pasta.join("cache").display()),
        )
        .unwrap();
        let sub = pasta.join(PASTA_BASE);
        std::fs::create_dir_all(&sub).unwrap();
        assert_eq!(base_em(&pasta), sub);
        let cfg = Launcher::carregar(&pasta);
        assert_eq!(cfg.resolution, "1600x900");
        assert_eq!(cfg.data_dir, saves.to_string_lossy());
        assert_eq!(cfg.engine, Launcher::default().engine);
        assert_eq!(cfg.cache_dir, Launcher::default().cache_dir);
        // Caminhos relativos ou vazios partiam da pasta do executável; um motor que sumiu dá lugar ao do pacote.
        for (dados, espera) in [("data", "data"), ("", "data"), ("meus-saves", "meus-saves")] {
            std::fs::write(pasta.join(NOME_TOML), format!("perfil = 'custom'\nengine = 'Z:\\sumiu\\larp.exe'\ndata_dir = '{dados}'\n")).unwrap();
            let cfg = Launcher::carregar(&pasta);
            assert_eq!(cfg.data_dir, pasta.join(espera).to_string_lossy());
            assert_eq!(cfg.engine, Launcher::default().engine);
        }
        // Sem configuração antiga, os saves ficam na pasta de trabalho.
        std::fs::remove_file(pasta.join(NOME_TOML)).unwrap();
        assert_eq!(Launcher::carregar(&pasta).data_dir, Launcher::default().data_dir);
        std::fs::write(sub.join(NOME_TOML), "perfil = 'custom'\nresolution = '1280x720'\n").unwrap();
        assert_eq!(Launcher::carregar(&pasta).resolution, "1280x720");
        std::fs::remove_dir_all(pasta).unwrap();
    }

    #[test]
    fn carregamento_aplica_rx580_e_preserva_ajustes_manuais() {
        for perfil in ["", "auto", "rx580", "rx580_o2_qualidade", "vram8", "vram12", "vram16", "max_fps"] {
            let texto = if perfil.is_empty() { String::new() } else { format!("perfil = '{perfil}'\n") };
            let cfg = Launcher::carregar_toml(&texto);
            assert!(cfg.perfil_migrado, "{perfil}");
            assert_eq!(cfg.perfil, "rx580_qualidade_1080p", "{perfil}");
            assert_eq!(cfg.resolution, "1920x1080", "{perfil}");
            assert_eq!(cfg.stream_budget, "3000", "{perfil}");
            assert_eq!(cfg.upscaler, "dittosr", "{perfil}");
            assert_eq!(cfg.upscaler_mode, "balanced", "{perfil}");
            assert_eq!(cfg.frame_generation, "off", "{perfil}");
        }
        let d = Launcher::carregar_toml("perfil = 'rx580_o3_desempenho'\nresolution = '1280x720'\n");
        assert!(!d.perfil_migrado);
        assert_eq!(d.perfil, "rx580_o3_desempenho");
        assert_eq!(d.resolution, "1280x720");
        let cfg = Launcher::carregar_toml("perfil = 'custom'\nresolution = '1600x900'\n");
        assert_eq!(cfg.perfil, "custom");
        assert_eq!(cfg.resolution, "1600x900");
    }

    #[test]
    fn toml_legado_aspas_simples_e_migra_victory() {
        let legacy = "\
game_dir = \".\"\r\n\
engine = 'engine\\victory.exe'\r\n\
data_dir = 'E:\\AconteseNvidia\\data'\r\n\
cache_dir = 'E:\\victory-data\\cache-v036'\r\n";
        let mut cfg = Launcher::default();
        cfg.apply_toml(legacy);
        assert_eq!(cfg.game_dir, ".");
        assert_eq!(cfg.engine, r"engine\larp.exe");
        assert!(cfg.engine_path().ends_with(r"engine\larp.exe"));
        assert_eq!(cfg.data_dir, r"E:\AconteseNvidia\data");
        assert_eq!(cfg.cache_dir, r"E:\victory-data\cache-v036");
    }

    #[test]
    fn selecionar_motor_detecta_amd_nvidia_e_custom() {
        use crate::hardware::GpuVendor;
        let base = std::env::temp_dir().join(format!("acontese-motor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let nv = base.join("engine").join("larp.exe");
        let amd = base.join("engine").join("amd").join("larp.exe");
        let custom = base.join("outro").join("larp-custom.exe");
        std::fs::create_dir_all(amd.parent().unwrap()).unwrap();
        std::fs::create_dir_all(custom.parent().unwrap()).unwrap();

        // Apenas motor AMD presente -> AMD e NVIDIA usam AMD como fallback.
        std::fs::write(&amd, b"amd").unwrap();
        assert_eq!(selecionar_motor("", "auto", GpuVendor::Amd, &nv, &amd, &nv), amd);
        assert_eq!(selecionar_motor("", "auto", GpuVendor::Nvidia, &nv, &amd, &nv), amd);

        // Ambos presentes -> auto escolhe por GPU; canal forçado sobrescreve.
        std::fs::write(&nv, b"nv").unwrap();
        assert_eq!(selecionar_motor("engine\\larp.exe", "auto", GpuVendor::Amd, &nv, &amd, &nv), amd);
        assert_eq!(selecionar_motor("engine\\larp.exe", "auto", GpuVendor::Nvidia, &nv, &amd, &nv), nv);
        assert_eq!(selecionar_motor("engine\\larp.exe", "amd", GpuVendor::Nvidia, &nv, &amd, &nv), amd);
        assert_eq!(selecionar_motor("engine\\larp.exe", "nvidia", GpuVendor::Amd, &nv, &amd, &nv), nv);

        // Caminho customizado fora de engine\{amd\} tem prioridade.
        assert_eq!(selecionar_motor(r"outro\larp-custom.exe", "amd", GpuVendor::Amd, &nv, &amd, &custom), custom);
        let _ = std::fs::remove_dir_all(&base);
    }
}
