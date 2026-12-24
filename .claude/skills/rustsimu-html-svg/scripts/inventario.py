#!/usr/bin/env python3
"""Gera o índice Markdown dos arquivos desta edição na saída padrão."""

import ast
import html
import re
from collections import defaultdict
from revisao import BASE, PADRAO, vetores

data = PADRAO.read_text(encoding="utf-8")
xmls = vetores(data)
hyd = (BASE / "revisao-hidraulica-sensores.html").read_text(encoding="utf-8")
archive = BASE.parent / "estudos"


def table(name):
    lines = data.split("const " + name + " = {", 1)[1].split("};", 1)[0]
    return {
        k: ast.literal_eval(v)
        for k, v in re.findall(r"^\s*(\d+):\s*(\[.*\]),?\s*$", lines, re.M)
    }


def clean(s):
    return html.unescape(s).replace("|", r"\|").strip()


pins = table("defaults")
initial = table("notes")
other = table("alternateNotes")
print("""# Inventário da edição distribuída

[Início](../SKILL.md) · [Guia](../HANDOUT.md) · [Oficina](oficina.md) · [Decisões](decisoes.md) · [Fontes](fontes.md)

Esta é uma fotografia dos ativos de trabalho. Consulte a versão mais recente do projeto antes de substituir qualquer arquivo. Os nomes abaixo pertencem às propriedades ou à interface. Os identificadores de via hidráulica e pneumática seguem a convenção específica da peça.

## Comparador elétrico

Abra [Alimentações, Fusíveis e Disjuntores](../assets/Estilo-Valvulas-SVG/revisao-alimentacoes.html). A ordem dos bornes é a do vetor de propriedades, começando pelo índice 0. Em 3020 a proposta acrescenta três saídas. As duas últimas colunas explicam a mudança de desenho em cada posição. Um traço na última coluna indica que a geometria A é fixa.
""")
print(
    f"{len(pins)} peças, {len(xmls)} desenhos, dos quais {sum(k[1] == 'A' for k in xmls)} propostas. Há {len(other)} peças com mudança de geometria ou indicação gráfica no estado alternativo."
)
for group, body in re.findall(
    r'<optgroup label="([^"]*)"[^>]*>(.*?)</optgroup>', data, re.S
):
    print("\n### " + clean(group) + "\n")
    print("| Código e peça | Bornes em ordem | Atual → A | Alternativa em A |")
    print("|---|---|---|---|")
    for code, name in re.findall(r'<option value="(\d+)"[^>]*>([^<]+)</option>', body):
        print(
            "|",
            clean(name),
            "|",
            clean(" · ".join(pins[code])),
            "|",
            clean(" → ".join(initial[code])),
            "|",
            clean(other.get(code, ["", "—"])[1]),
            "|",
        )
print("""
## Hidráulica, sensores e medição

Abra o [comparador de fluidos](../assets/Estilo-Valvulas-SVG/revisao-hidraulica-sensores.html). Os nomes dos arquivos são os do acervo editável. Veja os pares de cada família no índice abaixo.

| Código | Peça | Base do nome de arquivo |
|---|---|---|""")
for code, name, stem in re.findall(
    r"\{code:'([^']+)', name:'([^']+)', file:'([^']+)'", hyd
):
    assert list(BASE.rglob(stem + "_rest.svg")), stem
    print(f"| {code} | {name} | `{stem}` |")
print("""
## Estudos anteriores

As três páginas preservam investigações e alternativas anteriores em invólucros locais. Consulte o histórico para entender tangência, folgas, articulações e estados. A versão atual dos SVGs da pasta seguinte e o catálogo têm prioridade para continuar o desenho. O contato auxiliar da [aula 7000](../assets/exercicio-7000/secao.json) está fora das páginas de produção.""")
for arq, title in [
    ("fontes-ar", "Fontes de ar"),
    ("pneumatica", "Válvulas de ar"),
    ("motores", "Motores e conjuntos"),
]:
    f = archive / f"revisao-{arq}.html"
    print(f"\n### [{title}](../assets/estudos/{f.name})\n")
    reg = (
        r'<button [^>]*value="([A-Z0-9]+)"[^>]*>([^<]+)</button>'
        if arq == "fontes-ar"
        else r'<option value="([A-Z0-9]{3,})"[^>]*>([^<]+)</option>'
    )
    for code, label in re.findall(reg, f.read_text(encoding="utf-8")):
        print(f"- {code} · {clean(label).removeprefix(code + ' · ')}")
print("""
## SVGs editáveis

Os links abrem os arquivos originais. A coluna de repouso identifica o sufixo do arquivo. Um desenho único pode representar o centro, uma folha de referência ou uma geometria sem par. Em válvulas lógicas, a direção de passagem é mais informativa que a palavra repouso.""")
files = sorted(BASE.rglob("*.svg"))
grouped = defaultdict(dict)
for f in files:
    stem = re.sub(r"_(rest|act)$", "", f.stem)
    grouped[(f.parent, stem)][f.stem[len(stem) :]] = f
print(
    f"\n{len(files)} arquivos, {sum('_act' in v and '_rest' in v for v in grouped.values())} pares com sufixos rest e act."
)
last = None
for (folder, stem), vs in grouped.items():
    if folder != last:
        last = folder
        print(
            "\n### " + ("Diretório principal" if folder == BASE else folder.name) + "\n"
        )
        print("| Nome-base | Repouso | Atuado | Único ou centro |\n|---|---|---|---|")
    links = [
        f"[{label}](../assets/Estilo-Valvulas-SVG/{vs[key].relative_to(BASE).as_posix()})"
        if key in vs
        else "—"
        for key, label in [("_rest", "rest"), ("_act", "act"), ("", "abrir")]
    ]
    print("| `" + stem + "` | " + " | ".join(links) + " |")
print("""
## Circuitos históricos e continuidade

Use cópias de [gerador de vácuo](../assets/circuitos/gerador-vacuo.toml), [ventosa integrada](../assets/circuitos/ventosa-10507.toml), [motor reversível](../assets/circuitos/motor-pneumatico-10509.toml) e [motores simples](../assets/circuitos/motores-par2-hmoto.toml) para recuperar a intenção de ensaio. As versões antigas de 10507 e 10509 podem anteceder a pinagem atual. Reconstrua as conexões conforme o catálogo e confira os testes de referência antes de avaliar o resultado. Esses arquivos não constituem prova de regressão na versão atual.

Para atualizar este índice depois de rever os arquivos do pacote, gere uma cópia com `python3 scripts/inventario.py > inventario-novo.md`, compare os totais e substitua somente o conteúdo de `references/inventario.md` após revisar as diferenças. Os caminhos relativos são calculados para a pasta references.
""")
