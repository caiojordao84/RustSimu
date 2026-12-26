//! Erros das camadas de baixo (ficheiros, formatos, exportação), traduzíveis.
//!
//! Um [`Failure`] guarda a frase-modelo do catálogo, os valores e a causa, e só se
//! transforma em texto quando se mostra, no idioma da janela. Assim nenhuma camada de
//! baixo precisa de saber o idioma, e um nome de ficheiro nunca se confunde com a frase.

use std::{fmt, io};

use crate::text::i18n::AppLanguage;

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
        $crate::text::failure::Failure::new(
            $key,
            vec![$($value.to_string()),*],
            vec![$($($crate::text::failure::Failure::from($cause)),+)?],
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
mod tests;
