#!/usr/bin/env python3
"""Publica o HANDOUT.md em PDF e gera as pranchas a partir dos SVGs do pacote.
Requer ReportLab, DejaVu Sans, rsvg-convert, pdftoppm. Use na cópia editorial."""

from pathlib import Path
import io, os, subprocess, re, json, html, tempfile
import xml.etree.ElementTree as ET
from reportlab.pdfgen import canvas
from reportlab.lib.pagesizes import A4
from reportlab.lib.utils import ImageReader
from reportlab.lib.colors import HexColor
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.styles import ParagraphStyle
from reportlab.platypus import Paragraph
from revisao import PADRAO, BASE, vetores, portos

HOME = BASE.parents[1]
OUT = HOME / "Handout-RustSimu.pdf"
MD = HOME / "HANDOUT.md"
ASSETS = HOME / "assets"


def font(name, stem):
    path = os.environ.get("RUSTSIMU_FONT_DIR")
    f = (
        Path(path) / stem
        if path
        else Path(
            subprocess.check_output(
                [
                    "fc-match",
                    "-f",
                    "%{file}",
                    {
                        "R": "DejaVu Sans",
                        "B": "DejaVu Sans:style=Bold",
                        "M": "DejaVu Sans Mono",
                    }[name],
                ],
                text=True,
            )
        )
    )
    pdfmetrics.registerFont(TTFont(name, str(f)))


font("R", "DejaVuSans.ttf")
font("B", "DejaVuSans-Bold.ttf")
font("M", "DejaVuSansMono.ttf")
pdfmetrics.registerFontFamily("R", normal="R", bold="B")
ink = "#102940"
text = "#253F53"
muted = "#455F70"
teal = "#00695D"
red = "#D23042"
pastel = "#E5F5EF"
light = "#F1F5F7"
white = "#FFFFFF"
rule = "#CDDDE1"
W, H = A4
L = 43
A = W - 2 * L
ph = 164
modelo = PADRAO.read_text(encoding="utf-8")
xmls = vetores(modelo)
names = {
    k: json.loads(v) for k, v in re.findall(r'^    (\d+):(\[".*?\])', modelo, re.M)
}
names.update(
    {
        "7000": ["13", "14"],
        "10509": ["Y1+", "Y1-", "Y2+", "Y2-"],
        "7576": ["+", "-", "Q"],
    }
)
pares = [
    ("6012   /   Atual", "6012-atual-0", "6012   /   Proposta A", "6012-A-0"),
    (
        "HBOMB   /   Bomba",
        "hidraulica/hydraulic_pump_rest",
        "HMOTO   /   Motor",
        "cilindros-motores/hydraulic_motor_rest",
    ),
    ("7000   /   Repouso", "7000-atual-0", "7000   /   Acionado", "7000-atual-1"),
    ("7000   /   Aberto", "7000-A-0", "7000   /   Fechado", "7000-A-1"),
    ("5009   /   Atual", "5009-atual-0", "5009   /   Proposta A", "5009-A-0"),
    ("3012   /   Atual", "3012-atual-fixo", "3012   /   Proposta A", "3012-A-fixo"),
    ("6004   /   Atual", "6004-atual-0", "6004   /   Proposta A", "6004-A-0"),
    ("3012   /   Monofásico", "3012-A-fixo", "3017   /   Trifásico", "3017-A-fixo"),
    ("5001   /   Fase e neutro", "5001-A-0", "5002   /   Duas fases", "5002-A-0"),
    ("6007   /   Repouso", "6007-A-0", "6007   /   Disparo", "6007-A-1"),
    (
        "5/2   /   Repouso",
        "valve_5-2_solenoid_rest",
        "5/2   /   Atuado",
        "valve_5-2_solenoid_act",
    ),
    (
        "PAV1   /   Gerador",
        "fontes-ar/vacuum_generator",
        "PAV1S   /   Ventosa",
        "fontes-ar/vacuum_suction_cup_simple_rest",
    ),
    (
        "10509   /   Repouso",
        "atuadores-eletrovalvula/reversible_air_motor_rest",
        "10509   /   Em giro",
        "atuadores-eletrovalvula/reversible_air_motor_act",
    ),
    (
        "7576   /   Sem vácuo",
        "sensores-medicao/air_vacuum_switch_no_rest",
        "7576   /   Com vácuo",
        "sensores-medicao/air_vacuum_switch_no_act",
    ),
    ("7000   /   Atual", "7000-atual-1", "7000   /   Proposta A", "7000-A-1"),
    ("5004   /   Fusão", "5004-A-1", "5009   /   Manobra", "5009-A-0"),
]


