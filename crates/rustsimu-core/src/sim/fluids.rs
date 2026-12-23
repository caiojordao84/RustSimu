//! Acoplamento `MotorFluidos` (ar e óleo) ↔ solver elétrico / `SimState`.
//!
//! Por tick: bobinas/`A1`–`A2` → carretel; `MotorFluidos::passo`; curso/pressostato
//! → `ItemSimState.active`; `NoFluido` nos tubos para coloração.
//!
//! A ligação à parte elétrica faz-se pela TAG, como nos contactores, e funciona entre folhas:
//! explícita nos campos de [`SchematicItem::fluid_links`] ou, na falta deles, deduzida do nome
//! (`1V1` ↔ `1Y1`, `1A1` ↔ `1S1`/`1S2`). Ver [`collect_triggers`].

use crate::canonical::CanonicalKind;
use crate::dictionary::global_concept_dictionary;
use crate::model::{ItemSimState, Potential, SchematicItem, SimState};
use crate::pneu::ar::centro_53;
use crate::pneu::contrato::{
    Acionamento, CursoCilindro, EstadoCarretel, EstadoPistao, NoFluido, Valvula, CURSO_LIMIAR_PM,
};
use crate::pneu::hidraulica;
use crate::pneu::motor::{
    valvula_3_2_nc, valvula_5_2, valvula_5_3, ComandoEletrico, Dispositivo, MotorFluidos, Piloto,
    Porta,
};
use crate::pneu::oleo::{enchimento, valvula_4_2, valvula_4_3, PecaOleo, PistaoOleo};
use crate::pneu::qet_hidraulico;
use crate::pneu::valvula::{self, ConfigValvula, LadoId};
use crate::sim::graph::NetworkGraph;
use crate::sim::solver::{has_voltage_diff, ExternalSimContext};
use std::collections::{HashMap, HashSet};

/// Indica se a peça é desenhada com um símbolo da biblioteca, e não com o da classe FluidSIM.
pub(crate) fn drawn_from_library(item: &SchematicItem) -> bool {
    matches!(item.tipo, 0 | 20000)
        && item.symbol_id_or_slug().is_some_and(|slug| {
            crate::pneu::svg_v1_classe(slug, false).is_none() && crate::svg_symbol::has_svg(slug)
        })
}

/// Resolve a classe FluidSIM (`PPE1`, `PVWE4`, …) de um item do canvas.
///
/// Um símbolo da biblioteca só se comporta como a classe se tiver o mesmo número de bornes; de
/// outro modo os bornes desenhados não corresponderiam aos simulados.
pub fn fluidsim_class_of(item: &SchematicItem) -> Option<String> {
    if let Some(codigo) = item
        .symbol_id_or_slug()
        .filter(|s| valvula::e_configuravel(s))
    {
        return Some(codigo.to_string());
    }
    if let Some(symbol) = qet_hidraulico::simbolo_do_item(item) {
        return symbol.ok().map(|s| s.classe.to_string());
    }
    let classe = resolve_fluidsim_class(item)?;
    if drawn_from_library(item) {
        let expected = crate::pneu::svg_v1_classe(&classe, false)?.1.len();
        let drawn = crate::svg_symbol::get_parsed_svg(item.symbol_id_or_slug()?)?;
        if drawn.terminals().len() != expected {
            return None;
        }
    }
    Some(classe)
}

fn resolve_fluidsim_class(item: &SchematicItem) -> Option<String> {
    let dict = global_concept_dictionary();
    if let Some(ref cid) = item.concept_id {
        if let Some(c) = dict.get_by_id(cid) {
            if let Some(ref fc) = c.fluidsim_class {
                return Some(fc.clone());
            }
        }
    }
    if let Some(r) = dict.resolve_item(item) {
        if let Some(ref fc) = r.concept.fluidsim_class {
            return Some(fc.clone());
        }
    }
    if let Some(sym) = item.symbol_id_or_slug() {
        let key = sym.trim().to_ascii_uppercase();
        if dict.get_by_fluidsim_class(&key).is_some() {
            return Some(key);
        }
    }
    None
}

fn pin_nodes_named(item: &SchematicItem, pin_nodes: &[usize]) -> HashMap<String, u32> {
    if let Some(Ok(symbol)) = qet_hidraulico::simbolo_do_item(item) {
        let ports = symbol.vias.iter().zip(pin_nodes);
        return ports.map(|(v, &n)| ((*v).into(), n as u32)).collect();
    }
    let mut map = HashMap::new();
    let class_terms = fluidsim_class_of(item)
        .and_then(|fc| crate::pneu::svg_v1_classe(&fc, false))
        .map(|(_, terms)| terms);

    for (i, &n) in pin_nodes.iter().enumerate() {
        let nome = class_terms
            .as_ref()
            .and_then(|terms| terms.get(i).map(|t| t.nome.clone()))
            .or_else(|| {
                item.pins
                    .get(i)
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
            })
            .or_else(|| {
                fluidsim_class_of(item).and_then(|fc| {
                    global_concept_dictionary()
                        .get_by_fluidsim_class(&fc)
                        .and_then(|c| c.canonical_pins.get(i).cloned())
                })
            })
            .unwrap_or_else(|| (i + 1).to_string());
        map.insert(nome, n as u32);
    }
    map
}

fn portas_de(mapa: &HashMap<String, u32>, nomes: &[&str]) -> Vec<Porta> {
    nomes
        .iter()
        .filter_map(|n| mapa.get(*n).map(|&no| Porta::nova(*n, no)))
        .collect()
}

/// Vias de uma válvula de ar. Os escapes descarregam sempre na atmosfera; os que o símbolo não
/// traz como borne ficam num nó interno.
fn valve_ports(
    m: &mut MotorFluidos,
    id: u32,
    mapa: &HashMap<String, u32>,
    nomes: &[&str],
) -> Vec<Porta> {
    let mut portas = portas_de(mapa, nomes);
    for escape in ["3", "5"].into_iter().filter(|e| nomes.contains(e)) {
        let no = match mapa.get(escape) {
            Some(&no) => no,
            None => {
                let no = internal_node(id, escape);
                portas.push(Porta::nova(escape, no));
                no
            }
        };
        m.dispositivos.push(Dispositivo::Escape { id, no });
    }
    portas
}

/// Posição do carretel de uma direcional de ar no passo anterior.
fn previous_spool(previous: &MotorFluidos, id: u32) -> Option<EstadoCarretel> {
    previous.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Direcional { id: i, valvula, .. } if *i == id => Some(valvula.estado),
        _ => None,
    })
}

/// Nó que não existe na folha, próprio de uma peça e de uma via.
fn internal_node(id: u32, via: &str) -> u32 {
    let via = via.bytes().next().map_or(0, u32::from);
    u32::MAX.wrapping_sub(id.wrapping_mul(256).wrapping_add(via))
}

fn tag_upper(item: &SchematicItem) -> String {
    item.tag.trim().to_uppercase()
}

#[derive(Debug, PartialEq, Eq)]
struct DeviceTag<'a> {
    prefix: &'a str,
    letter: &'a str,
    index: &'a str,
}

fn parse_tag(tag: &str) -> Option<DeviceTag<'_>> {
    let s = tag.trim().trim_start_matches('-');
    if s.is_empty() {
        return None;
    }
    let letter_start = s.find(|c: char| c.is_ascii_alphabetic())?;
    let prefix = &s[..letter_start];
    let rest = &s[letter_start..];
    let letter_end = rest
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(rest.len());
    let letter = &rest[..letter_end];
    let index = &rest[letter_end..];
    Some(DeviceTag {
        prefix,
        letter,
        index,
    })
}

