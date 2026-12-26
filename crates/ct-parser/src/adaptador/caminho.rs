//! O caminho de um tubo ou de um cabo: das linhas do ficheiro aos troços direitos da folha.

use super::grelha::Grelha;
use crate::Objeto;

pub(super) type Segmento = ((i32, i32), (i32, i32));

/// Largura com que o ficheiro desenha um tubo, em unidades do FluidSIM.
const ESPESSURA: f64 = 10240.0;
const EPS: f64 = 50.0;

/// Um troço direito: o eixo e a caixa de onde saiu, em unidades do FluidSIM.
#[derive(Clone, Copy)]
struct Troco {
    horizontal: bool,
    /// As duas pontas do eixo, da menor para a maior.
    de: f64,
    ate: f64,
    /// Onde está o eixo na outra direção: o y de um troço horizontal, o x de um vertical.
    eixo: f64,
    /// A caixa: `x0, y0, x1, y1`.
    caixa: [f64; 4],
}

impl Troco {
    /// Lê uma linha do ficheiro, os cantos opostos de uma caixa vista a partir do `centro` da
    /// ligação. Os blocos quadrados são junções: só contam se não houver mais nada.
    fn le(linha: &[i64; 4], centro: (f64, f64), ha_compridos: bool) -> Option<Self> {
        let (px1, py1) = (centro.0 + linha[0] as f64, centro.1 + linha[1] as f64);
        let (px2, py2) = (centro.0 + linha[2] as f64, centro.1 + linha[3] as f64);
        let [x0, y0, x1, y1] = [px1.min(px2), py1.min(py2), px1.max(px2), py1.max(py2)];
        let (w, h) = (x1 - x0, y1 - y0);
        if w < 1.0 && h < 1.0 {
            return None;
        }
        if ha_compridos && (w - h).abs() < EPS && w <= ESPESSURA + EPS {
            return None;
        }
        let comprido = |c: f64, l: f64| {
            c > ESPESSURA + EPS || ((l - ESPESSURA).abs() < EPS && c < ESPESSURA - EPS)
        };
        let horizontal = comprido(w, h) || (!comprido(h, w) && h <= w);
        let (de, ate, eixo) = if horizontal {
            (x0, x1, (y0 + y1) / 2.0)
        } else {
            (y0, y1, (x0 + x1) / 2.0)
        };
        Some(Self {
            horizontal,
            de,
            ate,
            eixo,
            caixa: [x0, y0, x1, y1],
        })
    }

    /// As caixas tocam-se, com uma unidade de folga.
    fn toca(&self, outro: &Self) -> bool {
        let ([ax0, ay0, ax1, ay1], [bx0, by0, bx1, by1]) = (self.caixa, outro.caixa);
        ax0 <= bx1 + 1.0 && ax1 >= bx0 - 1.0 && ay0 <= by1 + 1.0 && ay1 >= by0 - 1.0
    }

    /// Leva a ponta mais próxima até ao canto: encurta-a se passar dele por menos de uma
    /// espessura, e estica-a se não lhe chegar.
    fn ate_ao_canto(&mut self, canto: f64) {
        if self.de < canto && canto - self.de <= ESPESSURA + EPS {
            self.de = canto;
        } else {
            self.de = self.de.min(canto);
        }
        if self.ate > canto && self.ate - canto <= ESPESSURA + EPS {
            self.ate = canto;
        } else {
            self.ate = self.ate.max(canto);
        }
    }

    /// Tira a meia espessura que o troço tem a mais à volta do centro de uma ligação. Sem isto o
    /// arredondamento (10,7 − 0,5 = 10,2) deixava um toco de um módulo para lá dela.
    fn acaba_em(&mut self, (cx, cy): (f64, f64)) {
        let [x0, y0, x1, y1] = self.caixa;
        let dentro = x0 - EPS <= cx && cx <= x1 + EPS && y0 - EPS <= cy && cy <= y1 + EPS;
        if !dentro {
            return;
        }
        let centro = if self.horizontal { cx } else { cy };
        let perto = |d: f64| d <= ESPESSURA * 0.75 + EPS;
        let (d0, d1) = ((centro - self.de).abs(), (self.ate - centro).abs());
        if d0 <= d1 && perto(d0) {
            self.de = centro;
        } else if d1 < d0 && perto(d1) {
            self.ate = centro;
        }
    }

