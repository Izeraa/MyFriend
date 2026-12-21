# Caminhos externos: precisão e previsibilidade de roteamento

**Estudo 013 — Cidade Triangular dos Registradores**  
**Estado:** hipótese exploratória; ainda não validada por simulação ou hardware.

## 1. Contexto geométrico

A Cidade é uma organização circular e plana baseada em triângulos.

- O triângulo é a unidade geométrica básica.
- Quatro triângulos compõem um losango.
- Losangos agrupados formam setores da Cidade.
- A malha apresenta caminhos curvos, orientados angularmente, que partem da região central em direção à periferia.
- A geometria observada não indica, por si só, se todo caminho desenhado corresponde a uma conexão física.

## 2. Observação sobre caminhos internos e externos

A representação geométrica discutida sugere pelo menos duas classes de percurso:

1. **Caminhos internos:** atravessam a estrutura de um setor, passando pelas regiões formadas pelos triângulos e losangos.
2. **Caminhos externos ou de contorno:** acompanham limites e alinhamentos entre setores, podendo permitir deslocamentos sem atravessar o interior de um setor.

Essas classes são uma forma provisória de descrever os caminhos do desenho. A topologia física — quais pontos são nós, quais segmentos são conexões e onde existem junções — ainda precisa ser definida.

## 3. Hipótese principal: precisão dos caminhos externos

Foi levantada a hipótese de que caminhos externos talvez sejam mais **precisos ou previsíveis para o roteamento**, sem serem necessariamente mais rápidos.

Possíveis explicações a investigar:

- podem oferecer referências de percurso mais claras;
- podem reduzir a necessidade de atravessar estruturas internas de setores;
- podem permitir separar parte do tráfego que circula dentro dos setores;
- podem tornar a escolha do próximo trecho mais simples em determinadas rotas.

Esses pontos são possibilidades, não resultados demonstrados. Caminhos externos também podem apresentar maior distância, congestionamento, disputa por conexões ou custos físicos adicionais.

## 4. Topologias a comparar

Ainda não foi decidido como os caminhos externos seriam implementados. Devem ser avaliadas três alternativas:

- **A — Trilhas externas independentes:** os caminhos de contorno possuem conexões próprias.
- **B — Trilhas compartilhadas:** caminhos internos e externos utilizam pontos ou segmentos de conexão em comum.
- **C — Topologia híbrida:** parte dos caminhos externos é independente e parte compartilha conexões com a malha interna.

Não escolher uma alternativa antes de definir a geometria e testar as consequências.

## 5. Métricas de avaliação

A comparação não deve usar apenas velocidade.

| Métrica | Pergunta |
|---|---|
| Correção de entrega | O pacote chega ao destino solicitado? |
| Previsibilidade | O caminho pode ser determinado de forma consistente? |
| Complexidade de roteamento | Quantas decisões ou regras são necessárias para escolher a rota? |
| Distância | Qual é o comprimento total do percurso? |
| Latência | Quanto tempo o pacote leva para chegar? |
| Congestionamento | Quanto os caminhos disputam os mesmos recursos? |
| Tolerância a falhas | Existem rotas alternativas quando uma conexão falha? |
| Custo físico | Quantas conexões, fios, área e energia são necessários? |

É importante distinguir **precisão de entrega** — chegar ao destino correto — de **previsibilidade de rota** — conseguir determinar o percurso de forma clara. São propriedades diferentes e devem ser medidas separadamente.

## 6. Experimento proposto

1. Definir os registradores como nós e as conexões físicas como arestas.
2. Desenhar explicitamente os caminhos internos, externos e mistos.
3. Criar versões comparáveis das topologias A, B e C.
4. Enviar os mesmos conjuntos de pacotes nas três versões.
5. Medir correção de entrega, previsibilidade, distância, latência, congestionamento e custo de conexões.
6. Repetir os testes com falhas em conexões e aumento de tráfego.
7. Documentar resultados, limitações e condições de cada teste.

A comparação deve manter iguais, sempre que possível, a quantidade de registradores, a carga de tráfego e a capacidade dos enlaces. Se uma topologia tiver mais conexões, esse custo deve ser registrado, não escondido.

## 7. Estado atual e conclusão provisória

A ideia a preservar é:

> Os caminhos externos talvez sejam mais certeiros e previsíveis para encaminhar informações, mas não são necessariamente mais rápidos.

Ainda não sabemos se esses caminhos são trilhas físicas independentes, compartilhadas ou híbridas. Também não sabemos se a previsibilidade percebida no desenho se traduz em vantagem no roteamento real.

**Próximo passo:** formalizar a geometria dos setores e dos caminhos de contorno, definir os nós e as conexões e então construir uma simulação comparativa. Nenhuma vantagem de desempenho deve ser considerada comprovada antes desses testes.
