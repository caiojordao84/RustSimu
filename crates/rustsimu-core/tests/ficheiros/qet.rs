//! O `.qet` do QElectroTech: abrir projetos dele e gravar por cima sem estragar nada.

use std::collections::{BTreeSet, VecDeque};

use crate::comum::Pasta;
use rustsimu_core::files::qet::QetProject;
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::sim::graph::{build_network_graph, item_pin_points};

/// Projeto do QElectroTech com um botão NA (bornes 13/14) e uma bobina (bornes sem nome),
/// com o 14 do botão ligado ao primeiro borne da bobina.
const QET_EXTERNO: &str = r#"<project title="Externo" version="0.100">
<collection>
 <category name="import">
  <category name="electric">
   <category name="10_allpole">
    <category name="380_signaling_operating">
     <category name="20_push_buttons">
      <element name="push-button.elmt">
       <definition type="element" width="20" height="40" hotspot_x="10" hotspot_y="20" link_type="simple">
        <description>
         <line x1="0" y1="-20" x2="0" y2="20" style="line-style:normal"/>
         <terminal x="0" y="-20" orientation="n" uuid="{b1}" name="13"/>
         <terminal x="0" y="20" orientation="s" uuid="{b2}" name="14"/>
        </description>
       </definition>
      </element>
     </category>
    </category>
    <category name="coils">
     <element name="coil.elmt">
      <definition type="element" width="20" height="40" hotspot_x="10" hotspot_y="20" link_type="master">
       <description>
        <rect x="-10" y="-10" width="20" height="20" style="line-style:normal"/>
        <terminal x="0" y="-20" orientation="n" uuid="{c1}"/>
        <terminal x="0" y="20" orientation="s" uuid="{c2}"/>
       </description>
      </definition>
     </element>
    </category>
   </category>
  </category>
 </category>
</collection>
<diagram order="1" title="Folha" rows="4" cols="8" rowsize="80" colsize="60">
 <elements>
  <element uuid="{e1}" type="embed://import/electric/10_allpole/380_signaling_operating/20_push_buttons/push-button.elmt" x="100" y="100" orientation="0" z="10">
   <elementInformations><elementInformation name="label" show="1">S1</elementInformation></elementInformations>
  </element>
  <element uuid="{e2}" type="embed://import/electric/10_allpole/coils/coil.elmt" x="100" y="200" orientation="0" z="10">
   <elementInformations><elementInformation name="label" show="1">K1</elementInformation></elementInformations>
  </element>
 </elements>
 <conductors>
  <conductor element1="{e1}" terminal1="{b2}" element2="{e2}" terminal2="{c1}"/>
 </conductors>
</diagram>
</project>"#;

fn connected(doc: &SchematicDocument, a: (i32, i32), b: (i32, i32)) -> bool {
    let g = build_network_graph(&doc.items, 1);
    let (Some(&na), Some(&nb)) = (g.pt_map.get(&a), g.pt_map.get(&b)) else {
        return false;
    };
    let mut seen = vec![false; g.all_points.len()];
    let mut queue = VecDeque::from([na]);
    while let Some(n) = queue.pop_front() {
        if n == nb {
            return true;
        }
        if std::mem::replace(&mut seen[n], true) {
            continue;
        }
        queue.extend(g.base_adj[n].iter().copied());
    }
    false
}

fn by_tag<'a>(doc: &'a SchematicDocument, tag: &str) -> &'a SchematicItem {
    doc.items.iter().find(|i| i.tag == tag).unwrap()
}

