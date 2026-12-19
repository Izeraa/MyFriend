# Experimento 023 — resíduo como tensão na rota do entregador

## Pergunta

Continuação dos Experimentos 021 (rota sobre malha triangular) e
022 (expoente do resíduo): o resíduo de cada triângulo da malha
funciona como sinal de tensão — a rota boa evita regiões
tensionadas, ou atravessa?

## Método

Mesmas 30 cidades de 9 pontos do Experimento 021. Cada aresta da
triangulação recebe a tensão = maior |R| dos triângulos que a
compartilham. O vizinho mais próximo passa a enxergar custo
modulado: distância × (1 + α·tensão), com α variando de −0,5 a 4.
α positivo penaliza tensão (evitar), α negativo premia tensão
(atravessar). Ajuste local 2-opt e ótimo por força bruta iguais
ao 021.

## Resultado numérico

| α | razão média rota/ótimo | pior caso | ótima em |
|---:|---:|---:|---:|
| −0,5 | 1,0044 | 1,0464 | 25/30 |
| 0 | 1,0053 | 1,0464 | 24/30 |
| 0,5 | 1,0046 | 1,0441 | 24/30 |
| 1 | 1,0088 | 1,1474 | 24/30 |
| 2 | 1,0100 | 1,1474 | 23/30 |
| 4 | 1,0100 | 1,1474 | 23/30 |

## Leitura honesta

- Penalizar tensão forte (α ≥ 1) piora a rota: a rota boa não
  evita região deformada a qualquer custo.
- Premiar tensão de leve (α = −0,5) melhorou um pouco: média de
  1,0053 para 1,0044 e uma cidade a mais no ótimo. Faz sentido
  físico: triângulo deformado costuma ser triângulo comprido, e
  aresta comprida de malha frequentemente é a ponte entre grupos
  de pontos que a rota precisa atravessar.
- O efeito é pequeno e a amostra é pequena (30 cidades, 9
  pontos). É sinal para investigar, não lei.

## Próximos testes

- Cidades maiores sem força bruta, comparando α entre si e com
  heurísticas clássicas.
- Tensão definida pela direção do resíduo, não só pelo módulo:
  atravessar a favor ou contra o vetor R.
- Resíduo da malha inteira como campo, tipo mapa de tensão da
  cidade.
