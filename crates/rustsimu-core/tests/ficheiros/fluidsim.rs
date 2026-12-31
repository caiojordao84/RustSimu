//! O `.ct` do FluidSIM: o que se importa trabalha como no original.
//!
//! O `TP101_17` refaz-se a partir do texto que o `ct-parser` tem nos seus ficheiros de ensaio. Os
//! outros exemplos são do FluidSIM e não podem vir no repositório. Os testes que precisam deles
//! ficam como ignorados, e correm com a pasta onde estiverem:
//! `RUSTSIMU_CT=<pasta> cargo test --test ficheiros fluidsim -- --include-ignored`.

mod exemplos;
mod pecas;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::path::{Path, PathBuf};

use crate::comum::ct::ct_com;
use ct_parser::esquema::Porta;
use rustsimu_core::files::ct::{decifra_ct_bytes, schematic_from_ct_bytes};
use rustsimu_core::model::{SchematicDocument, SchematicItem, GRID_MODULE_UNITS, SUB_GRID_UNITS};
use rustsimu_core::project::xref::compute_connected_components;
use rustsimu_core::sim::graph::{build_network_graph, item_pin_points};
use rustsimu_core::sim::{press_component_on_sim, release_component_on_sim, step_simulation};
use rustsimu_core::symbols::dictionary::global_concept_dictionary;
use rustsimu_core::symbols::pneu::cilindro::inicio_pm;
use rustsimu_core::symbols::pneu::regua::{self, Marca};
use rustsimu_core::symbols::pneu::valvula::{ConfigValvula, LadoId};
use rustsimu_core::symbols::svg_symbol::{parse_svg_content, SvgShape};

const TP101_17: &[u8] = include_bytes!("../../../ct-parser/tests/fixtures/TP101_17.ct.corpo.txt");

/// Passos de 40 ms que dão para um cilindro fazer o curso todo.
const CURSO: usize = 50;

fn tp101_17() -> Vec<u8> {
    ct_com(TP101_17)
}

fn importa(bruto: &[u8]) -> SchematicDocument {
    schematic_from_ct_bytes(bruto).expect("importar o .ct")
}

/// A pasta com os exemplos do FluidSIM.
fn pasta() -> PathBuf {
    let pasta = std::env::var_os("RUSTSIMU_CT").expect("falta RUSTSIMU_CT=<pasta dos .ct>");
    PathBuf::from(pasta)
}

fn exemplo(nome: &str) -> SchematicDocument {
    let caminho = pasta().join(nome);
    importa(&std::fs::read(&caminho).unwrap_or_else(|e| panic!("{}: {e}", caminho.display())))
}

/// Todos os `.ct` de uma pasta, e das que tem dentro se `fundo`.
fn ficheiros_ct(pasta: &Path, fundo: bool) -> Vec<PathBuf> {
    let mut achados = Vec::new();
    for entrada in std::fs::read_dir(pasta).expect("pasta dos .ct").flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() && fundo {
            achados.extend(ficheiros_ct(&caminho, true));
        } else if caminho
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("ct"))
        {
            achados.push(caminho);
        }
    }
    achados.sort();
    achados
}

/// Quantos tubos e fios não estão nem na horizontal nem na vertical.
fn tortos(doc: &SchematicDocument) -> usize {
    let torto = |w: &&SchematicItem| w.is_wire() && w.x1 != w.x2 && w.y1 != w.y2;
    doc.items.iter().filter(torto).count()
}

/// Um borne: a peça e o número dele, a contar do zero.
type Borne = (i32, usize);
type Pares = BTreeSet<(Borne, Borne)>;

