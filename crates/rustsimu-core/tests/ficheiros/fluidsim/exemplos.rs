//! Os 275 exemplos do FluidSIM de uma vez: quantos ficam completos, e se as peças deles trabalham.

use super::*;
use rustsimu_core::files::conversion::simulates;
use rustsimu_core::symbols::identity::is_part;

/// Objetos que não são peças do circuito: listas, gráficos, desenhos livres e ligações a outros
/// programas (lote F de `Docs/Pecas-CT-Em-Falta.md`).
const FORA_DO_CIRCUITO: [&str; 7] = [
    "group",
    "PART_LIST",
    "DIAGRAM",
    "DXF",
    "TERM_DIAG",
    "DDEInput",
    "DDEOutput",
];

/// Completo: todas as peças chegam à folha e entram na simulação. Com `--nocapture` diz o que falta
/// aos outros.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn quantos_exemplos_ficam_completos() {
    let mut completos = 0;
    let mut faltam: BTreeMap<String, usize> = BTreeMap::new();
    let ficheiros = ficheiros_ct(&pasta(), true);
    for caminho in &ficheiros {
        let bruto = std::fs::read(caminho).unwrap();
        let pagina = ct_parser::Pagina::parse(&decifra_ct_bytes(&bruto).unwrap().corpo).unwrap();
        let ignorados = ct_parser::adaptador::adaptar(&pagina).ignorados;
        let de_fora = (ignorados.into_iter().map(|(_, tipo)| tipo))
            .filter(|t| !FORA_DO_CIRCUITO.contains(&t.as_str()));
        let doc = importa(&bruto);
        let paradas = (doc.items.iter())
            .filter(|i| is_part(i) && !simulates(i))
            .map(|i| i.symbol_id_or_slug().unwrap_or("?").to_string());
        let falta: BTreeSet<String> = de_fora.chain(paradas).collect();
        completos += usize::from(falta.is_empty());
        falta
            .into_iter()
            .for_each(|t| *faltam.entry(t).or_default() += 1);
    }
    let total = ficheiros.len();
    println!("{completos} completos de {total}; exemplos a que falta cada tipo: {faltam:#?}");
    assert!(
        completos >= 131,
        "{completos} completos de {total}: {faltam:?}"
    );
}

/// Nenhuma reguladora dá ar por si, e todas entregam o que recebem até à pressão do ficheiro. Cada
/// detetor de cilindro tem o cilindro que o atua.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn as_reguladoras_e_os_detetores_dos_exemplos_trabalham() {
    let (mut reguladoras, mut com_ar, mut detetores) = (0, 0, 0);
    for caminho in ficheiros_ct(&pasta(), true) {
        let nome = caminho.display().to_string();
        let mut doc = importa(&std::fs::read(&caminho).unwrap());
        for item in doc.items.iter().filter(|i| i.tipo == 7512) {
            let atua = |c: &&SchematicItem| c.fluid_links().contains(&item.tag.trim());
            assert!(doc.items.iter().any(|c| atua(&c)), "{nome}: {}", item.tag);
            detetores += 1;
        }
        let regula = |i: &&SchematicItem| {
            (i.symbol_id_or_slug()).is_some_and(|c| ["PPE2", "PRV", "PVP1"].contains(&c))
        };
        let pecas: Vec<SchematicItem> = doc.items.iter().filter(regula).cloned().collect();
        if pecas.is_empty() {
            continue;
        }
        // O que as válvulas do exemplo encherem demora um pouco a chegar à pressão toda.
        for _ in 0..30 {
            step_simulation(&mut doc, 100);
        }
        let grafo = build_network_graph(&doc.items, 0);
        for peca in pecas {
            let kpa: Vec<u32> = (item_pin_points(&peca).iter())
                .map(|&(x, y)| grafo.node_at(x, y).expect("borne na rede") as u32)
                .map(|no| doc.sim.fluids.pressao_kpa(no))
                .collect();
            // Na reguladora sozinha a porta 1 do ficheiro é a saída.
            let (entra, sai) = match peca.symbol_id_or_slug() {
                Some("PVP1") => (kpa[1], kpa[0]),
                _ => (kpa[0], kpa[1]),
            };
            assert_eq!(sai, entra.min(peca.pneu_pressure_kpa()), "{nome}: {kpa:?}");
            reguladoras += 1;
            com_ar += usize::from(sai > 0);
        }
    }
    assert_eq!((reguladoras, detetores), (60, 76));
    assert!(com_ar >= 50, "{com_ar}");
}
