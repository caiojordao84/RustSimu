#!/usr/bin/env python3
"""Inspeciona o formato estático do comparador elétrico e os arquivos de fluidos."""

from pathlib import Path
import argparse, json, math, re, shutil, subprocess, sys
import xml.etree.ElementTree as ET

PACOTE = Path(__file__).resolve().parents[1]
# Os desenhos de ar e de óleo são os que o programa compila: há uma só cópia, a do núcleo.
BASE = PACOTE.parents[2] / "crates" / "rustsimu-core" / "desenhos"
FLUIDOS = PACOTE.parents[2] / "Docs/Estilo-Valvulas-SVG/revisao-hidraulica-sensores.html"
PADRAO = PACOTE / "assets" / "revisao-alimentacoes.html"


def exigir(ok, msg):
    if not ok:
        raise ValueError(msg)


def portos(r):
    return [t for t in r.iter() if "qet-terminal" in t.get("class", "").split()]


def dados(t):
    return (
        float(t.get("cx")),
        float(t.get("cy")),
        float(t.get("r")),
        t.get("data-kind"),
        t.get("data-orientation"),
        t.get("data-name"),
        t.get("data-pin"),
    )


def unico(r, ref):
    ids = [t.get("id") for t in r.iter() if t.get("id")]
    exigir(len(ids) == len(set(ids)), f"{ref} contém IDs repetidos")
    x, y, w, h = map(float, r.get("viewBox", "").split())
    exigir(w > 0 and h > 0, f"{ref} sem área")
    for t in portos(r):
        a, b, raio, *_ = dados(t)
        exigir(
            raio == 4 and x + 4 <= a <= x + w - 4 and y + 4 <= b <= y + h - 4,
            f"{ref} borne fora do padrão em {a},{b}",
        )


def vetores(html):
    xmls = {}
    for xml in re.findall(r'<svg\b[^>]*\bdata-code="\d+"[^>]*>.*?</svg>', html, re.S):
        r = ET.fromstring(xml)
        chave = (
            r.attrib["data-code"],
            r.attrib["data-version"],
            r.get("data-state", "fixo"),
        )
        exigir(chave not in xmls, f"Vetor duplicado {chave}")
        exigir(
            chave[1] in ("A", "atual") and chave[2] in ("fixo", "0", "1"),
            f"Variante inválida {chave}",
        )
        xmls[chave] = xml
    exigir(xmls, "Sem vetores. Use o comparador elétrico, não o de fluidos.")
    return xmls


MARCAS_DE_MOTOR = {
    **dict.fromkeys((1000, 1001, 1004), ("M", "3~")),
    **dict.fromkeys((1002, 1008), ("M", "1~")),
    1003: ("M", "D 3~"),
    1005: ("2M", "3~"),
    **dict.fromkeys((1006, 1007), ("M",)),
    1010: ("M", "1/3~"),
    **dict.fromkeys((1011, 1012), ("MPP",)),
}


def sem_marca_de_motor(code, xml):
    """Tira a letra e a fase de um motor, uma vez cada. São o símbolo, não o nome de um borne."""
    for marca in MARCAS_DE_MOTOR.get(int(code), ()):
        xml = re.sub(
            r'<text\b[^>]*\bdata-texto="exato"[^>]*>' + re.escape(marca) + "</text>",
            "",
            xml,
            count=1,
        )
    return xml


