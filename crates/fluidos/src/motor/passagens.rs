//! Por onde passa o ar em cada peça, conforme a posição dela e as pressões de agora.
//!
//! Os caudais são os iniciais das fichas: nominais, de 6 para 5 bar.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use super::{Alivio, Carretel, Dispositivo, MotorFluidos, Porta, Trata};
use crate::contrato::{EstadoCarretel, Valvula};
use crate::rede::{condutancia, Comando, Regra, ATMOSFERA_KPA};

/// Uma válvula direcional de ar.
const VALVULA_LPM: f64 = 60.0;
/// A válvula de um temporizador.
const TEMPORIZADOR_LPM: f64 = 50.0;
pub const ALTERNANCIA_LPM: f64 = 500.0;
pub const DUAS_PRESSOES_LPM: f64 = 550.0;
pub const RETENCAO_LPM: f64 = 136.0;
/// A válvula de um contador.
const CONTADOR_LPM: f64 = 60.0;
/// O jato de um sensor de anel, e o que sai pelo anel livre e pelo anel tapado por um objeto.
const JATO_LPM: f64 = 10.0;
const ANEL_LPM: (f64, f64) = (100.0, 1.0);
/// As vias de um depósito: largas, para o tempo ser o do volume.
const DEPOSITO_LPM: f64 = 5000.0;
/// Um engate rápido de 7 mm.
pub const ENGATE_LPM: f64 = 1000.0;
/// Um dreno aberto, depois de a água sair toda.
const DRENO_LPM: f64 = 100.0;
/// Bomba de vácuo: a pressão absoluta a que chega e o que aspira.
const BOMBA_KPA: f64 = 15.0;
const BOMBA_LPM: f64 = 60.0;
/// Quanto a pressão tem de se afastar do ajuste para uma fonte ou uma bomba darem tudo.
const BOMBA_FAIXA_KPA: f64 = 2.0;
/// Diferença a partir da qual a esfera de uma válvula lógica muda de lado.
const ESFERA_KPA: f64 = 1.0;

/// Que entrada tem mais pressão, para a esfera ou o carretel que as separa.
fn compara(a: f64, b: f64) -> Ordering {
    if (a - b).abs() < ESFERA_KPA {
        Ordering::Equal
    } else {
        a.total_cmp(&b)
    }
}

fn sob_pressao(absoluta: f64) -> bool {
    absoluta >= ATMOSFERA_KPA + ESFERA_KPA
}

/// Uma passagem aberta, entre dois nós. Sem `para`, é a atmosfera.
pub(super) struct Passagem {
    pub id: u32,
    pub de: Option<u32>,
    pub para: Option<u32>,
    pub condutancia: f64,
    pub regra: Regra,
    pub comando: Option<Comando<u32>>,
    /// O que a peça faz ao ar que passa.
    pub trata: Option<Trata>,
}

/// Junta as passagens de uma peça à lista.
pub(super) struct Abre<'a> {
    id: u32,
    lista: &'a mut Vec<Passagem>,
}

