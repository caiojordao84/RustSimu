//! Uma coisa da folha: peça, fio, tubo, texto, desenho livre, cabo ou tabela.

use serde::{Deserialize, Serialize};

use super::settings::GraphicLineStyle;
use super::state::{ItemSimState, SimState};
use super::transform_offset;
use super::units::{PneuFlowUnit, PneuPressureUnit};

/// Aplica o balde de preenchimento de cor (`Rellenar color`, ferramenta `6`, `0x8017` `0x00439310`)
/// em figuras fechadas (`tipo = 2, 3, 4, 5`), convertendo vazadas (`2 -> 4`, `3 -> 5`).
// RE: 0x00439310 (`tipo == 2..=5`)
pub fn apply_fill_bucket_to_item(item: &mut SchematicItem, color_rgb: i32) -> bool {
    match item.tipo {
        2 | 4 => {
            item.tipo = 4;
            item.color = color_rgb;
            item.set_graphic_fill(true);
            true
        }
        3 | 5 => {
            item.tipo = 5;
            item.color = color_rgb;
            item.set_graphic_fill(true);
            true
        }
        _ => false,
    }
}

/// `tipo` dos tubos de ar e de óleo. O meio fica em `subvariant` (`0` ar, `1` óleo).
pub const TUBO: i32 = 4005;
/// `tipo` da linha de sinal de um diagrama de blocos: leva uma tensão em relação ao zero da folha, mas
/// não é um condutor, e por isso não se numera nem entra nos cabos.
pub const SINAL: i32 = 4020;
/// Tabela de peças colocada na folha. O CADe_SIMU não a conhece: ver
/// [`crate::sheet::parts_table::flattened`].
pub const TABELA_DE_PECAS: i32 = 11;
/// Traço de um cabo sobre os fios: ver [`crate::project::cables`].
pub const CABO: i32 = 12;
/// Código da ferramenta Tubo de óleo; o troço fica um [`TUBO`] com `subvariant == 1`.
pub const FERRAMENTA_TUBO_OLEO: i32 = 4025;
/// Códigos da ferramenta Fio que traçam as três fases de uma vez, e as três com o neutro: ver
/// [`crate::editing::bundle`]. Na folha ficam fios de fase e de neutro.
pub const FERRAMENTA_3F: i32 = 4026;
pub const FERRAMENTA_3F_N: i32 = 4027;

