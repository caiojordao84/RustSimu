#!/usr/bin/env python3
"""Usa o Cargo do checkout informado. Não edita a árvore de fontes."""

from pathlib import Path
import argparse, json, os, subprocess, tempfile

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("repo", type=Path, help="raiz do RustSimu com Cargo.toml")
cmd = p.add_subparsers(dest="acao", required=True)
a = cmd.add_parser(
    "catalogo", help="extrai uma categoria de SymbolCategory ou um tipo numérico"
)
a.add_argument("grupo")
a.add_argument("destino", type=Path)
cmd.add_parser("validar", help="relê os arquivos N-A-estado.svg").add_argument(
    "pasta", type=Path
)
args = p.parse_args()
repo = args.repo.resolve()
if not (repo / "crates/rustsimu-core/src/symbols/mod.rs").exists():
    p.error("Informe a raiz do projeto RustSimu")
if args.acao == "catalogo":
    folder = args.destino.resolve()
    if folder.exists():
        p.error("O destino deve ser uma pasta nova")
    params = ["catalogo", args.grupo, str(folder)]
else:
    if not args.pasta.is_dir():
        p.error("Pasta ausente")
    params = ["validar", str(args.pasta.resolve())]
build = subprocess.run(
    [
        "cargo",
        "build",
        "--locked",
        "-p",
        "rustsimu-core",
        "--lib",
        "--message-format=json-render-diagnostics",
    ],
    cwd=repo,
    stdout=subprocess.PIPE,
    text=True,
    check=True,
)
libs = [
    Path(f)
    for m in map(json.loads, build.stdout.splitlines())
    if m.get("reason") == "compiler-artifact" and m["target"]["name"] == "rustsimu_core"
    for f in m["filenames"]
    if f.endswith(".rlib")
]
if len(libs) != 1:
    p.error("Confira o nome do crate e o resultado do Cargo")
lib = libs[0]
deps = lib.parent if lib.parent.name == "deps" else lib.parent / "deps"
with tempfile.TemporaryDirectory(prefix="rs-catalogo-") as tmp:
    exe = Path(tmp) / ("ponte.exe" if os.name == "nt" else "ponte")
    subprocess.run(
        [
            "rustc",
            "--edition=2021",
            str(Path(__file__).resolve().with_suffix(".rs")),
            "--extern",
            "rustsimu_core=" + str(lib),
            "-L",
            "dependency=" + str(deps),
            "-o",
            str(exe),
        ],
        cwd=repo,
        check=True,
    )
    if args.acao == "catalogo":
        folder.mkdir(parents=True)
    subprocess.run([str(exe), *params], cwd=repo, check=True)
