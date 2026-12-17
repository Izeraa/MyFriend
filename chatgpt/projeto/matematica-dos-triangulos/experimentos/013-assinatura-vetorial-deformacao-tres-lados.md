# Experimento 013 — assinatura vetorial da deformação dos três lados

**Data:** 2026-12-17  
**Tema:** linearização do resíduo direcional perto do triângulo equilátero  
**Status:** derivada de primeira ordem conferida simbolicamente; interpretação inversa é local e possui uma liberdade de escala.

## 1. Definição do resíduo

Para um triângulo com vértices \(A,B,C\) e baricentro \(G\), define-se:

\[
\vec R=
\frac{\vec{GA}}{|GA|}
+\frac{\vec{GB}}{|GB|}
+\frac{\vec{GC}}{|GC|}.
\]

O vetor completo é mantido: módulo e orientação são informações distintas.

## 2. Convenção geométrica

Usamos a notação usual:
- \(a=|BC|\), oposto ao vértice \(A\);
- \(b=|CA|\), oposto ao vértice \(B\);
- \(c=|AB|\), oposto ao vértice \(C\).

Escolhemos coordenadas:

\[
A=(0,0),\qquad B=(c,0),\qquad C=(x,y),\quad y>0,
\]

com

\[
x=\frac{b^2+c^2-a^2}{2c},
\qquad y=\sqrt{b^2-x^2}.
\]

O baricentro é \(G=(A+B+C)/3\).

A configuração de referência é o triângulo equilátero de lado 1:

\[
a=b=c=1.
\]

Introduzimos pequenas alterações independentes:

\[
a=1+\Delta a,\qquad
b=1+\Delta b,\qquad
c=1+\Delta c.
\]

## 3. Linearização

Calculando os três versores a partir do baricentro e derivando suas componentes em relação a \(\Delta a,\Delta b,\Delta c\), avaliadas em zero, obtemos a matriz jacobiana:

\[
J=
\begin{pmatrix}
-\frac{\sqrt3}{2}&\frac{\sqrt3}{2}&0\\
-\frac12&-\frac12&1
\end{pmatrix}.
\]

Logo, na primeira ordem:

\[
\boxed{
R_x\approx\frac{\sqrt3}{2}(\Delta b-\Delta a)
}
\]

\[
\boxed{
R_y\approx\Delta c-\frac{\Delta a+\Delta b}{2}
}
\]

ou, em forma matricial,

\[
\boxed{
\vec R\approx
J
\begin{pmatrix}
\Delta a\\\Delta b\\\Delta c
\end{pmatrix}
}
\]

Os termos omitidos são de ordem quadrática e superior nas alterações dos lados. A fórmula é local, válida para triângulos suficientemente próximos do equilátero.

## 4. Módulo do resíduo

Elevando ao quadrado e somando as componentes:

\[
\boxed{
|\vec R|^2\approx
\frac34(\Delta b-\Delta a)^2+
\left(\Delta c-\frac{\Delta a+\Delta b}{2}\right)^2
}
\]

Essa expressão mostra como as diferenças relativas entre os lados contribuem para o desequilíbrio direcional, na primeira ordem.

## 5. Três testes particulares

### Aumentar somente o lado a

Para \((\Delta a,\Delta b,\Delta c)=(\varepsilon,0,0)\):

\[
\vec R\approx
\varepsilon\left(-\frac{\sqrt3}{2},-\frac12\right).
\]

O módulo de primeira ordem é \(|\varepsilon|\).

### Aumentar os três lados igualmente

Para \((\Delta a,\Delta b,\Delta c)=\varepsilon(1,1,1)\):

\[
\vec R\approx(0,0).
\]

Isso corresponde a uma mudança de escala, que preserva a forma e os versores. A invariância à escala é, na verdade, exata, não apenas de primeira ordem: multiplicar todos os lados por um mesmo fator positivo não altera o resíduo.

### Aumentar a e b igualmente, mantendo c

Para \((\Delta a,\Delta b,\Delta c)=\varepsilon(1,1,0)\):

\[
\vec R\approx(0,-\varepsilon).
\]

O desequilíbrio aparece na componente vertical para a convenção de coordenadas escolhida.

## 6. Núcleo e interpretação inversa

A matriz \(J\) tem posto 2 e núcleo:

\[
\ker(J)=\operatorname{span}\{(1,1,1)\}.
\]

Portanto, a direção de alteração comum dos três lados não aparece no resíduo: ela representa mudança de escala.

Se conhecermos um pequeno vetor-resíduo \((R_x,R_y)\), as alterações compatíveis, na primeira ordem, podem ser escritas como:

\[
\boxed{
\begin{aligned}
\Delta a&=m-\frac{R_x}{\sqrt3},\\
\Delta b&=m+\frac{R_x}{\sqrt3},\\
\Delta c&=m+R_y,
\end{aligned}
}
\]

onde \(m\) é um parâmetro livre que representa a componente comum de escala.

Assim, o vetor-resíduo determina duas combinações independentes das três alterações, mas não determina a escala. Para recuperar alterações únicas, seria necessária uma condição adicional, por exemplo fixar um dos lados ou impor uma normalização.

## 7. Conexão com o Experimento 012

No Experimento 012, foi fixado \(\Delta a=\Delta\), \(\Delta b=0\), e variado \(\Delta c=t\). A matriz acima fornece:

\[
\vec R\approx
\left(-\frac{\sqrt3}{2}\Delta,\ t-\frac{\Delta}{2}\right).
\]

Minimizar o módulo em relação a \(t\) leva a \(t=\Delta/2\) na primeira ordem, e:

\[
|\vec R|_{\min}\approx\frac{\sqrt3}{2}|\Delta|.
\]

Isso reproduz a previsão local registrada no Experimento 012.

## 8. Conclusões e limites

- A primeira variação do resíduo perto do equilátero é uma transformação linear das alterações dos três lados.
- A transformação tem duas saídas independentes e uma direção nula associada à escala.
- O vetor-resíduo funciona como uma assinatura local de duas combinações de deformação, não como identificador único dos três lados.
- A matriz depende da convenção de eixos e da orientação adotada; uma rotação do referencial gira o vetor-resíduo, sem alterar seu módulo.
- A linearização não substitui a fórmula exata do resíduo para triângulos afastados do equilátero.

## 9. Próximos testes

1. Comparar a linearização com o cálculo exato dos versores para deformações de vários tamanhos.
2. Derivar termos de segunda ordem e medir o erro da aproximação linear.
3. Investigar a reconstrução das alterações quando uma condição extra fixa a escala.
4. Comparar diferentes parametrizações de deformação, inclusive alterações relativas em vez de absolutas.
5. Verificar como a assinatura vetorial se transforma sob rotações e reflexões do triângulo.

Não há conclusão, neste estágio, sobre uma lei universal de deformação para todos os triângulos nem sobre P versus NP.
