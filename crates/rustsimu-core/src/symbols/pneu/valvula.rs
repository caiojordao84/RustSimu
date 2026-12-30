//! A válvula direcional configurável, no modelo da janela "Configure Way Valve" do FluidSIM.
//!
//! A configuração inteira cabe num código guardado no `qet_type` da peça (`VALV:...`): o desenho,
//! os bornes e a simulação saem dele, por isso não há campos novos no modelo e os projetos
//! guardam-na como qualquer outro símbolo. Ver [`ConfigValvula::codigo`].
//!
//! - **Corpo:** de 2 a 8 vias e de 2 a 4 posições; cada posição é uma "casa" com as ligações
//!   entre vias (vazia = tudo fechado); posição inicial; reversível.
//! - **Acionamento** de cada lado: mola, pilotagem (servo), mola pneumática, manual, mecânico e
//!   elétrico/pneumático (solenoide, piloto, solenoide com piloto).
//! - **Sinal dominante** quando os dois lados atuam; **caudal nominal**; **descrição**.
//!
//! Posições: a casa 0 é a da esquerda. Um comando do lado esquerdo leva a válvula à casa 0, um do
//! lado direito à última; a mola de um lado devolve-a à casa desse lado, e duas molas à do meio
//! (ISO 1219-1).

mod codigo;
mod desenho;
mod predefinidas;

use fluidos::contrato::{EstadoCarretel, ParVias};

pub(super) use desenho::Montagem;
pub use desenho::{permil_da_posicao, svg, svg_da_chave};

/// Início do código de uma válvula configurável.
pub const PREFIXO: &str = "VALV:";

/// Indica se a classe (ou o `qet_type`) é uma válvula configurável.
pub fn e_configuravel(classe: &str) -> bool {
    classe
        .get(..PREFIXO.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(PREFIXO))
}

/// Meio que a válvula comanda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Meio {
    #[default]
    Ar,
    Oleo,
}

/// Lado do acionamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LadoId {
    Esquerdo,
    Direito,
}

macro_rules! opcoes {
    ($(#[$m:meta])* $nome:ident { $($v:ident = $cod:literal, $texto:literal;)+ }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $nome { $($v),+ }

        impl $nome {
            pub const TODOS: &'static [$nome] = &[$($nome::$v),+];

            pub const fn codigo(self) -> &'static str {
                match self { $($nome::$v => $cod),+ }
            }

            pub const fn nome(self) -> &'static str {
                match self { $($nome::$v => $texto),+ }
            }

            pub fn de_codigo(c: &str) -> Option<Self> {
                Self::TODOS.iter().copied().find(|v| v.codigo().eq_ignore_ascii_case(c))
            }
        }
    };
}

opcoes!(
    /// Acionamento manual.
    Manual {
        Geral = "GER", "manual";
        Botao = "BOT", "botão";
        Cogumelo = "COG", "cogumelo";
        Alavanca = "ALV", "alavanca";
        AlavancaRetencao = "ALR", "alavanca com retenção";
        Pedal = "PED", "pedal";
    }
);

opcoes!(
    /// Acionamento mecânico.
    Mecanico {
        Apalpador = "APA", "apalpador";
        Rolete = "ROL", "rolete";
        RoleteEscamoteavel = "ESC", "rolete escamoteável";
        Iman = "MAG", "íman";
    }
);

opcoes!(
    /// Acionamento pneumático ou elétrico.
    Eletro {
        Solenoide = "SOL", "solenoide";
        Piloto = "PIL", "piloto";
        SolenoidePiloto = "SPI", "solenoide com piloto";
    }
);

/// Acionamento de um lado da válvula.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lado {
    pub mola: bool,
    /// Servopilotagem: o comando deste lado só atua com pressão de alimentação.
    pub pilotada: bool,
    /// A pilotagem tem alimentação própria, por um borne à parte.
    pub pilotada_externa: bool,
    pub mola_pneumatica: bool,
    pub mola_pneumatica_externa: bool,
    pub manual: Option<Manual>,
    pub mecanico: Option<Mecanico>,
    pub eletro: Option<Eletro>,
}

