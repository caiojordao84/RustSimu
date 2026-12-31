//! O que abre aos poucos: o carretel, as passagens, a redutora, a reguladora de caudal e a bomba.
//! São os ensaios E41 a E50 e E56 a E58 de `Lote-E-criterios.md`.
//!
//! Os valores vêm das fórmulas escritas à mão ou calculadas noutro programa. Pressões absolutas.

use fluidos::rede::{
    absoluta_kpa, condutancia_bocal, condutancia_oleo, condutancia_orificio, potencia_kw, Aresta,
    BombaProporcional, Camara, CarretelContinuo, Embolo, Perfil, Ranhura, Rede, Regra,
    OLEO_MINERAL_KPA,
};

fn perto(o_que: &str, medido: f64, esperado: f64, margem: f64) {
    let erro = (medido - esperado).abs();
    assert!(
        erro <= margem,
        "{o_que}: {medido}, e devia ser {esperado} ± {margem}"
    );
}

/// A margem dos critérios para um caudal: 0,5 % e 0,001 l/min.
fn caudal(o_que: &str, medido: f64, esperado: f64) {
    perto(o_que, medido, esperado, 0.005 * esperado.abs() + 0.001);
}

/// Uma aresta de óleo com 8 mm² (Cd 0,65 e 850 kg/m³), ou de ar com 2 mm² num bocal ideal a 20 °C.
fn aresta(ar: bool, perfil: Perfil) -> Aresta {
    Aresta {
        de: 0,
        para: 0,
        positiva: true,
        perfil,
        cheia: match ar {
            true => condutancia_bocal(2.0, 1.0, 293.15),
            false => condutancia_orificio(8.0, 0.65, 850.0),
        },
        fuga: 0.0,
        regra: if ar { Regra::Bocal } else { Regra::Livre },
    }
}

/// Um volume com a pressão presa.
fn fixo(rede: &mut Rede, kpa: f64) -> usize {
    let n = rede.atmosfera();
    rede.volumes[n].kpa = kpa;
    n
}

fn redes() -> [Rede; 2] {
    [Rede::de_oleo(), Rede::default()]
}

// --- As áreas e a posição -------------------------------------------------------------------------

#[test]
fn e41_posicao_continua() {
    let mut carretel = CarretelContinuo::quatro_tres(0.0, aresta(false, Perfil::default()));
    let mut rede = Rede::de_oleo();
    let vias = [1100.0, 100.0, 100.0, 1100.0].map(|kpa| fixo(&mut rede, kpa));
    let primeira = carretel.liga(&mut rede, &vias);
    for (posicao, mm2) in [(0.0, 0.0), (0.25, 2.0), (0.5, 4.0), (0.75, 6.0), (1.0, 8.0)] {
        carretel.poe(posicao);
        carretel.aplica(&mut rede, primeira);
        for ativa in [0, 1] {
            perto("área", 8.0 * carretel.aberta(ativa), mm2, 1e-9);
            // A 10 bar, 2 mm² deixam passar 3,784 l/min.
            caudal("caudal", rede.caudal(primeira + ativa), 1.891_78 * mm2);
        }
        for fechada in [2, 3] {
            assert_eq!(rede.caudal(primeira + fechada), 0.0);
        }
    }
    // Uma ranhura triangular abre com o quadrado.
    let fina = Perfil {
        sobreposicao: 0.0,
        ranhura: Ranhura::Triangular,
    };
    perto("triangular", fina.aberta(0.5), 0.25, 1e-12);
}

#[test]
fn e42_direcional_4_3() {
    let mut carretel = CarretelContinuo::quatro_tres(0.0, aresta(false, Perfil::default()));
    let mut rede = Rede::de_oleo();
    // P a 20 bar, A e B a 10, T a 0: 10 bar em cada aresta.
    let vias = [2100.0, 100.0, 1100.0, 1100.0].map(|kpa| fixo(&mut rede, kpa));
    let primeira = carretel.liga(&mut rede, &vias);
    let meio = 7.567_11;
    // P→A, B→T, P→B e A→T.
    for (posicao, esperado) in [
        (0.5, [meio, meio, 0.0, 0.0]),
        (0.0, [0.0; 4]),
        (-0.5, [0.0, 0.0, meio, meio]),
    ] {
        carretel.poe(posicao);
        carretel.aplica(&mut rede, primeira);
        for (n, lpm) in esperado.into_iter().enumerate() {
            caudal("4/3", rede.caudal(primeira + n), lpm);
        }
    }
}

