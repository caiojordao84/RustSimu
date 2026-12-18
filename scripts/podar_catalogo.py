#!/usr/bin/env python3
"""Remove do catálogo `symbols_qet` o que está fora do âmbito do RustSimu.

Ficam: famílias elétrica, pneumática, hidráulica e nativa, só com peças que têm bornes.
Na dúvida sobre um fabricante, a peça fica. Sem argumentos apenas mostra o que faria;
com `--aplicar` apaga os SVG e regrava `catalog.json` e `slug_map.json`.
"""

import collections
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LIB = ROOT / "symbols_qet"
FAMILIES = {"electric", "pneumatic", "hydraulic", "cade_native"}

# Fabricantes ou subpastas de CLP, redes, domótica, climatização, IHM, hobby e energia solar.
OUT_OF_SCOPE = """
allen_bradley/1734 april beckhoff/01_schematic/bus_terminals beckhoff/01_schematic/ethercat_boxes
beckhoff/01_schematic/ethercat_terminals beckhoff/01_schematic/ipc beckhoff/02_front brainboxes bwo
calec campbell chisage circuit-microsens d-link delta/input_output_cards eliwel ewon fibaro gce grove
guitar johnson_controls kinco knx litecom loxone lucid lunatone mdt mesa network onn-m4t pic pinball
pro-face qubino raspberry satchwell sauter schneider_electric/90_tac_xenta shelly
siemens/02_human_machine_interface siemens/05_bus_topology siemens/80_building_management teltonika
trendnet turck vaillant vcelink victron viessmann vipa wago/01_schematic/0750_io_750
wago/01_schematic/0750_io_750_xtr wago/01_schematic/0752_edge wago/01_schematic/0753_io_753
wago/01_schematic/0852_network weidmuller/01_schematic/uremote weintek westermo wit zyxel
""".split()
# CLPs soltos em pastas que, no resto, ficam.
PLC_NAME = re.compile(r"6es[57]|micro8\d\d|^750-|delta_ax3|akcc[ _]?550", re.I)


def keep(el, path, used_by_code):
    if el["family"] not in FAMILIES:
        return False
    if el["family"] == "cade_native" or el["id"] in used_by_code:
        return True
    if not el["terminals"] or el["kind"] == "block" or "/98_graphics/" in path + "/":
        return False
    prefix = "electric/20_manufacturers_articles/"
    if path.startswith(prefix):
        rest = path[len(prefix):] + "/"
        if any(rest.startswith(p + "/") for p in OUT_OF_SCOPE):
            return False
        return not (PLC_NAME.search(el["slug"]) or PLC_NAME.search(el["name_en"]))
    return True


def main():
    catalog = json.loads((LIB / "catalog.json").read_text())
    paths = {(c["family"], c["code"]): c["path"] for c in catalog["categories"]}
    source = "\n".join(f.read_text() for f in (ROOT / "src").rglob("*.rs"))
    used = set(re.findall(r'"([0-9A-F]{5})"', source))
    used |= set(re.findall(r"symbols_qet/\w+/\w{3}-([0-9A-F]{5})-", source))

    kept = [
        e for e in catalog["elements"]
        if keep(e, paths[(e["family"], e["category"])], used)
    ]
    kept_ids = {e["id"] for e in kept}
    used_paths = {paths[(e["family"], e["category"])] for e in kept}
    # Mantém também as pastas-mãe das categorias que sobram.
    categories = [
        c for c in catalog["categories"]
        if any(p == c["path"] or p.startswith(c["path"] + "/") for p in used_paths)
    ]
    files = [
        f for f in LIB.rglob("*.svg")
        if (m := re.match(r"\w{3}-([0-9A-F]{5})-", f.name)) and m.group(1) not in kept_ids
    ]
    print("peças:", len(catalog["elements"]), "->", len(kept))
    print("por família:", dict(collections.Counter(e["family"] for e in kept)))
    print("categorias:", len(catalog["categories"]), "->", len(categories))
    print("SVG a apagar:", len(files))
    if "--aplicar" not in sys.argv:
        return

    for f in files:
        f.unlink()
    for d in sorted((d for d in LIB.rglob("*") if d.is_dir()), reverse=True):
        if not any(d.iterdir()):
            d.rmdir()
    catalog["elements"], catalog["categories"] = kept, categories
    catalog["source"]["path"] = "symbols_qet"
    (LIB / "catalog.json").write_text(json.dumps(catalog, ensure_ascii=False, indent=2))
    slug_map = json.loads((LIB / "slug_map.json").read_text())
    slug_map = {k: v for k, v in slug_map.items() if v in kept_ids}
    (LIB / "slug_map.json").write_text(json.dumps(slug_map, ensure_ascii=False, indent=2))


main()
