#!/usr/bin/env python3
"""As janelas do programa: abre-as uma a uma num ecrã invisível e compara-as com as de antes.

    SLINT_EMIT_DEBUG_INFO=1 cargo build --release -p rustsimu-app --features slint/mcp
    python3 crates/rustsimu-app/examples/retrato/janelas.py tirar .retrato target/release/rustsimu-app
    python3 crates/rustsimu-app/examples/retrato/janelas.py comparar .retrato target/release/rustsimu-app

De cada uma guarda os elementos que se leem (o que são, o texto, o sítio e o tamanho) e a imagem.
Precisa de Linux com Xvfb, xdotool e ImageMagick. Cada corrida usa uma pasta pessoal vazia: não
mexe nas preferências nem nos ficheiros de quem a corre.
"""
import base64
import concurrent.futures
import datetime
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request

RAIZ = pathlib.Path(__file__).resolve().parents[4]
HOJE = datetime.date.today().strftime("%d/%m/%Y")
# O tempo de desenhar a folha, na barra de baixo: nunca é igual.
MEDIDA = re.compile(r"(\d+ img/s · )?(folha )?[\d.]+ ms.*")
# O cursor de um campo de texto pisca: até tantos pontos, a imagem é a mesma.
CURSOR = 40
JANELA = {"index": "1", "generation": "1"}
PROJETO = "Ciclo Eletropneumático.json"

# Onde está cada menu na barra e, em cada um, a altura dos comandos que abrem uma janela.
MENUS = {"ficheiro": 30, "editar": 95, "inserir": 152, "folha": 207, "simular": 263, "ver": 320, "ajuda": 372}
COMANDOS = [
    ("ficheiro", 335, "exportar"), ("ficheiro", 431, "relatorios"), ("ficheiro", 463, "artigos"),
    ("ficheiro", 495, "pre-visualizar"), ("ficheiro", 527, "imprimir"), ("ficheiro", 568, "projeto"),
    ("editar", 440, "referencias"), ("editar", 472, "verificar"), ("editar", 504, "numerar"),
    ("inserir", 125, "blocos"), ("inserir", 463, "bibliotecas"), ("inserir", 495, "editor-de-simbolos"),
    ("folha", 125, "local-e-funcao"), ("folha", 366, "legendas"), ("folha", 398, "propriedades-da-folha"),
    ("ver", 874, "cores-dos-condutores"), ("ver", 906, "definicoes"), ("ajuda", 61, "atalhos"), ("ajuda", 165, "sobre"),
    ("folha", 270, "arvore"), ("folha", 303, "lista-de-pecas"),
]
# Estas duas não são janelas: ficam no ecrã depois de abertas, e por isso vão no fim.
FICAM = ("arvore", "lista-de-pecas")
# As mesmas, no menu dos aparelhos, pelo nome.
BOTOES = [
    "Exportar...", "Imprimir...", "Relatórios do projeto...", "Blocos prontos...", "Catálogo de artigos...",
    "Bibliotecas de símbolos...", "Editor de símbolos...", "Numerar os fios...", "Propriedades do projeto...",
    "Legenda da folha...", "Definições...", "Procurar referências cruzadas...", "Verificar o projeto...",
    "Cores dos condutores…", "Ajuda e atalhos...",
]
# Nome, tamanho, aparelho, tema e o que se abre. Cada linha é um programa a correr.
CORRIDAS = [
    ("computador-a", "1280x1000", False, "claro", COMANDOS[:11]),
    ("computador-b", "1280x1000", False, "claro", COMANDOS[11:]),
    ("computador-escuro", "1280x1000", False, "escuro", COMANDOS[1::2]),
    ("tablet-a", "820x1300", True, "claro", BOTOES[:8]),
    ("tablet-b", "820x1300", True, "claro", BOTOES[8:]),
    ("telemovel-a", "390x1500", True, "claro", BOTOES[:8]),
    ("telemovel-b", "390x1500", True, "claro", BOTOES[8:]),
]


