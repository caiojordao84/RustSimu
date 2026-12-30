//! O papel em que se desenham os atuadores de ar: as formas por camadas, em px a partir da primeira
//! via, e as vias com o nome.

use std::fmt::Write as _;

use super::TerminalSimbolo;

pub(super) type Ponto = (f64, f64);

/// Para onde sai o tubo de uma via.
#[derive(Clone, Copy)]
pub(super) enum Lado {
    Norte,
    Sul,
    Oeste,
}

/// Um desenho a meio. As formas pintam-se pela ordem em que se escrevem.
#[derive(Default)]
pub(super) struct Tela {
    camadas: Vec<(&'static str, String)>,
    nomes: String,
    vias: Vec<(&'static str, i32, i32, Lado)>,
    /// Onde fica a origem do que se desenha a seguir.
    pub origem: Ponto,
    /// Se o que se desenha a seguir fica de pernas para o ar.
    pub virada: bool,
}

/// Um número sem zeros a mais.
fn n(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0 + 0.0
}

impl Tela {
    pub fn camada(&mut self, nome: &'static str) -> &mut Self {
        self.camadas.push((nome, String::new()));
        self
    }

    fn escreve(&mut self, forma: std::fmt::Arguments) -> &mut Self {
        if let Some((_, texto)) = self.camadas.last_mut() {
            let _ = writeln!(texto, "      {forma}");
        }
        self
    }

    fn ponto(&self, (x, y): Ponto) -> Ponto {
        let y = if self.virada { -y } else { y };
        (n(x + self.origem.0), n(y + self.origem.1))
    }

    pub fn linha(&mut self, pontos: &[Ponto]) -> &mut Self {
        self.tracos(pontos, "")
    }

    pub fn tracejada(&mut self, pontos: &[Ponto]) -> &mut Self {
        self.tracos(pontos, r#" stroke-dasharray="3 2""#)
    }

    fn tracos(&mut self, pontos: &[Ponto], estilo: &str) -> &mut Self {
        for par in pontos.windows(2) {
            let ((x1, y1), (x2, y2)) = (self.ponto(par[0]), self.ponto(par[1]));
            self.escreve(format_args!(
                r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"{estilo}/>"#
            ));
        }
        self
    }

    fn retangulo(&mut self, [x, y, w, h]: [f64; 4], estilo: &str) -> &mut Self {
        let (a, b) = (self.ponto((x, y)), self.ponto((x + w, y + h)));
        let (x, y) = (a.0.min(b.0), a.1.min(b.1));
        let (w, h) = (n((a.0 - b.0).abs()), n((a.1 - b.1).abs()));
        self.escreve(format_args!(
            r#"<rect x="{x}" y="{y}" width="{w}" height="{h}"{estilo}/>"#
        ))
    }

    /// Só o contorno.
    pub fn caixa(&mut self, area: [f64; 4]) -> &mut Self {
        self.retangulo(area, "")
    }

    /// Com o fundo da folha, à frente do que está por trás.
    pub fn frente(&mut self, area: [f64; 4]) -> &mut Self {
        self.retangulo(area, r#" fill="white""#)
    }

    pub fn cheia(&mut self, area: [f64; 4]) -> &mut Self {
        self.retangulo(area, r##" fill="#000000" stroke="none""##)
    }

    pub fn disco(&mut self, centro: Ponto, raio: f64) -> &mut Self {
        let (x, y) = self.ponto(centro);
        self.escreve(format_args!(
            r##"<circle cx="{x}" cy="{y}" r="{raio}" fill="#000000" stroke="none"/>"##
        ))
    }

    fn poligono(&mut self, pontos: &[Ponto], estilo: &str) -> &mut Self {
        let pontos: Vec<String> = (pontos.iter())
            .map(|&p| {
                let (x, y) = self.ponto(p);
                format!("{x},{y}")
            })
            .collect();
        let pontos = pontos.join(" ");
        self.escreve(format_args!(r#"<polygon points="{pontos}"{estilo}/>"#))
    }

    pub fn triangulo(&mut self, pontos: [Ponto; 3]) -> &mut Self {
        self.poligono(&pontos, "")
    }

    /// Uma seta de `de` até `ate`, com a ponta deste comprimento e desta meia largura.
    pub fn seta(&mut self, de: Ponto, ate: Ponto, [comprimento, meia]: [f64; 2]) -> &mut Self {
        let (dx, dy) = (ate.0 - de.0, ate.1 - de.1);
        let m = dx.hypot(dy);
        let (ux, uy) = (dx / m, dy / m);
        let base = (ate.0 - ux * comprimento, ate.1 - uy * comprimento);
        self.linha(&[de, base]);
        let pontos = [
            ate,
            (base.0 - uy * meia, base.1 + ux * meia),
            (base.0 + uy * meia, base.1 - ux * meia),
        ];
        self.poligono(&pontos, r##" fill="#000000" stroke="none""##)
    }

    /// Um arco no sentido dos ponteiros do relógio.
    pub fn arco(&mut self, de: Ponto, raio: f64, ate: Ponto) -> &mut Self {
        let ((x1, y1), (x2, y2)) = (self.ponto(de), self.ponto(ate));
        self.escreve(format_args!(
            r#"<path d="M{x1} {y1} A{raio} {raio} 0 0 1 {x2} {y2}"/>"#
        ))
    }

    /// Uma via, com o nome a começar em `texto`.
    pub fn via(
        &mut self,
        nome: &'static str,
        (x, y): (i32, i32),
        lado: Lado,
        (tx, ty): Ponto,
    ) -> &mut Self {
        debug_assert!(x % 24 == 0 && y % 24 == 0, "via {nome} fora da grelha");
        let _ = writeln!(
            self.nomes,
            r##"    <text x="{tx}" y="{ty}" font-size="6.5" font-family="Arial, sans-serif" font-weight="bold" fill="#000000" stroke="none" data-texto="exato">{nome}</text>"##
        );
        self.vias.push((nome, x, y, lado));
        self
    }

    /// O SVG com esta moldura (x, y, largura e altura), e as vias em unidades da folha.
    pub fn fecha(&self, [x, y, w, h]: [i32; 4]) -> (String, Vec<TerminalSimbolo>) {
        let mut out = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {y} {w} {h}" data-generator="rustsimu-simbolos" data-standard="48px" data-ordem="documento" width="{w}" height="{h}" color="#000000">
  <g id="Layer_1" fill="none" stroke="#000000" stroke-width="1" stroke-linecap="round" stroke-linejoin="round">
"##
        );
        for (nome, formas) in &self.camadas {
            let _ = write!(out, "    <g id=\"{nome}\">\n{formas}    </g>\n");
        }
        let _ = write!(
            out,
            "  </g>\n  <g id=\"Port_Names\">\n{}  </g>\n  <g id=\"Connectors\">\n",
            self.nomes
        );
        for (i, (nome, x, y, lado)) in self.vias.iter().enumerate() {
            let lado = match lado {
                Lado::Norte => "n",
                Lado::Sul => "s",
                Lado::Oeste => "w",
            };
            let _ = writeln!(
                out,
                r##"    <circle class="qet-terminal" cx="{x}" cy="{y}" r="4" fill="#dc2626" stroke="none" data-pin="{i}" data-orientation="{lado}" data-kind="fluid" data-name="{nome}"/>"##
            );
        }
        out.push_str("  </g>\n</svg>\n");
        let vias = (self.vias.iter())
            .map(|&(nome, x, y, _)| TerminalSimbolo {
                nome: nome.into(),
                x: x / 8,
                y: y / 8,
            })
            .collect();
        (out, vias)
    }
}
