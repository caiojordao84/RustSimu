use crate::failure::Failure;
use std::fs;
use std::io::Write;
use std::path::Path;

use crate::model::{
    DocumentSettings, ProjectDocument, ProjectPage, SchematicDocument, SchematicItem, TitleBlock,
};
use crate::symbols::find_symbol;

/// Serializa um `SchematicDocument` para o formato legado exato `.cad` do `CADe_SIMU.exe`
/// (`OnFileSave` em `0x00431600 - 0x00432343`).
pub fn serialize_cad_str(doc: &SchematicDocument) -> String {
    let mut out = String::from("CADe_SIMU");

    let dict = crate::dictionary::global_concept_dictionary();

    for item in &doc.items {
        if item.tipo < 1 && item.tipo != -1 {
            continue;
        }
        if !crate::conversion::cad_representable(item) {
            continue;
        }
        let export_tipo = dict.resolve_for_cade_export(item).unwrap_or(item.tipo);
        let extended = SchematicItem::is_extended_cad_type(export_tipo);
        let fallback_sym = if item.tipo == 20000 && export_tipo != 20000 {
            find_symbol(export_tipo)
        } else {
            None
        };

        // *id*tipo
        out.push_str(&format!("*{}*{}", item.id, export_tipo));

        // #tag#value#p1..#p8 (e #p9 se estendido)
        out.push('#');
        out.push_str(&item.tag);
        out.push('#');
        out.push_str(&item.value);
        let num_pins = if extended { 9 } else { 8 };
        for (i, pin) in item.pins.iter().enumerate().take(num_pins) {
            out.push('#');
            if !pin.is_empty() {
                out.push_str(pin);
            } else if let Some(ref sym) = fallback_sym {
                if let Some(pin_def) = sym.pins.get(i) {
                    out.push_str(pin_def.default_label);
                }
            }
        }

        // *vis1..*vis8 (e *vis9 se estendido)
        for vis in item.pin_visibility.iter().take(num_pins) {
            out.push_str(&format!("*{vis}"));
        }

        // *x1*y1*x2*y2*aux0*aux1*aux2*aux3*color*orientation*subvariant*show_tag*show_value*extra1*extra2
        out.push_str(&format!(
            "*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}",
            item.x1,
            item.y1,
            item.x2,
            item.y2,
            item.aux_coords[0],
            item.aux_coords[1],
            item.aux_coords[2],
            item.aux_coords[3],
            item.color,
            item.orientation,
            item.subvariant,
            item.show_tag,
            item.show_value,
            item.extra_int1,
            item.extra_int2,
        ));

        // #trailing_str
        out.push('#');
        out.push_str(&item.trailing_str);
    }

    // Separador de fim dos itens
    out.push_str("$$$");

    // Configurações do documento
    let s = &doc.settings;
    out.push_str(&format!(
        "*{}*{}*{}*{}*{}*{}*{}*{}*{}*{:3}*{:3}&&&",
        s.format_code,
        s.format_orientation,
        s.border_ref,
        s.show_pin_refs,
        s.line_thickness,
        s.color_mode,
        s.sim_speed,
        s.auto_number,
        s.displace_lines,
        // No `.cad` a largura vem primeiro (279 numa A4 deitada do CADe_SIMU).
        s.custom_width_mm,
        s.custom_height_mm,
    ));

    // Cajetín (Bloco de legenda)
    let tb = &doc.title_block;
    out.push_str(&format!(
        "*{:<11}*{:<11}*{:<11}*{:<11}*{:<25}*{:<25}*{:<11}*{:<11}*{:<11}*{:<21}",
        truncate_str(&tb.drawn_date, 11),
        truncate_str(&tb.drawn_by, 11),
        truncate_str(&tb.checked_date, 11),
        truncate_str(&tb.checked_by, 11),
        truncate_str(&tb.entity, 25),
        truncate_str(&tb.title, 25),
        truncate_str(&tb.subtitle, 11),
        truncate_str(&tb.sheet, 11),
        truncate_str(&tb.file_ref, 11),
        truncate_str(&tb.signature, 21),
    ));

    // 14 flags de 1 dígito + trailer
    for flag in &s.view_flags {
        out.push_str(&format!("*{:1}", flag.clamp(&0, &9)));
    }
    out.push_str("***$$$&&&***$$$&&&");
    out
}

/// Serializa um `SchematicDocument` para bytes brutos codificados em Windows-1252 (CP-1252),
/// garantindo fidelidade estrita byte-a-byte com o `CADe_SIMU.exe` original.
pub fn serialize_cad_bytes(doc: &SchematicDocument) -> Vec<u8> {
    let text = serialize_cad_str(doc);
    crate::cp1252::encode_cp1252(&text)
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}

