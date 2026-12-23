//! Perfis automáticos por hardware (estilo Project Alpha): aplicam em 1 clique
//! os melhores ajustes para 8 GB VRAM / 16 GB RAM, 12 GB VRAM, 16 GB+ Series X
//! ou Máximo FPS Nativo.

use crate::config::Launcher;
use crate::hardware::{GpuVendor, HardwareInfo};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perfil {
    /// RX 580 Turbo (720p): DittoSR Desempenho + MVFG 2x (40 FPS) + passes otimizados + anti-crash VRAM.
    Rx580Turbo,
    /// RX 580 Desempenho (720p): DittoSR Ultra Desempenho.
    Rx580Desempenho,
    /// RX 580 Qualidade (1080p): DittoSR Balanced, render 1120x624. O perfil em uso na placa de referência.
    Rx580Qualidade,
    Vram8,
    Vram12,
    Vram16,
    MaxFps,
    Custom,
}

impl Perfil {
    pub const ALL: [Perfil; 8] = [
        Perfil::Rx580Turbo,
        Perfil::Rx580Qualidade,
        Perfil::Rx580Desempenho,
        Perfil::Vram8,
        Perfil::Vram12,
        Perfil::Vram16,
        Perfil::MaxFps,
        Perfil::Custom,
    ];

    /// Acontese AMD Legacy: apenas os perfis calibrados da RX 580 ficam destravados. Os demais seguem travados até
    /// serem medidos nesta linha de placas. `Custom` identifica ajustes manuais, sem ser um perfil selecionável.
    pub fn liberado(self) -> bool {
        matches!(self, Perfil::Rx580Turbo | Perfil::Rx580Desempenho | Perfil::Rx580Qualidade)
    }

    /// O perfil que vale de fato: um travado vira o perfil RX 580 Qualidade.
    pub fn efetivo(self) -> Perfil {
        if self.liberado() { self } else { Perfil::Rx580Qualidade }
    }

    pub fn id(self) -> &'static str {
        match self {
            Perfil::Rx580Turbo => "rx580_turbo_720p",
            Perfil::Rx580Desempenho => "rx580_o3_desempenho",
            Perfil::Rx580Qualidade => "rx580_qualidade_1080p",
            Perfil::Vram8 => "vram8",
            Perfil::Vram12 => "vram12",
            Perfil::Vram16 => "vram16",
            Perfil::MaxFps => "max_fps",
            Perfil::Custom => "custom",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "rx580_turbo_720p" => Perfil::Rx580Turbo,
            "rx580_o3_desempenho" => Perfil::Rx580Desempenho,
            "rx580_qualidade_1080p" | "rx580_o2_qualidade" | "rx580" => Perfil::Rx580Qualidade,
            "vram8" => Perfil::Vram8,
            "vram12" => Perfil::Vram12,
            "vram16" => Perfil::Vram16,
            "max_fps" => Perfil::MaxFps,
            _ => Perfil::Custom,
        }
    }

    pub fn titulo(self) -> &'static str {
        match self {
            Perfil::Rx580Turbo => "RX 580 Turbo (720p · 40 FPS)",
            Perfil::Rx580Desempenho => "RX 580 Desempenho (720p)",
            Perfil::Rx580Qualidade => "RX 580 Qualidade (1080p)",
            Perfil::Vram8 => "8 GB VRAM / 16 GB RAM",
            Perfil::Vram12 => "12 GB VRAM (Equilibrado)",
            Perfil::Vram16 => "16 GB+ Series X (Qualidade)",
            Perfil::MaxFps => "Máximo FPS Nativo",
            Perfil::Custom => "Personalizado",
        }
    }

    pub fn descricao(self) -> &'static str {
        match self {
            Perfil::Rx580Turbo => "Otimização máxima ArchiveX para RX 580: 1280x720 nítido (DittoSR Desempenho + MVFG 2x), texturas médias, passes RT/espelhos pulados e limite seguro de VRAM anti-crash",
            Perfil::Rx580Desempenho => "Foco em FPS na RX 580: Series S, 1280x720, DittoSR Ultra Desempenho (render 432x240), barreira otimizada e 1 cascata de sombra. Não remedido com o motor da 0.3.0",
            Perfil::Rx580Qualidade => "O perfil em uso na placa de referência: Series S, 1920x1080, DittoSR Balanced (render 1120x624), reflexos RT nível 6, streaming de 3000 MB e 1 cascata de sombra",
            Perfil::Vram8 => "Para placas de 8 GB: Series S em 1080p, texturas um nível abaixo e DLSS/FSR em Desempenho",
            Perfil::Vram12 => "Para placas de 12 GB: Series X em 1080p com DLSS/FSR em Desempenho",
            Perfil::Vram16 => "Para 16 GB ou mais: Series X em 1440p, DLSS/FSR em Qualidade e Frame Gen 2x",
            Perfil::MaxFps => "Series S mirando 60 FPS estáveis, sem geração de quadros",
            Perfil::Custom => "Suas escolhas nas abas Gráficos e Controles",
        }
    }

    /// O nome curto, para os botões de perfil da tela inicial.
    pub fn titulo_curto(self) -> &'static str {
        match self {
            Perfil::Rx580Turbo => "RX 580 Turbo",
            Perfil::Rx580Desempenho => "RX 580 Desempenho",
            Perfil::Rx580Qualidade => "RX 580 Qualidade",
            Perfil::Vram8 => "Leve",
            Perfil::Vram12 => "Equilibrado",
            Perfil::Vram16 => "Qualidade",
            Perfil::MaxFps => "Máx FPS",
            Perfil::Custom => "Meu ajuste",
        }
    }

    /// A linha de baixo do botão de perfil (para quem é).
    pub fn sub(self) -> &'static str {
        match self {
            Perfil::Rx580Turbo => "720p · 40 FPS",
            Perfil::Rx580Desempenho => "720p",
            Perfil::Rx580Qualidade => "1080p, padrão",
            Perfil::Vram8 => "8 GB",
            Perfil::Vram12 => "12 GB",
            Perfil::Vram16 => "16 GB+",
            Perfil::MaxFps => "sem FG",
            Perfil::Custom => "manual",
        }
    }
}

