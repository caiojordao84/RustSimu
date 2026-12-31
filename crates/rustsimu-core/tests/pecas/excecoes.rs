//! Onde a declaração de uma peça se afasta da ficha, de propósito, e porquê.
//!
//! As fichas dos cilindros são todas a mesma lista, também com o que aquele cilindro não tem. Uma
//! exceção que já não muda nada na ficha faz falhar o teste.

use crate::fichas::Sheet;
use rustsimu_core::symbols::params::semiconductors::{
    typical, LIGHTS, REF_AMPS, REF_VOLTS, SERIES,
};
use rustsimu_core::symbols::params::{lamps, machines, PartParams};

/// Uma peça e o nome, na ficha, do que ela não declara.
struct Omitted {
    names: &'static [&'static str],
    parts: &'static [&'static str],
}

/// Peças em que nada se move nem muda de forma: condensadores, bobina, transformadores,
/// alimentações, ponte retificadora, fonte trifásica,
/// fonte de corrente, resistências, potenciómetros, transístores, TRIAC, fotodíodo e operacionais.
/// Com tensão, o que muda é a cor e a leitura. A ligação de eixos é um traço.
pub const ONE_DRAWING: &[i32] = &[
    1018, 1050, 1080, 1081, 1082, 1083, 1085, 1091, 1092, 1093, 1094, 1095, 1096, 1097, 1099, 1100,
    1101, 1103, 1104, 1105, 1106, 1107, 1108, 1110, 1111, 1112, 1114, 1115, 1116, 1117, 1119, 1120,
    3007, 3011, 3012, 3013, 3017, 3018,
];

const EVERY_CYLINDER: &[&str] = &[
    "PALC", "PAL1", "PALM", "PAL2", "PAL2P", "PALG", "PALGP", "PALSM", "PALS", "PALSA",
];

const OMITTED: &[Omitted] = &[
    // São contas dos diâmetros, e na ficha nem batem certo com os dela (20 e 8 mm dão 3,14 e
    // 2,64 cm²).
    Omitted {
        names: &["Área do êmbolo", "Área anular"],
        parts: EVERY_CYLINDER,
    },
    Omitted {
        names: &["Área do êmbolo", "Área anular"],
        parts: &["HCILC", "HCILD", "HCILA", "HCILP", "HCILS"],
    },
    // Um carro não tem haste.
    Omitted {
        names: &["Diâmetro da haste"],
        parts: &["PALSM", "PALS", "PALSA"],
    },
    // Não têm mola.
    Omitted {
        names: &["Pressão da mola em x = 0", "Pressão da mola em x máximo"],
        parts: &["PAL2", "PAL2P", "PALG", "PALGP", "PALSM", "PALS", "PALSA"],
    },
    Omitted {
        names: &["Pressão da mola em x = 0", "Pressão da mola em x máximo"],
        parts: &["HCILD", "HCILA", "HCILP"],
    },
    // Não amortecem.
    Omitted {
        names: &["Comprimento de amortecimento"],
        parts: &["HCILD", "HCILS"],
    },
    Omitted {
        names: &["Comprimento de amortecimento"],
        parts: &["PAL1", "PALG", "PALGP", "PALSM", "PALS"],
    },
    // Só têm uma via.
    Omitted {
        names: &["Fuga em B"],
        parts: &["PAL1"],
    },
    Omitted {
        names: &["Fuga em A"],
        parts: &["PALM"],
    },
];

/// Os músculos têm na ficha o nome comercial; os nossos dizem o diâmetro e a ligação das pontas.
const MUSCLES: [(&str, &str); 2] = [
    (
        "DMSP-10, DMSP-20, DMSP-40, MAS-10, MAS-20, MAS-40",
        "Ø 10 mm, pontas prensadas, Ø 20 mm, pontas prensadas, Ø 40 mm, pontas prensadas, \
         Ø 10 mm, pontas roscadas, Ø 20 mm, pontas roscadas, Ø 40 mm, pontas roscadas",
    ),
    ("DMSP-10", "Ø 10 mm, pontas prensadas"),
];

/// O sinaleiro cumpre duas fichas, e a escolha do cálculo diz qual delas vale: a primeira só tem a
/// resistência e a tensão mínima.
pub fn of_sheet(part: &PartParams, number: &str) -> PartParams {
    let mut out = *part;
    if part.part == "9008" {
        let (first, second) = part.params.split_at(3);
        let keys: Vec<_> = first.iter().map(|p| p.key).collect();
        assert_eq!(keys, [lamps::BY, lamps::LOAD_OHMS, lamps::LEAST_VOLTS]);
        match number {
            "FS423" => (out.params, out.faults) = (first, &[]),
            _ => out.params = second,
        }
    }
    if part.part == "1006" {
        // O motor de ímanes também cumpre duas: a dos comandos só tem estes dois ajustes, e a do
        // laboratório tem o resto.
        let simple = [machines::EXTERNAL_TORQUE, machines::NO_LOAD_RPM];
        let at = part.params.iter().position(|p| p.key == simple[0]).unwrap();
        let (first, second) = part.params.split_at(at);
        let keys: Vec<_> = second.iter().map(|p| p.key).collect();
        assert_eq!(keys, [simple[0], simple[1], machines::INERTIA]);
        out.params = match number {
            "FS417" => second,
            _ => {
                let of_plate = first.iter().chain(&second[..1]).chain(&second[2..]);
                of_plate.copied().collect::<Vec<_>>().leak()
            }
        };
    }
    out
}

