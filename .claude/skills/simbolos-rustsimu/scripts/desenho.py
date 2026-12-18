#!/usr/bin/env python3
"""Kit de desenho dos símbolos elétricos do RustSimu (skill simbolos-rustsimu).

Gera os SVG de `symbols_qet/cade_native` no padrão da grelha: origem = âncora da peça,
1 unidade da folha = 8 px, bornes em `conn_pos × 8`. As medidas estão em SKILL.md (A grelha).

    python3 desenho.py <pasta> [id ...]     # sem ids, gera todos os modelos abaixo

Para uma peça nova: escreve uma função com as peças do kit (D, contacto, botao, punho, degrau,
...) e acrescenta-a a MODELOS. Gera para a pasta de rascunho, olha, e só depois para
symbols_qet/cade_native.
"""
import math
import sys
from pathlib import Path

INK, RED, FILL = "#111827", "#dc2626", "#fee2e2"



class D:
    """Desenho: acumula elementos e bornes; svg() fecha com viewBox de 16 px de margem."""
    def __init__(self):
        self.el, self.pts, self.terms = [], [], []

    def _p(self, *xy):
        self.pts += list(xy)

    def line(self, x1, y1, x2, y2, dash=False):
        self._p((x1, y1), (x2, y2))
        d = ' stroke-dasharray="6 5"' if dash else ""
        self.el.append(f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}"{d} />')

    def poly(self, pts, closed=False):
        self._p(*pts)
        tag = "polygon" if closed else "polyline"
        s = " ".join(f"{x:.1f},{y:.1f}" for x, y in pts)
        self.el.append(f'<{tag} points="{s}" />')

    def path(self, d, bbox):
        self._p(*bbox)
        self.el.append(f'<path d="{d}" />')

    def circle(self, cx, cy, r):
        self._p((cx - r, cy - r), (cx + r, cy + r))
        self.el.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r:.1f}" />')

    def rect(self, x, y, w, h, fill=None):
        self._p((x, y), (x + w, y + h))
        f = f' fill="{fill}"' if fill else ""
        self.el.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}"{f} />')

    def text(self, x, y, s, color):
        self._p((x, y - 12), (x + 8 * len(s), y + 2))
        s = s.replace(">", "&gt;")
        self.el.append(
            f'<text x="{x:.1f}" y="{y:.1f}" font-size="14" fill="{color}" stroke="none">{s}</text>'
        )

    def solid(self, pts):
        """Polígono cheio (quadrado do disjuntor, triângulos): fica na cor do traço na folha."""
        self._p(*pts)
        s = " ".join(f"{x:.1f},{y:.1f}" for x, y in pts)
        self.el.append(f'<polygon points="{s}" fill="#000" />')

    def term(self, x, y, label):
        self._p((x, y))
        self.terms.append((x, y, label))

    def svg(self, title, active):
        xs = [p[0] for p in self.pts]
        ys = [p[1] for p in self.pts]
        x0, y0 = min(xs) - 16, min(ys) - 16
        w, h = max(xs) - min(xs) + 32, max(ys) - min(ys) + 32
        color = RED if active else INK
        t = title + (" (Ativo)" if active else "")
        body = "\n    ".join(self.el)
        terms = "\n    ".join(
            f'<circle class="qet-terminal" cx="{x:.1f}" cy="{y:.1f}" r="4.0" fill="#dc2626" stroke="none" data-label="{l}" />'
            for x, y, l in self.terms
        )
        return f"""<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="{w:.1f}" height="{h:.1f}" viewBox="{x0:.1f} {y0:.1f} {w:.1f} {h:.1f}" data-generator="rustsimu-simbolos" data-standard="48px">
  <title>{t}</title>
  <g stroke="{color}" stroke-width="2.4" fill="none" stroke-linecap="round" stroke-linejoin="round">
    {body}
    {terms}
  </g>
</svg>
"""


# ---------- contacto de um polo ----------
def blade(nf, active):
    """Pontas da lâmina (de baixo para cima) e x onde o comando chega (y=48)."""
    if not nf:
        top = (-8.0, 24.0) if active else (-24.0, 24.0)
    else:
        top = (35.2, 28.8) if active else (24.0, 24.0)
    bot = (0.0, 72.0)
    t = (72 - 48) / (72 - top[1])
    return bot, top, bot[0] + (top[0] - bot[0]) * t


