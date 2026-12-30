//! O ar em volumes: encher, esvaziar, regular e mover, contra contas feitas à parte.
//!
//! Os números esperados vêm de integrar as mesmas leis em passos de 10 µs ou menos, noutro programa,
//! e do equilíbrio de massas escrito à mão. Pressões absolutas.

use fluidos::rede::{caudal_lpm, condutancia, Camara, Embolo, Rede, Regra};

fn perto(o_que: &str, medido: f64, esperado: f64, margem: f64) {
    let erro = (medido - esperado).abs();
    assert!(
        erro <= margem,
        "{o_que}: {medido}, e devia ser {esperado} ± {margem}"
    );
}

/// O tempo até `chega`, em passos de `dt`.
fn tempo(rede: &mut Rede, dt: f64, chega: impl Fn(&Rede) -> bool) -> f64 {
    for n in 1..200_000 {
        rede.passo(dt);
        if chega(rede) {
            return f64::from(n) * dt;
        }
    }
    panic!("nunca chega: {rede:?}");
}

/// Um depósito ligado a uma pressão que não muda.
fn deposito(nominal: f64, litros: f64, fora: f64, dentro: f64) -> Rede {
    let mut rede = Rede::default();
    let fonte = rede.atmosfera();
    rede.volumes[fonte].kpa = fora;
    let cheio = rede.volume(dentro, litros);
    rede.liga(fonte, cheio, condutancia(nominal), Regra::Livre);
    rede
}

#[test]
fn o_caudal_nominal_e_o_de_6_para_5_bar() {
    let c = condutancia(100.0);
    perto("nominal", caudal_lpm(c, 700.0, 600.0), 100.0, 1e-9);
    perto("ao contrário", caudal_lpm(c, 600.0, 700.0), -100.0, 1e-9);
    // Abaixo da relação crítica, baixar a saída não dá mais.
    let maximo = caudal_lpm(c, 700.0, 200.0);
    perto("sónico", maximo, c * 700.0, 1e-9);
    assert_eq!(caudal_lpm(c, 700.0, 100.0), maximo);
    assert_eq!(caudal_lpm(c, 500.0, 500.0), 0.0);
}

#[test]
fn um_deposito_enche_e_esvazia_no_tempo_da_conta() {
    let mut enche = deposito(100.0, 0.4, 700.0, 100.0);
    let t = tempo(&mut enche, 0.001, |r| r.volumes[1].kpa >= 400.0);
    perto("encher 0,4 l até 3 bar", t, 0.443, 0.01);
    let mut esvazia = deposito(100.0, 0.4, 100.0, 700.0);
    let t = tempo(&mut esvazia, 0.001, |r| r.volumes[1].kpa <= 200.0);
    perto("esvaziar 0,4 l até 1 bar", t, 1.281, 0.01);
    let mut grande = deposito(750.0, 5.0, 700.0, 100.0);
    let t = tempo(&mut grande, 0.001, |r| r.volumes[1].kpa >= 600.0);
    perto("encher 5 l até 5 bar", t, 1.359, 0.01);
    // Cheio, fica à pressão que o alimenta.
    grande.passo(20.0);
    perto("no fim", grande.volumes[1].kpa, 700.0, 0.01);
}

/// Depressa ou devagar, o resultado é o mesmo: por dentro o passo nunca é maior do que 10 ms.
#[test]
fn o_passo_da_simulacao_nao_muda_o_resultado() {
    let depois = |vezes: u32| {
        let mut rede = deposito(100.0, 0.4, 700.0, 100.0);
        for _ in 0..vezes {
            rede.passo(0.5 / f64::from(vezes));
        }
        rede.volumes[1].kpa
    };
    let fino = depois(5000);
    for vezes in [1, 2, 12, 50, 500] {
        perto("0,5 s", depois(vezes), fino, 5.0);
    }
}

#[test]
fn o_ar_que_sai_de_um_deposito_entra_no_outro() {
    let mut rede = Rede::default();
    let (a, b) = (rede.volume(700.0, 1.0), rede.volume(100.0, 0.5));
    rede.liga(a, b, condutancia(50.0), Regra::Livre);
    for _ in 0..1000 {
        rede.passo(0.001);
    }
    perto("a ao fim de 1 s", rede.volumes[a].kpa, 577.3, 0.5);
    perto("b ao fim de 1 s", rede.volumes[b].kpa, 345.4, 1.0);
    rede.passo(30.0);
    // (700 × 1 + 100 × 0,5) / 1,5
    perto("a no fim", rede.volumes[a].kpa, 500.0, 0.01);
    perto("b no fim", rede.volumes[b].kpa, 500.0, 0.01);
}

