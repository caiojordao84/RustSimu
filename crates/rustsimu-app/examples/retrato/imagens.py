#!/usr/bin/env python3
"""As imagens dos README, nas quatro línguas: abre o programa num ecrã invisível e fotografa-o.

    SLINT_EMIT_DEBUG_INFO=1 cargo build --release -p rustsimu-app --features slint/mcp
    python3 crates/rustsimu-app/examples/retrato/imagens.py target/release/rustsimu-app [pasta] [imagem ...]

Sem pasta, ficam em Docs/imagens/<língua>/. Precisa do mesmo que `janelas.py`, de onde vem quem
conduz o programa. Para ver uma só, dá-se o nome dela no fim.
"""
import base64
import concurrent.futures
import pathlib
import subprocess
import sys
import time

from janelas import JANELA, RAIZ, Programa

# A língua do sistema e onde ficam, nela, os menus Ficheiro e Inserir.
LINGUAS = {
    "pt-PT": ("pt_PT", 30, 152),
    "pt-BR": ("pt_BR", 30, 152),
    "es": ("es_MX", 30, 152),
    "en": ("en_US", 22, 108),
}
ESTRELA = "Estrela triângulo com inversão de rotação.toml"
CICLO = "Ciclo Eletropneumático.json"
PRENSA = "Prensa Eletro-hidráulica.json"
MALHA = "Posição pneumática com carga.toml"


def botao_de(programa, tag):
    """O meio do botão que está na linha do comando `tag`, no painel da simulação."""
    elementos = programa.parado()
    linha = next(e for e in elementos if e[1] == tag)
    botoes = [e for e in elementos if e[0] == "Button" and e[3] > linha[3] and abs(e[4] + e[6] / 2 - linha[4] - 14) < 24]
    x, y, largura, altura = min(botoes, key=lambda e: e[3])[3:7]
    return round(x + largura / 2), round(y + altura / 2)


def simula(programa, *tags, espera=1.0):
    programa.xdo("key", "F5")
    time.sleep(1)
    for tag in tags:
        programa.clica(*botao_de(programa, tag))
    programa.xdo("mousemove", programa.largura - 1, programa.altura - 1)
    time.sleep(espera)


def menu(programa, x, y):
    programa.clica(x, 20)
    programa.clica(x + 40, y)
    time.sleep(0.6)


def arranque(programa, menus):
    simula(programa, "B1", espera=1.5)


def ciclo(programa, menus):
    # O seletor deixa o cilindro a avançar e a recuar sozinho.
    simula(programa, "-S3", espera=0.4)


def prensa(programa, menus):
    simula(programa, "-Q1", "-S1", "-S2", espera=1.5)


def malha(programa, menus):
    simula(programa, espera=4)


def blocos(programa, menus):
    menu(programa, menus[1], 125)
    programa.clica(300, 330)
    time.sleep(1)


def relatorios(programa, menus):
    menu(programa, menus[0], 431)
    # A lista de peças por aparelho.
    programa.clica(230, 277)
    time.sleep(1)


def editor(programa, menus):
    # O botão B1: com uma peça escolhida, o editor abre o símbolo dela.
    programa.clica(813, 361)
    menu(programa, menus[1], 495)
    time.sleep(1)


# Nome, projeto, tamanho, com a interface dos aparelhos, e o que se faz antes de fotografar.
IMAGENS = [
    ("app-claro", ESTRELA, "1280x800", False, arranque),
    ("app-escuro", ESTRELA, "1280x800", False, arranque),
    ("ar", CICLO, "1280x800", False, ciclo),
    ("malha", MALHA, "1280x800", False, malha),
    ("blocos", CICLO, "1280x800", False, blocos),
    ("relatorios", PRENSA, "1280x800", False, relatorios),
    ("editor", ESTRELA, "1280x800", False, editor),
    ("tablet", PRENSA, "1180x820", True, prensa),
    ("telefone", CICLO, "390x844", True, ciclo),
]


def tira(numero, binario, lingua, imagem, pasta):
    nome, projeto, tamanho, aparelho, prepara = imagem
    local, *menus = LINGUAS[lingua]
    tema = "escuro" if nome.endswith("-escuro") else "claro"
    programa = Programa(numero, binario, tamanho, aparelho, RAIZ / "Projetos" / projeto, pasta, local, tema)
    try:
        prepara(programa, menus)
        destino = pasta / lingua / f"{nome}.webp"
        destino.parent.mkdir(parents=True, exist_ok=True)
        for parte in programa.pede("take_screenshot", windowHandle=JANELA):
            if parte["type"] == "image":
                png = base64.b64decode(parte["data"])
                converte = ["magick", "png:-", "-define", "webp:lossless=true", "-define", "webp:method=6", str(destino)]
                subprocess.run(converte, input=png, check=True)
        return f"{lingua}/{nome}: {destino.stat().st_size // 1024} KB"
    except Exception as erro:  # uma que falhe não impede as outras
        return f"falhou {lingua}/{nome}: {erro!r}"
    finally:
        programa.fecha()


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    binario = pathlib.Path(sys.argv[1]).resolve()
    pasta = pathlib.Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else RAIZ / "Docs" / "imagens"
    so = sys.argv[3:]
    trabalhos = [(lingua, i) for lingua in LINGUAS for i in IMAGENS if not so or i[0] in so or f"{lingua}/{i[0]}" in so]
    with concurrent.futures.ThreadPoolExecutor(6) as equipa:
        feitas = [equipa.submit(tira, n, binario, lingua, i, pasta) for n, (lingua, i) in enumerate(trabalhos)]
        linhas = [feita.result() for feita in feitas]
    print("\n".join(linhas))
    sys.exit(any(linha.startswith("falhou") for linha in linhas))


main()
