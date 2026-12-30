//! Compressores, depósitos e o tratamento do ar, contra contas feitas à parte.
//!
//! Os tempos vêm de integrar as mesmas leis em passos de 2 µs, noutro programa; as massas de água,
//! da fórmula de Magnus (gramas de água por m³ de ar livre).

use fluidos::motor::{saturacao, Dispositivo, MotorFluidos, Trata, COPO_ML, ENGATE_LPM};

pub(super) const DEPOSITO: u32 = 90;
const FORA: u32 = 91;

pub(super) fn perto(o_que: &str, medido: f64, esperado: f64, margem: f64) {
    let erro = (medido - esperado).abs();
    assert!(
        erro <= margem,
        "{o_que}: {medido}, e devia ser {esperado} ± {margem}"
    );
}

fn fonte(m: &mut MotorFluidos, no: u32, kpa: f64, lpm: f64) {
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no });
    m.set_fonte_config(1, kpa, lpm);
    m.litros.insert(no, 0.1);
}

fn compressor(m: &mut MotorFluidos, saida: u32, kpa: f64, lpm: f64) {
    m.dispositivos.push(Dispositivo::Compressor {
        id: 1,
        succao: 80,
        saida,
        ajuste_kpa: kpa,
        maximo_lpm: lpm,
    });
    m.litros.insert(saida, 0.1);
}

fn trata(m: &mut MotorFluidos, id: u32, (entrada, saida): (u32, u32), lpm: f64, trata: Trata) {
    m.dispositivos.push(Dispositivo::Tratamento {
        id,
        entrada,
        saida,
        nominal_lpm: lpm,
        trata,
    });
}

pub(super) fn deposito(m: &mut MotorFluidos, via: u32, litros: f64) {
    m.dispositivos.push(Dispositivo::Deposito {
        id: 9,
        vias: vec![via],
        interior: DEPOSITO,
    });
    m.litros.insert(DEPOSITO, litros);
}

/// Um consumo para a atmosfera.
pub(super) fn consumo(m: &mut MotorFluidos, no: u32, lpm: f64) {
    m.dispositivos.retain(|d| d.id() != 8);
    trata(m, 8, (no, FORA), lpm, Trata::Filtra);
}

/// Os segundos até `no` passar de `kpa`, a subir ou a descer.
pub(super) fn tempo(m: &mut MotorFluidos, no: u32, kpa: f64) -> f64 {
    // As pressões só existem depois de o cálculo andar.
    m.passo_dt(1e-5);
    let sobe = m.manometrica_kpa(no) < kpa;
    for n in 1..100_000 {
        m.passo_dt(0.002);
        if (m.manometrica_kpa(no) >= kpa) == sobe {
            return f64::from(n) * 0.002;
        }
    }
    panic!("nunca chega a {kpa}");
}

#[test]
fn um_deposito_enche_e_esvazia_atraves_de_um_filtro() {
    for (fonte_lpm, filtro, litros, ate, esperado) in [
        (5000.0, 750.0, 5.0, 500.0, 1.375),
        (1000.0, 100.0, 0.4, 300.0, 0.473),
        // Obstruído.
        (1000.0, 10.0, 0.4, 100.0, 1.507),
    ] {
        let mut m = MotorFluidos::novo();
        fonte(&mut m, 1, 600.0, fonte_lpm);
        trata(&mut m, 2, (1, 2), filtro, Trata::Filtra);
        deposito(&mut m, 2, litros);
        let t = tempo(&mut m, DEPOSITO, ate);
        perto("encher", t, esperado, esperado * 0.02);
        m.passo_dt(60.0);
        perto("no fim", m.manometrica_kpa(DEPOSITO), 600.0, 0.5);
    }
    // Já começa com 6 bar.
    let mut m = MotorFluidos::novo();
    deposito(&mut m, 2, 0.4);
    m.pre_cargas.insert(DEPOSITO, 600.0);
    consumo(&mut m, 2, 100.0);
    perto("esvaziar", tempo(&mut m, DEPOSITO, 100.0), 1.313, 0.02);
}

#[test]
fn um_filtro_todo_tapado_nao_deixa_passar_nada() {
    let mut m = MotorFluidos::novo();
    fonte(&mut m, 1, 600.0, 1000.0);
    trata(&mut m, 2, (1, 2), 0.0, Trata::Filtra);
    deposito(&mut m, 2, 0.4);
    m.passo_dt(30.0);
    assert_eq!(m.pressao_kpa(2), 0);
}

