//! Painel da válvula configurável, no modelo da janela "Configure Way Valve" do FluidSIM.
//!
//! Cada controlo devolve o código da configuração alterada em [`Message::SetValveConfig`]; a
//! peça guarda-o no `qet_type` e o desenho, os bornes e a simulação saem dele.

use iced::widget::{button, checkbox, column, pick_list, row, text, text_input, Space};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{CadeSimuApp, Message};
use crate::pneu::valvula::{
    casas_disponiveis, nome_da_casa, ConfigValvula, Eletro, Lado, LadoId, Manual, Mecanico, Meio,
    VIAS,
};
use crate::theme::{self, tokens};

/// Nenhum acionamento numa lista.
const NENHUM: &str = "—";

fn send(c: &ConfigValvula) -> Message {
    Message::SetValveConfig(c.codigo())
}

/// Editor da válvula, ou `None` se a peça não for uma válvula configurável.
pub fn editor<'a>(
    app: &'a CadeSimuApp,
    item: &crate::model::SchematicItem,
) -> Option<Element<'a, Message>> {
    let cfg = ConfigValvula::de_codigo(item.symbol_id_or_slug()?)?;
    let t = tokens(&app.theme());
    let label = |s: &'static str| text(s).size(10.5).color(t.text2);
    let small = |s: &'static str| text(s).size(11.5);

    // Descrição.
    let generated = cfg.descricao_gerada();
    let current = cfg.descricao.clone().unwrap_or_default();
    let c0 = cfg.clone();
    let description = column![
        label("Descrição"),
        text_input(&generated, &current)
            .on_input(move |v| {
                let mut c = c0.clone();
                c.descricao = (!v.trim().is_empty()).then_some(v);
                send(&c)
            })
            .padding(Padding::from([4.0, 6.0]))
            .size(11.5)
            .style(theme::field),
    ]
    .spacing(2);

    // Corpo: meio, vias, posições, casas, posição inicial, reversível.
    let c1 = cfg.clone();
    let medium = pick_list(
        vec!["Ar".to_string(), "Óleo".to_string()],
        Some(
            if cfg.meio == Meio::Oleo {
                "Óleo"
            } else {
                "Ar"
            }
            .to_string(),
        ),
        move |m| {
            let mut c = c1.clone();
            c.meio = if m == "Óleo" { Meio::Oleo } else { Meio::Ar };
            send(&c)
        },
    )
    .text_size(11.5);
    let c2 = cfg.clone();
    let ways = pick_list(VIAS.to_vec(), Some(cfg.vias), move |v| {
        send(&with_ways(&c2, v))
    })
    .text_size(11.5);
    let c3 = cfg.clone();
    let positions = pick_list(vec![2usize, 3, 4], Some(cfg.casas.len()), move |n| {
        send(&with_positions(&c3, n))
    })
    .text_size(11.5);
    let body_head = row![
        column![label("Meio"), medium].spacing(2),
        column![label("Vias"), ways].spacing(2),
        column![label("Posições"), positions].spacing(2),
    ]
    .spacing(8);

    let names: Vec<String> = casas_disponiveis(cfg.vias)
        .into_iter()
        .map(|(n, _)| n.to_string())
        .collect();
    let mut cells = column![label("Casas, da esquerda para a direita")].spacing(4);
    for (i, casa) in cfg.casas.iter().enumerate() {
        let c = cfg.clone();
        let pick = pick_list(
            names.clone(),
            Some(nome_da_casa(cfg.vias, casa)),
            move |nome| {
                let mut c = c.clone();
                if let Some((_, l)) = casas_disponiveis(c.vias)
                    .into_iter()
                    .find(|(n, _)| *n == nome)
                {
                    c.casas[i] = l;
                }
                send(&c)
            },
        )
        .text_size(11.0)
        .width(Length::Fill);
        let c = cfg.clone();
        let initial = checkbox("Inicial", cfg.inicial == i)
            .on_toggle(move |_| {
                let mut c = c.clone();
                c.inicial = i;
                send(&c)
            })
            .size(14)
            .text_size(11.0);
        cells = cells.push(
            row![text(format!("{}", i + 1)).size(11).width(14), pick, initial]
                .spacing(6)
                .align_y(Alignment::Center),
        );
    }
    let c4 = cfg.clone();
    let reversible = checkbox("Reversível", cfg.reversivel)
        .on_toggle(move |v| {
            let mut c = c4.clone();
            c.reversivel = v;
            send(&c)
        })
        .size(14)
        .text_size(11.5);

    // Acionamentos.
    let sides = row![
        side_editor(&cfg, LadoId::Esquerdo, t.text2),
        side_editor(&cfg, LadoId::Direito, t.text2),
    ]
    .spacing(10);

    // Sinal dominante e caudal.
    let c5 = cfg.clone();
    let dominant = pick_list(
        vec![
            "Nenhum".to_string(),
            "Esquerdo".to_string(),
            "Direito".to_string(),
        ],
        Some(
            match cfg.dominante {
                None => "Nenhum",
                Some(LadoId::Esquerdo) => "Esquerdo",
                Some(LadoId::Direito) => "Direito",
            }
            .to_string(),
        ),
        move |v| {
            let mut c = c5.clone();
            c.dominante = match v.as_str() {
                "Esquerdo" => Some(LadoId::Esquerdo),
                "Direito" => Some(LadoId::Direito),
                _ => None,
            };
            send(&c)
        },
    )
    .text_size(11.5);
    let c6 = cfg.clone();
    let flow = text_input("360", &cfg.caudal_lpm.to_string())
        .on_input(move |v| {
            let mut c = c6.clone();
            let digits: String = v.chars().filter(char::is_ascii_digit).collect();
            c.caudal_lpm = digits.parse::<u32>().unwrap_or(0).clamp(0, 5000);
            send(&c)
        })
        .padding(Padding::from([4.0, 6.0]))
        .size(11.5)
        .width(70)
        .style(theme::field);
    let extra = row![
        column![label("Sinal dominante"), dominant].spacing(2),
        column![label("Caudal nominal (l/min)"), flow].spacing(2),
    ]
    .spacing(10);

    let mirror = row![
        label("Espelhar"),
        button(small("Horizontal (H)"))
            .style(theme::pill_ghost)
            .padding(Padding::from([3.0, 8.0]))
            .on_press(Message::MirrorHorizontal),
        button(small("Vertical (V)"))
            .style(theme::pill_ghost)
            .padding(Padding::from([3.0, 8.0]))
            .on_press(Message::MirrorVertical),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    Some(
        column![
            text("Válvula configurável").size(12),
            description,
            body_head,
            cells,
            reversible,
            text("Acionamento").size(11.5),
            sides,
            extra,
            mirror,
            text("O caudal nominal e a reversibilidade ficam guardados, mas ainda não mudam a simulação.")
                .size(9.5)
                .color(t.text2),
        ]
        .spacing(8)
        .into(),
    )
}