impl Abre<'_> {
    pub(super) fn regra(&mut self, de: Option<u32>, para: Option<u32>, nominal: f64, regra: Regra) {
        self.lista.push(Passagem {
            id: self.id,
            de,
            para,
            condutancia: condutancia(nominal),
            regra,
            comando: None,
            trata: None,
        });
    }

    /// Uma passagem livre de que se sabe a condutância, e não o caudal nominal.
    pub(super) fn com_condutancia(&mut self, de: u32, para: Option<u32>, condutancia: f64) {
        self.regra(Some(de), para, 0.0, Regra::Livre);
        if let Some(ultima) = self.lista.last_mut() {
            ultima.condutancia = condutancia;
        }
    }

    pub(super) fn com_regra(&mut self, [de, para]: [u32; 2], condutancia: f64, regra: Regra) {
        self.com_condutancia(de, Some(para), condutancia);
        if let Some(ultima) = self.lista.last_mut() {
            ultima.regra = regra;
        }
    }

    pub(super) fn livre(&mut self, de: u32, para: u32, nominal: f64) {
        self.regra(Some(de), Some(para), nominal, Regra::Livre);
    }

    fn retencao(&mut self, de: u32, para: u32, nominal: f64) {
        let regra = Regra::Retencao { abre_kpa: 0.0 };
        self.regra(Some(de), Some(para), nominal, regra);
    }

    /// Uma passagem que as pressões abrem e fecham.
    fn comandada(&mut self, de: u32, para: Option<u32>, nominal: f64, comando: Comando<u32>) {
        self.regra(Some(de), para, nominal, Regra::Livre);
        self.comanda(comando);
    }

    /// Diz o que abre e fecha a última passagem.
    pub(super) fn comanda(&mut self, comando: Comando<u32>) {
        if let Some(ultima) = self.lista.last_mut() {
            ultima.comando = Some(comando);
        }
    }

    fn valvula(&mut self, valvula: &Valvula, portas: &[Porta], nominal: f64) {
        let no = |nome: &str| portas.iter().find(|p| p.nome == nome).map(|p| p.no);
        for par in valvula.pares_ligados() {
            if let (Some(a), Some(b)) = (no(&par.a), no(&par.b)) {
                self.livre(a, b, nominal);
            }
        }
    }

    /// Uma direcional, com as avarias do carretel.
    fn direcional(
        &mut self,
        valvula: &Valvula,
        portas: &[Porta],
        carretel: Option<&Carretel>,
        nominal: f64,
    ) {
        let no = |nome: &str| portas.iter().find(|p| p.nome == nome).map(|p| p.no);
        let com_pressao = carretel.is_some_and(|c| c.centro_com_pressao);
        if com_pressao && (!valvula.tem_centro() || valvula.estado == EstadoCarretel::Centro) {
            for saida in ["2", "4"] {
                if let (Some(entrada), Some(saida)) = (no("1"), no(saida)) {
                    self.livre(entrada, saida, nominal);
                }
            }
        } else {
            self.valvula(valvula, portas, nominal);
        }
        let fuga = carretel.and_then(|c| c.fuga_lpm).filter(|&lpm| lpm > 0.0);
        if let (Some(lpm), Some(entrada), Some(escape)) = (fuga, no("1"), no("3")) {
            self.livre(entrada, escape, lpm);
        }
    }

    /// Uma válvula lógica com a mesma pressão nas duas entradas: enche ou esvazia a saída pelas
    /// duas, mas o ar nunca passa de uma entrada para a outra.
    fn empate(&mut self, entradas: [u32; 2], saida: u32, cheias: bool, nominal: f64) {
        for entrada in entradas {
            if cheias {
                self.retencao(entrada, saida, nominal);
            } else {
                self.retencao(saida, entrada, nominal);
            }
        }
    }

    /// O ajuste é a pressão absoluta.
    fn reguladora(
        &mut self,
        [entrada, saida]: [u32; 2],
        (ajuste_kpa, faixa_kpa): (f64, f64),
        nominal: f64,
        alivio: Alivio,
    ) {
        let regra = Regra::Reguladora {
            ajuste_kpa,
            faixa_kpa,
        };
        self.regra(Some(entrada), Some(saida), nominal, regra);
        let para = match alivio {
            Alivio::Nenhum => return,
            Alivio::Atmosfera => None,
            Alivio::Via(no) => Some(no),
        };
        let comando = Comando {
            pesos: vec![(saida, 1.0)],
            limiar_kpa: ajuste_kpa,
            faixa_kpa,
        };
        self.comandada(saida, para, nominal, comando);
    }

    /// Uma passagem que faz alguma coisa ao ar. Toda tapada, não é passagem nenhuma.
    fn tratamento(&mut self, de: u32, para: u32, nominal: f64, trata: Trata) {
        if nominal > 0.0 {
            self.livre(de, para, nominal);
            self.trata(trata);
        }
    }

    /// Diz o que a última passagem faz ao ar.
    fn trata(&mut self, trata: Trata) {
        if let Some(ultima) = self.lista.last_mut() {
            ultima.trata = Some(trata);
        }
    }

    /// O bloqueio, o caudal e a pressão: as lógicas, as retenções, as reguladoras e os
    /// estranguladores.
    fn bloqueio(
        &mut self,
        d: &Dispositivo,
        pressao: &dyn Fn(u32) -> f64,
        nominal: &dyn Fn(f64) -> f64,
    ) {
        match d {
            Dispositivo::Alternancia { a, b, saida, .. } => {
                let lpm = nominal(ALTERNANCIA_LPM);
                // A esfera tapa a entrada com menos pressão.
                match compara(pressao(*a), pressao(*b)) {
                    Ordering::Greater => self.livre(*a, *saida, lpm),
                    Ordering::Less => self.livre(*b, *saida, lpm),
                    Ordering::Equal => {
                        let cheias = sob_pressao(pressao(*a));
                        self.empate([*a, *b], *saida, cheias, lpm);
                    }
                }
            }
            Dispositivo::DuasPressoes { a, b, saida, .. } => {
                let lpm = nominal(DUAS_PRESSOES_LPM);
                // O carretel tapa a entrada com mais pressão.
                match compara(pressao(*a), pressao(*b)) {
                    Ordering::Greater => self.livre(*b, *saida, lpm),
                    Ordering::Less => self.livre(*a, *saida, lpm),
                    Ordering::Equal => {
                        let cheias = sob_pressao(pressao(*a));
                        self.empate([*a, *b], *saida, cheias, lpm);
                    }
                }
            }
            Dispositivo::EscapeRapido {
                entrada,
                saida,
                escape,
                nominais_lpm: [alimenta, esvazia],
                ..
            } => {
                let na_entrada = pressao(*entrada);
                if !sob_pressao(na_entrada) || na_entrada < pressao(*saida) - ESFERA_KPA {
                    self.livre(*saida, *escape, *esvazia);
                }
                self.retencao(*entrada, *saida, *alimenta);
            }
            Dispositivo::Retencao {
                entrada,
                saida,
                nominal_lpm,
                assento,
                ..
            } => match assento.comando(*entrada, *saida) {
                Some(comando) => {
                    self.comandada(*entrada, Some(*saida), *nominal_lpm, comando);
                }
                None => self.retencao(*entrada, *saida, *nominal_lpm),
            },
            Dispositivo::Regulador {
                entrada,
                saida,
                ajuste_kpa,
                faixa_kpa,
                nominal_lpm,
                alivio,
                ..
            } => {
                let ajuste = f64::from(*ajuste_kpa) + ATMOSFERA_KPA;
                let regula = (ajuste, *faixa_kpa);
                self.reguladora([*entrada, *saida], regula, *nominal_lpm, *alivio);
            }
            Dispositivo::Compensador {
                a,
                b,
                pilotos: [contra, com],
                abre: abre_se,
                ajuste_kpa,
                faixa_kpa,
                nominal_lpm,
                ..
            } => {
                let sinal = if *abre_se { 1.0 } else { -1.0 };
                let comando = Comando {
                    pesos: vec![(*contra, sinal), (*com, -sinal)],
                    limiar_kpa: sinal * ajuste_kpa,
                    faixa_kpa: *faixa_kpa,
                };
                self.comandada(*a, Some(*b), *nominal_lpm, comando);
            }
            Dispositivo::Estrangulamento {
                a,
                b,
                abertura,
                nominal_lpm,
                ..
            } => {
                let aberto = abertura.clamp(0.0, 100.0) / 100.0;
                if aberto > 0.0 {
                    self.livre(*a, *b, nominal_lpm * aberto);
                }
            }
            Dispositivo::SensorDeAnel {
                alimentacao,
                sinal,
                ocupado,
                ..
            } => {
                self.livre(*alimentacao, *sinal, JATO_LPM);
                let (livre, tapado) = ANEL_LPM;
                let anel = if *ocupado { tapado } else { livre };
                self.regra(Some(*sinal), None, anel, Regra::Livre);
            }
            _ => {}
        }
    }

    /// Mantém um nó a uma pressão absoluta, até ao caudal que consegue.
    fn bomba(&mut self, no: u32, ajuste_kpa: f64, maximo_lpm: f64) {
        let regra = Regra::Bomba {
            ajuste_kpa,
            maximo_lpm,
            faixa_kpa: BOMBA_FAIXA_KPA,
        };
        self.regra(None, Some(no), 0.0, regra);
    }
}

