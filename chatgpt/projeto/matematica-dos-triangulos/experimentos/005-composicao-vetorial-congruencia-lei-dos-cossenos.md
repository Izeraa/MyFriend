# Experimento 005 — Composição vetorial, congruência e Lei dos Cossenos

## Objetivo

Investigar como triângulos congruentes podem ser identificados e agrupados mesmo quando aparecem em grupos diferentes, e como seus vetores podem ser somados para obter caminhos resultantes e o resíduo global.

A ferramenta escolhida para compor vetores em pares é a Lei dos Cossenos. A intenção é preservar a informação geométrica e vetorial, sem reduzir prematuramente o problema a uma contagem de triângulos.

Este registro descreve uma proposta de método. Ainda não é uma demonstração de uma lei geral sobre todos os triângulos.

## 1. Ideia inicial do usuário

A investigação começou com duas observações intuitivas:

1. Triângulos idênticos podem ser reconhecidos e reunidos mesmo que não estejam no mesmo grupo original.
2. Ao combinar seus vetores, eles podem se somar ou se cancelar, conforme suas orientações.

A hipótese de trabalho é que o resultado global pode revelar equilíbrios que não aparecem em cada grupo isoladamente. Assim, três ou mais grupos podem produzir resultantes individuais diferentes e, ainda assim, a soma global ser zero.

Exemplo vetorial ilustrativo:

\[
\vec R_1=(3,0),\qquad
\vec R_2=(-1,2),\qquad
\vec R_3=(-2,-2)
\]

Cada resultante é diferente de zero, mas:

\[
\vec R_1+\vec R_2+\vec R_3=(0,0).
\]

Isso demonstra a possibilidade de cancelamento global entre grupos não nulos; não prova, por si só, uma propriedade especial dos triângulos congruentes.

## 2. O que significa triângulos idênticos

Para este experimento, “idênticos” deve ser formalizado como congruentes: mesma forma e mesmos comprimentos correspondentes, permitindo movimentos rígidos como translação, rotação e reflexão.

É essencial não apagar a posição e a orientação originais ao agrupar os triângulos.

Um triângulo transportado por uma rotação tem seus vetores rotacionados também. Uma reflexão transforma suas componentes de acordo com a reflexão. Portanto, congruência geométrica não implica que os vetores resultantes, escritos no mesmo sistema global de coordenadas, sejam iguais ou opostos.

A identificação por forma serve para localizar correspondências; a orientação no referencial comum determina como os vetores entram na soma.

## 3. Vetor associado a cada triângulo: resíduo dos versores

Para um triângulo com vértices A, B e C e baricentro G, definimos:

\[
\vec u_A=\frac{A-G}{\lVert A-G\rVert},\qquad
\vec u_B=\frac{B-G}{\lVert B-G\rVert},\qquad
\vec u_C=\frac{C-G}{\lVert C-G\rVert}.
\]

O resíduo vetorial individual é:

\[
\boxed{\vec R_T=\vec u_A+\vec u_B+\vec u_C}.
\]

Essa é a grandeza que conecta o novo experimento à investigação anterior dos resíduos dos versores em relação ao baricentro.

Proposta: primeiro calcular o resíduo de cada triângulo individualmente; depois agrupar triângulos congruentes e comparar/somar seus resíduos no referencial global.

A soma dos vetores posição relativos ao baricentro, sem normalização, é zero por definição do baricentro. O resíduo dos versores, por outro lado, geralmente não é zero. Não confundir essas duas operações.

## 4. Soma vetorial e ordem das operações

A soma vetorial é comutativa e associativa:

\[
\vec A+\vec B=\vec B+\vec A,
\]

\[
(\vec A+\vec B)+\vec C
=\vec A+(\vec B+\vec C).
\]

Logo, reordenar os vetores ou mudar o agrupamento das parcelas não altera o resultante global, desde que os mesmos vetores, com suas orientações e sinais, sejam preservados.

A observação do usuário sobre “a ordem dos fatores não altera o produto” aponta para a importância da comutatividade. A formulação diretamente aplicável aqui é a comutatividade da soma vetorial. Multiplicação por escalar também é usada para dimensionar vetores; não se deve tratar a multiplicação de vetores como se fosse automaticamente uma operação comutativa única, pois há produtos vetoriais diferentes com propriedades próprias.

Se os vetores forem agrupados em três conjuntos:

\[
G_1\to\vec R_1,\qquad
G_2\to\vec R_2,\qquad
G_3\to\vec R_3,
\]

o resultante geral é:

\[
\vec R_{\mathrm{total}}=\vec R_1+\vec R_2+\vec R_3.
\]

Os resultantes individuais podem ser não nulos e diferentes, enquanto o total pode ser zero.

## 5. Lei dos Cossenos para compor dois vetores

Se dois vetores têm módulos a e b e o ângulo entre eles é θ, o módulo do vetor soma é:

