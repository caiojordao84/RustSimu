//! Ler o corpo de um `.ct` de uma ponta à outra.

use super::linhas::{
    casou_con, casou_gate, casou_linha_geom, casou_objeto, casou_prim, casou_prop,
};
use super::{Pagina, Simbolo};

/// Varre o corpo textual em fases: objetos/gates/CONs → ENDT → DSD → SYMs.
pub(super) fn varrer(linhas: &[String], pag: &mut Pagina, ini: usize) {
    let n = linhas.len();

    // --- objetos, gates e CONs (até ENDT) ---
    let mut obj_atual: Option<u32> = None;
    let mut em_con = false;
    let mut i = ini;
    while i < n {
        let st = linhas[i].trim();
        if st.starts_with("ENDCT") {
            i += 1;
            break;
        }
        if let Some(mut o) = casou_objeto(st) {
            // `gate` e `CON` contam os objetos pela ordem no ficheiro. O `O<n>` é quase sempre
            // esse número, mas fica desatualizado quando a folha é editada.
            o.id = pag.objetos.len() as u32;
            obj_atual = Some(o.id);
            em_con = false;
            pag.objetos.insert(o.id, o);
            i += 1;
            continue;
        }
        if let Some(g) = casou_gate(st) {
            pag.gates.push(g);
            i += 1;
            continue;
        }
        if let Some(c) = casou_con(st) {
            em_con = true;
            pag.cons.push(c);
            i += 1;
            continue;
        }
        if linhas[i].starts_with(" S ") || linhas[i].starts_with(" F ") {
            if let Some(p) = casou_prop(&linhas[i]) {
                if em_con {
                    if let Some(c) = pag.cons.last_mut() {
                        c.props.push(p);
                    }
                } else if let Some(id) = obj_atual {
                    if let Some(o) = pag.objetos.get_mut(&id) {
                        o.props.push(p);
                    }
                } // prop sem objeto corrente: descartada (idem Python)
                i += 1;
                continue;
            }
        }
        if st == "L" || st.starts_with("L ") {
            if let (Some(id), Some(geo)) = (obj_atual, casou_linha_geom(st)) {
                if let Some(o) = pag.objetos.get_mut(&id) {
                    o.linhas.push(geo);
                    i += 1;
                    continue;
                }
            }
        }
        if st == "0 0 0 # 0 0 0 0 0 0" {
            pag.separadores += 1;
        }
        i += 1;
    }

    // --- DSD (Grafcet) ---
    while i < n {
        if linhas[i].trim().starts_with("BEGINDSD") {
            i += 1;
            while i < n && !linhas[i].trim().starts_with("ENDDSD") {
                pag.dsd.push(linhas[i].clone());
                i += 1;
            }
            i += 1;
            break;
        }
        i += 1;
    }

    // --- SYM (desenhos por estado) ---
    let mut sim_atual: Option<u32> = None;
    while i < n {
        let st = linhas[i].trim();
        if st.starts_with("ENDSYM") {
            break;
        }
        let num = st
            .strip_prefix("SYM ")
            .unwrap_or(st.strip_prefix("SYM").unwrap_or(""))
            .trim()
            .parse::<i64>()
            .ok();
        if let Some(num) = num.filter(|v| (0..=u32::MAX as i64).contains(v)) {
            let num_u = num as u32;
            pag.syms.entry(num_u).or_insert_with(|| Simbolo {
                numero: num_u,
                primitivas: Vec::new(),
            });
            sim_atual = Some(num_u);
            i += 1;
            continue;
        }
        if let (Some(id), Some(pr)) = (sim_atual, casou_prim(st)) {
            if let Some(s) = pag.syms.get_mut(&id) {
                s.primitivas.push(pr);
            }
            i += 1;
            continue;
        }
        i += 1;
    }
}