/// Faz o parse de um arquivo `.cad` legado do `CADe_SIMU.exe`
/// (`OnFileOpen` em `0x0042c290 - 0x00431400`).
pub fn parse_cad_str(input: &str) -> Result<SchematicDocument, Failure> {
    let trimmed = input.trim_start_matches('\u{feff}').trim();
    if !trimmed.starts_with("CADe_SIMU") {
        return Err(crate::failure!(
            "Cabeçalho inválido: arquivo não começa com 'CADe_SIMU'"
        ));
    }

    // Divide na marca "$$$" que encerra os itens do esquema
    let after_header = &trimmed["CADe_SIMU".len()..];
    // No CADe_SIMU original, pode haver caracteres de controle/espaço antes do primeiro '*'
    let first_star = after_header.find('*').unwrap_or(0);
    let body = &after_header[first_star..];

    let (items_part, rest_after_items) = match body.split_once("$$$") {
        Some((i, r)) => (i, r),
        None => (body, ""),
    };

    let mut items = Vec::new();
    let mut cursor = items_part;

    while !cursor.is_empty() {
        let Some(star_pos) = cursor.find('*') else {
            break;
        };
        cursor = &cursor[star_pos + 1..];
        if cursor.is_empty() {
            break;
        }

        // 1) id (*%d)
        let (id_str, r1) = next_token(cursor, &['*'])?;
        let id = id_str.trim().parse::<i32>().unwrap_or(0);

        // 2) tipo (*%d#)
        let (tipo_str, r2) = next_token(r1, &['#'])?;
        let tipo = tipo_str.trim().parse::<i32>().unwrap_or(0);
        let extended = SchematicItem::is_extended_cad_type(tipo);
        let num_pins = if extended { 9 } else { 8 };

        // 3) tag, value e pinos (#%s...)
        let (tag, mut cur) = next_token(r2, &['#'])?;
        let (value, next_cur) = next_token(cur, &['#'])?;
        cur = next_cur;

        let mut pins: [String; 9] = Default::default();
        for (i, slot) in pins.iter_mut().enumerate().take(num_pins) {
            let delim = if i + 1 == num_pins { '*' } else { '#' };
            let (p_val, next_c) = next_token(cur, &[delim])?;
            *slot = p_val;
            cur = next_c;
        }

        // 4) pin_visibility (8 ou 9 inteiros) + 15 inteiros de coordenadas/propriedades
        let total_ints = num_pins + 15;
        let mut int_vals = Vec::with_capacity(total_ints);
        for i in 0..total_ints {
            let delim = if i + 1 == total_ints { '#' } else { '*' };
            let (v_str, next_c) = next_token(cur, &[delim])?;
            let val = v_str.trim().parse::<i32>().unwrap_or(0);
            int_vals.push(val);
            cur = next_c;
        }

        let mut pin_visibility = [1; 9];
        pin_visibility[..num_pins].copy_from_slice(&int_vals[..num_pins]);
        let base = num_pins;
        let x1 = int_vals[base];
        let y1 = int_vals[base + 1];
        let x2 = int_vals[base + 2];
        let y2 = int_vals[base + 3];
        let aux_coords = [
            int_vals[base + 4],
            int_vals[base + 5],
            int_vals[base + 6],
            int_vals[base + 7],
        ];
        let color = int_vals[base + 8];
        let orientation = int_vals[base + 9];
        let subvariant = int_vals[base + 10];
        let show_tag = int_vals[base + 11];
        let show_value = int_vals[base + 12];
        let extra_int1 = int_vals[base + 13];
        let extra_int2 = int_vals[base + 14];

        // 5) trailing_str (#%s até o próximo '*' ou fim da seção de itens)
        let (trailing_str, next_c) = match cur.find('*') {
            Some(pos) => (cur[..pos].to_string(), &cur[pos..]),
            None => (cur.to_string(), ""),
        };
        cursor = next_c;

        let mut item = SchematicItem {
            id,
            tipo,
            tag: tag.trim().to_string(),
            value: value.trim().to_string(),
            pins: pins.map(|p| p.trim().to_string()),
            pin_visibility,
            x1,
            y1,
            x2,
            y2,
            aux_coords,
            color,
            orientation,
            subvariant,
            show_tag,
            show_value,
            extra_int1,
            extra_int2,
            trailing_str: trailing_str.trim().to_string(),
            qet_type: None,
            qet_uuid: None,
            symbol_id: None,
            symbol_state: None,
            group_id: None,
            function: None,
            concept_id: None,
        };
        item.concept_id = crate::dictionary::global_concept_dictionary()
            .resolve_item(&item)
            .map(|r| r.concept.concept_id.clone());
        items.push(item);
    }

    let mut settings = DocumentSettings::default();
    let mut title_block = TitleBlock::default();

    if let Some((settings_part, cajetin_part)) = rest_after_items.split_once("&&&") {
        let nums: Vec<i32> = settings_part
            .split('*')
            .filter(|s| !s.trim().is_empty())
            .filter_map(|s| s.trim().parse::<i32>().ok())
            .collect();
        if nums.len() >= 11 {
            settings.format_code = nums[0];
            settings.format_orientation = nums[1];
            settings.border_ref = nums[2];
            settings.show_pin_refs = nums[3];
            settings.line_thickness = nums[4];
            settings.color_mode = nums[5];
            settings.sim_speed = nums[6];
            settings.auto_number = nums[7];
            settings.displace_lines = nums[8];
            // A largura vem primeiro: 279 × 210 numa A4 deitada do CADe_SIMU.
            settings.custom_width_mm = nums[9];
            settings.custom_height_mm = nums[10];
        }

        let caj_fields: Vec<&str> = cajetin_part.split('*').skip(1).collect();
        if caj_fields.len() >= 10 {
            title_block.drawn_date = caj_fields[0].trim().to_string();
            title_block.drawn_by = caj_fields[1].trim().to_string();
            title_block.checked_date = caj_fields[2].trim().to_string();
            title_block.checked_by = caj_fields[3].trim().to_string();
            title_block.entity = caj_fields[4].trim().to_string();
            title_block.title = caj_fields[5].trim().to_string();
            title_block.subtitle = caj_fields[6].trim().to_string();
            title_block.sheet = caj_fields[7].trim().to_string();
            title_block.file_ref = caj_fields[8].trim().to_string();
            title_block.signature = caj_fields[9].trim().to_string();
        }
    }

    let mut doc = SchematicDocument {
        items,
        settings,
        title_block,
        ..Default::default()
    };
    if !doc.items.is_empty() {
        crate::grid_norm::normalize_imported_cad_to_grid(&mut doc);
        // Os atuadores com eletroválvula do CADe_SIMU têm os bornes da versão 4.
        doc.pin_grid_version = 4;
        crate::grid_migration::reconnect_moved_pins(&mut doc);
    }
    Ok(doc)
}

