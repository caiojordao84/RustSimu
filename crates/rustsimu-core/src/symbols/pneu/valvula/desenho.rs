//! O desenho da válvula, com o carretel em qualquer ponto do curso.

use super::{ConfigValvula, LadoId, Ligacao, Meio, BASE, COLUNA, ELEMENTO, FUNDO, TOPO};
use crate::symbols::pneu::hidraulica::Desenho;
use crate::symbols::pneu::valvula::Eletro;
use crate::symbols::pneu::{pecas_valvula as pecas, TerminalSimbolo};

impl ConfigValvula {
    /// Desenho com as casas na posição contínua `p` (`0` = casa da esquerda debaixo dos bornes).
    pub fn svg_na_posicao(&self, p: f64) -> (String, Vec<TerminalSimbolo>) {
        self.desenha(p, &Montagem::default())
    }

    /// Como [`Self::svg_na_posicao`], para uma válvula com os bornes em sítios próprios.
    pub(crate) fn desenha(&self, p: f64, m: &Montagem) -> (String, Vec<TerminalSimbolo>) {
        let mut d = Desenho::fino();
        self.desenha_em(&mut d, p, m);
        if let Some(ordem) = m.bornes {
            d.ordena_bornes(ordem);
        }
        d.fecha()
    }

    /// Junta a válvula a um desenho que pode ter outras.
    pub(in crate::symbols::pneu) fn desenha_em(&self, d: &mut Desenho, p: f64, m: &Montagem) {
        let n = self.casas.len();
        let p = p.clamp(0.0, (n - 1) as f64);
        let (cols, disp) = self.disposicao();
        let largura = COLUNA * cols as f64;
        let caixa_x = |i: usize, p: f64| m.dx - COLUNA / 2.0 + largura * (i as f64 - p);
        let lugar = |num: u8| disp.iter().find(|v| v.0 == num).map(|v| (v.1, v.2));
        let meio = (TOPO + BASE) / 2.0;

        // Casas.
        for (i, casa) in self.casas.iter().enumerate() {
            d.abre(&format!("Position_{}{}", i + 1, m.sufixo));
            let x0 = caixa_x(i, p);
            d.caixa(x0, TOPO, largura, BASE - TOPO);
            let coluna = |c: usize| x0 + COLUNA / 2.0 + COLUNA * c as f64;
            let ponto =
                |num: u8| lugar(num).map(|(topo, c)| (coluna(c), if topo { TOPO } else { BASE }));
            let juntas = self.juntas(casa);
            for grupo in &juntas {
                let pontos: Vec<_> = grupo.iter().filter_map(|&v| ponto(v)).collect();
                pecas::juncao(d, &pontos, meio);
            }
            for &(a, b) in casa
                .iter()
                .filter(|l| !juntas.iter().any(|g| g.contains(&l.0)))
            {
                let (Some(pa), Some(pb)) = (ponto(a), ponto(b)) else {
                    continue;
                };
                if pa.1 != pb.1 {
                    pecas::seta(d, pa, pb);
                } else {
                    pecas::ligacao_u(d, pa, pb, meio);
                }
            }
            for &(num, topo, c) in &disp {
                if !casa.iter().any(|&(a, b)| a == num || b == num) {
                    let (y, sentido) = if topo { (TOPO, 1.0) } else { (BASE, -1.0) };
                    pecas::tampao(d, coluna(c), y, sentido);
                }
            }
            d.encerra();
        }

        // Vias principais, fixas, por cima da casa inicial.
        d.abre(&format!("Ports{}", m.sufixo));
        // Um nome mais comprido fica mais afastado da linha.
        let recuo = match self.meio {
            Meio::Oleo => 9.0,
            Meio::Ar if m.sufixo.is_empty() => 8.0,
            Meio::Ar => 16.0,
        };
        for &(num, topo, c) in &disp {
            let x = m.dx + COLUNA * c as f64;
            let nome = format!("{}{}", self.nome_via(num), m.sufixo);
            let borne = match m.bornes {
                None => Some(x),
                Some(_) => m.borne(&nome).map(|b| b.0),
            };
            if topo {
                d.linha(&[(x, 0.0), (x, TOPO)])
                    .letra(x - recuo, -1.4, &nome)
                    .borne_px(&nome, x, 0.0);
                continue;
            }
            let bx = borne.unwrap_or(x);
            if borne.is_none() || self.escape(num) {
                // Com ou sem borne, a ponta do escape acaba onde se liga um tubo.
                d.linha(&[(x, BASE), (x, FUNDO - 8.0)]);
                pecas::escape(d, x, FUNDO - 8.0);
            } else if bx == x {
                d.linha(&[(x, BASE), (x, FUNDO)]);
            } else {
                let volta = FUNDO - 6.0;
                d.linha(&[(x, BASE), (x, volta), (bx, volta), (bx, FUNDO)]);
            }
            d.letra(bx - recuo, FUNDO + 6.6, &nome);
            if borne.is_some() {
                d.borne_px(&nome, bx, FUNDO);
            }
        }
        d.encerra();

        // Acionamentos, que andam com as casas. Os bornes de pilotagem ficam fixos, para lá do
        // ponto mais afastado a que o acionamento chega.
        let ultima = (n - 1) as f64;
        for l in [LadoId::Esquerdo, LadoId::Direito] {
            let (s, x_agora, x_extremo) = match l {
                LadoId::Esquerdo => (-1.0, caixa_x(0, p), caixa_x(0, ultima)),
                LadoId::Direito => (
                    1.0,
                    caixa_x(n - 1, p) + largura,
                    caixa_x(n - 1, 0.0) + largura,
                ),
            };
            self.desenha_lado(d, m, l, s, x_agora, x_extremo);
        }
    }

