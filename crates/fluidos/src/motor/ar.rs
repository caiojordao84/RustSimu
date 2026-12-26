//! Até onde chega o ar: pressão, escape, vácuo e a lógica das válvulas que dependem dela.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::{Dispositivo, MotorFluidos, PRESSAO_PADRAO_KPA};
use crate::contrato::NoFluido;

impl MotorFluidos {
    pub(super) fn propaga_ar(&mut self) {
        for no in self.nos.values_mut() {
            *no = NoFluido::SemPressao;
        }
        self.nos_pressao_kpa.clear();

        // 1) Injeções diretas.
        let mut fontes = Vec::new();
        let mut fontes_kpa = Vec::new();
        let mut escapes = Vec::new();
        let mut vacuo = Vec::new();
        let mut ejetores = Vec::new();
        let mut atmosfera = BTreeSet::new();
        for d in &self.dispositivos {
            match d {
                Dispositivo::BombaVacuo { no, .. } => {
                    escapes.push(*no);
                    vacuo.push(*no);
                }
                Dispositivo::Ejetor {
                    alimentacao,
                    succao,
                    escape,
                    ..
                } => {
                    // As duas vias descarregam por 3. Assim o bocal não retém pressão ao
                    // cortar o ar, e a pressão de 1 nunca se propaga para a sucção.
                    escapes.extend([*alimentacao, *succao, *escape]);
                    atmosfera.extend([*alimentacao, *escape]);
                    ejetores.push((*alimentacao, *succao, *escape));
                }
                Dispositivo::Escape { no, .. } => {
                    escapes.push(*no);
                    atmosfera.insert(*no);
                }
                Dispositivo::Fonte { id, no } => {
                    let (p_kpa, _) = self.fonte_config(*id);
                    if p_kpa > 0 {
                        fontes.push(*no);
                        fontes_kpa.push((*no, p_kpa));
                    }
                }
                _ => {}
            }
        }
        for &(n, p_kpa) in &fontes_kpa {
            self.garante_no(n);
            self.nos.insert(n, NoFluido::Suprimento);
            let cur = self.nos_pressao_kpa.entry(n).or_insert(0);
            *cur = (*cur).max(p_kpa);
        }
        for n in &escapes {
            self.garante_no(*n);
            // Escape só se ainda não for fonte no mesmo nó.
            if self.no(*n) != NoFluido::Suprimento {
                self.nos.insert(*n, NoFluido::Escape);
            }
        }

        // 2) Grafo: arestas pelas vias abertas das direcionais e fins de curso.
        let mut adj: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        let liga = |a: u32, b: u32, adj: &mut BTreeMap<u32, BTreeSet<u32>>| {
            adj.entry(a).or_default().insert(b);
            adj.entry(b).or_default().insert(a);
        };

        for &(na, nb) in &self.tubos {
            liga(na, nb, &mut adj);
        }

        for d in &self.dispositivos {
            let (valvula, portas) = match d {
                Dispositivo::Direcional {
                    valvula, portas, ..
                }
                | Dispositivo::FimDeCurso {
                    valvula, portas, ..
                } => (valvula, portas),
                _ => continue,
            };
            let mapa: BTreeMap<&str, u32> =
                portas.iter().map(|p| (p.nome.as_str(), p.no)).collect();
            for par in valvula.pares_ligados() {
                if let (Some(&na), Some(&nb)) = (mapa.get(par.a.as_str()), mapa.get(par.b.as_str()))
                {
                    liga(na, nb, &mut adj);
                }
            }
        }

        // Temporizadores usam a mesma tabela 3/2 via `valvula`.
        for d in &self.dispositivos {
            if let Dispositivo::Temporizador {
                valvula, portas, ..
            } = d
            {
                let mapa: BTreeMap<&str, u32> =
                    portas.iter().map(|p| (p.nome.as_str(), p.no)).collect();
                for par in valvula.pares_ligados() {
                    if let (Some(&na), Some(&nb)) =
                        (mapa.get(par.a.as_str()), mapa.get(par.b.as_str()))
                    {
                        liga(na, nb, &mut adj);
                    }
                }
            }
        }

        for d in &self.dispositivos {
            if let Dispositivo::Estrangulamento { a, b, .. } = d {
                liga(*a, *b, &mut adj);
            }
        }

        // 3) Propagação BFS de suprimento e escape pelo grafo.
        self.propaga_rotulo(NoFluido::Suprimento, &fontes, &adj);
        self.propaga_pressao_kpa(&fontes_kpa, &adj);
        // Escape não sobrescreve suprimento.
        self.propaga_rotulo_fraco(NoFluido::Escape, &escapes, &adj);
        self.propaga_logica(&adj);
        if self.retem_pressao(&adj) {
            self.propaga_logica(&adj);
        }

        for n in &self.nos_misturados {
            self.nos.insert(*n, NoFluido::SemPressao);
            self.nos_pressao_kpa.remove(n);
        }
        // A alimentação pode chegar por uma retenção ou válvula lógica. Sem jato, a
        // sucção comunica com a atmosfera e desfaz o vácuo no troço.
        for (alimentacao, succao, escape) in ejetores {
            if self.no(alimentacao) == NoFluido::Suprimento && self.no(escape) == NoFluido::Escape {
                vacuo.push(succao);
            } else {
                atmosfera.insert(succao);
            }
        }
        self.marca_vacuo(&vacuo, &atmosfera, &adj);

        let do_ar: BTreeMap<u32, u32> = self
            .nos
            .iter()
            .filter(|(n, e)| **e == NoFluido::Suprimento && !self.nos_oleo.contains(n))
            .map(|(n, _)| (*n, self.pressao_kpa(*n)))
            .collect();
        self.retida.retain(|n, _| self.nos_oleo.contains(n));
        self.retida.extend(do_ar);
    }