/// Faz o parse de um arquivo `.cad` legado a partir de seus bytes brutos (codificados em CP-1252 ou UTF-8).
pub fn parse_cad_bytes(bytes: &[u8]) -> Result<SchematicDocument, Failure> {
    let text = crate::cp1252::decode_cad_bytes(bytes);
    parse_cad_str(&text)
}

fn next_token<'a>(input: &'a str, delims: &[char]) -> Result<(String, &'a str), Failure> {
    if let Some(pos) = input.find(delims) {
        Ok((input[..pos].to_string(), &input[pos + 1..]))
    } else {
        Ok((input.to_string(), ""))
    }
}

/// Grava um arquivo de forma atômica utilizando um arquivo temporário no mesmo diretório,
/// sincronização com o disco (fsync) e rename para prevenir corrupção em caso de falha de energia.
pub fn atomic_write(path: &Path, content: impl AsRef<[u8]>) -> Result<(), Failure> {
    let tmp_path = path.with_extension(format!(
        "{}.tmp",
        path.extension().and_then(|e| e.to_str()).unwrap_or("dat")
    ));
    let mut file = fs::File::create(&tmp_path).map_err(
        |e| crate::failure!("Falha ao criar o arquivo temporário '{}': {}", tmp_path.display(); e),
    )?;
    file.write_all(content.as_ref()).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        crate::failure!("Falha ao gravar o arquivo temporário '{}': {}", tmp_path.display(); e)
    })?;
    file.sync_all().map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        crate::failure!(
            "Falha ao concluir a gravação em disco do arquivo temporário '{}': {}",
            tmp_path.display();
            e
        )
    })?;
    drop(file);
    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        crate::failure!(
            "Falha ao substituir '{}' pela versão gravada: {}",
            path.display();
            e
        )
    })
}

/// Salva um documento em `.cad`, `.json`, `.toml` ou `.qet` com base na extensão (`.ct` só se lê).
pub fn save_document(path: &Path, doc: &SchematicDocument) -> Result<(), Failure> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("json")
        .to_ascii_lowercase();

    if ext == "qet" {
        return crate::qet::export_doc_to_qet(doc, path);
    }
    if ext == "ct" {
        return Err(crate::failure!(
            "O RustSimu lê arquivos .ct do FluidSIM, mas não os grava: escolha .json, .toml, .qet ou .cad."
        ));
    }

    let content: Vec<u8> = match ext.as_str() {
        "cad" => serialize_cad_bytes(doc),
        "toml" => toml::to_string_pretty(doc)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo TOML: {}"; e))?
            .into_bytes(),
        _ => serde_json::to_string_pretty(doc)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo JSON: {}"; e))?
            .into_bytes(),
    };

    atomic_write(path, content)
}

/// Salva um projeto completo (mono ou multipáginas) em arquivo `.json`, `.toml` ou `.qet`.
pub fn save_project(
    path: &Path,
    pages: &[ProjectPage],
    active_page_index: usize,
) -> Result<(), Failure> {
    save_project_with_parts(path, pages, active_page_index, &Default::default())
}

