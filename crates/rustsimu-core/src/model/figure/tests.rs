use super::*;

/// Uma imagem de 2 × 1 píxeis: vermelho à esquerda, azul à direita.
fn red_and_blue() -> SheetImage {
    let pixels = vec![255, 0, 0, 255, 0, 0, 255, 255];
    let drawn = image::RgbaImage::from_raw(2, 1, pixels).unwrap();
    let mut png = std::io::Cursor::new(Vec::new());
    drawn.write_to(&mut png, image::ImageFormat::Png).unwrap();
    SheetImage::of("duas.png".into(), png.into_inner()).unwrap()
}

fn placed(size: (i32, i32), orientation: i32) -> SchematicItem {
    let mut item = SchematicItem::new_graphic(1, 9, 10, 20, 10 + size.0, 20 + size.1);
    item.picture = Some(red_and_blue());
    item.orientation = orientation;
    item
}

#[test]
fn espelhar_troca_as_colunas_e_so_essas() {
    let image = red_and_blue();
    let upright = image.picture(false).unwrap();
    let mirrored = image.picture(true).unwrap();
    assert_eq!(upright.rgba, [255, 0, 0, 255, 0, 0, 255, 255]);
    assert_eq!(mirrored.rgba, [0, 0, 255, 255, 255, 0, 0, 255]);
    assert_ne!(upright.id, mirrored.id);
}

/// Uma imagem duas vezes mais larga do que alta numa caixa quadrada de 60 ocupa 60 × 30.
#[test]
fn cabe_inteira_na_caixa_sem_se_deformar() {
    let mut item = placed((60, 60), 0);
    let place = item.image_place();
    assert_eq!((place.center, place.size), ((40.0, 50.0), (60.0, 30.0)));
    item.set_keeps_ratio(false);
    assert_eq!(item.image_place().size, (60.0, 60.0));
    item.set_keeps_ratio(true);
    assert!(item.params.is_empty(), "o valor inicial não se guarda");
    // De lado, a largura dela é a altura da caixa.
    let place = placed((60, 60), 1).image_place();
    assert_eq!((place.turns, place.size), (1, (60.0, 30.0)));
    assert_eq!(placed((60, 60), 1).image_box_ratio(), Some(0.5));
}

/// As oito orientações põem o canto vermelho onde a transformação das peças o põe.
#[test]
fn as_oito_orientacoes_sao_as_das_pecas() {
    for orientation in 0..8 {
        let place = placed((60, 60), orientation).image_place();
        let red = if place.mirrored {
            (1.0, 0.5)
        } else {
            (-1.0, 0.5)
        };
        let turned = crate::model::transform_offset_f32(red.0, red.1, place.turns);
        let wanted = crate::model::transform_offset_f32(-1.0, 0.5, orientation);
        assert_eq!(turned, wanted, "orientação {orientation}");
    }
}

#[test]
fn uma_imagem_grande_fica_mais_pequena_e_uma_que_nao_o_e_recusa_se() {
    let big = image::RgbImage::from_pixel(4000, 1000, image::Rgb([9, 99, 199]));
    let mut jpeg = std::io::Cursor::new(Vec::new());
    big.write_to(&mut jpeg, image::ImageFormat::Jpeg).unwrap();
    let image = SheetImage::of("foto.jpg".into(), jpeg.into_inner()).unwrap();
    let picture = image.picture(false).unwrap();
    assert_eq!((picture.width, picture.height), (2000, 500));
    assert_eq!(image.file().kind, "jpeg", "uma fotografia continua a sê-lo");
    assert!(SheetImage::of("a.png".into(), b"nada disto".to_vec()).is_err());
}

/// Uma cópia da peça não copia o ficheiro.
#[test]
fn as_copias_sao_a_mesma_imagem() {
    let item = placed((60, 30), 0);
    let copy = item.clone();
    let [a, b] = [&item, &copy].map(|i| Arc::as_ptr(&i.picture.as_ref().unwrap().0));
    assert_eq!(a, b);
    assert_eq!(item, copy);
}
