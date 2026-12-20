# Experimento 060 — sempre o menor ângulo entre entregas

## Ideia (Izera, 2026-12-20)

Se os ângulos entre as entregas forem os menores possíveis,
encontramos algo interessante?

## Teste

Esfera, 9 entregas, ótimo exato por força bruta, 30 cidades.
Regra: sempre ir para a entrega de menor ângulo, sem ajuste:

- Média 1,0559 do ótimo, pior caso 1,2036, ótima em 9/30

## Leitura

O menor ângulo sozinho é guloso: acerta o passo, erra a
viagem. Ele prende o entregador num canto da esfera e a volta
fica cara — ida barata, volta cara, o quadrado cobrando os
dois lados. O interessante é isso: o menor ângulo possível
em cada passo não é o menor caminho. Falta o terceiro vetor,
a rota marcada, para amarrar ida e volta.