pub fn aplicar(cfg: &mut Launcher, perfil: Perfil, hw: Option<&HardwareInfo>) {
    // Acontese AMD Legacy: perfis travados não se aplicam; vale o perfil RX 580 Qualidade.
    let perfil = perfil.efetivo();
    cfg.perfil = perfil.id().to_owned();
    let is_nvidia = hw.is_some_and(|h| h.vendor == GpuVendor::Nvidia);
    let need_cvv = hw.is_some_and(|h| h.vendor == GpuVendor::Nvidia && !h.gpu_upload_suportado);
    match perfil {
        Perfil::Rx580Turbo => {
            // ArchiveX Turbo 720p: DittoSR Desempenho (656x368 -> 720p nítido) + MVFG 2x nativo + VRAM segura anti-crash.
            cfg.console = "series-s".to_owned();
            cfg.resolution = "1280x720".to_owned();
            cfg.stream_budget = "2800".to_owned();
            cfg.card_budget = "5120".to_owned();
            cfg.frame_rate = "60".to_owned();
            cfg.upscaler = "dittosr".to_owned();
            cfg.upscaler_mode = "performance".to_owned();
            cfg.upscaler_sharpening = "off".to_owned();
            cfg.taa = "0".to_owned();
            cfg.texture_detail = "2 levels down".to_owned();
            cfg.frame_generation = "2x".to_owned();
            cfg.frame_generator = "mvfg".to_owned();
            cfg.fg_backend = "ngx".to_owned();
            cfg.fg_hudless = true;
            cfg.motion_blur = "off".to_owned();
            cfg.reflex = "off".to_owned();
            cfg.exposure = 0.5;
            cfg.pipeline_wait_ms = 16;
            cfg.preload_threads = "8".to_owned();
            cfg.nvapi_cvv = false;
            cfg.game_extras.clear();
            for (k, v) in RX580_TURBO_JOGO {
                cfg.game_extras.insert((*k).to_owned(), (*v).to_owned());
            }
        }
        Perfil::Rx580Qualidade => {
            // O perfil em uso na RX 580 2048SP 8 GB: 1080p Balanced (render 1120x624), RT nível 6, streaming de 3000 MB.
            cfg.console = "series-s".to_owned();
            cfg.resolution = "1920x1080".to_owned();
            cfg.stream_budget = "3000".to_owned();
            cfg.frame_rate = "30".to_owned();
            cfg.upscaler = "dittosr".to_owned();
            cfg.upscaler_mode = "balanced".to_owned();
            cfg.upscaler_sharpening = "off".to_owned();
            cfg.texture_detail = "2 levels down".to_owned();
            cfg.frame_generation = "off".to_owned();
            cfg.frame_generator = "mvfg".to_owned();
            cfg.fg_backend = "streamline".to_owned();
            cfg.fg_hudless = true;
            cfg.motion_blur = "off".to_owned();
            cfg.reflex = "off".to_owned();
            cfg.exposure = 0.5;
            cfg.pipeline_wait_ms = 20;
            cfg.preload_threads = "8".to_owned();
            cfg.nvapi_cvv = false;
            cfg.game_extras.clear();
            for (k, v) in RX580_QUALIDADE_JOGO {
                cfg.game_extras.insert((*k).to_owned(), (*v).to_owned());
            }
        }
        Perfil::Rx580Desempenho => {
            // 720p Ultra Desempenho, calibrado na RX 580 2048SP 8 GB com o motor da 0.2.0.
            cfg.console = "series-s".to_owned();
            cfg.resolution = "1280x720".to_owned();
            cfg.stream_budget = "default".to_owned();
            cfg.frame_rate = "30".to_owned();
            cfg.upscaler = "dittosr".to_owned();
            cfg.upscaler_mode = "ultra performance".to_owned();
            cfg.upscaler_sharpening = "off".to_owned();
            cfg.texture_detail = "2 levels down".to_owned();
            cfg.frame_generation = "off".to_owned();
            cfg.frame_generator = "mvfg".to_owned();
            cfg.motion_blur = "off".to_owned();
            cfg.reflex = "off".to_owned();
            cfg.exposure = 0.5;
            cfg.pipeline_wait_ms = 20;
            cfg.nvapi_cvv = false;
            cfg.game_extras.clear();
            for (k, v) in RX580_JOGO {
                cfg.game_extras.insert((*k).to_owned(), (*v).to_owned());
            }
        }
        Perfil::Vram8 => {
            cfg.console = "series-s".to_owned();
            cfg.resolution = "1920x1080".to_owned();
            cfg.stream_budget = "2000".to_owned();
            cfg.frame_rate = "60".to_owned();
            cfg.upscaler = if is_nvidia { "dlss" } else { "fsr" }.to_owned();
            cfg.upscaler_mode = "performance".to_owned();
            cfg.texture_detail = "2 levels down".to_owned();
            cfg.frame_generation = "off".to_owned();
            cfg.pipeline_wait_ms = 8;
            cfg.nvapi_cvv = need_cvv;
        }
        Perfil::Vram12 => {
            cfg.console = "series-x".to_owned();
            cfg.resolution = "1920x1080".to_owned();
            cfg.stream_budget = "4000".to_owned();
            cfg.frame_rate = "60".to_owned();
            cfg.upscaler = if is_nvidia { "dlss" } else { "fsr" }.to_owned();
            cfg.upscaler_mode = "performance".to_owned();
            cfg.texture_detail = "full".to_owned();
            cfg.frame_generation = "off".to_owned();
            cfg.pipeline_wait_ms = 8;
            cfg.nvapi_cvv = need_cvv;
        }
        Perfil::Vram16 => {
            cfg.console = "series-x".to_owned();
            cfg.resolution = "2560x1440".to_owned();
            cfg.stream_budget = "default".to_owned();
            cfg.frame_rate = "60".to_owned();
            cfg.upscaler = if is_nvidia { "dlss" } else { "fsr" }.to_owned();
            cfg.upscaler_mode = "quality".to_owned();
            cfg.texture_detail = "full".to_owned();
            cfg.frame_generation = "2x".to_owned();
            cfg.frame_generator = if is_nvidia { "dlss" } else { "fsr" }.to_owned();
            cfg.pipeline_wait_ms = 8;
            cfg.nvapi_cvv = need_cvv;
        }
        Perfil::MaxFps => {
            cfg.console = "series-s".to_owned();
            cfg.resolution = "1920x1080".to_owned();
            cfg.stream_budget = "3000".to_owned();
            cfg.frame_rate = "60".to_owned();
            cfg.upscaler = if is_nvidia { "dlss" } else { "fsr" }.to_owned();
            cfg.upscaler_mode = "performance".to_owned();
            cfg.texture_detail = "full".to_owned();
            cfg.frame_generation = "off".to_owned();
            cfg.reflex = if is_nvidia { "boost" } else { "on" }.to_owned();
            cfg.pipeline_wait_ms = 8;
            cfg.nvapi_cvv = need_cvv;
        }
        Perfil::Custom => {}
    }
}

