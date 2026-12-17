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