fn coil_tag_matches(coils: &HashSet<String>, valve_tag: &str) -> bool {
    if valve_tag.is_empty() {
        return false;
    }
    let vt_clean = valve_tag.trim().trim_start_matches('-').to_uppercase();
    if coils.iter().any(|c| {
        c.trim()
            .trim_start_matches('-')
            .eq_ignore_ascii_case(&vt_clean)
    }) {
        return true;
    }
    let Some(vt) = parse_tag(&vt_clean) else {
        return false;
    };
    for coil in coils {
        let ct_clean = coil.trim().trim_start_matches('-').to_uppercase();
        if ct_clean == vt_clean {
            return true;
        }
        let Some(ct) = parse_tag(&ct_clean) else {
            continue;
        };
        // Bobinas geralmente usam letra Y, K ou mesma letra da válvula
        if !ct.letter.contains('Y') && !ct.letter.contains('K') && ct.letter != vt.letter {
            continue;
        }
        // Prefixo numérico do grupo (ex: 1V1 vs 1Y1) deve ser idêntico se ambos existirem
        if !vt.prefix.is_empty() && !ct.prefix.is_empty() && vt.prefix != ct.prefix {
            continue;
        }
        if !vt.index.is_empty() && !ct.index.is_empty() {
            if vt.index == ct.index || ct.index.starts_with(vt.index) {
                return true;
            }
        } else if (!vt.prefix.is_empty() && vt.prefix == ct.prefix)
            || (vt.prefix.is_empty()
                && ct.prefix.is_empty()
                && !vt.index.is_empty()
                && vt.index == ct.index)
        {
            return true;
        }
    }
    false
}

fn a1_a2_energizado(mapa: &HashMap<String, u32>, potentials: &[Potential]) -> bool {
    let (Some(&a1), Some(&a2)) = (mapa.get("A1"), mapa.get("A2")) else {
        return false;
    };
    let ia = a1 as usize;
    let ib = a2 as usize;
    if ia >= potentials.len() || ib >= potentials.len() {
        return false;
    }
    has_voltage_diff(potentials[ia], potentials[ib])
}

fn normalized_tag(raw: &str) -> String {
    raw.trim().trim_start_matches('-').to_uppercase()
}

fn has_tag<'a>(mut tags: impl Iterator<Item = &'a String>, wanted: &str) -> bool {
    let wanted = normalized_tag(wanted);
    !wanted.is_empty() && tags.any(|t| normalized_tag(t) == wanted)
}

/// Cilindro visto pela parte elétrica: posição e fins de curso que aciona.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CylinderState {
    pub tag: String,
    pub retracted_switch: String,
    pub extended_switch: String,
    /// `0` recuado, `1000` avançado.
    pub pos_permille: u64,
}

impl CylinderState {
    fn retracted(&self) -> bool {
        self.pos_permille <= u64::from(CURSO_LIMIAR_PM)
    }

    fn extended(&self) -> bool {
        self.pos_permille >= 1000 - u64::from(CURSO_LIMIAR_PM)
    }
}

fn is_cylinder_class(classe: &str) -> bool {
    matches!(
        classe,
        "PAL1" | "PAL2" | hidraulica::CILINDRO_DUPLO | hidraulica::CILINDRO_SIMPLES
    )
}

/// Pressostato de ar (`PSW1`) ou conversor (`PEW`) com o contacto elétrico no próprio desenho.
pub fn has_drawn_pressure_contact(item: &SchematicItem) -> bool {
    fluidsim_class_of(item).is_some_and(|c| matches!(c.as_str(), "PSW1" | "PEW"))
}

fn is_pressure_switch_class(classe: &str) -> bool {
    matches!(classe, "PSW1" | "PEW" | hidraulica::PRESSOSTATO)
}

/// Posição da haste, em milésimos do curso, se a peça for um cilindro do motor de fluidos
/// (que a guarda em `timer_elapsed_ms`).
pub fn cylinder_position(item: &SchematicItem, state: &ItemSimState) -> Option<u64> {
    fluidsim_class_of(item)
        .is_some_and(|c| is_cylinder_class(&c))
        .then_some(state.timer_elapsed_ms)
}

/// Ar nas câmaras de um cilindro pneumático no último passo: avanço e retorno. Um cilindro de
/// simples efeito não tem a segunda.
pub fn cylinder_chambers(
    item: &SchematicItem,
    sim: &SimState,
) -> [Option<crate::pneu::pressao::LeituraTubo>; 2] {
    let motor = &sim.fluids;
    let wanted = item.id as u32;
    let reading = |n: u32| {
        let estado = motor.no(n);
        crate::pneu::pressao::LeituraTubo {
            oleo: false,
            estado,
            kpa: motor.pressao_kpa(n),
            vacuo: estado != NoFluido::Suprimento && motor.nos_vacuo.contains(&n),
            misturado: motor.nos_misturados.contains(&n),
        }
    };
    motor
        .dispositivos
        .iter()
        .find_map(|d| match d {
            Dispositivo::CilindroDuplo {
                id,
                avanco,
                retorno,
                ..
            } if *id == wanted => Some([Some(reading(*avanco)), Some(reading(*retorno))]),
            Dispositivo::CilindroSimples { id, camara, .. } if *id == wanted => {
                Some([Some(reading(*camara)), None])
            }
            _ => None,
        })
        .unwrap_or([None, None])
}

/// Cilindros da folha, com a posição do último passo.
pub fn cylinder_states(items: &[SchematicItem], sim: &SimState) -> Vec<CylinderState> {
    items
        .iter()
        .filter(|it| fluidsim_class_of(it).is_some_and(|c| is_cylinder_class(&c)))
        .map(|it| {
            let [retracted, extended] = it.fluid_links();
            CylinderState {
                tag: tag_upper(it),
                retracted_switch: normalized_tag(retracted),
                extended_switch: normalized_tag(extended),
                pos_permille: sim.get(it.id).timer_elapsed_ms,
            }
        })
        .collect()
}

/// TAGs dos pressostatos fechados na folha.
pub fn closed_pressure_switches(
    items: &[SchematicItem],
    sim: &SimState,
) -> impl Iterator<Item = String> {
    items
        .iter()
        .filter(|it| sim.is_active(it.id) && !it.tag.trim().is_empty())
        .filter(|it| fluidsim_class_of(it).is_some_and(|c| is_pressure_switch_class(&c)))
        .map(tag_upper)
        .collect::<Vec<_>>()
        .into_iter()
}

/// TAGs dos contactos desta folha acionados por cilindros e pressostatos, seus ou de outra folha.
///
/// Os vínculos explícitos do cilindro valem para qualquer contacto com essa TAG. Os deduzidos só
/// para fins de curso: com dois ou mais no mesmo cilindro, o de número mais baixo é o recuado e o
/// mais alto o avançado; sozinho, é o avançado, salvo se a TAG acabar em `0` ou `R`.
pub fn collect_triggers(
    items: &[SchematicItem],
    sim: &SimState,
    ext: Option<&ExternalSimContext>,
) -> HashSet<String> {
    let mut cylinders = cylinder_states(items, sim);
    let mut pressure: HashSet<String> = closed_pressure_switches(items, sim)
        .map(|t| normalized_tag(&t))
        .collect();
    if let Some(ext) = ext {
        cylinders.extend(ext.cylinders.iter().cloned());
        pressure.extend(ext.pressure_switches.iter().map(|t| normalized_tag(t)));
    }
    if cylinders.is_empty() && pressure.is_empty() {
        return HashSet::new();
    }

    let named: Vec<(i32, String)> = cylinders
        .iter()
        .enumerate()
        .filter(|(_, c)| c.retracted_switch.is_empty() && c.extended_switch.is_empty())
        .map(|(i, c)| (i as i32, c.tag.clone()))
        .collect();
    let mut triggers = HashSet::new();
    let mut deduced: HashMap<u32, Vec<(u32, String)>> = HashMap::new();
    let dict = global_concept_dictionary();

    for item in items {
        let tag = tag_upper(item);
        let plain = normalized_tag(&tag);
        if plain.is_empty() || item.is_wire() || item.is_graphic() {
            continue;
        }
        let explicit: Vec<&CylinderState> = cylinders
            .iter()
            .filter(|c| c.retracted_switch == plain || c.extended_switch == plain)
            .collect();
        if !explicit.is_empty() {
            if explicit.iter().any(|c| {
                (c.retracted_switch == plain && c.retracted())
                    || (c.extended_switch == plain && c.extended())
            }) {
                triggers.insert(tag);
            }
            continue;
        }
        if pressure.contains(&plain) {
            triggers.insert(tag);
            continue;
        }
        if named.is_empty() {
            continue;
        }
        let is_limit_switch = dict.resolve_item(item).is_some_and(|r| {
            r.concept.kind == CanonicalKind::LimitSwitch && r.concept.fluidsim_class.is_none()
        });
        if is_limit_switch {
            if let Some(c) = match_cylinder(&named, &tag) {
                let number = parse_tag(&plain)
                    .and_then(|t| t.index.parse().ok())
                    .unwrap_or(0);
                deduced.entry(c).or_default().push((number, tag));
            }
        }
    }

    for (c, switches) in deduced {
        let cylinder = &cylinders[c as usize];
        let lowest = switches.iter().map(|s| s.0).min();
        let highest = switches.iter().map(|s| s.0).max();
        for (number, tag) in switches {
            let wants_retracted = if lowest == highest {
                tag.contains("R0")
                    || tag.ends_with('R')
                    || (number == 0 && tag.ends_with(|ch: char| ch.is_ascii_digit()))
            } else {
                Some(number) == lowest
            };
            let wants_extended = !wants_retracted && Some(number) == highest;
            if (wants_retracted && cylinder.retracted()) || (wants_extended && cylinder.extended())
            {
                triggers.insert(tag);
            }
        }
    }
    triggers
}

