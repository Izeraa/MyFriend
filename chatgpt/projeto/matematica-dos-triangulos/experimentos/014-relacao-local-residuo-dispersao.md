# Experimento 014 — Relação local entre resíduo vetorial e dispersão dos lados

## Objetivo

Investigar a relação entre o resíduo direcional do triângulo e uma medida escalar da distribuição de seus vértices/lados, separando a forma da escala.

Este experimento continua o modelo de resíduo definido pela soma dos versores que partem do baricentro para os três vértices.

## Definições

Considere um triângulo de lados positivos (a,b,c), com perímetro normalizado:

[
a+b+c=3.
]

O resíduo vetorial é:

[
ec R=R_xhat{imath}+R_yhat{jmath}
=rac{ec{GA}}{|GA|}+rac{ec{GB}}{|GB|}+rac{ec{GC}}{|GC|}.
]

Definimos também:

[
Q=|GA|^2+|GB|^2+|GC|^2.
]

Pela identidade do baricentro:

[
Q=rac{a^2+b^2+c^2}{3}.
]

Como o perímetro é 3:

[
oxed{Q=1+rac{(a-1)^2+(b-1)^2+(c-1)^2}{3}}.
]

Essa identidade é exata. Em particular, (Qgeq 1), com igualdade somente quando (a=b=c=1).

## Coordenadas de deformação

Escrevemos:

[
a=1+u,qquad b=1+v,qquad c=1-u-v.
]

A restrição do perímetro fica automaticamente satisfeita. Substituindo na expressão de (Q):

[
oxed{Q=1+rac{2}{3}(u^2+uv+v^2)}.
]

Portanto, os conjuntos de (Q) constante são elipses no plano de parâmetros ((u,v)), centradas no equilátero ((0,0)), antes de considerar os limites impostos pelas desigualdades triangulares.

## Linearização do resíduo

Na convenção de orientação usada no Experimento 013, a expansão de primeira ordem em torno do equilátero é:

[
R_xapproxrac{sqrt3}{2}(v-u),
]

[
R_yapprox-rac32(u+v).
]

Somando os quadrados:

[
|R|^2=R_x^2+R_y^2
approx 3(u^2+uv+v^2).
]

Como:

[
Q-1=rac23(u^2+uv+v^2),
]

obtemos:

[
oxed{|R|^2approxrac92(Q-1)}
]

ou:

[
oxed{|R|approxrac3{sqrt2}sqrt{Q-1}}.
]

## Status matemático

- A expressão de (Q) em função dos lados normalizados é uma identidade exata.
- A expressão de (Q) em função de (u,v) é exata.
- A relação entre (|R|^2) e (Q-1) é uma consequência da linearização do vetor-resíduo e vale como relação assintótica local, perto do equilátero.
- Não foi demonstrado que (|R|^2=\frac92(Q-1)) seja uma identidade para triângulos arbitrários. Não usar essa igualdade sem o símbolo de aproximação fora do regime local.
- (Q) mede dispersão quadrática dos lados normalizados. Também satisfaz (Q=|GA|^2+|GB|^2+|GC|^2), podendo ser interpretado como momento polar geométrico de três massas unitárias nos vértices.

## Interpretação

Perto do equilátero, (Q-1) e (|R|^2) medem a mesma intensidade de deformação até a ordem dominante. Assim, se o módulo do resíduo é conhecido, (Q) não fornece uma nova informação independente na aproximação de primeira ordem.

Isso não elimina a utilidade de (Q) em regiões mais afastadas do equilátero: correções de ordens superiores podem fazer a relação depender de detalhes adicionais da forma.

O vetor-resíduo ainda contém informação direcional. Duas deformações podem ter intensidade semelhante e direções de resíduo diferentes.

## Questões em aberto

1. Qual é a relação exata entre (Q) e (|R|) fora da vizinhança do equilátero?
2. Quais são os primeiros termos de correção de ordem superior na relação entre (|R|^2) e (Q-1)?
3. A assinatura ((R_x,R_y,Q)) identifica a forma normalizada de um triângulo de maneira única? Ainda não há demonstração.
4. Os pares de triângulos encontrados numericamente com resíduos coincidentes precisam ser recalculados e verificados com precisão e reprodutibilidade antes de serem tratados como colisões demonstradas.