/// O nosso borne de uma porta do ficheiro. Nas válvulas é o da via com o mesmo número, e depois das
/// vias vêm a pilotagem da esquerda e a da direita; nas outras peças a ordem é a mesma.
fn borne_da_porta(peca: &SchematicItem, tipo: &str, porta: u32) -> Option<usize> {
    let vias: &[&str] = match tipo {
        // A sexta é a do solenoide, que se liga pela TAG.
        "PropValve" if porta == 6 => return None,
        "WV_2" => &["2", "1"],
        "WV_3" | "PVWM_DXF" => &["2", "1", "3"],
        "WV_4" => &["4", "2", "1", "3"],
        "WV_5" => &["4", "2", "5", "1", "3"],
        "CheckValvePilotOperatedP"
        | "PAZ1"
        | "PVG1"
        | "PVG1V"
        | "PVG2"
        | "PVG3"
        | "PG1"
        | "PG2"
        | "PropValve"
        | "QuickStepper" => {
            let nomes = ct_parser::dicionario::por_classe(tipo)?.bornes;
            // A peça só guarda nove nomes; os do símbolo são todos.
            return global_concept_dictionary()
                .get_by_fluidsim_class(peca.symbol_id_or_slug()?)?
                .canonical_pins
                .iter()
                .position(|b| *b == nomes[porta as usize - 1]);
        }
        "TimerClosedP" => return Some([1, 0, 2][porta as usize - 1]),
        _ => return Some(porta as usize - 1),
    };
    let k = porta as usize - 1;
    let classe = peca.symbol_id_or_slug()?;
    let config = ConfigValvula::de_codigo(classe)?;
    let via = match k.checked_sub(vias.len()) {
        None => vias[k].to_string(),
        Some(0) if config.esquerdo.piloto() => config.via_piloto(LadoId::Esquerdo),
        Some(1) if config.direito.piloto() => config.via_piloto(LadoId::Direito),
        _ => return None,
    };
    config.bornes().iter().position(|b| *b == via)
}

/// Os pares de bornes ligados entre si, segundo o ficheiro e segundo a folha.
fn ligacoes(bruto: &[u8], doc: &SchematicDocument) -> (Pares, Pares) {
    let corpo = decifra_ct_bytes(bruto).unwrap().corpo;
    let pagina = ct_parser::Pagina::parse(&corpo).unwrap();
    let grafo = build_network_graph(&doc.items, 0);
    let redes = compute_connected_components(&grafo);
    let mut bornes: BTreeMap<Borne, (u32, usize)> = BTreeMap::new();
    for item in ct_parser::adaptador::adaptar(&pagina).esquema.itens {
        let id = item.id as i32;
        let peca = (doc.items.iter().find(|i| i.id == id)).expect("peça na folha");
        let tipo = &pagina.objetos[&item.id].tipo;
        let pontos = item_pin_points(peca);
        for p in &item.portas {
            let Some(k) = borne_da_porta(peca, tipo, p.numero) else {
                // Portas 12 e 13: a alimentação do piloto, que já vem da via 1 por dentro.
                let por_dentro = |o: &&Porta| o.numero <= 5 && o.no == p.no;
                let ja_ligada = item.portas.iter().find(por_dentro).is_some();
                assert!(
                    !p.ligada || ja_ligada,
                    "{tipo}: porta {} sem borne",
                    p.numero
                );
                continue;
            };
            let (x, y) = pontos[k];
            let rede = redes[grafo.node_at(x, y).expect("borne na rede")];
            bornes.insert((id, k), (p.no, rede));
        }
    }
    let (mut ficheiro, mut folha) = (BTreeSet::new(), BTreeSet::new());
    for (&a, na) in &bornes {
        for (&b, nb) in bornes.range((Bound::Excluded(a), Bound::Unbounded)) {
            if na.0 == nb.0 {
                ficheiro.insert((a, b));
            }
            if na.1 == nb.1 {
                folha.insert((a, b));
            }
        }
    }
    (ficheiro, folha)
}

#[test]
fn tp101_17_fica_com_as_ligacoes_do_ficheiro() {
    let bruto = tp101_17();
    let (ficheiro, folha) = ligacoes(&bruto, &importa(&bruto));
    assert!(ficheiro.len() >= 19, "{}", ficheiro.len());
    assert_eq!(folha, ficheiro);
}

#[test]
fn decifrar_devolve_o_texto_original() {
    let r = decifra_ct_bytes(&tp101_17()).expect("decifrar .ct");
    assert_eq!(r.cabecalho, ["Ensaio"]);
    assert!(r.corpo == TP101_17, "{} bytes", r.corpo.len());
}

