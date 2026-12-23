//! Notas do launcher, da versão mais recente para a mais antiga.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagMudanca {
    Novo,
    Melhoria,
    Correcao,
}

impl TagMudanca {
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Novo => "NOVO",
            Self::Melhoria => "MELHORIA",
            Self::Correcao => "CORREÇÃO",
        }
    }
}

#[derive(Debug)]
pub struct ItemMudanca {
    pub tag: TagMudanca,
    pub texto: &'static str,
}

#[derive(Debug)]
pub struct VersaoNotas {
    pub versao: &'static str,
    pub data: &'static str,
    pub titulo: &'static str,
    pub itens: &'static [ItemMudanca],
}

pub const HISTORICO: &[VersaoNotas] = &[
    VersaoNotas {
        versao: "v0.3.0",
        data: "19/12/2026",
        titulo: "AMD Legacy: RX 580 em 1080p",
        itens: &[
            ItemMudanca { tag: TagMudanca::Novo, texto: "Perfil RX 580 Qualidade (1080p), agora o padrão: 1920x1080 com DittoSR Balanced." },
            ItemMudanca { tag: TagMudanca::Novo, texto: "Extraia o ZIP na pasta do jogo e abra: o lançador acha o jogo e o motor sozinho." },
            ItemMudanca { tag: TagMudanca::Novo, texto: "Executável de início direto, em Configurações > Atalhos." },
            ItemMudanca { tag: TagMudanca::Melhoria, texto: "Motor com shaders mais leves na RX 580 e preparo de shaders com o mesmo ambiente do jogo." },
            ItemMudanca { tag: TagMudanca::Melhoria, texto: "Saves, cache e logs numa pasta só do lançador (ArchiveX)." },
        ],
    },
    VersaoNotas {
        versao: "v1.3.0",
        data: "08/12/2026",
        titulo: "Auto-detecção NVIDIA/AMD e motor LarpCity v1.2.4",
        itens: &[
            ItemMudanca { tag: TagMudanca::Novo, texto: "Auto-detecção NVIDIA/AMD: usa engine\\larp.exe (NVIDIA) ou engine\\amd\\larp.exe (AMD Radeon WIP) no mesmo launcher." },
            ItemMudanca { tag: TagMudanca::Melhoria, texto: "Motor atualizado para LarpCity v1.2.4 (e canal v1.2.4-amd WIP para testes AMD com Anti-Lag 2 e fsr_fg_version)." },
            ItemMudanca { tag: TagMudanca::Melhoria, texto: "Atualizando da v1.2.0 ou anterior: a 1ª partida recompila o cache de shaders/pipelines uma vez (Cache: FULL)." },
        ],
    },
    VersaoNotas {
        versao: "v1.2.0",
        data: "07/12/2026",
        titulo: "Motor LARP v1.2.0",
        itens: &[
            ItemMudanca { tag: TagMudanca::Melhoria, texto: "Motor atualizado para o LARP v1.2.0: correções de sombras, RT e shaders, e proteção de VRAM/RAM em placas de 8–10 GB." },
            ItemMudanca { tag: TagMudanca::Melhoria, texto: "A 1ª partida depois da atualização recompila o cache de shaders uma vez (alguns minutos)." },
        ],
    },
    VersaoNotas {
        versao: "v1.1.1",
        data: "06/12/2026",
        titulo: "Visual Leonida e menu F10 completo",
        itens: &[
            ItemMudanca { tag: TagMudanca::Novo, texto: "Visual Leonida e logo AN na janela, na barra lateral e nos atalhos." },
            ItemMudanca { tag: TagMudanca::Correcao, texto: "Todas as opções do menu F10 do LARP estão desbloqueadas." },
        ],
    },
    VersaoNotas {
        versao: "v1.1.0",
        data: "06/12/2026",
        titulo: "Motor LARP e telemetria ao vivo",
        itens: &[
            ItemMudanca { tag: TagMudanca::Melhoria, texto: "Motor atualizado para a base LARP v1.1.6+, com migração das configurações da v1.0." },
            ItemMudanca { tag: TagMudanca::Novo, texto: "Assistente de primeiros passos e monitor de FPS, memória e gargalos em tempo real." },
        ],
    },
    VersaoNotas {
        versao: "v1.0.1",
        data: "01/12/2026",
        titulo: "Launcher VIctory em repositório próprio",
        itens: &[
            ItemMudanca { tag: TagMudanca::Novo, texto: "Pacote portátil com o motor VIctory e atualizações assinadas." },
            ItemMudanca { tag: TagMudanca::Novo, texto: "Simulação de orçamento de memória para PCs com 8 GB de VRAM e 16 GB de RAM." },
        ],
    },
];

pub fn novidades_recentes() -> &'static VersaoNotas {
    &HISTORICO[0]
}
