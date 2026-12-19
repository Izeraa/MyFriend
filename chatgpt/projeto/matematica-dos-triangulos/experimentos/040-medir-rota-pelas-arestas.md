# Experimento 040 — medir a rota pelas arestas

## Pergunta

Ideia do Izera: ajustar as fórmulas do SOH CAH TOA e medir o
caminho pelas arestas. Cada aresta é hipotenusa; seno e cosseno
dizem quanto dela anda em cada direção. Na prática do teste:
custo da aresta = distância × (1 + α·alinhamento com o
resíduo), agora com α pequeno, na cidade de 20 entregas do
Experimento 039, 50 cidades.

## Resultado

- α = −0,1 (a favor): razão média 1,0036, venceu 4/50.
- α = −0,2 (a favor): 1,0089, venceu 5/50.
- α = +0,1 (contra, leve): 0,9983, venceu 6/50 — levemente
  melhor que só distância, em média.

## Leitura honesta

Na cidade maior, premiar levemente atravessar contra o resíduo
ajuda um fio (0,17% em média); a favor atrapalha. Sinal pequeno
e oposto ao da cidade pequena — a leitura pelas arestas existe,
mas o sinal troca com o tamanho da cidade. Não é lei; é
aproximação que pede mais cidades e α ainda menor para
confirmar.
