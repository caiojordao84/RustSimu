//! As válvulas direcionais que já vêm feitas na biblioteca (`PVW...`, `PSG1`, `HV4...`): cada
//! uma é uma configuração de [`ConfigValvula`] com os bornes onde sempre estiveram. O amplificador
//! (`AAMP`) são duas no mesmo corpo.
//!
//! O desenho e a simulação leem daqui o mesmo: ver [`corpos`].

use std::borrow::Cow;

use fluidos::contrato::{EstadoCarretel, ParVias};

use crate::model::SchematicItem;
use crate::symbols::params::{
    self,
    valves::{CONTROL, MUSHROOM},
};
use crate::symbols::pneu::hidraulica as h;
use crate::symbols::pneu::pecas_valvula::involucro;
use crate::symbols::pneu::symbols::TerminalSimbolo;
use crate::symbols::pneu::valvula::{
    ConfigValvula, Eletro, Lado, LadoId, Manual, Mecanico, Montagem,
};

fn manual(m: Manual) -> Lado {
    Lado {
        manual: Some(m),
        ..Lado::default()
    }
}

fn mecanico(m: Mecanico) -> Lado {
    Lado {
        mecanico: Some(m),
        ..Lado::default()
    }
}

fn eletro(e: Eletro) -> Lado {
    Lado {
        eletro: Some(e),
        ..Lado::default()
    }
}

fn mola() -> Lado {
    Lado {
        mola: true,
        ..Lado::default()
    }
}

/// Bornes em unidades de folha, pela ordem em que os projetos os guardam: um borne novo vai sempre
/// para o fim. As vias ficam onde aqui se diz; os de pilotagem e de contacto calcula-os a válvula.
type Bornes = &'static [(&'static str, i32, i32)];

const TRES: Bornes = &[("2", 0, 0), ("1", 0, 9), ("3", 3, 9)];
const TRES_COM_12: Bornes = &[("2", 0, 0), ("1", 0, 9), ("12", -12, 3), ("3", 3, 9)];
/// O escape não tem borne.
const CINCO: Bornes = &[
    ("4", -3, 0),
    ("2", 3, 0),
    ("5", -3, 9),
    ("1", 0, 9),
    ("3", 3, 9),
];
const CINCO_COM_14: Bornes = &[
    ("4", -3, 0),
    ("2", 3, 0),
    ("5", -3, 9),
    ("1", 0, 9),
    ("3", 3, 9),
    ("14", -15, 0),
];
const CINCO_COM_14_E_12: Bornes = &[
    ("4", -3, 0),
    ("2", 3, 0),
    ("5", -3, 9),
    ("1", 0, 9),
    ("3", 3, 9),
    ("14", -27, 3),
    ("12", 27, 3),
];
/// 5/2 com a âncora na via 4.
const LARGA: Bornes = &[
    ("4", 0, 0),
    ("2", 6, 0),
    ("1", 3, 9),
    ("5", 0, 9),
    ("3", 6, 9),
];
const LARGA_COM_14: Bornes = &[
    ("4", 0, 0),
    ("2", 6, 0),
    ("1", 3, 9),
    ("14", -15, 3),
    ("5", 0, 9),
    ("3", 6, 9),
];
const LARGA_COM_14_E_12: Bornes = &[
    ("4", 0, 0),
    ("2", 6, 0),
    ("1", 3, 9),
    ("14", -15, 3),
    ("12", 21, 3),
    ("5", 0, 9),
    ("3", 6, 9),
];
const OLEO_2: Bornes = &[("A", 0, 0), ("P", 0, 9)];
const OLEO_3: Bornes = &[("A", 0, 0), ("P", 0, 9), ("T", 3, 9)];
const OLEO: Bornes = &[("A", 0, 0), ("B", 3, 0), ("P", 0, 9), ("T", 3, 9)];

