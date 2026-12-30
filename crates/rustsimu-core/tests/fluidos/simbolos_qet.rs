//! Os símbolos hidráulicos do QElectroTech também trabalham.

use crate::bancada::{Bench, SOLENOID, SWITCH};
use rustsimu_core::symbols::pneu::hidraulica as h;

/// Bomba, limitadora e reservatórios; a válvula e o atuador ficam a cargo de cada teste.
fn qet_supply(b: &mut Bench) {
    b.qet("pipings_under_level", "T1", (0, 300), "");
    b.qet("pipings_under_level", "T2", (200, 303), "");
    b.qet("hydraulic_pump_1", "P1", (0, 250), "");
    b.set_value("P1", "10 l/min");
    b.part_on(0, h::LIMITADORA, "V9", (90, 250), ["", ""]);
    b.tube_on(0, ("P1", "S"), ("T1", "T"));
    b.tube_on(0, ("V9", "T"), ("T2", "T"));
    b.tube_on(0, ("P1", "P"), ("V9", "P"));
}

#[test]
fn circuito_so_com_simbolos_do_qelectrotech_avanca_e_recua() {
    for (valve, cylinder, rest) in [
        ("control_valve_4-2", "double_acting_cylinders_right", 0),
        ("control_valve_4-2", "double_acting_cylinders_left", 0),
        ("control_valve_4-2", "hydraulic_cylinder_1", 0),
        ("control_valve_4-2", "hydraulic_cylinder_2", 0),
        // Sem recuo: em repouso uma fecha as vias e a outra deixa a bomba em circulação.
        (
            "control_valve_center_open_4-2",
            "hydraulic_cylinder_2",
            1000,
        ),
    ] {
        let mut b = Bench::new(1);
        qet_supply(&mut b);
        b.qet(valve, "1V1", (60, 120), "");
        b.qet(cylinder, "1A1", (60, 20), "");
        b.qet("filter", "Z1", (130, 203), "");
        b.tube_on(0, ("P1", "P"), ("1V1", "P"));
        b.tube_on(0, ("1V1", "T"), ("Z1", "1"));
        b.tube_on(0, ("Z1", "2"), ("T2", "T"));
        b.tube_on(0, ("1V1", "A"), ("1A1", "A"));
        b.tube_on(0, ("1V1", "B"), ("1A1", "B"));
        b.branch_on(0, 400, (SWITCH, "SA"), (SOLENOID, "1Y1"));
        b.run(10);
        assert_eq!(b.stroke("1A1"), 0, "{valve} {cylinder}");
        b.switch("SA", true);
        b.run_until("avançar", 80, |b| b.stroke("1A1") == 1000);
        b.switch("SA", false);
        b.run(60);
        assert_eq!(b.stroke("1A1"), rest, "{valve} {cylinder}");
    }
}

#[test]
fn valvulas_de_tres_vias_do_qelectrotech_movem_um_simples_efeito() {
    for (valve, normally_open) in [
        ("control_valve_3-2", true),
        ("control_valve_3-2_2", false),
        ("three-way_valve_-_manual", false),
        ("three-way_valve-control_electromagnetic", false),
    ] {
        let mut b = Bench::new(1);
        qet_supply(&mut b);
        b.qet(valve, "1V1", (60, 120), "YA");
        b.qet(
            "single_acting_cylinder_-_returned_by_spring",
            "1A1",
            (60, 20),
            "",
        );
        b.tube_on(0, ("P1", "P"), ("1V1", "P"));
        b.tube_on(0, ("1V1", "T"), ("T2", "T"));
        b.tube_on(0, ("1V1", "A"), ("1A1", "A"));
        b.branch_on(0, 400, (SWITCH, "SA"), (SOLENOID, "YA"));
        let command = if valve.contains("manual") {
            "1V1"
        } else {
            "SA"
        };
        let (off, on) = if normally_open { (1000, 0) } else { (0, 1000) };
        b.run(40);
        assert_eq!(b.stroke("1A1"), off, "{valve} em repouso");
        b.switch(command, true);
        b.run(40);
        assert_eq!(b.stroke("1A1"), on, "{valve} acionada");
    }
}

#[test]
fn valvulas_de_duas_vias_do_qelectrotech_cortam_a_linha() {
    // Nas 2/2 de caixa dupla, tanto faz usar os bornes de uma caixa como os da outra.
    for (valve, ports, open_at_rest) in [
        ("control_valve_normally_closed_2-2", ("P", "A"), false),
        ("control_valve_normally_closed_2-2", ("P'", "A'"), false),
        ("control_valve_normally_open_2-2", ("P", "A"), true),
        ("valve_-_electromagnetic_control", ("P", "A"), false),
        ("valve_-_manual", ("P", "A"), false),
    ] {
        let mut b = Bench::new(1);
        qet_supply(&mut b);
        b.qet(valve, "1V1", (60, 120), "YA");
        b.qet("hydraulic_motor_2", "MH1", (200, 60), "");
        b.tube_on(0, ("P1", "P"), ("1V1", ports.0));
        b.tube_on(0, ("1V1", ports.1), ("MH1", "A"));
        b.tube_on(0, ("MH1", "B"), ("T2", "T"));
        b.branch_on(0, 400, (SWITCH, "SA"), (SOLENOID, "YA"));
        let command = if valve.contains("manual") {
            "1V1"
        } else {
            "SA"
        };
        b.run(10);
        assert_eq!(b.active("MH1"), open_at_rest, "{valve} em repouso");
        b.switch(command, true);
        b.run(10);
        assert_eq!(b.active("MH1"), !open_at_rest, "{valve} acionada");
    }
}
