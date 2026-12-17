# Experimento 015 — Reconstrução exata de triângulos isósceles pelo resíduo

## Objetivo

Investigar se o resíduo direcional definido pela soma dos versores que partem do baricentro permite recuperar a forma de um triângulo isósceles, independentemente de sua escala.

Este experimento registra uma reconstrução algébrica exata para a família isósceles. A conclusão não deve ser generalizada automaticamente para triângulos escalenos.

## 1. Definições e convenções

Considere um triângulo isósceles com lados iguais de comprimento s e base de comprimento t, com:

- 0 < t < 2s;
- razão q = t/s;
- perímetro normalizado 2s + t = 3, quando for necessário comparar valores de Q.

Coloque a base horizontal e o vértice oposto à base acima dela. O eixo vertical positivo aponta do baricentro G para esse vértice.

O resíduo vetorial é a soma dos três versores:

R_vec = GA/|GA| + GB/|GB| + GC/|GC|.

Por simetria, as componentes horizontais dos versores dos vértices da base se cancelam. O resíduo fica sobre o eixo de simetria. Denotamos por R sua componente escalar assinada no sentido positivo do eixo, isto é, no sentido de G para o vértice oposto à base.

## 2. Derivação da fórmula exata

A altura do triângulo é:

h = sqrt(s² - t²/4).

A distância vertical do baricentro ao vértice superior é 2h/3. A distância do baricentro a cada vértice da base é:

sqrt(t²/4 + h²/9) = sqrt(9t² + 4h²)/6.

Cada versor da base tem componente vertical igual a -2h/sqrt(9t² + 4h²). O versor do vértice superior tem componente vertical +1.

Portanto:

R = 1 - 4h/sqrt(9t² + 4h²).

Substituindo t = qs e h = s sqrt(1 - q²/4), e simplificando:

**R(q) = 1 - sqrt((4 - q²)/(1 + 2q²)), para 0 < q < 2.**

Esta é uma expressão exata, não uma aproximação local.

A convenção de sinal é essencial:
- se 0 < q < 1, R < 0;
- se q = 1, R = 0 (triângulo equilátero);
- se 1 < q < 2, R > 0.

O sinal informa de que lado da configuração equilátera está a razão base/lado igual, considerando a orientação escolhida.

## 3. Inversão: recuperar q a partir de R

Partimos de:

1 - R = sqrt((4 - q²)/(1 + 2q²)).

Elevando ao quadrado e isolando q²:

q² [1 + 2(1 - R)²] = 4 - (1 - R)².

Assim:

**q = sqrt([4 - (1 - R)²] / [1 + 2(1 - R)²]).**

Como q é uma razão positiva, escolhemos a raiz positiva.

No intervalo físico 0 < q < 2, a expressão R(q) é estritamente crescente. De fato, a quantidade (4 - q²)/(1 + 2q²) é estritamente decrescente em q; sua raiz também decresce, e R = 1 menos essa raiz cresce. Portanto, a inversão é única dentro da família e da convenção definidas.

Conclusão demonstrada: **o resíduo escalar assinado determina unicamente a razão q = t/s de um triângulo isósceles.** A escala absoluta continua indeterminada, pois multiplicar todos os lados por um mesmo fator positivo não altera os versores.

## 4. Relação com a dispersão Q

Para lados (s, s, t) e perímetro normalizado 2s + t = 3:

s = 3/(2 + q).

A dispersão definida anteriormente é:

Q = (s² + s² + t²)/3.

Substituindo s:

**Q - 1 = 2(q - 1)²/(q + 2)².**

Essa expressão depende do quadrado de (q - 1). Por isso, Q sozinho não distingue, em geral, uma base relativamente menor de uma base relativamente maior.

Exemplo de duas configurações com o mesmo Q:

- Triângulo A: lados (0,9; 0,9; 1,2), q = 4/3;
- Triângulo B: lados (1,1; 1,1; 0,8), q = 8/11.

Ambos têm perímetro 3 e Q = 1,02. Entretanto, seus resíduos assinados são diferentes, aproximadamente:

- A: R ≈ 0,30157;
- B: R ≈ -0,29875.

Os valores de Q coincidem, mas o sinal e o valor de R distinguem as duas formas na família isósceles.

## 5. Interpretação

Para a família isósceles, o resíduo assinado é uma coordenada suficiente para identificar a razão entre base e lados iguais.

Isso não significa que o resíduo vetorial identifica qualquer triângulo:
- no caso isósceles, a simetria reduz a forma a um único parâmetro independente de escala;
- no caso escaleno, há duas proporções independentes;
- a reconstrução global de escalenos a partir de (Rx, Ry) continua em aberto.

Também é importante distinguir o vetor-resíduo global de sua componente assinada no eixo de simetria. A fórmula e a inversão deste documento usam explicitamente o eixo orientado do baricentro para o vértice oposto à base.

## 6. Próximas perguntas

1. Calcular o Jacobiano da transformação dos dois parâmetros independentes dos lados normalizados para (Rx, Ry).
2. Investigar onde o determinante do Jacobiano se anula.
3. Distinguir invertibilidade local de unicidade global: um Jacobiano não singular garante apenas reconstrução local.
4. Procurar pares de triângulos escalenos distintos com o mesmo vetor-resíduo.
5. Avaliar se acrescentar Q à assinatura (Rx, Ry) elimina colisões encontradas.

## Estado epistemológico

- **Demonstrado neste experimento:** fórmula exata de R(q), inversão única para 0 < q < 2 e invariância à escala.
- **Demonstrado com a definição de Q e perímetro 3:** expressão exata de Q em função de q e exemplo de duas formas isósceles com mesmo Q e resíduos assinados distintos.
- **Em aberto:** se o vetor-resíduo identifica globalmente triângulos escalenos; se a assinatura ampliada (Rx, Ry, Q) é globalmente única.

A investigação deve preservar resultados, tentativas e hipóteses sem promover resultados numéricos preliminares a teoremas.