\[
\boxed{R^2=a^2+b^2+2ab\cos\theta}.
\]

O sinal é positivo porque estamos calculando o módulo da soma. Na forma usual da Lei dos Cossenos para um triângulo, o sinal é negativo quando o ângulo considerado é o ângulo interno oposto ao lado resultante.

Isolando o cosseno:

\[
\boxed{\cos\theta=\frac{R^2-a^2-b^2}{2ab}}
\]

para a,b não nulos.

Conhecendo a, b e o módulo R do resultante, podemos recuperar o cosseno do ângulo entre os vetores. O valor deve pertencer ao intervalo [-1,1], servindo também como verificação dos dados.

Casos importantes:
- θ = 0°: vetores no mesmo sentido; R = a+b.
- θ = 90°: vetores perpendiculares; R² = a²+b².
- θ = 180°: vetores em sentidos opostos; R = |a-b|; se a=b, ocorre cancelamento completo.

A relação trigonométrica do triângulo retângulo também permanece válida:

\[
\cos\theta=\frac{\text{cateto adjacente}}{\text{hipotenusa}},
\]

e, quando cos θ é diferente de zero:

\[
\text{hipotenusa}
=\frac{\text{cateto adjacente}}{\cos\theta}.
\]

## 6. Limite importante: módulo não é o vetor completo

A Lei dos Cossenos calcula o módulo do resultante de um par quando os dois módulos e o ângulo entre eles são conhecidos.

Para continuar somando esse resultante com um terceiro vetor, precisamos preservar sua orientação no referencial comum, ou conhecer o ângulo entre o novo resultante e o próximo vetor.

Guardar apenas o comprimento de cada resultante não é suficiente para reconstruir, em geral, a soma vetorial de muitos grupos. Diferentes configurações podem ter os mesmos módulos e produzir resultados globais diferentes.

Portanto, o procedimento deve preservar:
- módulo de cada vetor;
- orientação/direção no referencial comum;
- ângulo entre os vetores combinados;
- identidade geométrica do triângulo de origem e sua transformação (rotação/reflexão/translação), quando relevante.

A Lei dos Cossenos pode ser usada como cálculo em pares, mas a representação vetorial completa deve acompanhar cada etapa.

## 7. Método experimental proposto

1. Identificar os triângulos do conjunto.
2. Classificar triângulos congruentes, mesmo que pertençam a grupos diferentes.
3. Manter registrada a posição e a orientação de cada triângulo.
4. Calcular os três versores relativos ao baricentro de cada triângulo.
5. Calcular o resíduo individual de cada triângulo.
6. Somar os resíduos em pares, usando a Lei dos Cossenos para conferir o módulo e mantendo a direção do resultante.
7. Repetir a composição até obter o resultante global.
8. Comparar o resultado com a soma direta de todas as componentes x e y. Os dois métodos devem concordar, dentro da precisão numérica.

A soma direta por componentes funciona como controle independente do procedimento em pares.

## 8. Hipóteses e questões em aberto

### Hipóteses de trabalho
- Agrupar triângulos congruentes pode revelar cancelamentos ou reforços vetoriais que não são evidentes nos grupos originais.
- O equilíbrio global pode ocorrer mesmo quando cada grupo possui resíduo individual não nulo.
- A decomposição em grupos pode ser uma estratégia de organização, enquanto o resultado matemático final depende da soma global.

### Questões ainda não demonstradas
- Que padrões de congruência e orientação favorecem cancelamentos?
- Existe uma classificação eficiente dos triângulos congruentes que preserve as transformações relevantes?
- Há uma regra geométrica que antecipe o resíduo global sem calcular todos os vetores individualmente?
- A estrutura de agrupamento pode ser relacionada a problemas de busca e verificação em complexidade computacional?

A menção a P versus NP é apenas uma direção futura de investigação. Ainda não foi formulado um problema computacional preciso, nem demonstrada sua pertinência a P, NP ou NP-completude.

## 9. Próximo experimento recomendado

Construir um exemplo pequeno com dois ou três triângulos congruentes em orientações distintas. Calcular seus resíduos individuais, compor os vetores por pares com a Lei dos Cossenos e conferir o resultado pela soma das componentes cartesianas.

Esse teste deve esclarecer quando triângulos congruentes produzem vetores iguais, opostos ou diferentes, e se a classificação por congruência ajuda a encontrar o caminho resultante.

## Conclusão provisória

A nova etapa amplia a investigação: não basta observar o resíduo de cada triângulo isoladamente; queremos entender como resíduos de triângulos congruentes se combinam em grupos e no conjunto global.

A comutatividade e a associatividade garantem que a ordem de agrupamento não muda a soma vetorial total. A Lei dos Cossenos oferece uma ferramenta geométrica para compor vetores em pares e recuperar ângulos, desde que a orientação seja preservada.

Este é um método proposto para testar, não uma lei geral já demonstrada.
