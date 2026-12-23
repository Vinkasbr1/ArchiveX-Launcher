//! Discord Rich Presence nativo via Windows Named Pipes (`\\?\pipe\discord-ipc-0..9`).
//! Sem dependências externas: implementa o protocolo binário IPC do Discord (opcodes 0..4).

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscordStatus {
    Desligado,
    SemAppId,
    AguardandoDiscord,
    Conectado,
    Erro(String),
}

impl DiscordStatus {
    pub fn resumo(&self) -> String {
        match self {
            Self::Desligado => "Desativado".to_owned(),
            Self::SemAppId => "Defina discord_app_id no ArchiveX.toml".to_owned(),
            Self::AguardandoDiscord => "Aguardando o Discord abrir…".to_owned(),
            Self::Conectado => "Conectado ao Discord".to_owned(),
            Self::Erro(e) => format!("Erro no Discord: {e}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscordEntrada {
    pub ativo: bool,
    pub app_id: String,
    pub rodando: bool,
    pub detalhe_config: String,
}

impl Default for DiscordEntrada {
    fn default() -> Self {
        Self {
            ativo: false,
            app_id: String::new(),
            rodando: false,
            detalhe_config: String::new(),
        }
    }
}

pub struct DiscordHandle {
    entrada: Arc<Mutex<DiscordEntrada>>,
    status: Arc<Mutex<DiscordStatus>>,
    dirty: Arc<AtomicBool>,
    parar: Arc<AtomicBool>,
}

impl DiscordHandle {
    pub fn atualizar(&self, nova: DiscordEntrada) {
        let mut g = self.entrada.lock().unwrap_or_else(|e| e.into_inner());
        if *g != nova {
            *g = nova;
            self.dirty.store(true, Ordering::Relaxed);
        }
    }

    pub fn status(&self) -> DiscordStatus {
        self.status.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn encerrar(&self) {
        self.parar.store(true, Ordering::Relaxed);
        self.dirty.store(true, Ordering::Relaxed);
    }
}

impl Drop for DiscordHandle {
    fn drop(&mut self) {
        self.encerrar();
    }
}

pub fn iniciar(inicial: DiscordEntrada) -> DiscordHandle {
    let entrada = Arc::new(Mutex::new(inicial));
    let status = Arc::new(Mutex::new(DiscordStatus::Desligado));
    let dirty = Arc::new(AtomicBool::new(true));
    let parar = Arc::new(AtomicBool::new(false));

    let e_bg = entrada.clone();
    let s_bg = status.clone();
    let d_bg = dirty.clone();
    let p_bg = parar.clone();

    std::thread::spawn(move || {
        loop_ipc(e_bg, s_bg, d_bg, p_bg);
    });

    DiscordHandle { entrada, status, dirty, parar }
}

fn set_status(slot: &Arc<Mutex<DiscordStatus>>, novo: DiscordStatus) {
    let mut g = slot.lock().unwrap_or_else(|e| e.into_inner());
    if *g != novo {
        *g = novo;
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn loop_ipc(
    entrada: Arc<Mutex<DiscordEntrada>>,
    status: Arc<Mutex<DiscordStatus>>,
    dirty: Arc<AtomicBool>,
    parar: Arc<AtomicBool>,
) {
    let mut pipe: Option<File> = None;
    let mut app_id_conectado = String::new();
    let mut ultimo_rodando: Option<bool> = None;
    let mut inicio_ts = unix_now();
    let mut nonce: u64 = 1;
    let mut ultima_tentativa = Instant::now() - Duration::from_secs(30);
    let mut ultima_presenca = Instant::now() - Duration::from_secs(30);

    loop {
        if parar.load(Ordering::Relaxed) {
            if let Some(mut f) = pipe.take() {
                let _ = enviar_limpar(&mut f, &mut nonce);
                let _ = escrever_frame(&mut f, OP_CLOSE, "{}");
            }
            set_status(&status, DiscordStatus::Desligado);
            return;
        }

        let cfg = entrada.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let mudou = dirty.swap(false, Ordering::Relaxed);

        if !cfg.ativo {
            if let Some(mut f) = pipe.take() {
                let _ = enviar_limpar(&mut f, &mut nonce);
                let _ = escrever_frame(&mut f, OP_CLOSE, "{}");
            }
            app_id_conectado.clear();
            ultimo_rodando = None;
            set_status(&status, DiscordStatus::Desligado);
            std::thread::sleep(Duration::from_millis(250));
            continue;
        }

        let app_id = cfg.app_id.trim().to_owned();
        if app_id.is_empty() || !app_id.chars().all(|c| c.is_ascii_digit()) {
            if let Some(mut f) = pipe.take() {
                let _ = enviar_limpar(&mut f, &mut nonce);
                let _ = escrever_frame(&mut f, OP_CLOSE, "{}");
            }
            app_id_conectado.clear();
            set_status(&status, DiscordStatus::SemAppId);
            std::thread::sleep(Duration::from_millis(400));
            continue;
        }

        // Se o App ID mudou, reconecta.
        if pipe.is_some() && app_id_conectado != app_id {
            if let Some(mut f) = pipe.take() {
                let _ = escrever_frame(&mut f, OP_CLOSE, "{}");
            }
            app_id_conectado.clear();
        }

        // Tenta conectar se ainda não estiver conectado.
        if pipe.is_none() {
            if !mudou && ultima_tentativa.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(250));
                continue;
            }
            ultima_tentativa = Instant::now();
            match conectar(&app_id) {
                Ok(f) => {
                    pipe = Some(f);
                    app_id_conectado = app_id.clone();
                    inicio_ts = unix_now();
                    ultimo_rodando = None;
                    set_status(&status, DiscordStatus::Conectado);
                }
                Err(ErroConexao::DiscordFechado) => {
                    set_status(&status, DiscordStatus::AguardandoDiscord);
                    std::thread::sleep(Duration::from_millis(300));
                    continue;
                }
                Err(ErroConexao::Rejeitado(msg)) => {
                    set_status(&status, DiscordStatus::Erro(msg));
                    std::thread::sleep(Duration::from_millis(500));
                    continue;
                }
            }
        }

        // Atualiza a presença se o estado mudou ou a cada 15s (keep-alive).
        let trocou_jogo = ultimo_rodando != Some(cfg.rodando);
        if trocou_jogo {
            inicio_ts = unix_now();
            ultimo_rodando = Some(cfg.rodando);
        }

        if mudou || trocou_jogo || ultima_presenca.elapsed() >= Duration::from_secs(15) {
            if let Some(f) = pipe.as_mut() {
                let (details, state) = if cfg.rodando {
                    let st = if cfg.detalhe_config.is_empty() {
                        "ArchiveX Launcher".to_owned()
                    } else {
                        format!("ArchiveX • {}", cfg.detalhe_config)
                    };
                    ("Jogando Grand Theft Auto VI".to_owned(), st)
                } else {
                    ("No Launcher ArchiveX".to_owned(), "Pronto para jogar".to_owned())
                };

                let payload = montar_set_activity(
                    std::process::id(),
                    &details,
                    &state,
                    inicio_ts,
                    nonce,
                );
                nonce = nonce.wrapping_add(1);

                match enviar_e_ler(f, OP_FRAME, &payload) {
                    Ok(_) => {
                        ultima_presenca = Instant::now();
                        set_status(&status, DiscordStatus::Conectado);
                    }
                    Err(_) => {
                        pipe = None;
                        app_id_conectado.clear();
                        set_status(&status, DiscordStatus::AguardandoDiscord);
                    }
                }
            }
        }

        std::thread::sleep(Duration::from_millis(250));
    }
}

enum ErroConexao {
    DiscordFechado,
    Rejeitado(String),
}

fn conectar(app_id: &str) -> Result<File, ErroConexao> {
    let mut pipe = None;
    for i in 0..10 {
        let path = format!(r"\\?\pipe\discord-ipc-{i}");
        if let Ok(f) = OpenOptions::new().read(true).write(true).open(&path) {
            pipe = Some(f);
            break;
        }
    }
    let mut f = pipe.ok_or(ErroConexao::DiscordFechado)?;
    let hs = format!(r#"{{"v":1,"client_id":"{}"}}"#, json_escape(app_id));
    let (op, resp) = enviar_e_ler(&mut f, OP_HANDSHAKE, &hs).map_err(|_| ErroConexao::DiscordFechado)?;
    if op == OP_CLOSE {
        return Err(ErroConexao::Rejeitado("App ID inválido ou recusado pelo Discord".to_owned()));
    }
    if resp.contains("\"ERROR\"") {
        return Err(ErroConexao::Rejeitado("Discord retornou erro no handshake".to_owned()));
    }
    Ok(f)
}

fn enviar_limpar(f: &mut File, nonce: &mut u64) -> std::io::Result<()> {
    let payload = format!(
        r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{}}},"nonce":"{}"}}"#,
        std::process::id(),
        *nonce
    );
    *nonce = nonce.wrapping_add(1);
    let _ = enviar_e_ler(f, OP_FRAME, &payload)?;
    Ok(())
}

fn enviar_e_ler(f: &mut File, op: u32, payload: &str) -> std::io::Result<(u32, String)> {
    escrever_frame(f, op, payload)?;
    loop {
        let (rop, body) = ler_frame(f)?;
        if rop == OP_PING {
            escrever_frame(f, OP_PONG, &body)?;
            continue;
        }
        return Ok((rop, body));
    }
}

fn escrever_frame(f: &mut File, op: u32, payload: &str) -> std::io::Result<()> {
    let bytes = payload.as_bytes();
    let mut buf = Vec::with_capacity(8 + bytes.len());
    buf.extend_from_slice(&op.to_le_bytes());
    buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    buf.extend_from_slice(bytes);
    f.write_all(&buf)?;
    f.flush()
}

fn ler_frame(f: &mut File) -> std::io::Result<(u32, String)> {
    let mut hdr = [0u8; 8];
    f.read_exact(&mut hdr)?;
    let op = u32::from_le_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]);
    let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
    if len > 256 * 1024 {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "frame IPC muito grande"));
    }
    let mut data = vec![0u8; len];
    if len > 0 {
        f.read_exact(&mut data)?;
    }
    Ok((op, String::from_utf8_lossy(&data).into_owned()))
}

fn montar_set_activity(pid: u32, details: &str, state: &str, start_ts: u64, nonce: u64) -> String {
    format!(
        r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{pid},"activity":{{"details":"{}","state":"{}","timestamps":{{"start":{start_ts}}},"assets":{{"large_image":"archivex","large_text":"ArchiveX Launcher"}}}}}},"nonce":"{nonce}"}}"#,
        json_escape(details),
        json_escape(state),
    )
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_escape_lida_com_aspas_e_barras() {
        assert_eq!(json_escape(r#"A "B" \ C"#), r#"A \"B\" \\ C"#);
    }

    #[test]
    fn payload_set_activity_tem_campos_esperados() {
        let j = montar_set_activity(42, "Jogando Grand Theft Auto VI", "ArchiveX • 1080p", 1700000000, 7);
        assert!(j.contains(r#""cmd":"SET_ACTIVITY""#));
        assert!(j.contains(r#""pid":42"#));
        assert!(j.contains(r#""details":"Jogando Grand Theft Auto VI""#));
        assert!(j.contains(r#""state":"ArchiveX • 1080p""#));
        assert!(j.contains(r#""start":1700000000"#));
        assert!(j.contains(r#""nonce":"7""#));
    }
}