/// Peças de óleo de um item; nada se a classe não for hidráulica.
///
/// Um borne em falta fica num nó só dele, para não ligar peças por engano.
fn oil_part(
    item: &SchematicItem,
    classe: &str,
    mapa: &HashMap<String, u32>,
    previous: &MotorFluidos,
) -> Option<PecaOleo> {
    let id = item.id as u32;
    let no = |nome: &str| {
        mapa.get(nome)
            .copied()
            .unwrap_or_else(|| internal_node(id, nome))
    };
    if let Some(cfg) = ConfigValvula::de_codigo(classe).filter(|c| c.meio == valvula::Meio::Oleo) {
        let estado = match previous.peca_oleo(id) {
            Some(PecaOleo::Direcional { valvula, .. }) => valvula.estado,
            _ => cfg.estado_da_posicao(cfg.inicial),
        };
        let portas = cfg
            .disposicao()
            .1
            .into_iter()
            .map(|(num, _, _)| {
                let nome = cfg.nome_via(num);
                Porta::nova(nome.clone(), no(&nome))
            })
            .collect();
        return Some(PecaOleo::Direcional {
            id,
            valvula: Valvula::nova(estado, cfg.tabela(), Vec::new()),
            portas,
        });
    }
    if let Some(valvula) = qet_hidraulico::valvula(classe) {
        let portas = ["P", "T", "A", "B"]
            .iter()
            .map(|n| Porta::nova(*n, no(n)))
            .collect();
        return Some(PecaOleo::Direcional {
            id,
            valvula,
            portas,
        });
    }
    let peca = hidraulica::peca_da_classe(classe)?;
    let before = previous.peca_oleo(id);
    let piston = || match before {
        Some(PecaOleo::CilindroDuplo { pistao, .. } | PecaOleo::CilindroSimples { pistao, .. }) => {
            *pistao
        }
        _ if item.symbol_state == Some('1') => PistaoOleo::avancado(),
        _ => PistaoOleo::default(),
    };
    let ports = || {
        ["P", "T", "A", "B"]
            .iter()
            .map(|n| Porta::nova(*n, no(n)))
            .collect()
    };
    Some(match classe {
        hidraulica::RESERVATORIO => PecaOleo::Reservatorio { id, no: no("T") },
        hidraulica::BOMBA => PecaOleo::Bomba {
            id,
            succao: no("S"),
            pressao: no("P"),
            caudal: hidraulica::caudal_ou(&item.value, peca.valor_inicial),
            maxima_kpa: 25_000,
            ligada: true,
            sobrepressao: false,
        },
        hidraulica::LIMITADORA => PecaOleo::Limitadora {
            id,
            p: no("P"),
            t: no("T"),
            ajuste_kpa: hidraulica::pressao_ou(&item.value, peca.valor_inicial),
            aberta: false,
        },
        hidraulica::VALVULA_42_SOLENOIDE | hidraulica::VALVULA_42_ALAVANCA => {
            PecaOleo::Direcional {
                id,
                valvula: valvula_4_2(EstadoCarretel::Repouso),
                portas: ports(),
            }
        }
        hidraulica::VALVULA_43_FECHADO | hidraulica::VALVULA_43_CIRCULACAO => {
            PecaOleo::Direcional {
                id,
                valvula: valvula_4_3(EstadoCarretel::Centro, hidraulica::centro_43(classe)?),
                portas: ports(),
            }
        }
        hidraulica::RETENCAO => PecaOleo::Retencao {
            id,
            entrada: no("1"),
            saida: no("2"),
        },
        hidraulica::REGULADORA | hidraulica::REGULADORA_RETENCAO => PecaOleo::Reguladora {
            id,
            a: no("1"),
            b: no("2"),
            caudal: hidraulica::caudal_ou(&item.value, peca.valor_inicial),
            retorno_livre: classe == hidraulica::REGULADORA_RETENCAO,
        },
        hidraulica::CILINDRO_DUPLO => PecaOleo::CilindroDuplo {
            id,
            a: no("A"),
            b: no("B"),
            dados: hidraulica::dados_cilindro(&item.value),
            pistao: piston(),
        },
        hidraulica::CILINDRO_SIMPLES => PecaOleo::CilindroSimples {
            id,
            a: no("A"),
            dados: hidraulica::dados_cilindro(&item.value),
            pistao: piston(),
        },
        hidraulica::MOTOR => {
            let (cilindrada_cm3, carga_kpa) = hidraulica::dados_motor(&item.value);
            PecaOleo::Motor {
                id,
                a: no("A"),
                b: no("B"),
                cilindrada_cm3,
                carga_kpa,
                sentido: 0,
                rpm: 0,
            }
        }
        hidraulica::PRESSOSTATO => PecaOleo::Pressostato {
            id,
            no: no("1"),
            ajuste_kpa: hidraulica::pressao_ou(&item.value, peca.valor_inicial),
            fechado: matches!(before, Some(PecaOleo::Pressostato { fechado: true, .. })),
        },
        hidraulica::ACUMULADOR => {
            let (volume_cm3, precarga_kpa) = hidraulica::dados_acumulador(&item.value);
            PecaOleo::Acumulador {
                id,
                no: no("1"),
                volume_cm3,
                precarga_kpa,
                oleo_mm3: match before {
                    Some(PecaOleo::Acumulador { oleo_mm3, .. }) => *oleo_mm3,
                    _ => 0,
                },
            }
        }
        // O manómetro só lê o nó.
        _ => return None,
    })
}

/// Posição de uma válvula de óleo a partir dos solenoides ou da alavanca.
fn oil_spool(
    item: &SchematicItem,
    classe: &str,
    latched: bool,
    coils: &HashSet<String>,
) -> EstadoCarretel {
    let [a, _] = item.fluid_links();
    if qet_hidraulico::valvula(classe).is_some() {
        let on = if qet_hidraulico::manual(classe) {
            latched
        } else {
            has_tag(coils.iter(), a) || (a.is_empty() && coil_tag_matches(coils, &item.tag))
        };
        return if on {
            EstadoCarretel::Acionado
        } else {
            EstadoCarretel::Repouso
        };
    }
    match classe {
        hidraulica::VALVULA_42_ALAVANCA if latched => EstadoCarretel::Acionado,
        hidraulica::VALVULA_42_SOLENOIDE
            if has_tag(coils.iter(), a) || (a.is_empty() && coil_tag_matches(coils, &item.tag)) =>
        {
            EstadoCarretel::Acionado
        }
        hidraulica::VALVULA_42_ALAVANCA | hidraulica::VALVULA_42_SOLENOIDE => {
            EstadoCarretel::Repouso
        }
        _ => centred_spool(item, coils),
    }
}

/// Posição de uma válvula de três posições com dois solenoides e centrada por molas.
fn centred_spool(item: &SchematicItem, coils: &HashSet<String>) -> EstadoCarretel {
    let [a, b] = item.fluid_links();
    // Sem vínculo escrito: a única bobina da 4/2 segue a regra das válvulas de ar, e as duas da
    // 4/3 são `1Y1A`/`1Y1B` para a válvula `1V1`.
    let default_coil = |side: &str| {
        let tag = tag_upper(item);
        if tag.contains('V') {
            format!("{}{side}", tag.replacen('V', "Y", 1))
        } else {
            String::new()
        }
    };
    let on = |link: &str, side: &str| {
        if link.is_empty() {
            has_tag(coils.iter(), &default_coil(side))
        } else {
            has_tag(coils.iter(), link)
        }
    };
    // Com os dois solenoides ligados as forças anulam-se e as molas mantêm o centro.
    match (on(a, "A"), on(b, "B")) {
        (true, false) => EstadoCarretel::Acionado,
        (false, true) => EstadoCarretel::Repouso,
        _ => EstadoCarretel::Centro,
    }
}

