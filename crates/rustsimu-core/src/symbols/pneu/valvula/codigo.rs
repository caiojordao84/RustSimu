//! O código `VALV:` de uma válvula configurável: escrevê-lo e lê-lo.

use super::{e_configuravel, ConfigValvula, Lado, LadoId, Meio, PREFIXO, VIAS};
use crate::symbols::pneu::valvula::{Eletro, Manual, Mecanico};

impl Lado {
    pub(super) fn codigo(&self) -> String {
        let mut t: Vec<String> = Vec::new();
        if self.mola {
            t.push("MOLA".into());
        }
        if self.pilotada {
            t.push(if self.pilotada_externa { "PILX" } else { "PIL" }.into());
        }
        if self.mola_pneumatica {
            t.push(
                if self.mola_pneumatica_externa {
                    "MPNX"
                } else {
                    "MPN"
                }
                .into(),
            );
        }
        if let Some(m) = self.manual {
            t.push(format!("MAN:{}", m.codigo()));
        }
        if let Some(m) = self.mecanico {
            t.push(format!("MEC:{}", m.codigo()));
        }
        if let Some(e) = self.eletro {
            t.push(format!("EL:{}", e.codigo()));
        }
        if t.is_empty() {
            "-".into()
        } else {
            t.join("+")
        }
    }

    pub(super) fn de_codigo(c: &str) -> Self {
        let mut l = Lado::default();
        for t in c.split('+').map(str::trim) {
            let up = t.to_ascii_uppercase();
            match up.as_str() {
                "MOLA" => l.mola = true,
                "PIL" => l.pilotada = true,
                "PILX" => {
                    l.pilotada = true;
                    l.pilotada_externa = true;
                }
                "MPN" => l.mola_pneumatica = true,
                "MPNX" => {
                    l.mola_pneumatica = true;
                    l.mola_pneumatica_externa = true;
                }
                _ => {
                    if let Some(v) = up.strip_prefix("MAN:") {
                        l.manual = Manual::de_codigo(v);
                    } else if let Some(v) = up.strip_prefix("MEC:") {
                        l.mecanico = Mecanico::de_codigo(v);
                    } else if let Some(v) = up.strip_prefix("EL:") {
                        l.eletro = Eletro::de_codigo(v);
                    }
                }
            }
        }
        l
    }
}

impl ConfigValvula {
    /// Código guardado no `qet_type` da peça.
    ///
    /// `VALV:M=AR;V=5;C=1-4.2-3/1-2.4-5;I=1;R;E=EL:SOL;D=MOLA;DOM=E;Q=360;T=descrição`
    pub fn codigo(&self) -> String {
        let casas: Vec<String> = self
            .casas
            .iter()
            .map(|c| {
                if c.is_empty() {
                    "X".to_string()
                } else {
                    c.iter()
                        .map(|(a, b)| format!("{a}-{b}"))
                        .collect::<Vec<_>>()
                        .join(".")
                }
            })
            .collect();
        let mut s = format!(
            "{PREFIXO}M={};V={};C={};I={}",
            match self.meio {
                Meio::Ar => "AR",
                Meio::Oleo => "OL",
            },
            self.vias,
            casas.join("/"),
            self.inicial
        );
        if self.reversivel {
            s.push_str(";R");
        }
        s.push_str(&format!(
            ";E={};D={}",
            self.esquerdo.codigo(),
            self.direito.codigo()
        ));
        if let Some(d) = self.dominante {
            s.push_str(match d {
                LadoId::Esquerdo => ";DOM=E",
                LadoId::Direito => ";DOM=D",
            });
        }
        s.push_str(&format!(";Q={}", self.caudal_lpm));
        if let Some(t) = self.descricao.as_deref().filter(|t| !t.trim().is_empty()) {
            // A descrição fica no fim: pode ter qualquer carácter, menos mudanças de linha.
            s.push_str(";T=");
            s.push_str(&t.replace(['\n', '\r'], " "));
        }
        s
    }

    /// Lê um código; `None` se não for de uma válvula configurável ou não fizer sentido.
    pub fn de_codigo(codigo: &str) -> Option<Self> {
        if !e_configuravel(codigo) {
            return None;
        }
        let mut corpo = &codigo[PREFIXO.len()..];
        let mut descricao = None;
        if let Some(i) = corpo.to_ascii_uppercase().find(";T=") {
            descricao = Some(corpo[i + 3..].to_string());
            corpo = &corpo[..i];
        }
        let mut c = ConfigValvula {
            descricao,
            reversivel: false,
            dominante: None,
            esquerdo: Lado::default(),
            direito: Lado::default(),
            ..Self::predefinida_5_2()
        };
        for campo in corpo.split(';') {
            let (k, v) = campo.split_once('=').unwrap_or((campo, ""));
            match k.trim().to_ascii_uppercase().as_str() {
                "M" => {
                    c.meio = if v.eq_ignore_ascii_case("OL") {
                        Meio::Oleo
                    } else {
                        Meio::Ar
                    }
                }
                "V" => c.vias = v.trim().parse().ok()?,
                "C" => {
                    c.casas = v
                        .split('/')
                        .map(|casa| {
                            if casa.trim().eq_ignore_ascii_case("X") || casa.trim().is_empty() {
                                return Some(Vec::new());
                            }
                            casa.split('.')
                                .map(|l| {
                                    let (a, b) = l.split_once('-')?;
                                    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
                                })
                                .collect()
                        })
                        .collect::<Option<Vec<_>>>()?
                }
                "I" => c.inicial = v.trim().parse().ok()?,
                "R" => c.reversivel = true,
                "E" => c.esquerdo = Lado::de_codigo(v),
                "D" => c.direito = Lado::de_codigo(v),
                "DOM" => {
                    c.dominante = match v.trim().to_ascii_uppercase().as_str() {
                        "E" => Some(LadoId::Esquerdo),
                        "D" => Some(LadoId::Direito),
                        _ => None,
                    }
                }
                "Q" => c.caudal_lpm = v.trim().parse().unwrap_or(c.caudal_lpm),
                _ => {}
            }
        }
        c.valida().then_some(c)
    }

    /// Vias, número de posições, posição inicial e ligações coerentes.
    pub fn valida(&self) -> bool {
        let n = self.casas.len();
        VIAS.contains(&self.vias)
            && (2..=4).contains(&n)
            && self.inicial < n
            && self.casas.iter().flatten().all(|&(a, b)| {
                a != b && (1..=self.vias).contains(&a) && (1..=self.vias).contains(&b)
            })
    }
}
