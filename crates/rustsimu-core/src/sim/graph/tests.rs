use super::*;

#[test]
fn test_point_on_segment_collinearity() {
    // Horizontal
    assert!(point_on_segment(50, 20, 10, 20, 100, 20));
    assert!(!point_on_segment(50, 21, 10, 20, 100, 20));

    // Vertical
    assert!(point_on_segment(30, 45, 30, 10, 30, 90));
    assert!(!point_on_segment(31, 45, 30, 10, 30, 90));

    // Diagonal
    assert!(point_on_segment(20, 20, 10, 10, 30, 30));
    assert!(!point_on_segment(21, 20, 10, 10, 30, 30));
}
