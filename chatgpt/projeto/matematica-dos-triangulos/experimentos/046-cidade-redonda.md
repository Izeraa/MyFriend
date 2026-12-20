# Experimento 046 — a cidade é redonda

## Ideia (Izera, 2026-12-20)

A cidade não é quadrada, é redonda — e redondo é formado por
infinitos triângulos com o vértice no centro.

## Teste 1: rota na cidade redonda

30 cidades, 9 entregas, ótimo por força bruta, vizinho mais
próximo + 2-opt:

- Quadrada: média 1,0049 do ótimo, ótima em 25/30
- Redonda (pontos no disco): média 1,0061, ótima em 25/30

A forma da cidade quase não muda a dificuldade da rota.

## Teste 2: o círculo por triângulos

Área somando n triângulos do centro (raio 1):

- 3 triângulos: 1,299
- 6: 2,598
- 12: 3,000
- 100: 3,140
- 10.000: 3,141592 — o pi, montado peça por peça

## Leitura

O círculo é o limite dos triângulos: cada fatia é um
triângulo, e somando fatias a área vira pi. A cidade redonda
é a mesma malha, só que a borda é curva porque os triângulos
ficaram finos demais para ver a aresta.
