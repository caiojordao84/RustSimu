//! Válvulas de ar que não são direcionais: reguladora de caudal com retenção (`PVS4`),
//! alternância (`PVS1`), duas pressões (`PVS3`), escape rápido (`PVS2`) e reguladora de pressão
//! (`PVP1`), e as fontes e o tratamento de ar: fonte (`PPE1`), unidade de conservação (`PRV`) e
//! gerador de vácuo (`PAV1`). Os temporizadores (`PVG2`, `PVG3`) são válvulas direcionais, em `valvulas_fixas`.
//!
//! Nas que têm esfera, `pos` diz onde ela está: `0` no repouso, `1` empurrada pela via 2.

use crate::pneu::hidraulica::Desenho;
pub use crate::pneu::motores::svg_motor;
use crate::pneu::pecas_valvula as pecas;
use crate::pneu::symbols::TerminalSimbolo;

/// Corpo de 72 × 32 px entre os bornes 1 e 2, a 96 px um do outro.
fn corpo_horizontal(d: &mut Desenho) {
    d.abre("Ports")
        .linha(&[(0.0, 0.0), (12.0, 0.0)])
        .linha(&[(84.0, 0.0), (96.0, 0.0)]);
    d.encerra();
    d.abre("Body").caixa(12.0, -16.0, 72.0, 32.0);
    d.encerra();
}

/// Via de cima, ao centro, até ao meio do corpo.
fn via_de_cima(d: &mut Desenho, ate: f64) {
    d.abre("Port_3").linha(&[(48.0, -48.0), (48.0, ate)]);
    if ate >= 0.0 {
        d.disco(48.0, 0.0, 1.5);
    }
    d.encerra();
}

/// Esfera de raio 5 entre duas sedes, com o vértice em `x = 20` e `x = 76`; `a_direita` fecha
/// a sede da direita.
fn esfera_entre_sedes(d: &mut Desenho, a_direita: bool) {
    let recuo = 5.0 * std::f64::consts::SQRT_2;
    d.abre("Seats")
        .linha(&[(27.0, -7.0), (20.0, 0.0), (27.0, 7.0)])
        .linha(&[(69.0, -7.0), (76.0, 0.0), (69.0, 7.0)]);
    d.encerra();
    d.abre("Ball");
    if a_direita {
        let bola = 76.0 - recuo;
        d.linha(&[(12.0, 0.0), (bola - 5.0, 0.0)])
            .linha(&[(76.0, 0.0), (84.0, 0.0)])
            .circulo(bola, 0.0, 5.0);
    } else {
        let bola = 20.0 + recuo;
        d.linha(&[(12.0, 0.0), (20.0, 0.0)])
            .linha(&[(bola + 5.0, 0.0), (84.0, 0.0)])
            .circulo(bola, 0.0, 5.0);
    }
    d.encerra();
}

