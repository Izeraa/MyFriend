# Experimento 044 — soma em módulo: a rotação não engana

## Ideia (Izera, 2026-12-20)

SOH CAH TOA dá as medidas das arestas. Tratando essas medidas
como vetor e usando a lei dos cossenos, somar com o resultado
do próximo triângulo em módulo — não deixar a rotação do
próximo triângulo enganar o caminho correto a traçar.

## Teste

Caminho atravessando dois triângulos vizinhos, o segundo girado
170° em relação ao primeiro:

- Soma vetorial ingênua: módulo 0,54 — o caminho "encolheu"
  porque a rotação do segundo triângulo cancelou o primeiro.
- Soma em módulo (comprimentos): 2,5 — o caminho andado de
  verdade, imune à rotação.
- Lei dos cossenos entre os vetores: |u+v| = 0,174 — mede o
  quanto a virada custou, sem perder o rumo acumulado.

## Leitura

Somar vetor com vetor deixa o triângulo girado apagar o
caminho já andado. Somar em módulo guarda o tamanho da viagem;
a lei dos cossenos guarda o preço da virada. Bússola em vez de
mapa virado: o próximo triângulo pode estar de ponta-cabeça,
o módulo não se engana.

## Limites

Demonstração com um caminho de dois triângulos. Falta testar
numa malha inteira de rota (cidade do entregador) somando em
módulo contra soma vetorial ingênua.