impl Lado {
    /// A mola (normal ou pneumática) devolve a válvula para este lado.
    pub fn retorno(&self) -> bool {
        self.mola || self.mola_pneumatica
    }

    /// Tem algum comando (não conta a mola).
    pub fn comandado(&self) -> bool {
        self.manual.is_some() || self.mecanico.is_some() || self.eletro.is_some()
    }

    /// Carrega-se nela com o rato: tem um comando manual ou mecânico.
    pub fn a_mao(&self) -> bool {
        self.manual.is_some() || self.mecanico.is_some()
    }

    pub fn solenoide(&self) -> bool {
        matches!(
            self.eletro,
            Some(Eletro::Solenoide | Eletro::SolenoidePiloto)
        )
    }

    pub fn piloto(&self) -> bool {
        self.eletro == Some(Eletro::Piloto)
    }

    /// Comandos deste lado, por extenso ("solenoide", "botão").
    fn comandos(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        if let Some(e) = self.eletro {
            v.push(e.nome());
        }
        if let Some(m) = self.manual {
            v.push(m.nome());
        }
        if let Some(m) = self.mecanico {
            v.push(m.nome());
        }
        v
    }
}

/// Ligação dentro de uma casa: o fluido vai da primeira via para a segunda (números ISO).
pub type Ligacao = (u8, u8);

/// Configuração completa de uma válvula direcional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigValvula {
    pub meio: Meio,
    /// Número de vias principais (2 a 8).
    pub vias: u8,
    /// Ligações de cada posição, da esquerda para a direita (2 a 4 posições).
    pub casas: Vec<Vec<Ligacao>>,
    /// Posição em repouso, a que fica debaixo dos bornes.
    pub inicial: usize,
    pub reversivel: bool,
    pub esquerdo: Lado,
    pub direito: Lado,
    /// Lado que vence quando os dois atuam; `None` mantém a posição.
    pub dominante: Option<LadoId>,
    /// Caudal nominal em l/min.
    pub caudal_lpm: u32,
    /// Descrição escrita pelo utilizador; `None` usa a gerada.
    pub descricao: Option<String>,
}

/// Vias aceites.
pub const VIAS: &[u8] = &[2, 3, 4, 5, 6, 8];
/// Largura de cada coluna de vias dentro de uma casa, em px. As medidas vêm dos desenhos de
/// `desenhos/`.
const COLUNA: f64 = 24.0;
/// Topo e base das casas, e linha dos bornes de baixo, em px.
const TOPO: f64 = 12.0;
const BASE: f64 = 60.0;
const FUNDO: f64 = 72.0;
/// Espaço reservado a cada acionamento antes do borne de pilotagem, em px. Não muda com o
/// desenho: dele depende a posição dos bornes dos projetos guardados.
const ELEMENTO: f64 = 24.0;

impl ConfigValvula {
    // ---------------------------------------------------------------- código

    // ---------------------------------------------------------------- vias

    /// Nome de uma via principal: o número ISO, ou P/A/B/T numa 4 vias de óleo.
    pub fn nome_via(&self, numero: u8) -> String {
        let nome = match (self.meio, self.vias, numero) {
            (Meio::Oleo, 2..=4, 1) => "P",
            (Meio::Oleo, 2..=4, 3) => "T",
            // Com uma só saída, ela é a A.
            (Meio::Oleo, 2 | 3, 2) | (Meio::Oleo, 4, 4) => "A",
            (Meio::Oleo, 4, 2) => "B",
            _ => return numero.to_string(),
        };
        nome.to_string()
    }

