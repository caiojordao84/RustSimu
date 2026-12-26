# Idiomas do RustSimu

A primeira abertura usa o idioma do sistema: português, espanhol ou, para qualquer outro, inglês. Para trocar, escolha o idioma pelo menu de visualização ou pelas configurações gerais; no tablet e no celular, pelo menu Projetos. A tela muda imediatamente, e o RustSimu guarda a escolha.

| Idioma | Código | Menu direto | Nas configurações |
| --- | --- | --- | --- |
| Português (Brasil) | `pt-BR` | Exibir → Idioma | Exibir → Configurações... → Idioma da interface |
| Português (Portugal) | `pt-PT` | Ver → Idioma | Ver → Definições... → Idioma da interface |
| Español (Latinoamérica) | `es-419` | Ver → Idioma | Ver → Configuración... → Idioma de la interfaz |
| English (United States) | `en-US` | View → Language | View → Settings... → Interface language |

Os nomes dos idiomas permanecem na língua de origem. Assim, quem abrir uma máquina de laboratório configurada em outro idioma pode reconhecer a opção desejada.

## Glossário para as aulas

| Brasil | Portugal | América Latina | Estados Unidos |
| --- | --- | --- | --- |
| Arquivo | Ficheiro | Archivo | File |
| Salvar | Guardar | Guardar | Save |
| Grade | Grelha | Cuadrícula | Grid |
| Carimbo | Legenda | Rótulo | Title block |
| Lista de peças | Lista de peças | Lista de materiales | Parts list |
| Contator | Contactor | Contactor | Contactor |
| Contato normalmente aberto (NA) | Contacto normalmente aberto (NA) | Contacto normalmente abierto (NA) | Normally open contact (NO) |
| Contato normalmente fechado (NF) | Contacto normalmente fechado (NF) | Contacto normalmente cerrado (NC) | Normally closed contact (NC) |
| Botão pulsador | Botão de pressão | Pulsador | Pushbutton |
| Relé térmico | Relé térmico | Relé térmico | Thermal overload relay |
| Disjuntor-motor | Disjuntor de motor | Guardamotor | Motor protection circuit breaker |
| Disjuntor termomagnético | Disjuntor magnetotérmico | Interruptor termomagnético | Thermal-magnetic circuit breaker |
| Partida direta | Arranque direto | Arranque directo | Direct-on-line starter |
| Parada de emergência | Paragem de emergência | Parada de emergencia | Emergency stop |
| Vazão nominal | Caudal nominal | Caudal nominal | Rated flow |

A troca de idioma conserva os bornes e a lógica elétrica. No exercício de partida direta, por exemplo, o contato auxiliar 13–14 aparece como NA em português e espanhol e como NO em inglês. O contato 21–22 aparece como NF em português e NC em espanhol e inglês.

## Mensagens de erro

Quando um arquivo não abre, não é salvo ou não é exportado, a mensagem inteira aparece no idioma escolhido: o que falhou e o motivo. Termos usados:

| Brasil | Portugal | América Latina | Estados Unidos |
| --- | --- | --- | --- |
| Arquivo temporário | Ficheiro temporário | Archivo temporal | Temporary file |
| Pasta | Pasta | Carpeta | Folder |
| Cabeçalho | Cabeçalho | Encabezado | Header |
| Sem permissão de acesso | Sem permissão de acesso | Sin permiso de acceso | Permission denied |
| Somente para leitura | Só de leitura | De solo lectura | Read-only |
| Cota de disco | Quota de disco | Cuota de disco | Disk quota |
| Dados compactados | Dados comprimidos | Datos comprimidos | Compressed data |
| XML malformado | XML mal formado | XML mal formado | Malformed XML |
| Elemento raiz | Elemento raiz | Elemento raíz | Root element |
| Truncado | Truncado | Truncado | Truncated |

Duas partes ficam como vieram: o código numérico do sistema operacional e o trecho marcado como "detalhe técnico", que é o texto em inglês da biblioteca que leu o JSON, o TOML ou o XML. Um erro raro do sistema, sem tradução prevista, também aparece como o sistema o escreveu. O registro de falhas (`erros.log`) usa o português do Brasil em qualquer idioma.

## Uso do mesmo projeto por turmas diferentes

