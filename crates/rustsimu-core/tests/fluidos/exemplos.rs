//! Os exemplos com ar e com óleo fazem o ciclo completo e não perdem nada ao gravar.

use crate::bancada::{example, near, Bench};
use crate::comum::Pasta;
use rustsimu_core::files::io;

#[test]
fn exemplo_eletropneumatico_faz_o_ciclo_completo() {
    let mut b = example("../../Projetos/Ciclo Eletropneumático.json");
    b.run(3);
    assert_eq!(b.stroke("-A1"), 0);
    assert!(b.active("-S1"), "o fim de curso de recuado está premido");

    b.switch("-S0", true);
    b.run(1);
    b.switch("-S0", false);
    // O fim de curso fecha a 95 % do curso, e a válvula muda 30 ms depois.
    b.run_until("avançar", 50, |b| b.stroke("-A1") > 940);
    b.run_until("recuar sozinho", 50, |b| b.stroke("-A1") == 0);
    b.run(20);
    assert_eq!(b.stroke("-A1"), 0, "ciclo único: fica parado em casa");

    b.switch("-S3", true);
    for _ in 0..3 {
        b.run_until("avançar em contínuo", 50, |b| b.stroke("-A1") > 940);
        // Cada curso demora cerca de um segundo, para se conseguir seguir com a vista.
        b.run(5);
        assert!(b.stroke("-A1") > 200, "recuou depressa demais");
        b.run_until("recuar em contínuo", 50, |b| b.stroke("-A1") < 60);
        b.run(5);
        assert!(b.stroke("-A1") < 800, "avançou depressa demais");
    }
}

#[test]
fn a_central_de_ar_so_alimenta_o_cilindro_com_a_valvula_de_arranque_ligada() {
    let mut b = example("../../Projetos/Central de Ar Comprimido.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(
        warnings.len(),
        0,
        "a verificação do projeto não encontra nada"
    );

    b.switch("1S1", true);
    b.run_until("encher o depósito", 400, |b| b.kpa_at("0Z3", "1") > 590.0);
    b.run(20);
    assert_eq!(b.stroke("1A1"), 0, "sem a válvula de arranque nada anda");
    assert_eq!(b.kpa_at("0P1", "1"), 0.0);

    b.switch("0Z6", true);
    b.run_until("avançar", 200, |b| b.stroke("1A1") == 1000);
    b.run(100);
    assert!(
        (b.kpa_at("0P1", "1") - 500.0).abs() < 3.0,
        "0,5 MPa na rede"
    );
    b.switch("1S1", false);
    b.run_until("recuar", 200, |b| b.stroke("1A1") == 0);
    b.switch("0Z6", false);
    b.run_until("esvaziar a rede", 200, |b| b.kpa_at("0P1", "1") < 5.0);
}