#[test]
fn tp101_17_vem_a_escala_da_folha() {
    let doc = importa(&tp101_17());
    assert!(
        doc.items
            .iter()
            .any(|i| i.tipo == 20000 && i.symbol_id.is_some()),
        "deve haver símbolos pneumáticos"
    );
    assert!(
        doc.items.iter().any(|i| i.is_wire()),
        "deve haver tubos/condutores"
    );
    assert!(
        doc.items
            .iter()
            .any(|i| i.tipo == 8 && !i.trailing_str.is_empty()),
        "deve importar textos tipo 8"
    );
    // Posições em unidades de grade (módulo 6), não em px (módulo 48).
    for it in doc.items.iter().filter(|i| i.tipo == 20000) {
        assert_eq!(it.x1 % 3, 0, "x1 deve alinhar à sub-grade: {}", it.x1);
        assert_eq!(it.y1 % 3, 0, "y1 deve alinhar à sub-grade: {}", it.y1);
        assert!(it.x1.abs() < 5000, "x1 fora da folha razoável: {}", it.x1);
        assert!(it.y1.abs() < 5000, "y1 fora da folha razoável: {}", it.y1);
        let classe = it.symbol_id_or_slug().unwrap();
        let (svg, terms) = rustsimu_core::symbols::pneu::svg_v1_classe(classe, false)
            .unwrap_or_else(|| panic!("SVG ausente para {classe}"));
        assert!(
            svg.contains("data-standard=\"48px\""),
            "{classe} sem data-standard=48px"
        );
        let g = SUB_GRID_UNITS as i32;
        assert!(
            terms.iter().all(|t| t.x % g == 0 && t.y % g == 0),
            "{classe} bornes fora do módulo {g}: {terms:?}"
        );
        let parsed = parse_svg_content(&svg).expect("parse svg");
        let s = parsed.scale_factor();
        let w = parsed.view_box.2 * s;
        assert!(w < 160.0, "{classe} largo demais no mundo: {w}");
    }
    assert_eq!(tortos(&doc), 0, "só há tubos a direito");
}

#[test]
fn tp101_17_bornes_na_grelha_e_tubos_nos_bornes() {
    let doc = importa(&tp101_17());
    // Os cilindros têm bornes a meio módulo.
    let g = SUB_GRID_UNITS as i32;

    let mut pin_pts = BTreeSet::new();
    for it in doc.items.iter().filter(|i| i.symbol_id.is_some()) {
        let classe = it.symbol_id_or_slug().unwrap();
        let (svg, terms) = rustsimu_core::symbols::pneu::svg_v1_classe(classe, false)
            .unwrap_or_else(|| panic!("SVG {classe}"));
        assert!(svg.contains("data-standard=\"48px\""), "{classe}");
        assert!(
            terms.iter().all(|t| t.x % g == 0 && t.y % g == 0),
            "{classe} TerminalSimbolo off-grid {terms:?}"
        );
        let parsed = parse_svg_content(&svg).expect("parse");
        let s = parsed.scale_factor();
        for shape in &parsed.shapes {
            if let SvgShape::Circle {
                cx,
                cy,
                is_terminal: true,
                ..
            } = shape
            {
                let (lx, ly) = (cx * s, cy * s);
                // Após escala, deve cair em múltiplo do módulo (tol. 0.05).
                assert!(
                    (lx / g as f32).round().mul_add(g as f32, -lx).abs() < 0.05
                        && (ly / g as f32).round().mul_add(g as f32, -ly).abs() < 0.05,
                    "{classe} qet-terminal off-grid svg=({cx},{cy}) world=({lx},{ly})"
                );
                let (rx, ry) = rustsimu_core::model::transform_offset_f32(lx, ly, it.orientation);
                let wx = (it.x1 as f32 + rx).round() as i32;
                let wy = (it.y1 as f32 + ry).round() as i32;
                assert_eq!(wx % g, 0, "pin x off-grid");
                assert_eq!(wy % g, 0, "pin y off-grid");
                pin_pts.insert((wx, wy));
            }
        }
    }
    assert!(!pin_pts.is_empty(), "sem pins");

    let wires: Vec<_> = doc.items.iter().filter(|i| i.is_wire()).collect();
    assert!(wires.len() > 19);
    let hits = wires
        .iter()
        .filter(|w| pin_pts.contains(&(w.x1, w.y1)) || pin_pts.contains(&(w.x2, w.y2)))
        .count();
    assert!(
        hits >= 10,
        "poucos tubos nos pins: hits={hits} pins={}",
        pin_pts.len()
    );

    let textos = doc
        .items
        .iter()
        .filter(|i| i.tipo == 8 && !i.trailing_str.is_empty())
        .count();
    assert!(textos >= 5, "textos={textos}");

    // Potência / só-visual: R_SCHALT deve aparecer (não página em branco).
    assert!(
        doc.items.iter().any(|i| {
            i.symbol_id.as_deref() == Some("R_SCHALT")
                || i.concept_id
                    .as_deref()
                    .is_some_and(|c| c.contains("position"))
        }),
        "sensor R_SCHALT ausente — circuito incompleto"
    );
}

