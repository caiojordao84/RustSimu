//! Cada peça do `.ct` passa a ser uma das nossas, encaixada nas portas do ficheiro.

use ct_parser::adaptador::TextoEsquema;
use ct_parser::dicionario::por_classe;
use ct_parser::esquema::{ItemEsquema, Porta};
use ct_parser::{Objeto, Pagina};

use super::valvulas;
use super::{ajustes, cilindros};
use crate::model::{SchematicItem, SUB_GRID_UNITS};
use crate::sim::graph::item_pin_points;
use crate::symbols::dictionary::{global_concept_dictionary, CanonicalConcept};
use crate::symbols::params;
use crate::symbols::pneu::px_adaptador_para_world;
use crate::symbols::pneu::valvula::ConfigValvula;
use crate::symbols::pneu::{blocos, bloqueio, cilindro, proporcionais, sensores, tratamento};

type Point = (i32, i32);

/// Tipo dos tubos de ar.
pub(super) const TUBO_DE_AR: i32 = 4005;
/// Tipo dos fios de comando.
pub(super) const FIO_DE_COMANDO: i32 = 4003;

/// Uma peça já na folha.
pub(super) struct Colocada {
    pub item: SchematicItem,
    pub bornes: Vec<BorneLigado>,
}

/// Uma porta com tubo ou fio, e o nosso borne que lhe corresponde.
pub(super) struct BorneLigado {
    /// A `Connection` do ficheiro e a rede dela.
    pub conn: u32,
    pub no: u32,
    /// Onde o ficheiro a tem.
    pub porta: Point,
    /// Onde ficou o borne.
    pub borne: Point,
}

/// Traduz uma peça do ficheiro e pousa-a na folha.
pub(super) fn coloca(peca: &ItemEsquema, pagina: &Pagina, textos: &[TextoEsquema]) -> Colocada {
    let obj = &pagina.objetos[&peca.id];
    let config = valvulas::configuracao(obj);
    let codigo = config.as_ref().map(ConfigValvula::codigo);
    let classe = match tratamento::da_classe_do_ct(peca.classe) {
        [uma_via, duas_vias] => {
            let passa = peca.portas.iter().any(|p| p.numero == 2 && p.ligada);
            if passa {
                duas_vias
            } else {
                uma_via
            }
        }
        _ => cilindros::classe(obj, peca.classe)
            .or_else(|| nossa(peca.classe))
            .unwrap_or(peca.classe),
    };
    let dicionario = global_concept_dictionary();
    let nosso_tipo = match (tipos_da_classe(classe), peca.portas.len()) {
        // O gerador com a referência desenhada tem as duas portas.
        (&[_, com_referencia], 2) => Some(com_referencia),
        (tipos, _) => tipos.first().copied(),
    };
    let conceito = (codigo.is_none())
        .then(|| match nosso_tipo {
            Some(tipo) => dicionario.get_by_cade_tipo(tipo),
            None => dicionario.get_by_fluidsim_class(classe),
        })
        .flatten();
    let tipo = nosso_tipo
        .or_else(|| conceito.and_then(|c| c.cade_tipo))
        .unwrap_or(20000);

    let mut item = SchematicItem::new_wire(peca.id as i32, tipo, 0, 0, 0, 0);
    if tipo == 20000 {
        let classe = codigo.unwrap_or_else(|| classe.to_string());
        item.qet_type = Some(classe.clone());
        item.symbol_id = Some(classe);
    }
    item.pin_visibility = [1; 9];
    item.symbol_state = Some(if peca.inicial_acionado { '1' } else { '0' });
    item.concept_id = conceito.map(|c| c.concept_id.clone());
    // As casas 7 e 8 dos pinos guardam os vínculos das peças de ar.
    for (casa, nome) in (item.pins.iter_mut()).zip(nomes_dos_bornes(conceito, config.as_ref())) {
        *casa = nome;
    }

    let bornes = encaixa(&mut item, peca, obj, config.as_ref());
    identifica(&mut item, peca, obj, textos);
    ajustes::do_ar(&mut item, obj);
    match (&config, peca.classe) {
        (Some(config), _) => {
            vincula_valvula(&mut item, peca, pagina, config, textos);
        }
        (None, c) if cilindro::e_cilindro(c) => {
            cilindros::ajustes(&mut item, obj, c);
        }
        (None, "Generator") => ajustes::gerador(&mut item, obj),
        (None, "PressSenseProp" | "DispEncProp") => ajustes::sensor(&mut item, obj),
        (None, "Comparator" | "LoopController" | "LoopControllerPID") => {
            ajustes::controlador(&mut item, obj)
        }
        // O solenoide é uma peça à parte, com a etiqueta que está na porta elétrica da válvula.
        (None, "PropValve") => {
            let [solenoide, _] = rotulos(peca, pagina, "UPEConnection");
            item.set_fluid_links(solenoide, "");
            ajustes::proporcional(&mut item, obj);
        }
        (None, "PPE1") => ajustes::fonte(&mut item, obj),
        (None, "PRV" | "PVP1" | "PPE2") => ajustes::reguladora(&mut item, obj),
        (None, bloqueio::PRESSOSTATO | blocos::DE_SEQUENCIA | blocos::COMUTADA_POR_VACUO) => {
            ajustes::pressostato(&mut item, obj)
        }
        (None, "E_K007" | "E_K008") => ajustes::rele_temporizado(&mut item, obj),
        (None, "E_P010") => ajustes::contador(&mut item, obj),
        // Uma válvula que o ficheiro não descreve toda fica pelo solenoide que lhe chega.
        _ if tipo == 20000 && !params::is_in_value(&item) => {
            item.value = rotulos(peca, pagina, "UEConnection").concat();
        }
        _ => {}
    }
    Colocada { item, bornes }
}