def conferir(f, anterior=None):
    html = f.read_text(encoding="utf-8")
    xmls = vetores(html)
    if anterior:
        for key, xml in vetores(anterior.read_text(encoding="utf-8")).items():
            exigir(xmls.get(key) == xml, f"Vetor anterior modificado {key}")
    options = re.findall(r'<option\b[^>]*value="(\d+)"', html)
    exigir(
        len(options) == len(set(options)) and set(options) == {k[0] for k in xmls},
        "Seletor e catálogo divergem",
    )

    def mapa(key):
        bloco = html.split("const " + key + " = {", 1)[1].split("};", 1)[0]
        linhas = re.findall(r"^\s*(\d+):\s*(\[.*\]),?\s*$", bloco, re.M)
        exigir(len(linhas) == len(dict(linhas)), "Código repetido em " + key)
        return dict(linhas)

    prop = mapa("defaults")
    estados = {k[0] for k in xmls if k[1] == "A" and k[2] == "1"}
    exigir(
        set(prop) == set(options) == set(mapa("notes")),
        "Faltam nomes ou legendas iniciais",
    )
    exigir(
        estados == set(mapa("alternateNotes")),
        "Legendas de estado e SVGs não coincidem",
    )
    for code in options:
        nomes = json.loads(prop[code])
        conjunto = {}
        quadro = None
        for ver in ("atual", "A"):
            keys = {k[2] for k in xmls if k[:2] == (code, ver)}
            exigir(
                keys == {"fixo"} or (keys == {"0", "1"} and code in estados),
                f"Estados incompletos {code} {ver}",
            )
            for s in sorted(keys):
                ref = (code, ver, s)
                r = ET.fromstring(xmls[ref])
                caixa = tuple(map(float, r.get("viewBox", "").split()))
                if quadro is None:
                    quadro = caixa
                exigir(
                    len(caixa) == 4 and quadro == caixa,
                    f"Enquadramento divergente {ref}",
                )
                ts = portos(r)
                coord = {}
                for i, t in enumerate(ts):
                    ix = int(t.get("data-pin", str(i)))
                    exigir(ix not in coord, f"Índice duplicado {ref}")
                    coord[ix] = dados(t)[:2]
                n = 3 if code == "3020" and ver == "atual" else len(nomes)
                exigir(
                    sorted(coord) == list(range(n)) and len(set(coord.values())) == n,
                    f"Pinos incoerentes {ref}",
                )
                exigir(coord == conjunto.setdefault(ver, coord), f"Bornes móveis {ref}")
                if ver != "A":
                    continue
                unico(r, ref)
                exigir(
                    r.get("data-generator") == "rustsimu-simbolos"
                    and r.get("data-standard") == "48px",
                    f"Escala {ref}",
                )
                exigir(r.find(".//{*}style") is not None, f"CSS ausente {ref}")
                exigir(
                    not re.search(
                        r"<(text|tspan|use|script|image|foreignObject)\b|\b(transform|data-label)=",
                        sem_marca_de_motor(code, xmls[ref]),
                    ),
                    f"Elemento incompatível com o perfil elétrico {ref}",
                )
                for i, t in enumerate(ts):
                    exigir(
                        t.get("data-pin") == str(i)
                        and t.get("data-kind") == "electric"
                        and t.get("data-orientation") in ("n", "s", "e", "w"),
                        f"Metadados ou ordem incorretos {ref}",
                    )
                    exigir(
                        all(v % 24 == 0 for v in coord[i]), f"Fora da subgrade {ref}"
                    )
                if code in (
                    "5001",
                    "5004",
                    "5006",
                    "5009",
                    "6001",
                    "6004",
                    "6011",
                    "6012",
                ):
                    g = r.find(f'.//{{*}}g[@id="rs{code}-{s}-Neutral"]')
                    exigir(
                        g is not None
                        and len(g) > 0
                        and all(e.tag.endswith("}line") for e in g),
                        f"Proteção desenhada em N {ref}",
                    )
                    x = coord[nomes.index("N")][0]
                    exigir(float(g[0].attrib["x1"]) == x, f"Polo N errado {ref}")
                    if code in ("5001", "5004"):
                        exigir(
                            len(g) == 1 and dados_linha(g[0]) == (x, 4, x, 92),
                            f"N interrompido {ref}",
                        )
                if code == "7000":
                    contato_7000(r, s)
                if code == "3012":
                    exigir(
                        len(r.findall(".//{*}circle")) == 6,
                        f"Esperados quatro bornes e dois enrolamentos {ref}",
                    )
        for i, p in conjunto["atual"].items():
            exigir(
                conjunto["A"].get(i) == p, f"Deslocamento de borne {code} índice {i}"
            )
    if shutil.which("node"):
        js = re.findall(r"<script>(.*?)</script>", html, re.S)
        exigir(len(js) == 1, "Esperado um script no comparador elétrico")
        subprocess.run(["node", "--check"], input=js[0], text=True, check=True)
    else:
        print("Node ausente. Sintaxe JS não testada.", file=sys.stderr)
    print(
        f"{len(options)} componentes, {len(xmls)} SVGs, {len(estados)} componentes de dois estados."
    )
    return xmls