class Programa:
    def __init__(self, numero, binario, tamanho, aparelho, projeto, pasta, lingua="pt_PT", tema=""):
        self.ecra, self.porta = f":{190 + numero}", 9700 + numero
        self.casa = pathlib.Path(tempfile.mkdtemp(prefix="janelas-"))
        copia = self.casa / projeto.name
        shutil.copy(projeto, copia)
        if tema:
            preferencias = self.casa / ".local/state/rustsimu/slint"
            preferencias.mkdir(parents=True)
            (preferencias / "tema").write_text(tema)
        largura, altura = tamanho.split("x")
        self.largura, self.altura = int(largura), int(altura)
        self.x = subprocess.Popen(
            ["Xvfb", self.ecra, "-screen", "0", f"{tamanho}x24", "-nolisten", "tcp"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(1)
        # Sem sessão nem ferramentas do sistema: nada disto aparece no ecrã de quem a corre.
        ambiente = {
            "DISPLAY": self.ecra, "HOME": str(self.casa), "LANG": f"{lingua}.UTF-8", "PATH": "/nonexistent",
            "DBUS_SESSION_BUS_ADDRESS": "unix:path=/nonexistent", "LIBGL_ALWAYS_SOFTWARE": "1",
            "SLINT_MCP_PORT": str(self.porta), "RUSTSIMU_JANELA": tamanho, "RUSTSIMU_DATA_DIR": str(RAIZ),
        }
        if aparelho:
            ambiente["RUSTSIMU_APARELHO"] = "1"
        self.app = subprocess.Popen([str(binario), str(copia)], env=ambiente, cwd=self.casa,
                                    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.pasta = pasta
        self.espera()
        janela = self.xdo("search", "--onlyvisible", "--name", "RustSimu").split()[-1]
        self.xdo("windowfocus", janela)

    def fecha(self):
        for processo in (self.app, self.x):
            processo.kill()
            processo.wait()
        shutil.rmtree(self.casa)

    def xdo(self, *args):
        ambiente = {**os.environ, "DISPLAY": self.ecra}
        return subprocess.run(["xdotool", *map(str, args)], env=ambiente, capture_output=True, text=True).stdout

    def pede(self, nome, **args):
        corpo = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": nome, "arguments": args}}
        cabecalho = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}
        pedido = urllib.request.Request(f"http://127.0.0.1:{self.porta}/mcp", json.dumps(corpo).encode(), cabecalho)
        with urllib.request.urlopen(pedido, timeout=30) as resposta:
            return json.load(resposta)["result"]["content"]

    def espera(self):
        """Até o programa responder e ter a folha desenhada."""
        for _ in range(60):
            try:
                if any("%" in e[1] for e in self.elementos()):
                    return time.sleep(0.5)
            except (OSError, KeyError, ValueError):
                pass
            time.sleep(0.25)
        raise RuntimeError("o programa não abriu")

    def arvore(self):
        dados = json.loads(self.pede("get_window_properties", windowHandle=JANELA)[0]["text"])
        raiz = dados.get("rootElementHandle") or dados["root_element_handle"]
        return json.loads(self.pede("get_element_tree", elementHandle=raiz, maxElements=20000)[0]["text"])["elements"]

    def elementos(self):
        """O que se lê: papel, texto, valor e sítio. Sem os nomes dos componentes, que podem mudar."""
        lidos = []
        for e in self.arvore():
            if not e.get("accessibleRole") or MEDIDA.fullmatch(e.get("accessibleLabel", "")):
                continue
            sitio, medida = e.get("absolutePosition", {}), e.get("size", {})
            outros = {k: v for k, v in e.items() if k.startswith("accessible") and k not in ("accessibleRole", "accessibleLabel")}
            lidos.append((
                e["accessibleRole"], e.get("accessibleLabel", ""), json.dumps(outros, sort_keys=True, ensure_ascii=False),
                *(round(v, 1) for v in (sitio.get("x", 0), sitio.get("y", 0), medida.get("width", 0), medida.get("height", 0))),
            ))
        return lidos

    def textos(self):
        """Os textos à vista, sem os da barra de baixo, que vão e vêm."""
        elementos = self.parado()
        zoom = self.zoom(elementos)
        return {e[1] for e in elementos if not (zoom and e[4] == zoom[4])}

    @staticmethod
    def zoom(elementos):
        """A percentagem do zoom, que diz onde está a barra de baixo."""
        return next((e for e in reversed(elementos) if re.fullmatch(r"\d+ %", e[1])), None)

    def parado(self):
        """Os elementos, depois de duas leituras seguidas iguais."""
        antes = None
        for _ in range(20):
            agora = self.elementos()
            if agora == antes:
                return agora
            antes = agora
            time.sleep(0.25)
        return antes

    def clica(self, x, y, vezes=1, botao=1):
        self.xdo("mousemove", x, y)
        time.sleep(0.05)
        self.xdo("click", "--repeat", vezes, "--delay", 80, botao)
        time.sleep(0.35)

    def toca(self, texto):
        """Um toque no elemento com este texto. Sem o rato, que o Xvfb não deixa passar dos 1023 de altura."""
        self.parado()
        for e in reversed(self.arvore()):
            if e.get("accessibleLabel") == texto and e.get("size", {}).get("width"):
                self.pede("click_element", elementHandle=e["handle"], action="SingleClick", button="Left")
                return time.sleep(0.35)
        raise RuntimeError(f"não está à vista: {texto}")

    def retrata(self, nome):
        # O rato fora do caminho, para nada ficar realçado.
        self.xdo("mousemove", self.largura - 1, self.altura - 1)
        time.sleep(0.2)
        elementos = self.parado()
        zoom = self.zoom(elementos)
        # A barra de baixo fica de fora: o que lá cabe depende do tempo de desenhar.
        linhas = [" | ".join(map(str, e)) for e in elementos if not (zoom and e[4] == zoom[4])]
        texto = "\n".join(linhas).replace(HOJE, "HOJE").replace(str(self.casa), "CASA")
        (self.pasta / f"{nome}.txt").write_text(texto + "\n")
        imagem = self.pasta / f"{nome}.png"
        for parte in self.pede("take_screenshot", windowHandle=JANELA):
            if parte["type"] == "image":
                imagem.write_bytes(base64.b64decode(parte["data"]))
        # Tapa na imagem o que muda de corrida para corrida: a barra de baixo e a data de hoje.
        tapas = [(0, zoom[4], self.largura, zoom[4] + zoom[6])] if zoom else []
        tapas += [(e[3], e[4], e[3] + e[5], e[4] + e[6]) for e in elementos if e[1] == HOJE]
        for x, y, x1, y1 in tapas:
            desenho = f"rectangle {x},{y} {x1},{y1}"
            subprocess.run(["magick", "mogrify", "-fill", "gray", "-draw", desenho, imagem], check=True)

    def volta(self, base):
        """Fecha o que estiver aberto, até ficar como `base`."""
        for _ in range(4):
            if self.textos() == base:
                return
            self.xdo("key", "Escape")
            time.sleep(0.35)
        raise RuntimeError("a janela não fecha com Esc")


def corre(numero, binario, corrida, projeto, pasta):
    nome, tamanho, aparelho, tema, janelas = corrida
    pasta = pasta / nome
    pasta.mkdir(parents=True)
    programa = Programa(numero, binario, tamanho, aparelho, projeto, pasta)
    falhas = []
    try:
        if tema == "escuro":
            programa.clica(MENUS["ver"], 20)
            programa.clica(MENUS["ver"] + 40, 801)
        programa.retrata("folha")
        base = programa.textos()
        for janela in janelas:
            titulo = janela if aparelho else janela[2]
            try:
                if aparelho:
                    programa.toca("Projetos")
                    programa.toca(titulo)
                else:
                    programa.clica(MENUS[janela[0]], 20)
                    programa.clica(MENUS[janela[0]] + 40, janela[1])
                programa.retrata(re.sub(r"\W+", "-", titulo).strip("-").lower())
                if titulo not in FICAM:
                    programa.volta(base)
            except RuntimeError as erro:
                falhas.append(f"{nome}, {titulo}: {erro}")
                base = programa.textos()
        if not aparelho and nome.endswith("-a"):
            for menu, x in MENUS.items():
                programa.clica(x, 20)
                programa.retrata(f"menu-{menu}")
                programa.xdo("key", "Escape")
                time.sleep(0.2)
    finally:
        programa.fecha()
    return falhas


def tira(binario, projeto, pasta):
    if pasta.exists():
        shutil.rmtree(pasta)
    falhas = []
    with concurrent.futures.ThreadPoolExecutor(len(CORRIDAS)) as equipa:
        feitas = [equipa.submit(corre, n, binario, c, projeto, pasta) for n, c in enumerate(CORRIDAS)]
        for feita in feitas:
            falhas += feita.result()
    return falhas


def compara(antes, agora):
    mudou = []
    nomes = sorted({p.relative_to(r) for r in (antes, agora) for p in r.rglob("*") if p.is_file()})
    for nome in nomes:
        a, b = antes / nome, agora / nome
        if not (a.exists() and b.exists()):
            mudou.append(f"{nome}: {'nova' if b.exists() else 'deixou de existir'}")
        elif nome.suffix == ".txt" and a.read_text() != b.read_text():
            velhas, novas = a.read_text().splitlines(), b.read_text().splitlines()
            pares = [(x, y) for x, y in zip(velhas, novas) if x != y] or [(len(velhas), len(novas))]
            mudou.append(f"{nome}\n    {pares[0][0]}\n  → {pares[0][1]}")
        elif nome.suffix == ".png":
            feito = subprocess.run(["compare", "-metric", "AE", "-fuzz", "2%", a, b, "null:"], capture_output=True, text=True)
            pontos = float((feito.stderr.split() or ["0"])[0])
            if pontos > CURSOR:
                mudou.append(f"{nome}: {pontos:.0f} píxeis")
    return mudou


def main():
    if len(sys.argv) != 4 or sys.argv[1] not in ("tirar", "comparar"):
        sys.exit(__doc__)
    modo, retrato, binario = sys.argv[1], pathlib.Path(sys.argv[2]).resolve(), pathlib.Path(sys.argv[3]).resolve()
    antes, agora = retrato / "janelas", retrato / "janelas-agora"
    if modo == "tirar" and antes.exists():
        sys.exit(f"Já há janelas em {antes}: apague-as primeiro.")
    falhas = tira(binario, retrato / "entrada" / PROJETO, antes if modo == "tirar" else agora)
    for falha in falhas:
        print("falhou:", falha)
    if modo == "tirar":
        print(len(list(antes.rglob("*.png"))), "janelas em", antes)
        sys.exit(bool(falhas))
    mudou = compara(antes, agora)
    print("\n".join(mudou) if mudou else f"Nada mudou: {len(list(antes.rglob('*.png')))} janelas iguais.")
    sys.exit(bool(mudou or falhas))


if __name__ == "__main__":
    main()