    /// Colunas por casa e, para cada via, (número, em cima, coluna).
    pub fn disposicao(&self) -> (usize, Vec<(u8, bool, usize)>) {
        let v = |n: u8, topo: bool, col: usize| (n, topo, col);
        match self.vias {
            2 => (2, vec![v(2, true, 0), v(1, false, 0)]),
            3 => (2, vec![v(2, true, 0), v(1, false, 0), v(3, false, 1)]),
            4 => (
                2,
                vec![v(4, true, 0), v(2, true, 1), v(1, false, 0), v(3, false, 1)],
            ),
            5 => (
                3,
                vec![
                    v(4, true, 0),
                    v(2, true, 2),
                    v(5, false, 0),
                    v(1, false, 1),
                    v(3, false, 2),
                ],
            ),
            6 => (
                3,
                (0..3)
                    .flat_map(|k| {
                        [
                            v(2 * k + 2, true, k as usize),
                            v(2 * k + 1, false, k as usize),
                        ]
                    })
                    .collect(),
            ),
            _ => (
                4,
                (0..4)
                    .flat_map(|k| {
                        [
                            v(2 * k + 2, true, k as usize),
                            v(2 * k + 1, false, k as usize),
                        ]
                    })
                    .collect(),
            ),
        }
    }

    /// Vias de escape: no ar, as ímpares menos a 1 (3, 5, 7), se por elas não entrar ar nalguma
    /// posição.
    pub fn escape(&self, numero: u8) -> bool {
        let entra = self.casas.iter().flatten().any(|l| l.0 == numero);
        self.meio == Meio::Ar && numero > 1 && numero % 2 == 1 && !entra
    }

    pub fn lado(&self, l: LadoId) -> &Lado {
        match l {
            LadoId::Esquerdo => &self.esquerdo,
            LadoId::Direito => &self.direito,
        }
    }

    /// Casa do lado `l`: a primeira à esquerda, a última à direita.
    pub fn casa_do_lado(&self, l: LadoId) -> usize {
        match l {
            LadoId::Esquerdo => 0,
            LadoId::Direito => self.casas.len() - 1,
        }
    }

    /// Nome do borne de pilotagem do lado `l` (ISO 5599): `14` se a casa desse lado liga 1 a 4,
    /// `12` se liga 1 a 2, `10` se fecha a 1.
    pub fn via_piloto(&self, l: LadoId) -> String {
        let casa = &self.casas[self.casa_do_lado(l)];
        let destino = casa
            .iter()
            .find_map(|&(a, b)| (a == 1).then_some(b).or((b == 1).then_some(a)));
        let nome = match destino {
            Some(d) => format!("1{d}"),
            None => "10".to_string(),
        };
        // Os dois lados com o mesmo nome (casas iguais) não podem partilhar o borne.
        if l == LadoId::Direito
            && self.esquerdo.piloto()
            && self.via_piloto(LadoId::Esquerdo) == nome
        {
            format!("{nome}b")
        } else {
            nome
        }
    }

