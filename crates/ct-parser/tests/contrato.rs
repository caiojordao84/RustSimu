//! P0 — contrato local: ar ≠ potencial elétrico; válvula = tabela de vias.

use ct_parser::contrato::{
    pressao_e_eletricidade_sao_tipos_distintos, Acionamento, Borne, Condutor, CursoCilindro,
    ErroContrato, Esquema, EstadoCarretel, ItemEsquema, NoFluido, ParVias, PotencialEletrico,
    Valvula, GRADE_PX, RAIO_BORNE_PX,
};

#[test]
fn pressao_nao_e_potencial_eletrico() {
    assert!(pressao_e_eletricidade_sao_tipos_distintos());
    assert_eq!(NoFluido::Suprimento.rotulo(), "suprimento");
    assert_eq!(PotencialEletrico::L1.rotulo(), "L1");
    assert_ne!(
        NoFluido::Suprimento.rotulo(),
        PotencialEletrico::L1.rotulo()
    );
    assert_ne!(NoFluido::Escape.rotulo(), PotencialEletrico::N.rotulo());
    assert_ne!(
        NoFluido::SemPressao.rotulo(),
        PotencialEletrico::None.rotulo()
    );
}

#[test]
fn grade_espelha_rustsimu() {
    assert_eq!(GRADE_PX, 48);
    assert_eq!(RAIO_BORNE_PX, 4);
}

#[test]
fn valvula_5_2_liga_pares_por_estado() {
    // Repouso: 1–2 e 4–5. Acionado: 1–4 e 2–3.
    let mut v = Valvula::nova(
        EstadoCarretel::Repouso,
        vec![
            (
                EstadoCarretel::Repouso,
                vec![ParVias::novo("1", "2"), ParVias::novo("4", "5")],
            ),
            (
                EstadoCarretel::Acionado,
                vec![ParVias::novo("1", "4"), ParVias::novo("2", "3")],
            ),
        ],
        vec![Acionamento::Manual],
    );

    assert!(v.via_liga("1", "2"));
    assert!(v.via_liga("4", "5"));
    assert!(!v.via_liga("1", "4"));
    assert_eq!(v.pares_ligados().len(), 2);

    v.estado = EstadoCarretel::Acionado;
    assert!(v.via_liga("1", "4"));
    assert!(v.via_liga("2", "3"));
    assert!(!v.via_liga("1", "2"));
}

#[test]
fn cilindro_e_binario() {
    assert_eq!(CursoCilindro::default(), CursoCilindro::Recolhido);
    assert_ne!(CursoCilindro::Recolhido, CursoCilindro::Avancado);
}

#[test]
fn esquema_alinhado_a_schematic_item() {
    let item = ItemEsquema::novo(
        1,
        "pneu.valve.5_2",
        "-V1",
        GRADE_PX * 2,
        GRADE_PX * 3,
        0,
        vec![
            Borne::novo("1", GRADE_PX * 2, GRADE_PX * 4),
            Borne::novo("2", GRADE_PX * 3, GRADE_PX * 4),
        ],
    )
    .expect("orientação 0 válida");

    assert_eq!(item.concept_id, "pneu.valve.5_2");
    assert_eq!(item.borne("1").map(|b| (b.x, b.y)), Some((96, 192)));
    assert!(matches!(
        ItemEsquema::novo(2, "x", "-A1", 0, 0, 8, vec![]),
        Err(ErroContrato::Orientacao(8))
    ));

    let mut esquema = Esquema::default();
    esquema.itens.push(item);
    esquema.condutores.push(Condutor {
        id: 10,
        x1: 96,
        y1: 192,
        x2: 144,
        y2: 192,
        eletrico: false,
    });
    assert_eq!(esquema.itens.len(), 1);
    assert_eq!(
        esquema.condutores[0].x2 - esquema.condutores[0].x1,
        GRADE_PX
    );
}
