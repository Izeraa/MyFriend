# Experimento 070 — antecipação por baricentros na cascata

**Origem:** continuação da hipótese dos baricentros dos tetraedros, proposta por Izera em 2026-12-20.

## Pergunta

Em vez de usar o baricentro apenas para penalizar a próxima entrega, podemos observar uma pequena sequência futura de tetraedros e usar a movimentação dos seus baricentros para escolher melhor o primeiro passo?

A hipótese é que uma sequência curta revele uma direção ou organização geométrica que uma escolha puramente local não enxerga.

## Modelo geométrico

Para cada janela de quatro entregas consecutivas (P_i,P_{i+1},P_{i+2},P_{i+3}), calcula-se o baricentro:

[
B_i=\frac{P_i+P_{i+1}+P_{i+2}+P_{i+3}}{4}
]

Como os pontos estão na esfera unitária, (B_i) geralmente fica no interior dela. Para comparar orientações, usa-se a direção radial projetada:

[
u_i=\frac{B_i}{\|B_i\|}
]

quando (B_i\ne0). A mudança angular entre dois baricentros projetados é:

[
\theta_i=\arccos(u_i\cdot u_{i+1})
]

Essa direção projetada é uma representação auxiliar; não é o caminho físico percorrido pelo entregador nem afirma que o baricentro esteja na superfície.

## Heurística testada

Foi implementada uma busca gulosa com antecipação recedente:

1. A partir da última entrega, gerar sequências candidatas de 2 ou 3 próximas entregas.
2. Manter uma lista limitada de sequências promissoras (beam search).
3. Pontuar cada sequência pela soma dos arcos geodésicos entre entregas.
4. Acrescentar uma pequena penalidade de continuidade angular entre as direções radiais dos baricentros dos tetraedros consecutivos:
   (0,08\,\theta).
5. Escolher apenas a primeira entrega da melhor sequência encontrada.
6. Recalcular a previsão a partir da nova posição e repetir até visitar todos os pontos.
7. Aplicar 2-opt à rota completa.

A antecipação de 2 passos observa uma janela de duas entregas futuras; a de 3 passos observa três. A largura da busca foi limitada a 32 sequências por nível. O coeficiente 0,08 é exploratório e não foi otimizado.

A estratégia de referência é vizinho mais próximo com todos os pontos como início, seguida de 2-opt.

## Protocolo

- Esfera unitária.
- Pontos independentes uniformemente distribuídos na superfície, gerados pela normalização de vetores gaussianos tridimensionais.
- Tamanhos: 8, 10, 12 e 16 pontos.
- 12 distribuições aleatórias por tamanho.
- Mesmas distribuições usadas para referência, antecipação de 2 passos e antecipação de 3 passos.
- Comprimento de rota medido por arcos geodésicos:
  (d_g(P_i,P_j)=\arccos(P_i\cdot P_j)).
- Comparação pareada por distribuição.
- Rotas finais refinadas com 2-opt.

A busca limitada não examina todas as sequências possíveis. A referência também é uma heurística, não o ótimo global. Não foi calculado o ótimo exato nesta rodada.

## Resultados

Médias do comprimento total da rota, em radianos:

| Pontos | Livre (NN + 2-opt) | Antecipação 2 passos | Antecipação 3 passos |
|---:|---:|---:|---:|
| 8 | 7,917210 | 7,917210 | 7,917210 |
| 10 | 8,286755 | 8,286755 | 8,286755 |
| 12 | 8,783126 | 8,764749 | 8,764749 |
| 16 | 10,477593 | 10,474559 | 10,520983 |

Diferença percentual média pareada em relação à referência:

| Pontos | Antecipação 2 passos | Antecipação 3 passos |
|---:|---:|---:|
| 8 | 0,000% | 0,000% |
| 10 | 0,000% | 0,000% |
| 12 | −0,212% | −0,212% |
| 16 | −0,028% | +0,406% |

Vitórias, empates e derrotas por distribuição, em comparação com a referência:

| Pontos | Estratégia | Vitórias | Empates | Derrotas |
|---:|---|---:|---:|---:|
| 8 | 2 passos | 0 | 12 | 0 |
| 8 | 3 passos | 0 | 12 | 0 |
| 10 | 2 passos | 0 | 12 | 0 |
| 10 | 3 passos | 0 | 12 | 0 |
| 12 | 2 passos | 1 | 11 | 0 |
| 12 | 3 passos | 1 | 11 | 0 |
| 16 | 2 passos | 1 | 11 | 0 |
| 16 | 3 passos | 0 | 9 | 3 |

## Interpretação

- Em 8 e 10 pontos, as três estratégias terminaram com os mesmos comprimentos médios e empataram em todas as distribuições.
- Em 12 pontos, as duas antecipações melhoraram uma das 12 distribuições e empataram nas outras 11; a diferença média foi de aproximadamente 0,212%.
- Em 16 pontos, a antecipação de 2 passos melhorou uma distribuição e empatou nas outras 11, com diferença média de apenas 0,028%.
- A antecipação de 3 passos em 16 pontos perdeu em três distribuições e empatou em nove, ficando aproximadamente 0,406% pior em média.
- A janela maior não foi automaticamente melhor. Mais antecipação pode aumentar o custo de uma previsão imperfeita.
- O 2-opt pode eliminar diferenças entre as rotas construídas, e as diferenças restantes são pequenas.

## Conclusão provisória

A antecipação guiada pelos baricentros produziu alguns ganhos pequenos, mas não consistentes. O melhor resultado observado foi a antecipação de 2 ou 3 passos em 12 pontos, com melhora média pareada de cerca de 0,212%; em 16 pontos, a antecipação de 2 passos ficou praticamente empatada com a referência.

O teste não demonstra que os baricentros melhorem a otimização de rotas em geral. Ele mostra que a ideia pode ser usada como informação de planejamento de curto alcance, mas ainda depende da escolha do peso, da largura da busca e da distribuição dos pontos.

## Limitações e correção de implementação

Uma execução preliminar foi descartada porque o parâmetro de horizonte não limitava corretamente a janela de busca. Os resultados apresentados neste documento vêm da implementação corrigida, que replaneja após cada escolha e avalia explicitamente apenas 2 ou 3 entregas futuras.

Outras limitações:
- Apenas 12 distribuições por tamanho.
- Peso angular fixo em 0,08, sem análise de sensibilidade.
- Beam search com largura 32 não é busca exaustiva.
- A heurística de referência não é o ótimo global.
- Não houve comparação com ótimo exato.
- O modelo usa a direção radial do baricentro projetada na esfera, não o baricentro como ponto de percurso.

## Próximos testes

1. Fazer varredura de pesos para a penalidade angular.
2. Comparar a previsão por baricentros com busca de mesma largura sem informação de baricentro, isolando o valor real dessa informação.
3. Para tamanhos pequenos, comparar com o ótimo exato.
4. Aumentar o número de distribuições e medir tempo de execução, além do comprimento.
5. Testar se a posição radial do baricentro, além de sua direção, melhora a previsão.

**Estado:** teste numérico exploratório concluído; ganhos pequenos e inconsistentes; vantagem geral não demonstrada.