/// As direcionais de ar da biblioteca, pela ordem em que ela as mostra.
pub const DIRECIONAIS_DE_AR: &[&str] = &[
    "PVWM1",
    "PVWM2",
    "PVWM3",
    "PVWM4",
    "PVWM5",
    "PVWM7",
    IMAN,
    SELETORA,
    "PVWM8",
    "PVWP1",
    "PVWP2",
    "PVWP3",
    "PVWP4",
    "PVWP5",
    "PVWE1",
    "PVWE2",
    "PVWE4",
    "PVWE3",
    "PVWE5",
    "PVWE5E",
    "PVWE5P",
    TERMINAL,
    AMPLIFICADOR,
];

/// As de óleo.
pub const DIRECIONAIS_DE_OLEO: &[&str] = &[
    "HV22F",
    "HV22A",
    "HV32M",
    h::VALVULA_42_ALAVANCA,
    "HV42MI",
    "HM43F",
    "HM43FI",
    "HM43L",
    "HM43LI",
    "HM43C",
    "HM43CI",
    h::VALVULA_42_SOLENOIDE,
    "HV42EI",
    h::VALVULA_43_FECHADO,
    "HV43FI",
    "HV43L",
    "HV43LI",
    h::VALVULA_43_CIRCULACAO,
    "HV43CI",
];

/// Sensor de proximidade: a 3/2 comuta com o íman do êmbolo.
pub const IMAN: &str = "PSGM";
/// 3/2 que fica onde a deixam.
pub const SELETORA: &str = "PVWM9";
/// O desenho da mesma válvula com um cogumelo em vez da alavanca. Não é uma peça à parte.
const SELETORA_COGUMELO: &str = "PVWM9C";
/// 5/2 de terminal, com a pilotagem alimentada pela via 14.
pub const TERMINAL: &str = "PVWEI";
/// Duas 3/2 comandadas por um sinal fraco.
pub const AMPLIFICADOR: &str = "AAMP";

