//! Ejetores, ventosas e a economizadora, contra contas feitas à parte: a curva a direito do
//! ejetor integra-se à mão, e o caudal das passagens é o da ISO 6358.

use fluidos::motor::{Dispositivo, Economia, Ejecao, MotorFluidos, Ventosa};

/// Um ejetor (1 alimentação, 2 sucção, 3 escape) com esta pressão, e um volume em 2.
fn ejetor(ejecao: Ejecao, kpa: f64, litros: f64) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.dispositivos = vec![
        Dispositivo::Fonte { id: 1, no: 1 },
        Dispositivo::Ejetor {
            id: 2,
            alimentacao: 1,
            succao: 2,
            escape: 3,
            ejecao,
        },
    ];
    m.set_fonte_config(1, kpa, 1000.0);
    m.litros.insert(2, litros);
    m
}

const ALTA_VAZAO: Ejecao = Ejecao {
    vacuo_kpa: 60.0,
    trabalho_kpa: 600.0,
    consumo_lpm: 12.0,
    succao_lpm: 15.0,
};

#[track_caller]
fn perto(oque: &str, medido: f64, esperado: f64, folga: f64) {
    assert!(
        (medido - esperado).abs() <= folga,
        "{oque}: {medido}, esperado {esperado}"
    );
}

/// Segundos até a pressão do nó descer a `kpa`.
fn ate(m: &mut MotorFluidos, no: u32, kpa: f64) -> f64 {
    for n in 1..=5000 {
        m.passo_dt(0.002);
        if m.manometrica_kpa(no) <= kpa {
            return f64::from(n) * 0.002;
        }
    }
    f64::INFINITY
}

fn ventosa(encostada: bool, fuga_lpm: f64) -> Ventosa {
    Ventosa {
        encostada,
        diametro_mm: 20.0,
        peso_n: 0.98,
        fuga_lpm,
    }
}

#[test]
fn a_succao_desce_a_direito_ate_ao_vacuo_maximo() {
    // A pressão cai para o limite com a constante de tempo volume × vácuo / sucção.
    let mut alto = ejetor(Ejecao::default(), 500.0, 0.1);
    perto("alto vácuo", ate(&mut alto, 2, -40.0), 0.541, 0.012);
    let mut baixo = ejetor(ALTA_VAZAO, 600.0, 0.1);
    perto("alta vazão", ate(&mut baixo, 2, -40.0), 0.264, 0.01);
    for (m, limite, consumo) in [
        (&mut alto, -85.0, 11.6 * 6.0 / 7.0),
        (&mut baixo, -60.0, 12.0),
    ] {
        m.passo_dt(10.0);
        perto("limite", m.manometrica_kpa(2), limite, 0.1);
        perto("consumo", m.caudal_lpm(2, 1), consumo, 0.05);
    }
}

#[test]
fn com_metade_da_pressao_de_trabalho_ha_metade_do_vacuo() {
    let mut m = ejetor(Ejecao::default(), 250.0, 0.1);
    m.passo_dt(10.0);
    perto("vácuo", m.manometrica_kpa(2), -42.5, 0.1);
    m.set_fonte_config(1, 0.0, 1000.0);
    m.passo_dt(10.0);
    perto("sem ar, volta à atmosfera", m.manometrica_kpa(2), 0.0, 0.2);
}

#[test]
fn uma_ventosa_com_fuga_fica_com_menos_vacuo() {
    for (fuga, kpa) in [(0.0, -85.0), (1.0, -70.83), (3.0, -45.25), (6.0, -22.53)] {
        let mut m = ejetor(Ejecao::default(), 600.0, 0.05);
        let ventosa = ventosa(true, fuga);
        m.dispositivos.push(Dispositivo::Ventosa {
            id: 3,
            no: 2,
            ventosa,
        });
        m.passo_dt(10.0);
        perto(&format!("fuga {fuga}"), m.manometrica_kpa(2), kpa, 0.1);
    }
}

#[test]
fn a_ventosa_segura_o_que_a_area_dela_e_o_vacuo_dao() {
    let v = ventosa(true, 0.0);
    // π cm² com 0,85 bar.
    perto("força", v.forca_n(-85.0), 26.704, 0.001);
    let pesada = |peso_n| Ventosa { peso_n, ..v };
    assert!(pesada(26.6).segura(-85.0));
    assert!(!pesada(26.8).segura(-85.0));
    assert!(!v.segura(0.0) && !v.segura(50.0), "sem vácuo não segura");
    let livre = ventosa(false, 0.0);
    assert!(!livre.segura(-85.0), "longe da peça");
}

/// Um ejetor com duas ventosas, uma vedada e outra livre, com economizadora ou sem ela.
fn duas_ventosas(economia: Option<Economia>) -> MotorFluidos {
    let mut m = ejetor(Ejecao::default(), 600.0, 0.02);
    for (id, encostada) in [(10, true), (20, false)] {
        let no = id + 1;
        match economia {
            Some(economia) => m.dispositivos.push(Dispositivo::Economizadora {
                id,
                gerador: 2,
                ventosa: no,
                economia,
            }),
            None => m.tubos.push((2, no)),
        }
        m.dispositivos.push(Dispositivo::Ventosa {
            id: id + 2,
            no,
            ventosa: ventosa(encostada, 0.0),
        });
    }
    m
}

#[test]
fn a_economizadora_guarda_o_vacuo_das_outras_ventosas() {
    let economia = Economia {
        mola_kpa: [10.0, 20.0],
        vazoes_lpm: [1.9, 4.0],
    };
    let mut sem = duas_ventosas(None);
    sem.passo_dt(10.0);
    perto("sem ela", sem.manometrica_kpa(11), -0.56, 0.05);
    let mut com = duas_ventosas(Some(economia));
    com.passo_dt(20.0);
    perto("com ela, a vedada", com.manometrica_kpa(11), -57.39, 0.2);
    perto("com ela, a livre", com.manometrica_kpa(21), -0.06, 0.05);
    perto("o que entra", com.caudal_lpm(22, 21), -1.949, 0.02);
}
