# Experimento 056 — entregas x, y, z na esfera: como as fórmulas se saem

## Ideia (Izera, 2026-12-20)

A esfera circular terá pontos de entrega em coordenadas
x, y, z, vários, talvez emparelhados — e vamos ver como as
nossas fórmulas se saem.

## Teste

Entregas como versores (x, y, z) na esfera, caminho em ângulo.
Distância angular pura contra a fórmula do entregador
(Experimento 052) adaptada: custo = ângulo − 0,5 × altura
angular do desvio. 20 cidades por tamanho:

- 20 entregas: caminho médio 12,291 rad; fórmula/base 1,0014;
  652 testes (n² = 400)
- 50 entregas: caminho 19,367 rad; fórmula/base 1,0026;
  4.988 testes (n² = 2.500)

## Leitura honesta

Na esfera grande, a fórmula da altura não ajuda — fica um fio
acima da distância pura, como o sinal do Experimento 039 não
sobreviveu na cidade maior. O custo de construir continua na
casa do n² (um pouco acima, sem borda para podar). As fórmulas
se saem assim: a geometria entrega a rota, o truque fino da
altura era da cidade pequena.
