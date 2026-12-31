//! Qual é o desenho de uma peça: o ficheiro de cada estado, os bornes no sítio e os textos.

use super::catalog::find_symbol_ref;
use super::primitives::SVG_COMMAND;
use super::state::{
    coil_drawn_as, conducting_mask, detector_detected, detector_in_drawing, fine_line,
    first_fluid_port, latching_coil, semiconductor, shown_active,
};
use crate::model::symbol::SymbolDef;
use crate::model::{transform_offset, SchematicItem};

/// Desenhos de um símbolo do utilizador: as chaves que `get_parsed_svg` entende.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LibraryDrawing {
    pub idle: &'static str,
    /// Igual a `idle` num símbolo com um só desenho: a peça acionada muda de cor.
    pub active: &'static str,
}

impl SymbolDef {
    /// Os desenhos de um símbolo de uma biblioteca do utilizador, que tomam o lugar do nosso. Ver
    /// [`crate::library::libraries`].
    pub fn drawing(&self) -> Option<LibraryDrawing> {
        let key = |cmds: &'static [&'static str]| cmds.first()?.strip_prefix(SVG_COMMAND);
        let idle = key(self.idle_cmds)?;
        let active = key(self.active_cmds).unwrap_or(idle);
        Some(LibraryDrawing { idle, active })
    }

    /// Instancia um `SchematicItem` nas coordenadas `(x, y)` com os valores padrão de `CADe_SIMU.exe`.
    pub fn instantiate(&self, id: i32, x: i32, y: i32, orientation: i32) -> SchematicItem {
        let mut pins: [String; 9] = Default::default();
        for (idx, p) in self.pins.iter().enumerate().take(9) {
            pins[idx] = p.default_label.to_string();
        }
        SchematicItem {
            id,
            tipo: self.tipo,
            tag: self.default_tag.to_string(),
            value: self.default_value.to_string(),
            pins,
            pin_visibility: [1; 9],
            x1: x,
            y1: y,
            x2: x,
            y2: y,
            aux_coords: [
                self.bounds.0 / 5,
                self.bounds.1 / 5,
                self.bounds.2 / 5,
                self.bounds.3 / 5,
            ],
            color: if self.tipo == 9008 { 1 } else { 0 },
            orientation,
            subvariant: 0,
            show_tag: if self.default_tag.is_empty() { 0 } else { 1 },
            show_value: if self.default_value.is_empty() { 0 } else { 1 },
            extra_int1: 0,
            extra_int2: 0,
            trailing_str: String::new(),
            qet_type: None,
            qet_uuid: None,
            symbol_id: None,
            symbol_state: None,
            group_id: None,
            function: None,
            concept_id: None,
            section: None,
            length_cm: None,
            article: None,
            library: None,
            picture: None,
            params: Default::default(),
        }
    }

    /// Retorna as coordenadas no mundo `(wx, wy)` de cada terminal após aplicar a orientação `0..=7`.
    pub fn world_pins(&self, item: &SchematicItem) -> Vec<(usize, String, (i32, i32))> {
        self.pins
            .iter()
            .enumerate()
            .map(|(idx, p)| {
                let (rx, ry) = transform_offset(p.conn_pos.0, p.conn_pos.1, item.orientation);
                // As vias de ar dos atuadores têm o nome da norma; esses campos guardam a configuração.
                let via = first_fluid_port(self.tipo).is_some_and(|n| idx >= n);
                let label = if !via && idx < item.pins.len() && !item.pins[idx].is_empty() {
                    item.pins[idx].clone()
                } else {
                    p.default_label.to_string()
                };
                (idx, label, (item.x1 + rx, item.y1 + ry))
            })
            .collect()
    }

    /// Bornes cujo nome se edita nas propriedades, a contar do primeiro: nos atuadores com
    /// eletroválvula embutida, só os elétricos.
    pub fn named_pins(&self) -> usize {
        first_fluid_port(self.tipo).unwrap_or(self.pins.len())
    }

    /// A ventosa usa o mesmo traço das peças da paleta pneumática.
    pub fn svg_stroke_width(&self) -> f32 {
        match self.tipo {
            _ if self.drawing().is_some() => 1.5,
            10500..=10509 | 10550 => 1.5,
            t if fine_line(t) => 1.5,
            _ => 1.8,
        }
    }

    /// Desenho de uma peça da folha: o da simulação e, nos detetores e nas bobinas, o das
    /// propriedades (saída PNP, NPN ou dois fios; bobina com retenção, temporizador cíclico).
    pub fn svg_for_item(
        &self,
        item: &SchematicItem,
        running: bool,
        state: &crate::model::ItemSimState,
        active: bool,
    ) -> Option<std::borrow::Cow<'static, str>> {
        use crate::symbols::config::DetectorWiringMode;
        if !running {
            if let Some(key) = crate::symbols::pneu::atuadores::chave_parada(item) {
                return Some(key.into());
            }
        }
        if let Some(key) = semiconductor(item, running, state).filter(|_| self.drawing().is_none())
        {
            return Some(key.into());
        }
        if let Some(drawing) = self.drawing() {
            let on = running && shown_active(item, state, active);
            return Some(if on { drawing.active } else { drawing.idle }.into());
        }
        if matches!(self.tipo, 9000..=9016) {
            // O sinaleiro intermitente apaga-se a cada meio período.
            let dark = self.tipo == 9009 && state.timer_phase != 0;
            let (idle, act) = find_symbol_ref(coil_drawn_as(item))?.svg_paths()?;
            let file = if running && active && !dark {
                act
            } else {
                idle
            };
            return Some(if latching_coil(item) {
                format!("{file}{}", crate::symbols::svg_symbol::LATCHING_COIL).into()
            } else {
                file.into()
            });
        }
        // Motores: a seta gira para o lado em que o motor roda. Parado, travado ou em falta de fase,
        // não há seta.
        if crate::symbols::config::turns(self.tipo) {
            let (idle, act) = self.svg_paths()?;
            if !running || state.motor_dir == 0 {
                return Some(idle.into());
            }
            // Numa peça espelhada a folha inverte o desenho: a seta compensa, para o sentido que se
            // vê ser o do motor.
            let side = if item.orientation.rem_euclid(8) >= 4 {
                -1
            } else {
                1
            };
            return Some(
                format!(
                    "{act}{}{}:{}",
                    crate::symbols::svg_symbol::TURNING,
                    side * state.stepper_angle_tenths,
                    side * i32::from(state.motor_dir)
                )
                .into(),
            );
        }
        if !detector_in_drawing(self.tipo) {
            return self.svg_in_state(running, state, active);
        }
        let (idle, act) = self.svg_paths()?;
        let file = if running && detector_detected(item, state) {
            act
        } else {
            idle
        };
        let output = match DetectorWiringMode::from_item(item) {
            _ if self.pins.len() < 3 => "",
            DetectorWiringMode::Pnp => "",
            DetectorWiringMode::Npn => crate::symbols::svg_symbol::NPN_OUTPUT,
            DetectorWiringMode::TwoWire => crate::symbols::svg_symbol::TWO_WIRE_OUTPUT,
        };
        Some(if output.is_empty() {
            file.into()
        } else {
            format!("{file}{output}").into()
        })
    }

    /// Desenho da peça no estado da simulação: o ficheiro ou a chave que `get_parsed_svg` entende.
    /// `active` é o estado acionado, tal como a folha ou a exportação o entendem.
    pub fn svg_in_state(
        &self,
        running: bool,
        state: &crate::model::ItemSimState,
        active: bool,
    ) -> Option<std::borrow::Cow<'static, str>> {
        let (idle, act) = self.svg_paths()?;
        // Os atuadores com eletroválvula seguem a posição da simulação.
        if let Some(key) = crate::symbols::pneu::atuadores::chave(self.tipo, running, state) {
            return Some(key.into());
        }
        // Num seccionador fechado, o segundo desenho, com os cartuchos fundidos a vermelho.
        if crate::symbols::config::is_fuse_switch(self.tipo) {
            let blown = crate::symbols::config::blown_poles(self.tipo, state);
            return Some(match blown {
                _ if !active => idle.into(),
                0 => act.into(),
                _ => format!("{act}{}{blown}", crate::symbols::svg_symbol::BLOWN_POLES).into(),
            });
        }
        // Um fusível conduz em repouso: o segundo desenho é o do elo fundido.
        if crate::symbols::config::fused_poles(self.tipo) > 0 {
            return Some(
                match crate::symbols::config::blown_poles(self.tipo, state) {
                    blown if !running || blown == 0 => idle.into(),
                    1 => act.into(),
                    blown => {
                        format!("{idle}{}{blown}", crate::symbols::svg_symbol::BLOWN_POLES).into()
                    }
                },
            );
        }
        // Seletoras de várias posições: um desenho por posição.
        if matches!(self.tipo, 8020 | 8021) && running {
            return Some(match crate::symbols::config::selector_position(state) {
                0 => idle.into(),
                1 => act.into(),
                pos => crate::symbols::canonical::drawings_of(self.tipo)
                    .get(pos as usize)
                    .map_or(idle, String::as_str)
                    .into(),
            });
        }
        // Conversores, contator inversor e motores de passo: conduz o semicondutor do sentido ou da
        // fase em que a simulação está.
        if let Some(on) = conducting_mask(self.tipo, state).filter(|_| running) {
            return Some(format!("{idle}{}{on}", crate::symbols::svg_symbol::CONDUCTING).into());
        }
        Some(if active { act } else { idle }.into())
    }

    /// Canto do nome do borne, em relação à peça. Nas peças da proposta A cujo corpo chega à faixa
    /// dos números de baixo, o nome desce para junto do borne.
    pub fn label_offset(&self, idx: usize) -> (i32, i32) {
        let pin = &self.pins[idx];
        let (x, y) = pin.label_pos;
        if self.drawing().is_some() {
            return (x, y);
        }
        match self.tipo {
            // O círculo da terra é maior do que os das fases.
            3002 | 3005 | 3007 | 3011 if pin.default_label == "PE" => (x, y - 1),
            // A barra do PE faz o símbolo mais alto do que as outras alimentações.
            3015 => (x, y - 2),
            // Bornes e réguas: o nome fica à altura do borne, por fora do contorno.
            4011 | 4012 | 4015..=4017 if pin.conn_pos.1 == 0 => (x, y - 1),
            4011 | 4012 | 4015..=4017 => (x, pin.conn_pos.1),
            1050..=1063
            | 1065..=1067
            | 1070..=1076
            | 1080..=1102
            | 1105..=1123
            | 3012..=3014
            | 3016..=3018
            | 3020
            | 5005..=5009
            | 6000..=6006
            | 6013
            | 6014
            | 7003
            | 7007
            | 7011
            | 7015
            | 7500..=7570
            | 7577
            | 7582
            | 7594
            | 7600
            | 8003
            | 8007
            | 8011
            | 8015
            | 8019
            | 9000..=9016
            | 9040..=9045
                // A saída dos detetores e a porta de um transístor ficam com o nome por cima do fio.
                if pin.conn_pos.1 != 6 && pin.conn_pos.1 != 9 && pin.conn_pos.1 > 0 =>
            {
                (x, pin.conn_pos.1 - 1)
            }
            _ => (x, y),
        }
    }

    /// Centro do círculo de um polo de corrente contínua, se o nome do borne for um sinal: o sinal
    /// escreve-se lá dentro. Outro nome fica por cima, como nas restantes alimentações.
    pub fn sign_center(&self, idx: usize, label: &str) -> Option<(i32, i32)> {
        let (x, y) = self.pins[idx].conn_pos;
        (self.drawing().is_none()
            && matches!(self.tipo, 3008..=3010)
            && matches!(label.trim(), "+" | "-" | "−"))
        .then_some((x, y - 3))
    }

    /// Os desenhos em repouso e acionada, tal como `get_parsed_svg` os entende: os da biblioteca
    /// IEC ([`crate::symbols::canonical::drawings_of`]) ou, nas peças de ar, os que o código faz.
    pub fn svg_paths(&self) -> Option<(&'static str, &'static str)> {
        if let Some(drawing) = self.drawing() {
            return Some((drawing.idle, drawing.active));
        }
        match self.tipo {
            10507 => Some((
                crate::symbols::svg_symbol::CUP_REST,
                crate::symbols::svg_symbol::CUP_ACTIVE,
            )),
            7576 => Some((
                crate::symbols::pneu::svg_editaveis::VACUOSTATO_NA_REPOUSO,
                crate::symbols::pneu::svg_editaveis::VACUOSTATO_NA_ATIVO,
            )),
            7588 => Some((
                crate::symbols::pneu::svg_editaveis::VACUOSTATO_NF_REPOUSO,
                crate::symbols::pneu::svg_editaveis::VACUOSTATO_NF_ATIVO,
            )),
            t if crate::symbols::pneu::atuadores::e_atuador(t) => {
                crate::symbols::pneu::atuadores::chaves_fixas(t)
            }
            t => {
                let files = crate::symbols::canonical::drawings_of(t);
                let idle = files.first()?;
                if t == 1085 {
                    // O segundo desenho do IGBT é o que tem díodo, e não o de quem conduz.
                    return Some((idle, idle));
                }
                // Um só desenho nas peças que conduzem sempre, como os bornes.
                Some((idle, files.get(1).unwrap_or(idle)))
            }
        }
    }
}
