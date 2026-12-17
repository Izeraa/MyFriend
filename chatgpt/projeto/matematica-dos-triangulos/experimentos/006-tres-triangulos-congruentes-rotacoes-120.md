# Experimento 006 — Três triângulos congruentes em rotações de 120°

## Objetivo

Testar a composição dos resíduos vetoriais de triângulos congruentes em orientações diferentes, usando a Lei dos Cossenos para somar em pares e a soma cartesiana como conferência.

Este exemplo também testa uma observação anterior sobre paridade: será que uma quantidade ímpar de triângulos necessariamente deixa resíduo não nulo? O exemplo abaixo mostra que não.

## 1. Triângulo-base

Escolhemos um triângulo escaleno:

\[
A=(0,3),\qquad B=(-2,0),\qquad C=(1,0).
\]

Seu baricentro é:

\[
G=\left(-\frac13,1\right).
\]

Os vetores do baricentro aos vértices são:

\[
A-G=\left(\frac13,2\right),\quad
B-G=\left(-\frac53,-1\right),\quad
C-G=\left(\frac43,-1\right).
\]

Os versores correspondentes são aproximadamente:

\[
u_A=(0,16439899,\ 0,98639392),
\]
\[
u_B=(-0,85749293,\ -0,51449576),
\]
\[
u_C=(0,8,\ -0,6).
\]

A soma dos versores, chamada aqui de resíduo do triângulo, é:

\[
\boxed{R_1\approx(0,10690606,\ -0,12810183)}.
\]

Seu módulo e direção são:

\[
r=\lVert R_1\rVert\approx0,16685019,
\]
\[
\arg(R_1)\approx-50,15366^\circ.
\]

O resíduo do triângulo-base não é zero.

## 2. Construção de três triângulos congruentes

Criamos duas cópias do triângulo-base por rotações de 120° e 240° em torno de seu baricentro. As três formas são congruentes. Como a rotação transforma os vetores junto com a figura, os resíduos também são rotacionados por esses ângulos.

Os resíduos aproximados no mesmo sistema cartesiano são:

\[
R_1\approx(0,10690606,\ -0,12810183),
\]
\[
R_2\approx(0,05748641,\ 0,15663428),
\]
\[
R_3\approx(-0,16439247,\ -0,02853245).
\]

Os três módulos são iguais:

\[
\lVert R_1\rVert=\lVert R_2\rVert=\lVert R_3\rVert\approx0,16685019.
\]

Os ângulos entre cada par consecutivo são 120°.

## 3. Soma em pares pela Lei dos Cossenos

Para dois vetores de mesmo módulo r, com ângulo de 120° entre eles, o módulo do resultante é:

\[
R_{12}^2=r^2+r^2+2r^2\cos(120^\circ).
\]

Como \(\cos(120^\circ)=-1/2\):

\[
R_{12}^2=2r^2-r^2=r^2,
\]

portanto:

\[
\boxed{R_{12}=r}.
\]

O vetor resultante de \(R_1+R_2\) aponta na direção oposta a \(R_3\). Assim, a terceira soma cancela o resultado dos dois primeiros.

## 4. Conferência por componentes

Somando as componentes aproximadas:

\[
R_1+R_2+R_3\approx(0,0).
\]

Com os valores numéricos não arredondados, o resultado computacional é zero dentro do erro de ponto flutuante (ordem de 10^{-16}).

A soma por componentes confirma o resultado obtido pela composição geométrica em pares.

## 5. Conclusões

### Resultado demonstrado neste arranjo

Três triângulos congruentes, rotacionados em torno de seus baricentros por 0°, 120° e 240°, têm resíduos individuais não nulos, mas a soma global dos três resíduos é zero.

### Consequência para a hipótese de paridade

A quantidade ímpar de triângulos não implica necessariamente resíduo global não nulo. Neste exemplo, três resíduos não nulos se equilibram por simetria rotacional.

Isso não invalida a utilidade de procurar pares de vetores opostos; mostra apenas que o agrupamento em pares não captura todos os mecanismos possíveis de cancelamento. Grupos de três ou mais vetores também podem fechar um polígono vetorial.

### Limite da conclusão

O experimento usa cópias congruentes relacionadas por rotações de 120°. Não demonstra que quaisquer três triângulos congruentes terão soma zero. A orientação relativa é essencial.

## 6. Próximos testes

1. Manter três triângulos congruentes e variar os ângulos de rotação para observar quando o resíduo deixa de ser zero.
2. Testar dois triângulos congruentes com orientações opostas e iguais.
3. Comparar agrupamento por pares com agrupamento por simetria de três ou mais elementos.
4. Aplicar o método a triângulos da decomposição em seis partes da família estudada anteriormente, sem presumir que todos sejam congruentes.
5. Comparar sempre a composição pela Lei dos Cossenos com a soma direta das componentes cartesianas.

## Conclusão provisória

A composição vetorial pode produzir equilíbrio global mesmo quando cada triângulo tem resíduo individual não nulo. A Lei dos Cossenos permite compor módulos em pares, mas a orientação deve ser preservada. O exemplo de três cópias rotacionadas mostra um cancelamento global com quantidade ímpar de elementos, por simetria de 120°.