#[test]
fn nomes_de_elementos_nao_se_confundem() {
    use rustsimu_core::sim::{
        is_qet_load, is_qet_source_dc_pos, is_qet_source_ground, is_qet_splitter_or_passive,
        is_qet_switch_or_button,
    };

    // 1. Interruptores e botões com palavras compostas (alemão, inglês, francês)
    assert!(is_qet_switch_or_button("sensors/limitswitch_no.elmt"));
    assert!(is_qet_switch_or_button("relays/microswitch.elmt"));
    assert!(is_qet_switch_or_button("buttons/pushbutton_green.elmt"));
    assert!(is_qet_switch_or_button("automatisme/endschalter_nc.elmt"));
    assert!(is_qet_switch_or_button("bedienung/drucktaster_rot.elmt"));
    assert!(is_qet_switch_or_button("commandes/bouton_poussoir.elmt"));
    assert!(is_qet_switch_or_button(
        "contacteurs/interrupteur_sectionneur.elmt"
    ));
    assert!(is_qet_switch_or_button("auto/ignition_starter_switch.elmt"));

    assert!(!is_qet_switch_or_button("transformateurs/transfo_1p.elmt"));
    assert!(!is_qet_switch_or_button("borniers/terminal_block_3p.elmt"));

    // 2. Cargas elétricas: falsos positivos comuns de substring não devem casar
    assert!(
        !is_qet_load("flight_control_unit.elmt"),
        "flight não deve ser reconhecido como light"
    );
    assert!(
        !is_qet_load("logic/fanout_gate.elmt"),
        "fanout não deve ser reconhecido como fan"
    );
    assert!(
        !is_qet_load("terminal_clamping.elmt"),
        "clamping não deve ser reconhecido como lamp"
    );

    // Cargas compostas e legítimas
    assert!(is_qet_load("cooling/cooling_fan_24v.elmt"));
    assert!(is_qet_load("signal/warning_light_red.elmt"));
    assert!(is_qet_load("eclairage/lampe_temoin.elmt"));
    assert!(is_qet_load("actuators/horn_12v.elmt"));
    assert!(is_qet_load("engines/starter_motor.elmt"));
    assert!(is_qet_load("motors/servomotor_ac.elmt"));
    assert!(is_qet_load("alarmes/sirene_electronique.elmt"));
    assert!(is_qet_load("signalisation/voyant_led.elmt"));

    // 3. Fontes DC+ e Terra
    assert!(is_qet_source_dc_pos("auto/autobatterie_12v.elmt"));
    assert!(is_qet_source_dc_pos("power/battery_pack.elmt"));
    assert!(is_qet_source_dc_pos("dc_power/terminal_plus.elmt"));
    assert!(!is_qet_source_dc_pos("terminals/chassis_ground.elmt"));

    assert!(is_qet_source_ground("power/chassis_ground.elmt"));
    assert!(is_qet_source_ground("auto/masse_carrosserie.elmt"));
    assert!(is_qet_source_ground("protection/earth_ground.elmt"));
    assert!(is_qet_source_ground("logic/gnd_plane.elmt"));

    // 4. Conexões passivas e distribuidores
    assert!(is_qet_splitter_or_passive("distribution/verteiler_3p.elmt"));
    assert!(is_qet_splitter_or_passive("power/distributor_block.elmt"));
    assert!(is_qet_splitter_or_passive("cables/splice_point.elmt"));
    assert!(is_qet_splitter_or_passive(
        "cables/bornier_repartiteur.elmt"
    ));
    // Conectores e bornes NÃO devem ser splitters automáticos para não curto-circuitar todos os pinos
    assert!(!is_qet_splitter_or_passive(
        "borniers/terminal_strip_24p.elmt"
    ));
    assert!(!is_qet_splitter_or_passive(
        "connectors/connector_db25.elmt"
    ));
}

/// Um projeto de duas folhas com medidas que não são as nossas.
fn projeto_de_fora() -> QetProject {
    use rustsimu_core::files::qet::{
        QetConductor, QetConductorSegment, QetDiagram, QetElementInstance,
    };

    let mut custom_diag1 = QetDiagram {
        order: 1,
        title: "Folha Original 1".to_string(),
        author: "Engenharia".to_string(),
        date: "2026-11-05".to_string(),
        rows: 14,
        cols: 10,
        rowsize: 65.5,
        colsize: 145.0,
        height: 920.0,
        width: 1450.0,
        ..Default::default()
    };
    custom_diag1.elements.push(QetElementInstance {
        uuid: "uuid-orig-1".to_string(),
        element_type: "motor_custom".to_string(),
        x: 120.0,
        y: 180.0,
        orientation: 0,
        labels: vec!["-M1".to_string()],
        ..Default::default()
    });
    custom_diag1.conductors.push(QetConductor {
        element1: "uuid-orig-1".to_string(),
        terminal1: "1".to_string(),
        element2: "uuid-orig-2".to_string(),
        terminal2: "2".to_string(),
        segments: vec![QetConductorSegment {
            orientation: "horizontal".to_string(),
            length: 50.0,
        }],
        ..Default::default()
    });

    let custom_diag2 = QetDiagram {
        order: 2,
        title: "Folha Original 2".to_string(),
        author: "Engenharia".to_string(),
        date: "2026-11-05".to_string(),
        rows: 10,
        cols: 8,
        rowsize: 70.0,
        colsize: 160.0,
        height: 700.0,
        width: 1280.0,
        ..Default::default()
    };

    QetProject {
        title: "Projeto Customizado QET".to_string(),
        version: "0.100.0".to_string(),
        diagrams: vec![custom_diag1, custom_diag2],
        ..Default::default()
    }
}