#[test]
fn o_compressor_enche_para_e_volta_a_arrancar() {
    let mut m = MotorFluidos::novo();
    compressor(&mut m, 1, 600.0, 200.0);
    deposito(&mut m, 1, 5.0);
    // 5,1 l até 5 bar são 25,5 l de ar livre, a 200 l/min.
    perto("encher", tempo(&mut m, DEPOSITO, 500.0), 7.65, 0.05);
    assert!(m.a_trabalhar.contains(&1));
    m.passo_dt(10.0);
    perto("cheio", m.manometrica_kpa(DEPOSITO), 600.0, 1.0);
    assert!(!m.a_trabalhar.contains(&1), "parou");
    consumo(&mut m, 1, 20.0);
    tempo(&mut m, DEPOSITO, 545.0);
    assert!(!m.a_trabalhar.contains(&1), "ainda acima de 90 %");
    while !m.a_trabalhar.contains(&1) {
        m.passo_dt(0.01);
    }
    perto("arrancou", m.manometrica_kpa(DEPOSITO), 540.0, 1.0);
    // 200 l/min menos o consumo são mais de 50 kPa por segundo.
    m.passo_dt(1.0);
    assert!(m.manometrica_kpa(DEPOSITO) > 580.0, "e volta a encher");
}

/// Parado, o compressor não deixa o ar voltar; e a aspirar de um tubo com pressão dá mais.
#[test]
fn o_compressor_segura_o_ar_e_aspira_do_que_tiver_a_entrada() {
    let mut m = MotorFluidos::novo();
    compressor(&mut m, 1, 0.0, 200.0);
    deposito(&mut m, 1, 5.0);
    m.pre_cargas.insert(DEPOSITO, 300.0);
    m.passo_dt(30.0);
    // O 0,1 l da saída encheu-se do depósito.
    perto("segura", m.manometrica_kpa(DEPOSITO), 1500.0 / 5.1, 0.5);

    let mut m = MotorFluidos::novo();
    m.dispositivos.push(Dispositivo::Fonte { id: 2, no: 80 });
    m.set_fonte_config(2, 100.0, 5000.0);
    compressor(&mut m, 1, 1000.0, 200.0);
    deposito(&mut m, 1, 5.0);
    // Com 2 bar absolutos à entrada entra o dobro do ar.
    perto(
        "sobrealimentado",
        tempo(&mut m, DEPOSITO, 500.0),
        7.65 / 2.0,
        0.08,
    );
}

#[test]
fn uma_fonte_abaixo_de_zero_faz_vacuo() {
    let mut m = MotorFluidos::novo();
    fonte(&mut m, 1, -60.0, 1000.0);
    deposito(&mut m, 1, 0.4);
    m.passo_dt(5.0);
    perto("vácuo", m.manometrica_kpa(DEPOSITO), -60.0, 0.5);
}

#[test]
fn um_distribuidor_so_abre_as_saidas_com_tubo() {
    let mut m = MotorFluidos::novo();
    fonte(&mut m, 1, 600.0, 1000.0);
    m.dispositivos.push(Dispositivo::Distribuidor {
        id: 2,
        entrada: 1,
        saidas: vec![11, 12, 13],
        nominal_lpm: ENGATE_LPM,
    });
    deposito(&mut m, 12, 0.4);
    m.passo_dt(5.0);
    perto("ligada", m.manometrica_kpa(12), 600.0, 0.5);
    assert_eq!((m.pressao_kpa(11), m.pressao_kpa(13)), (0, 0));
    perto("não há fuga", m.manometrica_kpa(1), 600.0, 0.5);
}

#[test]
fn a_saturacao_e_a_de_magnus() {
    perto("25 °C", saturacao(25.0, 100.0), 22.968, 0.01);
    perto("35 °C a 6 bar", saturacao(35.0, 700.0), 5.639, 0.001);
    perto("3 °C a 6 bar", saturacao(3.0, 700.0), 0.849, 0.001);
}