#[test]
fn e43_direcional_5_3() {
    let mut carretel = CarretelContinuo::cinco_tres(0.0, aresta(true, Perfil::default()));
    // 1 a 6 bar absolutos, 2 e 4 a 3 bar, escapes à atmosfera: tudo em regime crítico.
    let monta = |carretel: &CarretelContinuo, preso: bool| {
        let mut rede = Rede::default();
        let kpa = [600.0, 300.0, 100.0, 300.0, 100.0];
        let vias = [0, 1, 2, 3, 4].map(|i| match i {
            1 | 3 if !preso => rede.volume(kpa[i], 0.1),
            _ => fixo(&mut rede, kpa[i]),
        });
        let primeira = carretel.liga(&mut rede, &vias);
        (rede, vias, primeira)
    };
    // 1→4, 2→3, 1→2 e 4→5. Com 1 mm²: 71,5 l/min de 6 bar, e metade de 3 bar.
    let (de_seis, de_tres) = (71.500_43, 35.750_22);
    for (posicao, esperado) in [
        (0.5, [de_seis, de_tres, 0.0, 0.0]),
        (-0.5, [0.0, 0.0, de_seis, de_tres]),
    ] {
        carretel.poe(posicao);
        let (rede, _, primeira) = monta(&carretel, true);
        for (n, lpm) in esperado.into_iter().enumerate() {
            caudal("5/3", rede.caudal(primeira + n), lpm);
        }
    }
    // Os dois escapes estão à mesma pressão: o caudal não diz por qual deles sai.
    let vias: Vec<_> = (carretel.arestas.iter())
        .map(|a| (a.de + 1, a.para + 1))
        .collect();
    assert_eq!(vias, [(1, 4), (2, 3), (1, 2), (4, 5)]);
    // Ao centro, o ar das duas câmaras fica onde está.
    carretel.poe(0.0);
    let (mut rede, vias, _) = monta(&carretel, false);
    rede.passo(20.0);
    for via in [vias[1], vias[3]] {
        perto("câmara fechada", rede.volumes[via].kpa, 300.0, 1e-6);
    }
}

#[test]
fn e44_sobreposicao_positiva() {
    let perfil = Perfil {
        sobreposicao: 0.1,
        ranhura: Ranhura::Retangular,
    };
    let mut carretel = CarretelContinuo::quatro_tres(0.02, aresta(false, perfil));
    for (posicao, parte) in [(0.05, 0.0), (0.55, 0.5), (1.0, 1.0)] {
        carretel.poe(posicao);
        perto("positivo", carretel.aberta(0), parte, 1e-12);
        carretel.poe(-posicao);
        perto("negativo", carretel.aberta(2), parte, 1e-12);
        assert_eq!(carretel.aberta(0), 0.0);
    }
    // Na zona morta o carretel anda à mesma.
    carretel.poe(0.0);
    carretel.pedido = 0.08;
    carretel.anda(0.02);
    perto("anda", carretel.posicao(), 0.050_570, 1e-6);
    assert_eq!(carretel.aberta(0), 0.0);
}

/// Um cilindro de haste dupla com 10 cm² de cada lado, 20 cm de curso e 100 cm³ mortos por câmara.
fn haste_dupla(rede: &mut Rede, kpa: f64, posicao: f64) -> [usize; 2] {
    let [a, b] = [0; 2].map(|_| rede.volume(kpa, 0.1));
    rede.embolos.push(Embolo {
        camaras: vec![Camara::avanco(a, 10.0), Camara::retorno(b, 10.0, 20.0)],
        curso: 20.0,
        posicao,
        massa: 10.0,
        atrito: [4.0, 0.0],
        ..Embolo::default()
    });
    [a, b]
}

#[test]
fn e45_abertura_residual() {
    let carretel =
        CarretelContinuo::quatro_tres(0.0, aresta(false, Perfil::aberto_ao_centro(0.02)));
    for n in 0..4 {
        perto("ao centro", carretel.aberta(n), 0.02, 1e-12);
    }
    let mut rede = Rede::de_oleo();
    let (p, t) = (fixo(&mut rede, 5100.0), fixo(&mut rede, 100.0));
    let [a, b] = haste_dupla(&mut rede, 1000.0, 0.5);
    let primeira = carretel.liga(&mut rede, &[p, t, a, b]);
    rede.passo(20.0);
    let [pa, bt, pb, at] = [0, 1, 2, 3].map(|n| rede.caudal(primeira + n));
    perto("parado", rede.embolos[0].velocidade, 0.0, 1e-6);
    perto("a meio", rede.embolos[0].posicao, 0.5, 1e-6);
    for camara in [a, b] {
        perto("metade da pressão", rede.volumes[camara].kpa, 2600.0, 13.0);
    }
    perto("câmara A", pa - at, 0.0, 0.001);
    perto("câmara B", pb - bt, 0.0, 0.001);
    // 0,16 mm² a 25 bar, por dois lados.
    caudal("consumo", pa + pb, 0.957_17);
}

