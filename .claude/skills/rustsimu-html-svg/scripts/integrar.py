#!/usr/bin/env python3
"""Passa propostas A aprovadas para a biblioteca IEC do programa (simbolos/IEC).

    python3 revisao.py extrair <pasta> --html <comparador.html>
    python3 integrar.py <repo> <pasta> <código> [<código> ...]

Cada peça mantém o id e os nomes de ficheiro que já tem em `biblioteca.toml`; senão recebe os próximos.
Uma chave de várias posições traz também `<código>-A-2.svg`, `-3.svg`: ficam ao lado dos outros
dois, em `positions`, e o programa escolhe-os pela posição da simulação. O programa lê
`data-traco` (traço de base) para dar a cada forma a sua espessura e `data-aviso` para o que
fica vermelho. Não altera código Rust.
"""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from xml.sax.saxutils import escape, quoteattr

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "simbolos-rustsimu/scripts"))
from catalogo import guardar  # noqa: E402

NS = "{http://www.w3.org/2000/svg}"
TINTA, AVISO, BASE = "#111827", "#dc2626", "1.6"
KIND = {2: "contactor_contact", 3: "source", 5: "fuse", 6: "circuit_breaker", 7: "contactor_contact", 8: "thermal_contact"}
ESPECIAL = {
    **dict.fromkeys((2003, 2005, 2007), "disconnector"), 2009: "block",
    3012: "passive", 3016: "passive", 3017: "passive", 3020: "connector", 6007: "thermal_contact",
    **dict.fromkeys((*range(1050, 1053), *range(1080, 1083)), "passive"), **dict.fromkeys(range(1053, 1068), "load"),
    **dict.fromkeys((1056, 1061, 1062, 1063), "block"), **dict.fromkeys(range(1070, 1077), "relay_coil"),
    **dict.fromkeys(range(9040, 9044), "relay_coil"), 9044: "circuit_breaker", 9045: "circuit_breaker",
    **dict.fromkeys(range(7500, 7601), "limit_switch"), 7551: "block",
    **dict.fromkeys(range(9000, 9017), "relay_coil"), **dict.fromkeys((9008, 9009), "lamp"),
    **dict.fromkeys(range(9010, 9014), "load"),
    **dict.fromkeys((4011, 4012, 4015, 4016, 4017), "terminal"),
}
# `SymbolCategory::title()`.
GRUPO = {
    "PowerSupply": "Alimentações", "Fuses": "Fusíveis", "BreakersRelays": "Disjuntores/Térmicos",
    "ContactorsSwitches": "Contatores/Chaves", "Motors": "Motores", "PowerElectronics": "Potência / Drives",
    "ElectronicRelays": "Relés Eletrônicos", "AuxiliaryContacts": "Contatos NA/NC/Temp",
    "PushbuttonsActuators": "Botões/Acionamentos", "Detectors": "Detectores / Sensores",
    "CoilsTimersLamps": "Bobinas/Sinalização", "PneumaticActuators": "Atuadores Pneumáticos / Linear",
    "WiresConnections": "Cabos/Conexões", "Semiconductors": "Semicondutores",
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
    terms = [{"name": n, "x": float(t.get("cx")), "y": float(t.get("cy"))} for t, n in zip(ts, bornes)]
    return "\n".join(linhas), terms


def main():
    repo, pasta, codigos = Path(sys.argv[1]), Path(sys.argv[2]), [int(c) for c in sys.argv[3:]]
    src = repo / "crates/rustsimu-core/src/symbols"
    pecas, pecas_grupo = {}, {}
    for f in [src / "mod.rs", *sorted(src.glob("symbols_*.rs"))]:
        if "retired" in f.name:
            continue
        for m in re.finditer(r'tipo: (\d+),\s*category: [\w:]*?(\w+),\s*name: "([^"]+)"(?:(?!tipo: ).)*?pins: vec!\[((?:(?!tipo: ).)*?)\],\s*idle_cmds', f.read_text(), re.S):
            pecas[int(m[1])] = (m[3], re.findall(r'_pin\(\s*\d+,\s*"([^"]*)"', m[4]))
            pecas_grupo[int(m[1])] = m[2]
    for c in codigos:
        nome, bornes = pecas[c]
        fixo = pasta / f"{c}-A-fixo.svg"
        # Um desenho fixo leva um só ficheiro.
        estados = [fixo] if fixo.exists() else [pasta / f"{c}-A-{s}.svg" for s in "01"]
        posicoes = [f for s in range(2, 10) if (f := pasta / f"{c}-A-{s}.svg").exists()]
        textos = []
        for s, f in enumerate(estados + posicoes):
            txt, terms = adaptar(f, nome + (f" (Posição {s})" if posicoes else " (Ativo)" if s else ""), bornes)
            textos.append(txt)
        fid = guardar(repo, c, textos, terms, nome, ESPECIAL.get(c) or KIND.get(c // 1000), GRUPO[pecas_grupo[c]])
        print(f"{c}: {fid}, {len(textos)} desenhos")


if __name__ == "__main__":
    main()
