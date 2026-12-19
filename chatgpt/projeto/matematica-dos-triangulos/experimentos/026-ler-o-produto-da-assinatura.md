# Experimento 026 — ler o produto da assinatura

## Pergunta

Continuação do Experimento 025: se produto = escala² × f(forma),
qual é f? Dá para ler o produto direto da assinatura mais um
número de escala, sem contar peça e sem conhecer os catetos?

## Derivação

Lados normalizados para perímetro 3: x, y (catetos) e h
(hipotenusa). Valem x + y + h = 3 e x² + y² = h². A dispersão é
Q = (x² + y² + h²)/3 = 2h²/3, logo:

- h = √(3Q/2) — a hipotenusa normalizada sai direto do Q;
- x + y = 3 − h;
- xy = ((x+y)² − (x²+y²))/2 = ((3−h)² − h²)/2;
- produto real = xy × (P/3)², onde P é o perímetro real.

Ou seja: f(forma) = ((3 − √(3Q/2))² − 3Q/2)/2, e só o Q da
assinatura entra na conta. Rx e Ry não são necessários para o
produto — eles guardam a orientação e qual cateto é maior.

## Verificação numérica

| a | b | produto | lido de Q + perímetro |
|---:|---:|---:|---:|
| 3 | 4 | 12 | 12,000000 |
| 6 | 8 | 48 | 48,000000 |
| 5 | 12 | 60 | 60,000000 |
| 7 | 24 | 168 | 168,000000 |
| 9 | 40 | 360 | 360,000000 |

## Leitura

Multiplicar virou ler: um número da forma (Q) e um número de
escala (P) entregam o produto exato. A divisão de trabalho da
assinatura ficou clara — Q guarda quanto a forma multiplica,
(Rx, Ry) guardam para onde ela aponta, P guarda o tamanho.

Limite honesto: a derivação usa o ângulo reto (x²+y²=h²). Para
triângulo qualquer, Q sozinho não basta; é aí que (Rx, Ry)
precisariam entrar. Próximo teste: produto de dois lados de um
triângulo qualquer lido da assinatura completa.