#[test]
fn duas_passagens_em_serie_deixam_passar_o_mesmo() {
    let mut rede = Rede::default();
    let (fonte, fora) = (rede.atmosfera(), rede.atmosfera());
    rede.volumes[fonte].kpa = 700.0;
    let meio = rede.volume(100.0, 0.01);
    rede.liga(fonte, meio, condutancia(100.0), Regra::Livre);
    rede.liga(meio, fora, condutancia(60.0), Regra::Livre);
    rede.passo(1.0);
    perto("pressão a meio", rede.volumes[meio].kpa, 624.0, 0.1);
    perto("entra", rede.caudal(0), 88.35, 0.05);
    perto("sai", rede.caudal(1), 88.35, 0.05);
}

#[test]
fn a_reguladora_segura_a_pressao_com_o_consumo_a_mudar() {
    // Regulada a 5 bar absolutos, com uma faixa de 0,5: quanto mais se gasta, mais desce.
    for (consumo, kpa, caudal) in [
        (0.0, 500.0, 0.0),
        (10.0, 498.5, 11.76),
        (60.0, 491.4, 69.58),
        (200.0, 473.3, 223.4),
    ] {
        let mut rede = Rede::default();
        let (fonte, fora) = (rede.atmosfera(), rede.atmosfera());
        rede.volumes[fonte].kpa = 700.0;
        let saida = rede.volume(100.0, 0.01);
        let regra = Regra::Reguladora {
            ajuste_kpa: 500.0,
            faixa_kpa: 50.0,
        };
        rede.liga(fonte, saida, condutancia(300.0), regra);
        rede.liga(saida, fora, condutancia(consumo), Regra::Livre);
        rede.passo(2.0);
        let caso = format!("consumo {consumo}");
        perto(&caso, rede.volumes[saida].kpa, kpa, 0.1);
        perto(&caso, rede.caudal(0), caudal, 0.1);
    }
}

#[test]
fn a_retencao_guarda_o_ar_e_a_mola_gasta_a_pressao_dela() {
    for abre in [0.0, 30.0] {
        let mut rede = deposito(136.0, 0.1, 700.0, 100.0);
        rede.ramos[0].regra = Regra::Retencao { abre_kpa: abre };
        rede.passo(10.0);
        perto("cheio", rede.volumes[1].kpa, 700.0 - abre, 0.01);
        rede.volumes[0].kpa = 100.0;
        rede.passo(10.0);
        perto("guardado", rede.volumes[1].kpa, 700.0 - abre, 0.01);
    }
}

#[test]
fn uma_bomba_da_ou_tira_ate_ao_caudal_dela() {
    // 6 l/min num litro: 10 kPa por segundo, para os dois lados.
    for (ajuste, um_segundo) in [(700.0, 110.0), (15.0, 90.0)] {
        let mut rede = Rede::default();
        let fora = rede.atmosfera();
        let n = rede.volume(100.0, 1.0);
        let regra = Regra::Bomba {
            ajuste_kpa: ajuste,
            maximo_lpm: 6.0,
            faixa_kpa: 2.0,
        };
        rede.liga(fora, n, 0.0, regra);
        rede.passo(1.0);
        perto("1 s", rede.volumes[n].kpa, um_segundo, 0.01);
        rede.passo(200.0);
        perto("no fim", rede.volumes[n].kpa, ajuste, 0.01);
    }
}

/// Cilindro de 20 × 200 mm com haste de 8, em repouso com ar do lado da haste: `[câmara, haste]`.
fn cilindro(entra: f64, sai: f64) -> Rede {
    let mut rede = Rede::default();
    let (fonte, fora) = (rede.atmosfera(), rede.atmosfera());
    rede.volumes[fonte].kpa = 700.0;
    let (a, b) = (rede.volume(100.0, 0.01), rede.volume(700.0, 0.01));
    rede.liga(fonte, a, condutancia(entra), Regra::Livre);
    rede.liga(b, fora, condutancia(sai), Regra::Livre);
    let area = std::f64::consts::PI;
    rede.embolos.push(Embolo {
        camaras: vec![
            Camara::avanco(a, area),
            Camara::retorno(b, area * (1.0 - 0.16), 20.0),
        ],
        curso: 20.0,
        atrito: [1.2, 0.0],
        arranque: 12.0,
        preso: 12.0,
        ..Embolo::default()
    });
    rede
}

