//! Sítio da etiqueta (-Q1, -KM1), do valor e do estado de uma peça em pé.

use crate::model::{ItemSimState, SchematicItem};
use crate::sim::rules::regulated;
use crate::symbols::{coil_drawn_as, detector_in_drawing, fine_line, latching_coil, symbol_of};

/// Largura estimada de um carácter da etiqueta, em unidades da folha (letra de 3 u).
pub const TAG_CHAR_WIDTH: f32 = 2.2;

/// Peças com o comando desenhado à esquerda da âncora (botão "E", cogumelo, punho, rearme do
/// relé térmico): a etiqueta acaba nesta coordenada x (unidades), alinhada pela direita, para
/// nunca ficar por cima do comando, seja "-F" ou "-KM10".
fn tag_right_edge(tipo: i32) -> Option<i32> {
    match tipo {
        6005 | 6006 | 6008..=6012 => Some(-10),
        // Bobinas e temporizadores: antes da faixa que diz o tipo.
        9000 | 9003 | 9008 => Some(-4),
        9001 | 9004 | 9005 | 9016 => Some(-6),
        9002 | 9006 | 9007 | 9014 | 9015 => Some(-8),
        9009 => Some(-7),
        9010..=9013 => Some(-3),
        // Detetores: a caixa leva a marca da tecnologia à esquerda.
        7551 => Some(-3),
        7594 | 7600 => Some(-8),
        7500..=7570 | 7577 | 7582 => Some(-10),
        // Caixa da sobretensão, à esquerda do primeiro polo.
        9044 | 9045 => Some(-9),
        // Potência e relés eletrónicos: a caixa começa 2 a 3 u à esquerda da âncora.
        1053 | 1070 | 1071 => Some(-4),
        1050
        | 1051
        | 1054..=1063
        | 1065..=1067
        | 1072..=1076
        | 1080..=1083
        | 1087
        | 1090
        | 1098..=1100
        | 1110
        | 1111
        | 9040..=9043 => Some(-3),
        1086 => Some(-4),
        1089 => Some(-6),
        1088 => Some(-9),
        // Transístores: antes da porta ou da base.
        1085 | 1091..=1097 => Some(-10),
        // Fotodíodos: antes das setas da luz, e da lâmpada.
        1101 | 1108 => Some(-8),
        1102 | 1109 => Some(-17),
        // Antes da linha que corta o corpo.
        1105..=1107 => Some(-6),
        1103 | 1104 => Some(-1),
        // Antes da linha do sensor de força, e da roda dentada do sensor Hall.
        1117 => Some(-6),
        1118 => Some(-13),
        1124..=1134 => Some(-5),
        // Por cima do corpo, à esquerda do borne da alimentação.
        1135..=1156 | 1158..=1160 => Some(-1),
        // Antes da seta do solenoide.
        1157 => Some(-5),
        // Botões e comandos: a cabeça, a manopla ou o rolete fica à esquerda dos contactos.
        8020 | 8021 | 8033 => Some(-11),
        8008..=8015 | 8022 | 8030..=8032 | 8034 => Some(-10),
        8004..=8007 => Some(-9),
        // Bornes e réguas: antes do contorno.
        4011 | 4012 => Some(-3),
        4015..=4017 => Some(-4),
        8016..=8019 => Some(-8),
        8023 => Some(-6),
        6007 | 8000..=8003 => Some(-7),
        // Contactos temporizados: antes do arco do retardo.
        7008..=7015 => Some(-6),
        7004..=7007 => Some(-5),
        // Interruptores e seccionadora: antes do comando manual.
        2003..=2005 | 2007 => Some(-7),
        // Seccionadores com fusível: a lâmina aberta sai 3 u para a esquerda.
        5005..=5009 => Some(-4),
        // A haste de trás do cilindro de dupla haste sai 13,5 u para a esquerda.
        10505 => Some(-15),
        // Motores: a etiqueta acaba antes da carcaça.
        // Com veio à esquerda: por cima dele.
        1000..=1008 | 1010..=1016 => Some(-4),
        // O motor do atuador linear começa 8,5 u à esquerda da âncora.
        10550 => Some(-10),
        _ => None,
    }
}