## Próximo experimento

Derivar simbolicamente a expansão do resíduo até ordem suficiente para obter a primeira correção não nula na relação entre (|R|^2) e (Q-1). Em seguida, comparar a expansão com o cálculo geométrico exato em famílias isósceles e escalenos, incluindo triângulos próximos da fronteira de degeneração.

## Conclusão provisória

A dispersão (Q) fornece uma medida escalar exata da desigualdade entre os lados normalizados. Perto do equilátero, sua relação com o módulo do resíduo é:

[
|R|^2=rac92(Q-1)+\text{termos de ordem superior}.
]

A descoberta conecta duas descrições da deformação: uma escalar, baseada na dispersão dos lados, e outra vetorial, baseada na soma dos versores. A relação global entre elas permanece em investigação.


## Registro complementar — hipóteses e resultados exploratórios que também devem ser preservados

A pedido do usuário, registrar também as ideias ainda não demonstradas. A inclusão neste documento não transforma resultados preliminares em fatos estabelecidos.

### Hipótese de correção de ordem superior

A relação local dominante

[
|R|^2=\frac92(Q-1)+\text{termos de ordem superior}
]

sugere investigar uma expansão mais completa. Uma forma de organizar o trabalho é introduzir um parâmetro pequeno \(\varepsilon\) nas deformações dos lados e expandir tanto \(R_x\) quanto \(R_y\). Depois, calcular \(|R|^2\) e comparar com \(Q-1\), identificando o primeiro termo que não é absorvido pela relação dominante.

Ainda não há, neste registro, uma fórmula de correção de segunda ordem validada. Ela deve ser derivada simbolicamente e conferida por cálculo numérico independente antes de ser promovida a resultado.

### Hipótese sobre a assinatura ampliada

Foi proposta a assinatura:

[
\mathcal S(T)=(R_x,R_y,Q).
]

A pergunta em aberto é se ela identifica unicamente a forma normalizada do triângulo, sob uma convenção fixa de orientação. O fato de haver duas componentes vetoriais e uma componente escalar para descrever duas variáveis independentes não prova injetividade.

### Pares candidatos com resíduo coincidente — não validados

Em uma exploração numérica anterior foram relatados os seguintes lados normalizados:

- Triângulo A: \((1{,}348135;\ 1{,}072703;\ 0{,}579162)\).
- Triângulo B: \((1{,}330647;\ 1{,}107567;\ 0{,}561786)\).

Foi relatado para ambos um resíduo aproximado de \((0{,}053938;\ -0{,}670425)\), enquanto os valores de Q relatados foram diferentes. Esses números são apenas candidatos históricos da exploração: o procedimento de busca, a precisão, os resíduos completos e os erros numéricos ainda precisam ser reproduzidos. Portanto, não constituem demonstração de colisão exata.

Também foi mencionado um ponto candidato próximo de \((a,b,c)=(1{,}339844;\ 1{,}089959;\ 0{,}570198)\), onde o determinante do Jacobiano teria ficado próximo de zero. Esse ponto igualmente exige recalcular o Jacobiano com uma definição explícita da parametrização e verificar a condição numericamente e, se possível, simbolicamente.

### Plano de verificação

1. Fixar sem ambiguidade a convenção dos lados opostos aos vértices e a orientação cartesiana.
2. Implementar o cálculo exato do resíduo a partir das coordenadas e do baricentro.
3. Derivar o Jacobiano da transformação em duas variáveis independentes, respeitando \(a+b+c=3\).
4. Recalcular os pontos candidatos com precisão aumentada e registrar o erro de cada igualdade.
5. Comparar \(|R|^2\) e \(\frac92(Q-1)\) em famílias isósceles e escalenos para medir o erro da aproximação local.
6. Derivar e testar os termos de ordem superior antes de afirmar uma fórmula corrigida.

### Estado deste complemento

- Hipóteses preservadas: sim.
- Candidatos numéricos preservados: sim, explicitamente marcados como não validados.
- Demonstração de colisão global: não.
- Demonstração de unicidade da assinatura ampliada: não.
- Fórmula global ou correção de ordem superior validada: não.