    /// O troço na folha, da ponta menor para a maior.
    fn na_folha(&self, grelha: &Grelha) -> Segmento {
        if self.horizontal {
            let (a, b) = (
                grelha.px(self.de, self.eixo),
                grelha.px(self.ate, self.eixo),
            );
            if a.0 <= b.0 {
                (a, b)
            } else {
                (b, a)
            }
        } else {
            let (a, b) = (
                grelha.px(self.eixo, self.de),
                grelha.px(self.eixo, self.ate),
            );
            if a.1 <= b.1 {
                (a, b)
            } else {
                (b, a)
            }
        }
    }
}

/// Acaba no mesmo canto os troços horizontais e verticais que se tocam.
fn costura_cantos(trocos: &mut [Troco]) {
    for i in 0..trocos.len() {
        for j in 0..trocos.len() {
            let (a, b) = (trocos[i], trocos[j]);
            if a.horizontal != b.horizontal && a.toca(&b) {
                trocos[i].ate_ao_canto(b.eixo);
                trocos[j].ate_ao_canto(a.eixo);
            }
        }
    }
}

/// Os troços de um tubo, horizontais e verticais, com os cantos a 90° cosidos.
pub(super) fn segmentos_de_linhas(
    obj: &Objeto,
    outro: Option<&Objeto>,
    grelha: &Grelha,
) -> Vec<Segmento> {
    let centro = |o: &Objeto| {
        let [x0, y0, x1, y1] = o.bbox;
        ((x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0)
    };
    let ha_compridos = obj.linhas.iter().any(|l| {
        let (w, h) = (((l[2] - l[0]) as f64).abs(), ((l[3] - l[1]) as f64).abs());
        (w - h).abs() > EPS
    });
    let mut trocos: Vec<Troco> = (obj.linhas.iter())
        .filter_map(|l| Troco::le(l, centro(obj), ha_compridos))
        .collect();
    costura_cantos(&mut trocos);
    for ligacao in std::iter::once(obj).chain(outro) {
        for t in &mut trocos {
            t.acaba_em(centro(ligacao));
        }
    }
    trocos
        .iter()
        .map(|t| t.na_folha(grelha))
        .filter(|(a, b)| a != b)
        .collect()
}

/// Acrescenta stubs Manhattan das pontas do path até `alvo_a`/`alvo_b`.
/// Escolhe qual ponta liga a qual alvo pela distância de Manhattan.
pub(super) fn ligar_path_aos_alvos(
    segs: &mut Vec<Segmento>,
    alvo_a: (i32, i32),
    alvo_b: (i32, i32),
) {
    if segs.is_empty() {
        segs.extend(manhattan_entre(alvo_a, alvo_b));
        return;
    }
    let mut extremos: Vec<(i32, i32)> = Vec::new();
    for (p0, p1) in segs.iter() {
        extremos.push(*p0);
        extremos.push(*p1);
    }
    // Dedup preservando ordem.
    extremos.dedup();

    let dist = |p: (i32, i32), q: (i32, i32)| (p.0 - q.0).abs() + (p.1 - q.1).abs();
    let mut best_a = (0usize, i32::MAX);
    let mut best_b = (0usize, i32::MAX);
    for (i, p) in extremos.iter().enumerate() {
        let da = dist(*p, alvo_a);
        let db = dist(*p, alvo_b);
        if da < best_a.1 {
            best_a = (i, da);
        }
        if db < best_b.1 {
            best_b = (i, db);
        }
    }
    // Se o mesmo extremo ganhou os dois, desempatar pelo segundo melhor do outro.
    if best_a.0 == best_b.0 && extremos.len() > 1 {
        let mut second_b = (0usize, i32::MAX);
        for (i, p) in extremos.iter().enumerate() {
            if i == best_a.0 {
                continue;
            }
            let db = dist(*p, alvo_b);
            if db < second_b.1 {
                second_b = (i, db);
            }
        }
        best_b = second_b;
    }
    let pa = extremos[best_a.0];
    let pb = extremos[best_b.0];
    ajustar_ou_ligar_extremo(segs, pa, alvo_a, true);
    ajustar_ou_ligar_extremo(segs, pb, alvo_b, false);
}

fn toca(p: (i32, i32), (a, b): Segmento) -> bool {
    p.0 >= a.0.min(b.0) && p.0 <= a.0.max(b.0) && p.1 >= a.1.min(b.1) && p.1 <= a.1.max(b.1)
}

/// Junta os bocados de um tubo que ficaram separados.
///
/// Junto de alguns cantos o ficheiro deixa um módulo por desenhar entre dois troços, e o tubo
/// chegava à folha cortado ao meio. Cada falha fecha-se entre as duas pontas mais próximas.
pub(super) fn fechar_falhas(segs: &mut Vec<Segmento>) {
    loop {
        let mut juntos = vec![false; segs.len()];
        let mut fila = vec![0];
        while let Some(i) = fila.pop() {
            if i >= segs.len() || std::mem::replace(&mut juntos[i], true) {
                continue;
            }
            let (a, b) = segs[i];
            fila.extend((0..segs.len()).filter(|&j| {
                let (c, d) = segs[j];
                toca(a, segs[j]) || toca(b, segs[j]) || toca(c, segs[i]) || toca(d, segs[i])
            }));
        }
        let pontas = |dentro: bool| {
            segs.iter()
                .zip(&juntos)
                .filter(move |(_, j)| **j == dentro)
                .flat_map(|(s, _)| [s.0, s.1])
        };
        let falha = pontas(true)
            .flat_map(|p| pontas(false).map(move |q| (p, q)))
            .min_by_key(|(p, q)| (p.0 - q.0).abs() + (p.1 - q.1).abs());
        let Some((p, q)) = falha else { return };
        segs.extend(manhattan_entre(p, q));
    }
}

fn ajustar_ou_ligar_extremo(
    segs: &mut Vec<Segmento>,
    p: (i32, i32),
    alvo: (i32, i32),
    no_inicio: bool,
) {
    if p == alvo {
        return;
    }
    // Se `p` pertence a um único segmento colinear ao deslocamento `p -> alvo`,
    // ajusta diretamente a ponta desse segmento para `alvo` (evita criar sobreposição
    // quando `alvo` fica aquém de `p`).
    let mut toques = Vec::new();
    for (idx, (p0, p1)) in segs.iter().enumerate() {
        if *p0 == p || *p1 == p {
            toques.push(idx);
        }
    }
    if toques.len() == 1 {
        let idx = toques[0];
        let (p0, p1) = segs[idx];
        let seg_v = p0.0 == p1.0;
        let seg_h = p0.1 == p1.1;
        if (seg_v && alvo.0 == p.0) || (seg_h && alvo.1 == p.1) {
            let novo = if p0 == p { (alvo, p1) } else { (p0, alvo) };
            if novo.0 == novo.1 {
                segs.remove(idx);
            } else {
                segs[idx] = novo;
            }
            return;
        }
    }
    if no_inicio {
        segs.splice(0..0, manhattan_entre(alvo, p));
    } else {
        segs.extend(manhattan_entre(p, alvo));
    }
}

pub(super) fn manhattan_entre(a: (i32, i32), b: (i32, i32)) -> Vec<((i32, i32), (i32, i32))> {
    if a == b {
        return Vec::new();
    }
    if a.0 == b.0 || a.1 == b.1 {
        return vec![(a, b)];
    }
    let mid = (b.0, a.1);
    vec![(a, mid), (mid, b)]
}

#[cfg(test)]
mod tests;
