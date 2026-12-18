# Experimento 019 — mesma assinatura vetorial, comparação pela dispersão Q

## Pergunta

Dois triângulos de formas diferentes podem ter exatamente o mesmo vetor-resíduo? Se sim, o valor adicional Q consegue distingui-los?

Este experimento constrói dois triângulos a partir das direções dos vetores que ligam o baricentro aos vértices. Os resultados são analíticos para os resíduos e numéricos para os valores normalizados de Q.

## Definições

Para cada triângulo, o resíduo é a soma dos três versores radiais:

\[
\vec R=\sum_{i=1}^{3}\frac{\vec{GV_i}}{|\vec{GV_i}|}.
\]

Os ângulos radiais são medidos no mesmo referencial cartesiano. Para construir um triângulo com baricentro na origem, escolhem-se comprimentos radiais positivos que satisfaçam:

\[
\vec{GA}+\vec{GB}+\vec{GC}=0.
\]

Para três direções ordenadas com intervalos consecutivos \(g_1,g_2,g_3\), todos menores que 180°, comprimentos proporcionais aos senos dos intervalos opostos fornecem um fechamento positivo. A escala comum é livre.

Depois de construir os vértices, os lados são normalizados para perímetro 3. Define-se:

\[
Q=\frac{a^2+b^2+c^2}{3}.
\]

## Triângulo A — isósceles

Direções radiais:

\[
0°,\quad \theta,\quad 360°-\theta,
\qquad \cos\theta=-\frac14.
\]

Assim, \(\theta\approx104{,}4775°\).

Os três versores somam:

\[
\vec R_A=(1,0)+(\cos\theta,\sin\theta)
 +(\cos\theta,-\sin\theta)
\]

\[
\boxed{\vec R_A=(0{,}5,0)}.
\]

Os intervalos angulares são aproximadamente 104,4775°, 151,0450° e 104,4775°, todos menores que 180°. Portanto existe fechamento com comprimentos radiais positivos.

Escolhendo os raios proporcionais aos senos dos intervalos opostos, os lados resultam em uma forma isósceles. Após normalização do perímetro para 3, os lados são aproximadamente:

\[
(0{,}83772234,\ 0{,}83772234,\ 1{,}32455532).
\]

Logo:

\[
Q_A\approx1{,}05266807798.
\]

## Triângulo B — escaleno

Defina:

\[
\cos\delta=\frac{\sqrt3}{4},
\qquad \delta\approx64{,}3411°.
\]

Direções radiais:

\[
60°,\quad 270°-\delta,\quad270°+\delta.
\]

A soma dos dois últimos versores é:

\[
(0,-2\cos\delta)=(0,-\frac{\sqrt3}{2}).
\]

O primeiro versor é \((1/2,\sqrt3/2)\). Portanto:

\[
\boxed{\vec R_B=(0{,}5,0)}.
\]

Os intervalos angulares consecutivos são aproximadamente 145,6589°, 128,6822° e 85,6589°. Todos são menores que 180°, então também existe fechamento com raios positivos.

Usando raios proporcionais aos senos dos intervalos opostos e normalizando o perímetro para 3, os lados são aproximadamente:

\[
(0{,}68776482,\ 1{,}05234637,\ 1{,}25988881).
\]

Logo:

\[
Q_B\approx1{,}05592438150.
\]

O triângulo B é escaleno.

## Comparação

| Propriedade | Triângulo A | Triângulo B |
|---|---:|---:|
| Tipo | Isósceles | Escaleno |
| \(R_x\) | 0,5 | 0,5 |
| \(R_y\) | 0 | 0 |
| Q | 1,05266808 | 1,05592438 |

Os dois triângulos têm exatamente o mesmo vetor-resíduo, mas os valores de Q são diferentes.

A igualdade do resíduo é analítica, decorrente das somas dos versores. Os valores de Q foram calculados numericamente a partir das construções geométricas e normalização dos lados.

## Conclusão

1. O vetor-resíduo sozinho não identifica unicamente a forma do triângulo: foram construídos um isósceles e um escaleno com \(\vec R=(0{,}5,0)\).
2. Neste par específico, Q distingue as duas formas.
3. Isso não demonstra que a assinatura ampliada \(\mathcal S(T)=(R_x,R_y,Q)\) identifique todos os triângulos de forma única.
4. Ainda precisamos procurar colisões da assinatura completa, isto é, pares não congruentes com os mesmos \(R_x\), \(R_y\) e Q.

## Estado epistemológico

- **Construção analítica:** igualdade dos vetores-resíduo.
- **Construção geométrica:** fechamento positivo dos vetores radiais, pois todos os intervalos consecutivos são menores que 180°.
- **Cálculo numérico:** lados normalizados e valores Q.
- **Demonstrado neste experimento:** Q distingue este par específico.
- **Não demonstrado:** unicidade global da assinatura \((R_x,R_y,Q)\).

## Próximo teste

Buscar dois triângulos não congruentes que satisfaçam simultaneamente:

\[
R_{x,A}=R_{x,B},\qquad
R_{y,A}=R_{y,B},\qquad
Q_A=Q_B.
\]

Se existir um par assim, teremos uma colisão da assinatura ampliada. Se não encontrarmos, isso ainda não será prova de unicidade; será necessário estudar as equações gerais.