/// Controlos de um lado: molas, pilotagem e os três tipos de comando.
fn side_editor<'a>(cfg: &ConfigValvula, l: LadoId, muted: iced::Color) -> Element<'a, Message> {
    let lado = match l {
        LadoId::Esquerdo => cfg.esquerdo.clone(),
        LadoId::Direito => cfg.direito.clone(),
    };
    let with = move |f: &dyn Fn(&mut Lado)| {
        let mut c = cfg.clone();
        match l {
            LadoId::Esquerdo => f(&mut c.esquerdo),
            LadoId::Direito => f(&mut c.direito),
        }
        send(&c)
    };
    let tick = |label: &'static str, on: bool, msg_on: Message, msg_off: Message| {
        checkbox(label, on)
            .on_toggle(move |v| if v { msg_on.clone() } else { msg_off.clone() })
            .size(14)
            .text_size(11.0)
    };
    let mut col = column![text(match l {
        LadoId::Esquerdo => "Esquerdo",
        LadoId::Direito => "Direito",
    })
    .size(11)
    .color(muted)]
    .spacing(4)
    .width(Length::Fill);

    col = col.push(tick(
        "Retorno por mola",
        lado.mola,
        with(&|s| s.mola = true),
        with(&|s| s.mola = false),
    ));
    col = col.push(tick(
        "Pilotada",
        lado.pilotada,
        with(&|s| s.pilotada = true),
        with(&|s| {
            s.pilotada = false;
            s.pilotada_externa = false;
        }),
    ));
    if lado.pilotada {
        col = col.push(row![
            Space::with_width(16),
            tick(
                "Alimentação externa",
                lado.pilotada_externa,
                with(&|s| s.pilotada_externa = true),
                with(&|s| s.pilotada_externa = false),
            )
        ]);
    }
    col = col.push(tick(
        "Mola pneumática",
        lado.mola_pneumatica,
        with(&|s| s.mola_pneumatica = true),
        with(&|s| {
            s.mola_pneumatica = false;
            s.mola_pneumatica_externa = false;
        }),
    ));
    if lado.mola_pneumatica {
        col = col.push(row![
            Space::with_width(16),
            tick(
                "Alimentação externa",
                lado.mola_pneumatica_externa,
                with(&|s| s.mola_pneumatica_externa = true),
                with(&|s| s.mola_pneumatica_externa = false),
            )
        ]);
    }

    let opts = |names: Vec<&'static str>| -> Vec<String> {
        std::iter::once(NENHUM)
            .chain(names)
            .map(str::to_string)
            .collect()
    };
    let current = |n: Option<&'static str>| Some(n.unwrap_or(NENHUM).to_string());

    let c = cfg.clone();
    let manual = pick_list(
        opts(Manual::TODOS.iter().map(|m| m.nome()).collect()),
        current(lado.manual.map(Manual::nome)),
        move |v| {
            let mut c = c.clone();
            let m = Manual::TODOS.iter().copied().find(|m| m.nome() == v);
            side_mut(&mut c, l).manual = m;
            send(&c)
        },
    )
    .text_size(11.0)
    .width(Length::Fill);
    let c = cfg.clone();
    let mechanical = pick_list(
        opts(Mecanico::TODOS.iter().map(|m| m.nome()).collect()),
        current(lado.mecanico.map(Mecanico::nome)),
        move |v| {
            let mut c = c.clone();
            let m = Mecanico::TODOS.iter().copied().find(|m| m.nome() == v);
            side_mut(&mut c, l).mecanico = m;
            send(&c)
        },
    )
    .text_size(11.0)
    .width(Length::Fill);
    let c = cfg.clone();
    let electric = pick_list(
        opts(Eletro::TODOS.iter().map(|m| m.nome()).collect()),
        current(lado.eletro.map(Eletro::nome)),
        move |v| {
            let mut c = c.clone();
            let m = Eletro::TODOS.iter().copied().find(|m| m.nome() == v);
            side_mut(&mut c, l).eletro = m;
            send(&c)
        },
    )
    .text_size(11.0)
    .width(Length::Fill);
    let lbl = |s: &'static str| text(s).size(10.0).color(muted);
    col.push(column![lbl("Manual"), manual].spacing(1))
        .push(column![lbl("Mecânico"), mechanical].spacing(1))
        .push(column![lbl("Pneumático / elétrico"), electric].spacing(1))
        .into()
}