    /// No óleo, as vias de uma casa que se juntam três ou mais desenham-se como uma derivação.
    fn juntas(&self, casa: &[Ligacao]) -> Vec<Vec<u8>> {
        let mut grupos: Vec<Vec<u8>> = Vec::new();
        for &(a, b) in casa.iter().filter(|_| self.meio == Meio::Oleo) {
            let (mut novo, outros): (Vec<_>, Vec<_>) =
                (grupos.into_iter()).partition(|g| g.contains(&a) || g.contains(&b));
            novo.push(vec![a, b]);
            let mut junto = novo.concat();
            junto.sort_unstable();
            junto.dedup();
            grupos = outros;
            grupos.push(junto);
        }
        grupos.retain(|g| g.len() > 2);
        grupos
    }

    /// Acionamentos de um lado. `s` é `-1` à esquerda e `1` à direita; `x` é a aresta da casa.
    fn desenha_lado(
        &self,
        d: &mut Desenho,
        m: &Montagem,
        l: LadoId,
        s: f64,
        x: f64,
        x_extremo: f64,
    ) {
        let lado = self.lado(l);
        let meio = self.meio;
        // Comandos em cima e molas em baixo, a um quarto da altura da casa. Um lado só com um
        // deles fica a meia altura, salvo se tiver um borne, que fica na linha da grelha.
        let centro = (TOPO + BASE) / 2.0;
        let borne_fixo = lado.piloto()
            || lado.pilotada && lado.pilotada_externa
            || lado.mola_pneumatica && lado.mola_pneumatica_externa
            || m.contacto && lado.mecanico.is_some();
        let so_um = !(lado.retorno() && lado.comandado()) && !borne_fixo;
        let quarto = (BASE - TOPO) / 4.0;
        let (y, y_mola) = if so_um {
            (centro, centro)
        } else {
            (TOPO + quarto, BASE - quarto)
        };
        let em = |dx: f64, y: f64| pecas::Sitio {
            x: x + s * dx,
            y,
            s,
        };
        let via_comando = m.comandos[usize::from(l == LadoId::Direito)]
            .map(str::to_string)
            .unwrap_or_else(|| self.via_piloto(l));
        let nome_borne = |d: &mut Desenho, nome: &str, px: f64, py: f64| {
            d.letra(px - 3.0, py - 6.0, nome).borne_px(nome, px, py);
        };

        let mut k = 0.0;
        if lado.mola {
            k += pecas::mola(d, em(k, y_mola));
        }
        if lado.mola_pneumatica {
            k += pecas::mola_pneumatica(d, em(k, y_mola), meio);
            if lado.mola_pneumatica_externa {
                let reserva = if lado.mola { 2.0 } else { 1.0 } * ELEMENTO;
                let px = grelha_fora(x_extremo + s * (reserva + 12.0), s);
                d.tracejada(&[(x + s * k, y_mola), (px, y_mola), (px, FUNDO)]);
                nome_borne(d, self.via_mola_pneumatica(l), px, FUNDO);
            }
        }

        // Comandos, da casa para fora. `reserva` é o espaço que os bornes contam.
        let (mut k, mut reserva) = (0.0, 0.0);
        if lado.pilotada {
            if lado.pilotada_externa {
                let cx = x + s * 6.0;
                let px = grelha_fora(x_extremo + s * 6.0, s);
                d.tracejada(&[(cx, y - 8.0), (cx, 0.0), (px, 0.0)]);
                let nome = m.alimentacao.unwrap_or(self.via_alimentacao(l));
                nome_borne(d, nome, px, 0.0);
            }
            k += pecas::servopiloto(d, em(k, y), meio);
            reserva += ELEMENTO / 2.0;
        }
        if lado.solenoide() {
            if m.letras {
                let letra = if l == LadoId::Esquerdo { "a" } else { "b" };
                d.letra(x + s * (k + 8.0) - 1.8, y - 10.1, letra);
            }
            k += if lado.eletro == Some(Eletro::SolenoidePiloto) {
                pecas::solenoide_com_piloto(d, em(k, y), meio)
            } else {
                pecas::solenoide(d, em(k, y))
            };
            reserva += ELEMENTO + 6.0;
        }
        if let Some(manual) = lado.manual {
            k += pecas::manual(d, em(k, y), manual, self.casas.len());
            reserva += ELEMENTO;
        }
        if let Some(mecanico) = lado.mecanico {
            k += pecas::mecanico(d, em(k, y), mecanico);
            reserva += ELEMENTO;
            // Nas válvulas do FluidSIM o ponto de contacto com o cilindro tem um borne.
            if m.contacto {
                let px = grelha_fora(x_extremo + s * (reserva + 12.0), s);
                d.tracejada(&[(x + s * k, y), (px, y)]);
                nome_borne(d, &via_comando, px, y);
            }
        }
        // O piloto fica na ponta, para a linha de pilotagem não atravessar os outros comandos, e o
        // borne, fixo, à frente de tudo.
        if lado.piloto() {
            k += pecas::piloto(d, em(k, y), meio);
            reserva += ELEMENTO;
            let px = grelha_fora(x_extremo + s * (reserva + 12.0), s);
            d.tracejada(&[(x + s * k, y), (px, y)]);
            nome_borne(d, &via_comando, px, y);
        }
    }
}

