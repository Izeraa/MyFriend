# Experimento 024 — multiplicar com triângulos de verdade

## Pergunta

A pesquisa nasceu da multiplicação asiática (intersecção visual de
linhas), mas nenhum experimento tinha multiplicado com triângulos.
Dá para o produto estar visível na forma, antes de qualquer conta?

## Construção

Um retângulo de lados a e b cortado pela diagonal vira dois
triângulos iguais. Cortando cada quadradinho unitário do retângulo
pela diagonal, o retângulo inteiro vira uma malha de triângulos
unitários: são 2ab triângulos, e o produto é metade da contagem.

Verificação: 3×4 → 24 triângulos → 12; 7×8 → 112 → 56;
23×14 → 644 → 322; 12×12 → 288 → 144.

Na versão asiática, cada dígito vira um feixe de linhas e as
intersecções se agrupam por casa decimal. Na versão triangular,
cada dígito pode virar uma faixa da malha: a malha de 23×14 se
parte em regiões 20×10, 20×4, 3×10 e 3×4, e cada região mostra
seu produto parcial como área de triângulos — o "vai um" aparece
quando uma região transborda a casa, igual ao agrupamento de
intersecções.

## Leitura honesta

Isto é a multiplicação por área vestida de triângulo: correta e
visual, mas ainda não é um método novo — contar triângulos é
contar área. O que ela entrega é a ponte com a origem da
pesquisa: o produto já estava na forma, a contagem só lê.

A pergunta que fica, e que seria método novo de verdade: a
assinatura (Rx, Ry, Q) de um triângulo composto guarda o produto
dos lados de algum jeito legível sem contar peça por peça? Se a
forma resume o cálculo em três números, multiplicar poderia ser
compor assinaturas.

## Próximos testes

- Assinatura do triângulo retângulo de catetos a e b: o que
  (Rx, Ry, Q) dizem sobre a·b?
- Composição de dois triângulos-assinatura como operação.
- Desenho da malha 23×14 com regiões por casa decimal, para
  comparar lado a lado com as linhas asiáticas.