#[test]
fn a_fuga_passa_com_o_carretel_ao_centro() {
    // A da ficha FS233: 0,001 l/(min·bar) por aresta.
    let igual = Aresta {
        fuga: 0.001 / 100.0,
        ..aresta(false, Perfil::default())
    };
    let carretel = CarretelContinuo::quatro_tres(0.0, igual);
    let mut rede = Rede::de_oleo();
    let vias = [10_100.0, 100.0, 5100.0, 5100.0].map(|kpa| fixo(&mut rede, kpa));
    let primeira = carretel.liga(&mut rede, &vias);
    assert_eq!(rede.ramos.len(), primeira + 8);
    for n in 0..4 {
        assert_eq!(rede.caudal(primeira + n), 0.0);
        // 50 bar em cada uma.
        perto("fuga", rede.caudal(primeira + 4 + n), 0.05, 1e-9);
    }
}

#[test]
fn o_oleo_cede_o_que_o_modulo_diz() {
    // 1 cm³ a mais em 200 cm³ são 0,5 % do módulo.
    for (modulo, sobe) in [(OLEO_MINERAL_KPA, 7000.0), (100_000.0, 500.0)] {
        let mut rede = Rede::de_oleo();
        assert_eq!(rede.modulo_kpa, OLEO_MINERAL_KPA);
        rede.modulo_kpa = modulo;
        let (fora, dentro) = (rede.atmosfera(), rede.volume(100.0, 0.2));
        let regra = Regra::Deslocamento {
            lpm: 0.6,
            maxima_kpa: 50_000.0,
        };
        rede.liga(fora, dentro, 0.0, regra);
        rede.passo(0.1);
        let subiu = rede.volumes[dentro].kpa - 100.0;
        perto("a pressão", subiu, sobe, 0.005 * sobe);
    }
}

// --- O caudal -------------------------------------------------------------------------------------

/// O caudal por uma passagem entre duas pressões presas.
fn passa(mut rede: Rede, condutancia: f64, regra: Regra, de: f64, para: f64) -> f64 {
    let (de, para) = (fixo(&mut rede, de), fixo(&mut rede, para));
    rede.liga(de, para, condutancia, regra);
    rede.caudal(0)
}

#[test]
fn e46_oleo_por_orificio() {
    let c = condutancia_orificio(2.0, 0.65, 850.0);
    let q = |queda: f64| passa(Rede::de_oleo(), c, Regra::Livre, 100.0 + queda, 100.0);
    caudal("10 bar", q(1000.0), 3.783_56);
    caudal("40 bar", q(4000.0), 7.567_11);
    perto("o dobro", q(4000.0) / q(1000.0), 2.0, 0.001);
    // A resistência das fichas é a mesma lei: 1,4 bar·min²/l² a 10 bar dá √(10 / 1,4).
    let c = condutancia_oleo(1.4);
    let q = passa(Rede::de_oleo(), c, Regra::Livre, 1100.0, 100.0);
    caudal("com a resistência", q, 2.672_61);
}

#[test]
fn e47_sentido_e_pressao_nula() {
    let c = condutancia_orificio(2.0, 0.65, 850.0);
    let q = |queda: f64| passa(Rede::de_oleo(), c, Regra::Livre, 2100.0 + queda, 2100.0);
    let [vai, zero, volta] = [1000.0, 0.0, -1000.0].map(q);
    caudal("vai", vai, 3.783_56);
    assert_eq!(zero, 0.0);
    perto("volta", volta, -vai, 1e-9);
    for queda in [-1000.0, -1.0, -1e-6, 0.0, 1e-6, 1.0, 1000.0] {
        let q = q(queda);
        assert!(q.is_finite() && q * queda >= 0.0, "a {queda} kPa: {q}");
    }
}

