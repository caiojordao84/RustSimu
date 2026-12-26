# O retrato do programa

Guarda em ficheiros de texto tudo o que o programa produz, e diz o que mudou. Uma limpeza tem de dar **zero diferenças**.

```bash
cargo run --release -p rustsimu-app --example retrato -- tirar .retrato      # antes de mexer
cargo run --release -p rustsimu-app --example retrato -- comparar .retrato   # depois
```

O que mudou fica em `.retrato/agora/`. A pasta está fora do git. Se a mudança era de propósito, vê-se se está certa e tira-se outro.

A importação de `.ct`, o APK e a impressão ficam de fora. As janelas têm um guião à parte, `janelas.py`.

As imagens dos README da raiz tiram-se com `imagens.py`, nas quatro línguas de uma vez. Não se comparam com nada: olha-se para elas.

| Ficheiro | O que tem |
|---|---|
| `album.rs` | Onde se guarda o retrato, e a comparação com outro |
| `edicao.rs` | Editar às cegas: milhares de operações sorteadas, sempre as mesmas, com o editor da aplicação |
| `imagens.py` | As imagens dos README, nas quatro línguas: abre o programa num ecrã invisível e fotografa-o |
| `janelas.py` | As janelas do programa: abre-as uma a uma num ecrã invisível e compara-as com as de antes |
| `main.rs` | Retrato do programa: tudo o que ele produz, em ficheiros de texto que se comparam |
| `pecas.rs` | A biblioteca: cada peça em todas as posições e formatos, e os textos nas quatro línguas |
| `projetos.rs` | Os projetos de exemplo: abrir, exportar em todos os formatos, guardar, relatórios, verificação, numeração, cabos e referências |
| `simulacao.rs` | A simulação passo a passo, dos projetos e de cada peça da biblioteca |