def fill(c, col):
    c.setFillColor(HexColor(col))


def txt(c, x, y, label, font="R", size=10, col=ink, align="left"):
    fill(c, col)
    c.setFont(font, size)
    {"left": c.drawString, "center": c.drawCentredString, "right": c.drawRightString}[
        align
    ](x, y, label)


def rect(c, x, y, w, h, col):
    fill(c, col)
    c.rect(x, y, w, h, fill=1, stroke=0)


def original(key):
    if key.startswith("7000"):
        return (
            ASSETS / "exercicio-7000" / (key.replace("-atual-", "-") + ".svg")
        ).read_text(encoding="utf-8")
    if key[0].isdigit():
        return xmls[tuple(key.split("-"))]
    return (BASE / (key + ".svg")).read_text(encoding="utf-8")


def placa(c, idx):
    # Os textos de borne são desenhados pelo PDF em uma camada separada.
    rect(c, 0, 0, A, ph, light)
    rect(c, A / 2, 10, 0.65, ph - 20, rule)
    a, b, p, q = pares[idx - 1]
    shapes = []
    for titulo, chave in [(a, b), (p, q)]:
        src = original(chave)
        r = ET.fromstring(src)
        x, y, w, h = map(float, r.get("viewBox").split())
        scale = min((A / 2 - 26) / w, (ph - 32) / h)
        shapes.append((titulo, src, r, x, y, w, h, scale))
    for j, (titulo, src, r, x, y, w, h, scale) in enumerate(shapes):
        if a.split()[0] == p.split()[0]:
            scale = min(k[-1] for k in shapes)
        mx = A * (0.25 + 0.5 * j)
        txt(c, mx, ph - 17, titulo, "B", 9, teal if j else muted, "center")
        src = (
            re.sub(r"var\(--red(?:,red)?\)", red, src)
            .replace("#dc2626", red)
            .replace("#ff0000", red)
        )
        src = src.replace(
            "color-mix(in srgb," + red + " 12%,var(--background))", "#FAE4E6"
        )
        src = src.replace("currentColor", ink) if ".rs-trip" not in src else src
        img = subprocess.check_output(
            ["rsvg-convert", "--width", str(round(5 * w * scale))], input=src.encode()
        )
        left = mx - w * scale / 2
        bottom = (ph - 23 - h * scale) / 2
        c.drawImage(
            ImageReader(io.BytesIO(img)),
            left,
            bottom,
            w * scale,
            h * scale,
            mask="auto",
        )
        code = titulo.split()[0]
        for i, t in enumerate(portos(r)):
            n = int(t.get("data-pin", i))
            if n >= len(names.get(code, [])):
                continue
            u = float(t.get("cx"))
            v = float(t.get("cy"))
            xx = left + (u - x) * scale
            yy = bottom + (y + h - v) * scale
            if code in ("10509", "7576"):
                txt(c, xx, yy + 4.4, names[code][n], "B", 7.4, ink, "center")
            else:
                txt(
                    c,
                    xx + 5,
                    yy + (-7.3 if v == 0 else 2.2),
                    names[code][n],
                    "B",
                    7.6,
                    ink,
                )


def rich(s):
    s = html.escape(s)
    s = re.sub(r"\*\*(.*?)\*\*", r"<b>\1</b>", s)
    return re.sub(
        r"`([^`]+)`", r'<font name="M" size="9.25" color="' + teal + r'">\1</font>', s
    )


def par(c, s, y, width=A, x=L, size=10.85, lead=16.0, col=text, style="R", paint=True):
    pp = Paragraph(
        rich(s),
        ParagraphStyle(
            "p",
            fontName=style,
            fontSize=size,
            leading=lead,
            textColor=HexColor(col),
            spaceBefore=0,
            spaceAfter=0,
        ),
    )
    _, height = pp.wrap(width, 1000)
    if paint:
        pp.drawOn(c, x, y - height)
    return y - height