#[test]
fn gravar_por_cima_mantem_o_que_a_folha_ja_tinha() {
    use rustsimu_core::files::qet::{export_pages_to_qet, load_qet_file};
    use rustsimu_core::model::ProjectPage;

    let original_project = projeto_de_fora();

    // Converte para páginas editadas:
    // Na folha 1, alteramos a posição do elemento uuid-orig-1 e adicionamos um novo elemento
    let mut doc1 = rustsimu_core::files::qet::diagram_to_document(&original_project, 0);
    // Move o elemento
    if let Some(item) = doc1
        .items
        .iter_mut()
        .find(|i| i.qet_uuid.as_deref() == Some("uuid-orig-1"))
    {
        item.x1 = 200;
        item.y1 = 250;
    }
    // Adiciona novo elemento
    doc1.items
        .push(SchematicItem::new_symbol(99, 1000, 300, 300, "-M2"));

    let doc2 = rustsimu_core::files::qet::diagram_to_document(&original_project, 1);

    // E adicionamos uma nova Folha 3 (criada do zero no RustSimu)
    let doc3 = SchematicDocument::default();

    let pages = vec![
        ProjectPage::with_origin(1, "Folha Original 1".to_string(), doc1, Some(0)),
        ProjectPage::with_origin(2, "Folha Original 2".to_string(), doc2, Some(1)),
        ProjectPage::new(3, "Folha Nova 3".to_string(), doc3),
    ];

    let dir = Pasta::nova();
    let out_path = dir.join("p.qet");

    // Exporta utilizando o existing_proj
    export_pages_to_qet(
        &pages,
        0,
        &out_path,
        Some(&original_project),
        &Default::default(),
    )
    .expect("export_pages_to_qet com merge deve salvar com sucesso");

    // Recarrega o arquivo gerado
    let reloaded = load_qet_file(&out_path).expect("load_qet_file do arquivo mesclado");
    assert_eq!(
        reloaded.diagrams.len(),
        3,
        "Deve conter 3 diagramas no total"
    );

    // Folha 1: dimensões originais preservadas intactas!
    let d1 = &reloaded.diagrams[0];
    assert_eq!(d1.rows, 14, "rows da folha 1 deve ser preservado");
    assert_eq!(d1.cols, 10, "cols da folha 1 deve ser preservado");
    assert_eq!(d1.rowsize, 65.5, "rowsize da folha 1 deve ser preservado");
    assert_eq!(d1.colsize, 145.0, "colsize da folha 1 deve ser preservado");
    assert_eq!(d1.height, 920.0, "height da folha 1 deve ser preservado");
    assert_eq!(d1.width, 1450.0, "width da folha 1 deve ser preservado");
    assert_eq!(
        d1.conductors.len(),
        1,
        "Condutor original deve ser preservado"
    );
    let moved_el = d1
        .elements
        .iter()
        .find(|e| e.uuid == "uuid-orig-1")
        .expect("Elemento original existente");
    assert_eq!(
        moved_el.x, 200.0,
        "Posição x do elemento editado deve ser atualizada"
    );
    assert_eq!(
        moved_el.y, 250.0,
        "Posição y do elemento editado deve ser atualizada"
    );
    let added_el = d1
        .elements
        .iter()
        .find(|e| e.uuid == "item_99")
        .expect("Novo elemento adicionado");
    assert_eq!(added_el.x, 300.0);
    assert_eq!(added_el.labels, vec!["-M2"]);

    // Folha 2: dimensões originais preservadas intactas!
    let d2 = &reloaded.diagrams[1];
    assert_eq!(d2.rows, 10, "rows da folha 2 deve ser preservado");
    assert_eq!(d2.cols, 8, "cols da folha 2 deve ser preservado");
    assert_eq!(d2.rowsize, 70.0);
    assert_eq!(d2.colsize, 160.0);

    // Folha 3: folha nova gerada via document_to_diagram
    let d3 = &reloaded.diagrams[2];
    assert_eq!(d3.order, 3);
    assert_eq!(d3.title, "Folha Nova 3");
}