/// Item do diagrama esquemático, compatível 1:1 com os arrays paralelos de `CCADe_SIMUView`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchematicItem {
    pub id: i32,
    /// Código `tipo` original do CADe_SIMU (`1`, `8`, `1000..10550`).
    pub tipo: i32,
    /// Identificador do componente (`this + 0x3f64`, ex: `-KM1`, `-Q1`, `-S1`, `-M1`).
    pub tag: String,
    /// Valor / Texto secundário (`this + 0x21424`, ex: tempo do temporizador `"5"` s).
    pub value: String,
    /// Nomes dos até 9 terminais (`this + 0x465e4 .. 0x55fe4`, ex: `["1","3","5","2","4","6",...]`).
    pub pins: [String; 9],
    /// Visibilidade dos terminais (`this + 0x57f24 .. 0x67924`, `1` = visível).
    pub pin_visibility: [i32; 9],
    /// Coordenada principal X1 (`this + 0x5ea4`) na escala `.cad` (1 passo da grade = 3).
    pub x1: i32,
    /// Coordenada principal Y1 (`this + 0x7de4`) na escala `.cad` (1 passo da grade = 3).
    pub y1: i32,
    /// Coordenada secundária X2 (`this + 0x9d24`, usada em cabos/linhas/retângulos).
    pub x2: i32,
    /// Coordenada secundária Y2 (`this + 0xbc64`, usada em cabos/linhas/retângulos).
    pub y2: i32,
    /// Coordenadas auxiliares de caixa delimitadora (`0xdba4`, `0xfae4`, `0x11a24`, `0x13964`).
    pub aux_coords: [i32; 4],
    /// Cor / estado salvo (`this + 0x177e4`).
    pub color: i32,
    /// Orientação `0..=7` (`this + 0x19724`).
    pub orientation: i32,
    /// Espessura / subvariante (`this + 0x1b664`).
    pub subvariant: i32,
    /// Exibir tag (`this + 0x1d5a4`, `1` = sim).
    pub show_tag: i32,
    /// Exibir valor (`this + 0x1f4e4`, `1` = sim).
    pub show_value: i32,
    /// Inteiros de configuração (`this + 0x23364`, `0x252a4`).
    pub extra_int1: i32,
    pub extra_int2: i32,
    /// String final (`this + 0x69864`, usada para textos `tipo == 8`).
    pub trailing_str: String,
    /// Tipo de elemento original do QElectroTech (ex: "embed://import/classic_car/Chassis_ground_001.elmt")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qet_type: Option<String>,
    /// UUID original do elemento no arquivo .qet
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qet_uuid: Option<String>,
    /// Identificador Canônico D2 (5 hex maiúsculo, ex: "00020").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol_id: Option<String>,
    /// Estado dinâmico do símbolo D2 (1 hex maiúsculo, ex: '0', '1').
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol_state: Option<char>,
    /// Identificador opcional do grupo ao qual o elemento pertence (Ctrl+G).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<u32>,
    /// Função descritiva do elemento (ex: "Alimentação Principal", "Comando Bomba").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function: Option<String>,
    /// Conceito semântico canônico unificado do RustSimu (ex: "el.act.pb.no").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concept_id: Option<String>,
    /// Fios: secção do condutor, como se escreveu (`1,5`, `AWG 14`). Ver [`crate::project::numbering`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// Fios: comprimento deste troço, em centímetros.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_cm: Option<u32>,
    /// Artigo do catálogo que o aparelho é, `marca|referência`. Ver [`crate::library::articles`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub article: Option<String>,
    /// Símbolo de uma biblioteca do utilizador com que a peça se desenha. Ver [`crate::library::libraries`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<crate::model::symbol::LibraryLink>,
    /// Uma imagem da folha (`tipo` 9): o ficheiro vai com o projeto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<crate::model::SheetImage>,
    /// Os ajustes e as falhas que não estão no valor inicial, pela chave. Ver
    /// [`crate::symbols::params`].
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub params: std::collections::BTreeMap<String, String>,
}

impl SchematicItem {
    /// Retorna o identificador de símbolo canônico ou slug/tipo legado.
    pub fn symbol_id_or_slug(&self) -> Option<&str> {
        self.symbol_id.as_deref().or(self.qet_type.as_deref())
    }
    /// Retorna o estado dinâmico de simulação deste item a partir de um `SimState`.
    pub fn sim(&self, sim: &SimState) -> ItemSimState {
        sim.get(self.id)
    }

    /// TAGs dos aparelhos elétricos ligados a uma peça de fluidos, guardadas nos dois últimos
    /// campos de `pins` (as peças de fluidos têm no máximo cinco vias).
    ///
    /// Válvula: solenoides `a` e `b`. Cilindro: fins de curso recuado e avançado. Bomba: motor
    /// elétrico que a aciona, no primeiro.
    pub fn fluid_links(&self) -> [&str; 2] {
        [self.pins[7].trim(), self.pins[8].trim()]
    }

    pub fn set_fluid_links(&mut self, first: &str, second: &str) {
        self.pins[7] = first.to_string();
        self.pins[8] = second.to_string();
    }

    /// Unidade de pressão operacional configurada na fonte de ar comprimido (`pins[1]`, padrão `MPa`).
    pub fn pneu_pressure_unit(&self) -> PneuPressureUnit {
        PneuPressureUnit::from_code(&self.pins[1])
    }

    /// Valor numérico de pressão na unidade selecionada (`pins[2]`, padrão `0.6 MPa`).
    pub fn pneu_pressure_raw_value(&self) -> f32 {
        let unit = self.pneu_pressure_unit();
        self.pins[2]
            .trim()
            .replace(',', ".")
            .parse::<f32>()
            .unwrap_or_else(|_| unit.default_value())
            .clamp(unit.min_value(), unit.max_value())
    }

    /// Pressão operacional efetiva convertida para `MPa` (`-0.1..=2.0`, padrão `0.6 MPa`; abaixo de zero só faz
    /// sentido numa fonte).
    pub fn pneu_pressure_mpa(&self) -> f32 {
        let unit = self.pneu_pressure_unit();
        unit.to_mpa(self.pneu_pressure_raw_value())
    }

