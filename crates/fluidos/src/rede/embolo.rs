//! O êmbolo de um cilindro, de um atuador rotativo ou de um músculo: a força das câmaras contra a
//! mola, a massa, o atrito e a carga.
//!
//! Um atuador que gira calcula-se como um que anda a 1 cm do eixo: a força em N é o binário em
//! N·cm, a área em cm² é o volume em cm³ por radiano, e o curso em cm é o ângulo em radianos.

use super::ATMOSFERA_KPA;

/// N por kPa·cm².
const FORCA: f64 = 0.1;
/// N por kg·cm/s².
const DE_CM: f64 = 0.01;

/// Um volume que o êmbolo faz crescer ou diminuir.
#[derive(Debug, Clone, PartialEq)]
pub struct Camara {
    pub volume: usize,
    /// A área (cm²) com o êmbolo em `x`, de 0 a 1: `[0] + [1]·x + [2]·x²`. Positiva se a pressão
    /// empurra para o avanço. Só a de um músculo muda pelo caminho.
    pub area: [f64; 3],
    /// O volume com o êmbolo recolhido (cm³).
    pub inicio: f64,
}

impl Camara {
    /// A que empurra o êmbolo para o avanço.
    pub fn avanco(volume: usize, area: f64) -> Self {
        Self {
            volume,
            area: [area, 0.0, 0.0],
            inicio: 0.0,
        }
    }

    /// A que o recolhe, vazia no fim do curso.
    pub fn retorno(volume: usize, area: f64, curso: f64) -> Self {
        Self {
            volume,
            area: [-area, 0.0, 0.0],
            inicio: area * curso,
        }
    }

    fn area_em(&self, x: f64) -> f64 {
        self.area[0] + self.area[1] * x + self.area[2] * x * x
    }

    /// Quanto a área muda com `x`.
    fn muda_em(&self, x: f64) -> f64 {
        self.area[1] + 2.0 * self.area[2] * x
    }

    /// O volume (cm³) com o êmbolo em `x`.
    fn cm3(&self, x: f64, curso: f64) -> f64 {
        let [a, b, c] = self.area;
        self.inicio + curso * x * (a + x * (b / 2.0 + x * c / 3.0))
    }
}

/// O que trava um êmbolo num só sentido, além do que o trava nos dois.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Trava {
    /// A força que só existe se ele andar (N): a de prensar uma peça.
    pub seca: f64,
    /// A que cresce com a velocidade (N·s/cm).
    pub viscosa: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Embolo {
    pub camaras: Vec<Camara>,
    /// Curso (cm).
    pub curso: f64,
    /// De 0 (recolhido) a 1 (avançado).
    pub posicao: f64,
    /// Positiva a avançar (cm/s).
    pub velocidade: f64,
    /// O que anda com ele (kg).
    pub massa: f64,
    /// A força da mola no princípio e no fim do curso (N), positiva se recolhe.
    pub mola: [f64; 2],
    /// O que o trava com a velocidade: a parte que cresce com ela (N·s/cm) e a que cresce com o
    /// quadrado (N·s²/cm²), que é o ar a passar pelas entradas do cilindro.
    pub atrito: [f64; 2],
    /// O atrito que não depende da velocidade (N).
    pub arranque: f64,
    /// A força que o tira do lugar, se for maior do que o arranque (N).
    pub preso: f64,
    /// Carga que se opõe ao avanço (N).
    pub carga: f64,
    /// O que o trava só a avançar e só a recuar.
    pub sentidos: [Trava; 2],
    /// O êmbolo que este empurra quando lhe toca, sem lhe estar preso.
    pub empurra: Option<usize>,
}

/// Onde fica um êmbolo ao fim de um passo.
#[derive(Debug, Clone, Default)]
pub(super) struct Andamento {
    pub posicao: f64,
    pub velocidade: f64,
    /// Quanto a posição muda com a pressão de cada volume.
    pub muda: Vec<(usize, f64)>,
}

/// O que empurra e o que trava um êmbolo, ou dois encostados, durante um passo.
struct Balanco {
    /// Com o impulso que traz (N).
    forca: f64,
    por_volume: Vec<(usize, f64)>,
    /// O que cresce com a velocidade, com o quadrado dela, e o atrito seco.
    trava: [f64; 3],
    sentidos: [Trava; 2],
    parado: bool,
    preso: f64,
}

impl Balanco {
    /// A velocidade (cm/s), e quanto ela muda por newton.
    fn velocidade(&self) -> (f64, f64) {
        let [b1, b2, seco] = self.trava;
        let sentido = self.sentidos[usize::from(self.forca < 0.0)];
        let (b1, seco) = (b1 + sentido.viscosa, seco + sentido.seca);
        let segura = if self.parado {
            (self.preso + sentido.seca).max(seco)
        } else {
            seco
        };
        if self.forca.abs() <= segura {
            return (0.0, 0.0);
        }
        let sobra = self.forca.abs() - seco;
        let raiz = (b1 * b1 + 4.0 * b2 * sobra).sqrt().max(1e-6);
        let modulo = 2.0 * sobra / (b1 + raiz).max(1e-6);
        (modulo * self.forca.signum(), 1.0 / raiz)
    }

