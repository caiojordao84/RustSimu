#!/usr/bin/env python3
"""Acrescenta uma seção de peças elétricas, de um ou dois estados, em uma cópia do modelo."""

import argparse, csv, html, json, re, tempfile
import xml.etree.ElementTree as ET
from pathlib import Path
from revisao import PADRAO, portos, exigir, conferir

ET.register_namespace("", "http://www.w3.org/2000/svg")


def lista(xs):
    exigir(all(isinstance(x, str) and x.strip() for x in xs), "Legenda ou nome vazio")
    return json.dumps(xs, ensure_ascii=False).replace("<", r"\u003c")


def carregar(pasta, code, bornes=None, fixo=False):
    with (pasta / f"{code}.tsv").open(encoding="utf-8") as arq:
        linhas = list(csv.reader(arq, delimiter="\t"))
    exigir(linhas[1][1] == code, "TSV de outro componente")
    pos = [(float(r[2]), float(r[3])) for r in linhas[4:]]
    nomes = [r[1] for r in linhas[4:]]
    # Sem "bornes", entradas em cima e saídas embaixo, em quantidades iguais. Com "bornes",
    # o manifesto dá o rótulo de cada campo editável e a ordem é a do catálogo (os bornes podem
    # estar todos embaixo, como no atuador linear, ou em cima, como num motor).
    n = sum(y == 0 for x, y in pos)
    exigir(
        (n > 0 or bornes is not None)
        # Todos os bornes em cima, como num motor, também pede "bornes". Um símbolo sem bornes,
        # como o intertravamento, traz "bornes": [].
        and (n < len(pos) or bornes is not None)
        and all(y >= 0 for x, y in pos)
        and len(set(pos)) == len(pos)
        and (
            len(pos) == 2 * n and all(y == 0 for x, y in pos[:n])
            if bornes is None
            else len(bornes) == len(pos)
        ),
        f"{code} precisa de um mapa de rótulos específico",
    )
    svgs = []
    for s in ("fixo",) if fixo else ("0", "1"):
        a = (pasta / f"{code}-A-{s}.svg").read_text(encoding="utf-8").strip()
        a = a[a.index("<svg ") :]
        proposta = ET.fromstring(a)
        exigir(
            [proposta.get(k) for k in ("data-code", "data-version", "data-state")]
            == [code, "A", None if fixo else s],
            code + " cabeçalho inválido",
        )
        exigir(
            [(float(t.get("cx")), float(t.get("cy"))) for t in portos(proposta)] == pos,
            code + " não coincide com o catálogo",
        )
        atual = ET.parse(pasta / f"{code}-{'0' if fixo else s}.svg").getroot()
        for e in list(atual):
            if e.tag.endswith("}title"):
                atual.remove(e)
        atual.attrib.update(
            {
                "data-code": code,
                **({} if fixo else {"data-state": s}),
                "data-version": "atual",
                "viewBox": proposta.attrib["viewBox"],
                "width": proposta.attrib["viewBox"].split()[2],
                "height": proposta.attrib["viewBox"].split()[3],
            }
        )
        for t in portos(atual):
            t.attrib.pop("data-label", None)
            t.set(
                "data-pin",
                str(pos.index((float(t.attrib["cx"]), float(t.attrib["cy"])))),
            )
        for e in atual.iter():
            if e.get("stroke") == "#111827":
                e.set("stroke", "currentColor")
            if e.get("fill") == "#000":
                e.set("fill", "currentColor")
        ET.indent(atual, space="  ")
        svgs.extend(
            [ET.tostring(atual, encoding="unicode").replace("#dc2626", "var(--red)"), a]
        )
    return nomes, svgs