def contacto(d, nf, active, labels):
    bot, top, xb = blade(nf, active)
    if nf:
        d.poly([(0, 0), (0, 28.8), (28.8, 28.8)])
    else:
        d.line(0, 0, 0, 24)
        if active:
            d.line(-8, 24, 0, 24)
    d.line(0, 72, 0, 96)
    d.line(*bot, *top)
    d.term(0, 0, labels[0])
    d.term(0, 96, labels[1])
    return xb


def botao(nf, active, labels):
    d = D()
    xb = contacto(d, nf, active, labels)
    a = -44 + (xb - blade(nf, False)[2])  # premido: o botão anda com a lâmina
    d.poly([(a + 10, 36), (a, 36), (a, 60), (a + 10, 60)])
    d.line(a, 48, xb, 48, dash=True)
    return d


def fim_de_curso(nf, active, labels):
    d = D()
    contacto(d, nf, active, labels)
    bot, top, _ = blade(nf, active)
    dx, dy = top[0] - bot[0], top[1] - bot[1]
    n = math.hypot(dx, dy)
    ux, uy = dx / n, dy / n
    nx, ny = (uy, -ux) if uy * 1 < 0 and -ux < 0 else (-uy, ux)  # normal para o lado -x
    if nx > 0:
        nx, ny = -nx, -ny
    p = lambda t: (bot[0] + dx * t, bot[1] + dy * t)
    a, b = p(0.36), p(0.62)
    m = p(0.49)
    apex = (m[0] + nx * 12, m[1] + ny * 12)
    d.poly([a, apex, b], closed=True)
    return d


def rearme(d, xb):
    """Relé térmico (CADe_SIMU): "Π" do rearme manual à esquerda, tracejado até à lâmina em y=48."""
    d.poly([(-48, 64), (-48, 48), (-32, 48)])
    d.line(-36.8, 48, -36.8, 64)
    d.line(-32, 48, xb, 48, dash=True)


def termico(d, x):
    """Relé térmico (CADe_SIMU): degrau "⊐" do elemento térmico, à direita do contacto."""
    d.poly([(x, 32), (x, 40), (x + 9.6, 40), (x + 9.6, 56), (x, 56), (x, 64)])


def termico_aux(nf, active, labels):
    """Contacto auxiliar do relé térmico (8016 NA 97-98, 8017 NF 95-96), como no CADe_SIMU."""
    d = D()
    xb = contacto(d, nf, active, labels)
    rearme(d, xb)
    termico(d, 30.4)
    return d


def termico_duplo(active):
    """8018: NF 95-96 em x=0 e NA 97-98 em x=72, o térmico entre os dois."""
    d = D()
    contacto(d, True, active, ("95", "96"))
    d.line(72, 0, 72, 24)
    d.line(72, 72, 72, 96)
    if active:
        d.line(64, 24, 72, 72)
        d.line(64, 24, 72, 24)
        xna = 66.0
    else:
        d.line(48, 24, 72, 72)
        xna = 60.0
    d.term(72, 0, "97")
    d.term(72, 96, "98")
    rearme(d, xna)
    termico(d, 30.4)
    return d


def termico_comutador(active):
    """8019: comum 95 em x=24, NF 96 em x=0 e NA 98 em x=48 (geometria do comutador 8003)."""
    d = D()
    d.line(24, 0, 24, 24)
    d.line(0, 72, 0, 96)
    d.line(48, 72, 48, 96)
    d.poly([(11.2, 67.2), (0, 67.2), (0, 72)])
    d.poly([(36.8, 67.2), (48, 67.2), (48, 72)])
    end = (43.2, 72) if active else (4.8, 72)
    d.line(24, 24, *end)
    xb = 24 + (end[0] - 24) * 0.5
    d.term(24, 0, "95")
    d.term(0, 96, "96")
    d.term(48, 96, "98")
    rearme(d, xb)
    termico(d, 60.8)
    return d


