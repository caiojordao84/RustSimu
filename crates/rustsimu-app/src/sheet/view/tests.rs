use super::*;

#[test]
fn escolhas_do_menu_exibir() {
    assert_eq!(Choice::from_ui(0, 0), Some(Choice::Grid(false)));
    assert_eq!(Choice::from_ui(1, 1), Some(Choice::Snap(true)));
    assert_eq!(
        Choice::from_ui(2, 2),
        Some(Choice::Density(GridDensity::Coarse))
    );
    assert_eq!(Choice::from_ui(3, 1), Some(Choice::TextGrid(true)));
    assert_eq!(Choice::from_ui(4, 3), Some(Choice::Background(3)));
    assert_eq!(Choice::from_ui(4, 4), None);
    assert_eq!(Choice::from_ui(2, 3), None);
    assert_eq!(Choice::from_ui(5, 1), Some(Choice::Cells(true)));
    assert_eq!(Choice::from_ui(6, 0), Some(Choice::Guides(false)));
    assert_eq!(Choice::from_ui(7, 1), Some(Choice::Crosshair(true)));
    assert_eq!(Choice::from_ui(8, 1), Some(Choice::Headers(true)));
    assert_eq!(Choice::from_ui(9, 0), Some(Choice::Texts(false)));
    assert_eq!(Choice::from_ui(10, 1), Some(Choice::PinNumbers(true)));
    assert_eq!(Choice::from_ui(11, 0), Some(Choice::Cajetin(false)));
    assert_eq!(Choice::from_ui(12, 2), Some(Choice::Thickness(2)));
    assert_eq!(Choice::from_ui(12, 3), None);
    assert_eq!(Choice::from_ui(13, 0), Some(Choice::Library(false)));
    assert_eq!(Choice::from_ui(14, 1), Some(Choice::SheetOnly(true)));
    assert_eq!(Choice::from_ui(15, 0), None);
    assert_eq!(ZoomOp::from_ui(4), Some(ZoomOp::Previous));
    assert_eq!(ZoomOp::from_ui(8), None);
}
