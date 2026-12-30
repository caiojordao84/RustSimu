#!/usr/bin/env python3
"""Escreve o Lista.md a partir da Matriz.csv e da Paleta.csv, e confere as contas.

    python3 lista.py              escreve o Lista.md
    python3 lista.py --verificar  só confere; sai com erro se algo não bater certo
    python3 lista.py --publicar 0.0.4
                                  sai com erro se essa versão ainda não pode sair: a partir da
                                  0.0.4, só com todas as peças do âmbito dela provadas

O estado de cada peça muda-se na Matriz.csv (fichas) ou na Paleta.csv (peças nossas sem ficha).
"""
import csv
import re
import sys
from collections import Counter
from pathlib import Path

PASTA = Path(__file__).resolve().parent
LOTES = {
    "A": "Ar", "B": "Óleo", "C": "Rede elétrica com valores", "D": "Máquinas, comando e proteção",
    "E": "Sinais analógicos, controlo e proporcionais", "F": "Digital", "G": "GRAFCET",
    "H": "Variantes ANSI/NEMA", "I": "Folha, diagramas e ligações ao exterior",
}
PORTAS = ["Desenho", "Simulação", "Ajustes e falhas", "Integração", "Aprovação"]
# A versão a partir da qual as peças do âmbito têm de estar provadas (decisão 52).
COMPLETA = (0, 0, 4)
# O que entra na próxima versão, e o que fica para uma a seguir.
AGORA, DEPOIS = "0.0.4A", "0.0.x"
VALORES = {"Por fazer", "Feito", "Não se aplica"}


def ler(nome):
    with open(PASTA / nome, encoding="utf-8-sig", newline="") as f:
        return list(csv.DictReader(f, delimiter=";"))


def provada(x):
    return all(x[p] != "Por fazer" for p in PORTAS) and x["Teste"] not in ("", "—")


def erros(fichas, sem_ficha):
    for x in fichas + sem_ficha:
        nome = x.get("Ficha") or x["Tipo ou configuração"]
        if x["Lote"] not in LOTES:
            yield f"{nome}: lote desconhecido"
        if x["Versão"] not in (AGORA, DEPOIS):
            yield f"{nome}: versão desconhecida"
        if x["Versão"] == DEPOIS and provada(x):
            yield f"{nome}: provada, mas ainda marcada para a {DEPOIS}"
        for p in PORTAS:
            if x[p] not in VALORES:
                yield f"{nome}: valor desconhecido em {p}"
        if all(x[p] != "Por fazer" for p in PORTAS) and not provada(x):
            yield f"{nome}: tudo feito, mas sem o nome do teste"
    if len({x["Ficha"] for x in fichas}) != len(fichas):
        yield "há fichas repetidas"


def linha(x, codigo, nome, trabalho):
    feitas = sum(x[p] != "Por fazer" for p in PORTAS)
    marca = "x" if provada(x) else "~" if feitas else " "
    versao = f" · {DEPOIS}" if x["Versão"] == DEPOIS else ""
    return f"- [{marca}] {codigo} {nome} · **{x['Lote']}** · {trabalho} · {feitas}/{len(PORTAS)}{versao}"


def proprias():
    """As peças nossas com ficha escrita por nós."""
    return set(re.findall(r'<a id="(RS\d+)">', (PASTA / "Fichas-Proprias.md").read_text(encoding="utf-8")))


