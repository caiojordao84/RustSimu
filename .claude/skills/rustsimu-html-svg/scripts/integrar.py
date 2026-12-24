#!/usr/bin/env python3
"""Passa propostas A aprovadas para symbols_qet/cade_native e para o catálogo.

    python3 revisao.py extrair <pasta> --html <comparador.html>
    python3 integrar.py <repo> <pasta> <código> [<código> ...]

Cada peça mantém o id que já tem em `svg_paths()` ou no catálogo; senão recebe o próximo livre.
Uma chave de várias posições traz também `<código>-A-2.svg`, `-3.svg`: ficam ao lado dos outros
dois, como estados do catálogo, e o programa escolhe-os pela posição da simulação. O programa lê
`data-traco` (traço de base) para dar a cada forma a sua espessura e `data-aviso` para o que
fica vermelho. Imprime os pares para `svg_paths()`. Não altera código Rust.
"""
import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from xml.sax.saxutils import escape, quoteattr

NS = "{http://www.w3.org/2000/svg}"
TINTA, AVISO, BASE = "#111827", "#dc2626", "1.6"
KIND = {2: "contactor_contact", 3: "source", 5: "fuse", 6: "circuit_breaker", 7: "contactor_contact", 8: "thermal_contact"}
ESPECIAL = {
    **dict.fromkeys((2003, 2005, 2007), "disconnector"), 2009: "block",
    3012: "passive", 3016: "passive", 3017: "passive", 3020: "connector", 6007: "thermal_contact",
    **dict.fromkeys(range(1050, 1053), "passive"), **dict.fromkeys(range(1053, 1068), "load"),
    **dict.fromkeys((1056, 1061, 1062, 1063), "block"), **dict.fromkeys(range(1070, 1077), "relay_coil"),
    **dict.fromkeys(range(9040, 9044), "relay_coil"), 9044: "circuit_breaker", 9045: "circuit_breaker",
    **dict.fromkeys(range(7500, 7601), "limit_switch"), 7551: "block",
    **dict.fromkeys(range(9000, 9017), "relay_coil"), **dict.fromkeys((9008, 9009), "lamp"),
    **dict.fromkeys(range(9010, 9014), "load"),
    **dict.fromkeys((4011, 4012, 4015, 4016, 4017), "terminal"),
}
GEOM = {
    "line": ("x1", "y1", "x2", "y2"), "rect": ("x", "y", "width", "height"),
    "circle": ("cx", "cy", "r"), "ellipse": ("cx", "cy", "rx", "ry"),
    "path": ("d",), "polyline": ("points",), "polygon": ("points",),
}


def formas(no, herdado):
    """Formas do desenho, com o traço e a cor herdados dos grupos já resolvidos."""
    for el in no:
        tag = el.tag.replace(NS, "")
        if tag == "defs" or "qet-terminal" in el.get("class", ""):
            continue
        h = {k: el.get(k, v) for k, v in herdado.items()}
        if tag == "g":
            yield from formas(el, h | {"aro": el.get("id", "").endswith("-Bezel")})
            continue
        if tag == "circle" and herdado.get("aro"):
            # O aro de um botão de painel não leva a cor da tecla: em arcos, o programa não o enche.
            x, y, raio = (float(el.get(k)) for k in GEOM["circle"])
            esp = f' stroke-width="{h["stroke-width"]}"' if h["stroke-width"] != BASE else ""
            for a, b in ((x - raio, x + raio), (x + raio, x - raio)):
                yield f'    <path d="M {a:g} {y:g} A {raio:g} {raio:g} 0 0 1 {b:g} {y:g}"{esp} />'
            continue
        if tag == "text" and el.get("data-texto") == "exato":
            # A letra e a fase de um motor. revisao.py já recusou qualquer outro texto.
            at = " ".join(f'{k}="{el.get(k)}"' for k in ("x", "y", "font-size"))
            yield f'    <text {at} data-texto="exato" fill="{TINTA}" stroke="none">{escape(el.text)}</text>'
            continue
        if tag not in GEOM:
            sys.exit(f"elemento por tratar: {tag}")
        aviso = herdado["stroke"] == "red" or el.get("fill") == "red" or h["stroke"] == "red"
        cor = AVISO if aviso else TINTA
        at = [f"{k}={quoteattr(el.get(k))}" for k in GEOM[tag]]
        cheio = el.get("fill") not in (None, "none")
        if cheio:
            at.append(f'fill="{AVISO if aviso else "#000"}"')
        if h["stroke"] == "none":
            at.append('stroke="none"')
        elif aviso:
            at.append(f'stroke="{cor}"')
        if h["stroke-width"] != BASE:
            at.append(f'stroke-width="{h["stroke-width"]}"')
        if h["stroke-dasharray"]:
            if tag not in ("line", "rect"):
                sys.exit("o programa só desenha tracejado em line e rect")
            at.append(f'stroke-dasharray="{h["stroke-dasharray"]}"')
        if aviso:
            at.append('data-aviso="1"')
        yield f"    <{tag} {' '.join(at)} />"