/// Grava o projeto com a lista de peças (`.json`, `.toml` e `.qet`; o `.cad` só leva uma folha).
pub fn save_project_with_parts(
    path: &Path,
    pages: &[ProjectPage],
    active_page_index: usize,
    parts: &crate::parts::PartsList,
) -> Result<(), Failure> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("json")
        .to_ascii_lowercase();

    if ext == "qet" {
        return crate::qet::export_pages_to_qet(pages, active_page_index, path, None, parts);
    }

    if ext == "cad" || ext == "ct" {
        let active_doc = pages
            .get(active_page_index)
            .map(|p| &p.doc)
            .or_else(|| pages.first().map(|p| &p.doc))
            .ok_or_else(|| crate::failure!("Nenhuma folha disponível para salvar em CAD/CT"))?;
        return save_document(path, active_doc);
    }

    let mut project = ProjectDocument::new(pages.to_vec(), active_page_index);
    project.parts = parts.clone();
    let content = match ext.as_str() {
        "toml" => toml::to_string_pretty(&project)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo TOML: {}"; e))?,
        _ => serde_json::to_string_pretty(&project)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo JSON: {}"; e))?,
    };

    atomic_write(path, content)
}

/// Carrega um projeto completo (mono ou multipáginas) a partir de `.json`, `.toml`, `.cad`, `.qet` ou `.ct`.
pub fn load_project(path: &Path) -> Result<ProjectDocument, Failure> {
    let bytes =
        fs::read(path).map_err(|e| crate::failure!("Falha ao ler '{}': {}", path.display(); e))?;

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if ext == "ct" {
        let mut doc = crate::ct::schematic_from_ct_bytes(&bytes)?;
        crate::sovereign::normalize(&mut doc);
        let title = if doc.title_block.title.trim().is_empty() {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("FluidSIM")
                .to_string()
        } else {
            doc.title_block.title.clone()
        };
        return Ok(ProjectDocument::from_single_document(title, doc));
    }

    // Decodifica bytes com suporte completo a Windows-1252 (CP-1252) e UTF-8
    let text = crate::cp1252::decode_cad_bytes(&bytes);

    let proj: ProjectDocument = if ext == "qet" || text.trim_start().starts_with("<project") {
        let proj = crate::qet::load_qet_from_str(&text)?;
        let mut pages = Vec::new();
        for (idx, diag) in proj.diagrams.iter().enumerate() {
            let doc = crate::qet::diagram_to_document(&proj, idx);
            let title = if diag.title.trim().is_empty() {
                format!("Folha {}", idx + 1)
            } else {
                diag.title.clone()
            };
            pages.push(ProjectPage::with_origin(idx + 1, title, doc, Some(idx)));
        }
        let active_idx = pages
            .iter()
            .position(|p| !p.doc.items.is_empty())
            .unwrap_or(0);
        let mut doc = ProjectDocument::new(pages, active_idx);
        doc.parts = proj.parts.clone();
        doc
    } else if ext == "cad" || text.trim_start().starts_with("CADe_SIMU") {
        let doc = parse_cad_str(&text)?;
        let title = if doc.title_block.title.trim().is_empty() {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Esquema")
                .to_string()
        } else {
            doc.title_block.title.clone()
        };
        ProjectDocument::from_single_document(title, doc)
    } else if ext == "toml" {
        // Tenta desserializar primeiro como ProjectDocument (multipáginas)
        let mut proj = match toml::from_str::<ProjectDocument>(&text) {
            Ok(proj) => proj,
            Err(err_proj) => {
                // Fallback para SchematicDocument (monofolha legado)
                match toml::from_str::<SchematicDocument>(&text) {
                    Ok(doc) => {
                        let title = if doc.title_block.title.trim().is_empty() {
                            path.file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("Esquema")
                                .to_string()
                        } else {
                            doc.title_block.title.clone()
                        };
                        ProjectDocument::from_single_document(title, doc)
                    }
                    Err(err_legacy) => {
                        let err_proj = Failure::toml(&err_proj, &text);
                        if text.contains("pages") {
                            return Err(crate::failure!("Erro ao ler projeto TOML: {}"; err_proj));
                        } else {
                            return Err(crate::failure!(
                                "Erro ao ler TOML: {} (tentativa de projeto: {})";
                                Failure::toml(&err_legacy, &text),
                                err_proj
                            ));
                        }
                    }
                }
            }
        };
        migrate_legacy_rustsimu_project(&mut proj);
        proj
    } else {
        // JSON: Tenta desserializar primeiro como ProjectDocument (multipáginas)
        let mut proj = match serde_json::from_str::<ProjectDocument>(&text) {
            Ok(proj) => proj,
            Err(err_proj) => {
                // Fallback para SchematicDocument (monofolha legado)
                match serde_json::from_str::<SchematicDocument>(&text) {
                    Ok(doc) => {
                        let title = if doc.title_block.title.trim().is_empty() {
                            path.file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("Esquema")
                                .to_string()
                        } else {
                            doc.title_block.title.clone()
                        };
                        ProjectDocument::from_single_document(title, doc)
                    }
                    Err(err_legacy) => {
                        if text.contains("\"pages\"") {
                            return Err(crate::failure!("Erro ao ler projeto JSON: {}"; err_proj));
                        } else {
                            return Err(crate::failure!(
                                "Erro ao ler JSON: {} (tentativa de projeto: {})";
                                err_legacy,
                                err_proj
                            ));
                        }
                    }
                }
            }
        };
        migrate_legacy_rustsimu_project(&mut proj);
        proj
    };

    if proj.version > crate::model::CURRENT_PROJECT_VERSION {
        return Err(crate::failure!(
            "Versão do projeto ({}) não suportada por esta versão do RustSimu (máxima suportada: {})",
            proj.version,
            crate::model::CURRENT_PROJECT_VERSION
        ));
    }

    let mut proj = proj;
    // Peças nossas e fios sempre a 90°.
    for page in &mut proj.pages {
        crate::sovereign::normalize(&mut page.doc);
    }
    Ok(proj)
}

