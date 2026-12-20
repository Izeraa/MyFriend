# Experimento 072 — matriz de diferenças dos cruzamentos

**Origem:** continuação da investigação da multiplicação visual por cruzamentos, proposta por Izera em 2026-12-20.

## Pergunta

Ao decompor dois fatores em algarismos posicionais e cruzar cada algarismo de um fator com cada algarismo do outro, podemos estudar as ligações entre coordenadas vizinhas em vez de observar apenas os produtos isolados?

A ideia é construir uma matriz de produtos parciais, calcular as diferenças entre ligações paralelas e investigar se essa estrutura pode ser representada de forma compacta. A geometria triangular e a projeção angular na esfera ficam registradas como continuação futura, ainda não testada neste experimento.

## Definição da malha

Sejam os algarismos dos fatores:

- (A=(a_0,a_1,\ldots,a_{m-1}))
- (B=(b_0,b_1,\ldots,b_{n-1}))

A matriz de cruzamentos é:

[
P_{ij}=a_i b_j.
]

Cada posição ((i,j)) pode ser representada por um ponto 3D:

[
X_{ij}=(i,j,P_{ij}).
]

Os eixos (i) e (j) representam as posições dos algarismos nos fatores; a coordenada vertical guarda o produto simples dos algarismos. Os pesos posicionais decimais são aplicados separadamente ao reconstruir a multiplicação completa.

Definem-se as ligações vizinhas:

[
H_{ij}=X_{i+1,j}-X_{ij}
]

[
V_{ij}=X_{i,j+1}-X_{ij}.
]

A diferença entre duas ligações paralelas que delimitam um quadradinho é:

[
\Delta_{ij}
=P_{i+1,j+1}-P_{i+1,j}-P_{i,j+1}+P_{ij}.
]

Substituindo (P_{ij}=a_i b_j):

[
\boxed{\Delta_{ij}=(a_{i+1}-a_i)(b_{j+1}-b_j)}.
]

Portanto:

[
H_{i,j+1}-H_{ij}=(0,0,\Delta_{ij})
]

e

[
V_{i+1,j}-V_{ij}=(0,0,\Delta_{ij}).
]

As duas famílias de ligações paralelas apresentam a mesma variação vertical no mesmo quadradinho.

## Teste A — fatores de três algarismos

Fatores:

[
147=100+40+7
]
[
239=200+30+9
]

Para estudar a geometria, usamos os algarismos na ordem dezena/centena até unidade, sem peso decimal na coordenada (z):

[
A=(1,4,7),\quad B=(2,3,9).
]

Matriz de produtos simples:

[
P=
\begin{bmatrix}
2&3&9\\
8&12&36\\
14&21&63
\end{bmatrix}
]

Diferenças consecutivas:

[
\delta A=(3,3),\quad \delta B=(1,6).
]

Matriz das diferenças cruzadas:

[
\Delta=
\begin{bmatrix}
3&18\\
3&18
\end{bmatrix}
=
\begin{bmatrix}3\\3\end{bmatrix}
\begin{bmatrix}1&6\end{bmatrix}.
]

A matriz é não nula e tem posto 1.

Aplicando os pesos decimais aos nove cruzamentos, a soma é:

[
147\times239=35.133.
]

## Teste B — fatores de quatro algarismos

Fatores:

[
1724=(1,7,2,4)
]
[
2395=(2,3,9,5).
]

Matriz dos produtos simples:

[
P=
\begin{bmatrix}
2&3&9&5\\
14&21&63&35\\
4&6&18&10\\
8&12&36&20
\end{bmatrix}
]

Diferenças consecutivas:

[
\delta A=(6,-5,2)
]
[
\delta B=(1,6,-4).
]

Matriz das diferenças cruzadas:

[
\Delta=
\begin{bmatrix}
6&36&-24\\
-5&-30&20\\
2&12&-8
\end{bmatrix}
=
\begin{bmatrix}
6\\-5\\2
\end{bmatrix}
\begin{bmatrix}
1&6&-4
\end{bmatrix}.
]

Novamente, a matriz é não nula e tem posto 1.

A multiplicação completa, com os pesos posicionais, é:

[
1724\times2395=4.128.980.
]

## Resultado algébrico

A estrutura de posto 1 não é uma coincidência dos dois exemplos. Ela decorre diretamente da definição:

[
\Delta_{ij}=\delta a_i\,\delta b_j.
]

Assim, a matriz completa das diferenças cruzadas é o produto externo dos vetores de diferenças dos fatores. Seu posto é:

- 0, se pelo menos um dos vetores de diferenças for inteiramente nulo;
- 1, caso contrário.

Isso vale para fatores com qualquer quantidade de algarismos, desde que a matriz seja construída a partir dos produtos (a_i b_j).

## O que isso significa — e o que ainda não significa

**Resultado demonstrado:** a matriz de diferenças cruzadas tem posto no máximo 1 para a matriz de produtos parciais (P_{ij}=a_i b_j).

**Resultado demonstrado:** cada diferença cruzada coincide com a diferença entre ligações paralelas correspondentes na malha 3D definida acima.

**Limite importante:** a reconstrução genérica de uma matriz a partir de sua primeira linha, primeira coluna e todas as diferenças cruzadas não comprime automaticamente os dados. A fatoração de posto 1 revela estrutura, mas ainda é necessário comparar a quantidade de informação armazenada e o custo de reconstrução com a representação direta dos fatores. Como os fatores originais já fornecem todos os algarismos, não há ganho de compressão demonstrado.

**Também não foi demonstrado:** redução do número de operações, aceleração da multiplicação ou vantagem computacional sobre a multiplicação convencional.

## Continuação geométrica: matriz angular na esfera

Ideia proposta para uma próxima etapa, ainda sem teste:

1. Investigar uma transformação bem definida das ligações ou diferenças em ângulos.
2. Representar direções por versores na esfera unitária.
3. Calcular produtos escalares e cossenos entre ligações vizinhas.
4. Investigar se os quadradinhos da malha podem ser descritos por triângulos esféricos ou outras estruturas geométricas.
5. Verificar se a representação angular preserva informação da matriz original ou introduz ambiguidades.

Não se deve converter números em ângulos por uma regra arbitrária e depois interpretar a figura como descoberta. A transformação precisa ter definição matemática e critérios claros de preservação de informação.

## Próximos testes

1. Verificar a identidade em fatores com zeros, algarismos repetidos e diferenças negativas.
2. Testar fatores com cinco ou mais algarismos.
3. Comparar armazenamento dos fatores, da matriz completa, da matriz de diferenças e de sua fatoração.
4. Definir uma codificação angular justificável e só então testar a projeção na esfera.
5. Investigar se a geometria dos triângulos, os versores e os cossenos acrescentam alguma propriedade que não esteja explícita na matriz algébrica.

**Estado:** identidade algébrica demonstrada; exemplos 3×3 e 4×4 calculados; compressão e vantagem computacional não demonstradas; matriz angular esférica registrada como hipótese futura.
