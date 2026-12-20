# Experimento 055 — o entregador na esfera: P angular medido

## Ideia (Izera, 2026-12-20)

Se P é resposta angular na esfera de Descartes 3D, o caminho
até ele é o ângulo, e o n² mede o caminho e a volta.

## Teste

Entregas como versores na esfera, caminho medido em ângulo
(arco entre versores). Vizinho angular mais próximo + 2-opt,
40 cidades por tamanho:

- 9 entregas: 89 testes em média (n² = 81), caminho 8,145 rad
- 12 entregas: 192 testes (n² = 144), caminho 9,252 rad
- 14 entregas: 274 testes (n² = 196), caminho 10,200 rad

## Leitura

Na esfera o custo de construir continua na casa do n², como
na cidade plana do Experimento 054 — um pouco acima, porque
na esfera todo ponto enxerga todo ponto, sem borda para
podar. O caminho é ângulo de verdade: 8 a 10 radianos de
viagem, mais que uma volta completa (2π ≈ 6,28). Ida e volta
medidas em giro, como a leitura angular previa.

## Limites

Sem ótimo exato conferido na esfera; comparação é de custo de
construção, não de qualidade contra o ótimo.