/// Migra `tipo` legados salvos em JSON/TOML do RustSimu antes do alinhamento
/// com os códigos binários nativos do CADe_SIMU (`9014` -> `9003`, gráficos `4/5` -> `10/9`).
/// Limpa também a marca de intermitente que os sinalizadores tinham nas propriedades, com o tempo
/// que ela escrevia no valor: a simulação nunca os usou.
pub fn migrate_legacy_rustsimu_items(items: &mut [SchematicItem]) {
    for item in items {
        if item.tipo == 9014 {
            let tag_up = item.tag.trim().to_ascii_uppercase();
            let desc_low = item.trailing_str.to_ascii_lowercase();
            if tag_up.starts_with('Y')
                || tag_up.starts_with("-Y")
                || desc_low.contains("solenoid")
                || desc_low.contains("solenóide")
                || desc_low.contains("solenoide")
                || desc_low.contains("válvula")
                || desc_low.contains("valvula")
            {
                item.tipo = 9003;
            }
        } else if item.tipo == 5 && !item.trailing_str.trim().is_empty() {
            item.tipo = 9;
        } else if item.tipo == 4 && item.aux_coords[1] != 0 {
            item.tipo = 10;
        } else if item.extra_int1 == 1 && item.is_lamp_or_signaling() {
            item.extra_int1 = 0;
            if item.value.trim().replace(',', ".").parse::<f32>().is_ok() {
                item.value.clear();
            }
        }
    }
}

fn migrate_legacy_rustsimu_project(proj: &mut ProjectDocument) {
    for page in &mut proj.pages {
        migrate_legacy_rustsimu_items(&mut page.doc.items);
        crate::grid_migration::reconnect_moved_pins(&mut page.doc);
    }
}

/// Carrega um documento `.cad`, `.json`, `.toml` ou `.qet`.
/// Se o arquivo for um projeto multipáginas (.json/.toml/.qet), retorna a folha ativa.
pub fn load_document(path: &Path) -> Result<SchematicDocument, Failure> {
    let proj = load_project(path)?;
    proj.active_document()
        .cloned()
        .ok_or_else(|| crate::failure!("Nenhum documento encontrado no projeto"))
}