#[test]
fn trocar_e_apagar_folhas_mantem_os_elementos() {
    use rustsimu_core::files::qet::{
        export_pages_to_qet, load_qet_file, QetDiagram, QetElementInstance, QetProject,
    };
    use rustsimu_core::model::ProjectPage;

    // 1. Cria projeto original com 2 folhas distintas
    let mut diag1 = QetDiagram {
        order: 1,
        title: "Folha Original 1".to_string(),
        rows: 12,
        ..Default::default()
    };
    diag1.elements.push(QetElementInstance {
        uuid: "uuid-elem-A".to_string(),
        element_type: "motor_a".to_string(),
        x: 100.0,
        y: 100.0,
        labels: vec!["-MA".to_string()],
        ..Default::default()
    });

    let mut diag2 = QetDiagram {
        order: 2,
        title: "Folha Original 2".to_string(),
        rows: 16,
        ..Default::default()
    };
    diag2.elements.push(QetElementInstance {
        uuid: "uuid-elem-B".to_string(),
        element_type: "contactor_b".to_string(),
        x: 200.0,
        y: 200.0,
        labels: vec!["-KM1".to_string()],
        ..Default::default()
    });

    let original_project = QetProject {
        title: "Projeto Multipage Teste".to_string(),
        version: "0.100.0".to_string(),
        diagrams: vec![diag1, diag2],
        ..Default::default()
    };

    let doc1 = rustsimu_core::files::qet::diagram_to_document(&original_project, 0);
    let doc2 = rustsimu_core::files::qet::diagram_to_document(&original_project, 1);

    let dir = Pasta::nova();

    // Caso A: Reordenação de folhas (Folha 2 movida para a 1ª posição, Folha 1 para a 2ª posição)
    let reordered_pages = vec![
        ProjectPage::with_origin(1, "Folha B (Reordenada)".to_string(), doc2.clone(), Some(1)),
        ProjectPage::with_origin(2, "Folha A (Reordenada)".to_string(), doc1, Some(0)),
    ];
    let path_reordered = dir.join("reorder.qet");
    export_pages_to_qet(
        &reordered_pages,
        0,
        &path_reordered,
        Some(&original_project),
        &Default::default(),
    )
    .expect("export com reordenação deve salvar");

    let reloaded_reordered = load_qet_file(&path_reordered).expect("recarrega reordenado");
    assert_eq!(reloaded_reordered.diagrams.len(), 2);
    // Diagrama 0 agora é o original 1 (Folha B)
    assert_eq!(reloaded_reordered.diagrams[0].rows, 16);
    assert_eq!(reloaded_reordered.diagrams[0].title, "Folha B (Reordenada)");
    assert_eq!(
        reloaded_reordered.diagrams[0].elements[0].uuid,
        "uuid-elem-B"
    );
    // Diagrama 1 agora é o original 0 (Folha A)
    assert_eq!(reloaded_reordered.diagrams[1].rows, 12);
    assert_eq!(reloaded_reordered.diagrams[1].title, "Folha A (Reordenada)");
    assert_eq!(
        reloaded_reordered.diagrams[1].elements[0].uuid,
        "uuid-elem-A"
    );

    // Caso B: Exclusão de folha (mantém apenas a Folha 2)
    let single_page = vec![ProjectPage::with_origin(
        1,
        "Folha B Única".to_string(),
        doc2,
        Some(1),
    )];
    let path_deleted = dir.join("delete.qet");
    export_pages_to_qet(
        &single_page,
        0,
        &path_deleted,
        Some(&original_project),
        &Default::default(),
    )
    .expect("export com folha apagada deve salvar");

    let reloaded_deleted = load_qet_file(&path_deleted).expect("recarrega após exclusão");
    assert_eq!(reloaded_deleted.diagrams.len(), 1);
    assert_eq!(reloaded_deleted.diagrams[0].order, 1);
    assert_eq!(reloaded_deleted.diagrams[0].rows, 16);
    assert_eq!(reloaded_deleted.diagrams[0].elements[0].uuid, "uuid-elem-B");
}

