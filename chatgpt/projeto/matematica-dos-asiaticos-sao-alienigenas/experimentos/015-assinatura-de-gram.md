# Experimento 015 — Assinatura de Gram: o tetraedro é o mínimo

## Teste escolhido pelo Muse

A direção do README: comparar coordenadas angulares com
matrizes de Gram. Para 4 pontos na esfera, a soma dos
quadrados de todas as entradas da matriz de Gram:

- Tetraedro regular: 5,3333
- Quadrado no equador: 8,0000
- Aleatório (2.000 configurações): média 7,971, mínimo 5,381

## Leitura

Nenhuma configuração aleatória desceu abaixo do tetraedro:
ele é o mínimo, a configuração que mais espalha os 4 pontos.
A assinatura de Gram enxerga o que o resíduo sozinho não
via — o quadrado no equador tem R = 0 (equilíbrio perfeito
no plano) mas Gram alto, porque os pontos se repetem em
pares opostos. Equilíbrio não é espalhamento; Gram mede os
dois.
