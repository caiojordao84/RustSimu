#!/usr/bin/env python3
"""A fluidez com um projeto pesado a simular (critério C62), num ecrã que não se vê.

    cargo build --release -p rustsimu-app
    python3 crates/rustsimu-app/examples/fluidez.py "projeto.toml" [segundos] [vezes] [imagem.png]

Abre o projeto, simula, aquece 10 s e mede, por omissão, 3 × 60 s. Em cada 10 s da medida, 6 são a
aproximar e a afastar a folha, com o botão em BOTAO carregado a cada 2 s, e 4 com o osciloscópio em
APARELHO aberto. A janela dele tapa a folha, por isso não se faz tudo ao mesmo tempo.

Noutro projeto, os sítios do botão e do aparelho dizem-se com BOTAO=x,y e APARELHO=x,y. Os das oito
malhas («Prova oito malhas.toml», critério E80) são 222,209 e 222,281.

Na página do navegador, com `dist/web` feita (`packaging/web/build-web.sh`):

    NAVEGADOR=/caminho/do/chromium python3 crates/rustsimu-app/examples/fluidez.py "projeto.toml"

Precisa de Linux com gamescope (o ecrã virtual, a 60 Hz, com a placa gráfica verdadeira) e xdotool.
Usa uma pasta pessoal vazia: não mexe nas preferências nem nas janelas de quem a corre.
"""
import http.server
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from functools import partial

RAIZ = pathlib.Path(__file__).resolve().parents[3]
PROGRAMA = RAIZ / "target/release/rustsimu-app"
LARGURA, ALTURA = 1600, 1100
FOLHA = (1000, 560)


def sitio(nome, omissao):
    return tuple(int(n) for n in os.environ.get(nome, omissao).split(","))


# Na lista dos comandos da LE01 com um osciloscópio a mais: o botão S1 e o «Abrir».
BOTAO = sitio("BOTAO", "222,293")
APARELHO = sitio("APARELHO", "222,491")
# Um clique ao lado da janela do osciloscópio fecha-a.
FORA = (1590, 620)
AQUECER = 10

# Com NAVEGADOR=<programa>, mede a página de `dist/web` num Chromium.
NAVEGADOR = os.environ.get("NAVEGADOR")
WEB = RAIZ / "dist/web"
# Ficheiro > Projetos guardados > o primeiro.
MENU = [(33, 19), (90, 124), (360, 124)]
# A faixa que o Chromium de ensaios põe por cima da página. O ecrã é mais alto o que ela ocupa.
FAIXA = 57 if NAVEGADOR else 0
OPCOES = ["--no-first-run", "--no-default-browser-check", "--ozone-platform=x11", "--kiosk", "--lang=pt-PT"]
OPCOES += [f"--window-size={LARGURA},{ALTURA + FAIXA}", "--window-position=0,0", "--enable-logging=stderr"]
OPCOES += ["--disable-background-networking", "--password-store=basic", "--ignore-gpu-blocklist"]
# Diz quem desenha: sem placa gráfica, a medida não vale.
PLACA = """{
  const gl = document.createElement("canvas").getContext("webgl2");
  const quem = gl?.getExtension("WEBGL_debug_renderer_info");
  const chamada = (t) => {
    console.log("ritmo " + (performance.timeOrigin + t).toFixed(2) + " chamada 0.00");
    requestAnimationFrame(chamada);
  };
  requestAnimationFrame(chamada);
  console.log("desenha com " + (quem ? gl.getParameter(quem.UNMASKED_RENDERER_WEBGL) : "nada"));
}
"""


def rato(*pedido):
    if pedido[0] == "mousemove":
        pedido = (*pedido[:2], pedido[2] + FAIXA)
    subprocess.run(["xdotool", *map(str, pedido)], check=True)


def percentil(valores, p):
    ordem = sorted(valores)
    return ordem[min(len(ordem) - 1, int(len(ordem) * p / 100))]