def dados_linha(t):
    return tuple(float(t.attrib[k]) for k in ("x1", "y1", "x2", "y2"))


def contato_7000(r, estado):
    """No exercício NA a lâmina cruza a barra somente quando acionada."""

    def segmentos(grupo):
        return [
            dados_linha(linha)
            for linha in r.findall(
                f'.//{{*}}g[@id="rs7000-{estado}-{grupo}"]/{{*}}line'
            )
        ]

    exigir(estado in ("0", "1"), "7000 precisa de repouso e acionamento")
    fixos = segmentos("Fixed")
    exigir(
        set(fixos) == {(0, 4, 0, 34), (0, 34, 21, 34), (0, 72, 0, 92)}
        and len(fixos) == 3,
        "7000 precisa da barra horizontal e das hastes fixas",
    )
    moveis = segmentos("Blade")
    exigir(len(moveis) == 1, "7000 precisa de uma lâmina")
    x, y, a, b = moveis[0]
    exigir(
        (x, y) == (0, 72) and a != x and b < 34,
        "7000 precisa da lâmina inclinada com ponta acima da barra",
    )
    exigir(
        math.isclose(math.hypot(a - x, b - y), 48, abs_tol=0.001),
        "Comprimento incorreto da lâmina do 7000",
    )
    intersecao = x + (a - x) * (34 - y) / (b - y)
    exigir(
        (intersecao < 0 if estado == "0" else 0 < intersecao < 21),
        "7000 deve cruzar a barra apenas no fechamento",
    )


def fluidos(pasta):
    # Deslocamentos dos croquis históricos. Não aceitar translação no SVG de produção.
    desloc = {
        "double_rod_cylinder": -80,
        "valve_3-2_push-button": -48,
        "valve_5-2_solenoid": -72,
    }
    files = list(pasta.rglob("*.svg"))
    exigir(files, "Pasta sem SVGs")
    pares = 0
    for f in files:
        r = ET.parse(f).getroot()
        unico(r, f.name)
        if f.name.endswith("_rest.svg") and f.name[:-9] not in (
            "hydraulic_flow_control",
            "hydraulic_reservoir",
            "air_pressure_gauge",
            "hydraulic_pressure_gauge",
        ):
            exigir(
                f.with_name(f.name[:-9] + "_act.svg").is_file(),
                f"Falta o estado atuado de {f.name}. Se o símbolo for estático, registre a exceção.",
            )
        if not f.name.endswith("_act.svg"):
            continue
        stem = f.name[:-8]
        off = ET.parse(f.with_name(stem + "_rest.svg")).getroot()
        a, b = [[dados(x) for x in portos(rr)] for rr in (r, off)]
        if a != b:
            dx = desloc.get(stem)
            exigir(
                dx is not None
                and len(a) == len(b)
                and all(
                    abs(x[0] - y[0] - dx) < 0.001 and x[1:] == y[1:]
                    for x, y in zip(a, b)
                ),
                f"Bornes divergem em {stem}",
            )
            print(f"Croqui {stem} deslocado em {dx} px. Compare pela âncora.")
        pares += 1
    print(f"{len(files)} SVGs externos, {pares} pares conferidos.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    cmd = parser.add_subparsers(dest="acao", required=True)
    for acao in ("verificar", "extrair"):
        sub = cmd.add_parser(acao)
        sub.add_argument("--html", type=Path, default=PADRAO)
        if acao == "verificar":
            sub.add_argument(
                "--base",
                type=Path,
                help="exige que os blocos anteriores estejam intactos",
            )
        else:
            sub.add_argument("pasta", type=Path, help="pasta nova para os SVGs")
    cmd.add_parser("fluidos").add_argument("pasta", nargs="?", type=Path, default=BASE)
    args = parser.parse_args()
    if args.acao == "fluidos":
        return fluidos(args.pasta)
    xmls = conferir(args.html, getattr(args, "base", None))
    if args.acao == "extrair":
        args.pasta.mkdir(parents=True, exist_ok=False)
        for key, xml in xmls.items():
            (args.pasta / ("-".join(key) + ".svg")).write_text(
                xml + "\n", encoding="utf-8"
            )


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, ET.ParseError) as err:
        sys.exit(str(err))
