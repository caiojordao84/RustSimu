//! As válvulas direcionais de óleo (FS152 a FS176).
//!
//! Cada uma descreve-se numa tabela: que vias se juntam em cada posição, quem a comanda e onde tem
//! molas. O que se deve medir em cada via vem da conta de `circuito.rs`, que procura as pressões em
//! que o óleo que entra em cada ponto é o que sai.

mod circuito;
mod ensaios;
mod folha;
mod outros;

use circuito::{By, Valve};

type Joined = &'static [(&'static str, &'static str)];

/// As passagens de quatro vias.
const ACROSS: Joined = &[("P", "B"), ("A", "T")];
const STRAIGHT: Joined = &[("P", "A"), ("B", "T")];
const SHUT: Joined = &[];
const FLOATING: Joined = &[("A", "T"), ("B", "T")];
const BYPASS: Joined = &[("P", "T")];

/// Um comando à esquerda e a mola à direita.
const fn spring_return(
    class: &'static str,
    ports: [&'static [&'static str]; 2],
    by: By,
    positions: &'static [Joined],
) -> Valve {
    Valve {
        class,
        inlets: ports[0],
        outlets: ports[1],
        positions,
        by: [Some(by), None],
        springs: [false, true],
    }
}

/// As vias que se alimentam no primeiro ensaio, e as que se alimentam no segundo.
const TWO: [&[&str]; 2] = [&["P"], &["A"]];
const THREE: [&[&str]; 2] = [&["P", "T"], &["A"]];
const FOUR: [&[&str]; 2] = [&["P", "T"], &["A", "B"]];

const fn four_ways(class: &'static str, by: By, positions: &'static [Joined]) -> Valve {
    spring_return(class, FOUR, by, positions)
}

const fn three_positions(class: &'static str, positions: &'static [Joined]) -> Valve {
    Valve {
        by: [Some(By::Coil), Some(By::Coil)],
        springs: [true, true],
        ..four_ways(class, By::Coil, positions)
    }
}

const fn notched(class: &'static str, positions: &'static [Joined]) -> Valve {
    Valve {
        by: [Some(By::Notch), Some(By::Notch)],
        springs: [false, false],
        ..four_ways(class, By::Notch, positions)
    }
}

/// FS152.
#[test]
fn configuravel_de_2_vias() {
    let class = "VALV:M=OL;V=2;C=1-2/X;I=1;E=EL:SOL;D=MOLA;Q=20";
    spring_return(class, TWO, By::Coil, &[&[("P", "A")], SHUT]).prove();
}

/// FS153.
#[test]
fn configuravel_de_3_vias() {
    let class = "VALV:M=OL;V=3;C=1-2/2-3;I=1;E=EL:SOL;D=MOLA;Q=20";
    let positions: &[Joined] = &[&[("P", "A")], &[("A", "T")]];
    spring_return(class, THREE, By::Coil, positions).prove();
}

/// FS154. De duas, de três e de quatro posições, e com os outros comandos que se lhe podem dar.
#[test]
fn configuravel_de_4_vias() {
    let two = "VALV:M=OL;V=4;C=1-4.2-3/1-2.4-3;I=1;E=EL:SOL;D=MOLA;Q=20";
    four_ways(two, By::Coil, &[STRAIGHT, ACROSS]).prove();
    let three = "VALV:M=OL;V=4;C=1-4.2-3/X/1-2.4-3;I=1;E=MOLA+EL:SOL;D=MOLA+EL:SOL;Q=20";
    three_positions(three, &[STRAIGHT, SHUT, ACROSS]).prove();
    outros::four_positions();
    outros::piloted();
    outros::pilot_operated();
}

/// FS155.
#[test]
fn configuravel_de_5_vias() {
    let class = "VALV:M=OL;V=5;C=1-4.2-3/1-2.4-5;I=1;E=EL:SOL;D=MOLA;Q=20";
    let positions: &[Joined] = &[&[("1", "4"), ("2", "3")], &[("1", "2"), ("4", "5")]];
    spring_return(class, [&["1", "3", "5"], &["4", "2"]], By::Coil, positions).prove();
}

/// FS156. Três entradas cruzadas com três saídas.
#[test]
fn configuravel_de_6_vias() {
    let class = "VALV:M=OL;V=6;C=1-2.3-4.5-6/1-4.3-2.5-6;I=1;E=EL:SOL;D=MOLA;Q=20";
    let positions: &[Joined] = &[
        &[("1", "2"), ("3", "4"), ("5", "6")],
        &[("1", "4"), ("3", "2"), ("5", "6")],
    ];
    let ports: [&[&str]; 2] = [&["1", "3", "5"], &["2", "4", "6"]];
    spring_return(class, ports, By::Coil, positions).prove();
}