/// (Re)constrói o `MotorFluidos` a partir das peças de ar e de óleo da folha.
pub fn rebuild_motor(
    items: &[SchematicItem],
    network: &NetworkGraph,
    previous: &MotorFluidos,
) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    let mut cilindros: Vec<(i32, String)> = Vec::new();

    for (idx, item) in items.iter().enumerate() {
        let Some(classe) = fluidsim_class_of(item) else {
            continue;
        };
        let pin_nodes = network
            .item_pin_nodes
            .get(&idx)
            .cloned()
            .unwrap_or_default();
        if pin_nodes.is_empty() && !matches!(classe.as_str(), "PAL1" | "PAL2") {
            // Sem bornes no grafo: ainda assim registra se houver posição (âncora).
        }
        let mapa = pin_nodes_named(item, &pin_nodes);
        let own_class = qet_hidraulico::classe_propria(&classe) || valvula::e_configuravel(&classe);
        let simulated = global_concept_dictionary()
            .get_by_fluidsim_class(&classe)
            .is_some_and(|c| c.simular || classe == "152841");
        if !own_class && !simulated {
            continue;
        }
        for &no in mapa.values() {
            m.garante_no(no);
        }
        for (a, b) in qet_hidraulico::unioes(&classe) {
            if let (Some(&a), Some(&b)) = (mapa.get(*a), mapa.get(*b)) {
                m.tubos.push((a, b));
            }
        }
        let id = item.id as u32;
        if let Some(part) = oil_part(item, &classe, &mapa, previous) {
            m.oleo.push(part);
            continue;
        }
        match classe.as_str() {
            c if valvula::e_configuravel(c) => {
                if let Some(cfg) = ConfigValvula::de_codigo(c) {
                    let estado = previous_spool(previous, id)
                        .unwrap_or_else(|| cfg.estado_da_posicao(cfg.inicial));
                    let mut portas = Vec::new();
                    for (num, _, _) in cfg.disposicao().1 {
                        let nome = cfg.nome_via(num);
                        let no = match mapa.get(&nome) {
                            Some(&no) => no,
                            None => internal_node(id, &nome),
                        };
                        if cfg.escape(num) {
                            m.dispositivos.push(Dispositivo::Escape { id, no });
                        }
                        portas.push(Porta::nova(nome, no));
                    }
                    m.dispositivos.push(Dispositivo::Direcional {
                        id,
                        valvula: Valvula::nova(estado, cfg.tabela(), Vec::new()),
                        portas,
                        comando: ComandoEletrico::Nenhum,
                    });
                }
            }
            "PPE1" | "PRV" | "PVP1" | "PPE2" => {
                // A unidade de conservação entrega na saída a pressão que regula.
                let outlet = (classe == "PRV").then(|| mapa.get("2")).flatten();
                if let Some(&no) = outlet
                    .or_else(|| mapa.get("1"))
                    .or_else(|| mapa.values().next())
                {
                    m.set_fonte_config(id, item.pneu_pressure_kpa(), item.pneu_flow_lpm_u32());
                    m.dispositivos.push(Dispositivo::Fonte { id, no });
                }
            }
            "PAV1" => {
                if let (Some(&alimentacao), Some(&succao)) = (mapa.get("1"), mapa.get("2")) {
                    m.dispositivos.push(Dispositivo::Ejetor {
                        id,
                        alimentacao,
                        succao,
                        escape: mapa
                            .get("3")
                            .copied()
                            .unwrap_or_else(|| internal_node(id, "3")),
                    });
                }
            }
            "PVS4" => {
                // Os símbolos da biblioteca com este conceito são retenções simples.
                if let (Some(&a), Some(&b)) = (mapa.get("1"), mapa.get("2")) {
                    if drawn_from_library(item) {
                        m.dispositivos.push(Dispositivo::Retencao {
                            id,
                            entrada: a,
                            saida: b,
                        });
                    } else {
                        m.dispositivos.push(Dispositivo::Estrangulamento {
                            id,
                            a,
                            b,
                            abertura: crate::pneu::ar::abertura(&item.value),
                            retorno_livre: true,
                        });
                    }
                }
            }
            "PAR2" => {
                let a = *mapa.get("1").unwrap_or(&0);
                let b = *mapa.get("2").unwrap_or(&0);
                let girando = previous.motor_girando(id).unwrap_or(false);
                m.dispositivos
                    .push(Dispositivo::MotorPneumatico { id, a, b, girando });
            }
            "PVG2" | "PVG3" => {
                let portas = valve_ports(&mut m, id, &mapa, &["1", "2", "3"]);
                let (atraso_ms, acumulado_ms, estado) = previous
                    .dispositivos
                    .iter()
                    .find_map(|d| match d {
                        Dispositivo::Temporizador {
                            id: i,
                            atraso_ms,
                            acumulado_ms,
                            valvula,
                            ..
                        } if *i == id => Some((*atraso_ms, *acumulado_ms, valvula.estado)),
                        _ => None,
                    })
                    .unwrap_or((500, 0, EstadoCarretel::Repouso));
                let sinal = *mapa.get("12").unwrap_or(&0);
                m.dispositivos.push(Dispositivo::Temporizador {
                    id,
                    valvula: valvula_3_2_nc(estado, vec![Acionamento::Piloto]),
                    portas,
                    normalmente_aberto: classe == "PVG3",
                    atraso_ms,
                    acumulado_ms,
                    sinal,
                });
            }
            "PVS2" => {
                // Alimentada, passa de 1 para 2; sem pressão, o ar de 2 sai logo ali.
                if let (Some(&entrada), Some(&no)) = (mapa.get("1"), mapa.get("2")) {
                    m.dispositivos.push(Dispositivo::Escape { id, no });
                    m.dispositivos.push(Dispositivo::Retencao {
                        id,
                        entrada,
                        saida: no,
                    });
                }
            }
            "PAL1" => {
                let camara = mapa
                    .get("1")
                    .copied()
                    .unwrap_or_else(|| internal_node(id, "1"));
                m.garante_no(camara);
                let pistao = previous.pistao(id).unwrap_or_else(|| {
                    if item.symbol_state == Some('1') {
                        EstadoPistao::avancado()
                    } else {
                        EstadoPistao::recolhido()
                    }
                });
                m.dispositivos
                    .push(Dispositivo::CilindroSimples { id, camara, pistao });
                cilindros.push((item.id, tag_upper(item)));
            }
            "PAL2" => {
                let avanco = mapa
                    .get("1")
                    .copied()
                    .unwrap_or_else(|| internal_node(id, "1"));
                let retorno = mapa
                    .get("2")
                    .copied()
                    .unwrap_or_else(|| internal_node(id, "2"));
                m.garante_no(avanco);
                m.garante_no(retorno);
                let pistao = previous.pistao(id).unwrap_or_else(|| {
                    if item.symbol_state == Some('1') {
                        EstadoPistao::avancado()
                    } else {
                        EstadoPistao::recolhido()
                    }
                });
                m.dispositivos.push(Dispositivo::CilindroDuplo {
                    id,
                    avanco,
                    retorno,
                    pistao,
                });
                cilindros.push((item.id, tag_upper(item)));
            }
            "PVS1" => {
                let a = *mapa.get("1").unwrap_or(&0);
                let b = *mapa.get("2").unwrap_or(&0);
                let saida = *mapa.get("3").unwrap_or(&0);
                m.dispositivos
                    .push(Dispositivo::Alternancia { id, a, b, saida });
            }
            "PVS3" => {
                let a = *mapa.get("1").unwrap_or(&0);
                let b = *mapa.get("2").unwrap_or(&0);
                let saida = *mapa.get("3").unwrap_or(&0);
                m.dispositivos
                    .push(Dispositivo::DuasPressoes { id, a, b, saida });
            }
            "PSW1" | "PEW" => {
                let no_ar = *mapa.get("1").unwrap_or(&0);
                m.dispositivos.push(Dispositivo::Pressostato {
                    id,
                    no_ar,
                    contato_fechado: previous.contato_fechado(id).unwrap_or(false),
                });
            }
            "PSG1" => {
                let portas = valve_ports(&mut m, id, &mapa, &["1", "2", "3"]);
                let cilindro = match_cylinder(&cilindros, &tag_upper(item))
                    .or_else(|| cilindros.first().map(|(i, _)| *i as u32))
                    .unwrap_or(0);
                m.dispositivos.push(Dispositivo::FimDeCurso {
                    id,
                    cilindro,
                    ativo_em: CursoCilindro::Avancado,
                    ativo: false,
                    valvula: valvula_3_2_nc(EstadoCarretel::Repouso, vec![Acionamento::Mecanico]),
                    portas,
                });
            }
            c if c.starts_with("PVW") => {
                let is_5_2 = matches!(c, "PVWM8" | "PVWP3" | "PVWP4" | "PVWE3" | "PVWE4")
                    || centro_53(c).is_some();
                let eletrico = matches!(c, "PVWE1" | "PVWE3" | "PVWE4" | "PVWE2");
                let impulso = c == "PVWE3";
                let manual = matches!(c, "PVWM1" | "PVWM3" | "PVWM8");
                let acion = if eletrico {
                    vec![Acionamento::Eletrico]
                } else if manual {
                    vec![Acionamento::Manual]
                } else {
                    vec![Acionamento::Piloto]
                };
                let estado = previous
                    .dispositivos
                    .iter()
                    .find_map(|d| match d {
                        Dispositivo::Direcional { id: i, valvula, .. } if *i == id => {
                            Some(valvula.estado)
                        }
                        _ => None,
                    })
                    .unwrap_or(EstadoCarretel::Repouso);
                let valvula = if let Some(centro) = centro_53(c) {
                    valvula_5_3(estado, centro)
                } else if is_5_2 {
                    valvula_5_2(estado, acion)
                } else {
                    valvula_3_2_nc(estado, acion)
                };
                let nomes: &[&str] = if is_5_2 {
                    &["1", "2", "3", "4", "5"]
                } else {
                    &["1", "2", "3"]
                };
                let portas = valve_ports(&mut m, id, &mapa, nomes);
                if matches!(c, "PVWP1" | "PVWP3" | "PVWP4") {
                    if let Some(&aciona) = mapa.get("14").or_else(|| mapa.get("12")) {
                        m.pilotos.push(Piloto {
                            valvula: id,
                            aciona,
                            retorna: mapa.get("12").copied().filter(|&no| no != aciona),
                        });
                    }
                }
                let comando = if impulso {
                    let (energizado, anterior) = previous
                        .dispositivos
                        .iter()
                        .find_map(|d| match d {
                            Dispositivo::Direcional {
                                id: i,
                                comando:
                                    ComandoEletrico::Impulso {
                                        energizado,
                                        anterior,
                                    },
                                ..
                            } if *i == id => Some((*energizado, *anterior)),
                            _ => None,
                        })
                        .unwrap_or((false, false));
                    ComandoEletrico::Impulso {
                        energizado,
                        anterior,
                    }
                } else if eletrico {
                    ComandoEletrico::Monoestavel { energizado: false }
                } else {
                    ComandoEletrico::Nenhum
                };
                m.dispositivos.push(Dispositivo::Direcional {
                    id,
                    valvula,
                    portas,
                    comando,
                });
            }
            _ => {}
        }
    }

    // Segunda passagem: fins de curso criados antes dos cilindros na 1ª ordem.
    let cyl_ids: Vec<(i32, String)> = items
        .iter()
        .filter_map(|it| {
            let c = fluidsim_class_of(it)?;
            if c == "PAL1" || c == "PAL2" {
                Some((it.id, tag_upper(it)))
            } else {
                None
            }
        })
        .collect();
    for d in &mut m.dispositivos {
        if let Dispositivo::FimDeCurso { id, cilindro, .. } = d {
            if *cilindro == 0 {
                if let Some(item) = items.iter().find(|it| it.id as u32 == *id) {
                    *cilindro = match_cylinder(&cyl_ids, &tag_upper(item))
                        .or_else(|| cyl_ids.first().map(|(i, _)| *i as u32))
                        .unwrap_or(0);
                }
            }
        }
    }

    for &(widx, n1, n2) in &network.wire_nodes {
        if items.get(widx).map(|i| i.tipo == 4005).unwrap_or(false) {
            let (x1, y1) = network.all_points[n1];
            let (x2, y2) = network.all_points[n2];
            let mut on_seg: Vec<usize> = (0..network.num_nodes())
                .filter(|&u| {
                    let (px, py) = network.all_points[u];
                    crate::sim::graph::point_on_segment(px, py, x1, y1, x2, y2)
                })
                .collect();
            on_seg.sort_by_key(|&u| network.all_points[u]);
            for pair in on_seg.windows(2) {
                let u = pair[0] as u32;
                let v = pair[1] as u32;
                if u != v {
                    m.garante_no(u);
                    m.garante_no(v);
                    m.tubos.push((u, v));
                }
            }
        }
    }

    // Os temporizadores leem a pressão do passo anterior.
    let before: Vec<(u32, NoFluido)> = m.nos.keys().map(|&n| (n, previous.no(n))).collect();
    m.nos.extend(before);
    m.retida.clone_from(&previous.retida);

    m
}

