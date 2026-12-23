<p align="center">
  <img src="docs/banner-archivex.jpg" alt="ArchiveX Launcher" width="460" />
</p>

<h1 align="center">ArchiveX Launcher — Edição AMD Legacy (RX 580)</h1>

<p align="center">
  Launcher nativo em Rust (Win32 + Direct2D) com visual <strong>Preto &amp; Roxo Escuro</strong>, focado em desempenho, estabilidade e anti-crash em placas AMD sem Mesh Shaders (como a <strong>Radeon RX 580 8 GB</strong>).
</p>

<p align="center">
  <a href="https://github.com/Vinkasbr1/ArchiveX-Launcher/releases/latest">
    <img src="https://img.shields.io/github/v/release/Vinkasbr1/ArchiveX-Launcher?style=for-the-badge&color=7C3AED&label=Vers%C3%A3o" alt="Versão" />
  </a>
  <a href="https://github.com/Vinkasbr1/ArchiveX-Launcher/releases">
    <img src="https://img.shields.io/github/downloads/Vinkasbr1/ArchiveX-Launcher/total?style=for-the-badge&color=5B21B6&label=Downloads" alt="Downloads" />
  </a>
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-6D28D9?style=for-the-badge" alt="Windows" />
  <img src="https://img.shields.io/badge/GPU-AMD%20RX%20580%208GB-8B5CF6?style=for-the-badge" alt="RX 580" />
  <img src="https://img.shields.io/badge/Licen%C3%A7a-GPL--3.0-4C1D95?style=for-the-badge" alt="GPL-3.0" />
</p>

<p align="center">
  <a href="https://github.com/Vinkasbr1/ArchiveX-Launcher/releases/latest"><strong>⬇️ Baixar a última versão (ArchiveX-v1.0.1-RX580-Win64.zip)</strong></a>
</p>

---

> [!IMPORTANT]
> **Este repositório NÃO contém arquivos do jogo.** Você precisa da sua própria cópia legal dos arquivos (`game_scarlett_master.exe`) para utilizar o launcher.

---

## Como o projeto começou

O **ArchiveX Launcher** nasceu da necessidade real de rodar o jogo de forma jogável e estável em uma **AMD Radeon RX 580 2048SP (8 GB VRAM)** com **16 GB de RAM** no Windows 10.

No início dos testes:
- O jogo abria travado entre **11 e 14 FPS** em áreas abertas, com a GPU em 100% e picos acima de **140 ms por frame**.
- A cada poucos minutos ocorriam resets de driver (`0x887A0005` / `VK_ERROR_DEVICE_LOST`), quedas por pressão de memória e fechamentos pelo watchdog interno.
- Faltava também uma interface leve, moderna e prática para alternar perfis da RX 580, pré-carregar shaders e exibir o status do jogo no Discord.

Depois de várias rodadas de testes, análise de logs de telemetria, ajustes de fila única no Vulkan/vkd3d-proton, corte cirúrgico de passes pesados de Ray Tracing e calibração do **DittoSR** em 720p:
- O desempenho saiu de **11–14 FPS instáveis** para **19–24 FPS nativos limpos e estáveis** em 720p (e até **35–40+ FPS** com geração de quadros).
- Os travamentos de fila (`vr -4`) e quedas prematuras foram eliminados com **fila única (`LARP_ONE_QUEUE=1` + `LARP_COPY_ON_GRAPHICS=1`)**, **TDR 10s**, **273 shaders pesados pulados com segurança** e orçamento de memória calibrado (`3000 MB` streaming / `5120 MB` VRAM).

---

## Principais Recursos

- **Interface nativa ultraleve (Rust + Win32 + Direct2D):** tema **Preto & Roxo Escuro**, navegação por mouse, teclado e controle Xbox, e **ArchiveX Performance Center** ao vivo (FPS, 1% low, VRAM, RAM e GPU).
- **Perfil `RX 580 Turbo (720p)`:** calibração pronta em 1 clique usando **DittoSR**, nitidez RCAS, orçamento seguro de VRAM e corte de passes pesados.
- **Botão `Shaders` na tela inicial:** compila e pré-carrega os pipelines (`LARP_PRELOAD=1`) antes de abrir o jogo para reduzir engasgos na partida.
- **Discord Rich Presence integrado:** botão direto na tela inicial (sem DLLs externas) que mostra automaticamente quando você está no launcher ou jogando.
- **Pacote Anti-Crash para RX 580 e Windows 10:**
  - `Aplicar_AntiCrash_TDR_ADMIN.cmd` — aumenta o tempo limite do driver de 2s para 10s, evitando o erro `0x887A0005`.
  - `Otimizar_Windows10_RAM_ADMIN.cmd` — reduz serviços em segundo plano do Windows 10 para liberar RAM em PCs com 16 GB.
  - Proteção no migrador de saves contra recursão de pastas.

---

## Requisitos

| Componente | Recomendado |
|---|---|
| **Sistema** | Windows 10 ou 11 (64-bit) |
| **GPU** | AMD Radeon RX 580 8 GB (Polaris) ou outra GPU Vulkan 1.3 / DX12 |
| **RAM** | 16 GB (com arquivo de paginação ativo no SSD) ou 32 GB |
| **Armazenamento** | ~2 GB livres para cache de shaders e saves |