#[test]
fn o_ciclo_pneumatico_anda_so_com_ar() {
    let mut b = example("../../Projetos/Ciclo Pneumático.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    b.run(20);
    assert_eq!(b.stroke("1A1"), 0);
    assert!(b.active("1S1"), "a haste recuada carrega no rolete");

    b.press("1S3");
    b.run(2);
    b.release("1S3");
    b.run_until("avançar", 50, |b| b.stroke("1A1") > 940);
    b.run_until("recuar sozinho", 50, |b| b.stroke("1A1") == 0);
    b.run(20);
    assert_eq!(b.stroke("1A1"), 0, "ciclo único: fica parado em casa");

    b.switch("1S4", true);
    for _ in 0..3 {
        b.run_until("avançar em contínuo", 50, |b| b.stroke("1A1") > 940);
        b.run_until("recuar em contínuo", 50, |b| b.stroke("1A1") < 60);
    }
    b.switch("1S4", false);
    b.run(40);
    assert_eq!(b.stroke("1A1"), 0, "acaba o ciclo e para");
}

/// Os valores vêm de uma conta à parte com o circuito todo: ISO 6358, em passos de 2 µs.
#[test]
fn o_deposito_enche_e_esvazia_no_tempo_da_conta() {
    let mut b = example("../../Projetos/Encher e Esvaziar um Depósito.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    b.tick_ms = 10;
    b.run_ms(1000);
    near("rede", b.gauge_at("0P1", "1"), 400.0, 1.0);

    b.switch("2S1", true);
    b.run_ms(1000);
    near(
        "rede com o bocal a soprar",
        b.gauge_at("0P1", "1"),
        377.3,
        0.5,
    );
    b.switch("2S1", false);
    b.run_ms(1000);
    near("rede outra vez parada", b.gauge_at("0P1", "1"), 400.0, 1.0);

    b.switch("1S1", true);
    let mut before = 0;
    for (ms, kpa) in [(1250, 100.0), (2562, 200.0), (4122, 300.0)] {
        b.run_ms(ms - before);
        before = ms;
        near("a encher", b.gauge_at("1P1", "1"), kpa, 4.0);
    }
    b.run_ms(8000);
    near("cheio", b.gauge_at("1P1", "1"), 400.0, 1.0);
    b.switch("1S1", false);
    b.run_ms(1364);
    near("a esvaziar", b.gauge_at("1P1", "1"), 200.0, 5.0);
    b.run_ms(1122);
    near("a esvaziar", b.gauge_at("1P1", "1"), 100.0, 5.0);
}

/// Os quatro módulos, um de cada vez: descer, agarrar, subir, e largar à espera do botão.
#[test]
fn a_ventosa_pega_levanta_e_larga() {
    let mut b = example("../../Projetos/Pegar e Largar com Vácuo.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    let start = |b: &mut Bench| {
        b.press("1S3");
        b.run_ms(200);
        b.release("1S3");
    };
    b.run_ms(2000);
    assert!(b.active("1K4"), "à espera do botão");
    for _ in 0..2 {
        start(&mut b);
        b.run_until("descer", 60, |b| b.active("1K1") && b.stroke("1A1") > 990);
        assert!(!b.active("2U1"));
        b.run_until("agarrar", 40, |b| b.active("1K2") && b.active("2U1"));
        b.run_until("mandar subir", 40, |b| b.active("1K3") && !b.active("1K2"));
        b.run_until("subir", 80, |b| b.stroke("1A1") == 0);
        assert!(b.active("2U1"), "a peça veio agarrada");
        b.run_until("largar", 40, |b| b.active("1K4") && !b.active("2U1"));
        b.run_ms(1000);
        assert!(!b.active("1K3") && b.stroke("1A1") == 0, "fica à espera");
    }
    // Sem peça não se faz vácuo: espera em baixo, até o rearme o levar ao último passo.
    b.press("2U1");
    b.release("2U1");
    start(&mut b);
    b.run_ms(8000);
    assert!(b.active("1K2") && !b.active("1K3"), "sem vácuo não segue");
    assert_eq!(b.stroke("1A1"), 1000);
    b.press("0S1");
    b.run_ms(500);
    b.release("0S1");
    b.run_ms(500);
    assert!(b.active("1K4") && !b.active("1K2"), "rearmado");
}

/// O que o caudalímetro soma é o ar que fica na câmara, e o manómetro diferencial diz quem empurra.
#[test]
fn os_medidores_explicam_o_cilindro_e_o_motor() {
    use rustsimu_core::editing::properties::Change;
    use rustsimu_core::symbols::params::actuators::{LEAK_1, LEAK_1_RATE};
    let mut b = example("../../Projetos/Medir um Cilindro e um Motor.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    let across = |b: &Bench| b.gauge_at("1P2", "1") - b.gauge_at("1P2", "2");
    b.tick_ms = 10;
    b.run_ms(1500);
    near("recuado", across(&b), -400.0, 1.0);

    b.switch("1S1", true);
    let mut litres = 0.0;
    for _ in 0..400 {
        b.run_ms(10);
        litres += b.lpm_at("1P1", "1") / 6000.0;
        if b.stroke("1A1") < 900 && b.stroke("1A1") > 50 {
            let push = across(&b);
            assert!(
                push > 0.0 && push < 300.0,
                "a andar basta uma parte: {push}"
            );
        }
    }
    assert_eq!(b.stroke("1A1"), 1000);
    near("avançado", across(&b), 400.0, 1.0);
    // 20 mm de diâmetro e 500 mm de curso são 157 ml, que a 5 bar absolutos levam 0,785 l; os 10 ml
    // do tubo e os cantos levam o resto.
    near("ar de um avanço", litres, 0.785, 0.08);
    near("parado não gasta", b.lpm_at("1P1", "1"), 0.0, 0.05);

    // O caudalímetro só volta a zero se nada fugir: 10 l/min por bar, a 5 bar absolutos.
    b.change("1A1", Change::Fault(LEAK_1, true));
    b.change("1A1", Change::Param(LEAK_1_RATE, "2".into()));
    b.run_ms(1000);
    near("fuga", b.lpm_at("1P1", "1"), 10.0, 0.3);

    // 0,1 l por volta a 5 bar absolutos, a 20,3 rpm: dois terços do que daria com 6 bar.
    b.switch("2S1", true);
    b.run_ms(3000);
    near("motor", b.lpm_at("2P1", "1"), 10.13, 0.3);
    assert!(b.active("2M1"));
}

/// O óleo guardado faz o avanço que a bomba sozinha não consegue.
#[test]
fn o_acumulador_da_o_avanco_rapido() {
    let mut b = example("../../Projetos/Central de Óleo com Acumulador.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    b.tick_ms = 20;
    b.run_ms(2000);
    let stroke = |b: &mut Bench, on: bool, end: u64| {
        b.switch("1V1", on);
        let ticks = (1..1000).find(|_| {
            b.run(1);
            b.stroke("1A1") == end
        });
        ticks.expect("chega ao fim") as f64 * 0.02
    };
    // 40 mm de diâmetro e 200 mm de curso são 251 cm³; do lado da haste, de 25 mm, são 153 cm³. A
    // bomba dá 2,32 l/min, menos 0,1 de fuga.
    near(
        "avanço só com a bomba",
        stroke(&mut b, true, 1000),
        6.7,
        0.3,
    );
    near("recuo só com a bomba", stroke(&mut b, false, 0), 4.0, 0.2);
    assert_eq!(b.oil_in("0Z1"), 0.0, "isolado, o acumulador não enche");

    // Com 1 l de gás a 30 bar, a 60 bar há 38 % do volume em óleo.
    b.switch("0Z1", true);
    b.run_ms(15_000);
    let full = b.oil_in("0Z1");
    near("cheio", full, 387.0, 10.0);
    let seconds = stroke(&mut b, true, 1000);
    assert!(seconds < 1.0, "avanço em {seconds} s");
    let pumped = 2.25 / 60.0 * 1000.0 * seconds;
    near("o que deu", full - b.oil_in("0Z1"), 251.3 - pumped, 5.0);
}

/// Um cilindro só anda quando a haste do outro chega à ponta e carrega no apalpador.
#[test]
fn fixa_prensa_e_volta_pela_ordem_contraria() {
    let mut b = example("../../Projetos/Fixar e Prensar em Sequência.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    b.tick_ms = 20;
    b.run_ms(1000);
    assert_eq!((b.stroke("1A1"), b.stroke("2A1")), (0, 0));
    assert!(b.oil_bar("0P1", "P") < 2.0, "no centro a bomba descarrega");

    // Quanto demora este a chegar a `end`, com o outro parado em `other`.
    let moves = |b: &mut Bench, (tag, end): (&str, u64), (still, other): (&str, u64)| {
        let ticks = (1..1000).find(|_| {
            b.run(1);
            assert!(b.stroke(still).abs_diff(other) < 30, "{still} mexeu-se");
            b.stroke(tag) == end
        });
        ticks.expect("chega ao fim") as f64 * 0.02
    };
    // Os mesmos cilindros e a mesma bomba da central com acumulador: 251 cm³ a avançar e 153 cm³
    // a recuar, com 2,22 l/min.
    b.switch("1V1", true);
    near("fixar", moves(&mut b, ("1A1", 1000), ("2A1", 0)), 6.8, 0.3);
    near(
        "prensar",
        moves(&mut b, ("2A1", 1000), ("1A1", 1000)),
        6.8,
        0.3,
    );
    b.switch("1V1", false);
    b.run_ms(1000);
    assert_eq!(
        (b.stroke("1A1"), b.stroke("2A1")),
        (1000, 1000),
        "no centro"
    );
    b.switch("1V1", true);
    near("recuar", moves(&mut b, ("2A1", 0), ("1A1", 1000)), 4.1, 0.3);
    near("soltar", moves(&mut b, ("1A1", 0), ("2A1", 0)), 4.1, 0.3);
}

/// A redutora segura a peça a 20 bar enquanto a linha sobe para prensar, e a sequência só deixa
/// prensar depois de fixar.
#[test]
fn fixa_a_pressao_reduzida_enquanto_prensa() {
    let mut b = example("../../Projetos/Fixar com Pressão Reduzida.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    b.tick_ms = 20;
    b.run_ms(1000);
    assert_eq!((b.stroke("1A1"), b.stroke("2A1")), (0, 0));

    // 251 cm³ a 2,3 l/min; a carga de fixar são 10 bar, e a sequência só abre a 30.
    b.switch("1V1", true);
    b.run_ms(3000);
    assert!((400..500).contains(&b.stroke("1A1")), "a fixar");
    assert_eq!(b.stroke("2A1"), 0, "ainda não prensa");
    near("a encostar", b.oil_bar("1M1", "1"), 10.2, 0.3);
    b.run_ms(5500);
    assert_eq!(b.stroke("1A1"), 1000, "fixada");
    assert!((200..500).contains(&b.stroke("2A1")), "a prensar");
    near("a fixar", b.oil_bar("1M1", "1"), 20.0, 0.2);
    near("na linha", b.oil_bar("0M1", "1"), 33.0, 0.5);
    b.run_ms(6000);
    assert_eq!(b.stroke("2A1"), 1000, "prensada");
    near("a fixar", b.oil_bar("1M1", "1"), 20.0, 0.2);
    assert!(b.oil_bar("0M1", "1") > 60.0, "a linha na limitadora");

    b.switch("1V1", false);
    b.run_ms(12_000);
    assert_eq!((b.stroke("1A1"), b.stroke("2A1")), (0, 0));
}

/// Com o divisor, dois cilindros com cargas diferentes avançam a par. Com a válvula que lhe dá a
/// volta aberta, o óleo vai todo para o de menos carga, e só depois anda o outro.
#[test]
fn o_divisor_faz_andar_dois_cilindros_a_par() {
    let mut b = example("../../Projetos/Dois Cilindros a Par.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    b.tick_ms = 20;
    let now = |b: &Bench| [b.stroke("1A1"), b.stroke("2A1")];

    // Cada um leva 251 cm³: os dois, a 2,2 l/min, 13,7 s.
    b.switch("0V1", true);
    b.run_ms(6000);
    let [light, heavy] = now(&b);
    assert!((800..950).contains(&light), "sem o divisor: {light}");
    assert_eq!(heavy, 0, "o de mais carga ainda não saiu");
    b.run_ms(9000);
    assert_eq!(now(&b), [1000, 1000]);

    b.switch("0V1", false);
    b.run_ms(10_000);
    assert_eq!(now(&b), [0, 0]);

    b.switch("0V3", true);
    b.switch("0V1", true);
    for _ in 0..6 {
        b.run_ms(2000);
        let [light, heavy] = now(&b);
        assert!(
            light > 100 && light.abs_diff(heavy) <= 15,
            "{light} {heavy}"
        );
    }
    b.run_ms(3000);
    assert_eq!(now(&b), [1000, 1000]);
    b.switch("0V1", false);
    b.run_ms(10_000);
    assert_eq!(now(&b), [0, 0]);
}

/// A garra só deixa girar com a peça agarrada, e só volta depois de a largar.
#[test]
fn a_garra_agarra_vira_e_larga() {
    use rustsimu_core::editing::properties::Change;
    use rustsimu_core::symbols::params::native::HELD_WIDTH;
    let mut b = example("../../Projetos/Agarrar e Virar uma Peça.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &b.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    let at = |b: &Bench, tag: &str| {
        let (sheet, id) = b.id_of(tag);
        b.pages[sheet].doc.sim.get(id).actuator_pos_permille
    };
    let now = |b: &Bench| (at(b, "1A1"), at(b, "2A1"));
    b.tick_ms = 50;
    b.run_ms(1000);
    assert_eq!(now(&b), (0, 0));
    // Os 40 dos 60 mm que a peça deixa fechar; o relé espera um segundo antes de virar.
    b.switch("1S0", true);
    b.run_ms(1200);
    assert_eq!(now(&b), (667, 0), "agarrada");
    b.run_ms(2000);
    assert_eq!(now(&b), (667, 1000), "virada");
    b.switch("1S0", false);
    b.run_ms(400);
    assert!(
        at(&b, "2A1") == 1000 && at(&b, "1A1") < 667,
        "larga primeiro"
    );
    b.run_ms(2000);
    assert_eq!(now(&b), (0, 0));

    // Sem peça os mordentes fecham-se de todo, e não vira.
    b.change("1A1", Change::Param(HELD_WIDTH, "0".into()));
    b.switch("1S0", true);
    b.run_ms(5000);
    assert_eq!(now(&b), (1000, 0));
}

#[test]
fn projeto_de_teste_dos_cilindros_move_e_pinta_as_camaras() {
    use rustsimu_core::symbols::pneu::cilindro::camaras;
    let mut b = example("tests/fixtures/projetos/Teste Cilindros Pneumáticos.toml");
    let zones = |b: &Bench, tag: &str| {
        let doc = &b.pages[0].doc;
        let item = doc.items.iter().find(|i| i.tag == tag).unwrap();
        camaras(item, &doc.sim)
    };
    b.run(40);
    for tag in ["1A1", "2A1", "3A1"] {
        assert_eq!(b.stroke(tag), 0, "{tag} começa recuado");
    }
    let rest = zones(&b, "2A1");
    assert_eq!(rest.len(), 3, "avanço, e retorno dos dois lados da haste");
    assert_ne!(rest[0].cor, rest[1].cor, "uma escapa e a outra tem pressão");

    for valve in ["1S1", "2S1", "3S1"] {
        b.switch(valve, true);
    }
    b.run_until("avançar", 50, |b| b.stroke("2A1") == 1000);
    assert!(b.stroke("3A1") < 700, "o avanço regulado é mais lento");
    b.run_until("avançar devagar", 200, |b| b.stroke("3A1") == 1000);
    assert_eq!(b.stroke("1A1"), 1000);
    b.run(30);
    let out = zones(&b, "2A1");
    assert_eq!(out[0].cor, rest[1].cor, "a pressão passou para o avanço");
    assert!(out[0].area[2] > rest[0].area[2], "a câmara cresceu");
    assert_eq!(zones(&b, "1A1").len(), 1, "a mola não tem ar");

    for valve in ["1S1", "2S1", "3S1"] {
        b.switch(valve, false);
    }
    for tag in ["1A1", "2A1", "3A1"] {
        b.run_until("recuar", 50, |b| b.stroke(tag) == 0);
    }
}

#[test]
fn exemplo_eletro_hidraulico_faz_o_ciclo_completo() {
    let mut b = example("../../Projetos/Prensa Eletro-hidráulica.json");
    b.switch("-Q1", true);
    b.switch("-S2", true);
    b.run(10);
    assert_eq!(b.stroke("-A1"), 0, "sem bomba a prensa não anda");
    b.switch("-S2", false);

    b.switch("-S1", true);
    b.run(2);
    b.switch("-S1", false);
    b.run(2);
    assert!(b.active("-M1"), "o motor auto-alimenta-se");
    assert!(b.active("-P1"), "a bomba roda com o motor da outra folha");
    assert_eq!(b.stroke("-A1"), 0, "ao centro o óleo volta ao tanque");

    b.switch("-S2", true);
    b.run(1);
    b.switch("-S2", false);
    b.run_until("avançar até ao fim", 100, |b| b.stroke("-A1") > 990);
    b.run_until("pressostato inverter", 20, |b| b.active("-Y2"));
    assert!(!b.active("-Y1"));
    b.run_until("recuar até ao fim de curso", 60, |b| b.active("-S3"));
    b.run(10);
    assert!(!b.active("-Y2") && !b.active("-Y1"), "volta ao centro");
    assert!(b.active("-M1"), "a bomba continua a rodar em vazio");
}

#[test]
fn exemplos_sobrevivem_a_gravar_em_todos_os_formatos_nativos() {
    let dir = Pasta::nova();
    for name in [
        "Ciclo Eletropneumático.json",
        "Agarrar e Virar uma Peça.toml",
        "Central de Ar Comprimido.toml",
        "Central de Óleo com Acumulador.toml",
        "Ciclo Pneumático.toml",
        "Encher e Esvaziar um Depósito.toml",
        "Fixar e Prensar em Sequência.toml",
        "Medir um Cilindro e um Motor.toml",
        "Pegar e Largar com Vácuo.toml",
        "Prensa Eletro-hidráulica.json",
    ] {
        let pages = example(&format!("../../Projetos/{name}")).pages;
        for ext in ["json", "toml", "qet"] {
            let path = dir.join(format!("copia.{ext}"));
            io::save_project(&path, &pages, 0).unwrap();
            let back = io::load_project(&path).unwrap().pages;
            assert_eq!(back.len(), pages.len(), "{name} em {ext}");
            for (old, new) in pages.iter().zip(&back) {
                for item in &old.doc.items {
                    if item.is_wire() || item.is_junction() {
                        continue;
                    }
                    let same = new
                        .doc
                        .items
                        .iter()
                        .find(|i| i.tag == item.tag && (i.x1, i.y1) == (item.x1, item.y1))
                        .unwrap_or_else(|| panic!("{} perdida em {ext}", item.tag));
                    assert_eq!(same.fluid_links(), item.fluid_links(), "{ext}");
                    assert_eq!(same.value, item.value, "{} em {ext}", item.tag);
                    assert_eq!(same.symbol_id, item.symbol_id, "{} em {ext}", item.tag);
                }
            }
        }
    }
}

#[test]
fn exportar_para_cad_avisa_das_pecas_de_oleo() {
    let b = example("../../Projetos/Prensa Eletro-hidráulica.json");
    let report = rustsimu_core::files::conversion::for_cad_export_in(
        Default::default(),
        &b.pages[0].doc,
        2,
        false,
    );
    for tag in ["-A1", "-V1", "-P1", "-T1"] {
        assert!(
            report
                .dropped
                .iter()
                .any(|l| l.starts_with(&format!("{tag}:"))),
            "{tag} em {:?}",
            report.dropped
        );
    }
    assert_eq!(report.notes.len(), 1, "{report:?}");
}
