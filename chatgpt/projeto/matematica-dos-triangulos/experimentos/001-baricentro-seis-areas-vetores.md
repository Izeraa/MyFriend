# Experimento 001 — Baricentro, seis áreas e vetores

**Estado:** cálculo demonstrado para o exemplo; interpretação mais ampla em investigação.  
**Tema:** decomposição de triângulos, vetores, versores e medidas geométricas.

## Pergunta

A soma vetorial dos segmentos que ligam o baricentro aos três vértices pode ajudar a explicar a igualdade das seis áreas formadas pelas medianas?

## Modelo

Considere o triângulo com vértices:

- A = (0, 3)
- B = (-2, 0)
- C = (4, 0)

Seu baricentro é a média das coordenadas dos vértices:

`G = ((0-2+4)/3, (3+0+0)/3) = (2/3, 1)`.

Definimos os vetores com origem em G:

`v_A = A-G = (-2/3, 2)`

`v_B = B-G = (-8/3, -1)`

`v_C = C-G = (10/3, -1)`

Somando:

`v_A + v_B + v_C = (0,0)`.

Isso não depende de o triângulo ser equilátero. É uma consequência direta da definição do baricentro como média dos três vértices.

## As seis áreas

As medianas ligam cada vértice ao ponto médio do lado oposto. Elas se encontram em G e formam seis triângulos menores.

A área do triângulo ABC é:

`(base × altura)/2 = (6 × 3)/2 = 9`.

Cada um dos seis triângulos menores tem área:

`9/6 = 1,5`.

Portanto, neste exemplo, as seis partes têm áreas iguais, embora o triângulo não seja equilátero.

## Comprimentos dos vetores

Os módulos dos três vetores são diferentes:

- `|v_A| = 2√10/3 ≈ 2,1082`
- `|v_B| = √73/3 ≈ 2,8480`
- `|v_C| = √109/3 ≈ 3,4801`

Assim, igualdade das seis áreas não significa igualdade dos comprimentos dos vetores que vão do baricentro aos vértices.

## E os versores?

Normalizando cada vetor para obter módulo 1, a soma já não é nula neste exemplo:

`u_A + u_B + u_C ≈ (-0,2947; 0,3102)`.

Esse resultado é importante: os vetores completos se equilibram por causa do baricentro, mas os versores isolados não precisam se equilibrar.

## Resultados demonstrados neste experimento

1. As três medianas de um triângulo dividem sua área em seis partes iguais.
2. Os vetores do baricentro aos vértices sempre somam zero.
3. Os três vetores não precisam ter módulos iguais nem estar separados por ângulos de 120°.
4. A soma dos versores correspondentes não precisa ser zero.

## Hipóteses e perguntas em aberto

- A igualdade das seis áreas pode ser expressa por relações entre produtos vetoriais dos segmentos?
- O módulo da soma dos versores pode funcionar como uma medida de assimetria direcional?
- É possível relacionar essa medida a diferenças entre lados, ângulos ou áreas de outras decomposições?
- Como generalizar a investigação para movimentos dos vértices, mantendo ou alterando o baricentro?

**Cuidado conceitual:** o resíduo da soma dos versores não é, por si só, um erro de área. É uma medida vetorial de desequilíbrio direcional. Uma relação com áreas precisa ser demonstrada separadamente.

## Próximo teste sugerido

Mover um vértice e recalcular:
- o baricentro;
- os três vetores completos;
- os três versores;
- as seis áreas;
- o resíduo da soma dos versores.

Observar quais grandezas permanecem invariantes e quais mudam.

## Relação com o modelo anterior de 120°

O modelo anterior usava três direções fixas separadas por 120° e alterava um dos módulos para observar o resíduo. Esse é um experimento vetorial válido como sistema de três vetores, mas, quando a soma deixa de ser zero, ele não representa simultaneamente os três vetores posição de vértices medidos a partir do baricentro de um triângulo real. Para representar um triângulo com origem no baricentro, os três vetores posição precisam somar zero. Ao deformar um triângulo real, em geral mudam tanto os módulos quanto os ângulos entre esses vetores.

Portanto, manter 120° e alterar um módulo investiga desequilíbrio de vetores; mover vértices e recalcular o baricentro investiga a geometria de um triângulo. São experimentos relacionados, mas não devem ser confundidos.