#[test]
fn o_cilindro_anda_ao_ritmo_do_ar_que_entra_e_que_sai() {
    // Válvulas pequenas, válvulas grandes, e o escape estrangulado a 10 %.
    for (entra, sai, meio, fim) in [
        (60.0, 60.0, 0.2555, 0.4034),
        (500.0, 500.0, 0.0909, 0.1606),
        (500.0, 8.5, 0.7628, 1.5522),
    ] {
        let mut rede = cilindro(entra, sai);
        let a_meio = tempo(&mut rede, 0.001, |r| r.embolos[0].posicao >= 0.5);
        let no_fim = a_meio + tempo(&mut rede, 0.001, |r| r.embolos[0].posicao >= 1.0);
        perto(&format!("{entra}/{sai} a meio"), a_meio, meio, 0.008);
        perto(&format!("{entra}/{sai} no fim"), no_fim, fim, 0.015);
    }
}

#[test]
fn com_o_escape_fechado_o_cilindro_para_onde_as_forcas_se_equilibram() {
    let mut rede = cilindro(500.0, 0.0);
    rede.volumes[3].kpa = 200.0;
    rede.passo(20.0);
    let posicao = rede.embolos[0].posicao;
    // O ar preso não se perde: p · V fica igual ao do princípio.
    let anel = std::f64::consts::PI * 0.84 * 20.0 / 1000.0;
    let ar = rede.volumes[3].kpa * (0.01 + anel * (1.0 - posicao));
    perto("ar preso", ar, 200.0 * (0.01 + anel), 1e-3);
    // Do lado da haste: (600 × 1 + 100 × 0,84 − 12 N/(0,1 · π)) / 0,84 absolutos.
    let equilibrio = (600.0 + 84.0 - 12.0 / (0.1 * std::f64::consts::PI)) / 0.84;
    perto("contrapressão", rede.volumes[3].kpa, equilibrio, 1.0);
}

#[test]
fn a_velocidade_e_a_que_equilibra_a_forca_e_o_atrito() {
    // Com 6 bar constantes e a haste ao ar: 600 × π × 0,1 − 12 N.
    let forca = 60.0 * std::f64::consts::PI - 12.0;
    // Só com atrito que cresce com a velocidade, e com o quadrado a acertá-la em 100 cm/s.
    for (atrito, velocidade) in [
        ([1.2, 0.0], forca / 1.2),
        ([1.2, (forca - 120.0) / 1e4], 100.0),
    ] {
        let mut rede = cilindro(0.0, 0.0);
        for (n, kpa) in [(2, 700.0), (3, 100.0)] {
            rede.volumes[n].fixo = true;
            rede.volumes[n].kpa = kpa;
        }
        rede.embolos[0].atrito = atrito;
        rede.passo(0.05);
        let cm = rede.embolos[0].posicao * 20.0;
        perto("cm em 0,05 s", cm, velocidade * 0.05, 1e-6);
    }
}

/// Um tubo curto e tapado enche num instante, e mesmo assim fica à pressão pedida.
#[test]
fn uma_fonte_forte_num_tubo_curto_nao_passa_da_pressao_dela() {
    for (ajuste, maximo) in [(252.0, 1000.0), (700.0, 5000.0), (110.0, 5000.0)] {
        for dt in [0.001, 0.01, 0.1] {
            let mut rede = Rede::default();
            let fora = rede.atmosfera();
            let tubo = rede.volume(100.0, 0.01);
            let regra = Regra::Bomba {
                ajuste_kpa: ajuste,
                maximo_lpm: maximo,
                faixa_kpa: 2.0,
            };
            rede.liga(fora, tubo, 0.0, regra);
            for _ in 0..10 {
                rede.passo(dt);
                let kpa = rede.volumes[tubo].kpa;
                assert!(kpa < ajuste + 0.1, "{ajuste} {maximo} {dt}: {kpa}");
            }
            perto("no fim", rede.volumes[tubo].kpa, ajuste, 0.01);
        }
    }
}