fn match_cylinder(cilindros: &[(i32, String)], sensor_tag: &str) -> Option<u32> {
    let st_clean = sensor_tag.trim().trim_start_matches('-').to_uppercase();
    let st = parse_tag(&st_clean)?;

    // 1. Vínculo por grupo numérico (ex: 1S1 ↔ 1A1, 2S1 ↔ 2A1)
    if !st.prefix.is_empty() {
        for (id, ctag) in cilindros {
            let ct_clean = ctag.trim().trim_start_matches('-').to_uppercase();
            if let Some(ct) = parse_tag(&ct_clean) {
                if ct.prefix == st.prefix {
                    return Some(*id as u32);
                }
            }
        }
    }

    // 2. Vínculo por letra do atuador (ex: cilindro A, sensor A0 ou A1)
    for (id, ctag) in cilindros {
        let ct_clean = ctag.trim().trim_start_matches('-').to_uppercase();
        if let Some(ct) = parse_tag(&ct_clean) {
            if ct.letter == st.letter {
                return Some(*id as u32);
            }
        }
    }

    // 3. Vínculo por índice quando prefixos forem vazios (ex: -A1 ↔ -S1, A1 ↔ S1)
    if st.prefix.is_empty() && !st.index.is_empty() {
        for (id, ctag) in cilindros {
            let ct_clean = ctag.trim().trim_start_matches('-').to_uppercase();
            if let Some(ct) = parse_tag(&ct_clean) {
                if ct.prefix.is_empty() && (ct.index == st.index || ct.index.starts_with(st.index))
                {
                    return Some(*id as u32);
                }
            }
        }
    }

    // 4. Se só existe um cilindro na folha, associa diretamente
    if cilindros.len() == 1 {
        return Some(cilindros[0].0 as u32);
    }

    None
}

/// Há um motor elétrico a rodar com esta TAG, nesta folha ou noutra.
fn electric_motor_running(
    tag: &str,
    items: &[SchematicItem],
    sim: &SimState,
    ext: Option<&ExternalSimContext>,
) -> bool {
    let wanted = normalized_tag(tag);
    running_electric_motors(items, sim).any(|t| normalized_tag(&t) == wanted)
        || ext.is_some_and(|e| has_tag(e.running_motors.iter(), tag))
}

/// TAGs dos motores elétricos a rodar na folha.
pub fn running_electric_motors<'a>(
    items: &'a [SchematicItem],
    sim: &'a SimState,
) -> impl Iterator<Item = String> + 'a {
    items
        .iter()
        .filter(|it| (1000..=1012).contains(&it.tipo) && sim.is_active(it.id))
        .map(tag_upper)
        .filter(|t| !t.is_empty())
}