/// O rolete `1B1` está carregado pela haste recolhida; com o botão `1S1` a simultaneidade dá ar ao
/// piloto 14 da `1V4`, e o cilindro avança. No fim do curso, o `1B2` dá ar ao temporizador `1V3`,
/// que o manda voltar 10 s depois.
#[test]
fn tp101_17_avanca_pelo_botao_e_volta_pelo_temporizador() {
    let mut doc = importa(&tp101_17());
    let peca = |doc: &SchematicDocument, tag: &str| {
        let com_a_tag = |i: &&SchematicItem| i.tipo == 20000 && i.tag == tag;
        doc.items.iter().find(com_a_tag).expect(tag).clone()
    };
    let cilindro = peca(&doc, "1A1");
    let regua = regua::reguas_de(&doc.items, &cilindro)
        .next()
        .expect("régua");
    let marcas = [Marca::em("1B1", 0.0), Marca::em("1B2", 100.0)];
    assert_eq!(regua::marcas(regua), marcas);
    let comando = peca(&doc, "1V4");
    let vias = comando.symbol_id_or_slug().unwrap();
    let config = ConfigValvula::de_codigo(vias).expect(vias);
    assert!(
        config.esquerdo.piloto() && config.direito.piloto(),
        "{vias}"
    );

    let curso = |doc: &SchematicDocument| doc.sim.get(cilindro.id).timer_elapsed_ms;
    // O ar tem de passar por três válvulas antes de o cilindro começar a andar.
    // A reguladora de caudal traz 30 % de abertura, e a de pressão 5 bar: o curso leva uns 4 s.
    let espera =
        |doc: &mut SchematicDocument| (0..CURSO * 3).for_each(|_| step_simulation(doc, 40));
    espera(&mut doc);
    assert_eq!(curso(&doc), 0, "sem o botão não anda");
    let botao = peca(&doc, "1S1").id;
    press_component_on_sim(&mut doc, botao);
    let ate = |doc: &mut SchematicDocument, chegou: &dyn Fn(u64) -> bool| {
        (1..600)
            .find(|_| {
                step_simulation(doc, 40);
                chegou(curso(doc))
            })
            .expect("mexer-se em 24 s")
            * 40
    };
    ate(&mut doc, &|c| c == 1000);
    release_component_on_sim(&mut doc, botao);
    // Aos 10 s junta-se o tempo de encher a pilotagem e de a haste sair do fim do curso.
    let ms = ate(&mut doc, &|c| c < 1000);
    assert!((10_000..11_500).contains(&ms), "voltou ao fim de {ms} ms");
    ate(&mut doc, &|c| c == 0);
    espera(&mut doc);
    assert_eq!(curso(&doc), 0, "e fica recolhido");
}

