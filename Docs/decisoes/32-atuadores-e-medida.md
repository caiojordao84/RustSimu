# Um atuador anda com a força que lhe sobra

**Decidido em** 27/12/2026. O utilizador aprovou os 23 desenhos no mesmo dia.

## O que se decidiu

- **Um cilindro é uma conta de forças:** a pressão de cada câmara na área dela, menos a mola, o atrito, o peso conforme o ângulo e a força de fora. O que sobra acelera a massa. Um cilindro parado só arranca quando vence o atrito de arranque.
- **A velocidade sai do ar,** que entra e sai pelas vias. Não há uma velocidade escolhida.
- **O amortecimento** é a agulha por onde o ar sai no fim do curso: a abertura vezes a velocidade de referência. O fixo vale 10 %.
- **Um cilindro configurável** tem todas as combinações de ação, haste e amortecimento. Mudar uma escolha muda o desenho e nunca o sítio das vias.
- **O avanço por mola** conta a posição a partir do repouso, que é avançado.
- **O de várias posições** são dois êmbolos que se encontram: a via 1 leva à posição do meio, a 2 ao fim, a 3 recua.
- **Um motor de ar** faz o binário da pressão vezes a cilindrada, contra o atrito, a inércia e a carga. O de escape central segue a placa dele.
- **O rotativo com carga** levanta um peso: o braço pesa conforme o ângulo, a contar da montagem que se escolhe.
- **Um músculo** puxa muito no princípio e perde força ao encolher, até nada no fim.
- **Os medidores** leem a rede e não a mudam. O erro de um manómetro é uma avaria com ganho e desvio.
- **Um projeto antigo guarda as medidas:** os cilindros dele ficam com os 32 e 12 mm e os 10 g que tinham. A versão da grelha passou a 9.

## O que se assumiu

As fichas não dão estes números:

| | |
|---|---|
| Força dos músculos a 6 bar | 472, 1500 e 6000 N, conforme o tamanho |
| Entrada das câmaras com amortecimento | 5000 l/min |
| Motor dado por parado | Abaixo de 0,05 rpm |

## O que ficou de fora

- O contacto de impulsos de um motor muda uma vez por passo da simulação: com muitos impulsos por volta e o motor depressa, contam-se menos do que os que há.
- O travão e as guias dos cilindros que alguns ficheiros trazem.
- Os 10 atuadores com a eletroválvula embutida, que são nossos e se provam à parte.

## Onde se vê

`crates/fluidos/src/rede/embolo.rs` e `crates/fluidos/src/motor/atuadores.rs`; em `rustsimu-core`, `symbols/params/actuators.rs`, `symbols/pneu/cilindro/` e `sim/fluids/`; as provas em `tests/pecas/{atuadores,rotacao,musculos,medida}.rs`, contra uma conta feita à parte.