def adaptar(origem, titulo, bornes):
    raiz = ET.parse(origem).getroot()
    vb = raiz.get("viewBox").split()
    ini = {"stroke": "currentColor", "stroke-width": BASE, "stroke-dasharray": ""}
    ts = sorted((e for e in raiz.iter() if "qet-terminal" in e.get("class", "")), key=lambda e: int(e.get("data-pin")))
    if len(ts) != len(bornes):
        sys.exit(f"{origem.name}: {len(ts)} bornes no desenho e {len(bornes)} na peça")
    # A luz de uma lâmpada enche a lente: o X desenha-se depois, por cima dela.
    lampada = any(e.get("id", "").endswith("-Lens") for e in raiz.iter())
    linhas = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{vb[2]}" height="{vb[3]}" viewBox="{" ".join(vb)}" '
        f'data-generator="rustsimu-simbolos" data-standard="48px" data-traco="{BASE}"{' data-ordem="documento"' * lampada}>',
        f"  <title>{escape(titulo)}</title>",
        f'  <g stroke="{TINTA}" stroke-width="{BASE}" fill="none" stroke-linecap="round" stroke-linejoin="round">',
        *formas(raiz, ini),
        *(f'    <circle class="qet-terminal" cx="{t.get("cx")}" cy="{t.get("cy")}" r="4.0" fill="{AVISO}" stroke="none" data-label={quoteattr(n)} />'
          for t, n in zip(ts, bornes)),
        "  </g>", "</svg>", "",
    ]
    terms, vistos = [], {}
    for t, n in zip(ts, bornes):
        vistos[n] = vistos.get(n, 0) + 1
        nome = n if vistos[n] == 1 else f"{n}_{vistos[n]}"
        terms.append({"name": nome, "x": float(t.get("cx")), "y": float(t.get("cy")), "orientation": "n"})
    return "\n".join(linhas), [float(v) for v in vb], terms


def main():
    repo, pasta, codigos = Path(sys.argv[1]), Path(sys.argv[2]), [int(c) for c in sys.argv[3:]]
    src = repo / "crates/rustsimu-core/src"
    pecas = {}
    for f in sorted(src.glob("symbols*.rs")):
        if "retired" in f.name:
            continue
        for m in re.finditer(r'tipo: (\d+),\s*category: [^,]+,\s*name: "([^"]+)"(?:(?!tipo: ).)*?pins: vec!\[((?:(?!tipo: ).)*?)\],\s*idle_cmds', f.read_text(), re.S):
            pecas[int(m[1])] = (m[2], re.findall(r'_pin\(\s*\d+,\s*"([^"]*)"', m[3]))
    paths = dict(re.findall(r'\n            (\d+) => Some\(\(\s*"symbols_qet/cade_native/000-([0-9A-F]+)-0\.svg"', (src / "symbols.rs").read_text()))
    base = repo / "symbols_qet"
    cat, sm = (json.loads((base / n).read_text()) for n in ("catalog.json", "slug_map.json"))
    por_id = {e["id"]: e for e in cat["elements"]}
    livre = max(int(f.name[4:9], 16) for f in (base / "cade_native").glob("000-*-0.svg")) + 1
    for c in codigos:
        nome, bornes = pecas[c]
        fid = paths.get(str(c))
        novo = fid is None
        if novo:
            fid = max((e["id"] for e in cat["elements"] if e["slug"].startswith(f"{c:04d}_") and e["family"] == "cade_native"), default=None)
        if fid is None:
            fid, livre = f"{livre:05X}", livre + 1
        fixo = pasta / f"{c}-A-fixo.svg"
        estados = [fixo, fixo] if fixo.exists() else [pasta / f"{c}-A-{s}.svg" for s in "01"]
        # Um desenho fixo só leva o segundo ficheiro se a peça já o tinha.
        dois = estados[0] != estados[1] or (base / "cade_native" / f"000-{fid}-1.svg").exists()
        posicoes = [f for s in range(2, 10) if (f := pasta / f"{c}-A-{s}.svg").exists()]
        for s, f in enumerate(estados[: 1 + dois] + posicoes):
            txt, vb, terms = adaptar(f, nome + (f" (Posição {s})" if posicoes else " (Ativo)" if s else ""), bornes)
            (base / "cade_native" / f"000-{fid}-{s}.svg").write_text(txt)
        medidas = {"bbox": {"w": vb[2], "h": vb[3]}, "hotspot": {"x": -vb[0], "y": -vb[1]}, "terminals": terms}
        if fid in por_id:
            por_id[fid].update(medidas)
            if posicoes:
                por_id[fid]["states"] = [{"code": "0", "name": "repouso"}] + [
                    {"code": str(s), "name": f"posição {s}", "svg": f"000-{fid}-{s}.svg"} for s in range(1, 2 + len(posicoes))]
        else:
            slug = f"{c:04d}_" + re.sub(r"[()]", "", nome).replace("/", "-").replace(" ", "_").replace("+", "_").lower()
            sts = [{"code": "0", "name": "repouso"}] + [{"code": "1", "name": "ativo", "svg": f"000-{fid}-1.svg"}] * dois
            por_id[fid] = {
                "id": fid, "slug": slug, "category": "000", "family": "cade_native",
                "kind": ESPECIAL.get(c) or KIND[c // 1000], "name_pt": nome, "name_en": nome,
                "source": {"origin": "cade_native"}, "svg_base": f"000-{fid}-0.svg", "bbox": medidas["bbox"],
                "hotspot": medidas["hotspot"], "states": sts, "overlays": ["selected"], "terminals": terms,
                "tags": [str(c), "cade", "native"] + [w for w in re.split(r"[\s/()+]+", nome.lower()) if w],
            }
            cat["elements"].append(por_id[fid])
            sm[slug] = fid
        if novo:
            print(f'            {c} => Some((\n                "symbols_qet/cade_native/000-{fid}-0.svg",\n                "symbols_qet/cade_native/000-{fid}-{int(dois)}.svg",\n            )),')
    for n, d in (("catalog.json", cat), ("slug_map.json", sm)):
        (base / n).write_text(json.dumps(d, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
