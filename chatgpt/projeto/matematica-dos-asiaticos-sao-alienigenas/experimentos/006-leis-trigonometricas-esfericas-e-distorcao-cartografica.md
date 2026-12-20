# Experimento 006 — Leis trigonométricas esféricas e distorção cartográfica

## Origem da pergunta

Durante a investigação das projeções e dos meridianos surgiu uma pergunta: por que estávamos usando principalmente relações com cossenos e tangentes? Existem leis dos senos e das tangentes que também podem descrever triângulos?

A resposta é sim. Existem leis dos senos, dos cossenos e das tangentes tanto para triângulos planos quanto para triângulos esféricos. A trigonometria esférica é especialmente relevante porque nossos pontos estão sobre uma esfera.

A ideia original da pesquisa — a brincadeira “Asiáticos São Alienígenas” — continua sendo apenas o nome humorístico do programa. O objeto de estudo é matemático: configurações de pontos, relações angulares, vetores e projeções.

## 1. Triângulo esférico: convenções

Considere três pontos A, B e C sobre uma esfera. Os lados a, b e c são os arcos de círculos máximos opostos aos vértices A, B e C. Quando expressos como ângulos centrais, são medidos em radianos ou graus; se forem comprimentos de arco, devem ser divididos pelo raio da esfera antes de entrar nas fórmulas trigonométricas.

Os ângulos A, B e C são os ângulos internos entre as tangentes aos arcos nos vértices.

Essa convenção é importante: os lados de um triângulo esférico não são segmentos retos no espaço, mas arcos sobre a superfície.

## 2. Lei dos senos esférica

\[
\frac{\sin a}{\sin A}
=
\frac{\sin b}{\sin B}
=
\frac{\sin c}{\sin C}.
\]

Ela relaciona cada lado angular ao seno do ângulo oposto.

## 3. Lei dos cossenos esférica

Para os lados:

\[
\cos a=\cos b\cos c+\sin b\sin c\cos A.
\]

Há fórmulas cíclicas para b e c. Também existe a lei dos cossenos para os ângulos:

\[
\cos A=-\cos B\cos C+\sin B\sin C\cos a.
\]

Essas expressões diferem das fórmulas planas porque a curvatura da esfera participa da relação.

## 4. Lei das tangentes esférica

Uma forma da lei das tangentes é:

\[
\frac{\tan\frac{A-B}{2}}{\tan\frac{A+B}{2}}
=
\frac{\tan\frac{a-b}{2}}{\tan\frac{a+b}{2}}.
\]

Existem relações cíclicas equivalentes para os outros pares de lados e ângulos. As fórmulas exigem atenção aos casos em que denominadores se anulam e às convenções de sinal/intervalo.

## 5. Por que isso pode ajudar na pesquisa cartográfica?

As leis esféricas descrevem a geometria original dos triângulos sobre a esfera. Uma projeção cartográfica transforma esses pontos em coordenadas planas e pode alterar comprimentos, ângulos, áreas e formas.

Uma estratégia de comparação é:

1. Escolher trios de pontos da configuração esférica.
2. Calcular os lados como arcos de círculos máximos e os ângulos esféricos.
3. Projetar os mesmos pontos em uma projeção cartográfica.
4. Calcular os comprimentos e ângulos planos resultantes.
5. Comparar separadamente a distorção de lados, ângulos, áreas e forma.
6. Repetir em diferentes latitudes, posições e projeções.

Não se deve aplicar diretamente a lei esférica às coordenadas já projetadas como se elas ainda estivessem sobre a esfera. Primeiro calculamos a geometria esférica; depois analisamos o que a transformação plana alterou.

## 6. Relação com as projeções estudadas

- Mercator é conforme: preserva ângulos localmente, mas não áreas e nem distâncias em geral.
- Gall–Peters é equivalente: preserva áreas, mas distorce formas e ângulos locais.
- Robinson é uma projeção de compromisso: não é estritamente conforme nem equivalente.
- Projeção ortográfica é uma projeção geométrica da esfera sobre um plano; as métricas de distância entre pontos projetados não devem ser confundidas com as propriedades locais de uma projeção cartográfica mundial.

Uma mesma projeção pode ter resultados diferentes conforme a latitude e a propriedade avaliada. Portanto, “melhor projeção” só faz sentido depois de definir o critério.

## 7. Pergunta para profissionais de cartografia

Esta pesquisa é exploratória e não substitui a experiência de cartógrafos, geodesistas ou especialistas em projeções. A pergunta que gostaríamos de levar a esses profissionais é:

**É útil comparar a distorção de uma projeção cartográfica por meio de triângulos esféricos formados por pontos de interesse, calculando primeiro seus lados e ângulos com as leis trigonométricas esféricas e depois medindo como essas relações mudam no plano?**

Perguntas complementares:

- Quais métricas e métodos são recomendados para comparar essa distorção?
- Como escolher triângulos de teste para que a amostra represente diferentes latitudes e orientações?
- Como separar a distorção local (indicatriz de Tissot/Jacobiano) da distorção global entre pontos?
- Há métodos cartográficos estabelecidos que já realizam essa comparação de maneira mais completa?
- Como evitar conclusões enviesadas por uma seleção pequena de pontos?

O objetivo é apresentar uma pergunta técnica clara e receber críticas, referências e sugestões de especialistas. Não estamos afirmando ter criado uma nova lei cartográfica.

## 8. Hipóteses e testes futuros

- H1: triângulos esféricos podem funcionar como unidades de comparação para observar a alteração geométrica causada por uma projeção.
- H2: a comparação de muitos triângulos pode formar uma assinatura de distorção associada à configuração de pontos.
- H3: as leis dos senos, cossenos e tangentes podem oferecer descrições complementares das relações originais na esfera.
- H4: uma assinatura baseada em triângulos pode complementar métricas locais, como a indicatriz de Tissot, mas não necessariamente substituí-las.

Essas hipóteses ainda precisam de testes numéricos e comparação com métodos cartográficos estabelecidos.

## 9. Referências iniciais

- Wolfram MathWorld — Spherical Trigonometry: https://mathworld.wolfram.com/SphericalTrigonometry.html
- U.S. Coast Guard, Bowditch, American Practical Navigator, Volume 2 — fórmulas de trigonometria esférica: https://www.dco.uscg.mil/Portals/9/NMC/pdfs/examinations/bowditch_Vol_2_2019.pdf
- CRC Standard Mathematical Tables and Formulas — relações de triângulos planos e esféricos: https://www.softouch.on.ca/kb/data/CRC%20Standard%20Mathematical%20Tables%20and%20Formulas%2033E.pdf

## Estado

**Pesquisa aberta — proposta de diálogo com cartógrafos.** As leis trigonométricas esféricas são resultados clássicos. A possível utilidade de uma assinatura baseada em triângulos para comparar projeções é uma hipótese desta pesquisa e ainda não foi validada.