def gerar(base, arq):
    info = json.loads(arq.read_text(encoding="utf-8"))
    slug = info["id"]
    exigir(
        re.fullmatch("[a-z][a-z0-9]{1,28}", slug), "Use uma chave simples em minúsculas"
    )
    src = base.read_text(encoding="utf-8")
    exigir(
        not re.search(r"\b" + slug + r"\b", src, re.I),
        "Use uma chave inédita, por exemplo aux7000",
    )
    nome = html.escape(info["titulo"])
    controle = html.escape(info["comando"])

    def substituir(a, b):
        nonlocal src
        exigir(src.count(a) == 1, "Formato do modelo mudou. Inspecione " + a[:60])
        src = src.replace(a, b, 1)

    def antes(a, b):
        substituir(a, b + "\n" + a)

    defs = {k: [] for k in ("defaults", "notes", "alternateNotes")}
    xml = []
    rotulos = []
    options = []
    ids = set()
    for grupo in info["grupos"]:
        # Um grupo de peças sem "ativo" tem um só desenho e nenhum comando de estado.
        fixos = {"ativo" not in p for p in grupo["pecas"]}
        exigir(len(fixos) == 1, "Separe peças fixas e de dois estados em grupos")
        fixo = fixos.pop()
        modo = "fixed" if fixo else slug + "Mode"
        options.append(
            f'      <optgroup label="{html.escape(grupo["nome"])}" data-mode="{modo}">'
        )
        for p in grupo["pecas"]:
            code = str(p["codigo"])
            exigir(
                code.isdigit() and code not in ids and f'value="{code}"' not in src,
                "Código inválido ou repetido " + code,
            )
            selected = "" if ids else " selected"
            ids.add(code)
            options.append(
                f'        <option value="{code}"{selected}>{code} · {html.escape(p["nome"])}</option>'
            )
            pins, blocos = carregar(arq.parent, code, p.get("bornes"), fixo)
            if p.get("bornes") is not None:
                rotulos.append(f"    {code}:{lista(p['bornes'])},")
            xml.extend(blocos)
            exigir(
                len(p["repouso"]) == 2 and (fixo or len(p["ativo"]) == 2),
                "Duas legendas por estado",
            )
            textos = [pins, p["repouso"]] + ([] if fixo else [p["ativo"]])
            for k, values in zip(defs, textos):
                defs[k].append(f"    {code}:{lista(values)},")
        options.append("      </optgroup>")
    exigir(ids, "Seção vazia")
    sub = src.split('id="rs-section">', 1)[1].split("</select>", 1)[0]
    substituir(
        sub,
        sub.replace(" selected>", ">")[:-4]
        + f'      <option value="{slug}" selected>{nome}</option>\n    ',
    )
    antes(
        '  <div class="rs-nav">',
        f'  <label class="form-label" hidden>Componente\n    <select class="form-select" id="rs-{slug}-part">\n'
        + "\n".join(options)
        + "\n    </select>\n  </label>",
    )
    antes(
        '  <label class="form-check form-switch"><input class="form-check-input" id="rs-power-grid" type="checkbox"><span class="form-check-label">Malha de 48 px</span></label>',
        f'  <label class="form-check form-switch" hidden><input class="form-check-input" id="rs-{slug}-toggle" type="checkbox"><span class="form-check-label">{controle}</span></label>',
    )
    antes("</template>", "\n".join(xml))
    substituir(
        "const parts = {", "const parts = {" + slug + ":find('#rs-" + slug + "-part'),"
    )
    substituir(
        "const modes = {",
        "const modes = {\n    " + slug + "Mode:find('#rs-" + slug + "-toggle'),",
    )
    if 'data-mode="fixed"' in src:
        src = src.replace("modes[mode].checked", "modes[mode]?.checked")
        src = src.replace("Number(mode !== 'active' && ", "Number(mode !== 'active' && !!")
        src = src.replace("&& !!!!", "&& !!")
    for k, linhas in defs.items():
        anchor = "  const " + k + " = {"
        substituir(anchor, anchor + "\n" + "\n".join(linhas))
    if rotulos:
        funcao = "  function pinField(i) {"
        mapa = "  const pinLabels = {"
        if mapa in src:
            substituir(mapa, mapa + "\n" + "\n".join(rotulos))
        else:
            substituir(
                funcao,
                mapa
                + "\n"
                + "\n".join(rotulos)
                + "\n  };\n"
                + funcao
                + "\n    if (pinLabels[code]) return pinLabels[code][i];",
            )
    src, n = re.subn(
        r"\? saved.section : '[a-z0-9]+';", f"? saved.section : '{slug}';", src
    )
    exigir(n == 1, "Revise restore()")
    return src.replace(
        " · Revisão dos símbolos do RustSimu",
        ", " + nome + " · Revisão dos símbolos do RustSimu",
        1,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifesto", type=Path)
    parser.add_argument("saida", type=Path)
    parser.add_argument("--base", type=Path, default=PADRAO)
    a = parser.parse_args()
    if a.saida.exists():
        parser.error("Escolha um arquivo novo. O original será preservado.")
    try:
        resultado = gerar(a.base, a.manifesto)
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / "rascunho.html"
            f.write_text(resultado, encoding="utf-8")
            conferir(f, a.base)
        with a.saida.open("x", encoding="utf-8") as arq:
            arq.write(resultado)
        print(a.saida)
    except (OSError, ValueError, KeyError, ET.ParseError) as e:
        parser.error(str(e))


if __name__ == "__main__":
    main()
