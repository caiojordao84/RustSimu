# Símbolos do programa: as bibliotecas IEC e QET

> Em vigor desde 25/12/2026. Substitui o catálogo `symbols_qet/catalog.json` e os nomes
> `000-00001-0.svg` da decisão D2 (06/11/2026), que ficam no histórico do git.

Os símbolos com que o programa vem estão em duas pastas, cada uma com um `biblioteca.toml` e um
`.svg` por desenho:

```text
simbolos/
├── IEC/    os nossos: as peças elétricas do programa
└── QET/    os da coleção de elementos do QElectroTech (CC BY 3.0)
```

As peças de ar e de óleo são desenhadas pelo código (`crates/rustsimu-core/src/symbols/pneu`), porque o
carretel e o êmbolo se movem, e não têm ficheiro aqui.

## O ficheiro `biblioteca.toml`

É o formato das bibliotecas do utilizador (`rustsimu_core::library::libraries`), com mais alguns campos.
Quem copiar a pasta `IEC` para as suas bibliotecas fica com as mesmas peças.

```toml
[[symbols]]
id = "00001"
name = "Motor Assíncrono Trifásico"
group = "Motores"
like = "t1000"
kind = "motor"
slug = "1000_motor_assíncrono_trifásico"
drawing = "1000-motor-assincrono-trifasico.svg"
active = "1000-motor-assincrono-trifasico-1.svg"
terminals = [
    { name = "U1", x = 0, y = 0 },
]
```

| Campo | O que é |
|---|---|
| `id` | Cinco algarismos hexadecimais, de um só símbolo nas duas bibliotecas. **Não muda:** os projetos guardam-no |
| `slug` | O nome de origem. **Não muda**, pela mesma razão |
| `name`, `name_en` | O nome em português e, no QET, em inglês |
| `like` | IEC: a peça de que é o desenho (`t1000`: tipo 1000) |
| `kind` | O que é na simulação (`CanonicalKind`, em `canonical.rs`) |
| `category` | QET: a pasta na coleção de origem. A primeira parte é o domínio: `electric`, `pneumatic` ou `hydraulic` |
| `drawing`, `active` | O desenho em repouso e o da peça acionada |
| `positions` | Os desenhos das outras posições de uma chave seletora |
| `terminals` | Os bornes, em 48 por módulo da folha, a partir da âncora |

O nome de um `.svg` é o do símbolo, em minúsculas e sem acentos; o da peça acionada acaba em `-1`,
os das outras posições em `-2`, `-3`.

## Quem as lê

`crates/rustsimu-core/src/symbols/canonical.rs`. Uma peça nossa não tem caminhos no código:
`SymbolDef::svg_paths()` pergunta à biblioteca IEC pelo `like`. Os testes de `canonical/tests.rs`
conferem que cada `.svg` da pasta é de um símbolo, que nenhum falta, que os `id` não se repetem e que
a IEC diz o mesmo que as peças do programa.

## Mudar ou juntar

- **Uma peça nossa:** `python3 .claude/skills/simbolos-rustsimu/scripts/catalogo.py <tipo> <pasta>`,
  com `<tipo>-0.svg` e `<tipo>-1.svg` na pasta. Uma peça nova leva também o `kind` e o grupo.
- **Elementos do QElectroTech:** `cargo run -p rustsimu-core --bin elmt2svg -- <pasta com .elmt>`.
  Converte-os e junta-os à QET; os que já lá estão ficam como estavam.
