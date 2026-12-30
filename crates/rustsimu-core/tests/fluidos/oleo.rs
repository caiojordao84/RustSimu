//! Circuitos de óleo: bombas, válvulas, atuadores, acumuladores e pressostatos.

use crate::bancada::{bancada_de_oleo, press, Bench, CONTACT_NO, LAMP, SOLENOID, SWITCH};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::SchematicItem;
use rustsimu_core::symbols::params::oil_supply::RESISTANCE;
use rustsimu_core::symbols::pneu::hidraulica as h;

const LIMIT_NO: i32 = 8012;

#[test]
fn par2_roda_nos_dois_lados_e_para_ao_fechar_o_centro() {
    let mut b = Bench::new(1);
    b.part_on(0, "PPE1", "F1", (60, 120), ["", ""]);
    b.part_on(0, "PVWE5", "1V1", (60, 84), ["YA", "YB"]);
    b.part_on(0, "PAR2", "M1", (60, 12), ["", ""]);
    b.tube_on(0, ("F1", "1"), ("1V1", "1"));
    b.tube_on(0, ("1V1", "4"), ("M1", "1"));
    b.tube_on(0, ("1V1", "2"), ("M1", "2"));
    b.branch_on(0, 300, (SWITCH, "SA"), (SOLENOID, "YA"));
    b.branch_on(0, 340, (SWITCH, "SB"), (SOLENOID, "YB"));
    for (a, b_ativo) in [
        (false, false),
        (true, false),
        (false, false),
        (false, true),
        (false, false),
    ] {
        b.switch("SA", a);
        b.switch("SB", b_ativo);
        // No centro fechado, o motor ainda gasta o ar que ficou nos tubos.
        b.run(25);
        assert_eq!(b.active("M1"), a || b_ativo, "YA={a} YB={b_ativo}");
    }
}

#[test]
fn hmoto_inverte_com_a_4_3_e_para_sem_vazao() {
    use fluidos::oleo::PecaOleo;
    let mut b = Bench::new(1);
    bancada_de_oleo(
        &mut b,
        h::VALVULA_43_FECHADO,
        ["YA", "YB"],
        h::MOTOR,
        ["", ""],
    );
    // Com a resistência da ficha, a carga e as duas passagens pediam mais do que a limitadora dá.
    let little = Change::Param(RESISTANCE, "0.01".into());
    b.change("1V1", little);
    b.branch_on(0, 300, (SWITCH, "SA"), (SOLENOID, "YA"));
    b.branch_on(0, 340, (SWITCH, "SB"), (SOLENOID, "YB"));
    let (_, id) = b.id_of("1A1");
    for sentido in [0, 1, -1, 0] {
        b.switch("SA", sentido > 0);
        b.switch("SB", sentido < 0);
        b.run(3);
        let sim = &b.pages[0].doc.sim;
        assert_eq!(sim.get(id).motor_dir, sentido);
        assert_eq!(sim.is_active(id), sentido != 0);
        let Some(PecaOleo::Rotativa { velocidade, .. }) = sim.fluids.peca_oleo(id as u32) else {
            panic!("motor de óleo ausente");
        };
        let rpm = (velocidade * 60.0 / std::f64::consts::TAU).abs().round() as i32;
        // 10 l/min num motor de 10 cm³ dão 1000 rpm; a 30 bar o óleo ocupa 0,2 % menos.
        let certo = if sentido == 0 { 0..=0 } else { 995..=1000 };
        assert!(certo.contains(&rpm), "{rpm} rpm");
    }
}

#[test]
fn valvula_4_3_segue_os_solenoides_e_para_ao_centro() {
    let mut b = Bench::new(1);
    press(&mut b, h::VALVULA_43_FECHADO, ["YA", "YB"], ["", ""]);
    b.branch_on(0, 300, (SWITCH, "SA"), (SOLENOID, "YA"));
    b.branch_on(0, 340, (SWITCH, "SB"), (SOLENOID, "YB"));
    b.run(5);
    assert_eq!(b.stroke("1A1"), 0);
    b.switch("SA", true);
    b.run(8);
    b.switch("SA", false);
    b.run(2);
    let middle = b.stroke("1A1");
    assert!(middle > 0 && middle < 1000, "curso {middle}");
    b.run(20);
    assert_eq!(b.stroke("1A1"), middle, "o centro fechado segura a carga");
    b.switch("SA", true);
    b.switch("SB", true);
    b.run(10);
    assert_eq!(b.stroke("1A1"), middle, "as duas bobinas anulam-se");
    b.switch("SA", false);
    b.run_until("recuar", 80, |b| b.stroke("1A1") == 0);
}

