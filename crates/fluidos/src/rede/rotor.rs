//! Um motor de ar ou de óleo: gira com a diferença de pressão e leva o que o empurra de um lado
//! para o outro.

use super::Fluido;

/// Por onde sai o ar a meio da volta, e a parte que sai por aí.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meio {
    pub volume: usize,
    pub parte: f64,
}

/// Outro motor ou bomba no mesmo veio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Andar {
    /// Entra pelo primeiro quando a velocidade é positiva.
    pub lados: [usize; 2],
    pub litros_rad: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rotor {
    /// O ar entra pelo primeiro quando a velocidade é positiva.
    pub lados: [usize; 2],
    pub meio: Option<Meio>,
    pub acoplado: Option<Andar>,
    /// O volume que enche em cada radiano (l). É também o binário (N·m) por kPa.
    pub litros_rad: f64,
    /// N·m·s/rad.
    pub atrito: f64,
    /// kg·m².
    pub inercia: f64,
    /// O binário de fora que se opõe à velocidade positiva (N·m).
    pub externo: f64,
    /// O que trava nos dois sentidos, sem nunca o fazer girar (N·m).
    pub freio: f64,
    /// rad/s.
    pub velocidade: f64,
}

/// O que sai (negativo) ou entra (positivo) num volume por segundo, e quanto isso muda com cada
/// pressão.
pub(super) type Troca = (usize, f64, Vec<(usize, f64)>);

impl Rotor {
    /// A velocidade ao fim de `dt`, e quanto ela muda com a pressão de cada volume.
    pub(super) fn depois(&self, pressoes: &[f64], dt: f64) -> (f64, Vec<(usize, f64)>) {
        let [a, b] = self.lados;
        // Com escape a meio, cada lado empurra contra a pressão dele; senão, um contra o outro.
        let (mut binario, mut muda) = match self.meio {
            None => (pressoes[a] - pressoes[b], vec![(a, 1.0), (b, -1.0)]),
            Some(m) => {
                let mut total = 0.0;
                let mut muda = Vec::new();
                for (lado, sinal) in [(a, 1.0), (b, -1.0)] {
                    let contra = pressoes[lado] - pressoes[m.volume];
                    if contra > 0.0 {
                        total += sinal * contra;
                        muda.extend([(lado, sinal), (m.volume, -sinal)]);
                    }
                }
                (total, muda)
            }
        };
        if let Some(outro) = self.acoplado {
            let vezes = outro.litros_rad / self.litros_rad;
            let [a, b] = outro.lados;
            binario += (pressoes[a] - pressoes[b]) * vezes;
            muda.extend([(a, vezes), (b, -vezes)]);
        }
        let trava = self.atrito + self.inercia / dt;
        let forca = self.litros_rad * binario - self.externo + self.inercia / dt * self.velocidade;
        if forca.abs() <= self.freio {
            return (0.0, Vec::new());
        }
        let velocidade = (forca - self.freio * forca.signum()) / trava;
        let ganho = self.litros_rad / trava;
        (
            velocidade,
            muda.into_iter().map(|(n, s)| (n, s * ganho)).collect(),
        )
    }

    /// O que passa por ele com a velocidade do fim do passo.
    pub(super) fn trocas(&self, fluido: Fluido, pressoes: &[f64], dt: f64) -> Vec<Troca> {
        let (velocidade, muda) = self.depois(pressoes, dt);
        let deste = Andar {
            lados: self.lados,
            litros_rad: self.litros_rad,
        };
        let mut out = deste.trocas(self.meio, fluido, pressoes, (velocidade, &muda));
        if let Some(outro) = self.acoplado {
            out.extend(outro.trocas(None, fluido, pressoes, (velocidade, &muda)));
        }
        out
    }
}

impl Andar {
    fn trocas(
        &self,
        meio: Option<Meio>,
        fluido: Fluido,
        pressoes: &[f64],
        (velocidade, muda): (f64, &[(usize, f64)]),
    ) -> Vec<Troca> {
        let [a, b] = self.lados;
        let (de, para, sinal) = match velocidade >= 0.0 {
            true => (a, b, 1.0),
            false => (b, a, -1.0),
        };
        let (densidade, cede) = fluido.densidade(pressoes[de]);
        let leva = self.litros_rad * velocidade * sinal * densidade;
        let mut cresce: Vec<(usize, f64)> = (muda.iter())
            .map(|&(n, m)| (n, self.litros_rad * sinal * densidade * m))
            .collect();
        cresce.push((de, self.litros_rad * velocidade * sinal * cede));
        let parte = |n: usize, p: f64| {
            let muda = cresce.iter().map(|&(v, m)| (v, m * p)).collect();
            (n, leva * p, muda)
        };
        let pelo_meio = meio.map_or(0.0, |m| m.parte);
        let mut out = vec![parte(de, -1.0), parte(para, 1.0 - pelo_meio)];
        out.extend(meio.map(|m| parte(m.volume, m.parte)));
        out
    }
}
