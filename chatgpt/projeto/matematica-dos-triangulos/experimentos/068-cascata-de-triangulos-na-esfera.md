# Experimento 068 — cascata de triângulos na esfera

**Origem:** hipótese proposta por Izera em 2026-12-20, durante a investigação do entregador na esfera.

## Hipótese original

Cada deslocamento do entregador entre dois pontos de entrega na superfície da esfera forma uma corda. Os deslocamentos podem ser representados por vetores tridimensionais. Ao considerar os vetores de várias entregas em conjunto, suas relações geométricas poderiam formar uma cascata de triângulos — talvez três triângulos, talvez quatro — cuja estrutura ou interseção ajudaria a identificar a melhor rota.

A pergunta central é se a organização conjunta dos vetores contém informação útil para escolher a sequência de entregas, em vez de avaliar cada próximo ponto isoladamente.

## Tradução geométrica inicial

Considere quatro pontos consecutivos na esfera, P0, P1, P2 e P3. Os três deslocamentos da sequência são:

- v1 = P1 − P0
- v2 = P2 − P1
- v3 = P3 − P2

Esses três vetores formam uma cadeia de deslocamentos. Sozinhos, não formam necessariamente um triângulo fechado: para isso seria necessário acrescentar o vetor de fechamento P3 → P0.

Os quatro pontos, por outro lado, podem definir um tetraedro quando não são coplanares. Um tetraedro possui quatro faces triangulares e seis arestas. As quatro faces são os triângulos P0P1P2, P0P1P3, P0P2P3 e P1P2P3.

Isso explica a intuição de que talvez apareçam quatro triângulos: quatro vértices não coplanares definem naturalmente quatro faces triangulares. Porém, a rota usa apenas algumas das seis arestas do tetraedro; as outras são conexões geométricas possíveis, não deslocamentos já realizados pelo entregador.

## Distinção importante na esfera

Há duas medidas diferentes:

1. **Corda:** segmento reto tridimensional entre dois pontos, atravessando o interior da esfera.
2. **Arco geodésico:** caminho mais curto sobre a superfície da esfera entre os mesmos pontos.

Se o entregador precisa permanecer na superfície, o custo da rota deve ser medido pelo arco geodésico (ângulo central multiplicado pelo raio), não pelo comprimento da corda. A corda continua útil como representação vetorial da relação entre os pontos.

## Resultado conceitual desta análise

A hipótese tem uma estrutura geométrica consistente:

- Três deslocamentos consecutivos conectam quatro pontos.
- Quatro pontos não coplanares definem um tetraedro com quatro faces triangulares.
- Os triângulos podem ser usados para comparar combinações de pontos e direções.
- As arestas que não pertencem à sequência atual podem representar alternativas de conexão.

Mas a existência dos triângulos ou do tetraedro não demonstra que suas interseções indiquem a rota ótima. Vetores com origens diferentes também não precisam se cruzar fisicamente. Para comparar direções, será necessário definir um referencial comum ou usar produtos escalares, ângulos e projeções, sem confundir essas operações com interseções de segmentos.

**Nenhuma simulação específica da cascata foi executada nesta etapa.** Portanto, o resultado registrado é uma tradução geométrica e uma delimitação da hipótese, não um resultado numérico nem uma confirmação de que o método encontra a melhor rota.

## Próxima etapa experimental

Construir um teste controlado com pontos na esfera:

1. Selecionar quatro pontos e construir o tetraedro correspondente, quando não forem coplanares.
2. Calcular as quatro faces triangulares e as seis arestas.
3. Identificar quais arestas pertencem à rota atual e quais representam alternativas.
4. Comparar o custo geodésico das sequências candidatas.
5. Aumentar gradualmente o número de pontos e testar se a composição de tetraedros/triângulos consecutivos fornece uma heurística melhor que vizinho mais próximo + 2-opt.
6. Para conjuntos pequenos, comparar também com o ótimo exato.

## Questões em aberto

- A unidade da cascata deve ser um triângulo, um tetraedro ou uma sequência de tetraedros compartilhando faces?
- A melhor conexão deve ser escolhida pela soma dos arcos geodésicos, por uma assinatura vetorial ou por uma combinação das duas?
- A informação das faces que não pertencem à rota atual ajuda a antecipar conexões melhores?
- A estrutura pode ser atualizada durante a viagem, sem impor uma divisão fixa dos pontos?

## Estado

**Hipótese em formalização.** A geometria de quatro pontos explica a possibilidade de quatro triângulos por meio do tetraedro. A utilidade dessa estrutura para otimização de rotas ainda precisa ser testada.
