//! Erros das camadas de baixo (ficheiros, formatos, exportação), traduzíveis.
//!
//! Um [`Failure`] guarda a frase-modelo do catálogo, os valores e a causa, e só se
//! transforma em texto quando se mostra, no idioma da janela. Assim nenhuma camada de
//! baixo precisa de saber o idioma, e um nome de ficheiro nunca se confunde com a frase.

use crate::i18n::AppLanguage;
use std::{fmt, io};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    key: &'static str,
    /// Valores dos primeiros `{}` da frase.
    values: Vec<String>,
    /// Causas, nos `{}` seguintes.
    causes: Vec<Failure>,
}

impl Failure {
    pub fn new(key: &'static str, values: Vec<String>, causes: Vec<Failure>) -> Self {
        Self {
            key,
            values,
            causes,
        }
    }

    /// A mensagem no idioma pedido, com as causas incluídas. O `Display` dá-a em pt-BR.
    pub fn text_in(&self, lang: AppLanguage) -> String {
        let causes: Vec<String> = self.causes.iter().map(|c| c.text_in(lang)).collect();
        let args: Vec<&dyn fmt::Display> = self
            .values
            .iter()
            .chain(&causes)
            .map(|v| v as &dyn fmt::Display)
            .collect();
        lang.format(self.key, &args)
    }

    /// Texto de uma biblioteca externa, sem tradução: mostra-se como veio.
    pub(crate) fn raw(detail: impl fmt::Display) -> Self {
        Self::new("{}", vec![detail.to_string()], Vec::new())
    }

    /// Erro do `toml`, com a linha e a coluna calculadas no texto lido.
    pub fn toml(error: &toml::de::Error, source: &str) -> Self {
        let Some(before) = error.span().and_then(|s| source.get(..s.start)) else {
            return Self::raw(error.message());
        };
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
        crate::failure!(
            "conteúdo inválido na linha {}, coluna {} (detalhe técnico: {})",
            line,
            column,
            error.message()
        )
    }
}

/// `failure!(frase, valores; causas)`: depois do `;` vêm os erros que a originaram.
#[macro_export]
macro_rules! failure {
    ($key:literal $(, $value:expr)* $(; $($cause:expr),+)?) => {
        $crate::failure::Failure::new(
            $key,
            vec![$($value.to_string()),*],
            vec![$($($crate::failure::Failure::from($cause)),+)?],
        )
    };
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text_in(AppLanguage::default()))
    }
}

impl std::error::Error for Failure {}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        use io::ErrorKind as K;
        // ERROR_SHARING_VIOLATION e ERROR_LOCK_VIOLATION não têm `ErrorKind` próprio.
        let locked = cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33));
        let reason = match error.kind() {
            _ if locked => failure!("o arquivo está em uso por outro programa"),
            K::NotFound => failure!("arquivo ou pasta não encontrado"),
            K::PermissionDenied => failure!("sem permissão de acesso"),
            K::AlreadyExists => failure!("o arquivo já existe"),
            K::StorageFull => failure!("não há espaço livre no disco"),
            K::QuotaExceeded => failure!("cota de disco excedida"),
            K::ReadOnlyFilesystem => failure!("o disco é somente para leitura"),
            K::IsADirectory => failure!("o caminho indicado é uma pasta"),
            K::NotADirectory => failure!("parte do caminho indicado não é uma pasta"),
            K::InvalidFilename => failure!("nome de arquivo inválido ou longo demais"),
            K::FileTooLarge => failure!("arquivo grande demais"),
            K::ResourceBusy => failure!("dispositivo ou recurso ocupado"),
            K::TimedOut => failure!("tempo de espera esgotado"),
            K::OutOfMemory => failure!("memória insuficiente"),
            K::UnexpectedEof => failure!("o arquivo terminou antes do esperado"),
            _ => return Self::raw(error),
        };
        match error.raw_os_error() {
            Some(code) => failure!("{} (código {} do sistema)"; reason, Self::raw(code)),
            None => reason,
        }
    }
}

impl From<serde_json::Error> for Failure {
    fn from(error: serde_json::Error) -> Self {
        use serde_json::error::Category;
        let full = error.to_string();
        let (line, column) = (error.line(), error.column());
        // O serde acrescenta a posição em inglês; a nossa frase já a diz.
        let detail = full
            .strip_suffix(&format!(" at line {line} column {column}"))
            .unwrap_or(&full);
        if line == 0 {
            return Self::raw(detail);
        }
        match error.classify() {
            Category::Eof => failure!(
                "o conteúdo termina antes do esperado na linha {}, coluna {} (detalhe técnico: {})",
                line,
                column,
                detail
            ),
            Category::Syntax => failure!(
                "erro de sintaxe na linha {}, coluna {} (detalhe técnico: {})",
                line,
                column,
                detail
            ),
            Category::Data | Category::Io => failure!(
                "conteúdo inválido na linha {}, coluna {} (detalhe técnico: {})",
                line,
                column,
                detail
            ),
        }
    }
}

impl From<toml::ser::Error> for Failure {
    fn from(error: toml::ser::Error) -> Self {
        Self::raw(error)
    }
}

impl From<roxmltree::Error> for Failure {
    fn from(error: roxmltree::Error) -> Self {
        let pos = error.pos();
        failure!(
            "XML malformado na linha {}, coluna {} (detalhe técnico: {})",
            pos.row,
            pos.col,
            error
        )
    }
}

