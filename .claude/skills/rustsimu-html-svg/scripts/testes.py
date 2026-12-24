#!/usr/bin/env python3
"""Exercício de continuação e falhas deliberadas em arquivos temporários."""

import math
from pathlib import Path
import tempfile
import unittest
import xml.etree.ElementTree as ET

from adicionar import gerar
from revisao import PADRAO, conferir, sem_marca_de_motor, vetores

AULA = PADRAO.parent.parent / "exercicio-7000" / "secao.json"


class TesteDeRevisao(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.base = PADRAO.read_text(encoding="utf-8")
        cls.html = gerar(PADRAO, AULA)
        cls.blocos = vetores(cls.html)

    def avaliar(self, pagina, anterior=None):
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / "ensaio.html"
            f.write_text(pagina, encoding="utf-8")
            return conferir(f, anterior)

    def test_continuacao(self):
        novos = set(self.avaliar(self.html, PADRAO)) - set(vetores(self.base))
        self.assertEqual(
            novos, {("7000", v, s) for v in ("atual", "A") for s in ("0", "1")}
        )
        for s in ("0", "1"):
            r = ET.fromstring(self.blocos["7000", "A", s])
            line = r.find(f'.//{{*}}g[@id="rs7000-{s}-Blade"]/{{*}}line')
            x, y, a, b = [float(line.get(k)) for k in ("x1", "y1", "x2", "y2")]
            self.assertEqual((x, y), (0, 72))
            self.assertAlmostEqual(math.hypot(a - x, b - y), 48, delta=0.001)
            inclinacao = math.degrees(math.atan2(a - x, y - b))
            self.assertAlmostEqual(inclinacao, (-20 if s == "0" else 20), delta=0.001)
            self.assertAlmostEqual(b, 26.895, delta=0.001)
            self.assertAlmostEqual(
                (y - 34) * (a - x) / (y - b),
                (-13.831 if s == "0" else 13.831),
                delta=0.001,
            )

    def test_contato_7000_rejeita_fio_e_fechamento_invertido(self):
        old = self.blocos["7000", "A", "1"]
        for a, b, falha in [
            ('x2="16.417" y2="26.895"', 'x2="0" y2="24"', "lâmina inclinada"),
            ('x2="16.417"', 'x2="-16.417"', "apenas no fechamento"),
            ('x2="21" y2="34"', 'x2="0" y2="34"', "barra horizontal"),
        ]:
            with self.subTest(falha=falha):
                self.assertIn(a, old)
                with self.assertRaisesRegex(ValueError, falha):
                    self.avaliar(self.html.replace(old, old.replace(a, b)))

    def test_regressao_em_bloco_anterior(self):
        old = self.blocos["3012", "A", "fixo"]
        with self.assertRaisesRegex(ValueError, "Vetor anterior modificado"):
            self.avaliar(
                self.html.replace(old, old.replace("<svg ", "<svg  ", 1)), PADRAO
            )

    def test_falhas_de_geometria(self):
        old = self.blocos["7000", "A", "1"]
        for a, b, msg in [
            ('data-pin="1"', 'data-pin="0"', "Índice duplicado"),
            ('cy="96"', 'cy="72"', "Bornes móveis"),
            ('viewBox="-44', 'viewBox="-43', "Enquadramento divergente"),
            ("</svg>", "<text>14</text></svg>", "Elemento incompatível"),
            ("<style>", "<style-errado>", "CSS ausente"),
        ]:
            with self.subTest(falha=msg):
                novo = (
                    old.replace(a, b).replace("</style>", "</style-errado>")
                    if a == "<style>"
                    else old.replace(a, b)
                )
                self.assertNotEqual(novo, old)
                with self.assertRaisesRegex(ValueError, msg):
                    self.avaliar(self.html.replace(old, novo))

    def test_cartucho_no_neutro(self):
        g = '<g id="rs5004-1-Neutral">'
        with self.assertRaisesRegex(ValueError, "Proteção desenhada em N"):
            self.avaliar(self.html.replace(g, g + '<rect width="14" height="42"/>'))

    def test_duplicata_e_estado_ausente(self):
        old = self.blocos["7000", "A", "1"]
        with self.assertRaisesRegex(ValueError, "Vetor duplicado"):
            self.avaliar(self.html.replace(old, old + old))
        with self.assertRaisesRegex(ValueError, "Legendas de estado"):
            self.avaliar(self.html.replace(old, ""))

    def test_so_a_marca_do_motor_pode_ser_texto(self):
        texto = '<text x="1" data-texto="exato">{}</text>'.format
        self.assertEqual(sem_marca_de_motor("1004", texto("M") + texto("3~")), "")
        # K, L e M também são bornes do rotor bobinado: a letra do motor só entra uma vez.
        self.assertEqual(sem_marca_de_motor("1004", texto("M") * 2), texto("M"))
        for code, nome in [("1004", "K"), ("1000", "U1"), ("7000", "M"), ("1009", "M")]:
            with self.subTest(code=code, nome=nome):
                self.assertEqual(sem_marca_de_motor(code, texto(nome)), texto(nome))
        self.assertIn("<text", sem_marca_de_motor("1000", "<text>M</text>"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