/// Canto superior esquerdo da etiqueta (-Q1, -KM1) de uma peça, em unidades da folha.
/// Por omissão, 8 u à esquerda da âncora e 3 u abaixo, como no CADe_SIMU; uma etiqueta comprida
/// começa mais à esquerda, para acabar antes do desenho.
pub fn tag_position(item: &SchematicItem) -> (f32, f32) {
    crate::sheet::labels::tag_clear_of_drawing(item, tag_corner(item))
}

fn tag_corner(item: &SchematicItem) -> (f32, f32) {
    let (x, y) = (item.x1 as f32, item.y1 as f32);
    if let Some(sym) = symbol_of(item).filter(|s| s.drawing().is_some()) {
        // À esquerda do condutor, à altura que não obrigue a afastá-la do desenho.
        let w = item.tag.chars().count() as f32 * TAG_CHAR_WIDTH;
        let top = y + (sym.bounds.1 as f32 / 5.0).max(0.0);
        let places = [3.0, 1.0].map(|dy| (x - 1.0 - w, top + dy));
        let clear = |p: &(f32, f32)| crate::sheet::labels::tag_clear_of_drawing(item, *p) == *p;
        return places.into_iter().find(clear).unwrap_or(places[0]);
    }
    let drawn = if latching_coil(item) {
        9001
    } else {
        coil_drawn_as(item)
    };
    if let Some(right) = tag_right_edge(drawn) {
        let w = item.tag.chars().count() as f32 * TAG_CHAR_WIDTH;
        // O fio que chega à base ou à porta passa 6 u abaixo do primeiro borne: a etiqueta fica
        // por cima dele.
        let down = match drawn {
            1091..=1097 => 1.0,
            // Entre os fios das duas entradas.
            1103 | 1104 => 5.0,
            // Por cima do corpo, que começa 3 u abaixo do borne da alimentação.
            1135..=1156 | 1158..=1160 => 0.0,
            _ => 3.0,
        };
        return (x + right as f32 - w, y + down);
    }
    match item.tipo {
        // Alimentações: à altura do círculo, a acabar antes dele.
        3000..=3011 | 3033 | 3034 => {
            let w = item.tag.chars().count() as f32 * TAG_CHAR_WIDTH;
            (x - 2.0 - w, y - 5.0)
        }
        // Vacuostatos: à esquerda do corpo, que fica por cima da tomada de vácuo.
        7576 | 7588 => {
            let w = item.tag.chars().count() as f32 * TAG_CHAR_WIDTH;
            (x - 4.0 - w, y - 5.0)
        }
        // O multímetro tem os bornes por baixo: a etiqueta fica à esquerda do corpo.
        1084 => {
            let w = item.tag.chars().count() as f32 * TAG_CHAR_WIDTH;
            (x - 4.0 - w, y - 10.0)
        }
        1000..=1012 => (x - 8.0, y + 9.0),
        // A bancada tem o veio à direita: a etiqueta fica por cima do corpo.
        1017 => (x - 21.0, y - 8.0),
        1018 => (x + 3.0, y - 5.0),
        // Intertravamento: ao centro, à altura do topo dos contactores. A etiqueta leva os dois
        // (-KM1/-KM2); à esquerda cairia sobre o primeiro, e mais abaixo sobre os nomes dos bornes.
        2009 => (
            x - crate::sheet::labels::tag_width(&item.tag) / 2.0,
            y - 3.0,
        ),
        _ => (x - 8.0, y + 3.0),
    }
}

/// Canto do texto de um atuador (o valor fora da simulação, o curso durante ela): debaixo da
/// etiqueta, porque os solenoides ou a haste ocupam o espaço à volta do corpo.
pub fn actuator_text_pos(item: &SchematicItem) -> (f32, f32) {
    let (x, y) = tag_position(item);
    (x, y + super::labels::TAG_TEXT)
}

