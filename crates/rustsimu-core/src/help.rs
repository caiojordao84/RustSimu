//! Ajuda: a lista dos atalhos de teclado, rato e toque, e o texto de "Sobre o RustSimu",
//! iguais nos dois programas. Os textos são chaves do catálogo (por traduzir); as teclas
//! que não têm palavras ("Ctrl + S") ficam como estão, porque `tr` devolve a própria chave.

/// Um atalho: as teclas (ou o gesto) e o que faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    pub keys: &'static str,
    pub action: &'static str,
}

/// Um grupo de atalhos, com o título.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutSection {
    pub title: &'static str,
    pub items: &'static [Shortcut],
}

const fn s(keys: &'static str, action: &'static str) -> Shortcut {
    Shortcut { keys, action }
}

/// O que se faz com os dedos, no tablet e no telemóvel.
pub const TOUCH: ShortcutSection = ShortcutSection {
    title: "Toque",
    items: &[
        s("Tocar em uma peça e depois na folha", "Colocar a peça"),
        s("Arrastar uma peça para a folha", "Colocar a peça"),
        s("Dois toques ou o lápis", "Abrir as propriedades"),
        s("Dedo parado meio segundo", "Menu da peça ou da folha"),
        s("Um dedo no vazio", "Deslocar a folha"),
        s("Dois dedos", "Ampliar / reduzir"),
    ],
};

/// Só na aplicação em Slint: no Iced as referências cruzadas estão no painel.
pub const XREF_SEARCH: Shortcut = s("Ctrl + F", "Procurar referências cruzadas...");

/// Os atalhos do teclado e do rato, por grupos.
pub const SHORTCUTS: [ShortcutSection; 4] = [
    ShortcutSection {
        title: "Desenhar",
        items: &[
            s("Esc", "Selecionar ou cancelar a ação em andamento"),
            s("W", "Fio (as variantes aparecem na barra)"),
            s("P", "Tubo de ar ou de óleo"),
            s("/", "Buscar e inserir peça"),
            s("Enter", "Repetir a última peça"),
            s("T", "Texto"),
            s("R / Shift + R", "Girar nos dois sentidos"),
            s("H / V", "Espelhar na horizontal / na vertical"),
            s("Setas / Shift + setas", "Mover a seleção 1 / 5 passos"),
            s("Delete ou Backspace", "Excluir"),
            s("Ctrl + D", "Duplicar"),
            s("Ctrl + G / Ctrl + Shift + G", "Agrupar / desagrupar"),
            s(
                "Shift (ao desenhar formas)",
                "Linha reta, quadrado ou círculo",
            ),
        ],
    },
    ShortcutSection {
        title: "Simular, ver e folhas",
        items: &[
            s("F5", "Simular / parar"),
            s("F6", "Pausa / continuar"),
            s("F7", "Um passo"),
            s("F ou Ctrl + 9", "Ajustar à folha"),
            s("Ctrl + 8", "Ajustar ao desenho"),
            s("Ctrl + 0", "Zoom 100 %"),
            s("Ctrl + + / Ctrl + -", "Ampliar / reduzir"),
            s("Ctrl + PgDn / Ctrl + PgUp", "Próxima folha / anterior"),
            s("Ctrl + T", "Nova folha"),
            s("F1", "Esta lista"),
        ],
    },
    ShortcutSection {
        title: "Mouse",
        items: &[
            s(
                "Botão direito",
                "Menu de contexto ou cancelar a ação em andamento",
            ),
            s("Clique duplo em uma peça", "Editar TAG e valor"),
            s("Botão do meio ou Espaço + arrastar", "Deslocar a folha"),
            s(
                "Roda / Shift + roda",
                "Zoom no cursor / deslocar na horizontal",
            ),
            s("Arrastar no vazio", "Seleção por caixa"),
            s("Ctrl + clique", "Adicionar ou remover da seleção"),
            s("Ctrl + arrastar uma peça", "Arrastar uma cópia"),
            s(
                "Alt + clique",
                "Selecionar a peça de baixo em caso de sobreposição",
            ),
        ],
    },
    ShortcutSection {
        title: "Arquivo e área de transferência",
        items: &[
            s("Ctrl + N / Ctrl + O", "Novo / abrir"),
            s("Ctrl + S / Ctrl + Shift + S", "Salvar / salvar como"),
            s("Ctrl + Alt + S", "Salvar uma cópia"),
            s("Ctrl + P / Ctrl + E", "Imprimir / exportar"),
            s("Ctrl + W", "Fechar"),
            s("Ctrl + Z / Ctrl + Y", "Desfazer / refazer"),
            s("Ctrl + X / C / V", "Recortar / copiar / colar"),
            s("Ctrl + Shift + V", "Colar na mesma posição"),
            s("Ctrl + A / Ctrl + Shift + A", "Selecionar tudo / nada"),
            s("Ctrl + Alt + C / V", "Copiar / colar a TAG e os bornes"),
        ],
    },
];

/// Uma linha de "Sobre o RustSimu" (por traduzir).
pub const ABOUT_TAGLINE: &str = "Editor CAD e simulador de circuitos elétricos industriais em Rust";
pub const ABOUT_HEADING: &str = "Recursos e normas técnicas";
pub const ABOUT_FEATURES: &str = "• Importação e exportação CADe_SIMU (.cad) e projetos com várias folhas em QElectroTech (.qet), JSON e TOML.\n• Numeração de bornes e identificação segundo a IEC 60947-1 e a IEC 81346.\n• Simulação em tempo real de circuitos de comando e potência trifásica, motores, inversores e soft starters.\n• Interface nativa em Rust com aceleração por GPU.";
/// A licença do programa.
pub const LICENSE: &str = "GPL-3.0-or-later";

/// "Versão 0.0.2 · Licença GPL-3.0-or-later", com a versão de cada programa.
pub fn version_line(lang: crate::i18n::AppLanguage, version: &str) -> String {
    lang.format("Versão {} · Licença {}", &[&version, &LICENSE])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::AppLanguage;

    #[test]
    fn os_textos_da_ajuda_estao_traduzidos() {
        let mut keys = vec![
            ABOUT_TAGLINE,
            ABOUT_HEADING,
            ABOUT_FEATURES,
            "Versão {} · Licença {}",
        ];
        for section in SHORTCUTS.iter().chain([&TOUCH]) {
            keys.push(section.title);
            for item in section.items {
                keys.push(item.action);
                // As teclas com palavras também se traduzem.
                let mut words = item.keys.to_string();
                for name in ["Ctrl", "Shift", "Alt", "PgDn", "PgUp", "Enter", "Esc"] {
                    words = words.replace(name, "");
                }
                if words.chars().any(|c| c.is_lowercase()) {
                    keys.push(item.keys);
                }
            }
        }
        let missing: Vec<_> = keys
            .into_iter()
            .filter(|k| !AppLanguage::has_text(k))
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
