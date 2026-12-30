#!/usr/bin/env python3
"""Junta os símbolos e os exemplos num só ficheiro, para a página os descarregar de uma vez.

Dos exemplos só vão os que estão no repositório: um projeto de quem compila não se publica por engano.

Uso: dados.py <destino.gz>. O formato está em `crates/rustsimu-core/src/base/disk/memory.rs`."""
import gzip
import pathlib
import struct
import subprocess
import sys

RAIZ = pathlib.Path(__file__).resolve().parents[2]
EXEMPLOS = {".toml", ".json", ".cad", ".qet"}

ficheiros = [p for p in (RAIZ / "simbolos").rglob("*") if p.is_file()]
no_git = subprocess.run(["git", "ls-files", "-z", "Projetos"], cwd=RAIZ, capture_output=True, text=True, check=True)
exemplos = [RAIZ / nome for nome in no_git.stdout.split("\0") if nome]
ficheiros += [p for p in exemplos if p.suffix in EXEMPLOS]
junto = bytearray()
for p in sorted(ficheiros):
    nome, bytes_ = str(p.relative_to(RAIZ)).encode(), p.read_bytes()
    junto += struct.pack("<I", len(nome)) + nome + struct.pack("<I", len(bytes_)) + bytes_
pathlib.Path(sys.argv[1]).write_bytes(gzip.compress(bytes(junto), 9, mtime=0))
print(len(ficheiros), "ficheiros")
