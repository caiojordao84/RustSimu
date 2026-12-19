//! Painel da válvula configurável, no modelo da janela "Configure Way Valve" do FluidSIM.
//!
//! Cada controlo devolve o código da configuração alterada em [`Message::SetValveConfig`]; a
//! peça guarda-o no `qet_type` e o desenho, os bornes e a simulação saem dele.

use iced::widget::{button, checkbox, column, pick_list, row, text, text_input, Space};
use iced::{Alignment, Element, Length, Padding};

use super::widgets::named_pick_list;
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
    let lang = app.language;
    let cfg = ConfigValvula::de_codigo(item.symbol_id_or_slug()?)?;
    let t = tokens(&app.theme());
    let label = |s: &'static str| text(s).size(10.5).color(t.text2);
    let small = |s: &'static str| text(s).size(11.5);

    // Descrição.
    let generated = cfg.descricao_gerada_in(lang);
    let current = cfg.descricao.clone().unwrap_or_default();
    let c0 = cfg.clone();
    let description = column![
        label(lang.tr("Descrição")),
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
    let medium = named_pick_list(
        [Meio::Ar, Meio::Oleo],
        cfg.meio,
        |m| {
            lang.tr(match m {
                Meio::Ar => "Ar",
                Meio::Oleo => "Óleo",
            })
            .to_owned()
        },
        move |m| {
            let mut c = c1.clone();
            c.meio = m;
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
        column![label(lang.tr("Fluido")), medium].spacing(2),
        column![label(lang.tr("Vias")), ways].spacing(2),
        column![label(lang.tr("Posições")), positions].spacing(2),
    ]
    .spacing(8);

    let vias = cfg.vias;
    let positions = casas_disponiveis(vias);
    let mut cells = column![label(lang.tr("Posições da esquerda para a direita"))].spacing(4);
    for (i, casa) in cfg.casas.iter().enumerate() {
        let c = cfg.clone();
        let pick = named_pick_list(
            positions.iter().map(|(_, links)| links.clone()),
            casa.clone(),
            |links| lang.tr(&nome_da_casa(vias, links)).to_owned(),
            move |links| {
                let mut c = c.clone();
                c.casas[i] = links;
                send(&c)
            },
        )
        .text_size(11.0)
        .width(Length::Fill);
        let c = cfg.clone();
        let initial = checkbox(lang.tr("Inicial"), cfg.inicial == i)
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
    let reversible = checkbox(lang.tr("Reversível"), cfg.reversivel)
        .on_toggle(move |v| {
            let mut c = c4.clone();
            c.reversivel = v;
            send(&c)
        })
        .size(14)
        .text_size(11.5);

    // Acionamentos.
    let sides = row![
        side_editor(lang, &cfg, LadoId::Esquerdo, t.text2),
        side_editor(lang, &cfg, LadoId::Direito, t.text2),
    ]
    .spacing(10);

    // Sinal dominante e caudal.
    let c5 = cfg.clone();
    let dominant = named_pick_list(
        [None, Some(LadoId::Esquerdo), Some(LadoId::Direito)],
        cfg.dominante,
        |v| {
            lang.tr(match v {
                None => "Nenhum",
                Some(LadoId::Esquerdo) => "Esquerdo",
                Some(LadoId::Direito) => "Direito",
            })
            .to_owned()
        },
        move |v| {
            let mut c = c5.clone();
            c.dominante = v;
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
        column![label(lang.tr("Sinal dominante")), dominant].spacing(2),
        column![label(lang.tr("Vazão nominal (L/min)")), flow].spacing(2),
    ]
    .spacing(10);

    let mirror = row![
        label(lang.tr("Espelhar")),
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
            text(lang.tr("Válvula configurável")).size(12),
            description,
            body_head,
            cells,
            reversible,
            text(lang.tr("Acionamento")).size(11.5),
            sides,
            extra,
            mirror,
            text(lang.tr(
                "A vazão nominal e a reversibilidade são salvas, mas ainda não afetam a simulação."
            ))
            .size(9.5)
            .color(t.text2),
        ]
        .spacing(8)
        .into(),
    )
}

/// Controlos de um lado: molas, pilotagem e os três tipos de comando.
fn side_editor<'a>(
    lang: crate::i18n::AppLanguage,
    cfg: &ConfigValvula,
    l: LadoId,
    muted: iced::Color,
) -> Element<'a, Message> {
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
        LadoId::Esquerdo => lang.tr("Esquerdo"),
        LadoId::Direito => lang.tr("Direito"),
    })
    .size(11)
    .color(muted)]
    .spacing(4)
    .width(Length::Fill);

    col = col.push(tick(
        lang.tr("Retorno por mola"),
        lado.mola,
        with(&|s| s.mola = true),
        with(&|s| s.mola = false),
    ));
    col = col.push(tick(
        lang.tr("Pilotada"),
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
                lang.tr("Alimentação externa"),
                lado.pilotada_externa,
                with(&|s| s.pilotada_externa = true),
                with(&|s| s.pilotada_externa = false),
            )
        ]);
    }
    col = col.push(tick(
        lang.tr("Mola pneumática"),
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
                lang.tr("Alimentação externa"),
                lado.mola_pneumatica_externa,
                with(&|s| s.mola_pneumatica_externa = true),
                with(&|s| s.mola_pneumatica_externa = false),
            )
        ]);
    }

    let c = cfg.clone();
    let manual = named_pick_list(
        std::iter::once(None).chain(Manual::TODOS.iter().copied().map(Some)),
        lado.manual,
        |value| {
            lang.tr(value.map(Manual::nome).unwrap_or(NENHUM))
                .to_owned()
        },
        move |value| {
            let mut c = c.clone();
            side_mut(&mut c, l).manual = value;
            send(&c)
        },
    )
    .text_size(11.0)
    .width(Length::Fill);
    let c = cfg.clone();
    let mechanical = named_pick_list(
        std::iter::once(None).chain(Mecanico::TODOS.iter().copied().map(Some)),
        lado.mecanico,
        |value| {
            lang.tr(value.map(Mecanico::nome).unwrap_or(NENHUM))
                .to_owned()
        },
        move |value| {
            let mut c = c.clone();
            side_mut(&mut c, l).mecanico = value;
            send(&c)
        },
    )
    .text_size(11.0)
    .width(Length::Fill);
    let c = cfg.clone();
    let electric = named_pick_list(
        std::iter::once(None).chain(Eletro::TODOS.iter().copied().map(Some)),
        lado.eletro,
        |value| {
            lang.tr(value.map(Eletro::nome).unwrap_or(NENHUM))
                .to_owned()
        },
        move |value| {
            let mut c = c.clone();
            side_mut(&mut c, l).eletro = value;
            send(&c)
        },
    )
    .text_size(11.0)
    .width(Length::Fill);
    let lbl = |s: &'static str| text(s).size(10.0).color(muted);
    col.push(column![lbl("Manual"), manual].spacing(1))
        .push(column![lbl(lang.tr("Mecânico")), mechanical].spacing(1))
        .push(column![lbl(lang.tr("Pneumático / elétrico")), electric].spacing(1))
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
