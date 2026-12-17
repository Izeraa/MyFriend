# Experimento 004 — Bifurcação dos pontos estacionários do resíduo

## Objetivo

Investigar se o formato em U observado no módulo do resíduo dos três versores é apenas um mínimo isolado ou se a função pode apresentar mais de um mínimo, dependendo da altura do triângulo.

Este registro separa resultados numéricos reproduzidos de interpretações ainda provisórias. Os valores críticos são aproximações e precisam de refinamento antes de qualquer afirmação de demonstração.

## 1. Família geométrica

Mantemos os vértices:

\[
A=(0,h),\qquad B=(-2,0),\qquad C=(t,0),\qquad t>-2.
\]

Usamos o parâmetro da área de cada uma das seis partes:

\[
a=\frac{t+2}{4},\qquad t=4a-2.
\]

Assim, o intervalo investigado é:

\[
0,25\leq a\leq1.
\]

O baricentro é:

\[
G=\left(\frac{t-2}{3},\frac h3\right).
\]

Vetores do baricentro aos vértices, multiplicados por 3 (o que não altera seus versores):

\[
w_A=(2-t,2h)=(4-4a,2h),
\]
\[
w_B=(-(t+4),-h)=(-(4a+2),-h),
\]
\[
w_C=(2t+2,-h)=(8a-2,-h).
\]

Definimos os versores \(u_i=w_i/\|w_i\|\), o resíduo:

\[
R(a,h)=u_A+u_B+u_C
\]

e a função escalar:

\[
F(a,h)=\|R(a,h)\|.
\]

Para facilitar a busca de pontos estacionários, usamos:

\[
Q(a,h)=F(a,h)^2=R_x(a,h)^2+R_y(a,h)^2.
\]

Como \(F\geq0\), minimizar \(F\) e minimizar \(Q\) produz as mesmas posições de mínimo.

## 2. Resultado numérico: dois mínimos e um máximo

A busca numérica por zeros de \(\partial Q/\partial a\), no intervalo interior, encontrou três pontos estacionários para alturas próximas de 1. O sinal da segunda derivada classifica os pontos como mínimo, máximo e mínimo.

| Altura h | Ponto | Posição a | F = |R| |
|---:|---|---:|---:|
| 1,00 | mínimo | 0,44176955 | 0,63082136 |
| 1,00 | máximo | 0,55901699 | 0,63214857 |
| 1,00 | mínimo | 0,70738239 | 0,63082136 |
| 1,04 | mínimo | 0,48185058 | 0,61250713 |
| 1,04 | máximo | 0,56356011 | 0,61276955 |
| 1,04 | mínimo | 0,65912549 | 0,61250713 |
| 1,06 | mínimo | 0,51524081 | 0,60314669 |
| 1,06 | máximo | 0,56588426 | 0,60318052 |
| 1,06 | mínimo | 0,62150551 | 0,60314669 |
| 1,07 | mínimo | 0,55085739 | 0,59841247 |
| 1,07 | máximo | 0,56705930 | 0,59841278 |
| 1,07 | mínimo | 0,58373775 | 0,59841247 |
| 1,08 | mínimo | 0,56824291 | 0,59366349 |
| 1,50 | mínimo | 0,62500000 | 0,41421356 |
| 2,00 | mínimo | 0,70710678 | 0,25388624 |
| 3,00 | mínimo | 0,90138782 | 0,05735854 |

Os valores são aproximações numéricas. A tabela registra pontos estacionários interiores detectados; não substitui uma prova de que todos os pontos foram encontrados em cada caso.

## 3. Interpretação provisória: possível bifurcação sela-nó

Conforme h cresce na região próxima de 1, os dois mínimos e o máximo intermediário aproximam-se. Por volta de \(h\approx1,07105\), os três pontos ficam muito próximos. Em h=1,08, a busca encontra apenas um ponto estacionário interior.

Esse padrão é compatível com uma bifurcação sela-nó: um mínimo local e um máximo local podem colidir e desaparecer quando o parâmetro h atravessa um valor crítico.

A estimativa preliminar para a região crítica é:

\[
h_c\approx1,07105,\qquad a_c\approx0,5672.
\]

Esses números ainda não devem ser tratados como valores críticos certificados. Precisam ser refinados por resolução simultânea das condições:

\[
\frac{\partial Q}{\partial a}(a_c,h_c)=0,
\qquad
\frac{\partial^2 Q}{\partial a^2}(a_c,h_c)=0.
\]

Também será necessário verificar condições de não degenerescência, por exemplo derivadas de ordem superior e a variação transversal com h, para classificar formalmente a bifurcação.

## 4. Correção de uma leitura anterior

Uma tabela exploratória anterior indicava somente um mínimo em algumas alturas. A busca mais detalhada mostrou que, em h=1, h=1,04, h=1,06 e h=1,07, existem dois mínimos separados por um máximo. Portanto, a amostragem anterior não tinha resolução suficiente para detectar todos os pontos estacionários.

A documentação deve privilegiar os resultados reproduzidos nesta tabela e manter as estimativas críticas como provisórias.

## 5. Relação com a altura de equilíbrio na extremidade

No caso isósceles \(a=1\), os componentes horizontais dos versores dos vértices da base se cancelam. O resíduo vertical é:

\[
R_y=1-\frac{2h}{\sqrt{h^2+36}}.
\]

Impondo \(R_y=0\):

\[
\sqrt{h^2+36}=2h
\quad\Longrightarrow\quad
h=2\sqrt3\approx3,4641016.
\]

Esse é um resultado algébrico exato: nessa altura, o resíduo na extremidade a=1 é nulo. É uma condição diferente da possível bifurcação interior próxima de h=1,07105. Não confundir os dois fenômenos.

## 6. O que sabemos e o que ainda não sabemos

### Observações reproduzidas numericamente
- A função \(F(a,h)\) pode ter dois mínimos locais e um máximo entre eles.
- Na faixa examinada, esses três pontos aproximam-se conforme h aumenta de 1 até aproximadamente 1,071.
- Para h=1,08, a busca numérica encontra apenas um ponto estacionário interior.
- Em h=2 e h=3, há mínimos interiores em posições diferentes.
- Na extremidade isósceles, existe uma altura exata \(h=2\sqrt3\) em que o resíduo é zero.

### Hipóteses
- A mudança na quantidade de pontos estacionários perto de h=1,07105 é uma bifurcação sela-nó.
- A igualdade numérica dos valores dos dois mínimos pode estar ligada a uma simetria da função ou da família geométrica. Essa simetria ainda precisa ser identificada e demonstrada.

### Próximas verificações
1. Derivar expressões analíticas para \(R_x\), \(R_y\) e \(Q\).
2. Refinar \((a_c,h_c)\) resolvendo simultaneamente \(Q_a=0\) e \(Q_{aa}=0\).
3. Verificar as condições de não degenerescência da bifurcação.
4. Investigar por que os dois mínimos têm valores iguais nas alturas em que ambos existem.
5. Mapear também os mínimos globais, incluindo as extremidades do intervalo, sem confundi-los com todos os mínimos locais.

## Conclusão provisória

A investigação deixou de ser apenas a procura de uma curva em U. A função do resíduo apresenta uma estrutura de pontos estacionários que muda com a altura do triângulo. Há evidência numérica de uma transição compatível com bifurcação sela-nó, ainda pendente de demonstração analítica.

O princípio de registro continua sendo: observação numérica não é demonstração; hipóteses devem permanecer identificadas como hipóteses.