def mexe(segundos):
    """Zoom e comandos, e depois o osciloscópio. Devolve a hora de cada comando, em ms."""
    comandos, inicio, volta = [], time.time(), 0
    while time.time() - inicio < segundos:
        parte = volta % 100
        if parte in (60, 95):
            rato("mousemove", *(APARELHO if parte == 60 else FORA))
            rato("click", 1)
            rato("mousemove", *FOLHA)
        elif parte < 60 and volta % 20 == 10:
            rato("mousemove", *BOTAO)
            time.sleep(0.05)
            comandos.append(time.time() * 1000)
            rato("mousedown", 1)
            time.sleep(0.15)
            rato("mouseup", 1)
            rato("mousemove", *FOLHA)
        if parte < 60:
            rato("click", 4 if volta % 10 < 5 else 5)
        volta += 1
        time.sleep(max(0, inicio + volta * 0.1 - time.time()))
    return comandos


def le(registo, de, ate):
    # No navegador, cada linha vem dentro de uma da consola.
    linhas = re.findall(r'(?:^|")(ritmo \S+ \S+ [\d.]+)', registo.read_text(errors="replace"), re.M)
    linhas = [l.split() for l in linhas]
    linhas = [(float(t), que, float(ms)) for _, t, que, ms in linhas]
    return [l for l in linhas if de <= l[0] <= ate]


def conta(registo, de, ate, comandos, passo_ms):
    linhas = le(registo, de, ate + 1000)
    imagens = [t for t, que, _ in linhas if que == "imagem"]
    # No navegador contam as vezes em que ele chama a página para desenhar: o registo do programa vem
    # depois do desenho, e num ecrã a 60 Hz andava para trás e para a frente sem se ver.
    chamadas = [t for t, que, _ in linhas if que == "chamada"] or imagens
    quadros = [b - a for a, b in zip(chamadas, chamadas[1:]) if b <= ate]
    passos = [ms for t, que, ms in linhas if que == "passo" and t <= ate]
    feitos = [t for t, que, _ in linhas if que == "comando"]
    esperas = []
    for pedido in comandos:
        feito = next((t for t in feitos if t >= pedido), None)
        vista = feito and next((t for t in imagens if t > feito), None)
        if vista:
            esperas.append(vista - pedido)
            if os.environ.get("REGISTO"):
                print(f"    até ao programa {feito - pedido:.0f} ms, até à imagem {vista - pedido:.0f} ms")
    assert len(esperas) >= len(comandos) - 1, "houve comandos que não chegaram ao programa"
    simulado = len(passos) * passo_ms / (ate - de)
    medidas = [
        ("quadro p95", percentil(quadros, 95), 20.0, "ms"),
        ("quadro p99", percentil(quadros, 99), 33.4, "ms"),
        ("comando p95", percentil(esperas, 95), 100.0, "ms"),
    ]
    certo = simulado >= 0.98
    for nome, valor, limite, unidade in medidas:
        certo &= valor <= limite
        print(f"  {nome}: {valor:.1f} {unidade} (até {limite})")
    print(f"  ritmo: {simulado:.3f} s simulados por segundo (pelo menos 0,98)")
    print(f"  passo: {percentil(passos, 50):.1f} ms, p95 {percentil(passos, 95):.1f} ms, {len(quadros)} imagens")
    return certo


def dentro(projeto, segundos, vezes, imagem, casa):
    registo = casa / "ritmo.log"
    ambiente = dict(os.environ, RUSTSIMU_JANELA=f"{LARGURA}x{ALTURA}", RUSTSIMU_TEMPOS="2")
    ambiente.pop("WAYLAND_DISPLAY", None)
    comando = [PROGRAMA, projeto]
    if NAVEGADOR:
        comando = [NAVEGADOR, *OPCOES, f"--user-data-dir={casa}/perfil", serve(projeto)]
    with open(registo, "w") as erros:
        programa = subprocess.Popen(comando, stderr=erros, env=ambiente)
    try:
        time.sleep(12 if NAVEGADOR else 4)
        janela = subprocess.check_output(["xdotool", "search", "--name", "RustSimu"], text=True).split()[-1]
        rato("windowfocus", janela)
        if NAVEGADOR:
            print(*re.findall(r"desenha com [^\"]+", registo.read_text(errors="replace")), flush=True)
            for ponto in MENU:
                rato("mousemove", *ponto)
                time.sleep(0.3)
                rato("click", 1)
                time.sleep(0.7)
            time.sleep(4)
        rato("key", "F5")
        rato("mousemove", *FOLHA)
        time.sleep(AQUECER)
        passo_ms = float(os.environ["PASSO"])
        certas = []
        for vez in range(vezes):
            de = time.time() * 1000
            comandos = mexe(segundos)
            ate = time.time() * 1000
            time.sleep(0.5)
            print(f"{vez + 1}.ª medida, {segundos} s:", flush=True)
            certas.append(conta(registo, de, ate, comandos, passo_ms))
        print("cumpre" if all(certas) else "NÃO CUMPRE", flush=True)
    finally:
        if imagem:
            subprocess.run(["import", "-window", janela, imagem], check=True)
        programa.kill()
        if os.environ.get("REGISTO"):
            shutil.copy(registo, os.environ["REGISTO"])


