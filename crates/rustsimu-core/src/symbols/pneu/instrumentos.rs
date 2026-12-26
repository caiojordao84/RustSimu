//! Gerador de sinal, voltímetro e controladores de malha: os instrumentos dos circuitos com
//! sensores analógicos. Ainda não simulam.

use super::hidraulica::Desenho;
use super::symbols::TerminalSimbolo;

pub const GERADOR: &str = "Generator";
pub const VOLTIMETRO: &str = "VMeter";
pub const CONTROLADOR: &str = "LoopController";
pub const CONTROLADOR_PID: &str = "LoopControllerPID";

/// Só chegam pela importação de um `.ct`: não estão na biblioteca de peças.
pub const CLASSES: [&str; 4] = [GERADOR, VOLTIMETRO, CONTROLADOR, CONTROLADOR_PID];

/// Onde estavam os bornes até à versão 6 da grelha (ver `grid_migration`), em unidades da folha.
pub(crate) fn bornes_v6(classe: &str) -> &'static [(i32, i32)] {
    match classe {
        GERADOR | VOLTIMETRO => &[(0, 0), (6, 0)],
        CONTROLADOR | CONTROLADOR_PID => &[(-6, 0), (0, 0), (6, 0)],
        _ => &[],
    }
}

/// O nome de origem de cada borne e o canto onde a folha o escreve: ao lado do condutor nos de cima
/// e nos de baixo, por cima dele nos de lado.
pub(super) fn nomes(classe: &str) -> &'static [(&'static str, (i32, i32))] {
    match classe {
        GERADOR => &[("1", (-2, -2)), ("2", (-5, 4))],
        VOLTIMETRO => &[("1", (1, 1)), ("2", (1, 10))],
        CONTROLADOR | CONTROLADOR_PID => &[
            ("24V", (1, 1)),
            ("0V", (1, 16)),
            ("w", (-14, 4)),
            ("x", (-14, 10)),
            ("y", (13, 7)),
        ],
        _ => &[],
    }
}

pub(super) fn svg(classe: &str) -> Option<(String, Vec<TerminalSimbolo>)> {
    let mut d = Desenho::fino();
    match classe {
        GERADOR => gerador(&mut d),
        VOLTIMETRO => voltimetro(&mut d),
        CONTROLADOR => controlador(&mut d, false),
        CONTROLADOR_PID => controlador(&mut d, true),
        _ => return None,
    }
    Some(d.fecha())
}

/// Um `G` e uma onda numa caixa; a saída à direita e a referência por baixo.
fn gerador(d: &mut Desenho) {
    d.caixa(-72.0, -24.0, 48.0, 48.0);
    d.simbolo(-48.0, -8.0, 20.0, "G");
    let onda = |k: i32| {
        let x = f64::from(k) / 12.0;
        let y = 12.0 - 6.0 * (x * std::f64::consts::TAU).sin();
        (-62.0 + 28.0 * x, y)
    };
    d.linha(&(0..=12).map(onda).collect::<Vec<_>>());
    d.linha(&[(-24.0, 0.0), (0.0, 0.0)]).borne_px("1", 0.0, 0.0);
    d.linha(&[(-48.0, 24.0), (-48.0, 48.0)])
        .borne_px("2", -48.0, 48.0);
}

/// O círculo com o `V` dos instrumentos de medida, à altura dos contactos.
fn voltimetro(d: &mut Desenho) {
    d.circulo(0.0, 48.0, 24.0);
    d.simbolo(0.0, 48.0, 24.0, "V");
    d.linha(&[(0.0, 0.0), (0.0, 24.0)]).borne_px("1", 0.0, 0.0);
    d.linha(&[(0.0, 72.0), (0.0, 96.0)])
        .borne_px("2", 0.0, 96.0);
}

/// O valor pedido `w` menos o medido `x`, e o bloco que dá a saída `y`. O controlador simples
/// mostra a resposta a um degrau; o PID, o nome.
fn controlador(d: &mut Desenho, pid: bool) {
    d.caixa(-72.0, 24.0, 144.0, 96.0);
    d.circulo(-40.0, 72.0, 8.0);
    d.linha(&[(-72.0, 48.0), (-40.0, 48.0), (-40.0, 64.0)]);
    d.linha(&[(-72.0, 96.0), (-40.0, 96.0), (-40.0, 80.0)]);
    d.linha(&[(-32.0, 90.0), (-24.0, 90.0)]); // o sinal menos do valor medido
    d.linha(&[(-32.0, 72.0), (-8.0, 72.0)]);
    d.caixa(-8.0, 48.0, 64.0, 48.0);
    d.linha(&[(56.0, 72.0), (72.0, 72.0)]);
    if pid {
        d.simbolo(24.0, 72.0, 18.0, "PID");
    } else {
        d.linha(&[(4.0, 88.0), (14.0, 88.0), (14.0, 72.0), (44.0, 56.0)]);
    }
    d.linha(&[(0.0, 0.0), (0.0, 24.0)])
        .borne_px("24V", 0.0, 0.0);
    d.linha(&[(0.0, 120.0), (0.0, 144.0)])
        .borne_px("0V", 0.0, 144.0);
    d.linha(&[(-120.0, 48.0), (-72.0, 48.0)])
        .borne_px("w", -120.0, 48.0);
    d.linha(&[(-120.0, 96.0), (-72.0, 96.0)])
        .borne_px("x", -120.0, 96.0);
    d.linha(&[(72.0, 72.0), (120.0, 72.0)])
        .borne_px("y", 120.0, 72.0);
}

#[cfg(test)]
mod tests;