    fn com(mut self, outro: Self) -> Self {
        self.forca += outro.forca;
        self.por_volume.extend(outro.por_volume);
        for (a, b) in self.trava.iter_mut().zip(outro.trava) {
            *a += b;
        }
        for (a, b) in self.sentidos.iter_mut().zip(outro.sentidos) {
            a.seca += b.seca;
            a.viscosa += b.viscosa;
        }
        self.parado &= outro.parado;
        self.preso += outro.preso;
        self
    }
}

impl Embolo {
    /// O volume que a câmara `n` tem neste êmbolo (l), com ele em `posicao`.
    pub(super) fn litros(&self, n: usize, posicao: f64) -> f64 {
        let camaras = self.camaras.iter().filter(|c| c.volume == n);
        camaras.map(|c| c.cm3(posicao, self.curso)).sum::<f64>() / 1000.0
    }

    /// O volume de cada câmara (l) com o êmbolo em `posicao`, e quanto cresce com ela.
    pub(super) fn cheias(&self, posicao: f64) -> impl Iterator<Item = (usize, f64, f64)> + '_ {
        self.camaras.iter().map(move |c| {
            let cresce = c.area_em(posicao) * self.curso / 1000.0;
            (c.volume, c.cm3(posicao, self.curso) / 1000.0, cresce)
        })
    }

    fn balanco(&self, pressoes: &[f64], dt: f64) -> Balanco {
        let x = self.posicao;
        let manometrica = |c: &Camara| pressoes[c.volume] - ATMOSFERA_KPA;
        let empurra = |c: &Camara| FORCA * manometrica(c) * c.area_em(x);
        let ar: f64 = self.camaras.iter().map(empurra).sum();
        let mola = self.mola[0] + (self.mola[1] - self.mola[0]) * x;
        let inercia = self.massa * DE_CM / dt;
        // O que a força perde com o caminho deste passo: sem isto, uma mola dura fazia-o saltar
        // para lá do equilíbrio.
        let area_muda = |c: &Camara| FORCA * manometrica(c) * c.muda_em(x);
        let muda = self.mola[1] - self.mola[0] - self.camaras.iter().map(area_muda).sum::<f64>();
        let cede = muda.max(0.0) / self.curso * dt;
        let [b1, b2] = self.atrito;
        Balanco {
            forca: ar - mola - self.carga + inercia * self.velocidade,
            por_volume: (self.camaras.iter())
                .map(|c| (c.volume, FORCA * c.area_em(x)))
                .collect(),
            trava: [b1 + inercia + cede, b2, self.arranque],
            sentidos: self.sentidos,
            parado: self.velocidade == 0.0,
            preso: self.preso,
        }
    }

    /// O caminho feito com este balanço em `dt`, a partir de `de` e sem sair de `limites`.
    fn anda(&self, b: &Balanco, de: f64, limites: [f64; 2], dt: f64) -> Andamento {
        let (velocidade, por_newton) = b.velocidade();
        let posicao = de + velocidade * dt / self.curso;
        let [menor, maior] = limites;
        if posicao < menor || posicao > maior {
            return Andamento {
                posicao: posicao.clamp(menor, maior),
                ..Andamento::default()
            };
        }
        let ganho = por_newton * dt / self.curso;
        Andamento {
            posicao,
            velocidade,
            muda: b.por_volume.iter().map(|&(n, f)| (n, f * ganho)).collect(),
        }
    }

    /// Onde ficam os êmbolos daqui a `dt` com estas pressões.
    pub(super) fn andam(embolos: &[Self], pressoes: &[f64], dt: f64) -> Vec<Andamento> {
        let sozinho = |e: &Self| e.anda(&e.balanco(pressoes, dt), e.posicao, [0.0, 1.0], dt);
        let mut fim: Vec<Andamento> = embolos.iter().map(sozinho).collect();
        for (i, atras) in embolos.iter().enumerate() {
            let Some((j, frente)) = atras.empurra.and_then(|j| Some((j, embolos.get(j)?))) else {
                continue;
            };
            let da_frente = fim[j].posicao * frente.curso;
            if fim[i].posicao * atras.curso <= da_frente {
                continue;
            }
            // Um passava pelo outro: tocam-se pelo caminho, e daí andam os dois com a soma das forças.
            let [de_tras, da_haste] = [atras, frente].map(|e| e.posicao * e.curso);
            let anda_atras = fim[i].posicao * atras.curso - de_tras;
            let aproxima = anda_atras - (da_frente - da_haste);
            let falta = (da_haste - de_tras).max(0.0);
            let toque = (de_tras + anda_atras * falta / aproxima.max(1e-12)) / frente.curso;
            let juntos = (atras.balanco(pressoes, dt)).com(frente.balanco(pressoes, dt));
            let batente = (atras.curso / frente.curso).min(1.0);
            let limites = [0.0, batente.max(toque)];
            let par = frente.anda(&juntos, toque, limites, dt);
            let ate = (par.posicao * frente.curso / atras.curso).min(1.0);
            let razao = frente.curso / atras.curso;
            fim[i] = Andamento {
                posicao: ate,
                velocidade: par.velocidade,
                muda: match ate < 1.0 {
                    true => par.muda.iter().map(|&(n, m)| (n, m * razao)).collect(),
                    false => Vec::new(),
                },
            };
            fim[j] = par;
        }
        fim
    }
}