/// Onde assentar o desenho de uma válvula. Por omissão os bornes saem da configuração.
#[derive(Default)]
pub(crate) struct Montagem {
    /// Desvio horizontal da primeira coluna de vias em relação à âncora, em px.
    pub dx: f64,
    /// Escreve "a" e "b" por cima dos solenoides.
    pub letras: bool,
    /// O acionamento mecânico tem um borne (o ponto de contacto das válvulas do FluidSIM).
    pub contacto: bool,
    /// Nomes dos bornes de comando (pilotagem ou contacto) da esquerda e da direita, quando não
    /// são os da ISO 5599.
    pub comandos: [Option<&'static str>; 2],
    /// O nome do borne da alimentação externa da pilotagem, quando não é o da configuração.
    pub alimentacao: Option<&'static str>,
    /// O que se junta ao número das vias, numa peça com mais do que uma válvula (`.1`).
    pub sufixo: &'static str,
    /// Bornes das vias, em unidades de folha; uma via que falte aqui é um escape sem borne.
    pub bornes: Option<&'static [(&'static str, i32, i32)]>,
}

impl Montagem {
    /// Posição em px de um borne fixo.
    fn borne(&self, nome: &str) -> Option<(f64, f64)> {
        self.bornes?
            .iter()
            .find(|b| b.0 == nome)
            .map(|b| (f64::from(b.1) * 8.0, f64::from(b.2) * 8.0))
    }
}

/// Primeira posição da grelha de 24 px para fora (`s` = -1 à esquerda, 1 à direita).
fn grelha_fora(x: f64, s: f64) -> f64 {
    if s < 0.0 {
        (x / 24.0).floor() * 24.0
    } else {
        (x / 24.0).ceil() * 24.0
    }
}

/// SVG de uma válvula configurável: `acionada` desenha-a na primeira posição que não a inicial.
pub fn svg(codigo: &str, acionada: bool) -> Option<(String, Vec<TerminalSimbolo>)> {
    let c = ConfigValvula::de_codigo(codigo)?;
    let p = if acionada {
        if c.inicial == 0 {
            1
        } else {
            0
        }
    } else {
        c.inicial
    };
    Some(c.svg_na_posicao(p as f64))
}

/// SVG de uma chave do cache de desenhos: o código, o código com `_active` ou com `_q<permilagem>`
/// (posição contínua durante a simulação, de `0` = casa da esquerda a `1000` = da direita).
pub fn svg_da_chave(chave: &str) -> Option<String> {
    if let Some(codigo) = chave.strip_suffix("_active") {
        return svg(codigo, true).map(|s| s.0);
    }
    if let Some((codigo, q)) = chave.rsplit_once("_q") {
        if let Ok(permil) = q.parse::<u32>() {
            let c = ConfigValvula::de_codigo(codigo)?;
            let p = f64::from(permil.min(1000)) / 1000.0 * (c.casas.len() - 1) as f64;
            return Some(c.svg_na_posicao(p).0);
        }
    }
    svg(chave, false).map(|s| s.0)
}

/// Permilagem da posição `i` na escala de [`svg_da_chave`].
pub fn permil_da_posicao(c: &ConfigValvula, i: usize) -> u64 {
    (i as u64 * 1000) / (c.casas.len() as u64 - 1).max(1)
}