impl From<resvg::usvg::Error> for Failure {
    fn from(error: resvg::usvg::Error) -> Self {
        use resvg::usvg::Error as E;
        match error {
            E::NotAnUtf8Str => failure!("o texto não está codificado em UTF-8"),
            E::MalformedGZip => failure!("a compressão GZip está danificada"),
            E::ElementsLimitReached => failure!("o desenho tem elementos demais"),
            E::InvalidSize => failure!("o desenho não tem largura e altura válidas"),
            E::ParsingFailed(xml) => xml.into(),
        }
    }
}

impl From<std::string::FromUtf8Error> for Failure {
    fn from(error: std::string::FromUtf8Error) -> Self {
        failure!(
            "o texto não está codificado em UTF-8 (byte {})",
            error.utf8_error().valid_up_to()
        )
    }
}

impl From<image::ImageError> for Failure {
    fn from(error: image::ImageError) -> Self {
        match error {
            image::ImageError::IoError(e) => e.into(),
            other => Self::raw(other),
        }
    }
}

impl From<ct_parser::ErroParse> for Failure {
    fn from(error: ct_parser::ErroParse) -> Self {
        Self::new(error.modelo, error.valores, Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [AppLanguage; 4] = AppLanguage::ALL;

    /// As frases de `failure!(…)` e do `ct-parser` lidas no código: uma nova sem tradução falha.
    #[test]
    fn todas_as_mensagens_tecnicas_tem_traducao() {
        fn visit(dir: &std::path::Path, found: &mut usize) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    visit(&path, found);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    for marker in [concat!("failure", "!("), concat!("ErroParse", "::new(")] {
                        for rest in text.split(marker).skip(1) {
                            let Some(rest) = rest.trim_start().strip_prefix('"') else {
                                continue;
                            };
                            let key = rest.split('"').next().unwrap();
                            // O PIC.BIN vem embutido no programa: os erros dele não chegam à tela.
                            if path.ends_with("pic.rs") {
                                continue;
                            }
                            assert_ne!(AppLanguage::En.tr(key), key, "sem tradução: {key}");
                            *found += 1;
                        }
                    }
                }
            }
        }
        let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = core.join("../..");
        let mut found = 0;
        visit(&core.join("src"), &mut found);
        visit(&root.join("src"), &mut found);
        visit(&root.join("crates/ct-parser/src"), &mut found);
        assert!(found > 60, "só {found} mensagens encontradas");
    }

    #[test]
    fn causa_aninhada_segue_o_idioma_e_o_nome_do_arquivo_fica_intacto() {
        let error = failure!(
            "Falha ao ler '{}': {}",
            "Bomba {}: A.json";
            io::Error::from(io::ErrorKind::PermissionDenied)
        );
        assert_eq!(
            ALL.map(|lang| error.text_in(lang)),
            [
                "Falha ao ler 'Bomba {}: A.json': sem permissão de acesso",
                "Falha ao ler «Bomba {}: A.json»: sem permissão de acesso",
                "No se pudo leer «Bomba {}: A.json»: sin permiso de acceso",
                "Could not read “Bomba {}: A.json”: permission denied",
            ]
        );
        assert_eq!(error.to_string(), error.text_in(AppLanguage::Pt));
    }

    #[test]
    fn erro_do_sistema_guarda_o_codigo() {
        let missing = std::env::temp_dir().join("rustsimu-nao-existe");
        let error = std::fs::read(missing).unwrap_err();
        let code = error.raw_os_error().unwrap();
        assert_eq!(
            Failure::from(error).text_in(AppLanguage::En),
            format!("file or folder not found (system code {code})")
        );
    }

    #[test]
    fn json_toml_e_xml_indicam_a_posicao_uma_so_vez() {
        let json = serde_json::from_str::<Vec<u8>>("[1,\n x]").unwrap_err();
        assert_eq!(
            Failure::from(json).text_in(AppLanguage::Es),
            "error de sintaxis en la línea 2, columna 2 (detalle técnico: expected value)"
        );
        let source = "\"ç\" = 1\nb = ";
        let toml = toml::from_str::<toml::Table>(source).unwrap_err();
        assert!(Failure::toml(&toml, source)
            .text_in(AppLanguage::En)
            .starts_with("invalid content at line 2, column "));
        let xml = roxmltree::Document::parse("<a>\n<b></a>").unwrap_err();
        assert!(Failure::from(xml)
            .text_in(AppLanguage::PtPt)
            .starts_with("XML mal formado na linha 2, coluna "));
    }

    #[test]
    fn ct_danificado_explica_se_nos_quatro_idiomas() {
        let error = crate::ct::schematic_from_ct_bytes(b"nada disto").unwrap_err();
        let texts = ALL.map(|lang| error.text_in(lang));
        assert!(texts.iter().all(|t| t.contains("COMPRESS")), "{texts:?}");
        assert!(texts[1].contains("ficheiro") && texts[2].contains("archivo"));
        let parse = ct_parser::Pagina::parse(b"nada").unwrap_err();
        assert_eq!(
            Failure::from(parse).text_in(AppLanguage::PtPt),
            "falta a secção PREVIEW"
        );
    }
}
