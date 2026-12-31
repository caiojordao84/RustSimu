# O arranque e o que está aberto

O estado, os projetos abertos, abrir e guardar, a recuperação, a língua e a placa gráfica.

Um campo novo de `State` que seja do projeto tem de ir também na troca de `open.rs`, senão passa de um separador para o outro.

O que a folha e as janelas fazem está em [`sheet/`](../sheet/README.md) e em [`windows/`](../windows/README.md).

| Ficheiro | O que tem |
|---|---|
| `bundled.rs` | Símbolos levados dentro da aplicação (no Android, os `assets` do APK) |
| `desktop.rs` | Janelas de abrir e salvar do sistema, no computador (`rfd`) |
| `engine.rs` | A simulação de um projeto pesado noutra thread, para as imagens não esperarem por ela |
| `files.rs` | Abrir, salvar e trocar de projeto |
| `gpu.rs` | A folha na placa gráfica: as formas do núcleo desenhadas pelo femtovg numa textura. Entre duas imagens só refaz os sítios que mudaram. O OpenGL do sistema está em `gpu/native.rs` e o WebGL em `gpu/web.rs` |
| `language.rs` | A língua da aplicação |
| `link.rs` | Ligar os botões e as janelas do Slint às funções que mudam o que está aberto |
| `models.rs` | Atualizar as listas que o Slint mostra sem as recriar |
| `open.rs` | Os projetos abertos ao mesmo tempo, cada um no seu separador |
| `pace.rs` | O registo do ritmo das imagens, dos passos e dos comandos, para medir a fluidez |
| `picker.rs` | Seletor de ficheiros do Android |
| `projects.rs` | Os projetos que o menu mostra: uma pasta com ficheiros que o núcleo sabe abrir |
| `recover.rs` | O que a sessão anterior deixou por salvar: recuperar, decidir depois ou descartar |
| `start.rs` | Criar a janela, ligar tudo e pôr os relógios a andar |
| `state.rs` | O que está aberto: o projeto, a simulação, a vista da folha e onde tudo se guarda |
| `web.rs` | A aplicação numa página: abrir, guardar no navegador e descarregar. As mesmas funções de `desktop.rs` |
| `worker.rs` | Thread que desenha a folha, para a interface nunca esperar pelo desenho |
