# Experimento 069 — baricentros dos tetraedros na cascata

**Origem:** hipótese proposta por Izera em 2026-12-20, como continuação do Experimento 068.

## Pergunta

Se cada grupo de quatro entregas consecutivas define um tetraedro, o baricentro desse tetraedro pode fornecer uma informação adicional para orientar a escolha da próxima entrega?

A ideia é observar não apenas as arestas e faces de cada tetraedro, mas também a sequência dos seus centros geométricos.

## Definição geométrica

Para quatro vértices (P_0,P_1,P_2,P_3), o baricentro é:

[
B = \frac{P_0+P_1+P_2+P_3}{4}
]

Os pontos estão na esfera unitária, mas o baricentro em geral fica no interior da esfera. Foram consideradas duas informações diferentes:

- **Posição radial:** (r=\|B\|), a distância do baricentro ao centro da esfera.
- **Direção radial:** (\hat B=B/\|B\|\), quando (B\ne0), projetando a direção do baricentro para a esfera unitária.

A distância geodésica entre duas direções radiais projetadas é o ângulo central entre elas. Isso não significa que o baricentro esteja fisicamente sobre a superfície.

## Tradução em heurísticas

Foram testadas quatro variantes, cada uma acrescentando uma penalidade ao custo geodésico de ir da última entrega até um candidato:

1. **Distância entre baricentros:** acrescenta (0,35\,d_g(\hat B_{anterior},\hat B_{novo})).
2. **Variação radial:** acrescenta (1,00\,|r_{novo}-r_{anterior}|).
3. **Mudança de direção:** acrescenta (0,15\,(1-\cos\theta)), onde (\theta) compara deslocamentos consecutivos das direções radiais projetadas.
4. **Combinação:** acrescenta (0,20\,d_g + 0,50\,|\Delta r| + 0,08\,(1-\cos\theta)).

Os coeficientes são parâmetros exploratórios escolhidos para esta primeira tradução da hipótese. Não foram ajustados nem demonstrados como ótimos.

A cada escolha, o tetraedro candidato usa as três últimas entregas já escolhidas e o novo candidato. A heurística constrói a rota de forma gulosa a partir de trios iniciais variados. Depois, todas as rotas passam por melhoria 2-opt.

## Protocolo do teste

- Esfera unitária.
- Pontos independentes gerados aleatoriamente e uniformemente pela normalização de vetores gaussianos tridimensionais.
- Tamanhos testados: 8, 10, 12, 16 e 20 pontos.
- 12 distribuições aleatórias por tamanho.
- Distância de rota medida por arcos geodésicos: (d_g(P_i,P_j)=\arccos(P_i\cdot P_j)).
- Referência livre: vizinho mais próximo com todos os pontos como início, seguido de 2-opt.
- Variantes com baricentro: 8 trios iniciais aleatórios por distribuição, construção gulosa e 2-opt.
- Mesmas distribuições de pontos comparadas entre as cinco estratégias.

Este é um experimento exploratório pequeno. A referência livre é uma heurística, não o ótimo global. Não foi calculado o ótimo exato nesta rodada.

## Resultados

Média do comprimento total da rota, em radianos, após 2-opt:

| Pontos | Livre | Distância | Radial | Direção | Combinação |
|---:|---:|---:|---:|---:|---:|
| 8 | 8,17220 | 8,20907 | 8,18332 | 8,18427 | 8,17220 |
| 10 | 8,52434 | 8,52434 | 8,52434 | 8,55695 | 8,52414 |
| 12 | 9,07242 | 9,10340 | 9,03688 | 9,06042 | 9,08716 |
| 16 | 10,48091 | 10,54178 | 10,52231 | 10,62796 | 10,54012 |
| 20 | 11,73221 | 11,89686 | 11,81980 | 11,79276 | 11,90399 |

Diferença percentual média em relação à estratégia livre (valores negativos indicam rota menor):

| Pontos | Distância | Radial | Direção | Combinação |
|---:|---:|---:|---:|---:|
| 8 | +0,451% | +0,136% | +0,148% | 0,000% |
| 10 | 0,000% | 0,000% | +0,383% | −0,002% |
| 12 | +0,341% | −0,392% | −0,132% | +0,162% |
| 16 | +0,581% | +0,395% | +1,403% | +0,565% |
| 20 | +1,403% | +0,747% | +0,516% | +1,464% |

## Leitura dos resultados

- Nenhuma variante com baricentros apresentou vantagem consistente em todos os tamanhos.
- A medida radial foi a melhor variante em 12 pontos, com rota média aproximadamente 0,392% menor que a referência livre.
- A combinação praticamente empatou com a referência em 8 e 10 pontos, mas ficou pior nos tamanhos maiores.
- A penalidade de distância entre baricentros e a combinação foram desfavoráveis em 16 e 20 pontos.
- A variante de direção também piorou à medida que o conjunto cresceu, neste protocolo.
- A melhoria 2-opt pode apagar parte das diferenças produzidas pela construção gulosa. Por isso, pequenas diferenças não devem ser interpretadas como evidência forte.

## Conclusão provisória

O baricentro oferece três descritores geométricos possíveis para a cascata: deslocamento entre centros, posição radial e continuidade direcional. Nesta primeira implementação, eles **não melhoraram de forma consistente** a heurística de rota livre.

O resultado não invalida a ideia geométrica. Ele mostra que simplesmente penalizar movimentos dos baricentros não foi suficiente. A informação pode ser mais útil como previsão, critério de desempate ou avaliação de várias entregas futuras, em vez de ser somada diretamente ao custo da próxima aresta.

## Limitações

- Apenas 12 distribuições por tamanho: amostra pequena.
- Apenas 8 trios iniciais aleatórios por variante; a busca inicial não é exaustiva.
- Coeficientes escolhidos manualmente e sem estudo de sensibilidade.
- A heurística de direção usa deslocamentos entre direções radiais projetadas, uma aproximação operacional, não uma definição geométrica única de movimento do baricentro.
- O método guloso e 2-opt não garantem ótimo global.
- Não houve comparação com ótimo exato nesta rodada.
- Resultados em esfera unitária; a escala de uma esfera de outro raio multiplica os comprimentos, mas não altera os ângulos.

## Próximos testes possíveis

1. Variar sistematicamente os pesos das três medidas, em vez de fixá-los em um único valor.
2. Comparar baricentro espacial, direção projetada e distância radial como critérios de desempate, sem penalidade aditiva.
3. Avaliar sequências de dois ou mais tetraedros à frente (pequena busca com antecipação).
4. Usar os mesmos conjuntos em uma comparação com ótimo exato para tamanhos pequenos.
5. Registrar quantas vezes cada variante vence, empata ou perde por distribuição, além das médias.

**Estado:** teste numérico exploratório concluído; vantagem geral ainda não demonstrada.