    /// Troços em vácuo: o que a sucção alcança sem passar por uma fonte, desde que
    /// esse troço não tenha também uma saída para a atmosfera.
    fn marca_vacuo(
        &mut self,
        bombas: &[u32],
        atmosfera: &BTreeSet<u32>,
        adj: &BTreeMap<u32, BTreeSet<u32>>,
    ) {
        self.nos_vacuo.clear();
        for &bomba in bombas {
            if self.no(bomba) == NoFluido::Suprimento {
                continue;
            }
            let mut fila = VecDeque::from([bomba]);
            let mut troco = BTreeSet::from([bomba]);
            while let Some(n) = fila.pop_front() {
                for &v in adj.get(&n).into_iter().flatten() {
                    if self.no(v) != NoFluido::Suprimento && troco.insert(v) {
                        fila.push_back(v);
                    }
                }
            }
            if troco.is_disjoint(atmosfera) {
                self.nos_vacuo.extend(troco);
            }
        }
    }

    /// Motores, retenções e lógica `PVS1`/`PVS3`: itera até estabilizar (cadeias curtas).
    fn propaga_logica(&mut self, adj: &BTreeMap<u32, BTreeSet<u32>>) {
        for _ in 0..8 {
            let snapshot = self.nos.clone();
            let snap_kpa = self.nos_pressao_kpa.clone();
            let mut updates: Vec<(u32, NoFluido, u32)> = Vec::new();
            for d in &self.dispositivos {
                match d {
                    Dispositivo::MotorPneumatico { a, b, .. } => {
                        // O ar pode atravessar o motor, mas uma descarga ligada
                        // ao escape não pode receber a pressão da alimentação.
                        for (de, para) in [(*a, *b), (*b, *a)] {
                            let estado = self.no(de);
                            if estado != NoFluido::SemPressao
                                && self.no(para) == NoFluido::SemPressao
                            {
                                updates.push((para, estado, self.pressao_kpa(de)));
                            }
                        }
                    }
                    Dispositivo::Retencao { entrada, saida, .. } => {
                        let ve = snapshot
                            .get(entrada)
                            .copied()
                            .unwrap_or(NoFluido::SemPressao);
                        let pk = snap_kpa.get(entrada).copied().unwrap_or(PRESSAO_PADRAO_KPA);
                        // Unidirecional: só propaga suprimento para a frente.
                        // Sem pressão na entrada fica fechada, sem mexer no que houver à saída.
                        if ve == NoFluido::Suprimento {
                            updates.push((*saida, NoFluido::Suprimento, pk));
                        } else if ve == NoFluido::SemPressao
                            && snapshot.get(saida) == Some(&NoFluido::Escape)
                        {
                            updates.push((*entrada, NoFluido::Escape, 0));
                        }
                    }
                    Dispositivo::Alternancia { a, b, saida, .. } => {
                        let va = snapshot.get(a).copied().unwrap_or(NoFluido::SemPressao);
                        let vb = snapshot.get(b).copied().unwrap_or(NoFluido::SemPressao);
                        let pa = if va == NoFluido::Suprimento {
                            snap_kpa.get(a).copied().unwrap_or(PRESSAO_PADRAO_KPA)
                        } else {
                            0
                        };
                        let pb = if vb == NoFluido::Suprimento {
                            snap_kpa.get(b).copied().unwrap_or(PRESSAO_PADRAO_KPA)
                        } else {
                            0
                        };
                        let (out, out_kpa) =
                            if va == NoFluido::Suprimento || vb == NoFluido::Suprimento {
                                (NoFluido::Suprimento, pa.max(pb))
                            } else if va == NoFluido::Escape || vb == NoFluido::Escape {
                                (NoFluido::Escape, 0)
                            } else {
                                (NoFluido::SemPressao, 0)
                            };
                        updates.push((*saida, out, out_kpa));
                    }
                    Dispositivo::DuasPressoes { a, b, saida, .. } => {
                        let va = snapshot.get(a).copied().unwrap_or(NoFluido::SemPressao);
                        let vb = snapshot.get(b).copied().unwrap_or(NoFluido::SemPressao);
                        let pa = snap_kpa.get(a).copied().unwrap_or(PRESSAO_PADRAO_KPA);
                        let pb = snap_kpa.get(b).copied().unwrap_or(PRESSAO_PADRAO_KPA);
                        let (out, out_kpa) =
                            if va == NoFluido::Suprimento && vb == NoFluido::Suprimento {
                                (NoFluido::Suprimento, pa.min(pb))
                            } else if va == NoFluido::Escape && vb == NoFluido::Escape {
                                (NoFluido::Escape, 0)
                            } else {
                                // AND incompleto ou ambas vazias → sem pressão na saída.
                                (NoFluido::SemPressao, 0)
                            };
                        updates.push((*saida, out, out_kpa));
                    }
                    _ => {}
                }
            }
            let mut mudou = false;
            for (saida, out, out_kpa) in updates {
                self.garante_no(saida);
                if self.no(saida) != out {
                    self.nos.insert(saida, out);
                    mudou = true;
                }
                if out == NoFluido::Suprimento && out_kpa > 0 {
                    let cur = self.nos_pressao_kpa.entry(saida).or_insert(0);
                    if *cur != (*cur).max(out_kpa) {
                        *cur = (*cur).max(out_kpa);
                        mudou = true;
                    }
                }
            }
            if !mudou {
                break;
            }
            // Repropaga pelos tubos após lógica (saída pode alimentar outra válvula).
            let seeds_s: Vec<u32> = self
                .nos
                .iter()
                .filter(|(_, e)| **e == NoFluido::Suprimento)
                .map(|(k, _)| *k)
                .collect();
            let seeds_kpa: Vec<(u32, u32)> = seeds_s
                .iter()
                .map(|&k| {
                    let pk = self
                        .nos_pressao_kpa
                        .get(&k)
                        .copied()
                        .unwrap_or(PRESSAO_PADRAO_KPA);
                    (k, pk)
                })
                .collect();
            let seeds_e: Vec<u32> = self
                .nos
                .iter()
                .filter(|(_, e)| **e == NoFluido::Escape)
                .map(|(k, _)| *k)
                .collect();
            self.propaga_rotulo(NoFluido::Suprimento, &seeds_s, adj);
            self.propaga_pressao_kpa(&seeds_kpa, adj);
            self.propaga_rotulo_fraco(NoFluido::Escape, &seeds_e, adj);
        }
    }