    /// Borne da alimentação externa da pilotagem do lado `l`.
    pub fn via_alimentacao(&self, l: LadoId) -> &'static str {
        match l {
            LadoId::Esquerdo => "84",
            LadoId::Direito => "82",
        }
    }

    /// Borne da alimentação externa da mola pneumática do lado `l`.
    pub fn via_mola_pneumatica(&self, l: LadoId) -> &'static str {
        match l {
            LadoId::Esquerdo => "81",
            LadoId::Direito => "83",
        }
    }

    /// Nomes de todos os bornes: vias principais e, se houver, pilotagens e alimentações.
    pub fn bornes(&self) -> Vec<String> {
        self.svg_na_posicao(self.inicial as f64)
            .1
            .into_iter()
            .map(|t| t.nome)
            .collect()
    }

    // ---------------------------------------------------------------- simulação

    /// Estado do carretel que representa a posição `i`: a casa da esquerda é `Acionado`, a da
    /// direita `Repouso`, a do meio `Centro` (como nas 5/3 e 4/3 de sempre).
    pub fn estado_da_posicao(&self, i: usize) -> EstadoCarretel {
        EstadoCarretel::na_posicao(i, self.casas.len())
    }

    /// Posição de um estado do carretel; o inverso de [`Self::estado_da_posicao`].
    pub fn posicao_do_estado(&self, e: EstadoCarretel) -> usize {
        e.posicao(self.casas.len())
    }

    /// Tabela de vias abertas em cada posição, com os nomes dos bornes.
    pub fn tabela(&self) -> Vec<(EstadoCarretel, Vec<ParVias>)> {
        self.casas
            .iter()
            .enumerate()
            .map(|(i, casa)| {
                (
                    self.estado_da_posicao(i),
                    casa.iter()
                        .map(|&(a, b)| ParVias::novo(self.nome_via(a), self.nome_via(b)))
                        .collect(),
                )
            })
            .collect()
    }

    /// Posição para onde a válvula vai com os lados `esq`/`dir` a atuar, estando em `atual`.
    pub fn alvo(&self, atual: usize, esq: bool, dir: bool) -> usize {
        let n = self.casas.len();
        let ultima = n - 1;
        match (esq, dir) {
            (true, false) => 0,
            (false, true) => ultima,
            (true, true) => match self.dominante {
                Some(LadoId::Esquerdo) => 0,
                Some(LadoId::Direito) => ultima,
                None => atual,
            },
            (false, false) => match (self.esquerdo.retorno(), self.direito.retorno()) {
                (true, true) if n == 3 => 1,
                (true, true) => self.inicial,
                (true, false) => 0,
                (false, true) => ultima,
                (false, false) => atual,
            },
        }
    }

    // ---------------------------------------------------------------- texto

    pub fn descricao_gerada_in(&self, lang: crate::text::i18n::AppLanguage) -> String {
        let mut s = lang.format("Válvula {}/{}", &[&self.vias, &self.casas.len()]);
        let (e, d) = (self.esquerdo.comandos(), self.direito.comandos());
        let junta = |v: &[&str]| {
            v.iter()
                .map(|name| lang.tr(name))
                .collect::<Vec<_>>()
                .join(lang.tr(" e "))
        };
        match (e.is_empty(), d.is_empty()) {
            (false, true) => s.push_str(&format!(" {}", junta(&e))),
            (true, false) => s.push_str(&format!(" {}", junta(&d))),
            (false, false) if e == d => s.push_str(&lang.format(" {} duplo", &[&junta(&e)])),
            (false, false) => s.push_str(&format!(" {} / {}", junta(&e), junta(&d))),
            (true, true) => {}
        }
        let molas = (self.esquerdo.retorno(), self.direito.retorno());
        match molas {
            (true, true) if self.casas.len() == 3 => s.push_str(lang.tr(", centrada por molas")),
            (true, true) => s.push_str(lang.tr(", molas dos dois lados")),
            (true, false) | (false, true) => s.push_str(lang.tr(", retorno por mola")),
            (false, false) if !e.is_empty() && !d.is_empty() => s.push_str(lang.tr(", biestável")),
            _ => {}
        }
        if self.meio == Meio::Oleo {
            s.push_str(lang.tr(" (óleo)"));
        }
        s
    }

    pub fn descricao(&self) -> String {
        self.descricao_in(Default::default())
    }

    pub fn descricao_in(&self, lang: crate::text::i18n::AppLanguage) -> String {
        self.descricao
            .clone()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| self.descricao_gerada_in(lang))
    }

    /// Duas posições que só a mão muda, sem mola que a traga de volta (válvula corrediça).
    pub fn so_a_mao(&self) -> bool {
        let lados = [&self.esquerdo, &self.direito];
        let mudada_por_mais = |l: &Lado| l.retorno() || l.eletro.is_some() || l.mecanico.is_some();
        self.casas.len() == 2
            && lados.iter().any(|l| l.manual.is_some())
            && !lados.into_iter().any(mudada_por_mais)
    }

    /// Uma alavanca sem molas, com um entalhe em cada posição: numa de três ou quatro, só a mão a
    /// leva de uma à outra.
    pub fn com_entalhes(&self) -> bool {
        let lados = [&self.esquerdo, &self.direito];
        let outro_comando = |l: &Lado| l.retorno() || l.eletro.is_some() || l.mecanico.is_some();
        self.casas.len() > 2
            && lados
                .iter()
                .any(|l| l.manual == Some(Manual::AlavancaRetencao))
            && !lados.into_iter().any(outro_comando)
    }

    /// Quantos toques levam a alavanca por todas as posições e de volta.
    pub fn toques_da_alavanca(&self) -> u8 {
        2 * (self.casas.len() as u8 - 1)
    }

    /// Onde está a alavanca ao fim de `toques`: vai do repouso à primeira posição, daí à última,
    /// uma de cada vez, e volta.
    pub fn posicao_da_alavanca(&self, toques: u8) -> usize {
        let ultima = self.casas.len() as i32 - 1;
        let volta = i32::from(toques) - self.inicial as i32;
        (ultima - (volta.rem_euclid(2 * ultima) - ultima).abs()) as usize
    }

    /// Os lados em que se pode carregar: os que têm comando manual ou mecânico.
    pub fn lados_a_mao(&self) -> Vec<LadoId> {
        [LadoId::Esquerdo, LadoId::Direito]
            .into_iter()
            .filter(|&l| self.lado(l).a_mao())
            .collect()
    }

    /// Nomes dos campos de vínculo elétrico: um por solenoide, da esquerda para a direita.
    pub fn solenoides(&self) -> Vec<LadoId> {
        [LadoId::Esquerdo, LadoId::Direito]
            .into_iter()
            .filter(|&l| self.lado(l).solenoide())
            .collect()
    }

    // ---------------------------------------------------------------- desenho
}