/// Canto do estado de um motor (`DIRETA (CW)`, `FALTA DE FASE!`): logo por baixo da carcaça ou, se
/// há bornes por baixo, a seguir aos nomes deles.
pub fn motor_status_pos(item: &SchematicItem) -> (f32, f32) {
    let ours = symbol_of(item).filter(|s| s.drawing().is_some());
    let (dx, dy) = match item.tipo {
        _ if ours.is_some() => (-2.0, ours.map_or(0.0, |s| s.bounds.3 as f32 / 5.0) + 1.5),
        1001 => (-2.0, 26.5),
        1003..=1005 => (-2.0, 20.5),
        1006 => (-2.0, 14.5),
        1007 | 1014 => (-2.0, 16.0),
        1013 | 1015 | 1016 => (-2.0, 17.5),
        1017 => (-21.0, 5.0),
        1008 | 1010 => (-1.0, 16.5),
        _ => (-2.0, 21.5),
    };
    (item.x1 as f32 + dx, item.y1 as f32 + dy)
}

/// O cursor de um potenciómetro, que se lê na folha.
pub fn cursor_text(item: &SchematicItem, state: &ItemSimState) -> Option<String> {
    let now = regulated::now(item, state).filter(|_| matches!(item.tipo, 1110 | 1111))?;
    Some(format!("{now:.0} %"))
}

/// Se há alguma coisa para escrever no sítio do valor.
pub fn has_value(item: &SchematicItem) -> bool {
    !item.value.is_empty() || matches!(item.tipo, 1110 | 1111)
}

/// Texto e canto do valor de uma peça. Nos atuadores (10500–10550) o valor é a válvula (`5/2B`)
/// ou a tensão (`24V`); nas outras peças é um tempo, em segundos, ou um valor com a sua unidade.
pub fn value_label(item: &SchematicItem) -> (f32, f32, String) {
    let ours = symbol_of(item).is_none_or(|s| s.drawing().is_none());
    if matches!(item.tipo, 10500..=10509 | 10550) {
        let (x, y) = actuator_text_pos(item);
        (x, y, item.value.clone())
    } else if matches!(item.tipo, 7576 | 7588) {
        // Vacuostatos: o tipo de saída (PNP), à direita da mola de ajuste.
        let (x, y) = (item.x1 as f32, item.y1 as f32);
        (x + 6.0, y - 5.0, item.value.clone())
    } else if ours && detector_in_drawing(item.tipo) {
        // Detetores: a saída (PNP, NPN) por baixo da caixa, à esquerda do borne. O emissor, sem
        // saída, tem o texto à direita da caixa.
        let (dx, dy) = match item.tipo {
            7551 => (5.0, 5.0),
            7594 | 7600 => (-7.0, 10.0),
            _ => (-9.0, 10.0),
        };
        (item.x1 as f32 + dx, item.y1 as f32 + dy, item.value.clone())
    } else {
        // Nas peças da proposta A, à direita do corpo.
        let right = symbol_of(item)
            .filter(|s| s.drawing().is_some() || fine_line(s.tipo))
            .map_or(5.0, |s| (s.bounds.2 as f32 / 5.0 + 1.0).max(5.0));
        // Um número sozinho leva a unidade da peça; `24VCC` ou `30mA` já a trazem.
        let number = item.value.trim().replace(',', ".").parse::<f32>().is_ok();
        let unit = match item.tipo {
            _ if !number => "",
            // O contador conta pulsos, não segundos.
            9016 => "",
            1054 | 1055 => " Hz",
            1057..=1060 => " V",
            _ => "s",
        };
        // Num potenciómetro, por baixo do fio do cursor.
        let down = match item.tipo {
            1110 => 8.5,
            // O corpo do multímetro fica por cima dos bornes.
            1084 => -10.0,
            _ => 5.0,
        };
        (
            item.x1 as f32 + right,
            item.y1 as f32 + down,
            match cursor_text(item, &ItemSimState::default()) {
                Some(at) => format!("{} {at}", item.value).trim().to_string(),
                None => format!("{}{unit}", item.value),
            },
        )
    }
}