def emergencia(active, labels, extra=None):
    d = D()
    xb = contacto(d, True, active, labels)
    a = -48 + (xb - blade(True, False)[2])
    # cabeça em cogumelo
    d.path(f"M {a:.1f} 36.0 A 12 12 0 0 0 {a:.1f} 60.0", [(a - 12, 36), (a, 60)])
    d.line(a, 36, a, 60)
    d.line(a, 48, xb, 48, dash=True)
    # trinco (fica preso depois de premido)
    v = (a + xb) / 2
    d.poly([(v - 5, 48), (v, 56), (v + 5, 48)])
    # abertura positiva
    d.circle(-15, 20, 7)
    d.line(-19, 20, -11, 20)
    d.poly([(-14, 17), (-11, 20), (-14, 23)])
    if extra == "girar":
        cx, cy, r = a - 6, 48, 20
        a0, a1 = math.radians(200), math.radians(290)
        p0 = (cx + r * math.cos(a0), cy + r * math.sin(a0))
        p1 = (cx + r * math.cos(a1), cy + r * math.sin(a1))
        d.path(
            f"M {p0[0]:.1f} {p0[1]:.1f} A {r} {r} 0 0 1 {p1[0]:.1f} {p1[1]:.1f}",
            [p0, p1, (cx - r, cy - r)],
        )
        d.poly([(p1[0] - 6, p1[1] - 4), p1, (p1[0] - 5, p1[1] + 5)])
    if extra == "chave":
        k = a - 4
        d.circle(k - 6, 20, 5)
        d.line(k - 1, 20, k + 16, 20)
        d.line(k + 11, 20, k + 11, 26)
        d.line(k + 16, 20, k + 16, 26)
    return d


def degrau(d, p, y0, y1, w=10):
    """Elemento térmico: o condutor faz um degrau para a esquerda."""
    d.poly([(p, y0), (p, y0 + 8), (p - w, y0 + 8), (p - w, y1 - 8), (p, y1 - 8), (p, y1)])


def rele_termico(active):
    """6007 como no CADe_SIMU: degrau térmico em cada polo (para a esquerda) e o bloco do relé
    à esquerda (x -48..-24, y 24..72), com fundo quando dispara."""
    d = D()
    d.rect(-48, 24, 24, 48, FILL if active else None)
    for p, (a, b) in zip((0, 48, 96), (("1", "2"), ("3", "4"), ("5", "6"))):
        d.poly([(p, 0), (p, 32), (p - 16, 32), (p - 16, 56), (p, 56), (p, 96)])
        d.term(p, 0, a)
        d.term(p, 96, b)
    return d


def guardamotor(polos, active, labels):
    d = D()
    for p, (a, b) in zip(polos, labels):
        d.line(p, 0, p, 56)
        d.line(p - 7, 49, p + 7, 63)
        d.line(p + 7, 49, p - 7, 63)
        d.line(p, 112, p, 168)
        d.line(p, 112, p, 56) if active else d.line(p, 112, p - 26, 64)
        d.term(p, 0, a)
        d.term(p, 168, b)
    last = polos[-1] if active else polos[-1] - 13
    # disparo magnético (I>) e térmico (degrau), ligados às lâminas pelo comando tracejado
    d.rect(-62, 76, 28, 24)
    d.text(-57, 93, "I>", RED if active else INK)
    d.line(-34, 88, last, 88, dash=True)
    d.poly([(-84, 78), (-72, 78), (-72, 98), (-84, 98)])
    d.line(-72, 88, -62, 88, dash=True)
    return d





def punho(d, cx, cy, s):
    """Comando manual: barra, haste e quadrado com cruz, centrado em (cx, cy)."""
    h = s / 2
    d.rect(cx - h, cy - h, s, s)
    d.line(cx, cy - h, cx, cy + h)
    d.line(cx - h, cy, cx + h, cy)
    d.line(cx - h - 16, cy - 10, cx - h - 16, cy + 10)
    d.line(cx - h - 16, cy, cx - h, cy)


# ---------- disjuntor termomagnético (CADe_SIMU) ----------
def termomagnetico(polos, active):
    """polos: [(x, protegido, borne_cima, borne_baixo)]; bornes em y=0 e y=168."""
    d = D()
    for p, prot, a, b in polos:
        d.line(p, 0, p, 28)
        d.line(p, 28, p, 64) if active else d.line(p, 64, p - 18, 28)
        if prot:
            # caixa acima dos números dos bornes de baixo (que o programa põe em y=144)
            d.line(p, 64, p, 84)
            d.rect(p - 24, 84, 48, 22, FILL if active else None)
            d.rect(p - 24, 106, 48, 22, FILL if active else None)
            d.poly([(p, 84), (p, 89), (p + 10, 89), (p + 10, 101), (p, 101), (p, 106)])
            d.line(p, 106, p, 128)
            d.poly([(p + 6, 111), (p + 16, 117), (p + 6, 123)])
            d.line(p, 128, p, 168)
        else:
            d.line(p, 64, p, 168)
        d.term(p, 0, a)
        d.term(p, 168, b)
    last = polos[-1][0]
    punho(d, -42, 38, 24)
    d.line(-30, 38, last if active else last - 13, 38, dash=True)
    x0 = polos[0][0] - 24
    d.line(-42, 50, -42, 117, dash=True)
    d.line(-42, 95, x0, 95, dash=True)
    d.line(-42, 117, x0, 117, dash=True)
    return d