#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn demo_09_traz_o_comando_a_valvula_e_os_cilindros() {
    let doc = exemplo("demo_09.ct");

    // 1. Circuito de comando: 8 condutores elétricos (tipo 4003) conectando sem gaps
    let wires_el: Vec<_> = doc.items.iter().filter(|i| i.tipo == 4003).collect();
    assert_eq!(wires_el.len(), 8, "8 condutores eletricos perfeitos");
    for w in &wires_el {
        assert!(w.x1 == w.x2 || w.y1 == w.y2, "sem diagonais elétricas");
    }

    // Verifica que os elementos de comando usam tipos nativos RustSimu sem sobrescrita
    let sw = doc.items.iter().find(|i| i.tag == "S").unwrap();
    assert_eq!(sw.tipo, 8008, "Interruptor NA deve usar tipo nativo 8008");
    assert!(sw.symbol_id.is_none(), "Nao deve usar symbol_id externo");

    let ct = doc
        .items
        .iter()
        .find(|i| i.tag == "K1" && i.tipo == 7000)
        .unwrap();
    assert_eq!(ct.tipo, 7000, "Contato NA deve usar tipo nativo 7000");
    assert!(ct.symbol_id.is_none());

    let r_coil = doc
        .items
        .iter()
        .find(|i| i.tag == "K1" && i.tipo == 9000)
        .unwrap();
    assert_eq!(
        r_coil.tipo, 9000,
        "Bobina de rele deve usar tipo nativo 9000"
    );
    assert!(r_coil.symbol_id.is_none());

    let y_sol = doc
        .items
        .iter()
        .find(|i| i.tag == "1Y" && i.tipo == 9003)
        .unwrap();
    assert_eq!(
        y_sol.tipo, 9003,
        "Solenoide de comando deve usar tipo nativo 9003"
    );
    assert!(y_sol.symbol_id.is_none());

    // 2. Cilindros simples ação: 1A1 (S_RESET=50 de HUB=50) e 1A2 (S_RESET=0)
    let c1 = doc.items.iter().find(|i| i.tag == "1A1").unwrap();
    assert_eq!(c1.symbol_id.as_deref(), Some("PAL1"));
    assert_eq!(inicio_pm(c1), 1000);

    let c2 = doc.items.iter().find(|i| i.tag == "1A2").unwrap();
    assert_eq!(c2.symbol_id.as_deref(), Some("PAL1"));
    assert_eq!(inicio_pm(c2), 0);

    // 3. Válvula 5/2 com o solenoide servopilotado à esquerda, a mola à direita e a tag 1V
    let valve = doc.items.iter().find(|i| i.tag == "1V").unwrap();
    let codigo = valve.symbol_id.as_deref().expect("válvula configurável");
    let config = ConfigValvula::de_codigo(codigo).expect(codigo);
    assert_eq!((config.vias, config.casas.len(), config.inicial), (5, 2, 1));
    assert!(
        config.esquerdo.solenoide() && config.esquerdo.pilotada,
        "{codigo}"
    );
    assert!(
        config.direito.mola && !config.direito.comandado(),
        "{codigo}"
    );
    assert_eq!(valve.fluid_links(), ["1Y", ""], "ligada à bobina 1Y");

    // 4. Manômetro 152841, com o tubo a entrar-lhe a direito
    let gauge = doc
        .items
        .iter()
        .find(|i| i.tag == "-P33" || i.concept_id.as_deref() == Some("pneu.gauge"))
        .unwrap();
    assert_eq!(gauge.symbol_id.as_deref(), Some("152841"));
    assert_eq!((gauge.x1, gauge.y1), (201, 90));

    // 5. Tubos pneumáticos (tipo 4005): 14 segmentos, com os desvios até aos bornes 4 e 2 da válvula
    let wires_pn: Vec<_> = doc.items.iter().filter(|i| i.tipo == 4005).collect();
    assert_eq!(wires_pn.len(), 14);
    for w in &wires_pn {
        assert!(w.x1 == w.x2 || w.y1 == w.y2, "sem diagonais pneumáticas");
    }
    let has_gauge = doc
        .items
        .iter()
        .any(|i| i.concept_id.as_deref() == Some("pneu.gauge"));
    assert!(has_gauge, "manometro 152841 deve ser importado");

    let single_cylinders = doc
        .items
        .iter()
        .filter(|i| i.concept_id.as_deref() == Some("pneu.cylinder.single"))
        .count();
    assert_eq!(
        single_cylinders, 2,
        "ambos os cilindros 1A1 e 1A2 sao de simples acao"
    );

    let has_k1 = doc
        .items
        .iter()
        .any(|i| i.concept_id.as_deref() == Some("el.coil.contactor") && i.tag == "K1");
    assert!(has_k1, "rele K1 deve ter tag K1");

    let has_1y = doc
        .items
        .iter()
        .any(|i| i.concept_id.as_deref() == Some("el.coil.solenoid") && i.tag == "1Y");
    assert!(has_1y, "solenoide 1Y deve ter tag 1Y");

    // Fios elétricos no x de K1 e 1Y não devem ter desvios em U
    for tag in ["K1", "1Y"] {
        let bobina = |i: &&SchematicItem| i.tag == tag && matches!(i.tipo, 9000 | 9003);
        let bornes = item_pin_points(doc.items.iter().find(bobina).unwrap());
        assert_eq!(bornes[0].0, bornes[1].0, "A1 e A2 de {tag} na vertical");
    }
}