#[test]
fn e48_ar_em_regime_critico() {
    let c = condutancia_bocal(2.0, 1.0, 293.15);
    let q = |jusante: f64| passa(Rede::default(), c, Regra::Bocal, 600.0, jusante);
    // A expressão do bocal isentrópico, calculada à parte: 1 bar abaixo, subsónico, e bloqueado.
    let esperado = [
        (500.0, 109.285_64),
        (400.0, 136.796_23),
        (300.0, 143.000_87),
        (200.0, 143.000_87),
    ];
    for (jusante, lpm) in esperado {
        caudal("bocal", q(jusante), lpm);
        // O mesmo ao contrário.
        let volta = passa(Rede::default(), c, Regra::Bocal, jusante, 600.0);
        perto("ao contrário", volta, -q(jusante), 1e-9);
    }
    // Bloqueia em 0,52828 e não antes.
    assert_eq!(q(600.0 * 0.528), q(200.0));
    assert!(q(600.0 * 0.54) < q(200.0) - 0.03);
    // Bloqueado, o caudal segue a pressão da entrada.
    let dobro = passa(Rede::default(), c, Regra::Bocal, 1200.0, 200.0);
    perto("o dobro da pressão", dobro, 2.0 * q(200.0), 1e-6);
}

#[test]
fn e49_dinamica_do_carretel() {
    for passos in [1, 13, 100] {
        let mut carretel = CarretelContinuo::novo(0.02, Vec::new());
        carretel.pedido = 1.0;
        let anda = |c: &mut CarretelContinuo, segundos: f64| {
            for _ in 0..passos {
                c.anda(segundos / f64::from(passos));
            }
            c.posicao()
        };
        perto("aos 20 ms", anda(&mut carretel, 0.02), 0.632_12, 1e-5);
        perto("aos 100 ms", anda(&mut carretel, 0.08), 0.993_26, 1e-5);
    }
    // Ao inverter passa pelo zero, sem saltos.
    let mut carretel = CarretelContinuo::novo(0.02, Vec::new());
    carretel.poe(1.0);
    carretel.pedido = -1.0;
    let mut antes = 1.0;
    let mut ao_pe_do_zero = false;
    for _ in 0..1000 {
        carretel.anda(0.0001);
        let agora = carretel.posicao();
        assert!(agora < antes && antes - agora <= 0.01);
        ao_pe_do_zero |= agora.abs() < 0.005;
        antes = agora;
    }
    assert!(ao_pe_do_zero && antes < -0.98);
}

#[test]
fn e50_conservacao_nas_camaras() {
    // Uma bomba de 6 l/min numa câmara de 10 cm²: 10 cm/s, e outro tanto sai da outra.
    let mut rede = Rede::de_oleo();
    let t = rede.atmosfera();
    let [a, b] = haste_dupla(&mut rede, 100.0, 0.1);
    let regra = Regra::Deslocamento {
        lpm: 6.0,
        maxima_kpa: 10_000.0,
    };
    rede.liga(t, a, 0.0, regra);
    rede.liga(b, t, condutancia_orificio(20.0, 0.65, 850.0), Regra::Livre);
    let oleo = rede.oleo()[b];
    let (mut saiu, dt) = (0.0, 0.001);
    for _ in 0..1000 {
        rede.passo(dt);
        saiu += rede.caudal(1) * dt / 60.0;
    }
    perto("velocidade", rede.embolos[0].velocidade, 10.0, 0.05);
    caudal("a câmara que esvazia", rede.caudal(1), 6.0);
    let falta = oleo - rede.oleo()[b];
    perto("balanço", saiu, falta, 0.001 * (oleo + saiu));

    // No ar, com as duas câmaras fechadas e 200 N na haste: o que dá p·V constante e uma diferença
    // de 2 bar entre as câmaras é x² + 80·x − 400 = 0, ou 4,7214 cm.
    let mut rede = Rede::default();
    let [a, b] = haste_dupla(&mut rede, 400.0, 0.5);
    let ar = rede.ar_livre();
    rede.embolos[0].carga = 200.0;
    rede.passo(30.0);
    let andou = (0.5 - rede.embolos[0].posicao) * 20.0;
    perto("andou", andou, 4.721_36, 0.001);
    for camara in [a, b] {
        perto(
            "massa",
            rede.ar_livre()[camara],
            ar[camara],
            1e-4 * ar[camara],
        );
        let pv = rede.volumes[camara].kpa * rede.litros(camara);
        perto("p·V", pv, 80.0, 0.01);
    }
}

// --- Reguladores e bomba --------------------------------------------------------------------------

