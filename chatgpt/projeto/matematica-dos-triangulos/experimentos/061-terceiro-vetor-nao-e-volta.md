# Experimento 061 — o terceiro vetor não é a volta simples

## Teste

Depois do menor ângulo guloso (060), tentar amarrar ida e
volta: custo = ângulo de ida + peso × ângulo de volta ao
início. Esfera, 9 entregas, ótimo exato, 30 cidades:

- Peso 0 (só ida): média 1,0559, ótima 9/30
- Peso 0,5: média 1,1540, ótima 4/30
- Peso 1,0: média 1,2096, ótima 2/30
- Olhar um passo à frente (ida + próxima): 1,1544, 4/30

## Leitura honesta

Cobrar a volta a cada passo piora: o entregador fica com medo
de se afastar e nunca atravessa a esfera. O terceiro vetor,
a rota marcada, não é somar a volta no custo — é a estrutura
que amarra no fim, como o 2-opt faz trocando pares depois.
Ida gulosa + correção depois ganha de ida medrosa.
