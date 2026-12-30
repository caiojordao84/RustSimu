//! Os cilindros dos ensaios de óleo, com as medidas e a carga que os circuitos deles pedem.

use fluidos::oleo::{AtuadorOleo, PecaOleo};
use fluidos::rede::Trava;

/// N por kPa·cm².
const FORCA: f64 = 0.1;
/// O que anda com um cilindro de que só se sabem as medidas e a carga (kg), e o que o trava com a
/// velocidade (N·s/cm).
const MASSA_KG: f64 = 0.5;
const VISCOSO: f64 = 1.0;
/// Pressão para vencer o atrito no recuo de um desses, de duplo efeito.
const ATRITO_KPA: f64 = 500.0;
/// A pressão que a mola de um desses, de simples efeito, faz no princípio e no fim do curso.
const MOLA_KPA: [f64; 2] = [100.0, 200.0];
/// O caudal (l/min) com que essa mola o recolhe.
const CAUDAL_MOLA_LPM: f64 = 10.0;

/// Dimensões e carga de um cilindro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DadosCilindro {
    pub embolo_mm: u32,
    pub haste_mm: u32,
    pub curso_mm: u32,
    /// Pressão no êmbolo necessária para avançar contra a carga.
    pub carga_kpa: u32,
}

impl Default for DadosCilindro {
    fn default() -> Self {
        Self {
            embolo_mm: 40,
            haste_mm: 25,
            curso_mm: 200,
            carga_kpa: 3000,
        }
    }
}

impl DadosCilindro {
    fn area_cm2(mm: u32) -> f64 {
        let cm = f64::from(mm.max(1)) / 10.0;
        std::f64::consts::PI * cm * cm / 4.0
    }

    fn area_embolo(&self) -> f64 {
        Self::area_cm2(self.embolo_mm)
    }

    fn area_haste(&self) -> f64 {
        Self::area_cm2(self.haste_mm.min(self.embolo_mm.saturating_sub(1)))
    }

    fn area_anular(&self) -> f64 {
        self.area_embolo() - self.area_haste()
    }
}

impl DadosCilindro {
    fn atuador(&self) -> AtuadorOleo {
        let curso = f64::from(self.curso_mm.max(1)) / 10.0;
        AtuadorOleo {
            viscoso: VISCOSO,
            massa_kg: MASSA_KG,
            ..AtuadorOleo::cilindro([self.area_embolo(), self.area_anular()], curso)
        }
    }

    /// Um cilindro de duplo efeito com estas medidas.
    pub fn duplo(self, id: u32, a: u32, b: u32) -> PecaOleo {
        let trava = |kpa: f64, area: f64| Trava {
            seca: FORCA * kpa * area,
            viscosa: 0.0,
        };
        let sentidos = [
            trava(f64::from(self.carga_kpa), self.area_embolo()),
            trava(ATRITO_KPA, self.area_anular()),
        ];
        let atuador = AtuadorOleo {
            sentidos,
            ..self.atuador()
        };
        PecaOleo::atuador(id, vec![Some(a), Some(b)], atuador)
    }

    /// Um cilindro de simples efeito, que uma mola recolhe. A carga já a inclui.
    pub fn simples(self, id: u32, a: u32) -> PecaOleo {
        let area = self.area_embolo();
        let newtons = |kpa: f64| FORCA * kpa * area;
        let media = (MOLA_KPA[0] + MOLA_KPA[1]) / 2.0;
        let velocidade = CAUDAL_MOLA_LPM * 1000.0 / 60.0 / area;
        let sentidos = [
            Trava {
                seca: newtons((f64::from(self.carga_kpa) - media).max(0.0)),
                viscosa: 0.0,
            },
            Trava {
                seca: 0.0,
                viscosa: newtons(media) / velocidade,
            },
        ];
        let atuador = AtuadorOleo {
            faces_cm2: vec![area],
            mola_n: MOLA_KPA.map(newtons),
            sentidos,
            ..self.atuador()
        };
        PecaOleo::atuador(id, vec![Some(a)], atuador)
    }
}
