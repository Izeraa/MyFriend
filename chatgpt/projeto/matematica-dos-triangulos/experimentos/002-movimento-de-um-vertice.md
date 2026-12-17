# Experimento 002 — Movimento de um vértice

**Estado:** cálculos demonstrados para o modelo escolhido.  
**Continuação de:** Experimento 001 — Baricentro, seis áreas e vetores.

## Pergunta

O que muda quando movemos um vértice de um triângulo, mantendo os outros dois fixos? Como se comportam área, vetores posição, versores e resíduo direcional?

## Configuração

Vértices iniciais do Experimento 001:

- A = (0, 3)
- B = (-2, 0)
- C = (4, 0)

Movemos somente C para:

- A = (0, 3)
- B = (-2, 0)
- C = (5, 0)

## Baricentro

`G = (A+B+C)/3 = (1,1)`.

## Vetores posição com origem no baricentro

- `v_A = A-G = (-1,2)`
- `v_B = B-G = (-3,-1)`
- `v_C = C-G = (4,-1)`

Soma:

`v_A + v_B + v_C = (0,0)`.

A soma nula é garantida pela definição do baricentro como média aritmética dos vértices.

## Módulos

- `|v_A| = √5 ≈ 2,2361`
- `|v_B| = √10 ≈ 3,1623`
- `|v_C| = √17 ≈ 4,1231`

## Versores e resíduo direcional

Os versores são obtidos dividindo cada vetor por seu módulo:

- `u_A = (-1/√5, 2/√5)`
- `u_B = (-3/√10, -1/√10)`
- `u_C = (4/√17, -1/√17)`

A soma aproximada é:

`R = u_A + u_B + u_C ≈ (-0,4257; 0,3357)`.

Módulo do resíduo:

`|R| ≈ 0,5422`.

No Experimento 001, o módulo do resíduo era aproximadamente `0,4279`. Portanto, neste movimento específico, o resíduo direcional aumentou.

**Interpretação limitada:** esse resíduo mede o desequilíbrio da soma dos versores. Não é, por definição, erro de área nem medida universal de deformação.

## Área e seis partes

A base BC mede 7 e a altura relativa a essa base mede 3:

`Área total = (7 × 3)/2 = 10,5`.

As três medianas dividem qualquer triângulo não degenerado em seis triângulos de áreas iguais. Logo:

`Área de cada parte = 10,5/6 = 1,75`.

No Experimento 001, a área total era 9 e cada parte tinha área 1,5.

## Comparação com o Experimento 001

| Grandeza | Experimento 001 | Experimento 002 |
|---|---:|---:|
| C | (4,0) | (5,0) |
| Baricentro | (2/3,1) | (1,1) |
| Área total | 9 | 10,5 |
| Área de cada parte | 1,5 | 1,75 |
| Soma dos vetores posição | (0,0) | (0,0) |
| Módulo da soma dos versores | ≈ 0,4279 | ≈ 0,5422 |

## Resultados demonstrados

1. Mover um vértice altera o baricentro.
2. A soma dos vetores posição dos três vértices, medidos a partir do baricentro recalculado, continua nula.
3. As seis áreas continuam iguais entre si.
4. Os módulos e direções dos vetores mudam.
5. A soma dos versores muda; neste caso, seu módulo aumentou de aproximadamente 0,4279 para 0,5422.

## Hipótese / linha de pesquisa

O módulo da soma dos versores pode servir como indicador de desequilíbrio direcional ou assimetria. É necessário testar muitos triângulos e compará-lo com medidas geométricas independentes antes de propor uma relação geral.

## Próximo experimento sugerido

Mover C ao longo do eixo x, usando `C=(t,0)`, mantendo A=(0,3) e B=(-2,0). Calcular as grandezas em função de t. Verificar se o resíduo dos versores varia de modo contínuo, se possui mínimo ou máximo e como se relaciona com a área e os comprimentos dos lados. Evitar t que produza triângulo degenerado.