fn side_mut(c: &mut ConfigValvula, l: LadoId) -> &mut Lado {
    match l {
        LadoId::Esquerdo => &mut c.esquerdo,
        LadoId::Direito => &mut c.direito,
    }
}

/// Muda o número de vias: as casas passam às mais comuns desse corpo.
fn with_ways(c: &ConfigValvula, vias: u8) -> ConfigValvula {
    let mut c = c.clone();
    if c.vias == vias {
        return c;
    }
    c.vias = vias;
    let options = casas_disponiveis(vias);
    let first = options.get(1).map(|o| o.1.clone()).unwrap_or_default();
    let last = options.get(2).map(|o| o.1.clone()).unwrap_or_default();
    let n = c.casas.len();
    c.casas = (0..n)
        .map(|i| match i {
            0 => first.clone(),
            i if i + 1 == n => last.clone(),
            _ => Vec::new(),
        })
        .collect();
    c
}

/// Muda o número de posições: ficam as casas das pontas, e as do meio fechadas.
fn with_positions(c: &ConfigValvula, n: usize) -> ConfigValvula {
    let mut c = c.clone();
    if c.casas.len() == n {
        return c;
    }
    let first = c.casas.first().cloned().unwrap_or_default();
    let last = c.casas.last().cloned().unwrap_or_default();
    c.casas = (0..n)
        .map(|i| match i {
            0 => first.clone(),
            i if i + 1 == n => last.clone(),
            _ => Vec::new(),
        })
        .collect();
    c.inicial = if n == 3 { 1 } else { n - 1 };
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mudar_vias_e_posicoes_da_sempre_uma_valvula_valida() {
        let base = ConfigValvula::predefinida_5_2();
        for v in VIAS {
            for n in [2, 3, 4] {
                let c = with_positions(&with_ways(&base, *v), n);
                assert!(c.valida(), "{v} vias, {n} posições");
                assert!(ConfigValvula::de_codigo(&c.codigo()).is_some());
            }
        }
        let c = with_positions(&base, 3);
        assert_eq!(c.inicial, 1, "três posições: repousa no centro");
        assert!(c.casas[1].is_empty());
    }
}
