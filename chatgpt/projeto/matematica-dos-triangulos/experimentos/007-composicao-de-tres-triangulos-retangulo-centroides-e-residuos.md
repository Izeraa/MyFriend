# Experimento 007 — composição de três triângulos, retângulo, centroides e resíduos

## Objetivo

Investigar se propriedades de quadriláteros (especialmente do retângulo) podem complementar a análise dos resíduos vetoriais de uma quantidade ímpar de triângulos.

A experiência compara duas operações diferentes:
1. composição de áreas e centroides;
2. soma dos resíduos direcionais definidos pela soma dos versores de cada triângulo.

Não presumir que uma identidade da primeira operação também valha para a segunda.

## Configuração geométrica

Retângulo com vértices:
- A = (0, 0)
- B = (4, 0)
- C = (4, 3)
- D = (0, 3)

Ponto P = (2, 0), no ponto médio do lado inferior. Os segmentos P–D e P–C dividem o retângulo em três triângulos, sem lacunas nem sobreposições:

- T1 = (A, D, P), à esquerda;
- T2 = (D, C, P), na parte superior;
- T3 = (P, B, C), à direita.

A área total do retângulo é:

A_R = b h = 4 × 3 = 12.

As áreas das partes são:
- A1 = 3;
- A2 = 6;
- A3 = 3.

Logo:

A1 + A2 + A3 = 3 + 6 + 3 = 12 = A_R.

## Propriedade 1 — centroide de uma composição de regiões

Os baricentros dos triângulos são:

- G1 = (2/3, 1);
- G2 = (2, 2);
- G3 = (10/3, 1).

O centro do retângulo é G_R = (2, 3/2).

O centroide do conjunto pode ser obtido pela média ponderada dos centroides das partes, usando as áreas como pesos:

G_R = (A1 G1 + A2 G2 + A3 G3) / A_R.

Substituindo:

G_R = [3(2/3, 1) + 6(2, 2) + 3(10/3, 1)] / 12
    = (2, 3/2).

A identidade também pode ser escrita como:

Σ A_i (G_i − G_R) = (0, 0).

Neste exemplo, a componente horizontal se cancela por simetria e a vertical também se cancela pela média ponderada. Essa identidade é uma propriedade geral do centroide de uma região composta, desde que as áreas e centroides das partes sejam calculados no mesmo referencial.

## Propriedade 2 — resíduo direcional de cada triângulo

Mantemos a definição usada nos experimentos anteriores. Para um triângulo de vértices V1, V2 e V3, com baricentro G:

u_j = (V_j − G) / ||V_j − G||,

R_T = u_1 + u_2 + u_3.

Os resíduos são vetores adimensionais; cada um soma três versores. Eles não são os vetores posição dos centroides e não devem ser confundidos com eles.

Para a configuração acima, os valores numéricos são:

- R1 ≈ (−0,07092796; −0,48336700);
- R2 ≈ (0; −0,10557281);
- R3 ≈ (+0,07092796; −0,48336700).

A simetria entre T1 e T3 faz com que as componentes horizontais se cancelem:

Σ R_ix = 0.

As componentes verticais, porém, somam:

Σ R_iy ≈ −1,07230681.

Portanto:

Σ R_i ≈ (0; −1,07230681) ≠ (0; 0).

## Propriedade 3 — ponderar resíduos pela área não reproduz a identidade do centroide

Testamos também a soma ponderada dos resíduos:

R_ponderado = [A1 R1 + A2 R2 + A3 R3] / A_R.

O resultado é aproximadamente:

R_ponderado ≈ (0; −0,29447).

Logo, a ponderação pela área não garante cancelamento dos resíduos direcionais.

A razão matemática é que a fórmula do centroide é uma média ponderada de posições (grandezas afins), enquanto R_T é uma soma de direções unitárias relativas ao próprio baricentro. São objetos matemáticos diferentes.

## Conclusões confirmadas

1. Três triângulos podem preencher exatamente um retângulo.
2. A soma das áreas das partes é igual à área do retângulo.
3. O centroide do retângulo é a média dos centroides das partes ponderada pelas respectivas áreas.
4. A identidade Σ A_i(G_i − G_R) = 0 vale para a composição.
5. A soma dos resíduos direcionais definidos por versores não precisa ser zero, mesmo quando as áreas fecham perfeitamente.
6. A simetria desta configuração cancela a componente horizontal dos resíduos, mas não a vertical.
7. Ponderar os resíduos pela área também não os faz zerar neste exemplo.

## Hipóteses e questões em aberto

- Investigar se outras decomposições do retângulo em três triângulos podem produzir cancelamento total dos resíduos.
- Investigar se a forma do quadrilátero, as áreas, os centroides e as orientações podem fornecer uma relação útil para prever o resíduo total.
- Comparar decomposições simétricas e assimétricas.
- Preservar a distinção entre fechamento de áreas, equilíbrio de centroides e cancelamento vetorial dos resíduos.

## Cuidado metodológico

Este experimento não demonstra uma fórmula geral para quantidades ímpares. Ele estabelece uma comparação concreta entre propriedades do retângulo e a definição atual de resíduo triangular. Resultados numéricos são aproximações; as identidades de área e centroide são exatas.

