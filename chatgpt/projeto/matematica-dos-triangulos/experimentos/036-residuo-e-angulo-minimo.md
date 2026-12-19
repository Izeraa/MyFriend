# Experimento 036 — resíduo e ângulo mínimo

## Pergunta

Continuação do Experimento 035: em malha 3D, o defeito clássico
é o ângulo mínimo pequeno (triângulo fino). O resíduo enxerga
esse defeito?

## Método e resultado

50.000 triângulos aleatórios, ângulo mínimo médio por faixa
de |R|:

| |R| | ângulo mínimo médio |
|---|---:|
| 0,0–0,3 | 49,5° |
| 0,3–0,6 | 35,6° |
| 0,6–0,8 | 22,7° |
| 0,8–1,0 | 11,0° |

## Leitura

Enxerga. |R| acima de 0,8 significa, em média, ângulo mínimo
perto de 11° — triângulo fino de verdade. Um limiar simples de
qualidade de malha sai daí: |R| < 0,6 mantém ângulo mínimo
médio acima de 35°. Aproximação estatística, não garantia por
triângulo, mas barata: três versores e uma soma.