# ---------- disjuntor (CADe_SIMU: quadrado cheio na lâmina) ----------
def disjuntor(polos, active, altura=96):
    d = D()
    sq = []
    for p, prot, a, b in polos:
        d.line(p, 0, p, 24)
        bot, top = (p, 72), ((p, 24) if active else (p - 24, 24))
        d.line(*bot, *top)
        d.line(p, 72, p, altura)
        t = 0.78
        c = (bot[0] + (top[0] - bot[0]) * t, bot[1] + (top[1] - bot[1]) * t)
        sq.append(c)
        if prot:
            ux, uy = top[0] - bot[0], top[1] - bot[1]
            n = math.hypot(ux, uy)
            ux, uy = ux / n * 5.5, uy / n * 5.5
            vx, vy = -uy, ux
            d.solid([(c[0] + ux + vx, c[1] + uy + vy), (c[0] + ux - vx, c[1] + uy - vy),
                     (c[0] - ux - vx, c[1] - uy - vy), (c[0] - ux + vx, c[1] - uy + vy)])
        d.term(p, 0, a)
        d.term(p, altura, b)
    if len(polos) > 1:
        d.line(sq[0][0], sq[0][1], sq[-1][0], sq[-1][1], dash=True)
    return d


# ---------- disjuntor diferencial ----------
def diferencial(polos, active):
    d = D()
    for p, _, a, b in polos:
        d.line(p, 0, p, 14)
        d.line(p, 14, p, 42) if active else d.line(p, 42, p - 15, 14)
        d.line(p, 42, p, 96)
        d.term(p, 0, a)
        d.term(p, 96, b)
    x1, x2 = polos[0][0] - 14, polos[-1][0] + 14
    # toroide acima dos números dos bornes de baixo (y=72)
    d.path(f"M {x1:.1f} 48.0 A 7 7 0 0 0 {x1:.1f} 62.0", [(x1 - 7, 48), (x1, 62)])
    d.path(f"M {x2:.1f} 62.0 A 7 7 0 0 0 {x2:.1f} 48.0", [(x2, 48), (x2 + 7, 62)])
    d.line(x1, 48, x2, 48)
    d.line(x1, 62, x2, 62)
    last = polos[-1][0]
    punho(d, -40, 26, 18)
    d.line(-31, 26, last if active else last - 11, 26, dash=True)
    d.line(-40, 35, -40, 55, dash=True)
    d.line(-40, 55, x1 - 7, 55, dash=True)
    return d


# ---------- limitador de sobretensão ----------
def limitador(linhas, pe_x, active):
    d = D()
    x0, x1 = linhas[0][0], linhas[-1][0]
    d.rect(x0 - 18, 14, x1 - x0 + 36, 64)
    d.el[-1] = d.el[-1].replace(" />", ' stroke-dasharray="6 5" />')
    for p, a in linhas:
        d.line(p, 0, p, 26)
        d.solid([(p - 6, 26), (p + 6, 26), (p, 38)])
        d.solid([(p, 42), (p + 6, 54), (p - 6, 54)])
        d.line(p, 54, p, 66)
        d.term(p, 0, a)
    d.line(x0, 66, x1, 66)
    d.line(pe_x, 66, pe_x, 96)
    d.term(pe_x, 96, "PE")
    return d