/// Constrói um circuito completo de **Partida Direta de Motor Trifásico com Selo e Sinalização**
/// (Circuito de Potência à esquerda + Circuito de Comando à direita) nas coordenadas nativas `.cad` (1 passo = 3).
pub fn build_dol_starter_preset() -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    let mut id_counter = 1;
    let mut next_id = || {
        let current = id_counter;
        id_counter += 1;
        current
    };

    // ==================== CIRCUITO DE POTÊNCIA (X = 24..42) ====================
    // 1. Alimentação 3F + PE (tipo 3005) em (24, 18): L1=(24,18), L2=(30,18), L3=(36,18), PE=(42,18)
    if let Some(sym) = find_symbol(3005) {
        let mut item = sym.instantiate(next_id(), 24, 18, 0);
        item.tag = "-X1".to_string();
        doc.items.push(item);
    }

    // 2. Guardamotor 3P (tipo 6003) em (24, 33): Top=(24..36, 33), Bot=(24..36, 45)
    if let Some(sym) = find_symbol(6003) {
        let mut item = sym.instantiate(next_id(), 24, 33, 0);
        item.tag = "-Q1".to_string();
        doc.items.push(item);
    }

    // 3. Contator Trifásico 3P (tipo 2001) em (24, 51): Top=(24..36, 51), Bot=(24..36, 63)
    if let Some(sym) = find_symbol(2001) {
        let mut item = sym.instantiate(next_id(), 24, 51, 0);
        item.tag = "-KM1".to_string();
        doc.items.push(item);
    }

    // 4. Relé Térmico 3P (tipo 6007) em (24, 69): Top=(24..36, 69), Bot=(24..36, 81)
    if let Some(sym) = find_symbol(6007) {
        let mut item = sym.instantiate(next_id(), 24, 69, 0);
        item.tag = "-F1".to_string();
        doc.items.push(item);
    }

    // 5. Motor Trifásico (tipo 1000) em (24, 87): U1=(24,87), V1=(30,87), W1=(36,87), PE=(42,87)
    if let Some(sym) = find_symbol(1000) {
        let mut item = sym.instantiate(next_id(), 24, 87, 0);
        item.tag = "-M1".to_string();
        doc.items.push(item);
    }

    // Cabos de potência (L1, L2, L3 entre Alimentação -> Q1 -> KM1 -> F1 -> M1)
    for dx in [0, 6, 12] {
        let x = 24 + dx;
        doc.items
            .push(SchematicItem::new_wire(next_id(), 4000, x, 18, x, 33));
        doc.items
            .push(SchematicItem::new_wire(next_id(), 4000, x, 45, x, 51));
        doc.items
            .push(SchematicItem::new_wire(next_id(), 4000, x, 63, x, 69));
        doc.items
            .push(SchematicItem::new_wire(next_id(), 4000, x, 81, x, 87));
    }
    // Cabo PE (42, 18) -> (42, 87)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4010, 42, 18, 42, 87));

    // ==================== CIRCUITO DE COMANDO (X = 72..96) ====================
    // Alimentação Fase L (tipo 3000) em (72, 12)
    if let Some(sym) = find_symbol(3000) {
        let mut item = sym.instantiate(next_id(), 72, 12, 0);
        item.tag = "-X2".to_string();
        doc.items.push(item);
    }

    // Fusível de comando 1P (tipo 5000) em (72, 15): Top=(72, 15), Bot=(72, 27)
    if let Some(sym) = find_symbol(5000) {
        let mut item = sym.instantiate(next_id(), 72, 15, 0);
        item.tag = "-F2".to_string();
        doc.items.push(item);
    }

    // Contato NF do Relé Térmico 95-96 (tipo 8017) em (72, 30): Top=(72, 30), Bot=(72, 42)
    if let Some(sym) = find_symbol(8017) {
        let mut item = sym.instantiate(next_id(), 72, 30, 0);
        item.tag = "-F1".to_string();
        doc.items.push(item);
    }

    // Botão Desliga NF (tipo 8001) em (72, 45): Top=(72, 45), Bot=(72, 57)
    if let Some(sym) = find_symbol(8001) {
        let mut item = sym.instantiate(next_id(), 72, 45, 0);
        item.tag = "-S0".to_string();
        doc.items.push(item);
    }

    // Botão Liga NA (tipo 8000) em (72, 60): Top=(72, 60), Bot=(72, 72)
    if let Some(sym) = find_symbol(8000) {
        let mut item = sym.instantiate(next_id(), 72, 60, 0);
        item.tag = "-S1".to_string();
        doc.items.push(item);
    }

    // Contato de Selo NA (tipo 7000) em paralelo com -S1 em (84, 60): Top=(84, 60), Bot=(84, 72)
    if let Some(sym) = find_symbol(7000) {
        let mut item = sym.instantiate(next_id(), 84, 60, 0);
        item.tag = "-KM1".to_string();
        doc.items.push(item);
    }

    // Bobina do Contator -KM1 (tipo 9000) em (72, 78): Top=(72, 78), Bot=(72, 90)
    if let Some(sym) = find_symbol(9000) {
        let mut item = sym.instantiate(next_id(), 72, 78, 0);
        item.tag = "-KM1".to_string();
        doc.items.push(item);
    }

    // Sinaleiro Luminoso -H1 (Motor Ligado, tipo 9008) em paralelo com a bobina em (96, 78): Top=(96, 78), Bot=(96, 90)
    if let Some(sym) = find_symbol(9008) {
        let mut item = sym.instantiate(next_id(), 96, 78, 0);
        item.tag = "-H1".to_string();
        doc.items.push(item);
    }

    // Alimentação Neutro N (tipo 3001) em (72, 96) rotacionada 180° (orientação 2)
    if let Some(sym) = find_symbol(3001) {
        let mut item = sym.instantiate(next_id(), 72, 96, 2);
        item.tag = "-X3".to_string();
        doc.items.push(item);
    }

    // Cabos do circuito de comando
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 12, 72, 15));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 27, 72, 30));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 42, 72, 45));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 57, 72, 60));
    // Paralelo de selo superior (72, 57) -> (84, 57) -> (84, 60)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 57, 84, 57));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 84, 57, 84, 60));
    doc.items
        .push(SchematicItem::new_junction(next_id(), 72, 57));
    // Paralelo de selo inferior (84, 72) -> (84, 75) -> (72, 75)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 72, 72, 78));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 84, 72, 84, 75));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 75, 96, 75));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 96, 75, 96, 78));
    doc.items
        .push(SchematicItem::new_junction(next_id(), 72, 75));
    doc.items
        .push(SchematicItem::new_junction(next_id(), 84, 75));
    // Retorno Neutro (A2 de KM1 e X2 de H1 até N em 72, 96)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4009, 72, 90, 72, 96));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4009, 96, 90, 96, 93));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4009, 72, 93, 96, 93));
    doc.items
        .push(SchematicItem::new_junction(next_id(), 72, 93));

    doc
}