/// A nossa peça elétrica em que entra uma classe que tem, no dicionário, um conceito só dela.
/// O gerador são duas: com uma só porta, a saída, a referência é o 0 V.
pub fn tipos_da_classe(classe: &str) -> &'static [i32] {
    match classe {
        "pol1" => &[3033],
        "pol2" => &[3034],
        "Generator" => &[3036, 3035],
        "VMeter" => &[1119],
        "DispEncProp" => &[1124],
        "ESenseProp" => &[1125],
        "Comparator" => &[1153],
        "VSolProp" => &[1158],
        "LoopControllerPID" => &[1154],
        "LoopController" => &[1155],
        _ => &[],
    }
}

/// A nossa peça em que entra uma classe com outro nome ou com as portas por outra ordem.
fn nossa(classe: &str) -> Option<&'static str> {
    bloqueio::da_classe_do_ct(classe)
        .or_else(|| blocos::da_classe_do_ct(classe))
        .or_else(|| sensores::da_classe_do_ct(classe))
        .or_else(|| proporcionais::da_classe_do_ct(classe))
}

fn nomes_dos_bornes(
    conceito: Option<&CanonicalConcept>,
    config: Option<&ConfigValvula>,
) -> Vec<String> {
    match (config, conceito) {
        (Some(config), _) => config.bornes().into_iter().take(7).collect(),
        (None, Some(conceito)) => conceito.canonical_pins.iter().take(9).cloned().collect(),
        (None, None) => Vec::new(),
    }
}

