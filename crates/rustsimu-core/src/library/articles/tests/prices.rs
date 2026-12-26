//! Ler uma tabela de preços e pô-los no catálogo.

use super::contactor;
use super::transfer::{catalog, trunking};
use crate::library::articles::*;

fn table(text: &str) -> PriceTable {
    PriceTable::read(text.as_bytes(), AppLanguage::Pt).unwrap()
}

/// As colunas pela ordem de [`Field::ALL`].
fn columns(table: &PriceTable) -> [Option<usize>; 6] {
    Field::ALL.map(|f| table.column(f))
}

/// Os preços que a tabela dá, por ordem.
fn prices(text: &str) -> Vec<String> {
    let quote = Catalog::default().quote(&table(text), "");
    quote.new.into_iter().map(|c| c.offer.price).collect()
}

#[test]
fn reconhece_as_colunas_pelo_cabecalho() {
    for (header, expected) in [
        (
            "Referência;Designação;Marca;Un.;Preço (€);Ficha técnica",
            [Some(0), Some(4), Some(2), Some(1), Some(3), Some(5)],
        ),
        (
            "EAN;Order code;Description;Discount group;List price EUR;Price unit",
            [Some(1), Some(4), None, Some(2), None, None],
        ),
        (
            "Código EAN;Código;Descripción;Unidad de embalaje;Precio anterior;PVP 2026",
            [Some(1), Some(5), None, Some(2), None, None],
        ),
        (
            "Hersteller;Artikel-Nr.;Bezeichnung;ME;Listenpreis;URL",
            [Some(1), Some(4), Some(0), Some(2), Some(3), Some(5)],
        ),
        (
            "Manufacturer;Product code;Product;Unit;Unit price;Notes",
            [Some(1), Some(4), Some(0), Some(2), Some(3), None],
        ),
    ] {
        let table = table(&format!(
            "Tabela 2026\nVálida até dezembro\n{header}\nA-1;B-1;C;D;5,5;F"
        ));
        assert_eq!(columns(&table), expected, "{header}");
    }
}

#[test]
fn sem_cabecalho_ve_se_pelo_que_la_esta() {
    let rows = |n: i32| format!("{n};Contactor {n} A;LC1D{n:02}P7;{},50 €", n * 2);
    let text: Vec<String> = (1..20).map(rows).collect();
    let table = table(&text.join("\n"));
    assert_eq!(table.column(Field::Reference), Some(2));
    assert_eq!(table.column(Field::Price), Some(3));
    let names: Vec<_> = table.columns().into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["A", "B", "C", "D"]);
    assert_eq!(table.columns()[2].sample, "LC1D01P7");
}

#[test]
fn os_precos_leem_se_pela_coluna_inteira() {
    let list = |prices: &[&str]| {
        let rows = prices.iter().enumerate();
        let rows = rows.map(|(i, p)| format!("REF-{i}\t{p}\n"));
        format!("Ref\tPreço\n{}", rows.collect::<String>())
    };
    for (written, expected) in [
        (
            &["24,50 €", "1.234", "R$ 1.234,56"][..],
            &["24,50", "1 234,00", "1 234,56"][..],
        ),
        (
            &["24.50", "1,234", "USD 1,234.56"],
            &["24,50", "1 234,00", "1 234,56"],
        ),
        // Mais do que duas casas, como nos cabos ao metro.
        (
            &["0,456", "12,3456", "1.250,5"],
            &["0,46", "12,35", "1 250,50"],
        ),
        (&["0.456", "110.250"], &["0,46", "110,25"]),
        (
            &["24.500", "3.750", "110.000"],
            &["24,50", "3,75", "110,00"],
        ),
        // Milhares, porque há valores redondos.
        (
            &["1.250", "980", "3.400"],
            &["1 250,00", "980,00", "3 400,00"],
        ),
        (&["1.234.567", "2.500"], &["1 234 567,00", "2 500,00"]),
        (
            &["1 234,50", "1'234.50 / 100 un", "24,-"],
            &["1 234,50", "1 234,50", "24,00"],
        ),
        // Sem preço: não entram.
        (&["sob consulta", "0,00", "-5,00", "", "7,5"], &["7,50"]),
    ] {
        assert_eq!(prices(&list(written)), expected, "{written:?}");
    }
    let table = table(&list(&["sob consulta", "7,5"]));
    assert_eq!(table.unpriced(), 1);
}