#[test]
fn valvulas_de_oleo_deduzem_a_bobina_pelo_nome() {
    let mut b = Bench::new(1);
    press(&mut b, h::VALVULA_43_CIRCULACAO, ["", ""], ["", ""]);
    b.branch_on(0, 300, (SWITCH, "SA"), (SOLENOID, "1Y1A"));
    b.switch("SA", true);
    b.run_until("avançar", 80, |b| b.stroke("1A1") == 1000);

    let mut b = Bench::new(1);
    press(&mut b, h::VALVULA_42_SOLENOIDE, ["", ""], ["", ""]);
    b.branch_on(0, 300, (SWITCH, "SA"), (SOLENOID, "1Y1"));
    b.switch("SA", true);
    b.run_until("avançar", 80, |b| b.stroke("1A1") == 1000);
    b.switch("SA", false);
    b.run_until("a mola inverte", 80, |b| b.stroke("1A1") == 0);
}

#[test]
fn fins_de_curso_deduzidos_e_explicitos_noutra_folha() {
    for (links, switches) in [(["", ""], ["1S1", "1S2"]), (["XYZ", "ABC"], ["XYZ", "ABC"])] {
        let mut b = Bench::new(2);
        press(&mut b, h::VALVULA_42_ALAVANCA, ["", ""], links);
        b.branch_on(1, 300, (LIMIT_NO, switches[0]), (LAMP, "H1"));
        b.branch_on(1, 340, (LIMIT_NO, switches[1]), (LAMP, "H2"));
        b.run(3);
        assert!(b.active("H1") && !b.active("H2"), "recuado {switches:?}");
        b.switch("1V1", true);
        b.run(10);
        assert!(!b.active("H1") && !b.active("H2"), "a meio {switches:?}");
        b.run_until("avançar", 80, |b| b.stroke("1A1") == 1000);
        b.run(2);
        assert!(!b.active("H1") && b.active("H2"), "avançado {switches:?}");
    }
}

#[test]
fn pressostato_fecha_o_contacto_da_mesma_tag_noutra_folha() {
    let mut b = Bench::new(2);
    press(&mut b, h::VALVULA_42_ALAVANCA, ["", ""], ["", ""]);
    b.part_on(0, h::PRESSOSTATO, "B1", (-60, 60), ["", ""]);
    b.tube_on(0, ("1V1", "A"), ("B1", "1"));
    b.branch_on(1, 300, (CONTACT_NO, "B1"), (LAMP, "H1"));
    b.set_value("B1", "40 bar");
    b.switch("1V1", true);
    b.run(10);
    assert!(!b.active("H1"), "a andar a pressão é a da carga");
    b.run_until("encostar", 80, |b| b.stroke("1A1") == 1000);
    b.run(3);
    assert!(b.active("H1"), "encostado sobe à limitadora");
    b.switch("1V1", false);
    b.run(5);
    assert!(!b.active("H1"));
}

#[test]
fn acumulador_segura_a_pressao_entre_arranques_da_bomba() {
    // Circuito clássico: pressostato e acumulador depois da retenção, centro fechado.
    let mut b = Bench::new(1);
    b.part_on(0, h::RESERVATORIO, "T1", (0, 200), ["", ""]);
    b.part_on(0, h::RESERVATORIO, "T2", (90, 203), ["", ""]);
    b.part_on(0, h::BOMBA, "P1", (0, 150), ["M1", ""]);
    b.part_on(0, h::LIMITADORA, "V9", (90, 153), ["", ""]);
    b.part_on(0, h::RETENCAO, "V2", (0, 120), ["", ""]);
    b.part_on(0, h::ACUMULADOR, "Z1", (60, 100), ["", ""]);
    b.part_on(0, h::PRESSOSTATO, "B1", (120, 90), ["", ""]);
    b.tube_on(0, ("P1", "S"), ("T1", "T"));
    b.tube_on(0, ("V9", "T"), ("T2", "T"));
    b.tube_on(0, ("P1", "P"), ("V9", "P"));
    b.tube_on(0, ("P1", "P"), ("V2", "1"));
    b.tube_on(0, ("V2", "2"), ("Z1", "1"));
    b.tube_on(0, ("V2", "2"), ("B1", "1"));
    let motor = SchematicItem::new_wire(b.doc(0).next_id(), 1000, 900, 900, 0, 0);
    let motor_id = motor.id;
    b.doc(0).items.push(motor);
    b.doc(0).items.last_mut().unwrap().tag = "M1".into();
    b.run(30);
    assert!(!b.active("B1"), "motor parado, sem pressão");

    for item in &mut b.doc(0).items {
        if item.tag == "P1" {
            item.set_fluid_links("", "");
        }
    }
    b.run_until("o pressostato fechar a 40 bar", 60, |b| b.active("B1"));
    for item in &mut b.doc(0).items {
        if item.tag == "P1" {
            item.set_fluid_links("M1", "");
        }
    }
    assert!(!b.pages[0].doc.sim.is_active(motor_id));
    b.run(100);
    assert!(b.active("B1"), "o acumulador mantém a pressão");
    assert!(b.stroke("Z1") > 200, "enchimento {}", b.stroke("Z1"));
}