    /// Pressão operacional efetiva em `kPa` inteiros (`1 MPa = 1000 kPa`, padrão `600` = `0.60 MPa`).
    pub fn pneu_pressure_kpa(&self) -> u32 {
        (self.pneu_pressure_mpa() * 1000.0)
            .round()
            .clamp(0.0, 2000.0) as u32
    }

    /// Unidade de vazão máxima configurada na fonte de ar comprimido (`pins[3]`, padrão `l/min`).
    pub fn pneu_flow_unit(&self) -> PneuFlowUnit {
        PneuFlowUnit::from_code(&self.pins[3])
    }

    /// Valor numérico de vazão máxima na unidade selecionada (`pins[4]`, padrão `1000 l/min`).
    pub fn pneu_flow_raw_value(&self) -> f32 {
        let unit = self.pneu_flow_unit();
        self.pins[4]
            .trim()
            .replace(',', ".")
            .parse::<f32>()
            .unwrap_or_else(|_| unit.default_value())
            .clamp(0.0, unit.max_value())
    }

    /// Vazão máxima efetiva convertida para `l/min` (`0.0..=5000.0`, padrão `1000.0 l/min`).
    pub fn pneu_flow_lpm(&self) -> f32 {
        let unit = self.pneu_flow_unit();
        unit.to_lpm(self.pneu_flow_raw_value())
    }

    /// Vazão máxima efetiva em `l/min` inteiros (`0..=5000`, padrão `1000`).
    pub fn pneu_flow_lpm_u32(&self) -> u32 {
        self.pneu_flow_lpm().round().clamp(0.0, 5000.0) as u32
    }

    pub fn pneu_pressure_value(&self) -> f32 {
        self.pneu_pressure_raw_value()
    }

    pub fn pneu_flow_value(&self) -> f32 {
        self.pneu_flow_raw_value()
    }

    pub fn pneu_flow_lmin(&self) -> f32 {
        self.pneu_flow_lpm()
    }

    /// Verifica se este `tipo` utiliza o formato estendido (11 strings + 24 inteiros) no `.cad`
    /// conforme `0x00431886` em `CADe_SIMU.exe` (`1052`, `1073`, `10500..=10550`).
    pub fn is_extended_cad_type(tipo: i32) -> bool {
        tipo == 1052 || tipo == 1073 || (10500..=10550).contains(&tipo)
    }

    /// Verifica se este item é um cabo/condutor elétrico (`4000` Fase, `4009` Neutro, `4010` PE, etc.).
    /// Nota: `4001` no `.cad` é o ponto de conexão (Empalme/Nó) e `1` é linha gráfica.
    pub fn is_wire(&self) -> bool {
        matches!(
            self.tipo,
            4000 | 4002
                | 4003
                | 4004
                | 4005
                | 4006
                | 4007
                | 4008
                | 4009
                | 4010
                | 4018
                | 4019
                | SINAL
        )
    }

    /// Linha de sinal de um diagrama de blocos.
    #[inline]
    pub fn is_signal(&self) -> bool {
        self.tipo == SINAL
    }

    /// Fio elétrico: os cabos sem os tubos, as mangueiras nem as linhas de sinal.
    pub fn is_conductor(&self) -> bool {
        self.is_wire()
            && !self.is_signal()
            && !self.is_tube()
            && !self.is_hose_trunk()
            && !self.is_hose_port()
    }

    /// Tubo de ar ou de óleo (ferramenta Tubo).
    #[inline]
    pub fn is_tube(&self) -> bool {
        self.tipo == TUBO
    }

    /// Tubo de óleo: tubo com `subvariant == 1`. Os outros tubos são de ar.
    #[inline]
    pub fn is_oil_tube(&self) -> bool {
        self.is_tube() && self.subvariant == 1
    }

    /// Indica linha tronco visual de mangueira multipolar (`4002` com `subvariant == 1`).
    #[inline]
    pub fn is_hose_trunk(&self) -> bool {
        self.tipo == 4002 && self.subvariant == 1
    }

    /// Indica porta de entrada/saída de mangueira multipolar (`4003`/`4004` com `subvariant == 1`).
    #[inline]
    pub fn is_hose_port(&self) -> bool {
        matches!(self.tipo, 4003 | 4004) && self.subvariant == 1
    }