#[test]
fn apagar_uma_peca_e_um_fio_chega_ao_ficheiro() {
    use rustsimu_core::files::qet::{
        export_pages_to_qet, load_qet_file, QetConductor, QetDiagram, QetElementInstance,
        QetProject,
    };
    use rustsimu_core::model::ProjectPage;

    let mut diag = QetDiagram {
        order: 1,
        title: "Folha Teste Remoções".to_string(),
        ..Default::default()
    };
    diag.elements.push(QetElementInstance {
        uuid: "uuid-orig-1".to_string(),
        element_type: "borne_1".to_string(),
        x: 100.0,
        y: 100.0,
        ..Default::default()
    });
    diag.elements.push(QetElementInstance {
        uuid: "uuid-orig-2".to_string(),
        element_type: "borne_2".to_string(),
        x: 200.0,
        y: 100.0,
        ..Default::default()
    });
    diag.conductors.push(QetConductor {
        element1: "uuid-orig-1".to_string(),
        terminal1: "1".to_string(),
        element2: "uuid-orig-2".to_string(),
        terminal2: "2".to_string(),
        ..Default::default()
    });

    let project = QetProject {
        title: "Projeto Remocao Teste".to_string(),
        version: "0.100.0".to_string(),
        diagrams: vec![diag],
        ..Default::default()
    };

    // 1. Importa para SchematicDocument
    let mut doc = rustsimu_core::files::qet::diagram_to_document(&project, 0);
    assert_eq!(doc.items.len(), 3); // 2 elementos + 1 fio importado
    assert!(doc.imported_uuids.contains("uuid-orig-1"));
    assert!(doc.imported_uuids.contains("uuid-orig-2"));
    assert!(doc.imported_uuids.contains("cond_0"));

    // 2. Apaga o fio importado (condutor)
    doc.items.retain(|i| !i.is_wire());
    assert_eq!(doc.items.len(), 2);

    let dir = Pasta::nova();
    let path1 = dir.join("del_wire.qet");

    let pages1 = vec![ProjectPage::with_origin(1, "Folha 1", doc.clone(), Some(0))];
    export_pages_to_qet(&pages1, 0, &path1, Some(&project), &Default::default())
        .expect("deve salvar após remoção de fio");

    let reloaded1 = load_qet_file(&path1).expect("recarrega após remoção de fio");
    assert_eq!(
        reloaded1.diagrams[0].conductors.len(),
        0,
        "Condutor apagado não deve reaparecer!"
    );
    assert_eq!(
        reloaded1.diagrams[0].elements.len(),
        2,
        "Elementos devem permanecer"
    );

    // 3. Apaga o elemento uuid-orig-2 e adiciona um novo fio desenhado pelo usuário
    doc.items
        .retain(|i| i.qet_uuid.as_deref() != Some("uuid-orig-2"));
    assert_eq!(doc.items.len(), 1); // sobrou apenas uuid-orig-1

    // Adiciona um novo fio desenhado pelo usuário (qet_uuid == None)
    doc.items
        .push(SchematicItem::new_wire(999, 4000, 100, 100, 150, 100));

    let path2 = dir.join("del_elem_add_wire.qet");
    let pages2 = vec![ProjectPage::with_origin(1, "Folha 1", doc, Some(0))];
    export_pages_to_qet(&pages2, 0, &path2, Some(&project), &Default::default())
        .expect("deve salvar após remoção de elemento e adição de novo fio");

    let reloaded2 = load_qet_file(&path2).expect("recarrega após remoção e adição");
    // O elemento uuid-orig-2 não deve reaparecer
    assert!(
        !reloaded2.diagrams[0]
            .elements
            .iter()
            .any(|e| e.uuid == "uuid-orig-2"),
        "Elemento apagado não deve reaparecer!"
    );
    // O novo fio desenhado deve ser gravado como condutor
    assert_eq!(
        reloaded2.diagrams[0].conductors.len(),
        1,
        "Novo fio desenhado deve persistir no QET!"
    );
}