def page(c, idx, title, body, total):
    pos = H - 41
    c.bookmarkPage("cap" + str(idx))
    c.addOutlineEntry(title, "cap" + str(idx))
    rect(c, L, pos - 2, 16, 10, teal)
    txt(c, L + 24, pos, "RUSTSIMU    /    SÍMBOLOS SVG E HTML", "B", 9.1, teal)
    txt(
        c,
        W - L,
        pos,
        "GUIA DE OFICINA     /     " + str(idx).zfill(2),
        "B",
        8.5,
        muted,
        "right",
    )
    rect(c, L, pos - 13, A, 0.65, rule)
    size = min(23, A / pdfmetrics.stringWidth(title, "B", 1))
    txt(c, L, pos - 47, title, "B", size, ink)
    y = pos - 62
    intro = True
    for ln in body.splitlines():
        if not ln.strip() or ln.startswith("```"):
            continue
        if ln.startswith("!["):
            y -= 6
            c.saveState()
            c.translate(L, y - ph)
            placa(c, idx)
            c.restoreState()
            y = (
                par(
                    c, ln[2:].split("](")[0], y - ph - 6, size=8.6, lead=11.6, col=muted
                )
                - 8
            )
        elif ln.startswith("### "):
            y -= 21
            txt(c, L, y, ln[4:], "B", 12.15, teal)
            y -= 7
        elif ln.startswith("> "):
            y -= 4
            z = (
                par(c, ln[2:], y - 10, A - 28, L + 14, 9.85, 14.4, ink, paint=False)
                - 10
            )
            rect(c, L, z, A, y - z, pastel)
            rect(c, L, z, 2.6, y - z, teal)
            par(c, ln[2:], y - 10, A - 28, L + 14, 9.85, 14.4, ink)
            y = z - 5
        elif ln.startswith("python3 "):
            rect(c, L, y - 26, A, 26, ink)
            txt(c, L + 10, y - 16.2, ln, "M", 9.3, white)
            y -= 34
        elif ln.startswith("- ") or re.match(r"^\d+\. ", ln):
            tag, item = ln.split(" ", 1)
            if tag == "-":
                rect(c, L + 1, y - 9.5, 4, 4, teal)
            else:
                txt(c, L, y - 11, tag, "B", 10, teal)
            y = par(c, item, y, A - 17, L + 17) - 5
        elif intro:
            y = par(c, ln, y, size=11.35, lead=16.8, col=ink) - 4
            intro = False
        else:
            y = par(c, ln, y) - 6
    print(f"{idx:02d} margem inferior {y:.1f} pt")
    if y < 52:
        raise ValueError(f"Capítulo {idx} sem espaço. Encurte o texto.")
    rect(c, L, 43, A, 0.6, rule)
    txt(
        c,
        L,
        27,
        "HTML  /  SVG     •     Revisão técnica e continuidade",
        "R",
        8.2,
        muted,
    )
    txt(c, W - L, 27, f"{idx:02d}    /    {total:02d}", "B", 8.6, teal, "right")
    c.showPage()


def main():
    chapters = re.split(r"^## (.+)$", MD.read_text(encoding="utf-8"), flags=re.M)[1:]
    total = len(chapters) // 2
    assert total == len(pares)
    with tempfile.TemporaryDirectory() as d:
        pdf = Path(d) / "guia.pdf"
        c = canvas.Canvas(str(pdf), pagesize=A4, invariant=1)
        c.setTitle("RustSimu | Símbolos SVG e comparadores HTML")
        c.setAuthor("RustSimu • Guia de oficina")
        for i in range(total):
            page(c, i + 1, *chapters[2 * i : 2 * i + 2], total)
        c.save()
        out = HOME / "references" / "pranchas"
        out.mkdir(exist_ok=True, parents=True)
        for i in range(1, total + 1):
            sheet = Path(d) / "fig.pdf"
            c = canvas.Canvas(str(sheet), pagesize=(A, ph), invariant=1)
            placa(c, i)
            c.showPage()
            c.save()
            subprocess.run(
                [
                    "pdftoppm",
                    "-singlefile",
                    "-r",
                    "170",
                    "-png",
                    str(sheet),
                    str(out / f"{i:02d}"),
                ],
                check=True,
            )
        OUT.write_bytes(pdf.read_bytes())


if __name__ == "__main__":
    main()
