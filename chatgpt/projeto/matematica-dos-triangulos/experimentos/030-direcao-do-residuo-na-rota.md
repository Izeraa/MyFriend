# Experimento 030 — a direção do resíduo na rota

## Pergunta

Continuação do Experimento 023: lá, premiar o módulo da tensão
ajudou um pouco. E a direção? Atravessar a aresta a favor do
vetor-resíduo do triângulo ajuda mais que atravessar contra?

## Método

Mesmas 30 cidades de 9 pontos. O custo de atravessar a aresta
passa a ser distância × (1 + α·alinhamento), onde alinhamento é
o produto escalar do resíduo do triângulo com a direção da
travessia. α negativo premia atravessar a favor do resíduo;
α positivo premia atravessar contra.

## Resultado numérico

| regra | razão média | pior caso | ótima em |
|---|---:|---:|---:|
| só módulo, α=−0,5 (023) | 1,0044 | 1,0464 | 25/30 |
| direção a favor, α=−0,5 | 1,0025 | 1,0464 | 26/30 |
| direção a favor, α=−1,0 | 1,0050 | 1,0464 | 25/30 |
| direção contra, α=+0,5 | 1,0069 | 1,0949 | 25/30 |

## Leitura

A direção carrega informação que o módulo não carrega: atravessar
a favor do resíduo melhorou a média de 1,0044 para 1,0025 e
ganhou mais uma cidade no ótimo. Faz sentido com a leitura do
023: o resíduo aponta para onde a forma puxa, e a rota boa
atravessa a ponte no sentido do puxão. Amostra pequena, sinal
pequeno — mas os dois sinais (módulo e direção) apontam para o
mesmo lugar: o resíduo sabe algo sobre a rota.