impl MotorFluidos {
    /// As passagens abertas, com as válvulas onde estão, estas pressões absolutas e estes nós com
    /// um tubo ou outra peça.
    pub(super) fn passagens(
        &self,
        pressao: &dyn Fn(u32) -> f64,
        ligados: &BTreeSet<u32>,
    ) -> Vec<Passagem> {
        let mut lista = Vec::new();
        for d in &self.dispositivos {
            let id = d.id();
            let lista = &mut lista;
            let mut abre = Abre { id, lista };
            let nominal = |inicial: f64| self.nominais.get(&id).copied().unwrap_or(inicial);
            match d {
                Dispositivo::Fonte { no, .. } => {
                    let (kpa, lpm) = self.fonte_config(id);
                    abre.bomba(*no, kpa + ATMOSFERA_KPA, lpm);
                }
                Dispositivo::BombaVacuo { no, .. } => abre.bomba(*no, BOMBA_KPA, BOMBA_LPM),
                Dispositivo::Compressor {
                    succao,
                    saida,
                    ajuste_kpa,
                    maximo_lpm,
                    ..
                } => {
                    if self.a_trabalhar.contains(&id) {
                        abre.lista.push(Passagem {
                            id,
                            de: Some(*succao),
                            para: Some(*saida),
                            condutancia: maximo_lpm / ATMOSFERA_KPA,
                            regra: Regra::Compressor {
                                ajuste_kpa: ajuste_kpa + ATMOSFERA_KPA,
                            },
                            comando: None,
                            trata: Some(Trata::Comprime),
                        });
                    }
                }
                Dispositivo::Deposito { vias, interior, .. } => {
                    for via in vias {
                        abre.livre(*via, *interior, DEPOSITO_LPM);
                    }
                }
                Dispositivo::Tratamento {
                    entrada,
                    saida,
                    nominal_lpm,
                    trata,
                    ..
                } => abre.tratamento(*entrada, *saida, *nominal_lpm, *trata),
                Dispositivo::Dreno { copo, fora, .. } => {
                    if self.dreno_aberto(d) && !self.condensado.contains_key(&id) {
                        abre.livre(*copo, *fora, DRENO_LPM);
                    }
                }
                Dispositivo::Distribuidor {
                    entrada,
                    saidas,
                    nominal_lpm,
                    ..
                } => {
                    for saida in saidas.iter().filter(|s| ligados.contains(s)) {
                        abre.livre(*entrada, *saida, *nominal_lpm);
                    }
                }
                Dispositivo::Direcional {
                    valvula,
                    portas,
                    carretel,
                    ..
                } => abre.direcional(valvula, portas, carretel.as_deref(), nominal(VALVULA_LPM)),
                Dispositivo::Proporcional { vias, carretel, .. } => {
                    abre.proporcional(vias, carretel);
                }
                Dispositivo::Temporizador {
                    valvula, portas, ..
                } => abre.valvula(valvula, portas, nominal(TEMPORIZADOR_LPM)),
                Dispositivo::Contador {
                    valvula, portas, ..
                } => abre.valvula(valvula, portas, nominal(CONTADOR_LPM)),
                Dispositivo::Atuador {
                    vias,
                    camaras,
                    atuador,
                    pistao,
                    ..
                } => abre.atuador((atuador, vias), camaras, self.posicao(id, *pistao)),
                Dispositivo::Ejetor {
                    alimentacao,
                    succao,
                    escape,
                    ejecao,
                    ..
                } => abre.ejetor([*alimentacao, *succao, *escape], ejecao, pressao),
                Dispositivo::Ventosa { no, ventosa, .. } => abre.ventosa(*no, ventosa),
                Dispositivo::Economizadora {
                    gerador,
                    ventosa,
                    economia,
                    ..
                } => abre.economizadora(*gerador, *ventosa, economia),
                Dispositivo::Comutada {
                    valvula,
                    portas,
                    nominal_lpm,
                    ..
                } => abre.valvula(valvula, portas, *nominal_lpm),
                Dispositivo::Sequenciador { sequencia, .. } => abre.sequencia(sequencia),
                Dispositivo::Redundante {
                    valvula,
                    portas,
                    nominal_lpm,
                    ..
                } => {
                    let mut valvula = valvula.clone();
                    valvula.estado = match self.todas_atuadas(id) {
                        true => EstadoCarretel::Acionado,
                        false => EstadoCarretel::Repouso,
                    };
                    abre.valvula(&valvula, portas, *nominal_lpm);
                }
                Dispositivo::Escape { .. }
                | Dispositivo::Motor { .. }
                | Dispositivo::Pressostato { .. } => {}
                _ => abre.bloqueio(d, pressao, &nominal),
            }
        }
        lista
    }

    /// O caminho de volta de uma reguladora: só há se a entrada dela escapar para a atmosfera.
    pub(super) fn voltas(&self, escapa: &dyn Fn(u32) -> bool) -> Vec<Passagem> {
        let mut lista = Vec::new();
        for d in &self.dispositivos {
            if let Dispositivo::Regulador {
                id,
                entrada,
                saida,
                nominal_lpm,
                ..
            } = d
            {
                if escapa(*entrada) {
                    let lista = &mut lista;
                    Abre { id: *id, lista }.retencao(*saida, *entrada, *nominal_lpm);
                }
            }
        }
        lista
    }
}
