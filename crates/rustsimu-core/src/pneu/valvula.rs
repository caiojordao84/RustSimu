//! Válvula direcional configurável (Fase 10), no modelo da janela "Configure Way Valve" do
//! FluidSIM.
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

use super::hidraulica::Desenho;
use super::pecas_valvula as pecas;
use super::TerminalSimbolo;
use crate::pneu::contrato::{EstadoCarretel, ParVias};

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

        impl std::fmt::Display for $nome {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.nome())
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

    pub fn solenoide(&self) -> bool {
        matches!(
            self.eletro,
            Some(Eletro::Solenoide | Eletro::SolenoidePiloto)
        )
    }

    pub fn piloto(&self) -> bool {
        self.eletro == Some(Eletro::Piloto)
    }

    fn codigo(&self) -> String {
        let mut t: Vec<String> = Vec::new();
        if self.mola {
            t.push("MOLA".into());
        }
        if self.pilotada {
            t.push(if self.pilotada_externa { "PILX" } else { "PIL" }.into());
        }
        if self.mola_pneumatica {
            t.push(
                if self.mola_pneumatica_externa {
                    "MPNX"
                } else {
                    "MPN"
                }
                .into(),
            );
        }
        if let Some(m) = self.manual {
            t.push(format!("MAN:{}", m.codigo()));
        }
        if let Some(m) = self.mecanico {
            t.push(format!("MEC:{}", m.codigo()));
        }
        if let Some(e) = self.eletro {
            t.push(format!("EL:{}", e.codigo()));
        }
        if t.is_empty() {
            "-".into()
        } else {
            t.join("+")
        }
    }

    fn de_codigo(c: &str) -> Self {
        let mut l = Lado::default();
        for t in c.split('+').map(str::trim) {
            let up = t.to_ascii_uppercase();
            match up.as_str() {
                "MOLA" => l.mola = true,
                "PIL" => l.pilotada = true,
                "PILX" => {
                    l.pilotada = true;
                    l.pilotada_externa = true;
                }
                "MPN" => l.mola_pneumatica = true,
                "MPNX" => {
                    l.mola_pneumatica = true;
                    l.mola_pneumatica_externa = true;
                }
                _ => {
                    if let Some(v) = up.strip_prefix("MAN:") {
                        l.manual = Manual::de_codigo(v);
                    } else if let Some(v) = up.strip_prefix("MEC:") {
                        l.mecanico = Mecanico::de_codigo(v);
                    } else if let Some(v) = up.strip_prefix("EL:") {
                        l.eletro = Eletro::de_codigo(v);
                    }
                }
            }
        }
        l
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
/// `Docs/Estilo-Valvulas-SVG`.
const COLUNA: f64 = 24.0;
/// Topo e base das casas, e linha dos bornes de baixo, em px.
const TOPO: f64 = 12.0;
const BASE: f64 = 60.0;
const FUNDO: f64 = 72.0;
/// Espaço reservado a cada acionamento antes do borne de pilotagem, em px. Não muda com o
/// desenho: dele depende a posição dos bornes dos projetos guardados.
const ELEMENTO: f64 = 24.0;
/// Espaço da reguladora e do depósito de um temporizador, entre o piloto e o borne.
const ATRASO: f64 = 120.0;

impl Default for ConfigValvula {
    fn default() -> Self {
        Self::predefinida_5_2()
    }
}

/// `n` casas fechadas, menos a primeira e a última.
fn ends_only<T>(n: usize, first: Vec<T>, last: Vec<T>) -> Vec<Vec<T>> {
    let mut casas: Vec<Vec<T>> = (0..n).map(|_| Vec::new()).collect();
    if let Some(casa) = casas.last_mut() {
        *casa = last;
    }
    if let Some(casa) = casas.first_mut() {
        *casa = first;
    }
    casas
}

impl ConfigValvula {
    /// Muda o número de vias: as casas passam às mais comuns desse corpo.
    pub fn with_ways(&self, vias: u8) -> ConfigValvula {
        if self.vias == vias {
            return self.clone();
        }
        let options = casas_disponiveis(vias);
        let option = |i: usize| options.get(i).map(|o| o.1.clone()).unwrap_or_default();
        ConfigValvula {
            vias,
            casas: ends_only(self.casas.len(), option(1), option(2)),
            ..self.clone()
        }
    }

    /// Muda o número de posições: ficam as casas das pontas, e as do meio fechadas.
    pub fn with_positions(&self, n: usize) -> ConfigValvula {
        if self.casas.len() == n {
            return self.clone();
        }
        let first = self.casas.first().cloned().unwrap_or_default();
        let last = self.casas.last().cloned().unwrap_or_default();
        ConfigValvula {
            casas: ends_only(n, first, last),
            inicial: if n == 3 { 1 } else { n - 1 },
            ..self.clone()
        }
    }

    /// 5/2 com solenoide e retorno por mola.
    pub fn predefinida_5_2() -> Self {
        Self {
            meio: Meio::Ar,
            vias: 5,
            casas: vec![vec![(1, 4), (2, 3)], vec![(1, 2), (4, 5)]],
            inicial: 1,
            reversivel: false,
            esquerdo: Lado {
                eletro: Some(Eletro::Solenoide),
                ..Lado::default()
            },
            direito: Lado {
                mola: true,
                ..Lado::default()
            },
            dominante: None,
            caudal_lpm: 360,
            descricao: None,
        }
    }

    /// 3/2 normalmente fechada com solenoide e mola.
    pub fn predefinida_3_2() -> Self {
        Self {
            vias: 3,
            casas: vec![vec![(1, 2)], vec![(2, 3)]],
            ..Self::predefinida_5_2()
        }
    }

    /// 5/3 de centro fechado, dois solenoides e centrada por molas.
    pub fn predefinida_5_3() -> Self {
        let sol_mola = Lado {
            mola: true,
            eletro: Some(Eletro::Solenoide),
            ..Lado::default()
        };
        Self {
            casas: vec![vec![(1, 4), (2, 3)], Vec::new(), vec![(1, 2), (4, 5)]],
            esquerdo: sol_mola.clone(),
            direito: sol_mola,
            ..Self::predefinida_5_2()
        }
    }

    /// 4/2 de óleo com solenoide e mola.
    pub fn predefinida_4_2() -> Self {
        Self {
            meio: Meio::Oleo,
            vias: 4,
            casas: vec![vec![(1, 4), (2, 3)], vec![(1, 2), (4, 3)]],
            caudal_lpm: 20,
            ..Self::predefinida_5_2()
        }
    }

    /// 4/3 de óleo, centro fechado, dois solenoides e centrada por molas.
    pub fn predefinida_4_3() -> Self {
        let sol_mola = Lado {
            mola: true,
            eletro: Some(Eletro::Solenoide),
            ..Lado::default()
        };
        Self {
            casas: vec![vec![(1, 4), (2, 3)], Vec::new(), vec![(1, 2), (4, 3)]],
            esquerdo: sol_mola.clone(),
            direito: sol_mola,
            ..Self::predefinida_4_2()
        }
    }

    /// Predefinições da biblioteca: nome e configuração.
    pub fn predefinicoes() -> Vec<(&'static str, ConfigValvula)> {
        vec![
            ("Válvula configurável 3/2", Self::predefinida_3_2()),
            ("Válvula configurável 5/2", Self::predefinida_5_2()),
            ("Válvula configurável 5/3", Self::predefinida_5_3()),
            ("Válvula configurável 4/2 (óleo)", Self::predefinida_4_2()),
            ("Válvula configurável 4/3 (óleo)", Self::predefinida_4_3()),
        ]
    }

    // ---------------------------------------------------------------- código

    /// Código guardado no `qet_type` da peça.
    ///
    /// `VALV:M=AR;V=5;C=1-4.2-3/1-2.4-5;I=1;R;E=EL:SOL;D=MOLA;DOM=E;Q=360;T=descrição`
    pub fn codigo(&self) -> String {
        let casas: Vec<String> = self
            .casas
            .iter()
            .map(|c| {
                if c.is_empty() {
                    "X".to_string()
                } else {
                    c.iter()
                        .map(|(a, b)| format!("{a}-{b}"))
                        .collect::<Vec<_>>()
                        .join(".")
                }
            })
            .collect();
        let mut s = format!(
            "{PREFIXO}M={};V={};C={};I={}",
            match self.meio {
                Meio::Ar => "AR",
                Meio::Oleo => "OL",
            },
            self.vias,
            casas.join("/"),
            self.inicial
        );
        if self.reversivel {
            s.push_str(";R");
        }
        s.push_str(&format!(
            ";E={};D={}",
            self.esquerdo.codigo(),
            self.direito.codigo()
        ));
        if let Some(d) = self.dominante {
            s.push_str(match d {
                LadoId::Esquerdo => ";DOM=E",
                LadoId::Direito => ";DOM=D",
            });
        }
        s.push_str(&format!(";Q={}", self.caudal_lpm));
        if let Some(t) = self.descricao.as_deref().filter(|t| !t.trim().is_empty()) {
            // A descrição fica no fim: pode ter qualquer carácter, menos mudanças de linha.
            s.push_str(";T=");
            s.push_str(&t.replace(['\n', '\r'], " "));
        }
        s
    }

    /// Lê um código; `None` se não for de uma válvula configurável ou não fizer sentido.
    pub fn de_codigo(codigo: &str) -> Option<Self> {
        if !e_configuravel(codigo) {
            return None;
        }
        let mut corpo = &codigo[PREFIXO.len()..];
        let mut descricao = None;
        if let Some(i) = corpo.to_ascii_uppercase().find(";T=") {
            descricao = Some(corpo[i + 3..].to_string());
            corpo = &corpo[..i];
        }
        let mut c = ConfigValvula {
            descricao,
            reversivel: false,
            dominante: None,
            esquerdo: Lado::default(),
            direito: Lado::default(),
            ..Self::predefinida_5_2()
        };
        for campo in corpo.split(';') {
            let (k, v) = campo.split_once('=').unwrap_or((campo, ""));
            match k.trim().to_ascii_uppercase().as_str() {
                "M" => {
                    c.meio = if v.eq_ignore_ascii_case("OL") {
                        Meio::Oleo
                    } else {
                        Meio::Ar
                    }
                }
                "V" => c.vias = v.trim().parse().ok()?,
                "C" => {
                    c.casas = v
                        .split('/')
                        .map(|casa| {
                            if casa.trim().eq_ignore_ascii_case("X") || casa.trim().is_empty() {
                                return Some(Vec::new());
                            }
                            casa.split('.')
                                .map(|l| {
                                    let (a, b) = l.split_once('-')?;
                                    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
                                })
                                .collect()
                        })
                        .collect::<Option<Vec<_>>>()?
                }
                "I" => c.inicial = v.trim().parse().ok()?,
                "R" => c.reversivel = true,
                "E" => c.esquerdo = Lado::de_codigo(v),
                "D" => c.direito = Lado::de_codigo(v),
                "DOM" => {
                    c.dominante = match v.trim().to_ascii_uppercase().as_str() {
                        "E" => Some(LadoId::Esquerdo),
                        "D" => Some(LadoId::Direito),
                        _ => None,
                    }
                }
                "Q" => c.caudal_lpm = v.trim().parse().unwrap_or(c.caudal_lpm),
                _ => {}
            }
        }
        c.valida().then_some(c)
    }

    /// Vias, número de posições, posição inicial e ligações coerentes.
    pub fn valida(&self) -> bool {
        let n = self.casas.len();
        VIAS.contains(&self.vias)
            && (2..=4).contains(&n)
            && self.inicial < n
            && self.casas.iter().flatten().all(|&(a, b)| {
                a != b && (1..=self.vias).contains(&a) && (1..=self.vias).contains(&b)
            })
    }

    // ---------------------------------------------------------------- vias

    /// Nome de uma via principal: o número ISO, ou P/A/B/T numa 4 vias de óleo.
    pub fn nome_via(&self, numero: u8) -> String {
        if self.meio == Meio::Oleo && self.vias == 4 {
            match numero {
                1 => "P",
                2 => "B",
                3 => "T",
                4 => "A",
                _ => "?",
            }
            .to_string()
        } else {
            numero.to_string()
        }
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

    /// Vias de escape: no ar, as ímpares menos a 1 (3, 5, 7).
    pub fn escape(&self, numero: u8) -> bool {
        self.meio == Meio::Ar && numero > 1 && numero % 2 == 1
    }

    fn lado(&self, l: LadoId) -> &Lado {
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
        let n = self.casas.len();
        match i {
            0 => EstadoCarretel::Acionado,
            i if i + 1 >= n => EstadoCarretel::Repouso,
            1 => EstadoCarretel::Centro,
            _ => EstadoCarretel::Quarta,
        }
    }

    /// Posição de um estado do carretel; o inverso de [`Self::estado_da_posicao`].
    pub fn posicao_do_estado(&self, e: EstadoCarretel) -> usize {
        (0..self.casas.len())
            .find(|&i| self.estado_da_posicao(i) == e)
            .unwrap_or(self.inicial)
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

    /// Descrição gerada a partir do resto ("Válvula 5/2 solenoide, retorno por mola").
    pub fn descricao_gerada(&self) -> String {
        self.descricao_gerada_in(Default::default())
    }

    pub fn descricao_gerada_in(&self, lang: crate::i18n::AppLanguage) -> String {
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

    pub fn descricao_in(&self, lang: crate::i18n::AppLanguage) -> String {
        self.descricao
            .clone()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| self.descricao_gerada_in(lang))
    }

    /// Nomes dos campos de vínculo elétrico: um por solenoide, da esquerda para a direita.
    pub fn solenoides(&self) -> Vec<LadoId> {
        [LadoId::Esquerdo, LadoId::Direito]
            .into_iter()
            .filter(|&l| self.lado(l).solenoide())
            .collect()
    }

    // ---------------------------------------------------------------- desenho

    /// Desenho com as casas na posição contínua `p` (`0` = casa da esquerda debaixo dos bornes).
    pub fn svg_na_posicao(&self, p: f64) -> (String, Vec<TerminalSimbolo>) {
        self.desenha(p, &Montagem::default())
    }

    /// Como [`Self::svg_na_posicao`], para uma válvula com os bornes em sítios próprios.
    pub(super) fn desenha(&self, p: f64, m: &Montagem) -> (String, Vec<TerminalSimbolo>) {
        let n = self.casas.len();
        let p = p.clamp(0.0, (n - 1) as f64);
        let (cols, disp) = self.disposicao();
        let largura = COLUNA * cols as f64;
        let mut d = Desenho::fino();
        let caixa_x = |i: usize, p: f64| m.dx - COLUNA / 2.0 + largura * (i as f64 - p);
        let lugar = |num: u8| disp.iter().find(|v| v.0 == num).map(|v| (v.1, v.2));
        let meio = (TOPO + BASE) / 2.0;

        // Casas.
        for (i, casa) in self.casas.iter().enumerate() {
            d.abre(&format!("Position_{}", i + 1));
            let x0 = caixa_x(i, p);
            d.caixa(x0, TOPO, largura, BASE - TOPO);
            let coluna = |c: usize| x0 + COLUNA / 2.0 + COLUNA * c as f64;
            let ponto =
                |num: u8| lugar(num).map(|(topo, c)| (coluna(c), if topo { TOPO } else { BASE }));
            for &(a, b) in casa {
                let (Some(pa), Some(pb)) = (ponto(a), ponto(b)) else {
                    continue;
                };
                if pa.1 != pb.1 {
                    pecas::seta(&mut d, pa, pb);
                } else {
                    pecas::ligacao_u(&mut d, pa, pb, meio);
                }
            }
            for &(num, topo, c) in &disp {
                if !casa.iter().any(|&(a, b)| a == num || b == num) {
                    let (y, sentido) = if topo { (TOPO, 1.0) } else { (BASE, -1.0) };
                    pecas::tampao(&mut d, coluna(c), y, sentido);
                }
            }
            d.encerra();
        }

        // Vias principais, fixas, por cima da casa inicial.
        d.abre("Ports");
        let recuo = if self.meio == Meio::Oleo { 9.0 } else { 8.0 };
        for &(num, topo, c) in &disp {
            let x = m.dx + COLUNA * c as f64;
            let nome = self.nome_via(num);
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
            let Some(bx) = borne else {
                // Escape sem borne.
                d.linha(&[(x, BASE), (x, BASE + 4.0)]);
                pecas::escape(&mut d, x, BASE + 4.0);
                d.letra(x - recuo, FUNDO + 6.6, &nome);
                continue;
            };
            if self.escape(num) {
                pecas::escape(&mut d, x, BASE);
            } else if bx == x {
                d.linha(&[(x, BASE), (x, FUNDO)]);
            } else {
                let volta = FUNDO - 6.0;
                d.linha(&[(x, BASE), (x, volta), (bx, volta), (bx, FUNDO)]);
            }
            d.letra(bx - recuo, FUNDO + 6.6, &nome)
                .borne_px(&nome, bx, FUNDO);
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
            self.desenha_lado(&mut d, m, l, s, x_agora, x_extremo);
        }
        if let Some(ordem) = m.bornes {
            d.ordena_bornes(ordem);
        }
        d.fecha()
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
                nome_borne(d, self.via_alimentacao(l), px, 0.0);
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
            k += pecas::manual(d, em(k, y), manual);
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
            let atraso = if m.atraso { ATRASO } else { 0.0 };
            let px = grelha_fora(x_extremo + s * (reserva + 12.0 + atraso), s);
            let mut ate = px;
            if m.atraso {
                // Do borne para dentro: reguladora com retenção e depósito, fixos.
                pecas::reguladora_com_retencao(d, px, y, -s, false);
                let x_dep = px - s * 92.0;
                d.linha(&[(px - s * 72.0, y), (x_dep, y)]);
                pecas::deposito(d, x_dep, y, -s);
                ate = x_dep - s * 40.0;
            }
            d.tracejada(&[(x + s * k, y), (ate, y)]);
            nome_borne(d, &via_comando, px, y);
        }
    }
}

/// Onde assentar o desenho de uma válvula. Por omissão os bornes saem da configuração.
#[derive(Default)]
pub(super) struct Montagem {
    /// Desvio horizontal da primeira coluna de vias em relação à âncora, em px.
    pub dx: f64,
    /// Escreve "a" e "b" por cima dos solenoides.
    pub letras: bool,
    /// O piloto enche um depósito por uma reguladora com retenção (temporizador).
    pub atraso: bool,
    /// O acionamento mecânico tem um borne (o ponto de contacto das válvulas do FluidSIM).
    pub contacto: bool,
    /// Nomes dos bornes de comando (pilotagem ou contacto) da esquerda e da direita, quando não
    /// são os da ISO 5599.
    pub comandos: [Option<&'static str>; 2],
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
mod tests {
    use super::*;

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
                crate::svg_symbol::parse_svg_content(&svg).expect(nome);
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
            ConfigValvula::predefinida_5_2().descricao_gerada(),
            "Válvula 5/2 solenoide, retorno por mola"
        );
        assert_eq!(
            ConfigValvula::predefinida_5_3().descricao_gerada(),
            "Válvula 5/3 solenoide duplo, centrada por molas"
        );
        assert_eq!(
            ConfigValvula::predefinida_4_2().descricao_gerada(),
            "Válvula 4/2 solenoide, retorno por mola (óleo)"
        );
    }
}