fn configuracao(classe: &str) -> Option<(ConfigValvula, Bornes)> {
    use ConfigValvula as C;
    let com = |base: C, esquerdo: Lado, direito: Lado| C {
        esquerdo,
        direito,
        ..base
    };
    // 3/2 aberta em repouso.
    let aberta = || C {
        casas: vec![vec![(2, 3)], vec![(1, 2)]],
        ..C::predefinida_3_2()
    };
    let centro = |base: C, ligacoes: &[(u8, u8)]| {
        let mut c = base;
        c.casas[1] = ligacoes.to_vec();
        c
    };
    // Servopilotado e com comando manual: é o ar da via 1 que empurra o carretel.
    let sol = || Lado {
        pilotada: true,
        manual: Some(Manual::Geral),
        ..eletro(Eletro::Solenoide)
    };
    let pil = || eletro(Eletro::Piloto);
    let com_mola = |lado: Lado| Lado { mola: true, ..lado };
    let rolete = || mecanico(Mecanico::Rolete);
    let (c32, c52, c42, c53) = (
        C::predefinida_3_2,
        C::predefinida_5_2,
        C::predefinida_4_2,
        C::predefinida_5_3,
    );
    let solenoides = |base: C| com(base, com_mola(sol()), com_mola(sol()));
    // No óleo a bobina empurra o carretel, e pode-se empurrar à mão.
    let bobina = || Lado {
        manual: Some(Manual::Geral),
        ..eletro(Eletro::Solenoide)
    };
    let de_oleo = |vias: u8| c42().with_ways(vias);
    // As casas das pontas trocadas.
    let trocada = |mut c: C| {
        c.casas.reverse();
        c
    };
    Some(match classe {
        "PVWM1" | "02390" | "3_2m_nc__man_-_spring" => {
            (com(c32(), manual(Manual::Botao), mola()), TRES)
        }
        "PVWM2" => (com(aberta(), manual(Manual::Botao), mola()), TRES),
        "PVWM3" | "PSG1" => (com(c32(), rolete(), mola()), TRES_COM_12),
        "PVWM4" => (com(aberta(), rolete(), mola()), TRES_COM_12),
        "PVWM5" => (
            com(c32(), mecanico(Mecanico::RoleteEscamoteavel), mola()),
            TRES_COM_12,
        ),
        "PVWM7" => (
            com(c32(), mecanico(Mecanico::Apalpador), mola()),
            TRES_COM_12,
        ),
        IMAN => (com(c32(), mecanico(Mecanico::Iman), mola()), TRES),
        SELETORA => (
            com(c32(), manual(Manual::AlavancaRetencao), Lado::default()),
            TRES,
        ),
        SELETORA_COGUMELO => (com(c32(), manual(Manual::Cogumelo), Lado::default()), TRES),
        "PVWM8" => (
            com(c52(), manual(Manual::AlavancaRetencao), Lado::default()),
            CINCO,
        ),
        "PVWP1" => (com(c32(), pil(), mola()), TRES_COM_12),
        "PVWP2" => (com(aberta(), pil(), mola()), TRES_COM_12),
        "PVWP3" => (com(c52(), pil(), mola()), LARGA_COM_14),
        "PVWP4" => (com(c52(), pil(), pil()), LARGA_COM_14_E_12),
        "PVWP5" => (
            com(c53(), com_mola(pil()), com_mola(pil())),
            CINCO_COM_14_E_12,
        ),
        "PVWE1" => (com(c32(), sol(), mola()), TRES),
        "PVWE2" => (com(aberta(), sol(), mola()), TRES),
        "PVWE3" => (com(c52(), sol(), sol()), LARGA),
        "PVWE4" => (com(c52(), sol(), mola()), CINCO),
        TERMINAL => {
            let externa = Lado {
                pilotada_externa: true,
                ..sol()
            };
            (com(c52(), externa, mola()), CINCO_COM_14)
        }
        crate::symbols::pneu::ar::VALVULA_53_FECHADO => (solenoides(c53()), CINCO),
        crate::symbols::pneu::ar::VALVULA_53_ESCAPE => {
            (solenoides(centro(c53(), &[(2, 3), (4, 5)])), CINCO)
        }
        crate::symbols::pneu::ar::VALVULA_53_PRESSAO => {
            (solenoides(centro(c53(), &[(1, 2), (1, 4)])), CINCO)
        }
        h::VALVULA_42_SOLENOIDE => (com(c42(), bobina(), mola()), OLEO),
        "HV42EI" => (com(trocada(c42()), bobina(), mola()), OLEO),
        h::VALVULA_42_ALAVANCA => (com(c42(), manual(Manual::Alavanca), mola()), OLEO),
        "HV42MI" => (com(trocada(c42()), manual(Manual::Alavanca), mola()), OLEO),
        "HV22F" => (
            com(de_oleo(2), mecanico(Mecanico::Apalpador), mola()),
            OLEO_2,
        ),
        "HV22A" => (
            com(trocada(de_oleo(2)), mecanico(Mecanico::Apalpador), mola()),
            OLEO_2,
        ),
        "HV32M" => (com(de_oleo(3), manual(Manual::Alavanca), mola()), OLEO_3),
        _ => {
            let (a_mao, resto) = match (classe.strip_prefix("HV43"), classe.strip_prefix("HM43")) {
                (Some(resto), _) => (false, resto),
                (_, Some(resto)) => (true, resto),
                _ => return None,
            };
            let meio: &[(u8, u8)] = match resto.trim_end_matches('I') {
                "F" => &[],
                "L" => &[(2, 3), (4, 3)],
                "C" => &[(1, 3)],
                _ => return None,
            };
            let mut c = centro(C::predefinida_4_3(), meio);
            if resto.ends_with('I') {
                c = trocada(c);
            }
            let c = if a_mao {
                com(c, manual(Manual::AlavancaRetencao), Lado::default())
            } else {
                com(c, com_mola(bobina()), com_mola(bobina()))
            };
            (c, OLEO)
        }
    })
}

/// Uma válvula de uma peça: a configuração e os nomes que os bornes dela têm.
#[derive(Debug, Clone)]
pub struct Corpo {
    pub cfg: ConfigValvula,
    /// O que se junta ao número de cada via (`.1`).
    sufixo: &'static str,
    /// O nome das vias de pilotagem da esquerda e da direita, quando não é o da configuração. O
    /// `12` do rolete é o ponto onde a haste lhe toca.
    comandos: [Option<&'static str>; 2],
    alimentacao: Option<&'static str>,
}

impl Corpo {
    pub fn via(&self, numero: u8) -> String {
        format!("{}{}", self.cfg.nome_via(numero), self.sufixo)
    }