    /// Um troço sem fonte nem escape conserva a pressão que tinha. Devolve `true` se houver algum.
    ///
    /// A saída das válvulas de duas pressões fica de fora: esvazia-se pela própria válvula.
    fn retem_pressao(&mut self, adj: &BTreeMap<u32, BTreeSet<u32>>) -> bool {
        if self.retida.is_empty() {
            return false;
        }
        let saidas_logicas: BTreeSet<u32> = self
            .dispositivos
            .iter()
            .filter_map(|d| match d {
                Dispositivo::DuasPressoes { saida, .. }
                | Dispositivo::Alternancia { saida, .. } => Some(*saida),
                _ => None,
            })
            .collect();
        let ligados = self.nos_ligados();
        let mut vistos: BTreeSet<u32> = BTreeSet::new();
        let mut reteve = false;
        for &inicio in self.retida.keys() {
            if self.nos_oleo.contains(&inicio)
                || self.nos.get(&inicio) != Some(&NoFluido::SemPressao)
                || !vistos.insert(inicio)
            {
                continue;
            }
            let mut troco = vec![inicio];
            let mut k = 0;
            while k < troco.len() {
                for &v in adj.get(&troco[k]).into_iter().flatten() {
                    if vistos.insert(v) {
                        troco.push(v);
                    }
                }
                k += 1;
            }
            // Um borne solto está aberto à atmosfera.
            let solto = troco.len() == 1 && !ligados.contains(&inicio);
            if solto || troco.iter().any(|n| saidas_logicas.contains(n)) {
                continue;
            }
            let kpa = troco.iter().filter_map(|n| self.retida.get(n)).max();
            let kpa = kpa.copied().unwrap_or(0);
            if kpa > 0 {
                for n in troco {
                    self.nos.insert(n, NoFluido::Suprimento);
                    self.nos_pressao_kpa.insert(n, kpa);
                }
                reteve = true;
            }
        }
        reteve
    }

