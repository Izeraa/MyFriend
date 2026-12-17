# Experimento 012 — resposta linear à deformação perto do equilíbrio

**Data:** 2026-12-17  
**Tema:** resíduo direcional de triângulos quase equiláteros  
**Status:** resultado assintótico de primeira ordem; a expressão exata e os termos de segunda ordem ainda precisam ser conferidos independentemente.

## 1. Contexto

Nos experimentos anteriores, o resíduo de um triângulo foi definido como a soma dos três versores que partem do baricentro (G) em direção aos vértices:

[
\vec R=\frac{\vec{GA}}{|GA|}+\frac{\vec{GB}}{|GB|}+\frac{\vec{GC}}{|GC|}.
]

Cada versor tem módulo 1. O resíduo é um vetor; seu módulo mede a intensidade do desequilíbrio direcional e sua orientação também deve ser preservada nas composições.

Foi observado que o resíduo é zero no triângulo equilátero. Para triângulos isósceles com lados iguais fixos, a intensidade cresce ao se afastar da base equilátera. Em uma família escalena com dois lados fixos diferentes, uma busca numérica encontrou um mínimo positivo para a intensidade.

Este experimento investiga o comportamento local desse mínimo quando a diferença entre os dois lados fixos tende a zero.

## 2. Família de triângulos

Adota-se a parametrização:

[
a=1+\Delta,\qquad b=1,\qquad c=1+t,
]

com \(\Delta\) e \(t\) pequenos. A escala foi normalizada para que o lado de referência tenha comprimento 1.

A orientação dos vértices e dos eixos cartesianos deve ser mantida fixa ao comparar os vetores. Uma rotação global muda as componentes de \(\vec R\), mas não muda seu módulo.

## 3. Expansão local de primeira ordem

Na convenção de orientação usada na análise, a expansão ao redor do triângulo equilátero foi obtida como:

[
\vec R\approx
\begin{pmatrix}
-\frac{\sqrt3}{2}\Delta\\
-\frac12\Delta+t
\end{pmatrix}
+O(\Delta^2,\Delta t,t^2).
]

A notação de ordem superior indica que os termos quadráticos e superiores foram omitidos. A expressão deve ser entendida como aproximação local, não como fórmula exata para deformações grandes.

O módulo ao quadrado, até segunda ordem, fica:

[
|\vec R|^2\approx
\frac34\Delta^2+
\left(t-\frac{\Delta}{2}\right)^2.
]

## 4. Minimização em relação ao terceiro lado

Para uma diferença \(\Delta\) fixa, a expressão quadrática é minimizada quando:

[
t=\frac{\Delta}{2}.
]

Como \(c=1+t\), segue:

[
\boxed{c_{\mathrm{ótimo}}=1+\frac{\Delta}{2}+O(\Delta^2)}.
]

Substituindo esse valor na expressão do módulo:

[
|\vec R|_{\min}^2\approx\frac34\Delta^2,
]

e, para \(\Delta\geq0\),

[
\boxed{|\vec R|_{\min}=\frac{\sqrt3}{2}\Delta+O(\Delta^2)}.
]

Portanto, a inclinação inicial do resíduo mínimo em relação à diferença entre os dois lados é:

[
\boxed{\lim_{\Delta\to0^+}\frac{|\vec R|_{\min}}{\Delta}
=\frac{\sqrt3}{2}}.
]

O coeficiente \(\sqrt3/2\approx0,8660254\) também aparece na trigonometria do ângulo de 60° do triângulo equilátero.

## 5. Conferência numérica preliminar

Uma busca numérica apresentada durante a investigação produziu os seguintes valores aproximados:

| \(\Delta\) | \(c_{\mathrm{ótimo}}\) aproximado | \(|\vec R|_{\min}\) aproximado |
|---:|---:|---:|
| 0,001 | 1,00050024 | 0,00086559 |
| 0,002 | 1,00100098 | 0,00173032 |
| 0,005 | 1,00250623 | 0,00431932 |
| 0,010 | 1,00502490 | 0,00861713 |
| 0,020 | 1,01009903 | 0,01714874 |

Os números são compatíveis com as previsões de primeira ordem:

[
c_{\mathrm{ótimo}}-1\sim\frac{\Delta}{2},
\qquad
|\vec R|_{\min}\sim\frac{\sqrt3}{2}\Delta.
]

Esta tabela é uma conferência numérica preliminar. Para transformá-la em resultado computacional plenamente reproduzível, ainda falta anexar o procedimento/código de busca e recalcular os valores com precisão controlada.

## 6. O que foi estabelecido e o que permanece aberto

### Resultado local

A análise de primeira ordem prevê que, perto do triângulo equilátero:
- o terceiro lado que minimiza o resíduo acompanha metade da diferença introduzida no lado \(a\);
- o resíduo mínimo cresce linearmente com coeficiente \(\sqrt3/2\);
- o ajuste do terceiro lado reduz o desequilíbrio, mas não elimina o termo linear quando \(\Delta\ne0\).

### Limites do resultado

- O resultado é local, válido para deformações pequenas.
- Não foi obtida aqui uma fórmula exata global para o terceiro lado ótimo.
- Não foram calculados os termos de segunda ordem.
- A convenção de orientação afeta os sinais das componentes, mas não o módulo nem o coeficiente do resíduo mínimo.
- A busca numérica deve ser refeita com código reproduzível antes de tratar a tabela como verificação independente.

## 7. Próximos testes

1. Derivar a expansão diretamente das coordenadas dos vértices e dos versores, registrando a escolha de eixos e a correspondência entre lados e vértices.
2. Calcular os termos de segunda ordem de \(c_{\mathrm{ótimo}}\) e \(|\vec R|_{\min}\).
3. Comparar a previsão assintótica com uma busca numérica reproduzível em vários valores de \(\Delta\).
4. Generalizar para deformações simultâneas \(\Delta a,\Delta b,\Delta c\), procurando uma aplicação linear que descreva o vetor-resíduo perto do equilátero.
5. Separar sempre vetor-resíduo, módulo do resíduo e orientação; não reduzir o vetor a um escalar antes da composição entre triângulos.

## 8. Relação com a investigação geral

Este resultado aproxima a investigação de uma descrição da resposta do resíduo à deformação geométrica. A meta futura é descobrir uma assinatura vetorial local para triângulos quase equiláteros e, posteriormente, comparar essa assinatura com as regras de composição de vários triângulos.

Não há, neste estágio, conclusão sobre uma lei universal de deformação para todos os triângulos nem sobre P versus NP.