    /// Se a via com este nome é um escape, que pode ficar sem tubo.
    pub fn escape(&self, via: &str) -> bool {
        (1..=self.cfg.vias).any(|n| self.cfg.escape(n) && self.via(n) == via)
    }

    /// As vias abertas em cada posição, com os nomes dos bornes.
    pub fn tabela(&self) -> Vec<(EstadoCarretel, Vec<ParVias>)> {
        let par = |&(a, b): &(u8, u8)| ParVias::novo(self.via(a), self.via(b));
        let casas = self.cfg.casas.iter().enumerate();
        casas
            .map(|(i, casa)| {
                let ligadas = casa.iter().map(par).collect();
                (self.cfg.estado_da_posicao(i), ligadas)
            })
            .collect()
    }

    /// A via de pilotagem de um lado.
    pub fn piloto(&self, lado: LadoId) -> String {
        self.comandos[usize::from(lado == LadoId::Direito)]
            .map_or_else(|| self.cfg.via_piloto(lado), str::to_string)
    }

    /// A via que alimenta a servopilotagem de um lado: a 1, ou a que vem de fora.
    pub fn alimentacao(&self, lado: LadoId) -> String {
        if self.cfg.lado(lado).pilotada_externa {
            let nome = self.alimentacao;
            nome.unwrap_or(self.cfg.via_alimentacao(lado)).to_string()
        } else {
            self.via(1)
        }
    }

    pub fn mola_pneumatica(&self, lado: LadoId) -> String {
        if self.cfg.lado(lado).mola_pneumatica_externa {
            self.cfg.via_mola_pneumatica(lado).to_string()
        } else {
            self.via(1)
        }
    }

    fn montagem(&self) -> Montagem {
        Montagem {
            comandos: self.comandos,
            alimentacao: self.alimentacao,
            sufixo: self.sufixo,
            ..Montagem::default()
        }
    }
}

/// As duas válvulas do amplificador: a da direita é a da esquerda vista ao espelho.
fn amplificador() -> [Corpo; 2] {
    let amplia = || Lado {
        pilotada: true,
        ..eletro(Eletro::Piloto)
    };
    let c = ConfigValvula::predefinida_3_2;
    let esquerda = ConfigValvula {
        esquerdo: amplia(),
        direito: mola(),
        ..c()
    };
    let direita = ConfigValvula {
        casas: vec![vec![(2, 3)], vec![(1, 2)]],
        inicial: 0,
        esquerdo: mola(),
        direito: amplia(),
        ..c()
    };
    [
        Corpo {
            cfg: esquerda,
            sufixo: ".1",
            comandos: [Some("12.1"), None],
            alimentacao: None,
        },
        Corpo {
            cfg: direita,
            sufixo: ".2",
            comandos: [None, Some("12.2")],
            alimentacao: None,
        },
    ]
}

/// As válvulas direcionais de uma peça, com o nome de cada via. Vazio se não for uma.
pub fn corpos(classe: &str) -> Vec<Corpo> {
    if classe == AMPLIFICADOR {
        return amplificador().to_vec();
    }
    let feita = ConfigValvula::de_codigo(classe).map(|cfg| Corpo {
        cfg,
        sufixo: "",
        comandos: [None, None],
        alimentacao: None,
    });
    let fixa = || {
        let (cfg, bornes) = configuracao(classe)?;
        Some(Corpo {
            cfg,
            sufixo: "",
            comandos: comandos(bornes),
            alimentacao: (classe == TERMINAL).then_some("14"),
        })
    };
    feita.or_else(fixa).into_iter().collect()
}

/// Os nomes dos bornes de comando da esquerda e da direita: os que têm dois algarismos.
fn comandos(bornes: Bornes) -> [Option<&'static str>; 2] {
    let mut v = [None, None];
    for b in bornes.iter().filter(|b| b.0.len() == 2) {
        v[usize::from(b.1 > 0)] = Some(b.0);
    }
    v
}

/// Coluna da via mais à esquerda de uma válvula da biblioteca, em unidades de folha.
pub fn primeira_via(classe: &str) -> Option<i32> {
    if classe == AMPLIFICADOR {
        return Some(0);
    }
    let (_, bornes) = configuracao(classe)?;
    let vias = bornes.iter().filter(|b| b.0.len() == 1);
    vias.map(|b| b.1).min()
}

/// O desenho que uma peça da folha usa em vez do da classe dela, conforme os ajustes.
pub fn desenho_da_peca<'a>(item: &SchematicItem, classe: &'a str) -> Cow<'a, str> {
    if classe == SELETORA && params::choice(item, CONTROL) == Some(MUSHROOM) {
        return Cow::Borrowed(SELETORA_COGUMELO);
    }
    match super::regua::desenho_da_folha(item, classe) {
        Cow::Owned(regua) => Cow::Owned(regua),
        Cow::Borrowed(_) => super::cilindro::desenho(item, classe),
    }
}