/// Casas que o painel oferece para um número de vias: nome e ligações.
pub fn casas_disponiveis(vias: u8) -> Vec<(&'static str, Vec<Ligacao>)> {
    let mut v: Vec<(&'static str, Vec<Ligacao>)> = vec![("Fechada", Vec::new())];
    match vias {
        2 => v.push(("1-2", vec![(1, 2)])),
        3 => {
            v.push(("1-2", vec![(1, 2)]));
            v.push(("2-3 (escape)", vec![(2, 3)]));
        }
        4 => {
            v.push(("1-4, 2-3", vec![(1, 4), (2, 3)]));
            v.push(("1-2, 4-3", vec![(1, 2), (4, 3)]));
            v.push(("Circulação 1-3", vec![(1, 3)]));
            v.push(("Flutuante 2, 4-3", vec![(2, 3), (4, 3)]));
            v.push(("Pressão 1-2, 1-4", vec![(1, 2), (1, 4)]));
        }
        5 => {
            v.push(("1-4, 2-3", vec![(1, 4), (2, 3)]));
            v.push(("1-2, 4-5", vec![(1, 2), (4, 5)]));
            v.push(("Escape 2-3, 4-5", vec![(2, 3), (4, 5)]));
            v.push(("Pressão 1-2, 1-4", vec![(1, 2), (1, 4)]));
        }
        6 => {
            v.push(("Paralela", vec![(1, 2), (3, 4), (5, 6)]));
            v.push(("Cruzada", vec![(1, 4), (3, 2), (5, 6)]));
        }
        _ => {
            v.push(("Paralela", vec![(1, 2), (3, 4), (5, 6), (7, 8)]));
            v.push(("Cruzada", vec![(1, 4), (3, 2), (5, 8), (7, 6)]));
        }
    }
    v
}

/// Nome da casa no painel; "Personalizada" se não for uma das oferecidas.
pub fn nome_da_casa(vias: u8, casa: &[Ligacao]) -> String {
    casas_disponiveis(vias)
        .into_iter()
        .find(|(_, l)| mesmas_ligacoes(l, casa))
        .map(|(n, _)| n.to_string())
        .unwrap_or_else(|| "Personalizada".to_string())
}

fn mesmas_ligacoes(a: &[Ligacao], b: &[Ligacao]) -> bool {
    a.len() == b.len() && a.iter().all(|x| b.contains(x))
}

#[cfg(test)]
mod tests;
