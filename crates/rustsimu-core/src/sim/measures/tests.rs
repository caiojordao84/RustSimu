//! Os valores como se leem.

use super::with_prefix;

#[test]
fn prefixos_e_algarismos() {
    for (value, unit, text) in [
        (0.0, "V", "0 V"),
        (1e-12, "A", "0 A"),
        (0.012, "A", "12 mA"),
        (0.144, "W", "144 mW"),
        (-0.238_095, "V", "-238.1 mV"),
        (1.428_571, "V", "1.429 V"),
        (0.999_99, "A", "1 A"),
        (999.96, "V", "1 kV"),
        (230.0, "V", "230 V"),
        (4700.0, "Ω", "4.7 kΩ"),
        (2.4e-7, "A", "240 nA"),
        (1e8, "Ω", "100 MΩ"),
    ] {
        assert_eq!(with_prefix(value, unit), text);
    }
}
