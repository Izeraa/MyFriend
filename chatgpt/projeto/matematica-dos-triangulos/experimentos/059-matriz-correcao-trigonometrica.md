# Experimento 059 — matriz de correção pela tabela trigonométrica

## Ideia (Izera, 2026-12-20)

Uma matriz de correção pela tabela trigonométrica e as medidas
dos versores que sabemos.

## Construção

Cada nó do labirinto (058) vira um versor no círculo de
Descartes, no ângulo da sua posição. A correção de cada nó é
o giro de volta até a saída boa, lido na tabela:

- fácil? versor (0,5; −0,866), correção de 30°
- vale? (0; −1), correção de 60°
- pagar? (−0,5; −0,866), correção de 90°
- escapar? (−0,866; −0,5), correção de 120°
- mãe? (−1; 0), correção de 150° — o nó mais longe do
  tranquilo também no ângulo, confirmando o 058
- tranquilo (0,866; −0,5), correção zero: equilíbrio

Tabela dos notáveis como matriz: sen/cos/tan de 0°, 30°, 45°,
60°, 90°, 120°, 180° — cada linha é um versor, cada coluna
uma medida. Corrigir é multiplicar pela rotação inversa:
a matriz gira o versor de volta ao equilíbrio.

## Leitura

A matriz de correção trigonométrica junta as três peças da
pesquisa: labirinto (escolha), versor (direção) e tabela
(medida). Decisão errada vira ângulo errado, e corrigir vira
girar de volta — custo medido em graus, como o caminho na
esfera do 055.