/// Roda a peça e põe-na onde os bornes dela ficam mais perto das portas do ficheiro.
fn encaixa(
    item: &mut SchematicItem,
    peca: &ItemEsquema,
    obj: &Objeto,
    config: Option<&ConfigValvula>,
) -> Vec<BorneLigado> {
    // De uma válvula o encaixe é pelas vias; a pilotagem do FluidSIM está noutra distância.
    let vias: Vec<String> = (item.symbol_id_or_slug())
        .filter(|_| valvulas::vias_do_tipo(&obj.tipo).is_some())
        .and_then(|classe| crate::symbols::pneu::svg_v1_classe(classe, false))
        .map_or(Vec::new(), |(_, t)| t.into_iter().map(|t| t.nome).collect());
    // Uma peça que entra por outra nossa traz as portas por outra ordem.
    let trocadas = nossa(peca.classe).and_then(|classe| {
        let (_, bornes) = crate::symbols::pneu::svg_v1_classe(classe, false)?;
        Some((por_classe(peca.classe)?.bornes, bornes))
    });
    let borne_da = |p: &Porta| match vias.is_empty() {
        true => {
            let n = (p.numero as usize).checked_sub(1)?;
            match &trocadas {
                Some((nomes, bornes)) => {
                    let nome = nomes.get(n)?;
                    bornes.iter().position(|b| b.nome == *nome)
                }
                None => Some(n),
            }
        }
        false => {
            let via = valvulas::via_da_porta(&obj.tipo, config, p.numero)?;
            vias.iter().position(|v| *v == via)
        }
    };
    let principal = |k: usize| vias.get(k).is_none_or(|v| v.len() == 1);
    let bornes_com = |item: &SchematicItem| -> Vec<(Porta, Point, bool)> {
        let pontos = item_pin_points(item);
        (peca.portas.iter())
            .filter_map(|p| {
                let k = borne_da(p)?;
                Some((*p, *pontos.get(k)?, principal(k)))
            })
            .collect()
    };

    let porta = |p: &Porta| (px_adaptador_para_world(p.x), px_adaptador_para_world(p.y));
    let de_origem = match item.tipo {
        // Com uma só porta não há por onde escolher: a saída fica do lado do fio, e a referência,
        // que o ficheiro não tem, do outro.
        3036 => [4, 6, 5, 7, 0, 2, 1, 3][peca.orientacao as usize & 7],
        _ => peca.orientacao,
    };
    let mut melhor = (i64::MIN, de_origem);
    let mut orientacao = de_origem;
    for _ in 0..4 {
        item.orientation = orientacao;
        let pares: Vec<(Point, Point)> = (bornes_com(item).iter())
            .filter(|b| b.2)
            .map(|(p, borne, _)| (porta(p), *borne))
            .collect();
        let acerto = paralelismo(&pares);
        if acerto > melhor.0 {
            melhor = (acerto, orientacao);
        }
        // A mesma peça, espelhada ou não, com mais um quarto de volta.
        orientacao = [1, 2, 3, 0, 6, 7, 5, 4][orientacao as usize & 7];
    }
    item.orientation = melhor.1;

    let bornes = bornes_com(item);
    let ligadas = bornes.iter().any(|b| b.0.ligada && b.2);
    let desvios: Vec<Point> = (bornes.iter())
        .filter(|b| b.2 && (b.0.ligada || !ligadas))
        .map(|(p, borne, _)| {
            let p = porta(p);
            (p.0 - borne.0, p.1 - borne.1)
        })
        .collect();
    let passo = SUB_GRID_UNITS;
    let media = |eixo: fn(&Point) -> i32| {
        let soma: i32 = desvios.iter().map(eixo).sum();
        (soma as f32 / desvios.len() as f32 / passo).round() as i32 * passo as i32
    };
    (item.x1, item.y1) = match desvios.is_empty() {
        true => (
            px_adaptador_para_world(peca.x),
            px_adaptador_para_world(peca.y),
        ),
        false => (media(|d| d.0), media(|d| d.1)),
    };
    (item.x2, item.y2) = (item.x1, item.y1);

    (bornes_com(item).into_iter())
        .filter(|(p, ..)| p.ligada)
        .map(|(p, borne, _)| BorneLigado {
            conn: p.conn,
            no: p.no,
            porta: porta(&p),
            borne,
        })
        .collect()
}

