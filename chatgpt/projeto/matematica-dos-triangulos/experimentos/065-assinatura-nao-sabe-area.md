# Experimento 065 — em Descartes 2D, a assinatura não sabe a área

## Pergunta

Abertura da brincadeira 2D que Izera deixou para depois:
o que a assinatura (Rx, Ry) de três versores no círculo sabe —
e o que ela não sabe?

## Montagem

Triângulo inscrito no círculo de raio 1, com um lado sendo o
diâmetro. Pontos nos ângulos 0°, θ e 180°.

## Resultado exato

R = (1,0) + (cos θ, sin θ) + (−1,0) = (cos θ, sin θ).
Ou seja, |R| = 1 sempre, para qualquer θ. A direção de R
aponta para o terceiro ponto.

Mas a área muda: área = sin θ (base = diâmetro 2, altura =
sin θ, área = base × altura / 2).

- θ = 30°: |R| = 1, área = 0,500
- θ = 60°: |R| = 1, área = 0,866
- θ = 90°: |R| = 1, área = 1,000

Mesma assinatura em módulo, áreas bem diferentes. E o
equilátero continua o teto: intervalos de 120°/120°/120°,
R = 0, área = 1,299 (3√3/4), a maior possível no círculo.

## Leitura

Em 2D a verdade aparece limpa: |R| mede o desequilíbrio
angular, mas quem guarda a área é o desenho inteiro, não só
o módulo da assinatura. A direção de R entrega onde está o
ponto que falta; o tamanho, sozinho, não entrega a forma.