# ---------- modelos registados: id do ficheiro -> (título, função(acionado) -> D) ----------
_UM_POLO = [
    ("00016", "Relé Térmico de Sobrecarga 3P", rele_termico),
    ("0243B", "Disjuntor-Motor Guardamotor 2P",
     lambda a: guardamotor((0, 48), a, (("1", "2"), ("3", "4")))),
    ("00018", "Disjuntor-Motor Guardamotor 3P",
     lambda a: guardamotor((0, 48, 96), a, (("1", "2"), ("3", "4"), ("5", "6")))),
    ("00021", "Botão Pulsador NA (NO)", lambda a: botao(False, a, ("13", "14"))),
    ("00022", "Botão Pulsador NF (NC)", lambda a: botao(True, a, ("11", "12"))),
    ("02444", "Sensor Fim de Curso NA (Limit Switch NO)", lambda a: fim_de_curso(False, a, ("13", "14"))),
    ("02445", "Sensor Fim de Curso NF (Limit Switch NC)", lambda a: fim_de_curso(True, a, ("11", "12"))),
    ("00026", "Contato Auxiliar Relé Térmico NA (97-98)", lambda a: termico_aux(False, a, ("97", "98"))),
    ("00027", "Contato Auxiliar Relé Térmico NF (95-96)", lambda a: termico_aux(True, a, ("95", "96"))),
    ("02448", "Contato Auxiliar Relé Térmico Duplo NA+NF (95-96 / 97-98)", termico_duplo),
    ("02449", "Contato Auxiliar Relé Térmico Comutador (95-96-98)", termico_comutador),
    ("0244D", "Botão de Emergência com Trava NF (Emergency Stop Latch NC)",
     lambda a: emergencia(a, ("11", "12"))),
    ("02450", "Botão de Emergência Girar para Destravar NF (Emergency Turn-to-Release)",
     lambda a: emergencia(a, ("11", "12"), "girar")),
    ("02451", "Botão de Emergência com Chave NF (Emergency Key-Release)",
     lambda a: emergencia(a, ("11", "12"), "chave")),
]

TM = [
    ("02455", "Disjuntor-Motor Guardamotor I (1P)", [(0, True, "1", "2")]),
    ("02456", "Disjuntor-Motor Guardamotor IN (1P+N)", [(0, True, "1", "2"), (48, False, "N", "N")]),
    ("0243B", "Disjuntor-Motor Guardamotor 2P", [(0, True, "1", "2"), (48, True, "3", "4")]),
    ("00018", "Disjuntor-Motor Guardamotor 3P",
     [(0, True, "1", "2"), (48, True, "3", "4"), (96, True, "5", "6")]),
    ("02457", "Disjuntor-Motor Guardamotor IIIN (3P+N)",
     [(0, True, "1", "2"), (48, True, "3", "4"), (96, True, "5", "6"), (144, False, "N", "N")]),
]
DJ = [
    ("00014", "Disjuntor Termomagnético 1P", [(0, True, "1", "2")], 96),
    ("02458", "Disjuntor Termomagnético I+N", [(0, True, "1", "2"), (48, False, "N", "N")], 96),
    ("02459", "Disjuntor Termomagnético 2P", [(0, True, "1", "2"), (48, True, "3", "4")], 96),
    ("02452", "Disjuntor Termomagnético 3P",
     [(0, True, "1", "2"), (48, True, "3", "4"), (96, True, "5", "6")], 96),
    ("02453", "Disjuntor Termomagnético 4P",
     [(0, True, "N", "N"), (48, True, "1", "2"), (96, True, "3", "4"), (144, False, "5", "6")], 96),
]
DF = [
    ("0245A", "Disjuntor Diferencial Residual DR I+N (2P)", [(0, 1, "1", "2"), (48, 1, "N", "N")]),
    ("0245B", "Disjuntor Diferencial Residual DR III+N (4P)",
     [(0, 1, "1", "2"), (48, 1, "3", "4"), (96, 1, "5", "6"), (144, 1, "N", "N")]),
]
LM = [
    ("0245C", "Limitador de Sobretensão (DPS I+N)", [(0, "L"), (48, "N")], 24),
    ("0245D", "Limitador de Sobretensão (DPS III+N)", [(0, "L1"), (48, "L2"), (96, "L3"), (144, "N")], 72),
]



MODELOS = {fid: (t, f) for fid, t, f in _UM_POLO}
for _fid, _t, _pol in TM:
    MODELOS[_fid] = (_t, lambda a, p=_pol: termomagnetico(p, a))
for _fid, _t, _pol, _h in DJ:
    MODELOS[_fid] = (_t, lambda a, p=_pol, h=_h: disjuntor(p, a, h))
for _fid, _t, _pol in DF:
    MODELOS[_fid] = (_t, lambda a, p=_pol: diferencial(p, a))
for _fid, _t, _lin, _pe in LM:
    MODELOS[_fid] = (_t, lambda a, l=_lin, pe=_pe: limitador(l, pe, a))

if __name__ == "__main__":
    out = Path(sys.argv[1])
    ids = [i.upper() for i in sys.argv[2:]] or list(MODELOS)
    for fid in ids:
        title, f = MODELOS[fid]
        for st in (0, 1):
            (out / f"000-{fid}-{st}.svg").write_text(f(bool(st)).svg(title, bool(st)))
    print(f"{len(ids)} desenhos")