class Pagina(http.server.SimpleHTTPRequestHandler):
    """`dist/web`, com o projeto já guardado como se fosse de uma visita anterior."""

    projeto = ""

    def do_GET(self):
        caminho = self.path.split("?")[0]
        if caminho == "/projeto":
            corpo = pathlib.Path(self.projeto).read_bytes()
        elif caminho == "/pagina.js":
            corpo = (WEB / "pagina.js").read_text()
            antes = "const guardado = le()"
            assert antes in corpo
            nome = json.dumps("/projetos/" + pathlib.Path(self.projeto).name)
            traz = f"new Uint8Array(await (await fetch('projeto')).arrayBuffer())"
            depois = f"const guardado = le().then(async (f) => [...f, [{nome}, {traz}, Date.now()]])"
            corpo = (PLACA + corpo.replace(antes, depois)).encode()
        else:
            return super().do_GET()
        self.send_response(200)
        self.send_header("Content-Type", "text/javascript")
        self.send_header("Content-Length", str(len(corpo)))
        self.end_headers()
        self.wfile.write(corpo)

    def log_message(self, *_):
        pass


def serve(projeto):
    Pagina.projeto = projeto
    servidor = http.server.ThreadingHTTPServer(("127.0.0.1", 0), partial(Pagina, directory=str(WEB)))
    threading.Thread(target=servidor.serve_forever, daemon=True).start()
    return f"--app=http://127.0.0.1:{servidor.server_port}/?tempos=2"


def ritmo_do_projeto(projeto):
    for linha in pathlib.Path(projeto).read_text().splitlines():
        if linha.replace(" ", "").startswith("sim_tick_ms="):
            return max(10, int(linha.split("=")[1]))
    return 40


def main():
    if sys.argv[1] == "--dentro":
        projeto, segundos, vezes, imagem, casa = sys.argv[2:]
        return dentro(projeto, int(segundos), int(vezes), imagem, pathlib.Path(casa))
    projeto = str(pathlib.Path(sys.argv[1]).resolve())
    resto = sys.argv[2:] + ["60", "3", ""][len(sys.argv) - 2:]
    casa = pathlib.Path(tempfile.mkdtemp(prefix="rustsimu-fluidez-"))
    ambiente = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS")}
    ambiente |= {"HOME": str(casa), "XDG_CONFIG_HOME": f"{casa}/c", "XDG_DATA_HOME": f"{casa}/d"}
    ambiente |= {"XDG_RUNTIME_DIR": str(casa), "LANG": "pt_PT.UTF-8", "PASSO": str(ritmo_do_projeto(projeto))}
    try:
        ecra = ["gamescope", "--backend", "headless", "-r", "60"]
        for letra in "Ww":
            ecra += [f"-{letra}", str(LARGURA)]
        for letra in "Hh":
            ecra += [f"-{letra}", str(ALTURA + FAIXA)]
        eu = [sys.executable, os.path.abspath(__file__), "--dentro", projeto, *resto, str(casa)]
        subprocess.run([*ecra, "--", *eu], env=ambiente, stderr=subprocess.DEVNULL)
    finally:
        shutil.rmtree(casa, ignore_errors=True)


main()
