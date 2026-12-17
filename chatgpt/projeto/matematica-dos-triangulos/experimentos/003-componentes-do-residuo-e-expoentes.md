# Experimento 003 — Componentes do resíduo e hipóteses de expoentes

## Objetivo

Investigar se a relação entre a área de cada uma das seis partes de um triângulo e o resíduo da soma dos três versores pode seguir uma proporcionalidade de potência. Separar a intensidade do resíduo de suas componentes horizontal e vertical, preservando a hipótese do usuário de que podem existir expoentes fracionários, fatores geométricos adicionais ou até expoentes variáveis.

## Modelo geométrico mantido

Vértices:
- A = (0, 3)
- B = (-2, 0)
- C = (t, 0)

Baricentro:
G(t) = ((t - 2)/3, 1)

Vetores dos vértices medidos a partir do baricentro:
- vA = ((2 - t)/3, 2)
- vB = (-(t + 4)/3, -1)
- vC = ((2t + 2)/3, -1)

A soma dos três vetores posição é sempre (0, 0).

Área de cada um dos seis triângulos formados pelas medianas:
a = (t + 2)/4, para t > -2.

Para áreas a = 0,25; 0,5; 1, os parâmetros são, respectivamente, t = -1; 0; 2.

## Dados recalculados

O resíduo vetorial é R = uA + uB + uC, onde cada u é o vetor posição correspondente dividido por seu módulo.

| Área por parte | t | Rx | Ry | |R| |
|---:|---:|---:|---:|---:|
| 0,25 | -1 | -0,2598931857 | -0,8126795902 | 0,8532248146 |
| 0,50 | 0 | 0,0709279622 | -0,4833669963 | 0,4885431700 |
| 1,00 | 2 | 0 | 0,1055728090 | 0,1055728090 |

Ângulos aproximados do resíduo em relação ao eixo x:
- área 0,25: -107,734°
- área 0,50: -81,652°
- área 1,00: +90°

## Comparação de potência entre os pontos extremos

Entre a área 0,25 e a área 1:
- a razão inversa das áreas é 1 / 0,25 = 4 = 2²;
- a razão das intensidades dos resíduos é 0,8532248146 / 0,1055728090 ≈ 8,0819, próxima de 8 = 2³.

Se for ajustada uma lei de potência R(a) = k a^(-n) usando somente esses dois pontos, obtém-se n ≈ 1,5073, próximo de 3/2.

Hipótese sugerida: n poderia ser fracionário, poderia depender de outro fator geométrico, ou poderia ser variável. Não há demonstração de uma lei de potência.

## Teste intermediário que impede uma conclusão precipitada

Para a = 0,5, a intensidade calculada é aproximadamente 0,488543. A lei de potência ajustada apenas aos extremos prevê aproximadamente 0,3001. Portanto, o modelo de potência simples ajustado aos dois extremos não descreve bem o ponto intermediário.

Isso mostra por que dois pontos não bastam para identificar uma lei: uma potência pode sempre ser ajustada a dois pontos positivos, mas precisa prever pontos adicionais.

## Observação geométrica importante

No caso a = 1, temos t = 2 e os vértices A=(0,3), B=(-2,0), C=(2,0). O triângulo é isósceles em relação ao eixo y. Os vetores relativos ao baricentro são:
- vA = (0, 2)
- vB = (-2, -1)
- vC = (2, -1)

As componentes horizontais dos versores de B e C se cancelam exatamente. Por isso Rx = 0. A componente vertical não se cancela e Ry = 1 - 2/√5 ≈ 0,105572809.

Consequência metodológica: não se deve calcular uma razão de potência para Rx usando a área 1 como referência, pois Rx é zero nesse ponto. A componente horizontal exige outra referência ou análise direta de sua curva e de seus zeros.

## Hipóteses e caminhos em aberto

1. A intensidade |R| pode obedecer a uma relação não linear com a área, mas o ajuste simples R = k a^(-n) com extremos não prevê o ponto intermediário.
2. Rx e Ry podem ter comportamentos distintos, inclusive mudanças de sinal.
3. O ângulo do resíduo pode ser uma variável explicativa importante, não apenas sua intensidade.
4. Um expoente fracionário, um expoente dependente da geometria ou um fator adicional ligado aos comprimentos/ângulos dos vetores continuam sendo possibilidades.
5. É necessário calcular mais pontos e investigar separadamente zeros, sinais, intensidade e direção antes de propor uma lei.