    fn propaga_pressao_kpa(&mut self, sementes: &[(u32, u32)], adj: &BTreeMap<u32, BTreeSet<u32>>) {
        let mut fila: VecDeque<(u32, u32)> = sementes.iter().copied().collect();
        while let Some((n, pk)) = fila.pop_front() {
            let cur = self.nos_pressao_kpa.entry(n).or_insert(0);
            if pk > *cur {
                *cur = pk;
            }
            let p_atual = *cur;
            if let Some(viz) = adj.get(&n) {
                for &v in viz {
                    let vp = self.nos_pressao_kpa.get(&v).copied().unwrap_or(0);
                    if p_atual > vp {
                        self.nos_pressao_kpa.insert(v, p_atual);
                        fila.push_back((v, p_atual));
                    }
                }
            }
        }
    }

    fn propaga_rotulo(
        &mut self,
        rotulo: NoFluido,
        sementes: &[u32],
        adj: &BTreeMap<u32, BTreeSet<u32>>,
    ) {
        let mut fila: VecDeque<u32> = sementes.iter().copied().collect();
        let mut visto: BTreeSet<u32> = sementes.iter().copied().collect();
        while let Some(n) = fila.pop_front() {
            self.garante_no(n);
            self.nos.insert(n, rotulo);
            if let Some(viz) = adj.get(&n) {
                for &v in viz {
                    if visto.insert(v) {
                        fila.push_back(v);
                    }
                }
            }
        }
    }

    /// Como [`Self::propaga_rotulo`], mas não sobrescreve [`NoFluido::Suprimento`].
    fn propaga_rotulo_fraco(
        &mut self,
        rotulo: NoFluido,
        sementes: &[u32],
        adj: &BTreeMap<u32, BTreeSet<u32>>,
    ) {
        let mut fila: VecDeque<u32> = sementes.iter().copied().collect();
        let mut visto: BTreeSet<u32> = sementes.iter().copied().collect();
        while let Some(n) = fila.pop_front() {
            self.garante_no(n);
            if self.no(n) != NoFluido::Suprimento {
                self.nos.insert(n, rotulo);
            }
            if let Some(viz) = adj.get(&n) {
                for &v in viz {
                    if visto.insert(v) {
                        fila.push_back(v);
                    }
                }
            }
        }
    }
}