/// Um passo do ar e do óleo após o cascade elétrico.
pub fn step_fluids(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
    coils: &HashSet<String>,
    ext: Option<&ExternalSimContext>,
    dt_ms: u64,
) {
    let prev = std::mem::take(&mut sim.fluids);
    let mut motor = rebuild_motor(items, network, &prev);

    for (idx, item) in items.iter().enumerate() {
        let Some(classe) = fluidsim_class_of(item) else {
            continue;
        };
        let pin_nodes = network
            .item_pin_nodes
            .get(&idx)
            .cloned()
            .unwrap_or_default();
        let mapa = pin_nodes_named(item, &pin_nodes);
        let id = item.id as u32;
        let s = sim.get(item.id);

        if matches!(classe.as_str(), "PVWE1" | "PVWE2" | "PVWE3" | "PVWE4") {
            let [a, b] = item.fluid_links();
            let energizado = a1_a2_energizado(&mapa, potentials)
                || if a.is_empty() {
                    coil_tag_matches(coils, &tag_upper(item))
                        || (!item.value.is_empty()
                            && coil_tag_matches(coils, &item.value.to_uppercase()))
                } else {
                    has_tag(coils.iter(), a)
                };
            if classe == "PVWE3" && !b.is_empty() {
                // Dois solenoides: cada um leva o carretel para o seu lado, e ele fica lá.
                let volta = has_tag(coils.iter(), b);
                for d in &mut motor.dispositivos {
                    if let Dispositivo::Direcional {
                        id: i,
                        valvula,
                        comando,
                        ..
                    } = d
                    {
                        if *i == id {
                            *comando = ComandoEletrico::Nenhum;
                            match (energizado, volta) {
                                (true, false) => valvula.estado = EstadoCarretel::Acionado,
                                (false, true) => valvula.estado = EstadoCarretel::Repouso,
                                _ => {}
                            }
                        }
                    }
                }
            } else {
                motor.set_energizado(id, energizado);
            }
        }

        if centro_53(&classe).is_some() {
            for d in &mut motor.dispositivos {
                match d {
                    Dispositivo::Direcional { id: i, valvula, .. } if *i == id => {
                        valvula.estado = centred_spool(item, coils);
                    }
                    _ => {}
                }
            }
        }

        if matches!(
            classe.as_str(),
            "PVWM1" | "PVWM2" | "PVWM3" | "PVWM6" | "PVWM7" | "PVWM8"
        ) {
            for d in &mut motor.dispositivos {
                if let Dispositivo::Direcional {
                    id: i,
                    valvula,
                    comando: ComandoEletrico::Nenhum,
                    ..
                } = d
                {
                    if *i == id {
                        valvula.estado = if s.manual_latched {
                            EstadoCarretel::Acionado
                        } else {
                            EstadoCarretel::Repouso
                        };
                    }
                }
            }
        }
    }

    // Válvulas configuráveis: cada lado atua por solenoide, piloto, mão ou came, e a posição
    // segue as regras de [`ConfigValvula::alvo`].
    let triggers = if items
        .iter()
        .any(|i| fluidsim_class_of(i).is_some_and(|c| valvula::e_configuravel(&c)))
    {
        collect_triggers(items, sim, ext)
    } else {
        HashSet::new()
    };
    for (idx, item) in items.iter().enumerate() {
        let Some(cfg) = fluidsim_class_of(item).and_then(|c| ConfigValvula::de_codigo(&c)) else {
            continue;
        };
        let pin_nodes = network
            .item_pin_nodes
            .get(&idx)
            .cloned()
            .unwrap_or_default();
        let mapa = pin_nodes_named(item, &pin_nodes);
        let pressure = |nome: &str| {
            mapa.get(nome)
                .is_some_and(|&n| motor.no(n) == NoFluido::Suprimento)
        };
        let latched = sim.is_latched(item.id);
        let tag = tag_upper(item);
        let links = item.fluid_links();
        let solenoids = cfg.solenoides();
        let side_on = |l: LadoId| {
            let lado = match l {
                LadoId::Esquerdo => &cfg.esquerdo,
                LadoId::Direito => &cfg.direito,
            };
            let mut on = false;
            if lado.solenoide() {
                let k = solenoids.iter().position(|&s| s == l).unwrap_or(0);
                let link = links.get(k).copied().unwrap_or("");
                on |= if !link.is_empty() {
                    has_tag(coils.iter(), link)
                } else if solenoids.len() == 1 {
                    coil_tag_matches(coils, &tag)
                } else {
                    let side = if l == LadoId::Esquerdo { "A" } else { "B" };
                    tag.contains('V')
                        && has_tag(
                            coils.iter(),
                            &format!("{}{side}", tag.replacen('V', "Y", 1)),
                        )
                };
            }
            if lado.piloto() {
                on |= pressure(&cfg.via_piloto(l));
            }
            if lado.manual.is_some() {
                // O comando manual da folha atua o lado esquerdo, se lá houver um.
                let this_side = l == LadoId::Esquerdo || cfg.esquerdo.manual.is_none();
                on |= latched && this_side;
            }
            if lado.mecanico.is_some() {
                on |= triggers.contains(&tag);
            }
            // Servopilotada: sem pressão de alimentação o comando não chega ao carretel.
            if on && lado.pilotada {
                let supply = if lado.pilotada_externa {
                    cfg.via_alimentacao(l).to_string()
                } else {
                    cfg.nome_via(1)
                };
                on = pressure(&supply);
            }
            on
        };
        let (left, right) = (side_on(LadoId::Esquerdo), side_on(LadoId::Direito));
        let id = item.id as u32;
        let set = |valvula: &mut Valvula| {
            let now = cfg.posicao_do_estado(valvula.estado);
            valvula.estado = cfg.estado_da_posicao(cfg.alvo(now, left, right));
        };
        for d in &mut motor.dispositivos {
            if let Dispositivo::Direcional { id: i, valvula, .. } = d {
                if *i == id {
                    set(valvula);
                }
            }
        }
        for p in &mut motor.oleo {
            if let PecaOleo::Direcional { id: i, valvula, .. } = p {
                if *i == id {
                    set(valvula);
                }
            }
        }
    }

    for item in items {
        let id = item.id as u32;
        let Some(part) = motor.oleo.iter_mut().find(|p| p.id() == id) else {
            continue;
        };
        match part {
            PecaOleo::Direcional { valvula, .. } => {
                if let Some(classe) =
                    fluidsim_class_of(item).filter(|c| !valvula::e_configuravel(c))
                {
                    valvula.estado = oil_spool(item, &classe, sim.is_latched(item.id), coils);
                }
            }
            PecaOleo::Bomba { ligada, .. } => {
                let [electric_motor, _] = item.fluid_links();
                *ligada = electric_motor.is_empty()
                    || electric_motor_running(electric_motor, items, sim, ext);
            }
            _ => {}
        }
    }

    // Nas passagens extra entre folhas (`dt_ms == 0`) nada se move.
    let dt_s = (dt_ms as f32 / 1000.0).min(0.25);
    motor.passo_dt(dt_s);

    // Espelha curso / pressostato / fim de curso / manômetro em ItemSimState.
    for (idx, item) in items.iter().enumerate() {
        let Some(classe) = fluidsim_class_of(item) else {
            continue;
        };
        let id = item.id as u32;
        let s = sim.get_mut(item.id);
        match classe.as_str() {
            c if valvula::e_configuravel(c) => {
                if let Some(cfg) = ConfigValvula::de_codigo(c) {
                    let estado = motor
                        .dispositivos
                        .iter()
                        .find_map(|d| match d {
                            Dispositivo::Direcional { id: i, valvula, .. } if *i == id => {
                                Some(valvula.estado)
                            }
                            _ => None,
                        })
                        .or_else(|| match motor.peca_oleo(id) {
                            Some(PecaOleo::Direcional { valvula, .. }) => Some(valvula.estado),
                            _ => None,
                        });
                    if let Some(estado) = estado {
                        mirror_configurable(s, &cfg, cfg.posicao_do_estado(estado), dt_ms);
                    }
                }
            }
            c if is_cylinder_class(c) => {
                let pos = motor.pistao(id).map(|p| p.pos()).unwrap_or(0.0);
                s.active = pos >= 0.5;
                // Reusa timer_elapsed_ms como pos_pm (0..=1000) para o canvas interpolar a haste.
                s.timer_elapsed_ms = motor.pistao(id).map(|p| u64::from(p.pos_pm)).unwrap_or(0);
            }
            crate::pneu::valvulas_ar::VENTOSA => {
                // Agarra a peça quando a via 1 está em vácuo.
                let pin_nodes = network
                    .item_pin_nodes
                    .get(&idx)
                    .cloned()
                    .unwrap_or_default();
                let mapa = pin_nodes_named(item, &pin_nodes);
                let vacuo = mapa.get("1").is_some_and(|no| motor.nos_vacuo.contains(no));
                s.active = vacuo;
                s.vacuum_active = vacuo;
                s.timer_elapsed_ms = if vacuo { 1000 } else { 0 };
            }
            c if crate::pneu::valvulas_ar::tem_esfera(c) => {
                // A esfera vai para o lado da via com menos pressão: com mais pressão na 2 do que
                // na 1, fica do lado da 1 (posição 1000).
                let pin_nodes = network
                    .item_pin_nodes
                    .get(&idx)
                    .cloned()
                    .unwrap_or_default();
                let mapa = pin_nodes_named(item, &pin_nodes);
                let p = |via: &str| mapa.get(via).map_or(0, |&no| motor.pressao_kpa(no));
                s.timer_elapsed_ms = if p("2") > p("1") { 1000 } else { 0 };
            }
            "152841" | hidraulica::MANOMETRO => {
                let pin_nodes = network
                    .item_pin_nodes
                    .get(&idx)
                    .cloned()
                    .unwrap_or_default();
                let mapa = pin_nodes_named(item, &pin_nodes);
                let no = mapa
                    .get("1")
                    .copied()
                    .or_else(|| mapa.values().next().copied())
                    .unwrap_or(0);
                let p_kpa = motor.pressao_kpa(no);
                s.active = p_kpa > 0;
                // Reusa timer_elapsed_ms como pressão em kPa (ex.: 600 = 0.60 MPa, 0 = 0.00 MPa).
                s.timer_elapsed_ms = u64::from(p_kpa);
            }
            "PSW1" | "PEW" => {
                // Com uma pressão de ajuste no valor ("3 bar"), só fecha a partir dela; sem
                // ajuste, fecha com qualquer pressão. O vácuo nunca o fecha.
                let fechado = motor.contato_fechado(id).unwrap_or(false);
                s.active = match hidraulica::pressao_kpa(&item.value).filter(|&k| k > 0) {
                    Some(ajuste) => {
                        let pin_nodes = network
                            .item_pin_nodes
                            .get(&idx)
                            .cloned()
                            .unwrap_or_default();
                        let mapa = pin_nodes_named(item, &pin_nodes);
                        let p = mapa.get("1").map_or(0, |&no| motor.pressao_kpa(no));
                        fechado && p >= ajuste
                    }
                    None => fechado,
                };
            }
            "PAV1" => {
                // Gerador de vácuo: a via 2 em vácuo, para os vacuostatos que o vigiam.
                let pin_nodes = network
                    .item_pin_nodes
                    .get(&idx)
                    .cloned()
                    .unwrap_or_default();
                let mapa = pin_nodes_named(item, &pin_nodes);
                s.vacuum_active = mapa.get("2").is_some_and(|no| motor.nos_vacuo.contains(no));
            }
            c if hidraulica::peca_da_classe(c).is_some() || qet_hidraulico::classe_propria(c) => {
                mirror_oil_part(s, motor.peca_oleo(id), dt_ms);
            }
            "PSG1" => {
                s.active = motor.fim_de_curso_ativo(id).unwrap_or(false);
            }
            c if c.starts_with("PVW") => {
                let spool = motor.dispositivos.iter().find_map(|d| match d {
                    Dispositivo::Direcional { id: i, valvula, .. } if *i == id => Some(valvula),
                    _ => None,
                });
                if let Some(valvula) = spool {
                    mirror_spool(s, valvula, dt_ms);
                }
            }
            "PVG2" | "PVG3" => {
                s.active = motor.dispositivos.iter().any(|d| {
                    matches!(
                        d,
                        Dispositivo::Temporizador { id: i, valvula, .. }
                            if *i == id && valvula.estado == EstadoCarretel::Acionado
                    )
                });
            }
            "PAR2" => {
                s.active = motor.motor_girando(id).unwrap_or(false);
            }
            _ => {}
        }
    }

    // Coloração de tubos: NoFluido do nó de cada extremidade do fio.
    sim.fluid_by_wire.clear();
    sim.oil_wires.clear();
    sim.mixed_fluid_wires.clear();
    sim.fluid_kpa_by_wire.clear();
    sim.vacuum_wires.clear();
    for (widx, n1, n2) in &network.wire_nodes {
        let item = &items[*widx];
        let (n1, n2) = (*n1 as u32, *n2 as u32);
        let a = motor.no(n1);
        let b = motor.no(n2);
        let ar = match (a, b) {
            (NoFluido::Suprimento, _) | (_, NoFluido::Suprimento) => NoFluido::Suprimento,
            (NoFluido::Escape, _) | (_, NoFluido::Escape) => NoFluido::Escape,
            _ => NoFluido::SemPressao,
        };
        sim.fluid_by_wire.insert(item.id, ar);
        let kpa = motor.pressao_kpa(n1).max(motor.pressao_kpa(n2));
        if kpa > 0 {
            sim.fluid_kpa_by_wire.insert(item.id, kpa);
        }
        if ar != NoFluido::Suprimento
            && (motor.nos_vacuo.contains(&n1) || motor.nos_vacuo.contains(&n2))
        {
            sim.vacuum_wires.insert(item.id);
        }
        if item.is_tube() {
            let oil_parts = motor.nos_oleo.contains(&n1);
            let mixed = motor.nos_misturados.contains(&n1);
            // Um tubo de óleo ligado a peças de ar, ou um de ar ligado a peças de óleo, também
            // é engano.
            let air_parts = motor.nos_ar.contains(&n1);
            if mixed || (item.is_oil_tube() && air_parts) || (!item.is_oil_tube() && oil_parts) {
                sim.mixed_fluid_wires.insert(item.id);
            } else if oil_parts || item.is_oil_tube() {
                sim.oil_wires.insert(item.id);
            }
        }
    }

    sim.fluids = motor;
}

