//! Metadados lidos da instalação selecionada pelo usuário.

use std::path::{Path, PathBuf};

pub struct Instalacao {
    pub executavel: PathBuf,
    pub titulo: String,
}

fn id_titulo(valor: &str) -> Option<String> {
    let valor = valor.trim();
    let valor = valor.strip_prefix("0x").or_else(|| valor.strip_prefix("0X")).unwrap_or(valor);
    (valor.len() == 8 && valor.bytes().all(|b| b.is_ascii_hexdigit())).then(|| valor.to_ascii_uppercase())
}

fn ler_manifesto(texto: &str, pasta: &Path) -> Option<Instalacao> {
    let doc = roxmltree::Document::parse(texto).ok()?;
    let jogo = doc.root_element();
    if !jogo.has_tag_name("Game") {
        return None;
    }

    let titulo = id_titulo(jogo.children().find(|n| n.has_tag_name("TitleId"))?.text()?)?;
    let lista = jogo.children().find(|n| n.has_tag_name("ExecutableList"))?;
    let mut executaveis = lista
        .children()
        .filter(|n| n.has_tag_name("Executable"))
        .filter_map(|n| n.attribute("Name"))
        .filter(|nome| {
            !nome.contains(['/', '\\', ':'])
                && Path::new(nome).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        })
        .map(|nome| pasta.join(nome))
        .filter(|caminho| caminho.is_file());
    let executavel = executaveis.next()?;
    executaveis.next().is_none().then_some(Instalacao { executavel, titulo })
}

pub fn detectar(pasta: &str) -> Option<Instalacao> {
    let pasta = pasta.trim();
    if pasta.is_empty() {
        return None;
    }
    let pasta = Path::new(pasta);
    let manifesto = std::fs::read_to_string(pasta.join("MicrosoftGame.Config")).ok()?;
    ler_manifesto(&manifesto, pasta)
}

pub fn titulo(pasta: &str, dados: &Path) -> Option<String> {
    if let Some(instalacao) = detectar(pasta) {
        return Some(instalacao.titulo);
    }
    // Instalações antigas podem conservar apenas a pasta de dados criada pelo motor.
    // Uma escolha ambígua não deve redirecionar configuração nem saves para outro título.
    let mut titulos = std::fs::read_dir(dados).ok()?.flatten().filter_map(|entrada| {
        if !entrada.file_type().ok()?.is_dir() {
            return None;
        }
        id_titulo(entrada.file_name().to_str()?)
    });
    let titulo = titulos.next()?;
    titulos.next().is_none().then_some(titulo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aceita_id_do_manifesto_e_recusa_caminho_externo() {
        let pasta = std::env::temp_dir().join(format!("acontese-manifesto-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let exe = pasta.join("titulo.exe");
        std::fs::File::create(&exe).unwrap();
        let manifesto = r#"<Game><TitleId>0x01020304</TitleId><ExecutableList><Executable Name="titulo.exe"/></ExecutableList></Game>"#;
        let instalacao = ler_manifesto(manifesto, &pasta).unwrap();
        assert_eq!(instalacao.titulo, "01020304");
        assert_eq!(instalacao.executavel, exe);
        assert!(ler_manifesto(&manifesto.replace("titulo.exe", "../titulo.exe"), &pasta).is_none());
        assert!(ler_manifesto(&manifesto.replace("0x01020304", "outro"), &pasta).is_none());
        std::fs::remove_file(exe).unwrap();
        std::fs::remove_dir(pasta).unwrap();
    }
}
