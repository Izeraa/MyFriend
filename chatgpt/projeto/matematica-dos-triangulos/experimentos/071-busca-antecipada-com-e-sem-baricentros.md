# Experimento 071 — busca antecipada com e sem baricentros

**Origem:** continuação dos Experimentos 068–070, em 2026-12-20.

## Pergunta

A informação dos baricentros realmente melhora a busca antecipada, ou os resultados anteriores vieram apenas de olhar mais de uma entrega à frente?

Para separar essas possibilidades, comparamos duas buscas com a mesma largura, os mesmos pontos, os mesmos pontos iniciais e o mesmo refinamento 2-opt. A única diferença é a presença ou ausência do termo geométrico dos baricentros.

## Configuração

- Pontos distribuídos aleatoriamente na esfera unitária.
- Distância de rota medida por arco geodésico: (d_g(P_i,P_j)=\arccos(P_i\cdot P_j)).
- Tamanhos: 8, 10, 12, 16 e 20 pontos.
- 8 instâncias por tamanho entre 8 e 16 pontos; 5 instâncias para 20 pontos (37 instâncias no total).
- Largura da busca em feixe: 8 estados.
- Todos os pontos foram usados como início, em ambas as variantes.
- Após a construção, cada rota recebeu refinamento 2-opt.
- As mesmas instâncias e condições foram usadas nos dois métodos.

### Variante A — sem baricentro

A classificação dos estados considera o comprimento acumulado do caminho e a mesma estimativa otimista de uma conexão restante. Nenhum dado dos baricentros entra na pontuação.

### Variante B — com baricentro

Além dos mesmos termos da Variante A, acrescenta-se uma penalidade de (0,12\,\Delta\theta_B), onde (\Delta\theta_B) é a mudança angular entre as direções radiais projetadas dos baricentros de tetraedros consecutivos.

O baricentro é calculado a partir dos três últimos pontos visitados e do candidato. A direção radial é a direção do vetor baricentro a partir do centro da esfera. Se o baricentro estiver praticamente no centro, a direção não é usada naquele passo.

O peso 0,12 é mantido como parâmetro exploratório herdado do teste anterior; não foi otimizado.

## Resultados

Comprimento médio da rota, em radianos, após 2-opt:

| Pontos | Sem baricentro | Com baricentro | Diferença média |
|---:|---:|---:|---:|
| 8 | 7,550437 | 7,550437 | 0,000% |
| 10 | 8,214638 | 8,214638 | 0,000% |
| 12 | 9,041583 | 9,041583 | 0,000% |
| 16 | 10,752485 | 10,752485 | 0,000% |
| 20 | 12,268761 | 12,282345 | +0,1125% |

Contagem pareada por instância:

| Pontos | Vitórias do baricentro | Empates | Derrotas |
|---:|---:|---:|---:|
| 8 | 0 | 8 | 0 |
| 10 | 0 | 8 | 0 |
| 12 | 0 | 8 | 0 |
| 16 | 0 | 8 | 0 |
| 20 | 0 | 4 | 1 |

Nesta rodada, o uso do baricentro não venceu nenhuma instância. Em 36 das 37 instâncias, o comprimento final foi igual; na instância restante, a variante com baricentro foi aproximadamente 0,563% pior.

## Interpretação

O resultado indica que, com esta largura de busca, esta pontuação e este peso, o termo do baricentro não acrescentou informação útil suficiente para produzir rotas finais menores. A busca sem baricentro alcançou os mesmos resultados em quase todos os casos.

Isso não demonstra que baricentros sejam inúteis em qualquer algoritmo. A conclusão é limitada à implementação e aos parâmetros testados.

Também é importante notar que 2-opt pode fazer duas rotas inicialmente diferentes convergirem para o mesmo comprimento. Portanto, a igualdade final não significa necessariamente que a informação do baricentro nunca alterou a ordem de exploração; significa que ela não melhorou o resultado final medido.

## Conclusão provisória

Até aqui, a hipótese de usar o movimento dos baricentros como penalidade direta ou como sinal de ordenação da busca não demonstrou vantagem consistente.

A próxima investigação mais informativa seria mudar o papel do baricentro: em vez de penalizar sua movimentação, usá-lo para estimar a região ou o conjunto de pontos que merece ser explorado em seguida. Também vale comparar diferentes pesos e registrar o resultado antes e depois do 2-opt.

**Estado:** comparação controlada exploratória concluída; vantagem do baricentro não observada nesta configuração.
