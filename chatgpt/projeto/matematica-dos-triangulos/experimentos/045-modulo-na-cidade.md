# Experimento 045 — soma em módulo na cidade do entregador

## Pergunta

A soma em módulo do Experimento 044 (ideia de Izera) ajuda na
rota da cidade, contra a soma vetorial ingênua que a rotação
engana?

## Teste

30 cidades aleatórias, 9 entregas, ótimo por força bruta.
Vizinho mais próximo + ajuste local 2-opt, três custos:

- Distância pura: média 1,0049 do ótimo, ótima em 25/30
- Módulo + preço da virada (lei dos cossenos, peso 0,1):
  média 1,0052, ótima em 24/30
- Soma vetorial ingênua acumulada: média 1,0072, ótima em 21/30

## Leitura honesta

A ingênua é a pior das três: a rotação engana mesmo, como
Izera disse. O módulo protege o caminho (fica colado na
distância pura), mas neste peso o preço da virada não melhora
a rota — sinal pequeno, não lei. O valor do módulo aqui é não
perder o rumo, não encurtar a viagem.

## Limites

Peso da virada fixo em 0,1; outros pesos e cidades maiores
podem mudar o quadro. 2-opt no fim pode apagar diferença que
o custo criou no caminho.