/// Verifica se todos os elementos de um `SchematicDocument` possuem traducao direta
/// para o formato legado `.cad`, retornando avisos para conceitos de dominios sem suporte no `.cad`
/// (por exemplo, Pneumatica, Hidraulica ou Ladder puro).
pub fn check_cad_export_compatibility(doc: &SchematicDocument) -> Vec<String> {
    let dict = crate::dictionary::global_concept_dictionary();
    let mut warnings = Vec::new();
    for item in &doc.items {
        if item.is_wire() || item.is_junction() || (1..=8).contains(&item.tipo) {
            continue;
        }
        if let Some(res) = dict.resolve_item(item) {
            if res.concept.cade_tipo.is_none() {
                warnings.push(format!(
                    "Item id={} tag='{}' (conceito '{}', dominio {:?}) nao possui tipo nativo equivalente no formato legado .cad",
                    item.id, item.tag, res.concept.concept_id, res.concept.domain
                ));
            }
        }
    }
    warnings
}

/// Tipo de válvula de comando integrada aos atuadores pneumáticos nativos (`10500..=10509`)
/// e atuador linear elétrico (`10550`), espelhando `DLG 276` (`Editar_Neuma.cpp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeValveType {
    /// Acionamento direto sem válvula direcional integrada (ou elétrico direto em `10550`).
    Direct,
    /// Válvula 3/2 vias monoestável (retorno por mola).
    Valve32,
    /// Válvula 4/2 vias.
    Valve42,
    /// Válvula 5/2 vias monoestável (retorno por mola).
    Valve52Mono,
    /// Válvula 5/2 vias biestável (duplo solenoide / piloto).
    Valve52Bi,
    /// Válvula 5/3 vias centro fechado.
    Valve53Closed,
    /// Válvula 5/3 vias centro em exaustão / descarga.
    Valve53Exhaust,
}

impl NativeValveType {
    /// Identificador textual curto gravado em `pins[8]`.
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Direct => "DIRETA",
            Self::Valve32 => "3/2",
            Self::Valve42 => "4/2",
            Self::Valve52Mono => "5/2M",
            Self::Valve52Bi => "5/2B",
            Self::Valve53Closed => "5/3C",
            Self::Valve53Exhaust => "5/3E",
        }
    }

    /// Código inteiro auxiliar compatível com `subvariant` no `.cad`.
    pub fn code_id(self) -> i32 {
        match self {
            Self::Direct => 0,
            Self::Valve32 => 1,
            Self::Valve42 => 2,
            Self::Valve52Mono => 3,
            Self::Valve52Bi => 4,
            Self::Valve53Closed => 5,
            Self::Valve53Exhaust => 6,
        }
    }

    /// Converte código textual (`"3/2"`, `"4/2"`, `"5/2M"`, `"5/2B"`, `"5/3C"`, `"5/3E"`, `"DIRETA"`).
    pub fn from_code(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "DIRETA" | "DIRECT" => Some(Self::Direct),
            "3/2" => Some(Self::Valve32),
            "4/2" => Some(Self::Valve42),
            "5/2M" | "5/2_MONO" => Some(Self::Valve52Mono),
            "5/2B" | "5/2" | "5/2_BI" => Some(Self::Valve52Bi),
            "5/3C" | "5/3_CF" => Some(Self::Valve53Closed),
            "5/3E" | "5/3_CE" => Some(Self::Valve53Exhaust),
            _ => None,
        }
    }

    /// Converte `subvariant` inteiro (`0..=6`).
    pub fn from_code_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::Direct),
            1 => Some(Self::Valve32),
            2 => Some(Self::Valve42),
            3 => Some(Self::Valve52Mono),
            4 => Some(Self::Valve52Bi),
            5 => Some(Self::Valve53Closed),
            6 => Some(Self::Valve53Exhaust),
            _ => None,
        }
    }

    /// Válvula padrão por `tipo` nativo do CADe_SIMU (`10500..=10509`, `10550`).
    pub fn default_for_tipo(tipo: i32) -> Self {
        match tipo {
            10500 | 10501 | 10507 => Self::Valve32,
            10506 => Self::Valve52Mono,
            10502..=10505 | 10508 => Self::Valve52Bi,
            10509 => Self::Valve53Closed,
            10550 => Self::Direct,
            _ => Self::Direct,
        }
    }

    /// Rótulo legível na UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Direct => "Direta / Elétrica",
            Self::Valve32 => "3/2 Monoestável",
            Self::Valve42 => "4/2 Vias",
            Self::Valve52Mono => "5/2 Monoestável",
            Self::Valve52Bi => "5/2 Biestável",
            Self::Valve53Closed => "5/3 Centro Fechado",
            Self::Valve53Exhaust => "5/3 Centro Exaustão",
        }
    }

    /// Todas as opções selecionáveis no inspetor.
    pub const ALL: &'static [NativeValveType] = &[
        Self::Direct,
        Self::Valve32,
        Self::Valve42,
        Self::Valve52Mono,
        Self::Valve52Bi,
        Self::Valve53Closed,
        Self::Valve53Exhaust,
    ];
}