---

## Tutorial de Instalação e Uso

### 1. Instalar o ArchiveX
1. Baixe o **`ArchiveX-v1.0.1-RX580-Win64.zip`** na aba [**Releases**](https://github.com/Vinkasbr1/ArchiveX-Launcher/releases/latest).
2. Extraia o conteúdo **direto na pasta do jogo** (ao lado de `game_scarlett_master.exe`).
3. Vão aparecer o **`ArchiveX.exe`** e a subpasta **`ArchiveX\`** já com o motor, presets da RX 580 e scripts configurados.

### 2. Aplicar o Anti-Crash (faça 1 vez)
1. Abra o `ArchiveX.exe` e vá em **Configurações › Avançado › Aplicar TDR 10s** (ou execute `ArchiveX\Aplicar_AntiCrash_TDR_ADMIN.cmd` como Administrador).
2. *(Opcional para 16 GB de RAM)* Execute `ArchiveX\Otimizar_Windows10_RAM_ADMIN.cmd` como Administrador.
3. **Reinicie o PC uma vez** para o Windows ativar o novo tempo de TDR (10 segundos).

### 3. Pré-carregar Shaders e Jogar
1. Abra o **`ArchiveX.exe`**.
2. Na tela inicial, clique no botão **`Shaders`** (ao lado de Discord) e aguarde concluir.
3. Deixe selecionado o perfil **Turbo 720p** (ou escolha **Desempenho** / **Qualidade**).
4. Clique em **`JOGAR`** (ou aperte **F5**).

### 4. Ativar o Discord Rich Presence (opcional)
1. Acesse o [Discord Developer Portal](https://discord.com/developers/applications) e clique em **New Application**.
2. Coloque o nome desejado (ex.: `Grand Theft Auto VI` ou `ArchiveX`).
3. *(Opcional)* Em **Rich Presence › Art Assets**, envie uma imagem com o nome `archivex`.
4. Copie o **Application ID** e cole em `ArchiveX\ArchiveX.toml`:
   ```toml
   discord_rpc = true
   discord_app_id = "SEU_APPLICATION_ID_AQUI"
   ```
5. Clique no botão **`Discord`** na tela inicial — a bolinha ficará **verde** quando conectado.

---

## Problemas Comuns (FAQ)

| Problema | Solução |
|---|---|
| **Erro `0x887A0005` (driver resetado)** | Execute `Aplicar_AntiCrash_TDR_ADMIN.cmd` como Administrador e **reinicie o PC** uma vez. |
| **Travadas nos primeiros minutos** | Clique no botão **`Shaders`** na tela inicial do launcher antes de clicar em JOGAR. |
| **Uso alto de RAM em PCs com 16 GB** | Feche o navegador antes de jogar, deixe o arquivo de paginação do Windows no SSD e rode `Otimizar_Windows10_RAM_ADMIN.cmd`. |
| **Bolinha do Discord fica amarela** | Abra o Discord Desktop no PC e confira se colocou o `discord_app_id` em `ArchiveX\ArchiveX.toml`. |
| **Faixa verde no rodapé da tela** | Mantenha `frame_generation = "off"` e `upscaler_mode` em `performance` ou `ultra performance`. |

---

## Changelog

### `v1.0.1`
- **Correção da tela branca** ao entrar no mundo aberto (removidos shaders de neblina/nuvens/AO/probes do `skip.txt`, mantendo apenas os **74 shaders 100% seguros**).
- **Correção do crash `vr -13` / `vr -4`** no `vkd3d-proton` (filas calibradas para Polaris RX 580 + `LARP_TITLE_WATCHDOG=0`).
- **FPS destravado para 60 FPS** (`frame_rate = 60`, `LARP_FRAME_CAP=60`, `LARP_EVEN_PACING=0`).
- **DittoSR Ultra Performance** com nitidez `RCAS=0.40` e `stream_budget = 3000 MB` (zero thrashing de texturas).

### `v1.0.0`
- Lançamento inicial do **ArchiveX Launcher** com tema **Preto & Roxo Escuro**.
- Novo perfil **RX 580 Turbo (720p)** calibrado para **19–24 FPS nativos estáveis** (saindo de 11–14 FPS).
- Pacote Anti-Crash completo (`LARP_ONE_QUEUE=1`, `LARP_COPY_ON_GRAPHICS=1`, `LARP_TITLE_WATCHDOG=0`, 273 shaders pulados em `skip.txt`, TDR 10s e otimizador de RAM).
- Botão **`Shaders`** na tela inicial para pré-carregamento de pipelines.
- Integração nativa de **Discord Rich Presence** sem DLLs externas.

---

## Como Compilar do Código-Fonte

Requer **Rust** (`x86_64-pc-windows-msvc`) e **Visual Studio Build Tools (C++ + Windows SDK)**:

```powershell
cd launcher
cargo build --release
```

O executável será gerado em `launcher\target\release\ArchiveX.exe`.

---

## Licença

Distribuído sob a licença **GPL-3.0-or-later** (veja [LICENSE](LICENSE)).

Utiliza o ecossistema open-source **LARP**, **vkd3d-proton**, **DXVK** e **DittoSR**.