/// Compressor, arrefecedor, separador e secador em série, com 100 l/min a passar.
#[test]
fn a_agua_do_ar_fica_no_copo_do_separador() {
    let mut m = MotorFluidos::novo();
    compressor(&mut m, 1, 600.0, 100.0);
    trata(&mut m, 2, (1, 2), 5000.0, Trata::Arrefece);
    trata(&mut m, 3, (2, 3), 5000.0, Trata::Separa);
    trata(&mut m, 4, (3, 4), 5000.0, Trata::Seca);
    trata(&mut m, 5, (4, 5), 5000.0, Trata::Lubrifica);
    // Consome menos do que o compressor dá: a linha fica entre 5,4 e 6 bar.
    deposito(&mut m, 5, 1.0);
    consumo(&mut m, 5, 30.0);
    m.passo_dt(20.0);
    let antes = m.condensado[&3];
    let mut passou = 0.0;
    let mut previsto = 0.0;
    for _ in 0..3000 {
        m.passo_dt(0.02);
        let litros = m.caudal_lpm(3, 3).abs() / 60.0 * 0.02;
        passou += litros;
        let kpa = m.manometrica_kpa(3) + 100.0;
        previsto += litros / 1000.0 * (16.1 - saturacao(35.0, kpa));
    }
    assert!(passou > 30.0, "passaram {passou} l");
    perto(
        "no copo",
        m.condensado[&3] - antes,
        previsto,
        previsto * 0.03,
    );
    assert!(m.ar[&1].temperatura > 100.0, "sai quente: {:?}", m.ar[&1]);
    let kpa = m.manometrica_kpa(4) + 100.0;
    perto("seco", m.ar[&4].agua, saturacao(3.0, kpa), 0.03);
    perto("sem óleo", m.ar[&4].oleo, 0.0, 1e-9);
    perto("com óleo", m.ar[&5].oleo, 50.0, 0.5);
}

fn copo_cheio(automatico: bool, aberto: bool) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    fonte(&mut m, 1, 600.0, 1000.0);
    trata(&mut m, 3, (1, 2), 1000.0, Trata::Separa);
    m.dispositivos.push(Dispositivo::Dreno {
        id: 3,
        copo: 1,
        fora: 30,
        automatico,
        aberto,
    });
    deposito(&mut m, 2, 0.1);
    // Cheio e sem consumo, já não passa água nova.
    m.passo_dt(5.0);
    m
}

#[test]
fn pelo_dreno_sai_primeiro_a_agua_e_depois_o_ar() {
    let mut m = copo_cheio(false, false);
    m.condensado.insert(3, 4.0);
    m.passo_dt(1.0);
    perto("fechado", m.condensado[&3], 4.0, 1e-9);
    let mut m = copo_cheio(false, true);
    m.condensado.insert(3, 4.0);
    m.passo_dt(0.5);
    // A 6 bar saem 5 ml/s.
    perto("a meio", m.condensado[&3], 1.5, 0.15);
    perto("ainda não sai ar", m.caudal_lpm(3, 30), 0.0, 1e-9);
    m.passo_dt(1.0);
    assert!(!m.condensado.contains_key(&3));
    // 100 l/min nominais dão cerca de 157 de 7 para 1 bar absolutos.
    assert!(m.caudal_lpm(3, 30).abs() > 120.0);
}

#[test]
fn o_dreno_automatico_abre_e_fecha_pelo_nivel() {
    let mut m = copo_cheio(true, false);
    m.condensado.insert(3, 4.9);
    m.passo_dt(1.0);
    perto("espera", m.condensado[&3], 4.9, 1e-9);
    m.condensado.insert(3, 5.0);
    m.passo_dt(0.1);
    assert!(m.a_trabalhar.contains(&3));
    m.passo_dt(2.0);
    assert!(!m.a_trabalhar.contains(&3));
    perto("fica um resto", m.condensado[&3], 0.5, 0.06);
    perto("não perde ar", m.manometrica_kpa(1), 600.0, 0.5);
}

/// Com o copo cheio, a água segue com o ar.
#[test]
fn um_copo_cheio_ja_nao_separa() {
    let agua_depois = |copo: f64| {
        let mut m = copo_cheio(false, false);
        m.condensado.insert(3, copo);
        consumo(&mut m, 2, 100.0);
        m.passo_dt(5.0);
        (m.ar[&2].agua, m.condensado[&3])
    };
    let (seca, copo) = agua_depois(1.0);
    assert!(seca < 4.0 && copo > 1.0, "{seca} {copo}");
    let (molhada, copo) = agua_depois(COPO_ML);
    perto("passa toda", molhada, 16.1, 1e-6);
    assert_eq!(copo, COPO_ML);
}
