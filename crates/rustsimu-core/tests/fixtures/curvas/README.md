# Curvas de disparo de fabricantes

| Ficheiro | O que tem |
|---|---|
| `classe_10a.csv` | Relé térmico de três polos, classe 10A: segundos até disparar, por vezes a corrente de regulação |

## `classe_10a.csv`

- **Referências:** TeSys modelo d, LRD-01 a 16, 21 a 35, 3322 a 33696 e 4365 a 4369.
- **Origem:** catálogo da Schneider Electric «TeSys protection components», página 2/109, de 26/10/2001 ([cópia da RS](https://nonprod.docs.rs-online.com/88be/0900766b8140b5e3.pdf)). O documento citado nos critérios do lote D não estava acessível em 30/12/2026.
- **Condições:** corrente equilibrada em três fases a frio, em duas fases a frio, e em três fases depois de muito tempo à corrente de regulação. A temperatura é compensada entre −20 e +60 °C.
- **Limiar:** 1,14 ± 0,06 vezes a regulação. A 7,2 vezes, a norma IEC 60947-4-1 pede entre 2 e 10 s.
- **Leitura:** as curvas são tempos médios. Os pontos saíram das linhas do desenho vetorial, entre as linhas da grelha vizinhas; a grelha está certa a cerca de 5 % no tempo. O catálogo não dá a banda dos tempos: o ensaio usa a que resulta da tolerância do limiar.