/// Leitura em tempo real de uma peça de fluidos, para o painel de propriedades.
pub fn live_reading(item: &SchematicItem, sim: &SimState) -> Option<String> {
    live_reading_in(Default::default(), item, sim)
}

pub fn live_reading_in(
    lang: crate::i18n::AppLanguage,
    item: &SchematicItem,
    sim: &SimState,
) -> Option<String> {
    let id = item.id as u32;
    if let Some(p) = sim.fluids.pistao(id) {
        return Some(lang.format("Curso: {}%", &[&format_args!("{:.0}", p.pos() * 100.0)]));
    }
    if let Some(girando) = sim.fluids.motor_girando(id) {
        return Some(lang.tr(if girando { "girando" } else { "parado" }).into());
    }
    match sim.fluids.peca_oleo(id)? {
        PecaOleo::Bomba {
            sobrepressao: true, ..
        } => Some(
            lang.tr("Sem saída para o óleo: falta uma limitadora de pressão")
                .into(),
        ),
        PecaOleo::Bomba { ligada: false, .. } => Some(lang.tr("Motor elétrico parado").into()),
        PecaOleo::Bomba { pressao, .. } => Some(lang.format(
            "Pressão: {} bar",
            &[&format_args!(
                "{:.0}",
                f64::from(sim.fluids.pressao_kpa(*pressao)) / 100.0
            )],
        )),
        PecaOleo::Limitadora { aberta, .. } => Some(
            if *aberta {
                lang.tr("Descarregando")
            } else {
                lang.tr("Fechada")
            }
            .into(),
        ),
        PecaOleo::Acumulador {
            no,
            volume_cm3,
            oleo_mm3,
            ..
        } => Some(lang.format(
            "{} bar, {}% de óleo",
            &[
                &format_args!("{:.0}", f64::from(sim.fluids.pressao_kpa(*no)) / 100.0),
                &format_args!("{:.0}", enchimento(*volume_cm3, *oleo_mm3) * 100.0),
            ],
        )),
        PecaOleo::Direcional { valvula, .. } if !valvula.tem_centro() => Some(
            if valvula.estado == EstadoCarretel::Acionado {
                lang.tr("Acionada")
            } else {
                lang.tr("Em repouso")
            }
            .into(),
        ),
        PecaOleo::Motor { rpm, sentido, .. } => {
            let giro = match sentido {
                1 => lang.tr("Sentido horário"),
                -1 => lang.tr("Sentido anti-horário"),
                _ => lang.tr("parado"),
            };
            Some(format!("{rpm} rpm · {giro}"))
        }
        PecaOleo::Pressostato { fechado, no, .. } => Some(lang.format(
            "{} bar, contato {}",
            &[
                &format_args!("{:.0}", f64::from(sim.fluids.pressao_kpa(*no)) / 100.0),
                &if *fechado {
                    lang.tr("fechado")
                } else {
                    lang.tr("aberto")
                },
            ],
        )),
        _ => None,
    }
}

