use super::*;

#[test]
fn mudar_vias_e_posicoes_da_sempre_uma_valvula_valida() {
    let base = ConfigValvula::predefinida_5_2();
    for &vias in VIAS {
        for n in [2, 3, 4] {
            let c = base.with_ways(vias).with_positions(n);
            assert!(c.valida(), "{vias} vias, {n} posições");
            assert!(ConfigValvula::de_codigo(&c.codigo()).is_some());
        }
    }
    let c = base.with_positions(3);
    assert_eq!(c.inicial, 1, "três posições: repousa no centro");
    assert!(c.casas[1].is_empty());
}

#[test]
fn o_codigo_guarda_tudo() {
    let mut c = ConfigValvula::predefinida_5_3();
    c.esquerdo.manual = Some(Manual::Alavanca);
    c.direito.pilotada = true;
    c.direito.pilotada_externa = true;
    c.dominante = Some(LadoId::Direito);
    c.reversivel = true;
    c.descricao = Some("Minha válvula; a de cima".into());
    let codigo = c.codigo();
    assert_eq!(ConfigValvula::de_codigo(&codigo), Some(c.clone()));
    // Maiúsculas não estragam a leitura (só a descrição muda).
    let lida = ConfigValvula::de_codigo(&codigo.to_ascii_uppercase()).unwrap();
    assert_eq!(lida.casas, c.casas);
    assert_eq!(lida.esquerdo, c.esquerdo);
}

#[test]
fn codigos_sem_sentido_sao_recusados() {
    assert!(ConfigValvula::de_codigo("VALV:V=7;C=X/X;I=0").is_none());
    assert!(ConfigValvula::de_codigo("VALV:V=3;C=1-9/X;I=0").is_none());
    assert!(ConfigValvula::de_codigo("VALV:V=3;C=X/X;I=2").is_none());
    assert!(ConfigValvula::de_codigo("PVWE4").is_none());
}

#[test]
fn bornes_na_grelha_e_iguais_em_todas_as_posicoes() {
    let mut todas = ConfigValvula::predefinicoes();
    let mut c = ConfigValvula::predefinida_5_2();
    c.esquerdo = Lado {
        eletro: Some(Eletro::Piloto),
        pilotada: true,
        pilotada_externa: true,
        manual: Some(Manual::Botao),
        mecanico: Some(Mecanico::Rolete),
        ..Lado::default()
    };
    c.direito = Lado {
        mola_pneumatica: true,
        mola_pneumatica_externa: true,
        eletro: Some(Eletro::Piloto),
        ..Lado::default()
    };
    todas.push(("Pilotada dos dois lados", c));
    for vias in VIAS {
        let mut c = ConfigValvula::predefinida_3_2();
        c.vias = *vias;
        c.casas = vec![Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        todas.push(("Quatro posições", c));
    }
    for (nome, c) in todas {
        assert!(c.valida(), "{nome}");
        let n = c.casas.len();
        let (_, base) = c.svg_na_posicao(c.inicial as f64);
        for p in [0.0, 0.5, (n - 1) as f64] {
            let (svg, bornes) = c.svg_na_posicao(p);
            assert_eq!(bornes, base, "{nome}: os bornes não andam com as casas");
            crate::symbols::svg_symbol::parse_svg_content(&svg).expect(nome);
        }
        for b in &base {
            assert_eq!(
                (b.x % 3, b.y % 3),
                (0, 0),
                "{nome}: borne {} fora da grelha",
                b.nome
            );
        }
        let mut nomes: Vec<&str> = base.iter().map(|b| b.nome.as_str()).collect();
        nomes.sort_unstable();
        nomes.dedup();
        assert_eq!(nomes.len(), base.len(), "{nome}: bornes repetidos");
    }
}

#[test]
fn pilotos_com_os_nomes_da_iso_5599() {
    let mut c = ConfigValvula::predefinida_5_2();
    c.esquerdo = Lado {
        eletro: Some(Eletro::Piloto),
        ..Lado::default()
    };
    c.direito = c.esquerdo.clone();
    assert_eq!(c.via_piloto(LadoId::Esquerdo), "14");
    assert_eq!(c.via_piloto(LadoId::Direito), "12");
    let bornes = c.bornes();
    assert!(bornes.contains(&"14".to_string()) && bornes.contains(&"12".to_string()));
}

#[test]
fn para_onde_vai_o_carretel() {
    let c = ConfigValvula::predefinida_5_2();
    assert_eq!(c.alvo(1, true, false), 0);
    assert_eq!(c.alvo(0, false, false), 1, "a mola devolve-a");
    let c = ConfigValvula::predefinida_5_3();
    assert_eq!(c.alvo(0, false, false), 1, "duas molas: centro");
    assert_eq!(c.alvo(1, true, true), 1, "sem dominante fica");
    let mut biestavel = ConfigValvula::predefinida_5_2();
    biestavel.direito = Lado {
        eletro: Some(Eletro::Solenoide),
        ..Lado::default()
    };
    assert_eq!(
        biestavel.alvo(0, false, false),
        0,
        "sem mola fica onde está"
    );
    biestavel.dominante = Some(LadoId::Direito);
    assert_eq!(biestavel.alvo(0, true, true), 1);
}

#[test]
fn descricoes() {
    assert_eq!(
        ConfigValvula::predefinida_5_2().descricao_gerada_in(Default::default()),
        "Válvula 5/2 solenoide, retorno por mola"
    );
    assert_eq!(
        ConfigValvula::predefinida_5_3().descricao_gerada_in(Default::default()),
        "Válvula 5/3 solenoide duplo, centrada por molas"
    );
    assert_eq!(
        ConfigValvula::predefinida_4_2().descricao_gerada_in(Default::default()),
        "Válvula 4/2 solenoide, retorno por mola (óleo)"
    );
}
