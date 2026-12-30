//! Ajuda: a lista dos atalhos de teclado, rato e toque, e o texto de "Sobre o RustSimu".
//! Os textos são chaves do catálogo (por traduzir); as teclas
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

/// Os atalhos que o navegador guarda para ele, e os que os trocam numa página.
const IN_BROWSER: [(&str, &str); 5] = [
    ("Ctrl + N / Ctrl + O", "Alt + N / Ctrl + O"),
    ("Ctrl + T", "Alt + T"),
    ("Ctrl + W", "Alt + W"),
    ("Ctrl + PgDn / Ctrl + PgUp", "Alt + PgDn / Alt + PgUp"),
    (
        "Ctrl + Tab / Ctrl + Shift + Tab",
        "Alt + Shift + PgDn / Alt + Shift + PgUp",
    ),
];

/// As teclas de um atalho quando o programa está numa página.
pub fn in_browser(keys: &'static str) -> &'static str {
    let found = IN_BROWSER.iter().find(|(here, _)| *here == keys);
    found.map_or(keys, |(_, there)| there)
}

pub const XREF_SEARCH: Shortcut = s("Ctrl + F", "Procurar referências cruzadas...");
pub const PROJECT_CHECK: Shortcut = s("F8", "Verificar o projeto...");
pub const SHEET_TREE: Shortcut = s("F9", "Árvore de folhas");

/// Os atalhos do teclado e do rato, por grupos.
pub const SHORTCUTS: [ShortcutSection; 4] = [
    ShortcutSection {
        title: "Desenhar",
        items: &[
            s("Esc", "Selecionar ou cancelar a ação em andamento"),
            s("W", "Fio (as variantes aparecem na barra)"),
            s("P", "Tubo de ar ou de óleo"),
            s("/", "Buscar e inserir peça"),
            s("Enter", "Repetir a última peça ou o último bloco"),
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
            s("Clique duplo no carimbo", "Propriedades da folha"),
            s("Botão do meio ou Espaço + arrastar", "Deslocar a folha"),
            s(
                "Roda / Shift + roda",
                "Zoom no cursor / deslocar na horizontal",
            ),
            s("Arrastar no vazio", "Seleção por caixa"),
            s("Ctrl + clique", "Adicionar ou remover da seleção"),
            s("Ctrl + arrastar uma peça", "Arrastar uma cópia"),
            s(
                "Arrastar a borda de um painel",
                "Mudar a largura; clique duplo repõe",
            ),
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
            s(
                "Ctrl + Tab / Ctrl + Shift + Tab",
                "Projeto seguinte / anterior",
            ),
            s("Ctrl + Z / Ctrl + Y", "Desfazer / refazer"),
            s("Ctrl + X / C / V", "Recortar / copiar / colar"),
            s("Ctrl + Shift + V", "Colar na mesma posição"),
            s("Ctrl + A / Ctrl + Shift + A", "Selecionar tudo / nada"),
            s("Ctrl + Alt + C / V", "Copiar / colar a TAG e os bornes"),
        ],
    },
];

/// No editor de símbolos, com os dedos. Só na aplicação em Slint.
pub const DRAWING_TOUCH: ShortcutSection = ShortcutSection {
    title: "Toque",
    items: &[
        s(
            "Dedo parado meio segundo",
            "Juntar à seleção; no vazio, abrir uma caixa",
        ),
        s("Um dedo no vazio", "Deslocar o desenho"),
        s("Dois dedos", "Ampliar / reduzir"),
        s("Dois toques em um texto", "Escrever o texto"),
    ],
};

/// No editor de símbolos, com o teclado e o rato. Só na aplicação em Slint.
pub const DRAWING: [ShortcutSection; 4] = [
    ShortcutSection {
        title: "Desenhar",
        items: &[
            s("1 a 8", "Escolher a ferramenta"),
            s("Enter", "Concluir a linha"),
            s("Esc", "Cancelar, soltar a seleção ou fechar"),
            s(
                "Shift (ao desenhar formas)",
                "Linha reta, quadrado ou círculo",
            ),
            s("R", "Girar"),
            s("H / V", "Espelhar na horizontal / na vertical"),
            s(
                "Setas / Shift + setas",
                "Mover um passo da grade / meio módulo",
            ),
            s("Delete ou Backspace", "Excluir"),
        ],
    },
    ShortcutSection {
        title: "Grade e vista",
        items: &[
            s("G", "Mudar o passo da grade"),
            s("F ou Ctrl + 8", "Ajustar ao desenho"),
            s("Ctrl + + / Ctrl + -", "Ampliar / reduzir"),
        ],
    },
    ShortcutSection {
        title: "Mouse",
        items: &[
            s("Clique duplo em um texto", "Escrever o texto"),
            s("Botão do meio ou Espaço + arrastar", "Deslocar o desenho"),
            s(
                "Roda / Shift + roda",
                "Zoom no cursor / deslocar na horizontal",
            ),
            s("Arrastar no vazio", "Seleção por caixa"),
            s("Ctrl + clique", "Adicionar ou remover da seleção"),
            s("Ctrl + arrastar", "Arrastar uma cópia"),
            s("Alt + clique", "Selecionar o que está por baixo"),
        ],
    },
    ShortcutSection {
        title: "Arquivo e área de transferência",
        items: &[
            s("Ctrl + S", "Salvar o símbolo"),
            s("Ctrl + W", "Fechar o editor"),
            s("Ctrl + Z / Ctrl + Y", "Desfazer / refazer"),
            s("Ctrl + X / C / V", "Recortar / copiar / colar"),
            s("Ctrl + D", "Duplicar"),
            s("Ctrl + A", "Selecionar tudo"),
        ],
    },
];

/// No editor de carimbos, com os dedos.
pub const BLOCKS_TOUCH: ShortcutSection = ShortcutSection {
    title: "Toque",
    items: &[
        s("Dois toques em uma célula", "Mudar o texto"),
        s("Arrastar o ponto azul", "Selecionar várias células"),
        s("Um toque em um cabeçalho", "Selecionar a coluna ou a linha"),
        s(
            "Arrastar a borda de um cabeçalho",
            "Mudar a largura ou a altura",
        ),
    ],
};

/// No editor de carimbos, com o teclado e o rato.
pub const BLOCKS: [ShortcutSection; 3] = [
    ShortcutSection {
        title: "Células",
        items: &[
            s(
                "Setas / Shift + setas",
                "Mudar de célula / estender a seleção",
            ),
            s("Tab / Shift + Tab", "Célula seguinte / anterior"),
            s("Uma letra", "Escrever um texto novo"),
            s("Enter ou F2", "Mudar o texto"),
            s("Esc", "Desistir do texto ou fechar"),
            s("Delete ou Backspace", "Limpar"),
            s("Ctrl + B", "Negrito"),
            s("Ctrl + J / Ctrl + K", "Unir / dividir células"),
            s("Ctrl + + / Ctrl + -", "Ampliar / reduzir"),
        ],
    },
    ShortcutSection {
        title: "Mouse",
        items: &[
            s("Clique duplo em uma célula", "Mudar o texto"),
            s("Arrastar ou Shift + clique", "Selecionar várias células"),
            s("Clique em um cabeçalho", "Selecionar a coluna ou a linha"),
            s(
                "Arrastar a borda de um cabeçalho",
                "Mudar a largura ou a altura",
            ),
            s("Botão direito", "Inserir, excluir, unir e dividir"),
        ],
    },
    ShortcutSection {
        title: "Arquivo e área de transferência",
        items: &[
            s("Ctrl + S", "Salvar o modelo"),
            s("Ctrl + W", "Fechar o editor"),
            s("Ctrl + Z / Ctrl + Y", "Desfazer / refazer"),
            s("Ctrl + X / C / V", "Recortar / copiar / colar"),
            s("Ctrl + A", "Selecionar tudo"),
        ],
    },
];

/// Uma linha de "Sobre o RustSimu" (por traduzir).
pub const ABOUT_TAGLINE: &str = "Editor CAD e simulador de circuitos elétricos industriais em Rust";
pub const ABOUT_HEADING: &str = "Recursos e normas técnicas";
pub const ABOUT_FEATURES: &str = "• Importação e exportação CADe_SIMU (.cad) e projetos com várias folhas em QElectroTech (.qet), JSON e TOML.\n• Numeração de bornes e identificação segundo a IEC 60947-1 e a IEC 81346.\n• Simulação em tempo real de circuitos de comando e potência trifásica, motores, inversores e soft starters.\n• Interface nativa em Rust com aceleração por GPU.";
/// A licença do programa.
pub const LICENSE: &str = "GPL-3.0-or-later";

/// "Versão 0.0.3 · Licença GPL-3.0-or-later", com a versão de cada programa.
pub fn version_line(lang: crate::text::i18n::AppLanguage, version: &str) -> String {
    lang.format("Versão {} · Licença {}", &[&version, &LICENSE])
}

#[cfg(test)]
mod tests;
