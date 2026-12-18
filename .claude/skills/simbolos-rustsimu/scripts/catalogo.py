#!/usr/bin/env python3
"""Regista (ou atualiza) no catálogo um desenho nosso de symbols_qet/cade_native.

    python3 catalogo.py <tipo> <id> <kind>
    ex.: python3 catalogo.py 6003 02452 circuit_breaker

Lê 000-<id>-0.svg (e -1, se existir), tira título, tamanho e bornes, e escreve a entrada em
symbols_qet/catalog.json e symbols_qet/slug_map.json, no mesmo formato (o teste
test_canonical_catalog_validation_d2 exige que cada SVG em disco tenha entrada).
"""
import json, re, subprocess, sys
from pathlib import Path

# Valores aceites por `CanonicalKind` (src/canonical.rs); outro valor parte o carregamento do catálogo.
KINDS = """block circuit_breaker connector contactor_contact directional_valve disconnector
emergency_stop fuse lamp latching_switch limit_switch load momentary_button motor passive
pneumatic_cylinder pneumatic_exhaust pneumatic_source pressure_logic_valve pressure_switch
relay_coil selector_switch source terminal thermal_contact""".split()

tipo, fid, kind = sys.argv[1], sys.argv[2].upper(), sys.argv[3]
if kind not in KINDS:
    sys.exit(f"kind inválido: {kind}. Usa um de: {' '.join(KINDS)}")
root = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
base = root / "symbols_qet"
idle = base / "cade_native" / f"000-{fid}-0.svg"
svg = idle.read_text()
title = re.search(r"<title>(.*?)</title>", svg).group(1).replace(" (Ativo)", "")
vb = [float(v) for v in re.search(r'viewBox="([^"]+)"', svg).group(1).split()]
terms = [
    {"name": m.group(3), "x": float(m.group(1)), "y": float(m.group(2)), "orientation": "n"}
    for m in re.finditer(r'class="qet-terminal" cx="([-\d.]+)" cy="([-\d.]+)"[^>]*data-label="([^"]*)"', svg)
]
# Nomes únicos no catálogo: o segundo "N" passa a "N_2", como nas entradas já existentes.
seen = {}
for t in terms:
    seen[t["name"]] = seen.get(t["name"], 0) + 1
    if seen[t["name"]] > 1:
        t["name"] = f'{t["name"]}_{seen[t["name"]]}'
clean = title.replace("/", "-").replace(" ", "_").replace("(", "").replace(")", "").replace("+", "_").lower()
slug = f"{int(tipo):04d}_{clean}"
states = [{"code": "0", "name": "repouso"}]
if (base / "cade_native" / f"000-{fid}-1.svg").exists():
    states.append({"code": "1", "name": "ativo", "svg": f"000-{fid}-1.svg"})
entry = {
    "id": fid, "slug": slug, "category": "000", "family": "cade_native", "kind": kind,
    "name_pt": title, "name_en": title, "source": {"origin": "cade_native"},
    "svg_base": f"000-{fid}-0.svg", "bbox": {"w": vb[2], "h": vb[3]},
    "hotspot": {"x": -vb[0], "y": -vb[1]}, "states": states, "overlays": ["selected"],
    "terminals": terms,
    "tags": [tipo, "cade", "native"] + [w for w in re.split(r"[\s/()+]+", title.lower()) if w],
}
cat_path = base / "catalog.json"
cat = json.loads(cat_path.read_text())
if any(e["id"] == fid for e in cat["elements"]):
    cat["elements"] = [entry if e["id"] == fid else e for e in cat["elements"]]
else:
    cat["elements"].append(entry)
cat_path.write_text(json.dumps(cat, ensure_ascii=False, indent=2))
sm_path = base / "slug_map.json"
sm = json.loads(sm_path.read_text())
sm = {k: v for k, v in sm.items() if v != fid}
sm[slug] = fid
sm_path.write_text(json.dumps(sm, ensure_ascii=False, indent=2))
print(f"{fid} {slug}: {len(terms)} bornes")