/// Uma redutora com a saída num volume de 0,1 l a `saida` bar manométricos, ao fim de 20 s.
fn reduz(mut rede: Rede, pedido: f64, entrada: f64, saida: f64, alivio: bool) -> (f64, bool) {
    let de = fixo(&mut rede, absoluta_kpa(entrada));
    let para = rede.volume(absoluta_kpa(saida), 0.1);
    let fora = alivio.then(|| rede.atmosfera());
    let c = condutancia_bocal(2.0, 1.0, 293.15);
    let redutora = rede.liga_redutora([de, para], fora, c, [absoluta_kpa(0.0), 15.0]);
    // 0 a 10 V são 0 a 8 bar.
    redutora.ajusta(&mut rede, absoluta_kpa(pedido * 0.8));
    rede.passo(20.0);
    let bar = (rede.volumes[para].kpa - 100.0) / 100.0;
    (bar, redutora.alcanca(&rede))
}

#[test]
fn e56_regulador_de_pressao() {
    for rede in redes() {
        for (entrada, saida, esperado, chega) in [
            (9.0, 0.0, 6.0, true),
            (4.0, 0.0, 4.0, false),
            // Com pressão a mais na saída, o alívio tira-a.
            (9.0, 7.5, 6.0, true),
        ] {
            let (bar, alcanca) = reduz(rede.clone(), 7.5, entrada, saida, true);
            perto("com alívio", bar, esperado, 0.005 * esperado);
            assert_eq!(alcanca, chega);
        }
        let (bar, _) = reduz(rede.clone(), 7.5, 9.0, 0.0, false);
        perto("sem alívio, a encher", bar, 6.0, 0.03);
        // Sem alívio, o que está preso na saída não tem por onde sair.
        let (bar, _) = reduz(rede, 7.5, 9.0, 7.5, false);
        perto("sem alívio, a mais", bar, 7.5, 1e-6);
    }
}

#[test]
fn e57_regulacao_de_caudal() {
    let regra = Regra::Compensada {
        lpm: 5.0,
        margem_kpa: 500.0,
    };
    let q = |queda: f64| passa(Rede::de_oleo(), 0.0, regra, 100.0 + queda, 100.0);
    caudal("a 10 bar", q(1000.0), 5.0);
    caudal("a 20 bar", q(2000.0), 5.0);
    // Com menos do que a margem, a abertura é a que há: 5 × √(2 / 5).
    caudal("a 2 bar", q(200.0), 3.162_28);
    caudal("ao contrário", q(-200.0), -3.162_28);
    assert!(regra.perde_compensacao(200.0) && !regra.perde_compensacao(1000.0));
    // Dentro de uma rede, com a queda repartida por um orifício: 50 bar, com 5 l/min nos dois.
    let mut rede = Rede::de_oleo();
    let (p, t) = (fixo(&mut rede, 5100.0), rede.atmosfera());
    let meio = rede.volume(100.0, 0.05);
    rede.liga(p, meio, 0.0, regra);
    rede.liga(
        meio,
        t,
        condutancia_orificio(2.0, 0.65, 850.0),
        Regra::Livre,
    );
    rede.passo(2.0);
    caudal("na rede", rede.caudal(1), 5.0);
}

#[test]
fn e58_bomba_proporcional() {
    let bomba = BombaProporcional {
        cm3_volta: 20.0,
        rendimento: 0.9,
        maxima_kpa: 25_000.0,
    };
    for (comando, sentido) in [(0.5, 1.0), (-0.5, -1.0)] {
        let mut rede = Rede::de_oleo();
        // 100 bar do lado que recebe.
        let kpa = [0.0, 10_000.0].map(|k| k + 100.0);
        let lados = if sentido > 0.0 { [0, 1] } else { [1, 0] };
        let nos = lados.map(|i: usize| fixo(&mut rede, kpa[i]));
        let ramo = bomba.liga(&mut rede, nos);
        assert_eq!(rede.caudal(ramo), 0.0);
        bomba.comanda(&mut rede, ramo, nos, 1500.0, comando);
        caudal("caudal", rede.caudal(ramo), 13.5);
        perto(
            "com sinal",
            bomba.lpm(1500.0, comando),
            sentido * 13.5,
            1e-9,
        );
        // Sai pelo segundo lado com o comando positivo, e pelo primeiro com o negativo.
        let sai = if sentido > 0.0 { nos[1] } else { nos[0] };
        assert_eq!(rede.ramos[ramo].para, sai);
        let kw = potencia_kw(rede.caudal(ramo), 10_000.0);
        perto("potência", kw, 2.25, 0.005 * 2.25);
    }
    // 100 bar × 10 cm³ / 2π, com a cilindrada a metade.
    perto("binário", bomba.binario(10_000.0, 0.5), 15.915_5, 1e-3);
}
