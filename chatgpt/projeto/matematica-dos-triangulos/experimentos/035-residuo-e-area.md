# Experimento 035 — resíduo grande, área pequena

## Pergunta

O resíduo mede afastamento do equilíbrio. A área também cai
quando o triângulo deforma (equilátero guarda mais área para o
mesmo perímetro). As duas medidas conversam?

## Método e resultado

50.000 triângulos aleatórios, perímetro normalizado, área
relativa à área máxima agrupada por |R|:

| |R| | área média relativa |
|---|---:|
| 0,0–0,2 | 0,986 |
| 0,2–0,4 | 0,931 |
| 0,4–0,6 | 0,809 |
| 0,6–0,8 | 0,603 |
| 0,8–1,0 | 0,323 |

## Leitura

Conversam, e de forma monótona: quanto maior o resíduo, menor
a área guardada. Não é função exata — dentro de cada faixa a
área varia — mas como aproximação o resíduo estima quanto da
área máxima a forma perdeu. Para 3D isso importa: triângulo de
malha com resíduo alto é triângulo fino, quase degenerado, o
tipo que quebra normal, textura e física. O resíduo vira um
medidor barato de qualidade de triângulo, lido dos ângulos.