/// Quanto os bornes apontam para o mesmo lado que as portas, sem contar com o tamanho.
fn paralelismo(pares: &[(Point, Point)]) -> i64 {
    let n = pares.len() as i64;
    let soma = |f: fn(&(Point, Point)) -> i32| pares.iter().map(|p| i64::from(f(p))).sum::<i64>();
    let produtos = soma(|(p, b)| p.0 * b.0 + p.1 * b.1);
    let x = soma(|(p, _)| p.0) * soma(|(_, b)| b.0);
    let y = soma(|(p, _)| p.1) * soma(|(_, b)| b.1);
    n * produtos - x - y
}

/// A TAG da peça: a do ficheiro ou, nas de ar, a escrita ao lado.
fn identifica(item: &mut SchematicItem, peca: &ItemEsquema, obj: &Objeto, textos: &[TextoEsquema]) {
    let com_etiqueta = ["label", "ID", "identification"]
        .iter()
        .any(|n| obj.prop(n).is_some_and(|v| !v.trim().is_empty()));
    item.tag = peca.tag.clone();
    item.show_tag = i32::from(com_etiqueta && !item.tag.is_empty());
    if let Some(polo) = match item.tipo {
        3034 => Some("+24V"),
        3033 => Some("0V"),
        _ => None,
    } {
        if !com_etiqueta {
            item.tag = polo.to_string();
            item.show_tag = 1;
        }
        item.pin_visibility = [0; 9];
    }
    if item.tipo != 20000 || com_etiqueta {
        return;
    }
    let distancia = |t: &&TextoEsquema| {
        let dx = f64::from(px_adaptador_para_world(t.x) - item.x1);
        let dy = f64::from(px_adaptador_para_world(t.y) - item.y1);
        dx.hypot(dy)
    };
    let perto = (textos.iter())
        .filter(|t| !t.conteudo.trim().is_empty() && distancia(t) < 45.0)
        .min_by(|a, b| distancia(a).total_cmp(&distancia(b)));
    if let Some(texto) = perto {
        // O texto do ficheiro já a mostra, no sítio certo.
        item.tag = texto.conteudo.trim().to_string();
        item.show_tag = 0;
    }
}

/// Os rótulos das portas de um tipo (solenoides, contactos mecânicos), da esquerda para a direita.
fn rotulos<'a>(peca: &ItemEsquema, pagina: &'a Pagina, tipo: &str) -> [&'a str; 2] {
    let mut portas = (peca.portas.iter())
        .filter_map(|p| pagina.objetos.get(&p.conn))
        .filter(|c| c.tipo == tipo)
        .map(|c| c.prop("label").unwrap_or_default().trim());
    [(); 2].map(|()| portas.next().unwrap_or_default())
}

/// Liga a válvula às bobinas dos seus solenoides e ao cilindro que lhe toca.
fn vincula_valvula(
    item: &mut SchematicItem,
    peca: &ItemEsquema,
    pagina: &Pagina,
    config: &ConfigValvula,
    textos: &[TextoEsquema],
) {
    use crate::symbols::pneu::valvula::LadoId;
    let bobinas = rotulos(peca, pagina, "UEConnection");
    let mut vinculos =
        (config.solenoides().into_iter()).map(|l| bobinas[usize::from(l == LadoId::Direito)]);
    let (a, b) = (vinculos.next(), vinculos.next());
    item.set_fluid_links(a.unwrap_or_default(), b.unwrap_or_default());

    let contactos = rotulos(peca, pagina, "UMConnection");
    let toque = [&config.esquerdo, &config.direito]
        .iter()
        .zip(contactos)
        .find_map(|(lado, rotulo)| lado.mecanico.filter(|_| !rotulo.is_empty()).map(|_| rotulo));
    if let Some(rotulo) = toque {
        // O cilindro conhece a válvula por este nome, e é assim que o FluidSIM a mostra.
        item.tag = rotulo.to_string();
        item.show_tag = i32::from(!textos.iter().any(|t| t.conteudo.trim() == rotulo));
    }
}
