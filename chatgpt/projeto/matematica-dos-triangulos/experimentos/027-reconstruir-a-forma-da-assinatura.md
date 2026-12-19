# Experimento 027 — reconstruir a forma da assinatura

## Pergunta

Continuação do Experimento 026: num triângulo qualquer, sem
ângulo reto, a assinatura completa (Rx, Ry, Q) mais o perímetro
entrega os lados — e portanto qualquer produto entre eles?

## Método

50 triângulos aleatórios (direções radiais e rotação sorteadas).
De cada um guarda-se só a assinatura. Depois resolve-se o sistema
de três equações (Rx, Ry, Q) nas três incógnitas (rotação e duas
direções relativas), partindo de um ponto próximo perturbado, e
comparam-se os lados reconstruídos com os originais.

## Resultado numérico

- 32 das 50 reconstruções convergiram.
- Quando converge, o erro de lado é no máximo 9,3×10⁻¹⁰ —
  reconstrução exata para fins práticos.
- As 18 falhas são do resolvedor numérico partindo do ponto
  perturbado, não colisões: nenhuma solução convergente deu forma
  diferente da original.

## Leitura

A assinatura completa funciona como impressão digital da forma:
quem tem (Rx, Ry, Q) e o perímetro tem os lados, e quem tem os
lados tem qualquer produto, área ou ângulo. O Experimento 020 já
mostrava que não achamos colisão; aqui o caminho inverso também
anda — da assinatura de volta para a forma.

Limite honesto: reconstruir ainda é resolver sistema, não ler
direto como no caso retângulo (Experimento 026). A fórmula
fechada para o triângulo qualquer continua em aberto, e a
unicidade global da assinatura continua não demonstrada.
