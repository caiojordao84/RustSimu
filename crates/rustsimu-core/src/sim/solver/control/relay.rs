//! A bobina e os contactos dela, o encravamento de dois contactores e o contacto reed.

use super::{usable, Held};

/// Os limiares e os tempos de uma bobina.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// Atrai a partir desta tensão, mantida por `pull_after`.
    pub pull: f64,
    pub pull_after: f64,
    /// Larga até esta tensão, mantida por `drop_after`.
    pub drop: f64,
    pub drop_after: f64,
}

impl Limits {
    pub fn is_valid(&self) -> bool {
        usable(&[self.pull, self.pull_after, self.drop, self.drop_after]) && self.drop < self.pull
    }
}

/// Uma bobina. Entre os dois limiares fica como está. Em alternada segue-se o valor eficaz.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coil {
    limits: Limits,
    held: Held,
    attracted: bool,
}

impl Coil {
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            held: Held::default(),
            attracted: false,
        }
    }

    /// Se a tensão a manda mudar, e quanto tempo tem de durar.
    fn ordered(&self, volts: f64) -> (bool, f64) {
        if self.attracted {
            (volts.abs() <= self.limits.drop, self.limits.drop_after)
        } else {
            (volts.abs() >= self.limits.pull, self.limits.pull_after)
        }
    }

    pub fn follow(&mut self, volts: f64, dt: f64) -> bool {
        let (ordered, after) = self.ordered(volts);
        if self.held.follow(ordered, dt, after) {
            self.attracted = !self.attracted;
            self.held = Held::default();
        }
        self.attracted
    }

    pub fn due(&self, volts: f64) -> Option<f64> {
        let (ordered, after) = self.ordered(volts);
        self.held.due(ordered, after)
    }

    pub fn attracted(&self) -> bool {
        self.attracted
    }
}

/// Uma avaria dos contactos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// O contacto que fecha ao atrair ficou soldado: o conjunto não volta para trás.
    Welded,
    /// O conjunto não sai do repouso, mesmo com a bobina atraída.
    Stuck,
}

/// Um contacto que abre em repouso e outro que fecha, presos à mesma peça: um abre sempre antes de o
/// outro fechar, e nunca estão os dois fechados.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Changeover {
    /// Quanto tempo ficam os dois abertos (s).
    gap: f64,
    /// Para que lado vai: verdadeiro é o de atraído.
    towards: bool,
    travel: Held,
    arrived: bool,
}

impl Changeover {
    pub fn new(gap: f64) -> Self {
        Self {
            gap,
            towards: false,
            travel: Held::default(),
            arrived: true,
        }
    }

    pub fn follow(&mut self, attracted: bool, dt: f64) {
        if attracted != self.towards {
            // O contacto abre no instante em que a bobina muda: o intervalo conta daí.
            self.towards = attracted;
            self.travel = Held::default();
            self.arrived = self.gap == 0.0;
        } else if !self.arrived {
            self.arrived = self.travel.follow(true, dt, self.gap);
        }
    }

    pub fn due(&self) -> Option<f64> {
        self.travel.due(!self.arrived, self.gap)
    }

    /// O contacto normalmente fechado (NF).
    pub fn closed_at_rest(&self) -> bool {
        self.arrived && !self.towards
    }

    /// O contacto normalmente aberto (NA).
    pub fn closed_when_attracted(&self) -> bool {
        self.arrived && self.towards
    }
}

/// Um relé ou um contactor: a bobina e os contactos, que uma avaria pode separar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relay {
    pub coil: Coil,
    pub contacts: Changeover,
    pub fault: Option<Fault>,
}

impl Relay {
    pub fn new(limits: Limits, gap: f64) -> Self {
        Self {
            coil: Coil::new(limits),
            contacts: Changeover::new(gap),
            fault: None,
        }
    }

    /// Onde os contactos querem estar com a bobina como está.
    fn wanted(&self) -> bool {
        match self.fault {
            None => self.coil.attracted(),
            Some(Fault::Stuck) => false,
            // Só fica colado o que chegou a fechar.
            Some(Fault::Welded) => self.coil.attracted() || self.contacts.closed_when_attracted(),
        }
    }

    pub fn follow(&mut self, volts: f64, dt: f64) {
        self.coil.follow(volts, dt);
        self.contacts.follow(self.wanted(), dt);
    }

    pub fn due(&self, volts: f64) -> Option<f64> {
        let both = [self.coil.due(volts), self.contacts.due()];
        both.into_iter().flatten().reduce(f64::min)
    }

    pub fn no(&self) -> bool {
        self.contacts.closed_when_attracted()
    }

    pub fn nc(&self) -> bool {
        self.contacts.closed_at_rest()
    }
}

/// Dois contactores que não podem fechar ao mesmo tempo. Dois pedidos no mesmo instante, em repouso,
/// são recusados, seja qual for a ordem deles; um pedido recusado só volta a valer depois de largado.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Interlock {
    refused: [bool; 2],
}

impl Interlock {
    /// Os pedidos, e que contactores ainda estão fechados. Devolve os que podem avançar.
    pub fn follow(&mut self, asked: [bool; 2], closed: [bool; 2]) -> [bool; 2] {
        for (refused, asked) in self.refused.iter_mut().zip(asked) {
            *refused &= asked;
        }
        if asked == [true; 2] {
            for i in [0, 1] {
                // Quem já está fechado fica; o que chega com o outro fechado é recusado.
                self.refused[i] |= !closed[i];
            }
        }
        [0, 1].map(|i| asked[i] && !self.refused[i] && !closed[1 - i])
    }

    /// Se há um pedido recusado, para o dizer a quem opera.
    pub fn conflict(&self) -> bool {
        self.refused.contains(&true)
    }
}

/// Um contacto reed: fecha com o campo a `close` ou mais e abre abaixo de `open`, em qualquer
/// sentido do campo. As unidades são as de quem o usa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reed {
    pub close: f64,
    pub open: f64,
    pub closed: bool,
}

impl Reed {
    pub fn follow(&mut self, field: f64) -> bool {
        let field = field.abs();
        self.closed = field >= self.close || (self.closed && field >= self.open);
        self.closed
    }

    /// O campo de um íman pequeno, no sentido do eixo dele: `face` é o valor com o íman mesmo em
    /// frente do contacto, a `side` de distância, e `along` é quanto ele já passou.
    pub fn field(face: f64, side: f64, along: f64) -> f64 {
        let x = along / side;
        face * (1.0 - 2.0 * x * x) / (1.0 + x * x).powf(2.5)
    }
}