/// SVG e bornes de uma destas válvulas, ou `None` se a classe não é uma delas.
pub fn svg_valvula_ar(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let empurrada = pos >= 0.5;
    let mut d = Desenho::fino();
    match classe {
        crate::pneu::ar::REGULADORA => {
            pecas::reguladora_com_retencao(&mut d, 0.0, 0.0, 1.0, empurrada);
            d.letra(-2.0, -6.0, "1").letra(70.0, -6.0, "2");
            d.borne_px("1", 0.0, 0.0).borne_px("2", 72.0, 0.0);
        }
        "PVS1" => {
            corpo_horizontal(&mut d);
            esfera_entre_sedes(&mut d, !empurrada);
            via_de_cima(&mut d, 0.0);
            d.letra(-2.0, -6.0, "1")
                .letra(94.0, -6.0, "2")
                .letra(40.0, -42.0, "3");
            d.borne_px("1", 0.0, 0.0)
                .borne_px("2", 96.0, 0.0)
                .borne_px("3", 48.0, -48.0);
        }
        "PVS3" => {
            corpo_horizontal(&mut d);
            d.abre("Seats");
            for x in [32.0, 64.0] {
                d.linha(&[(x, -16.0), (x, -7.0)])
                    .linha(&[(x, 7.0), (x, 16.0)]);
            }
            d.encerra();
            d.abre("Shuttle")
                .linha(&[(12.0, 0.0), (24.0, 0.0)])
                .linha(&[(72.0, 0.0), (84.0, 0.0)])
                .linha(&[(24.0, -2.0), (72.0, -2.0)])
                .linha(&[(24.0, 2.0), (72.0, 2.0)])
                .linha(&[(24.0, -10.0), (24.0, 10.0)])
                .linha(&[(72.0, -10.0), (72.0, 10.0)]);
            d.encerra();
            via_de_cima(&mut d, -16.0);
            d.letra(-2.0, -6.0, "1")
                .letra(94.0, -6.0, "2")
                .letra(40.0, -42.0, "3");
            d.borne_px("1", 0.0, 0.0)
                .borne_px("2", 96.0, 0.0)
                .borne_px("3", 48.0, -48.0);
        }
        "PVS2" => {
            d.abre("Ports").linha(&[(0.0, 0.0), (12.0, 0.0)]);
            d.encerra();
            d.abre("Body").caixa(12.0, -16.0, 72.0, 32.0);
            d.encerra();
            esfera_entre_sedes(&mut d, !empurrada);
            via_de_cima(&mut d, 0.0);
            d.abre("Exhaust")
                .linha(&[(84.0, 0.0), (92.0, 0.0)])
                .triangulo_vazio([(92.0, -4.0), (92.0, 4.0), (100.0, 0.0)]);
            d.encerra();
            d.letra(-2.0, -6.0, "1")
                .letra(40.0, -42.0, "2")
                .letra(90.0, 14.0, "3");
            d.borne_px("1", 0.0, 0.0).borne_px("2", 48.0, -48.0);
        }
        "PVP1" => {
            d.abre("Ports")
                .linha(&[(0.0, 0.0), (0.0, 12.0)])
                .linha(&[(0.0, 60.0), (0.0, 72.0)]);
            d.encerra();
            d.abre("Body").caixa(-24.0, 12.0, 48.0, 48.0);
            d.encerra();
            d.abre("Flow");
            pecas::seta(&mut d, (0.0, 60.0), (0.0, 12.0));
            d.encerra();
            d.abre("Pilot")
                .tracejada(&[(0.0, 8.0), (-32.0, 8.0), (-32.0, 36.0), (-24.0, 36.0)])
                .disco(0.0, 8.0, 1.5);
            d.encerra();
            d.abre("Spring");
            let mola: Vec<(f64, f64)> = [0.0, 3.36, 5.12, 8.64, 10.4, 13.92, 16.0]
                .iter()
                .enumerate()
                .map(|(i, &x)| (24.0 + x, if i % 2 == 0 { 30.0 } else { 42.0 }))
                .collect();
            d.linha(&mola);
            pecas::regulacao(&mut d, (26.0, 49.0), (43.29, 20.9));
            d.encerra();
            d.letra(7.0, 3.0, "1").letra(7.0, 75.0, "2");
            d.borne_px("1", 0.0, 0.0).borne_px("2", 0.0, 72.0);
        }
        "PPE1" => {
            d.abre("Ports").linha(&[(0.0, 0.0), (0.0, 12.0)]);
            d.encerra();
            d.abre("Source").circulo(0.0, 24.0, 12.0).triangulo_vazio([
                (0.0, 16.0),
                (-6.928, 28.0),
                (6.928, 28.0),
            ]);
            d.encerra();
            d.borne_px("1", 0.0, 0.0);
        }
        "PRV" => unidade_de_conservacao(&mut d),
        "PAV1S" => ventosa(&mut d, empurrada),
        "PAR2" => return svg_motor(classe, empurrada),
        "PAV1" => {
            d.abre("Body").caixa(12.0, -16.0, 72.0, 32.0);
            d.encerra();
            d.abre("Ports")
                .linha(&[(0.0, 0.0), (12.0, 0.0)])
                .linha(&[(48.0, 4.0), (48.0, 48.0)])
                .linha(&[(36.0, 41.0), (48.0, 36.0), (60.0, 41.0)]);
            d.encerra();
            d.abre("Ejector").linha(&[(12.0, 0.0), (84.0, 0.0)]);
            // Os dois arcos quadráticos de vacuum_generator.svg, com a garganta em x = 48.
            for lado in [-1.0, 1.0] {
                let arco = std::array::from_fn::<_, 17, _>(|i| {
                    let t = (i as f64 - 8.0) / 8.0;
                    (48.0 + 17.0 * t, lado * (4.0 + 5.0 * t * t))
                });
                d.linha(&arco);
            }
            d.encerra();
            d.abre("Exhaust")
                .linha(&[(84.0, 0.0), (92.0, 0.0)])
                .triangulo_vazio([(92.0, -4.0), (92.0, 4.0), (100.0, 0.0)]);
            d.encerra();
            d.letra(-2.0, -6.0, "1")
                .letra(55.0, 51.0, "2")
                .letra(94.0, 12.0, "3");
            d.borne_px("1", 0.0, 0.0).borne_px("2", 48.0, 48.0);
        }
        _ => return None,
    }
    Some(d.fecha())
}