#[test]
fn o_nome_da_folha_ganha_ao_da_legenda() {
    use rustsimu_core::files::qet::{export_pages_to_qet, load_qet_file, QetDiagram, QetProject};
    use rustsimu_core::model::ProjectPage;

    let diag = QetDiagram {
        order: 1,
        title: "Nome Antigo Folha".to_string(),
        ..Default::default()
    };
    let project = QetProject {
        title: "Projeto Rename Teste".to_string(),
        version: "0.100.0".to_string(),
        diagrams: vec![diag],
        ..Default::default()
    };

    let mut doc = rustsimu_core::files::qet::diagram_to_document(&project, 0);
    // Suponha que o carimbo tenha um título preenchido diferente do novo nome da aba
    doc.title_block.title = "Título Antigo do Carimbo".to_string();

    let new_sheet_name = "Folha Renomeada Pelo Usuário".to_string();
    let pages = vec![ProjectPage::with_origin(
        1,
        new_sheet_name.clone(),
        doc,
        Some(0),
    )];

    let dir = Pasta::nova();
    let path = dir.join("rename_sheet.qet");

    export_pages_to_qet(&pages, 0, &path, Some(&project), &Default::default())
        .expect("deve salvar com nome renomeado");

    let reloaded = load_qet_file(&path).expect("recarrega projeto renomeado");
    assert_eq!(
        reloaded.diagrams[0].title, new_sheet_name,
        "O nome da folha editado pelo usuário deve prevalecer sobre o carimbo!"
    );
}

#[test]
fn pecas_do_qelectrotech_passam_a_ser_as_nossas() {
    let proj = rustsimu_core::files::qet::load_qet_from_str(QET_EXTERNO).unwrap();
    let doc = rustsimu_core::files::qet::diagram_to_document(&proj, 0);

    let button = by_tag(&doc, "S1");
    let coil = by_tag(&doc, "K1");
    assert_eq!(button.tipo, 8000, "botão NA do QElectroTech -> o nosso");
    assert_eq!(coil.tipo, 9000, "bobina do QElectroTech -> a nossa");

    // O 14 do botão continua ligado ao A1 da bobina, e os fios estão a 90°.
    let b = item_pin_points(button);
    let c = item_pin_points(coil);
    assert!(connected(&doc, b[1], c[0]), "14 -> A1 perdeu-se");
    assert!(!connected(&doc, b[0], c[0]), "o 13 não estava ligado");
    assert!(doc
        .items
        .iter()
        .filter(|i| i.is_wire())
        .all(|w| w.x1 == w.x2 || w.y1 == w.y2));
}

#[test]
fn gravar_no_mesmo_qet_devolve_o_elemento_deles_no_sitio() {
    let proj = rustsimu_core::files::qet::load_qet_from_str(QET_EXTERNO).unwrap();
    let doc = rustsimu_core::files::qet::diagram_to_document(&proj, 0);
    let mut diag = proj.diagrams[0].clone();
    rustsimu_core::files::qet::update_diagram_from_document(&mut diag, &doc);
    for el in &diag.elements {
        if el.uuid == "{e1}" {
            assert!(el.element_type.ends_with("push-button.elmt"));
            assert_eq!((el.x, el.y), (100.0, 100.0));
        }
        if el.uuid == "{e2}" {
            assert!(el.element_type.ends_with("coil.elmt"));
            assert_eq!((el.x, el.y), (100.0, 200.0));
        }
    }
    // Um só condutor, como no original: os cantos novos não se gravam como condutores soltos.
    assert_eq!(diag.conductors.len(), 1);
}

/// Um elemento do projeto de automóvel: nome no `.qet`, etiqueta, sítio e bornes (nome, x, y).
type Elemento = (
    &'static str,
    &'static str,
    (i32, i32),
    &'static [(&'static str, i32, i32)],
);

/// Bateria, comutador de ignição, motor de arranque, botão da buzina e buzina, com nomes de
/// elementos que a nossa biblioteca não tem: a simulação conhece-os pelo nome.
const AUTOMOVEL: [Elemento; 5] = [
    (
        "battery_12v_001",
        "G1",
        (100, 400),
        &[("-", 0, 20), ("+", 0, -20)],
    ),
    (
        "ignition_starter_switch_with_park",
        "S1",
        (100, 200),
        &[("30", 0, 20), ("50", 0, -20)],
    ),
    (
        "starter_001",
        "M1",
        (300, 100),
        &[("30", -10, -20), ("50", 10, -20), ("31", 0, 20)],
    ),
    ("horn_switch_001", "S2", (500, 600), &[("H", 0, -20)]),
    ("horn_001", "B1", (500, 500), &[("+", 0, -20), ("-", 0, 20)]),
];

/// Os fios: elemento e borne de cada ponta.
const FIOS_DO_AUTOMOVEL: [[(usize, usize); 2]; 6] = [
    [(0, 1), (1, 0)],
    [(0, 1), (2, 0)],
    [(1, 1), (2, 1)],
    [(0, 0), (2, 2)],
    [(0, 1), (4, 0)],
    [(4, 1), (3, 0)],
];

