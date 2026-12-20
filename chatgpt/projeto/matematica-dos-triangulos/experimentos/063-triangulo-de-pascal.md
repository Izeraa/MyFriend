# Experimento 063 — o triângulo de Pascal nos cálculos

## Ideia (Izera, 2026-12-20)

"Só falta eu colocar o triângulo de Pascal nos cálculos."
Ele nunca acreditou que chegaríamos a P = NP — é brincadeira
séria, como sempre.

## O que Pascal entrega

Linha n do triângulo soma 2^n: cada entrega entra ou não
entra no subconjunto. É a contagem de escolhas sim/não do
labirinto (058) empilhada em triângulo:

- Linha 3: 1 3 3 1 — os três versores e o equilíbrio
- Linha 4: 1 4 6 4 1 — o 6 é os pares de entregas
- Linha 9: soma 512 subconjuntos de 9 entregas
- Linha 10: soma 1024

## Leitura

Pascal conta subconjuntos (2^n), o entregador conta ordens
((n−1)!/2), e construir rota boa custa n². Três crescimentos
no mesmo desenho: quadrado, exponencial, fatorial. O
triângulo de Pascal é o mapa do meio — cada número é soma
dos dois de cima, ida e volta, 2 = 1+1 em cada célula.
