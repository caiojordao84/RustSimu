#!/usr/bin/env python3
"""Põe o desenho de uma peça nossa na biblioteca IEC do programa (simbolos/IEC).

    python3 catalogo.py <tipo> <pasta>                    # a peça já lá está: troca os desenhos
    python3 catalogo.py <tipo> <pasta> <kind> "<grupo>"   # peça nova
    ex.: python3 catalogo.py 6003 /tmp/rascunho

Lê <tipo>-0.svg (repouso) e, se existirem, <tipo>-1.svg (acionado), -2.svg… (as outras posições
de uma seletora). Escreve os .svg com o nome que a peça tem na biblioteca e a entrada dela em
simbolos/IEC/biblioteca.toml. O id e o slug de uma peça não mudam: os projetos guardam-nos.
Os testes de crates/rustsimu-core/src/symbols/canonical/tests.rs conferem o resultado.
"""
import json
import re
import subprocess
import sys
import tomllib
import unicodedata
from pathlib import Path

# Valores aceites por `CanonicalKind` (canonical.rs); outro valor parte a leitura da biblioteca.
KINDS = """block circuit_breaker connector contactor_contact directional_valve disconnector
emergency_stop fuse lamp latching_switch limit_switch load momentary_button motor passive
pneumatic_cylinder pneumatic_exhaust pneumatic_source pressure_logic_valve pressure_switch
relay_coil selector_switch source terminal thermal_contact""".split()
CAMPOS = ("id", "name", "group", "like", "kind", "slug", "drawing", "active")


def _texto(v):
    return json.dumps(v, ensure_ascii=False)


def _entrada(s):
    linhas = ["[[symbols]]"] + [f"{c} = {_texto(s[c])}" for c in CAMPOS if s.get(c)]
    if s.get("positions"):
        linhas.append(f"positions = [{', '.join(map(_texto, s['positions']))}]")
    if s["terminals"]:
        bornes = [f"    {{ name = {_texto(b['name'])}, x = {b['x']:g}, y = {b['y']:g} }}," for b in s["terminals"]]
        linhas += ["terminals = [", *bornes, "]"]
    return "\n".join(linhas) + "\n"


def guardar(repo, tipo, desenhos, bornes, nome=None, kind=None, grupo=None):
    """Guarda os `desenhos` (texto dos .svg, por estado) da peça `tipo`. Dá o id dela."""
    pasta = Path(repo) / "simbolos/IEC"
    lista = pasta / "biblioteca.toml"
    cabeca, *entradas = lista.read_text(encoding="utf-8").split("[[symbols]]\n")
    simbolos = tomllib.loads(lista.read_text(encoding="utf-8"))["symbols"]
    codigo = f"t{tipo}"
    lugar = next((i for i, s in enumerate(simbolos) if s["like"] == codigo), None)
    if lugar is None:
        if kind not in KINDS or not nome or not grupo:
            sys.exit(f"{tipo} é nova: diz o kind ({' '.join(KINDS)}) e o grupo")
        # O id é de um só símbolo nas duas bibliotecas.
        ids = [s["id"] for f in pasta.parent.glob("*/biblioteca.toml") for s in tomllib.loads(f.read_text(encoding="utf-8"))["symbols"]]
        limpo = re.sub(r"[()]", "", nome).replace("/", "-").replace(" ", "_").replace("+", "_").lower()
        simples = unicodedata.normalize("NFKD", nome.lower()).encode("ascii", "ignore").decode()
        s = {"id": f"{max(int(i, 16) for i in ids) + 1:05X}", "name": nome, "group": grupo, "like": codigo, "kind": kind,
             "slug": f"{tipo:04d}_{limpo}", "drawing": f"{tipo}-{re.sub(r'[^a-z0-9]+', '-', simples).strip('-')[:60].strip('-')}.svg"}
        # Pela ordem dos tipos, como as outras.
        lugar = next((i for i, o in enumerate(simbolos) if int(o["like"][1:]) > tipo), len(simbolos))
        entradas.insert(lugar, "")
    else:
        s = simbolos[lugar]
    antigos = [f for f in [s.get("active"), *s.get("positions", [])] if f]
    base = s["drawing"].removesuffix(".svg")
    nomes = [s["drawing"]] + [f"{base}-{i}.svg" for i in range(1, len(desenhos))]
    s |= {"active": nomes[1] if len(nomes) > 1 else "", "positions": nomes[2:], "terminals": bornes}
    for ficheiro, texto in zip(nomes, desenhos):
        (pasta / ficheiro).write_text(texto, encoding="utf-8")
    for ficheiro in set(antigos) - set(nomes):
        (pasta / ficheiro).unlink()
    entradas[lugar] = _entrada(s).removeprefix("[[symbols]]\n")
    entradas = [e.rstrip("\n") + "\n" for e in entradas]
    lista.write_text(cabeca + "[[symbols]]\n" + "\n[[symbols]]\n".join(entradas), encoding="utf-8")
    return s["id"]


def main():
    if len(sys.argv) not in (3, 5):
        sys.exit(__doc__)
    tipo, pasta = int(sys.argv[1]), Path(sys.argv[2])
    kind, grupo = sys.argv[3:] or (None, None)
    repo = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
    desenhos = []
    while (f := pasta / f"{tipo}-{len(desenhos)}.svg").exists():
        desenhos.append(f.read_text(encoding="utf-8"))
    if not desenhos:
        sys.exit(f"não há {tipo}-0.svg em {pasta}")
    titulo = re.search(r"<title>(.*?)</title>", desenhos[0]).group(1)
    bornes = [
        {"name": m.group(3), "x": float(m.group(1)), "y": float(m.group(2))}
        for m in re.finditer(r'class="qet-terminal" cx="([-\d.]+)" cy="([-\d.]+)"[^>]*data-label="([^"]*)"', desenhos[0])
    ]
    fid = guardar(repo, tipo, desenhos, bornes, titulo, kind, grupo)
    print(f"{fid} {tipo}: {len(desenhos)} desenhos, {len(bornes)} bornes")


if __name__ == "__main__":
    main()
