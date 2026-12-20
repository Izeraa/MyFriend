# Experimento 058 — labirinto de escolhas e matriz de correção

## Ideia (Izera, 2026-12-20)

O que falta para nós é como mapas mentais ou labirinto de
escolhas, tipo aquele jogo. Outra ideia: uma matriz de
correção.

## Teste: o fluxograma do técnico

Perguntas como vértices, sim/não como arestas. Matriz de
correção = passos de cada nó até cada saída:

- empresa? → tranquilo em 3, formata em 4
- chefe? → 2 e 3
- enrolar? → 2 e 3
- desculpa → 2 e 4
- colou? → 1 e 3
- parente? → 4 e 3
- mãe? → 3 e 2 (mais perto do formata!)
- escapar? → 2 e 1 (um passo do formata)
- pagar? → 3 e 4
- vale? → 2 e 3
- fácil? → 1 e 2

## Leitura

O labirinto de escolhas é o entregador com decisões no lugar
de entregas: vértice é pergunta, aresta é sim/não, rota é o
caminho das respostas. A matriz de correção precifica voltar
atrás em cada ponto — é a altura do desvio (052) aplicada a
decisão. E o mapa mostra o que o olho não vê: "sua mãe?" está
mais perto de "formata tudo!" do que de "tá tranquilo".