/// Opções balanceadas para 720p nítido e alto FPS na RX 580 (texturas médias + efeitos pesados no mínimo/off).
const RX580_TURBO_JOGO: &[(&str, &str)] = &[
    ("alpha_transmission", "low"),
    ("bvh_quality", "low"),
    ("decal_quality", "low"),
    ("decoration_texture_shift", "0"),
    ("deepsurface_quality", "low"),
    ("directional_screen_space_shadow_quality", "0"),
    ("directional_shadow_quality", "low"),
    ("fur_display_quality", "low"),
    ("global_illumination_quality", "low"),
    ("graphics_quality_preset", "0"),
    ("grass_lod", "0.25"),
    ("hair_gpu_memory_budget", "low"),
    ("hair_simulation_quality", "low"),
    ("imposter_quality", "low"),
    ("lighting_quality", "medium"),
    ("local_shadow_quality", "low"),
    ("map_msaa", "off"),
    ("mirror_quality", "low"),
    ("object_detail_distance", "0.4"),
    ("particle_quality", "low"),
    ("people_props_texture_limit", "medium"),
    ("people_texture_limit", "medium"),
    ("pom_quality", "low"),
    ("reflection_quality", "low"),
    ("rt_directional_shadows", "low"),
    ("rt_dynamic_shadows", "off"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("shadow_alpha_shadow_quality", "low"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_grass_shadows", "low"),
    ("shadow_long_shadows", "off"),
    ("shadow_particle_shadows", "off"),
    ("shadow_soft_shadows", "low"),
    ("small_cull_threshold", "3"),
    ("ssro_sample_count", "1"),
    ("subsurface_scatter_quality", "low"),
    ("tessellation", "low"),
    ("texture_quality", "medium"),
    ("texture_streaming_quality", "low"),
    ("timecycle_quality", "low"),
    ("tree_quality", "low"),
    ("tree_tessellation_enabled", "off"),
    ("vehicle_hd_count", "0"),
    ("vehicle_texture_limit", "medium"),
    ("volumetrics_lighting_quality", "low"),
    ("volumetrics_quality", "low"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
    ("water_lighting_quality", "low"),
    ("water_quality", "low"),
    ("water_reflection_res_x", "256"),
    ("water_reflection_res_y", "128"),
    ("water_reflection_ssr", "off"),
    ("water_simulation_quality", "low"),
    ("water_surface_wave_sim_quality", "low"),
    ("water_tessellation_quality", "low"),
    ("weapon_texture_limit", "medium"),
];

/// As opções do jogo do perfil validado na RX 580 (dez/2026). Ver README: fps medido e condições.
const RX580_JOGO: &[(&str, &str)] = &[
    ("alpha_transmission", "high"),
    ("bvh_quality", "low"),
    ("decal_quality", "high"),
    ("decoration_texture_shift", "0"),
    ("deepsurface_quality", "high"),
    ("directional_screen_space_shadow_quality", "0"),
    ("directional_shadow_quality", "medium"),
    ("fur_display_quality", "medium"),
    ("global_illumination_quality", "medium"),
    ("graphics_quality_preset", "0"),
    ("grass_lod", "0.5"),
    ("hair_gpu_memory_budget", "low"),
    ("hair_simulation_quality", "low"),
    ("imposter_quality", "low"),
    ("lighting_quality", "medium"),
    ("local_shadow_quality", "low"),
    ("map_msaa", "off"),
    ("mirror_quality", "low"),
    ("object_detail_distance", "0.5"),
    ("particle_quality", "medium"),
    ("people_props_texture_limit", "low"),
    ("people_texture_limit", "low"),
    ("pom_quality", "medium"),
    ("reflection_quality", "low"),
    ("rt_directional_shadows", "low"),
    ("rt_dynamic_shadows", "off"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("shadow_alpha_shadow_quality", "low"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_grass_shadows", "low"),
    ("shadow_long_shadows", "off"),
    ("shadow_particle_shadows", "off"),
    ("shadow_soft_shadows", "high"),
    ("small_cull_threshold", "2"),
    ("ssro_sample_count", "2"),
    ("subsurface_scatter_quality", "medium"),
    ("tessellation", "low"),
    ("texture_quality", "low"),
    ("texture_streaming_quality", "low"),
    ("timecycle_quality", "low"),
    ("tree_quality", "low"),
    ("tree_tessellation_enabled", "off"),
    ("vehicle_hd_count", "0"),
    ("vehicle_texture_limit", "low"),
    ("volumetrics_lighting_quality", "low"),
    ("volumetrics_quality", "low"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
    ("water_lighting_quality", "high"),
    ("water_quality", "low"),
    ("water_reflection_res_x", "256"),
    ("water_reflection_res_y", "128"),
    ("water_reflection_ssr", "on"),
    ("water_simulation_quality", "low"),
    ("water_surface_wave_sim_quality", "low"),
    ("water_tessellation_quality", "low"),
    ("weapon_texture_limit", "low"),
];

/// As 58 opções do jogo do perfil RX 580 Qualidade (1080p).
const RX580_QUALIDADE_JOGO: &[(&str, &str)] = &[
    ("directional_shadow_quality", "low"),
    ("global_illumination_quality", "low"),
    ("graphics_quality_preset", "0"),
    ("lighting_quality", "medium"),
    ("local_shadow_quality", "low"),
    ("mirror_quality", "medium"),
    ("particle_quality", "medium"),
    ("reflection_quality", "low"),
    ("subsurface_scatter_quality", "low"),
    ("tessellation", "low"),
    ("texture_quality", "medium"),
    ("volumetrics_quality", "low"),
    ("water_quality", "medium"),
    ("alpha_transmission", "low"),
    ("bvh_quality", "low"),
    ("decal_quality", "medium"),
    ("decoration_texture_shift", "0"),
    ("deepsurface_quality", "medium"),
    ("directional_screen_space_shadow_quality", "0"),
    ("fur_display_quality", "low"),
    ("grass_lod", "0.5"),
    ("hair_gpu_memory_budget", "low"),
    ("hair_simulation_quality", "low"),
    ("object_detail_distance", "0.5"),
    ("small_cull_threshold", "1"),
    ("texture_streaming_quality", "low"),
    ("people_texture_limit", "high"),
    ("people_props_texture_limit", "high"),
    ("pom_quality", "medium"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("shadow_alpha_shadow_quality", "low"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_grass_shadows", "low"),
    ("shadow_long_shadows", "off"),
    ("shadow_particle_shadows", "off"),
    ("shadow_soft_shadows", "low"),
    ("ssro_sample_count", "1"),
    ("tree_quality", "low"),
    ("tree_tessellation_enabled", "off"),
    ("imposter_quality", "low"),
    ("vehicle_texture_limit", "medium"),
    ("vehicle_hd_count", "0"),
    ("volumetrics_lighting_quality", "low"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
    ("water_lighting_quality", "low"),
    ("water_reflection_res_x", "512"),
    ("water_reflection_res_y", "256"),
    ("water_reflection_ssr", "off"),
    ("water_simulation_quality", "medium"),
    ("water_surface_wave_sim_quality", "medium"),
    ("water_tessellation_quality", "low"),
    ("weapon_texture_limit", "medium"),
    ("map_msaa", "off"),
    ("timecycle_quality", "low"),
    ("texture_distance_far_3", "default"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Acontese AMD Legacy: perfis RX 580 liberados; qualquer perfil travado vira o RX 580 Qualidade.
    #[test]
    fn apenas_os_dois_perfis_rx580_estao_liberados() {
        for p in Perfil::ALL {
            let mut cfg = Launcher::default();
            aplicar(&mut cfg, p, None);
            let esperado_liberado = matches!(p, Perfil::Rx580Turbo | Perfil::Rx580Desempenho | Perfil::Rx580Qualidade);
            assert_eq!(p.liberado(), esperado_liberado, "{p:?}");
            if p == Perfil::Rx580Turbo {
                assert_eq!(cfg.perfil, "rx580_turbo_720p", "{p:?}");
                assert_eq!(cfg.upscaler_mode, "performance", "{p:?}");
                assert_eq!(cfg.resolution, "1280x720", "{p:?}");
                assert_eq!(cfg.frame_generation, "2x", "{p:?}");
            } else if p == Perfil::Rx580Desempenho {
                assert_eq!(cfg.perfil, "rx580_o3_desempenho", "{p:?}");
                assert_eq!(cfg.upscaler_mode, "ultra performance", "{p:?}");
            } else {
                assert_eq!(cfg.perfil, "rx580_qualidade_1080p", "{p:?}");
                assert_eq!(cfg.upscaler_mode, "balanced", "{p:?}");
                assert_eq!(cfg.resolution, "1920x1080", "{p:?}");
            }
            assert_eq!(Perfil::from_id(&cfg.perfil).id(), cfg.perfil, "{p:?}");
            assert_eq!(cfg.upscaler, "dittosr", "{p:?}");
        }
    }
}