- A busca aceita os nomes da paleta nos quatro idiomas e os nomes originais. Pesquise por `NF` ou `NC` para encontrar contatos normalmente fechados. Para os normalmente abertos, use `NA` ou `NO`. Os códigos internos continuam iguais.
- O programa traduz os rótulos do carimbo e da lista de peças. Os títulos das folhas já criadas, as TAGs, os textos do desenho, as descrições manuais e os valores pertencem ao projeto e permanecem como foram escritos.
- Os preços digitados e a moeda escolhida pertencem ao projeto. Em inglês, a lista, o PDF e o CSV mostram os valores calculados com ponto decimal. O CSV mantém o ponto e vírgula entre colunas.
- Bibliotecas externas podem trazer nomes em outros idiomas. Para os símbolos do QElectroTech, o programa usa a tradução disponível ou conserva o nome da biblioteca.
- Para compartilhar um projeto com várias folhas, use `.json`, `.toml` ou `.qet`. A exportação para `.cad` leva uma única folha.

## Fontes de terminologia

Para contatos auxiliares e contatores, foram consultados a [Schneider Electric Brasil](https://blog.se.com/br/gestao-de-energia/2022/06/14/o-que-e-um-contator-e-qual-sua-funcao/), o [catálogo português de contactos auxiliares](https://www.se.com/pt/pt/product/LA1KN11M/tesys-k-bloco-de-contactos-auxiliares-1na-%2B-1nf-terminais-parafuso/), o [catálogo argentino de contactores](https://www.se.com/ar/es/product/LC1E1210B7/contactor-12a-3p-24vca-50-60hz-contacto-auxiliar-na/) e o [catálogo de controle industrial dos EUA](https://iportal.se.com/Contents/docs/0100CT1501_SEC-16.PDF#page=117).

O espanhol latino-americano usa vocabulário de comando e proteção encontrado em materiais da [Schneider Electric Argentina](https://www.se.com/ar/es/faqs/FA164846/), da [Universidad Nacional de Misiones](https://aulavirtual.fio.unam.edu.ar/pluginfile.php/340867/mod_resource/content/1/Simbolos%20el%C3%A9ctricos.pdf#page=10) e nos catálogos venezuelanos da [Servieleca](https://www.servieleca.com.ve/catalogos/telemecanique/mandocontrol.pdf#page=80) e da [GEDISA](https://www.gedisa.com.ve/recientes_aun/catalogos/electricos/libreria_cortem/libreria/FASCICULO%20T.pdf#page=25).

A terminologia de válvulas e vazão segue as fichas e os catálogos da Festo para [Brasil](https://ftp.festo.com/Public/PNEUMATIC/SOFTWARE_SERVICE/Datasheet/PT_BR/151844.pdf#page=1), [Portugal](https://www.festo.com/pt/pt/a/163191), [Argentina](https://www.festo.com/ar/es/a/8198615) e [Estados Unidos](https://www.festo.com/us/en/c/products/valves-and-valve-manifolds/directional-control-valves-id_pim115).

As mensagens de erro foram comparadas com as traduções oficiais da glibc, GLib, JSON-GLib e GdkPixbuf para português do Brasil, português de Portugal e espanhol. Esses catálogos usam o espanhol da Espanha; por isso, para a América Latina, a redação adota "archivo", "carpeta" e "encabezado" em vez de "fichero", "directorio" e "cabecera".

## Manutenção

Os textos da interface ficam em [catalog.rs](../../crates/rustsimu-core/src/text/i18n/catalog.rs). Os nomes técnicos vindos dos catálogos ficam em [components.rs](../../crates/rustsimu-core/src/text/i18n/components.rs). Cada linha segue a ordem `pt-BR`, `pt-PT`, `es-419`, `en-US`. As mensagens com valores variáveis usam `{}` na mesma ordem nos quatro idiomas. Os testes verificam duplicatas, marcadores, cobertura da paleta, seleção de idioma e preservação do conteúdo do projeto.

Os erros das camadas de baixo nascem com `failure!("frase {}: {}", valor; causa)`, em [failure.rs](../../crates/rustsimu-core/src/text/failure.rs), e só viram texto na tela, com `text_in(idioma)`. Uma frase nova precisa da sua linha em `catalog.rs`; o teste `todas_as_mensagens_tecnicas_tem_traducao` lê o código e aponta as que faltam.
