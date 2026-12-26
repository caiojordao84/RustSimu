//! Para que lado sai cada borne e cada fio.

use super::Point;

pub(in crate::files::qet) fn pin_local_dir(
    sym: &crate::model::symbol::SymbolDef,
    conn_pos: (i32, i32),
    mirror_ori: i32,
) -> &'static str {
    let (tx, ty) = crate::model::transform_offset(conn_pos.0 * 5, conn_pos.1 * 5, mirror_ori);
    let (b1x, b1y) = crate::model::transform_offset(sym.bounds.0, sym.bounds.1, mirror_ori);
    let (b2x, b2y) = crate::model::transform_offset(sym.bounds.2, sym.bounds.3, mirror_ori);
    let min_x = b1x.min(b2x);
    let max_x = b1x.max(b2x);
    let min_y = b1y.min(b2y);
    let max_y = b1y.max(b2y);
    let center_x = (min_x + max_x) as f32 / 2.0;
    let center_y = (min_y + max_y) as f32 / 2.0;

    if ty <= min_y + 5 && max_y > min_y + 15 {
        "n"
    } else if ty >= max_y - 5 && max_y > min_y + 15 {
        "s"
    } else if (tx as f32) < center_x - 10.0 {
        "w"
    } else if (tx as f32) > center_x + 10.0 {
        "e"
    } else if (ty as f32) <= center_y {
        "n"
    } else {
        "s"
    }
}

pub(super) fn rotate_dir(dir: &str, qet_ori: i32) -> &'static str {
    let idx: i32 = match dir {
        "n" => 0,
        "e" => 1,
        "s" => 2,
        "w" => 3,
        _ => 0,
    };
    match (idx + qet_ori).rem_euclid(4) {
        0 => "n",
        1 => "e",
        2 => "s",
        _ => "w",
    }
}

pub(super) fn is_axis_compatible(pin_dir: &str, wire_dir: &str) -> bool {
    matches!(
        (pin_dir, wire_dir),
        ("n" | "s", "n" | "s") | ("e" | "w", "e" | "w")
    )
}

/// O lado para onde um fio sai de cada uma das pontas.
pub(super) fn wire_endpoint_dirs((x1, y1): Point, (x2, y2): Point) -> (&'static str, &'static str) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    if dx.abs() >= dy.abs() {
        if dx >= 0 {
            ("e", "w")
        } else {
            ("w", "e")
        }
    } else if dy >= 0 {
        ("s", "n")
    } else {
        ("n", "s")
    }
}

pub(super) fn point_lies_on_any_wire_interior(
    (px, py): Point,
    wires: &[(i32, i32, i32, i32)],
) -> bool {
    for &(x1, y1, x2, y2) in wires {
        if x1 == x2 && px == x1 {
            let min_y = y1.min(y2);
            let max_y = y1.max(y2);
            if py > min_y && py < max_y {
                return true;
            }
        } else if y1 == y2 && py == y1 {
            let min_x = x1.min(x2);
            let max_x = x1.max(x2);
            if px > min_x && px < max_x {
                return true;
            }
        }
    }
    false
}
