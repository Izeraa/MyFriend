# Experimento 021 — rota do entregador sobre malha triangular

## Origem da ideia (Izera, 2026-12-19)

A pesquisa começou com uma ideia maluca: a multiplicação asiática
multiplica por intersecção visual de linhas, sem conta armada.
Como usar triângulos para fazer esse tipo de cálculo visual?
E o P = NP dito como entregador fazendo entregas numa cidade sem
repetir: e se usássemos a matemática dos triângulos para calcular
a rota, assim como a multiplicação asiática é visual?

## Pergunta deste experimento

Se a cidade (pontos de entrega) virar uma malha triangular
(triangulação de Delaunay), a rota calculada só enxergando as
arestas dos triângulos chega perto da rota ótima?

## Método

- 30 cidades aleatórias, 9 pontos cada (semente fixa).
- Ótimo por força bruta (todas as permutações).
- Rota visual: vizinho mais próximo restrito às arestas da
  triangulação (fallback livre só se nenhum vizinho de triângulo
  restar), seguido de melhoria local 2-opt.

## Resultado numérico

- Razão média rota/ótimo: 1,0053 (0,53% acima do ótimo).
- Pior caso: 1,0464 (4,64% acima).
- Rota exatamente ótima em 24 das 30 cidades.

## Leitura honesta

A malha triangular enxerga quase tudo que importa: as arestas
curtas da rota boa quase sempre são arestas de algum triângulo da
malha. Isso é heurística boa, não solução de P = NP: o 2-opt ainda
é busca, e nada aqui prova que a forma resolve o problema geral.
O que o experimento mostra é que a geometria poda o espaço de
rotas de forma brutal sem perder quase nada — o mesmo espírito da
multiplicação visual: a forma faz parte do cálculo.

## Próximos testes

- Cidades maiores (20, 50 pontos) comparando com heurísticas
  clássicas sem malha.
- Usar o resíduo vetorial dos triângulos da malha como sinal de
  onde a rota está "tensionada".
- Contar quantas arestas da rota ótima pertencem à triangulação.