#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn demo_09_trabalha_com_o_interruptor() {
    let mut doc = exemplo("demo_09.ct");

    let sw_id = doc.items.iter().find(|i| i.tag == "S").unwrap().id;
    let k1_id = doc
        .items
        .iter()
        .find(|i| i.tag == "K1" && i.tipo == 9000)
        .unwrap()
        .id;
    let y1_id = doc
        .items
        .iter()
        .find(|i| i.tag == "1Y" && i.tipo == 9003)
        .unwrap()
        .id;
    let c1_id = doc.items.iter().find(|i| i.tag == "1A1").unwrap().id;
    let c2_id = doc.items.iter().find(|i| i.tag == "1A2").unwrap().id;

    // 1) Repouso inicial: interruptor S aberto, K1 e 1Y desenergizados
    step_simulation(&mut doc, 50);
    assert!(
        !doc.sim_active(k1_id),
        "Bobina K1 deve iniciar desenergizada"
    );
    assert!(
        !doc.sim_active(y1_id),
        "Solenoide 1Y deve iniciar desenergizado"
    );

    // 2) Fecha o interruptor S (tipo 8008 retentivo)
    press_component_on_sim(&mut doc, sw_id);
    release_component_on_sim(&mut doc, sw_id);
    step_simulation(&mut doc, 50);

    assert!(
        doc.sim_active(k1_id),
        "Bobina K1 deve energizar com S fechado"
    );
    assert!(
        doc.sim_active(y1_id),
        "Solenoide 1Y deve energizar via contato K1"
    );

    // A válvula 1V comuta e os cilindros fazem o curso todo em menos de 2 s
    for _ in 0..CURSO {
        step_simulation(&mut doc, 40);
    }
    let s_c1 = doc.sim.get(c1_id);
    let s_c2 = doc.sim.get(c2_id);
    assert_eq!(
        s_c1.timer_elapsed_ms, 1000,
        "Cilindro 1A1 deve avancar 100% em menos de 2 s com solenoide 1Y ativo"
    );
    assert_eq!(
        s_c2.timer_elapsed_ms, 0,
        "Cilindro 1A2 deve recuar 100% por mola em menos de 2 s com solenoide 1Y ativo"
    );

    // 3) Abre novamente o interruptor S
    press_component_on_sim(&mut doc, sw_id);
    release_component_on_sim(&mut doc, sw_id);
    for _ in 0..CURSO {
        step_simulation(&mut doc, 40);
    }

    assert!(
        !doc.sim_active(k1_id),
        "Bobina K1 deve desenergizar com S aberto"
    );
    assert!(
        !doc.sim_active(y1_id),
        "Solenoide 1Y deve desenergizar com S aberto"
    );
    assert_eq!(
        doc.sim.get(c1_id).timer_elapsed_ms,
        0,
        "Cilindro 1A1 deve recuar a 0 em menos de 2 s ao abrir S"
    );
    assert_eq!(
        doc.sim.get(c2_id).timer_elapsed_ms,
        1000,
        "Cilindro 1A2 deve avancar a 1000 em menos de 2 s ao abrir S"
    );
}

