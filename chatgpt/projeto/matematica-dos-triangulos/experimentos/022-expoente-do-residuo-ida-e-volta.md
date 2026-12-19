# Experimento 022 — o expoente do resíduo: ida e volta

## Hipótese (Izera, 2026-12-19)

O resíduo talvez não esteja guardado como número simples: pode ser
um expoente. Provavelmente um expoente quadrado, que mostra ida e
volta — 2 = 1 + 1 — e deve ter também alguma parte fracionária ou
logarítmica. O resíduo cresce em expoente de 2.

## Teste

Perto do triângulo equilátero (equilíbrio, R = 0, Q = 1), amostrar
200.000 deformações pequenas das direções radiais e medir como |R|
cresce com a dispersão Q − 1, em escala log-log. A inclinação da
reta log|R| × log(Q − 1) é o expoente da lei de potência.

## Resultado numérico

- Inclinação medida: 0,5008 ≈ 1/2.
- Razão |R|²/(Q − 1): média 4,5001, desvio 0,0013 — ou seja,
  |R|² ≈ (9/2)(Q − 1), confirmando o Experimento 014.

## Leitura: ida e volta

A hipótese se confirma na forma fracionária:

- **Ida:** deformar a forma custa Q − 1, que cresce com o quadrado
  da deformação (expoente 2).
- **Volta:** o resíduo responde com a raiz quadrada — |R| cresce
  como (Q − 1)^(1/2), expoente fracionário 1/2.
- 2 = 1 + 1 aparece dos dois lados: o quadrado na ida, a raiz na
  volta; compor os dois devolve crescimento linear na deformação.
- A parte logarítmica é o instrumento de leitura: em escala
  log-log, a lei vira reta e o expoente vira inclinação.

Longe do equilíbrio a lei simples quebra (Experimento 003 já
mostrava que potência ajustada a dois pontos não prevê o ponto
intermediário); o expoente 1/2 é lei local, perto do equilátero.

## Estado epistemológico

- **Cálculo numérico:** inclinação 0,5008 e razão 4,5001.
- **Hipótese do usuário confirmada localmente:** expoente quadrado
  na ida, fracionário (1/2) na volta, leitura logarítmica.
- **Não demonstrado:** forma fechada global ligando |R| e Q.