/// FS157. Quatro entradas cruzadas duas a duas com quatro saídas.
#[test]
fn configuravel_de_8_vias() {
    let class = "VALV:M=OL;V=8;C=1-2.3-4.5-6.7-8/1-4.3-2.5-8.7-6;I=1;E=EL:SOL;D=MOLA;Q=20";
    let positions: &[Joined] = &[
        &[("1", "2"), ("3", "4"), ("5", "6"), ("7", "8")],
        &[("1", "4"), ("3", "2"), ("5", "8"), ("7", "6")],
    ];
    let ports: [&[&str]; 2] = [&["1", "3", "5", "7"], &["2", "4", "6", "8"]];
    spring_return(class, ports, By::Coil, positions).prove();
}

/// FS158.
#[test]
fn apalpador_nf() {
    let valve = spring_return("HV22F", TWO, By::Hand, &[&[("P", "A")], SHUT]);
    valve.prove();
    valve.follows_the_rod();
}

/// FS159.
#[test]
fn apalpador_na() {
    let valve = spring_return("HV22A", TWO, By::Hand, &[SHUT, &[("P", "A")]]);
    valve.prove();
    valve.follows_the_rod();
}

/// FS160.
#[test]
fn alavanca_de_3_vias() {
    let positions: &[Joined] = &[&[("P", "A")], &[("A", "T")]];
    spring_return("HV32M", THREE, By::Lever, positions).prove();
}

/// FS161.
#[test]
fn alavanca_de_4_vias() {
    four_ways("HV42M", By::Lever, &[STRAIGHT, ACROSS]).prove();
}

/// FS162.
#[test]
fn alavanca_de_4_vias_trocada() {
    four_ways("HV42MI", By::Lever, &[ACROSS, STRAIGHT]).prove();
}

/// FS163.
#[test]
fn alavanca_centro_fechado() {
    notched("HM43F", &[STRAIGHT, SHUT, ACROSS]).prove();
}

/// FS164.
#[test]
fn alavanca_centro_fechado_trocada() {
    notched("HM43FI", &[ACROSS, SHUT, STRAIGHT]).prove();
}

/// FS165.
#[test]
fn alavanca_centro_flutuante() {
    notched("HM43L", &[STRAIGHT, FLOATING, ACROSS]).prove();
}

/// FS166.
#[test]
fn alavanca_centro_flutuante_trocada() {
    notched("HM43LI", &[ACROSS, FLOATING, STRAIGHT]).prove();
}

/// FS167.
#[test]
fn alavanca_centro_em_circulacao() {
    notched("HM43C", &[STRAIGHT, BYPASS, ACROSS]).prove();
}

/// FS168.
#[test]
fn alavanca_centro_em_circulacao_trocada() {
    notched("HM43CI", &[ACROSS, BYPASS, STRAIGHT]).prove();
}

/// FS169.
#[test]
fn solenoide_de_4_vias() {
    four_ways("HV42E", By::Coil, &[STRAIGHT, ACROSS]).prove();
}

/// FS170.
#[test]
fn solenoide_de_4_vias_trocada() {
    four_ways("HV42EI", By::Coil, &[ACROSS, STRAIGHT]).prove();
}

/// FS171.
#[test]
fn solenoide_centro_fechado() {
    three_positions("HV43F", &[STRAIGHT, SHUT, ACROSS]).prove();
}

/// FS172.
#[test]
fn solenoide_centro_fechado_trocada() {
    three_positions("HV43FI", &[ACROSS, SHUT, STRAIGHT]).prove();
}

/// FS173.
#[test]
fn solenoide_centro_flutuante() {
    three_positions("HV43L", &[STRAIGHT, FLOATING, ACROSS]).prove();
}

/// FS174.
#[test]
fn solenoide_centro_flutuante_trocada() {
    three_positions("HV43LI", &[ACROSS, FLOATING, STRAIGHT]).prove();
}

/// FS175.
#[test]
fn solenoide_centro_em_circulacao() {
    three_positions("HV43C", &[STRAIGHT, BYPASS, ACROSS]).prove();
}

/// FS176.
#[test]
fn solenoide_centro_em_circulacao_trocada() {
    three_positions("HV43CI", &[ACROSS, BYPASS, STRAIGHT]).prove();
}