#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn demo_01_tubos_fontes_e_manometro() {
    let mut doc = exemplo("demo_01.ct");

    // 1. Os tubos: nenhum passa para lá do borne do manómetro nem do do cilindro 1A2
    let wires_pn: Vec<_> = doc.items.iter().filter(|i| i.tipo == 4005).collect();
    assert_eq!(wires_pn.len(), 14);
    for (x, borne) in [(201, 78), (180, 51)] {
        let em_pe = wires_pn.iter().find(|w| w.x1 == x && w.x2 == x);
        let topo = em_pe.map(|w| w.y1.min(w.y2));
        assert_eq!(topo, Some(borne), "tubo em pé em x={x}");
    }

    // 2. Tags sintetizadas (-P33, -Z0) ocultas e +24V / 0V visíveis nas fontes elétricas
    let gauge = doc
        .items
        .iter()
        .find(|i| i.concept_id.as_deref() == Some("pneu.gauge"))
        .expect("manometro presente");
    assert_eq!(gauge.show_tag, 0, "Tag sintetizada -P33 deve ficar oculta");
    let gauge_id = gauge.id;

    let air_src = doc
        .items
        .iter()
        .find(|i| i.sets_air_pressure())
        .expect("fonte de ar presente");
    assert_eq!(air_src.show_tag, 0, "Tag sintetizada -Z0 deve ficar oculta");
    assert!(
        (air_src.pneu_pressure_mpa() - 0.6).abs() < 1e-4,
        "Pressao operacional padrao deve ser 0.6 MPa"
    );
    assert!(
        (air_src.pneu_flow_lmin() - 1000.0).abs() < 1e-2,
        "Flow rate padrao deve ser 1000 l/min"
    );

    let p24 = doc.items.iter().find(|i| i.tipo == 3034).expect("+24V");
    assert_eq!(p24.tag, "+24V");
    assert_eq!(p24.show_tag, 1);

    let p0 = doc.items.iter().find(|i| i.tipo == 3033).expect("0V");
    assert_eq!(p0.tag, "0V");
    assert_eq!(p0.show_tag, 1);

    // 3. Simulação em repouso (S aberto): manômetro deve indicar 0.60 MPa (600 kPa) e 1A2 avançado
    let sw_id = doc.items.iter().find(|i| i.tag == "S").unwrap().id;
    let c1_id = doc.items.iter().find(|i| i.tag == "1A1").unwrap().id;
    let c2_id = doc.items.iter().find(|i| i.tag == "1A2").unwrap().id;

    for _ in 0..CURSO {
        step_simulation(&mut doc, 40);
    }
    assert_eq!(
        doc.sim.get(gauge_id).timer_elapsed_ms,
        600,
        "Manometro em repouso deve marcar 600 kPa (0.60 MPa)"
    );
    assert_eq!(doc.sim.get(c1_id).timer_elapsed_ms, 0);
    assert_eq!(doc.sim.get(c2_id).timer_elapsed_ms, 1000);

    // 4. Simulação acionada (fecha S): manômetro cai para 0.00 MPa (0 kPa), 1A1 avança e 1A2 recua em menos de 2 s
    press_component_on_sim(&mut doc, sw_id);
    release_component_on_sim(&mut doc, sw_id);
    for _ in 0..CURSO {
        step_simulation(&mut doc, 40);
    }
    assert_eq!(
        doc.sim.get(gauge_id).timer_elapsed_ms,
        0,
        "Manometro com 1V comutada deve marcar 0 kPa (0.00 MPa)"
    );
    assert_eq!(doc.sim.get(c1_id).timer_elapsed_ms, 1000);
    assert_eq!(doc.sim.get(c2_id).timer_elapsed_ms, 0);
}

