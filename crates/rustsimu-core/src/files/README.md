# Os ficheiros

Abrir, gravar e importar projetos, em `.toml`, `.json`, `.qet`, `.cad` e `.ct`; os recentes, a recuperação e o relatório do que não passou.

`.toml`, `.json` e `.qet` guardam o projeto. O `.cad` só se importa e exporta; o `.ct` só se importa.

Os PDF, as imagens e o DXF são de [`export`](../export/README.md). As janelas de abrir e guardar são da aplicação.

**Usa:** `text`, `base`, `model`, `symbols`, `sim`, `project`, `sheet`, `library`.

| Ficheiro | O que tem |
|---|---|
| `cad.rs` e [`cad/`](cad/README.md) | O `.cad` do CADe_SIMU: uma folha, só para importar e exportar |
| `conversion.rs` | O que passou, o que ficou só como desenho e o que ficou de fora ao importar ou exportar |
| `grid_migration.rs` | Religa os cabos de projetos gravados antes de uma mudança de posição dos bornes |
| `io.rs` | Abrir e gravar um projeto, em qualquer dos formatos |
| `qet.rs` e [`qet/`](qet/README.md) | O `.qet` do QElectroTech: abrir, gravar e voltar a gravar por cima de um ficheiro de lá |
| `qet_drawing.rs` | O desenho de uma peça para um ficheiro `.qet`, o mesmo que a folha mostra |
| `recents.rs` | A lista dos ficheiros abertos ou salvos há menos tempo: um caminho por linha, do mais recente para o mais antigo |
| `recovery.rs` | Registro de falhas e cópias de recuperação de projetos não salvos |
| `report.rs` | O relatório de conversão como uma issue no GitHub já preenchida, e o `.zip` com o que o utilizador juntar |
| `sovereign.rs` | Trocar uma peça de outro programa pela nossa equivalente, com os mesmos fios |
| `starter.rs` | O circuito com que o programa abre pela primeira vez |
| [`ct/`](ct/README.md) | O `.ct` do FluidSIM |
