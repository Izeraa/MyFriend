# Experimento 011 — Ponte: resíduo dos triângulos × independência dos pontos

## Ideia (Izera, 2026-12-21)

Usar as fórmulas exatas e aproximadas da Matemática dos
Triângulos e os entendimentos dela para evoluir esta pesquisa.

## Ponte

Três versores u, v, w na esfera. As duas pesquisas medem a
mesma configuração com réguas diferentes:

- Triângulos: resíduo R = u+v+w, com o ponto vital
  |R|² = 3 + 2(cos a + cos b + cos c), onde a, b, c são os
  ângulos entre os pares.
- Alienígenas (004): independência I = |(u × v)·w|, com
  I² = 1 + 2 cos a cos b cos c − cos²a − cos²b − cos²c
  (determinante de Gram).

As duas falam a mesma língua mãe: o ângulo entre versores.
Verificado numericamente em 50.000 configurações.

## Casos que separam as réguas

- Equilátero no plano (120°): R = 0 e I = 0. Equilíbrio
  total nas duas leituras.
- Tetraedro regular (cos = −1/3 entre todos): |R|² = 1,
  I = 0,770. O resíduo diz "desequilibrado", a independência
  diz "bem espalhado no espaço" — as duas verdades juntas:
  a configuração perfeita em 3D não zera o resíduo, ela o
  deixa em 1.

## Leitura

R mede quanto a configuração puxa para um lado; I mede
quanto ela ocupa o espaço. Juntas, são a assinatura completa
da configuração de três pontos: direção do puxão e volume.
É a assinatura (Rx, Ry, Q) dos triângulos ganhando a terceira
dimensão que faltava.