/// Configuração completa de um atuador nativo (`10500..=10509` ou `10550`) extraída do formato estendido `.cad`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeActuatorConfig {
    pub valve_type: NativeValveType,
    pub advance_speed_pct: u8,
    pub retract_speed_pct: u8,
    pub coil_advance_tag: String,
    pub coil_retract_tag: String,
    pub fc_retracted_tag: String,
    pub fc_extended_tag: String,
    pub fc_mid_tag: String,
    pub mid_pos_pct: u8,
}

impl Default for NativeActuatorConfig {
    fn default() -> Self {
        Self {
            valve_type: NativeValveType::Valve52Bi,
            advance_speed_pct: 50,
            retract_speed_pct: 50,
            coil_advance_tag: String::new(),
            coil_retract_tag: String::new(),
            fc_retracted_tag: String::new(),
            fc_extended_tag: String::new(),
            fc_mid_tag: String::new(),
            mid_pos_pct: 50,
        }
    }
}

/// Extrai a configuração paramétrica de atuadores nativos (`10500..=10509` e `10550`)
/// a partir dos campos estendidos de `SchematicItem` (`pins[4..9]`, `extra_int1`, `extra_int2`, `aux_coords`, `subvariant`).
pub fn parse_native_actuator_config(item: &SchematicItem) -> NativeActuatorConfig {
    let valve_type = NativeValveType::from_code(&item.pins[8])
        .or_else(|| {
            if item.subvariant > 0 {
                NativeValveType::from_code_id(item.subvariant)
            } else {
                None
            }
        })
        .unwrap_or_else(|| NativeValveType::default_for_tipo(item.tipo));

    let adv_speed = if (1..=100).contains(&item.extra_int1) {
        item.extra_int1 as u8
    } else {
        50
    };
    let ret_speed = if (1..=100).contains(&item.extra_int2) {
        item.extra_int2 as u8
    } else {
        50
    };
    let mid_pct = if (1..=99).contains(&item.aux_coords[0]) {
        item.aux_coords[0] as u8
    } else {
        50
    };

    NativeActuatorConfig {
        valve_type,
        advance_speed_pct: adv_speed,
        retract_speed_pct: ret_speed,
        coil_advance_tag: item.pins[4].trim().to_string(),
        coil_retract_tag: item.pins[5].trim().to_string(),
        fc_retracted_tag: item.pins[6].trim().to_string(),
        fc_extended_tag: item.pins[7].trim().to_string(),
        fc_mid_tag: item.trailing_str.trim().to_string(),
        mid_pos_pct: mid_pct,
    }
}

/// Aplica `NativeActuatorConfig` nos campos estendidos `.cad` de `SchematicItem`,
/// preservando compatibilidade de serialização/deserialização `.cad` (9 pinos + inteiros estendidos).
pub fn apply_native_actuator_config(item: &mut SchematicItem, cfg: &NativeActuatorConfig) {
    item.pins[4] = cfg.coil_advance_tag.trim().to_string();
    item.pins[5] = cfg.coil_retract_tag.trim().to_string();
    item.pins[6] = cfg.fc_retracted_tag.trim().to_string();
    item.pins[7] = cfg.fc_extended_tag.trim().to_string();
    item.pins[8] = cfg.valve_type.as_code().to_string();
    item.subvariant = cfg.valve_type.code_id();
    item.extra_int1 = i32::from(cfg.advance_speed_pct.clamp(1, 100));
    item.extra_int2 = i32::from(cfg.retract_speed_pct.clamp(1, 100));
    item.aux_coords[0] = i32::from(cfg.mid_pos_pct.clamp(1, 99));
    item.trailing_str = cfg.fc_mid_tag.trim().to_string();
}