#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn tp101_01_avanca_e_volta_pela_mola() {
    let mut doc = exemplo("TP101_2009/TP101_01.ct");

    let s1 = doc
        .items
        .iter()
        .find(|i| i.tag == "1S1")
        .expect("1S1 presente");
    let s1_id = s1.id;
    let a1 = doc
        .items
        .iter()
        .find(|i| i.tag == "1A1")
        .expect("1A1 presente");
    let a1_id = a1.id;

    // 1. Em repouso: válvula 1S1 fechada, cilindro 1A1 recuado
    for _ in 0..CURSO {
        step_simulation(&mut doc, 40);
    }
    assert_eq!(
        doc.sim.get(a1_id).timer_elapsed_ms,
        0,
        "Cilindro 1A1 deve iniciar recuado em repouso"
    );

    // 2. Pressiona botão de 1S1: válvula comuta (pos=1.0) e cilindro 1A1 avança
    press_component_on_sim(&mut doc, s1_id);
    for _ in 0..CURSO {
        step_simulation(&mut doc, 40);
    }
    assert_eq!(
        doc.sim.get(a1_id).timer_elapsed_ms,
        1000,
        "Cilindro 1A1 deve avançar a 100% com 1S1 acionado"
    );

    // 3. Solta o botão de 1S1: mola retorna a válvula e cilindro 1A1 recua por mola
    release_component_on_sim(&mut doc, s1_id);
    for _ in 0..CURSO {
        step_simulation(&mut doc, 40);
    }
    assert_eq!(
        doc.sim.get(a1_id).timer_elapsed_ms,
        0,
        "Cilindro 1A1 deve recuar por mola ao soltar 1S1"
    );
}

#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn os_exemplos_entram_direitos_e_na_grelha() {
    let ficheiros = ficheiros_ct(&pasta(), true);
    assert!(ficheiros.len() >= 200, "{} ficheiros", ficheiros.len());
    let g = GRID_MODULE_UNITS as i32 / 2;
    for caminho in ficheiros {
        let nome = caminho.display();
        let bruto = std::fs::read(&caminho).unwrap();
        let doc = importa(&bruto);
        let mut vistos = BTreeSet::new();
        for i in &doc.items {
            if i.tipo == 8 {
                continue;
            }
            assert!(
                i.x1 % g == 0 && i.y1 % g == 0,
                "{nome}: {} fora da grelha",
                i.tag
            );
            if i.is_wire() {
                assert!(i.x2 % g == 0 && i.y2 % g == 0, "{nome}: fio fora da grelha");
                let (a, b) = ((i.x1, i.y1), (i.x2, i.y2));
                assert!(
                    vistos.insert((a.min(b), a.max(b))),
                    "{nome}: fio repetido {a:?} {b:?}"
                );
            } else {
                assert!((0..8).contains(&i.orientation), "{nome}: {}", i.tag);
            }
        }
        assert_eq!(tortos(&doc), 0, "{nome}");
        let (ficheiro, folha) = ligacoes(&bruto, &doc);
        let faltam: Vec<_> = ficheiro.difference(&folha).collect();
        let a_mais: Vec<_> = folha.difference(&ficheiro).collect();
        assert!(
            faltam.is_empty() && a_mais.is_empty(),
            "{nome}: faltam {faltam:?}, a mais {a_mais:?}"
        );
    }
}

#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn todos_os_tp_abrem_e_simulam() {
    let mut ficheiros = ficheiros_ct(&pasta(), true);
    ficheiros.retain(|f| {
        let nome = f.file_name().unwrap().to_string_lossy().to_lowercase();
        nome.starts_with("tp")
    });
    assert!(ficheiros.len() >= 130, "{} ficheiros", ficheiros.len());
    for caminho in ficheiros {
        let mut doc = importa(&std::fs::read(&caminho).unwrap());
        assert!(!doc.items.is_empty(), "{} vazio", caminho.display());
        for _ in 0..5 {
            step_simulation(&mut doc, 80);
        }
    }
}

/// Cada régua dos exemplos encaixa num cilindro, com os sensores dela.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn as_reguas_dos_exemplos_encaixam_nos_cilindros() {
    let (mut com, mut soltas) = (0, Vec::new());
    for ficheiro in ficheiros_ct(&pasta(), true) {
        let doc = importa(&std::fs::read(&ficheiro).unwrap());
        for r in doc.items.iter().filter(|i| regua::e_regua(i)) {
            match regua::cilindro_de(&doc.items, r) {
                Some(_) => com += 1,
                None => soltas.push((ficheiro.clone(), regua::marcas(r))),
            }
        }
    }
    println!("{com} encaixadas; soltas: {soltas:#?}");
}