/// Unidade de conservação simplificada, entre os bornes 1 e 2 a 144 px: filtro com separador de
/// água, reguladora de pressão e manómetro, num invólucro a traço-ponto. Medidas de
/// `Docs/Estilo-Valvulas-SVG/fontes-ar/air_service_unit.svg`.
fn unidade_de_conservacao(d: &mut Desenho) {
    d.abre("Body");
    pecas::involucro(d, 8.0, -48.0, 128.0, 80.0);
    d.encerra();
    d.abre("Filter")
        .linha(&[
            (20.0, 0.0),
            (36.0, -16.0),
            (52.0, 0.0),
            (36.0, 16.0),
            (20.0, 0.0),
        ])
        .tracejada(&[(36.0, -16.0), (36.0, 16.0)])
        .linha(&[(28.0, 8.0), (44.0, 8.0)])
        .linha(&[(52.0, 0.0), (68.0, 0.0)]);
    d.encerra();
    d.abre("Regulator").caixa(68.0, -16.0, 32.0, 32.0);
    pecas::seta_fina(d, (72.0, 0.0), (96.0, 0.0), 8.0, 2.8);
    let mola: Vec<(f64, f64)> = [0.0, 3.36, 5.12, 8.64, 10.4, 13.92, 16.0]
        .iter()
        .enumerate()
        .map(|(i, &y)| (if i % 2 == 0 { 78.0 } else { 90.0 }, -16.0 - y))
        .collect();
    d.linha(&mola);
    pecas::regulacao(d, (71.0, -18.0), (99.1, -35.29));
    d.tracejada(&[(108.0, 0.0), (108.0, 24.0), (84.0, 24.0), (84.0, 16.0)])
        .disco(108.0, 0.0, 1.5);
    d.encerra();
    d.abre("Gauge")
        .circulo(120.0, -24.0, 10.0)
        .linha(&[(120.0, -14.0), (120.0, 0.0)])
        .disco(120.0, 0.0, 1.5);
    pecas::seta_fina(d, (114.5, -18.5), (125.5, -29.5), 4.95, 1.91);
    d.encerra();
    d.abre("Ports")
        .linha(&[(0.0, 0.0), (20.0, 0.0)])
        .linha(&[(100.0, 0.0), (144.0, 0.0)]);
    d.encerra();
    d.letra(-2.0, -6.0, "1").letra(142.0, -6.0, "2");
    d.borne_px("1", 0.0, 0.0).borne_px("2", 144.0, 0.0);
}

/// Ventosa simples, só com a via 1 (a ligar à via 2 de um gerador de vácuo): a ventosa de
/// `vacuum_suction_cup_*.svg` sem o ejetor nem a bobina. Com `agarrada`, a saia achata-se e a
/// peça sobe até ela.
fn ventosa(d: &mut Desenho, agarrada: bool) {
    d.abre("Ports").linha(&[(0.0, 0.0), (0.0, 24.0)]);
    d.encerra();
    let (saia, lado, peca) = if agarrada {
        (43.0, 31.0, 46.0)
    } else {
        (49.0, 27.0, 62.0)
    };
    d.abre("SuctionCup")
        .caixa(-12.0, 24.0, 24.0, 8.0)
        .linha(&[
            (-12.0, 32.0),
            (-lado, saia),
            (-lado, saia + 3.0),
            (lado, saia + 3.0),
            (lado, saia),
            (12.0, 32.0),
        ])
        .linha(&[(-lado, saia), (lado, saia)]);
    d.encerra();
    d.abre("Workpiece").caixa(-36.0, peca, 72.0, 8.0);
    for i in 0..8 {
        let x = -36.0 + 9.0 * f64::from(i);
        d.linha(&[(x, peca + 8.0), ((x + 8.0).min(36.0), peca)]);
    }
    d.encerra();
    d.letra(7.0, 3.0, "1");
    d.borne_px("1", 0.0, 0.0);
}

/// Peças desenhadas na posição que a simulação lhes dá: as que têm esfera e a ventosa.
pub fn animada(classe: &str) -> bool {
    tem_esfera(classe) || classe == VENTOSA
}

/// Ventosa simples.
pub const VENTOSA: &str = "PAV1S";

/// Classes com esfera, desenhadas na posição que a simulação lhes dá.
pub fn tem_esfera(classe: &str) -> bool {
    matches!(classe, crate::pneu::ar::REGULADORA | "PVS1" | "PVS2")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bornes_na_grelha_e_iguais_nas_duas_posicoes() {
        for c in [
            crate::pneu::ar::REGULADORA,
            "PVS1",
            "PVS3",
            "PVS2",
            "PVP1",
            "PPE1",
            "PRV",
            "PAV1",
            "PAV1S",
        ] {
            let (svg, base) = svg_valvula_ar(c, 0.0).unwrap();
            let (svg2, outro) = svg_valvula_ar(c, 1.0).unwrap();
            assert_eq!(base, outro, "{c}");
            for b in &base {
                assert_eq!((b.x % 3, b.y % 3), (0, 0), "{c} borne {}", b.nome);
            }
            crate::svg_symbol::parse_svg_content(&svg).expect(c);
            crate::svg_symbol::parse_svg_content(&svg2).expect(c);
        }
    }
}