/// Quantos passos tem o curso de cada carretel do amplificador na permilagem desenhada.
const PASSOS_DO_CANAL: u64 = 30;
/// O menor movimento que se vê num canal.
pub const PERMIL_DE_UM_PASSO: u64 = 1000 / PASSOS_DO_CANAL + 1;
/// A distância entre os dois canais, em px.
const CANAL: f64 = 192.0;

/// Junta a posição dos dois canais do amplificador (de 0 a 1000) na permilagem de um só desenho.
pub fn permil_dos_canais(canais: [u64; 2]) -> u64 {
    let [a, b] = canais.map(|p| p.min(1000) * PASSOS_DO_CANAL / 1000);
    a * (PASSOS_DO_CANAL + 1) + b
}

/// O inverso de [`permil_dos_canais`]. Em 1000 estão os dois acionados.
pub fn canais_do_permil(permil: u64) -> [u64; 2] {
    match permil {
        1000.. => [1000; 2],
        n => [n / (PASSOS_DO_CANAL + 1), n % (PASSOS_DO_CANAL + 1)]
            .map(|passos| (passos * 1000).div_ceil(PASSOS_DO_CANAL).min(1000)),
    }
}

fn svg_amplificador(pos: f64) -> (String, Vec<TerminalSimbolo>) {
    let canais = canais_do_permil((pos * 1000.0).round() as u64).map(|p| p as f64 / 1000.0);
    let mut d = h::Desenho::fino();
    involucro(&mut d, -108.0, 6.0, 432.0, 60.0);
    let [esquerda, direita] = amplificador();
    esquerda
        .cfg
        .desenha_em(&mut d, 1.0 - canais[0], &esquerda.montagem());
    let ao_lado = Montagem {
        dx: CANAL,
        ..direita.montagem()
    };
    direita.cfg.desenha_em(&mut d, canais[1], &ao_lado);
    d.fecha()
}

/// SVG e bornes de uma válvula da biblioteca.
///
/// Nas de duas posições, `pos` vai de `0` (repouso) a `1` (acionada). Nas de três, `0` a `0,5`
/// leva do centro ao lado `a`, e `0,5` a `1` do centro ao lado `b`.
pub fn svg_valvula_fixa(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let pos = pos.clamp(0.0, 1.0);
    if classe == AMPLIFICADOR {
        return Some(svg_amplificador(pos));
    }
    let (c, bornes) = configuracao(classe)?;
    let casa = match (c.casas.len(), pos <= 0.5) {
        (3, true) => 1.0 - 2.0 * pos,
        (3, false) => 1.0 + 2.0 * (pos - 0.5),
        _ => 1.0 - pos,
    };
    let montagem = Montagem {
        dx: f64::from(bornes[0].1) * 8.0,
        // As válvulas de rolete do FluidSIM têm um borne no ponto de contacto.
        contacto: c.esquerdo.mecanico.is_some() && comandos(bornes)[0].is_some(),
        comandos: comandos(bornes),
        alimentacao: (classe == TERMINAL).then_some("14"),
        sufixo: "",
        // Os campos de ligação elétrica destas chamam-se "a" e "b".
        letras: c.solenoides().len() == 2,
        bornes: Some(bornes),
    };
    Some(c.desenha(casa, &montagem))
}

#[cfg(test)]
mod tests;