    /// Verifica se este item é um ponto de conexão (nó / junção `4001`, `4013` ou `4014`).
    pub fn is_junction(&self) -> bool {
        matches!(self.tipo, 4001 | 4013 | 4014)
    }

    pub fn new_wire(id: i32, tipo: i32, x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        Self {
            id,
            tipo,
            tag: String::new(),
            value: String::new(),
            pins: Default::default(),
            pin_visibility: [0; 9],
            x1,
            y1,
            x2,
            y2,
            aux_coords: [0, 0, 0, 0],
            color: 0,
            orientation: 0,
            subvariant: 0,
            show_tag: 0,
            show_value: 0,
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

    pub fn new_junction(id: i32, x: i32, y: i32) -> Self {
        Self::new_wire(id, 4001, x, y, x, y)
    }

    pub fn new_graphic(id: i32, tipo: i32, x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        let mut item = Self::new_wire(id, tipo, x1, y1, x2, y2);
        if tipo == 8 {
            // Padrão CADe_SIMU: lfHeight -16 (3.2u), lfWeight 400 (Regular)
            item.extra_int1 = -16;
            item.show_value = 400;
        }
        item
    }

    #[inline]
    pub fn is_graphic(&self) -> bool {
        matches!(self.tipo, 1..=5 | 8..=12)
    }

    /// Indica se este item é uma figura vetorial auxiliar (`1`=Linha, `2`=Retângulo, `3`=Elipse,
    /// `4`=Retângulo preenchido, `5`=Elipse preenchida, `10`=Arco RustSimu).
    #[inline]
    pub fn is_vector_graphic(&self) -> bool {
        matches!(self.tipo, 1..=5 | 10)
    }

    /// Tabela de peças colocada na folha: ver [`crate::sheet::parts_table`].
    #[inline]
    pub fn is_parts_table(&self) -> bool {
        self.tipo == TABELA_DE_PECAS
    }

    /// Traço de um cabo sobre os fios: ver [`crate::project::cables`].
    #[inline]
    pub fn is_cable(&self) -> bool {
        self.tipo == CABO
    }

    /// Tabela ou cabo: o desenho sai do esquema e está em [`SchematicDocument::tables`].
    #[inline]
    pub fn is_computed(&self) -> bool {
        self.is_parts_table() || self.is_cable()
    }

    /// Indica se este item é um objeto gráfico, uma imagem, uma tabela ou um cabo
    /// (`1..=5 | 9..=12`).
    #[inline]
    pub fn is_graphic_object(&self) -> bool {
        matches!(self.tipo, 1..=5 | 9..=12)
    }

    /// Altura tipográfica em unidades de mundo `.cad` para anotações de texto (`tipo == 8`).
    ///
    /// No formato `.cad` nativo, `extra_int1` armazena `lfHeight` Win32 GDI (ex.: `-16` ≈ 3.2 u).
    pub fn text_world_height(&self) -> f32 {
        if self.extra_int1 == 0 {
            3.2
        } else {
            ((self.extra_int1.unsigned_abs() as f32) * 0.20).clamp(2.0, 16.0)
        }
    }

    /// Define a altura tipográfica de um item de texto (`tipo == 8`) convertendo para `lfHeight` em `extra_int1`.
    pub fn set_text_world_height(&mut self, world_h: f32) {
        let clamped = world_h.clamp(2.0, 16.0);
        let lf_height = ((clamped / 0.20).round() as i32).max(10);
        self.extra_int1 = -lf_height;
    }

    /// Indica se o texto (`tipo == 8`) está em negrito conforme `lfWeight` em `show_value` (>= 600).
    #[inline]
    pub fn text_is_bold(&self) -> bool {
        self.show_value >= 600
    }

    /// Define o peso tipográfico de um item de texto (`400` normal, `700` negrito).
    pub fn set_text_bold(&mut self, bold: bool) {
        self.show_value = if bold { 700 } else { 400 };
    }

    /// Calcula `(largura, altura)` locais não rotacionadas do texto (`tipo == 8`) em unidades de mundo.
    pub fn text_local_size(&self) -> (i32, i32) {
        let world_h = self.text_world_height();
        let line_h = world_h * 1.32;
        let max_chars = self
            .trailing_str
            .split('\n')
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0)
            .max(4);
        let line_count = self.trailing_str.split('\n').count().max(1);
        let est_w = (max_chars as f32 * world_h * 0.62).ceil() as i32;
        let est_h = (line_count as f32 * line_h).ceil() as i32;

        if self.subvariant == 1 {
            let box_w = if self.x2 != self.x1 {
                (self.x2 - self.x1).abs().max(24)
            } else {
                est_w.max(24) + 4
            };
            let box_h = if self.y2 != self.y1 {
                (self.y2 - self.y1).abs().max(8).max(est_h + 3)
            } else {
                est_h.max(8) + 3
            };
            (box_w, box_h)
        } else {
            (est_w.max(6), est_h.max(4))
        }
    }

    /// Sincroniza `(x2, y2)` após edição de conteúdo/tamanho/modo em itens de texto (`tipo == 8`).
    pub fn sync_text_bounds(&mut self) {
        if self.tipo != 8 {
            return;
        }
        let (w, h) = self.text_local_size();
        self.x2 = self.x1 + w;
        self.y2 = self.y1 + h;
    }

    /// Retorna `(min_x, min_y, max_x, max_y)` em coordenadas de mundo considerando fonte, múltiplas linhas e rotação.
    pub fn text_world_bounds(&self) -> (i32, i32, i32, i32) {
        let (w, h) = self.text_local_size();
        let ox = if self.subvariant == 1 {
            self.x1.min(self.x2)
        } else {
            self.x1
        };
        let oy = if self.subvariant == 1 {
            self.y1.min(self.y2)
        } else {
            self.y1
        };
        let corners = [(0, 0), (w, 0), (0, h), (w, h)];
        let rot = self.orientation.rem_euclid(4);
        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;
        for (cx, cy) in corners {
            let (rx, ry) = transform_offset(cx, cy, rot);
            let px = ox + rx;
            let py = oy + ry;
            min_x = min_x.min(px);
            max_x = max_x.max(px);
            min_y = min_y.min(py);
            max_y = max_y.max(py);
        }
        (min_x - 2, min_y - 2, max_x + 2, max_y + 2)
    }

    /// Estilo do traço para objetos vetoriais (`tipo == 1..=5 | 10`), persistido em `extra_int1`.
    pub fn graphic_line_style(&self) -> GraphicLineStyle {
        GraphicLineStyle::from_raw(self.extra_int1)
    }

    /// Define o estilo do traço (`extra_int1`) para objetos vetoriais (`tipo == 1..=5 | 10`).
    pub fn set_graphic_line_style(&mut self, style: GraphicLineStyle) {
        self.extra_int1 = style as i32;
    }

    /// Espessura do traço para objetos vetoriais (`tipo == 1..=5 | 9 | 10`), persistida em `extra_int2` (décimos de px).
    pub fn graphic_stroke_width(&self) -> f32 {
        if self.extra_int2 <= 0 {
            1.3
        } else {
            (self.extra_int2 as f32 / 10.0).clamp(0.6, 8.0)
        }
    }

    /// Define a espessura do traço em px base para objetos vetoriais (`extra_int2`).
    pub fn set_graphic_stroke_width(&mut self, width: f32) {
        self.extra_int2 = (width.clamp(0.6, 8.0) * 10.0).round() as i32;
    }

    /// Indica se retângulo/círculo (`tipo == 2..=5`) possui preenchimento (`4`/`5` preenchidos nativos ou `show_value != 0`).
    #[inline]
    pub fn graphic_has_fill(&self) -> bool {
        matches!(self.tipo, 4 | 5) || self.show_value != 0
    }

    /// Define preenchimento translúcido em `show_value` para retângulo/círculo (`tipo == 2..=5`).
    pub fn set_graphic_fill(&mut self, filled: bool) {
        self.show_value = if filled { 1 } else { 0 };
    }

    /// Indica se o retângulo (`tipo == 2 | 4`) possui cantos arredondados (`subvariant == 1`).
    #[inline]
    pub fn graphic_rounded_corners(&self) -> bool {
        matches!(self.tipo, 2 | 4) && self.subvariant == 1
    }
}