#[test]
fn a_tabela_muda_os_precos_e_completa_o_que_falta() {
    let bare_one = Article {
        reference: "6ES7 214-1AG40-0XB0".into(),
        ..Default::default()
    };
    let (dir, mut catalog) = catalog("precos", &[contactor(), bare_one, trunking()]);
    let text = "Marca;Referência;Descrição;PVP;Un\n\
        SCHNEIDER ELECTRIC;LC1D09P7;Contactor TeSys;26,10;PCE\n\
        Siemens;6ES72141AG400XB0;CPU 1214C;312,00;PCE\n\
        Siemens;6ES72141AG400XB0;CPU 1214C;999,00;PCE\n\
        Schneider Electric;GV2ME08;Disjuntor-motor;41,00;PCE\n\
        ABB;LC1D09P7;Outra coisa;1,00;PCE\n\
        ;;Total;;";
    let table = table(text);
    let quote = catalog.quote(&table, "");
    assert_eq!((quote.changed.len(), quote.new.len()), (2, 2));
    assert_eq!((quote.same, quote.repeated, quote.unsure), (0, 1, 0));
    assert_eq!(quote.changed[0].old_price.as_deref(), Some("24,50"));
    assert_eq!(quote.changed[1].old_price.as_deref(), Some(""));

    let done = catalog.accept(&quote, false);
    assert_eq!((done.updated, done.added), (2, 0));
    let mine = catalog.get(1).unwrap();
    // Só muda o preço: o resto é como o utilizador o escreveu.
    let expected = Article {
        id: 1,
        price: "26,10".into(),
        ..contactor()
    };
    assert_eq!(mine, &expected);
    let plc = catalog.get(2).unwrap();
    assert_eq!(plc.reference, "6ES7 214-1AG40-0XB0");
    let data = [&plc.brand, &plc.description, &plc.price, &plc.unit];
    assert_eq!(data, ["Siemens", "CPU 1214C", "312,00", "PCE"]);

    // Outra vez: nada muda. Com os novos, entram os dois.
    let quote = catalog.quote(&table, "");
    assert_eq!((quote.changed.len(), quote.same), (0, 2));
    // Só o que se procura.
    let filtered = catalog.quote(&table, "disjuntor schneider");
    assert_eq!((filtered.new.len(), filtered.same), (1, 0));
    assert_eq!(catalog.accept(&filtered, true).added, 1);
    assert_eq!(
        catalog.find("Schneider Electric", "gv2me08").unwrap().price,
        "41,00"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sem_marca_na_tabela_so_conta_a_referencia() {
    let other = Article {
        brand: "ABB".into(),
        reference: "4011".into(),
        ..Default::default()
    };
    let third = Article {
        brand: "Siemens".into(),
        ..other.clone()
    };
    let (dir, catalog) = catalog("sem-marca", &[contactor(), other, third]);
    let mut table = table("Ref;Preço\nLC1D09P7;30\n4011;5\nNOVO1;7");
    let quote = catalog.quote(&table, "");
    assert_eq!(
        (quote.changed.len(), quote.unsure, quote.new.len()),
        (1, 1, 1)
    );
    // Ao dizer a marca, já se sabe qual é; e o contactor da Schneider é outro.
    table.set_brand("Siemens");
    let quote = catalog.quote(&table, "");
    assert_eq!(
        (quote.changed.len(), quote.unsure, quote.new.len()),
        (1, 0, 2)
    );
    assert_eq!(quote.changed[0].id, Some(3));
    assert!(quote.new.iter().all(|c| c.offer.brand == "Siemens"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn as_colunas_podem_se_trocar() {
    let mut table = table("Ref;PVP 2025;PVP 2026\nA10;1,00;2,00");
    assert_eq!(table.column(Field::Price), Some(1));
    table.set_column(Field::Price, Some(2));
    let quote = Catalog::default().quote(&table, "");
    assert_eq!(quote.new[0].offer.price, "2,00");
    // Uma coluna só é uma coisa.
    table.set_column(Field::Description, Some(2));
    assert_eq!(table.column(Field::Price), None);
    assert_eq!(Catalog::default().quote(&table, ""), Quote::default());
}

#[test]
fn a_lista_de_pecas_exportada_tambem_serve_de_tabela() {
    use crate::export::project_reports as r;
    let line = ManualLine {
        description: "Contactor".into(),
        quantity: "2".into(),
        data: contactor().data(),
    };
    let list = PartsList {
        currency: "€".into(),
        manual: vec![line],
        ..Default::default()
    };
    let rows = parts::build_rows_in(AppLanguage::Pt, &[], &list);
    let report = r::parts_list(AppLanguage::Pt, &rows, "€");
    let cover = r::parts_list(AppLanguage::Pt, &[], "€");
    let file = r::to_xlsx(AppLanguage::Pt, &[&cover, &report]).unwrap();
    let mut table = PriceTable::read(&file, AppLanguage::Pt).unwrap();
    assert_eq!((table.sheets().count(), table.sheet()), (2, 1));
    let price = &table.columns()[table.column(Field::Price).unwrap()];
    assert_eq!(price.sample, "24,5");
    let quote = Catalog::default().quote(&table, "");
    assert_eq!(quote.new.len(), 1);
    let offer = &quote.new[0].offer;
    assert_eq!((&*offer.reference, &*offer.price), ("LC1D09P7", "24,50"));
    assert_eq!(
        (&offer.brand, &offer.link),
        (&contactor().brand, &contactor().link)
    );
    table.choose_sheet(0);
    assert_eq!(Catalog::default().quote(&table, ""), Quote::default());
}

#[test]
fn uma_tabela_de_fabricante_inteira_le_se_depressa() {
    let mut text = String::from("Referência;Descrição;Preço\n");
    for n in 0..40_000 {
        text += &format!(
            "REF-{n:05};Peça número {n};{},{:02}\n",
            n % 900 + 1,
            n % 100
        );
    }
    let start = std::time::Instant::now();
    let table = table(&text);
    let (dir, mut catalog) = catalog("grande", &[contactor()]);
    let quote = catalog.quote(&table, "");
    assert_eq!(quote.new.len(), 40_000);
    // Não enche o catálogo com a tabela toda.
    assert_eq!(catalog.accept(&quote, true).added, 0);
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn uma_referencia_parecida_nao_fica_com_o_preco_de_outra() {
    let one = |reference: &str| Article {
        reference: reference.into(),
        price: "1,00".into(),
        ..Default::default()
    };
    let (dir, catalog) = catalog(
        "parecidas",
        &[one("CABO 4G1,5"), one("RXM-4AB2"), one("3RT2015-1AP01")],
    );
    let changed = |text: &str| -> Vec<(Option<u32>, String)> {
        let quote = catalog.quote(&table(text), "");
        let all = quote.changed.into_iter();
        all.map(|c| (c.id, c.offer.price)).collect()
    };
    // A vírgula conta, e a linha certa ganha à parecida, venha em que ordem vier.
    let text = "Ref;Preço\nCABO4G15;9,00\nCABO-4G1.5;2,00\nRXM4AB-2;8,00\nRXM-4AB2;3,00\n3RT20151AP01;4,00";
    let expected = [(Some(1), "2,00"), (Some(2), "3,00"), (Some(3), "4,00")];
    assert_eq!(changed(text), expected.map(|(id, p)| (id, p.to_string())));
    std::fs::remove_dir_all(dir).unwrap();
}
