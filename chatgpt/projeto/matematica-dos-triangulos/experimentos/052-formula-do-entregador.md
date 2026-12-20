# Experimento 052 — fórmula do entregador com altura

## Ideia (Izera, 2026-12-20)

Com altura, largura e ângulo entre duas grandezas (051), tentar
fazer uma fórmula para o entregador.

## A fórmula testada

Custo de ir da entrega atual para a candidata:

custo = distância + peso × altura

onde altura é a altura do triângulo (entrega anterior, atual,
candidata) sobre a base anterior→candidata — quanto o caminho
desvia da linha reta, medido como no Experimento 050.

## Teste

30 cidades, 9 entregas, ótimo por força bruta, vizinho mais
próximo + 2-opt:

- Peso 0 (só distância): média 1,0049, ótima 25/30
- Peso +0,5: 1,0080, 22/30
- Peso +1,0: 1,0075, 23/30
- Peso +2,0: 1,0093, 22/30
- Peso −0,5: **1,0037, ótima 26/30**
- Peso −1,0: 1,0049, 24/30

## Leitura honesta

Penalizar a altura piora; premiar a altura levemente melhora.
Mesmo sinal dos Experimentos 023 e 030: o desvio não é erro,
é ponte — triângulo alto costuma ligar grupos de entregas.
A fórmula existe e o sinal é consistente, mas o ganho é
pequeno: sinal, não lei. O milhão segue escapando.