/// O modo de medida que as fichas têm, e o que juntamos: o valor instantâneo de uma alternada no
/// fim de um passo não diz nada, e por isso o aparelho começa no automático.
const MODES: &str = ", Automático, Valor médio (CC)";

/// As gamas de um limitador e de uma placa, como estão na ficha e como as escrevemos.
const RANGES: [(&str, &str); 5] = [
    (
        r"Entrada \[-10 V..10 V\] —&gt; Saída \[0 V..10 V\]",
        "−10 a 10 V para 0 a 10 V",
    ),
    (
        r"Entrada \[-10 V..10 V\] —&gt; Saída \[-10 V..10 V\]",
        "−10 a 10 V para −10 a 10 V",
    ),
    ("Entrada manual", "Limites escritos"),
    ("-10 .. 10 V", "−10 a 10 V"),
    ("0 .. 10 V", "0 a 10 V"),
];

/// A ficha como esta peça a cumpre.
pub fn adapted(part: &str, sheet: &Sheet) -> Sheet {
    let mut out = sheet.clone();
    for rule in OMITTED.iter().filter(|r| r.parts.contains(&part)) {
        for name in rule.names {
            let before = out.params.len() + out.faults.len();
            out.params.retain(|p| p.name != *name);
            out.faults.retain(|f| f != name);
            let after = out.params.len() + out.faults.len();
            assert_eq!(before, after + 1, "{part}: a ficha já não tem «{name}»");
        }
    }
    if part == "1087" {
        // As três fichas são o mesmo LED com outra cor, e escolher a cor traz os valores dela.
        let keys = [REF_VOLTS[0], REF_AMPS[0], SERIES];
        let value = |name: &str| {
            let param = out.params.iter().find(|p| p.name == name);
            param.expect(name).start.parse::<f64>().unwrap()
        };
        let sheet = [
            "Tensão de referência",
            "Corrente de referência",
            "Resistência em série",
        ];
        let sheet: Vec<_> = keys.into_iter().zip(sheet.map(value)).collect();
        let colours = ["red", "green", "blue"];
        assert!(colours.iter().any(|c| typical(part, LIGHTS[0], c) == sheet));
        for (name, (_, start)) in [
            "Tensão de referência",
            "Corrente de referência",
            "Resistência em série",
        ]
        .iter()
        .zip(typical(part, LIGHTS[0], "red"))
        {
            let param = out.params.iter_mut().find(|p| p.name == *name).unwrap();
            param.start = start.to_string();
        }
    }
    if ["1143", "1152", "1154", "1155"].contains(&part) {
        let named = ["Modo de operação", "Seleção de faixa"];
        let mode = out.params.iter_mut().find(|p| named.contains(&&*p.name));
        let mode = mode.expect("gama dos sinais");
        for (theirs, ours) in RANGES {
            mode.range = mode.range.replace(theirs, ours);
            mode.start = mode.start.replace(theirs, ours);
        }
    }
    if part == "PREGE" {
        // A ficha começa em 0 V e diz que o mínimo é 0,1.
        let least = out.params.iter_mut().find(|p| p.name == "Tensão mínima");
        let least = least.expect("tensão mínima");
        assert_eq!((&*least.range, &*least.start), ("0.1 ... 100 V", "0"));
        least.range = "0 ... 100 V".into();
    }
    if part == "PALMP" {
        // A ficha começa em 0 mm, onde o ar na via 1 não faria nada.
        let middle = out.params.iter_mut();
        let middle = middle
            .into_iter()
            .find(|p| p.name == "Posição intermediária");
        let middle = middle.expect("posição intermediária");
        assert_eq!(middle.start, "0");
        middle.start = "100".into();
    }
    // A mesma peça, numa ficha com o binário até 20 N·m e na outra até 100: vale a faixa maior.
    if part == "1006" && out.params.len() == 2 {
        let load = &mut out.params[0];
        assert_eq!(
            (&*load.name, &*load.range),
            ("Torque externo", "0 ... 20 N.m")
        );
        load.range = "0 ... 100 N.m".into();
    }
    if ["1119", "1120"].contains(&part) {
        let mode = out.params.iter_mut().find(|p| p.name == "Modo de medição");
        let mode = mode.expect("modo de medição");
        assert_eq!(mode.start, "Valor instantâneo");
        mode.range.push_str(MODES);
        mode.start = "Automático".into();
    }
    if part == "PVAZA" {
        // A ficha começa em 1000 l/min, fora da faixa que ela própria dá.
        for param in out
            .params
            .iter_mut()
            .filter(|p| p.range.starts_with("-500 "))
        {
            param.range = "-5000 ... 5000 l/min".into();
        }
    }
    if part.starts_with("PMUS") {
        let kind = out.params.iter_mut().find(|p| p.name == "Tipo");
        let kind = kind.expect("tipo do músculo");
        let [(range, ours), (start, first)] = MUSCLES;
        assert_eq!([&kind.range, &kind.start], [range, start], "{part}");
        (kind.range, kind.start) = (ours.into(), first.into());
    }
    out
}