def texto(fichas, sem_ficha):
    s = ["# Lista de peças", "",
         "Escrita pelo `lista.py` a partir da `Matriz.csv` e da `Paleta.csv`: não se corrige à mão.",
         "O que cada marca exige está no [plano](README.md#quando-uma-peça-está-pronta).",
         f"Uma peça sem versão escrita é da {AGORA}; as outras dizem «{DEPOIS}» no fim da linha.", "",
         f"| Lote | Assunto | Fichas | Peças nossas sem ficha | Provadas | Na {AGORA} | Na {DEPOIS} |",
         "|---|---|---:|---:|---:|---:|---:|"]

    def contas(pecas):
        ficam = sum(x["Versão"] == DEPOIS for x in pecas)
        return sum(map(provada, pecas)), len(pecas) - ficam, ficam

    for l, nome in LOTES.items():
        a = [x for x in fichas if x["Lote"] == l]
        b = [x for x in sem_ficha if x["Lote"] == l]
        s.append(f"| {l} | {nome} | {len(a)} | {len(b)} | {' | '.join(map(str, contas(a + b)))} |")
    s.append(f"| | **Total** | **{len(fichas)}** | **{len(sem_ficha)}** | "
             + " | ".join(f"**{n}**" for n in contas(fichas + sem_ficha)) + " |")
    area = familia = None
    for x in fichas:
        if x["Área"] != area:
            area = x["Área"]
            s += ["", f"## {area}"]
        if (area, x["Família"]) != familia:
            familia = (area, x["Família"])
            ancora = re.search(r"/(p[\d_]+)_\d+\.html", x["URL"])[1]
            s += ["", f'<a id="{ancora}"></a>', f"### {x['Família']}", ""]
        f = x["Ficha"]
        s.append(linha(x, f"[{f}](Fichas.md#{f})", x["Componente FluidSIM"], x["Trabalho"]))
    s += ["", '<a id="sem-ficha"></a>', "## Peças nossas sem ficha", "",
          "Já estão na biblioteca, sem equivalente na coleção de referência. Provam-se como as outras.", ""]
    nossas = proprias()
    for x in sem_ficha:
        tipo = x["Tipo ou configuração"]
        ficha = f"RS{tipo}"
        codigo = f"[{ficha}](Fichas-Proprias.md#{ficha})" if ficha in nossas else f"`{tipo}`"
        s.append(linha(x, codigo, x["Nome"], "Provar"))
    return "\n".join(s) + "\n"


def por_publicar(versao, pecas):
    """O que impede esta versão de sair."""
    numeros = re.fullmatch(r"v?(\d+)\.(\d+)\.(\d+)([A-Za-z]|-.+)?", versao)
    if not numeros:
        return [f"versão desconhecida: «{versao}»"]
    if tuple(map(int, numeros.groups()[:3])) < COMPLETA:
        return []
    pecas = [x for x in pecas if x["Versão"] != DEPOIS]
    faltam = [x for x in pecas if not provada(x)]
    if not faltam:
        return []
    lotes = Counter(x["Lote"] for x in faltam)
    return [f"a {versao} não pode sair: faltam provar {len(faltam)} de {len(pecas)} peças",
            "por lote: " + ", ".join(f"{l} {n}" for l, n in sorted(lotes.items()))]


def main():
    fichas = ler("Matriz.csv")
    sem_ficha = [x for x in ler("Paleta.csv") if x["Relações FS"] == "—"]
    maus = list(erros(fichas, sem_ficha))
    novo = texto(fichas, sem_ficha)
    destino = PASTA / "Lista.md"
    publicar = "--publicar" in sys.argv
    if publicar:
        versao = sys.argv[sys.argv.index("--publicar") + 1:]
        maus += por_publicar(versao[0] if versao else "", fichas + sem_ficha)
    if publicar or "--verificar" in sys.argv:
        if not destino.exists() or destino.read_text(encoding="utf-8") != novo:
            maus.append("o Lista.md não corresponde aos .csv: correr o lista.py")
    elif not maus:
        destino.write_text(novo, encoding="utf-8")
    print("\n".join(maus) or f"certo: {len(fichas)} fichas e {len(sem_ficha)} peças sem ficha, "
          f"{sum(map(provada, fichas + sem_ficha))} provadas; "
          f"{sum(x['Versão'] == AGORA for x in fichas + sem_ficha)} na {AGORA}")
    print(dict(Counter(x["Trabalho"] for x in fichas)))
    return bool(maus)


if __name__ == "__main__":
    sys.exit(main())