## Próximo experimento sugerido

Amostragem mais fina da família a=(t+2)/4, especialmente entre a=0,25 e a=1. Registrar Rx, Ry, |R| e o ângulo. Procurar:
- onde Rx muda de sinal e onde zera;
- onde Ry muda de sinal e onde zera;
- se |R| tem mínimo ou máximo interior;
- se alguma transformação das componentes apresenta uma relação de potência mais estável.

## Estado epistemológico

- Demonstrado no modelo: soma dos vetores posição relativos ao baricentro é nula; as seis áreas são iguais.
- Calculado: os três resíduos vetoriais apresentados.
- Observado: a direção do resíduo muda bastante com a área; no caso de área 1, Rx zera por simetria.
- Hipótese: existe uma relação de potência ou coeficiente geométrico mais profundo.
- Não demonstrado: uma lei universal entre área e desvio.


## Busca numérica inicial dos zeros das componentes

Uma busca numérica contínua no intervalo de área a entre 0,25 e 1 localizou:
- Rx = 0 em a ≈ 0,4213667444 (t ≈ -0,3145330226). Nesse ponto, Ry ≈ -0,6078393004 e |R| ≈ 0,6078393004.
- Ry = 0 em a ≈ 0,8715682885 (t ≈ 1,4862731540). Nesse ponto, Rx ≈ 0,0641563320 e |R| ≈ 0,0641563320.

Esses resultados são aproximações numéricas, não expressões exatas nem prova de unicidade dos zeros. Eles mostram, porém, que cada componente pode se anular em uma área diferente. Portanto, o vetor-resíduo não se anula nesses pontos: apenas fica alinhado com um dos eixos.

Essa é uma pista forte para estudar a trajetória de R(a) no plano, em vez de observar somente |R(a)|. Também reforça que a componente horizontal não pode ser comparada por uma razão simples com seu valor em a=1, porque ali ela já é zero por simetria.


## Experimento complementar — trajetória de R(a) no plano

Foi feita uma amostragem da trajetória do vetor R(a) = (Rx(a), Ry(a)) para a entre 0,25 e 1,00, em passos de 0,05. Os pontos recalculados mostram uma curva que:
- começa no terceiro quadrante em a=0,25;
- cruza o eixo vertical (Rx=0) perto de a≈0,4213667;
- segue pelo quarto quadrante;
- cruza o eixo horizontal (Ry=0) perto de a≈0,8715683;
- termina no eixo vertical positivo em a=1.

O módulo |R(a)| diminui ao longo da maior parte do intervalo, aproxima-se da origem, atinge um mínimo numérico interior perto de a≈0,9013878 e depois volta a crescer até a=1. Uma minimização numérica encontrou:
- a ≈ 0,9013878137;
- Rx ≈ 0,0505715661;
- Ry ≈ 0,0270650750;
- |R| ≈ 0,0573585354;
- direção ≈ 28,155°.

O vetor-resíduo não chega à origem nesse mínimo: há um desequilíbrio residual não nulo. O ponto é uma aproximação numérica, não uma solução exata nem uma prova analítica de mínimo global.

A trajetória evidencia que o resíduo muda tanto de direção quanto de intensidade. A componente Rx atinge um máximo positivo interior e depois diminui até zero em a=1; Ry cresce de valores negativos, cruza zero e termina positivo. Isso torna inadequado resumir todo o fenômeno por uma única regra de três entre área e módulo.

Amostragem usada para o gráfico (a, Rx, Ry):
(0,25; -0,259893; -0,812680)
(0,30; -0,174488; -0,768986)
(0,35; -0,094568; -0,710301)
(0,40; -0,025440; -0,640184)
(0,45; 0,029960; -0,563121)
(0,50; 0,070928; -0,483367)
(0,55; 0,098309; -0,404281)
(0,60; 0,113754; -0,328157)
(0,65; 0,119156; -0,256368)
(0,70; 0,116339; -0,189603)
(0,75; 0,106906; -0,128102)
(0,80; 0,092205; -0,071831)
(0,85; 0,073345; -0,020605)
(0,90; 0,051225; 0,025841)
(0,95; 0,026577; 0,067801)
(1,00; 0; 0,105573)

Nota de precisão: a amostragem é numérica. As posições dos cruzamentos e do mínimo devem ser refinadas ou demonstradas analiticamente antes de serem tratadas como valores exatos.
