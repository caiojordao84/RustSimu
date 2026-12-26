//! A pressão de cada troço: a que se põe, a que fica presa e a que se perde.

use std::collections::{BTreeMap, BTreeSet};

use super::passagens::Passagens;
use super::{NoOleo, PecaOleo};
use crate::contrato::NoFluido;

/// Pressão de cada zona enquanto o passo é calculado.
pub(super) type Zonas = BTreeMap<u32, NoOleo>;

/// Bornes sem tubo e sem outra peça encostada.
pub(super) fn nos_soltos(pecas: &[PecaOleo], tubos: &[(u32, u32)]) -> BTreeSet<u32> {
    let mut ligacoes: BTreeMap<u32, u32> = BTreeMap::new();
    for n in pecas.iter().flat_map(PecaOleo::nos) {
        *ligacoes.entry(n).or_default() += 1;
    }
    for &(a, b) in tubos {
        *ligacoes.entry(a).or_default() += 1;
        *ligacoes.entry(b).or_default() += 1;
    }
    ligacoes
        .into_iter()
        .filter_map(|(n, k)| (k < 2).then_some(n))
        .collect()
}

/// Com a saída fechada o êmbolo não anda, e comprime o óleo da câmara oposta.
pub(super) fn camaras_fechadas(
    pecas: &[PecaOleo],
    passagens: &Passagens,
    escoa: &BTreeMap<u32, f64>,
    soltos: &BTreeSet<u32>,
    zonas: &mut Zonas,
) {
    for p in pecas {
        let PecaOleo::CilindroDuplo {
            a,
            b,
            dados,
            pistao,
            ..
        } = p
        else {
            continue;
        };
        let (za, zb) = (passagens.zona(*a), passagens.zona(*b));
        let kpa = |z: &u32| {
            zonas
                .get(z)
                .filter(|n| n.estado == NoFluido::Suprimento)
                .map(|n| f64::from(n.pressao_kpa))
        };
        let fechada = |z: &u32| !escoa.contains_key(z) && kpa(z).is_none();
        if let (Some(p), true) = (kpa(&za), fechada(&zb)) {
            let sobra = p - f64::from(dados.carga_kpa);
            // Um borne sem tubo não é uma câmara fechada: ali o óleo sairia.
            if sobra > 0.0 && pistao.pos_ppm < 1_000_000 && !soltos.contains(b) {
                let relacao = dados.area_embolo() / dados.area_anular();
                poe_pressao(zonas, zb, sobra * relacao);
            }
        }
    }
}

/// Dá aos ramos fechados a pressão que tinham.
///
/// Uma zona perde-a se puder escoar para o reservatório ou para uma zona de pressão mais baixa
/// imposta por uma fonte ou por um atuador em movimento.
pub(super) fn conserva_pressao(
    pecas: &[PecaOleo],
    passagens: &Passagens,
    escoa: &BTreeMap<u32, f64>,
    reservatorios: &BTreeSet<u32>,
    alimentadas: &BTreeSet<u32>,
    retida: &BTreeMap<u32, u32>,
    zonas: &mut Zonas,
) {
    let mut fixas = alimentadas.clone();
    fixas.extend(pecas.iter().filter_map(|p| match p {
        PecaOleo::Bomba { pressao, .. } => Some(passagens.zona(*pressao)),
        _ => None,
    }));
    let mut tinha: BTreeMap<u32, u32> = BTreeMap::new();
    for (&n, &kpa) in retida {
        let z = passagens.zona(n);
        if kpa > 0 && !escoa.contains_key(&z) && !fixas.contains(&z) {
            let maior = tinha.entry(z).or_insert(0);
            *maior = (*maior).max(kpa);
        }
    }
    let kpa_de = |zonas: &Zonas, z: &u32| zonas.get(z).map_or(0, |n| n.pressao_kpa);
    let mut sobe: Vec<(u32, u32)> = Vec::new();
    for (&z, &kpa) in &tinha {
        let alcance = Passagens::alcance(&[z], &passagens.saidas, reservatorios);
        let fica = alcance
            .iter()
            .filter(|v| fixas.contains(v))
            .map(|v| kpa_de(zonas, v))
            .fold(kpa, u32::min);
        // Através de uma retenção, o que está a jusante fica pelo menos à mesma pressão.
        sobe.extend(
            alcance
                .into_iter()
                .filter(|v| !fixas.contains(v))
                .map(|v| (v, fica)),
        );
    }
    for (z, kpa) in sobe {
        if kpa > 0 {
            poe_pressao(zonas, z, f64::from(kpa));
        }
    }
}

pub(super) fn sob_pressao(kpa: f64) -> NoOleo {
    NoOleo {
        estado: NoFluido::Suprimento,
        pressao_kpa: kpa.round() as u32,
    }
}

pub(super) fn poe_pressao(nos: &mut BTreeMap<u32, NoOleo>, no: u32, kpa: f64) {
    let novo = sob_pressao(kpa);
    let atual = nos.entry(no).or_insert(novo);
    if atual.estado != NoFluido::Suprimento || atual.pressao_kpa < novo.pressao_kpa {
        *atual = novo;
    }
}