fn projeto_de_automovel() -> String {
    let (mut definicoes, mut elementos, mut fios) = Default::default();
    let junta = |a: &mut String, b: String| a.push_str(&b);
    for (n, (nome, tag, (x, y), bornes)) in AUTOMOVEL.iter().enumerate() {
        let terminais: String = bornes
            .iter()
            .enumerate()
            .map(|(b, (nome, x, y))| {
                let lado = if *y < 0 { 'n' } else { 's' };
                format!(
                    r#"<terminal x="{x}" y="{y}" orientation="{lado}" uuid="{{t{n}{b}}}" name="{nome}"/>"#
                )
            })
            .collect();
        junta(
            &mut definicoes,
            format!(
                r#"<element name="{nome}.elmt"><definition type="element" width="40" height="40" hotspot_x="20" hotspot_y="20" link_type="simple"><description><rect x="-10" y="-10" width="20" height="20" style="line-style:normal"/><dynamic_text x="-8" y="-6" rotation="90" font="Sans,9" text_from="UserText"><text>{tag}</text></dynamic_text>{terminais}</description></definition></element>"#
            ),
        );
        junta(
            &mut elementos,
            format!(
                r#"<element uuid="{{e{n}}}" type="embed://import/{nome}.elmt" x="{x}" y="{y}" orientation="0" z="10"><elementInformations><elementInformation name="label" show="1">{tag}</elementInformation></elementInformations></element>"#
            ),
        );
    }
    for [(e1, b1), (e2, b2)] in FIOS_DO_AUTOMOVEL {
        junta(
            &mut fios,
            format!(
                r#"<conductor element1="{{e{e1}}}" terminal1="{{t{e1}{b1}}}" element2="{{e{e2}}}" terminal2="{{t{e2}{b2}}}"/>"#
            ),
        );
    }
    format!(
        r#"<project title="Automóvel" version="0.100"><collection><category name="import">{definicoes}</category></collection><diagram order="1" title="Arranque e buzina" rows="8" cols="12" rowsize="80" colsize="60"><elements>{elementos}</elements><conductors>{fios}</conductors></diagram></project>"#
    )
}

/// Elementos que a nossa biblioteca não tem trabalham, com o nome que trazem.
#[test]
fn um_projeto_de_automovel_abre_e_trabalha() {
    use rustsimu_core::files::qet::{
        diagram_to_document, load_qet_file, save_qet_file, QetProject,
    };
    use rustsimu_core::sim::step_simulation;
    use rustsimu_core::symbols::svg_symbol::{get_parsed_svg, SvgShape};

    let dir = Pasta::nova();
    let path = dir.join("automovel.qet");
    std::fs::write(&path, projeto_de_automovel()).unwrap();
    let project = load_qet_file(&path).expect("abre o projeto");
    let mut doc = diagram_to_document(&project, 0);
    let id = |tag: &str| by_tag(&doc, tag).id;
    let (chave, arranque, botao, buzina) = (id("S1"), id("M1"), id("S2"), id("B1"));

    // O desenho do ficheiro vem com os textos.
    let desenho = by_tag(&doc, "M1").symbol_id_or_slug().unwrap();
    let desenho = get_parsed_svg(desenho).expect("desenho do motor de arranque");
    let texto = |s: &SvgShape| matches!(s, SvgShape::Text { .. });
    assert!(desenho.shapes.iter().any(texto));

    for (comando, carga) in [(chave, arranque), (botao, buzina)] {
        for ligado in [false, true, false] {
            doc.sim.get_mut(comando).manual_latched = ligado;
            step_simulation(&mut doc, 0);
            assert_eq!(doc.sim_active(carga), ligado);
            let roda = i8::from(ligado && carga == arranque);
            assert_eq!(doc.sim.get(carga).motor_dir, roda);
        }
    }

    save_qet_file(&path, &project).expect("grava o projeto");
    let again = load_qet_file(&path).expect("abre o que gravou");
    assert_eq!(again.title, "Automóvel");
    assert_eq!(again.diagrams.len(), 1);
    let nomes =
        |p: &QetProject| -> BTreeSet<String> { p.element_definitions.keys().cloned().collect() };
    assert_eq!(nomes(&again), nomes(&project));
}