/// Posição desenhada de uma válvula configurável: desliza até à casa `pos`.
///
/// `timer_elapsed_ms` guarda a permilagem desenhada (ver `valvula::svg_da_chave`) e
/// `valve_spool` a posição mais um; a zero, a válvula ainda não foi desenhada e salta logo para lá.
fn mirror_configurable(
    s: &mut crate::model::ItemSimState,
    cfg: &ConfigValvula,
    pos: usize,
    dt_ms: u64,
) {
    let target = valvula::permil_da_posicao(cfg, pos) as i64;
    let now = s.timer_elapsed_ms.min(1000) as i64;
    let step = (dt_ms * 1000 / SPOOL_TRAVEL_MS) as i64 / (cfg.casas.len() as i64 - 1).max(1);
    s.timer_elapsed_ms = if s.valve_spool == 0 {
        target as u64
    } else if now < target {
        (now + step).min(target) as u64
    } else {
        (now - step).max(target) as u64
    };
    s.valve_spool = pos as i8 + 1;
    s.active = pos != cfg.inicial;
}

/// Tempo que o carretel desenhado leva de um extremo ao outro.
const SPOOL_TRAVEL_MS: u64 = 160;

/// Espelha a posição de uma válvula e faz deslizar o desenho até lá.
fn mirror_spool(s: &mut crate::model::ItemSimState, valvula: &Valvula, dt_ms: u64) {
    let three_positions = valvula.tem_centro();
    s.valve_spool = match valvula.estado {
        EstadoCarretel::Acionado => 1,
        EstadoCarretel::Repouso if three_positions => -1,
        _ => 0,
    };
    s.active = s.valve_spool != 0;
    let step = (dt_ms * 1000 / SPOOL_TRAVEL_MS) as i64;
    let ease = |now: i64, target: i64, step: i64| {
        if now < target {
            (now + step).min(target)
        } else {
            (now - step).max(target)
        }
    };
    let now = s.timer_elapsed_ms.min(1000) as i64;
    s.timer_elapsed_ms = if three_positions {
        // `0..=500` é o lado `a` e `501..=1000` o `b` (ver `svg_hidraulico`): passa-se sempre
        // pelo centro.
        let now = if now <= 500 { now } else { 500 - now };
        let next = ease(now, i64::from(s.valve_spool) * 500, step / 2);
        if next >= 0 {
            next as u64
        } else {
            (500 - next) as u64
        }
    } else {
        ease(now, i64::from(s.valve_spool) * 1000, step) as u64
    };
}

/// Espelha uma peça de óleo no estado visível do item.
fn mirror_oil_part(s: &mut crate::model::ItemSimState, part: Option<&PecaOleo>, dt_ms: u64) {
    match part {
        Some(PecaOleo::Direcional { valvula, .. }) => mirror_spool(s, valvula, dt_ms),
        Some(PecaOleo::Limitadora { aberta, .. }) => {
            s.active = *aberta;
            s.timer_elapsed_ms = u64::from(*aberta) * 1000;
        }
        Some(PecaOleo::Bomba {
            ligada,
            sobrepressao,
            ..
        }) => {
            s.active = *ligada;
            s.fault = *sobrepressao;
        }
        Some(PecaOleo::Motor { sentido, .. }) => {
            s.active = *sentido != 0;
            s.motor_dir = *sentido;
        }
        Some(PecaOleo::Acumulador {
            volume_cm3,
            oleo_mm3,
            ..
        }) => {
            s.active = *oleo_mm3 > 0;
            s.timer_elapsed_ms = (enchimento(*volume_cm3, *oleo_mm3) * 1000.0) as u64;
        }
        Some(PecaOleo::Pressostato { fechado, .. }) => {
            s.active = *fechado;
            s.timer_elapsed_ms = u64::from(*fechado) * 1000;
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pneu::contrato::NoFluido;

    #[test]
    fn motor_manual_avanca_cilindro() {
        // Circuito mínimo montado direto no MotorFluidos (paridade com P6).
        let mut m = MotorFluidos::novo();
        for n in [10u32, 20, 30, 40, 50] {
            m.garante_no(n);
        }
        m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 10 });
        m.dispositivos.push(Dispositivo::Escape { id: 2, no: 30 });
        m.dispositivos.push(Dispositivo::Escape { id: 3, no: 50 });
        m.dispositivos.push(Dispositivo::Direcional {
            id: 4,
            valvula: valvula_5_2(EstadoCarretel::Repouso, vec![Acionamento::Manual]),
            portas: vec![
                Porta::nova("1", 10),
                Porta::nova("2", 20),
                Porta::nova("3", 30),
                Porta::nova("4", 40),
                Porta::nova("5", 50),
            ],
            comando: ComandoEletrico::Nenhum,
        });
        m.dispositivos.push(Dispositivo::CilindroDuplo {
            id: 5,
            avanco: 40,
            retorno: 20,
            pistao: EstadoPistao::recolhido(),
        });
        m.passo();
        assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
        if let Dispositivo::Direcional { valvula, .. } = &mut m.dispositivos[3] {
            valvula.estado = EstadoCarretel::Acionado;
        }
        m.passo();
        assert_eq!(m.no(40), NoFluido::Suprimento);
        assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    }

    #[test]
    fn test_parse_tag_and_coil_tag_matches_anti_crosstalk() {
        let mut coils = HashSet::new();
        coils.insert("1Y1".to_string());
        coils.insert("2Y1".to_string());

        // 1V1 deve casar apenas com 1Y1, NUNCA com 2Y1
        assert!(coil_tag_matches(&coils, "1V1"));
        assert!(coil_tag_matches(&coils, "1V"));
        assert!(coil_tag_matches(&coils, "2V1"));

        let mut coils_only_2 = HashSet::new();
        coils_only_2.insert("2Y1".to_string());
        // Com apenas 2Y1 energizado, 1V1 NÃO pode casar (sem cross-talk)
        assert!(!coil_tag_matches(&coils_only_2, "1V1"));
        assert!(!coil_tag_matches(&coils_only_2, "1V"));
        assert!(coil_tag_matches(&coils_only_2, "2V1"));

        // Notação DIN com traço (-V1 ↔ -Y1)
        let mut coils_traco = HashSet::new();
        coils_traco.insert("-Y1".to_string());
        assert!(coil_tag_matches(&coils_traco, "-V1"));
        assert!(coil_tag_matches(&coils_traco, "V1"));
        assert!(!coil_tag_matches(&coils_traco, "-V2"));
    }

    #[test]
    fn test_match_cylinder_anti_crosstalk() {
        let cilindros = vec![(101, "1A1".to_string()), (202, "2A1".to_string())];
        // Sensor do grupo 1 deve casar com cilindro 101, e grupo 2 com 202
        assert_eq!(match_cylinder(&cilindros, "1S1"), Some(101));
        assert_eq!(match_cylinder(&cilindros, "1S2"), Some(101));
        assert_eq!(match_cylinder(&cilindros, "2S1"), Some(202));
        assert_eq!(match_cylinder(&cilindros, "2S2"), Some(202));

        // Cilindros nomeados A e B
        let cilindros_ab = vec![(1, "A".to_string()), (2, "B".to_string())];
        assert_eq!(match_cylinder(&cilindros_ab, "A0"), Some(1));
        assert_eq!(match_cylinder(&cilindros_ab, "A1"), Some(1));
        assert_eq!(match_cylinder(&cilindros_ab, "B0"), Some(2));
        assert_eq!(match_cylinder(&cilindros_ab, "B1"), Some(2));
    }
}
