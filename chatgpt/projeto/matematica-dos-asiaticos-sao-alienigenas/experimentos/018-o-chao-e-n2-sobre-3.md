# Experimento 018 — O chão de Gram é n²/3

## Teste

Olhar os mínimos dos Experimentos 015, 016 e 017 juntos:

- 4 pontos, tetraedro: Gram = 5,3333 = 16/3
- 5 pontos, pirâmide quadrada: Gram = 8,3333 = 25/3
- 6 pontos, octaedro: Gram = 12,0000 = 36/3

Todos são n²/3. É coincidência ou é chão?

A conta: a energia dos n pontos se reparte pelas três
direções principais do espaço, e a soma das três energias
é sempre n. A soma dos quadrados de três números com soma
fixa é mínima quando os três são iguais — cada um n/3 —
e aí vale 3 × (n/3)² = n²/3. E o Gram é exatamente essa
soma de quadrados. Logo nenhuma configuração desce de
n²/3: é chão exato, não aproximação.

E o chão é alcançável para todo n ≥ 4 com uma receita só:
1 polo + anel de n−1 pontos na latitude certa,
h² = (n−3) / (3(n−1)).

- 7 pontos: anel a −28,13°, Gram = 16,3333 = 49/3
- 8 pontos: anel a −29,21°, Gram = 21,3333 = 64/3
- 9 pontos: anel a −30,00°, Gram = 27,0000 = 81/3

Aleatório confirma o chão por cima: em 20.000
configurações de 7 pontos, o menor Gram foi 16,3978,
acima de 16,3333; com 8 pontos, 21,4145 acima de 21,3333.

## Leitura

O mínimo de Gram não é um sólido, é uma fórmula: n²/3.
E ele não é único — com 6 pontos, o octaedro e a receita
1 polo + anel de 5 a −26,57° têm o mesmo Gram = 12, sendo
formas bem diferentes. Gram mede o espalhamento igual nas
três direções, mas não guarda a identidade da forma —
prima do Experimento 065, onde |R| = 1 não sabia a área.

Detalhe bonito: a latitude exata da pirâmide de 5 pontos
é −24,09°, o −24° que a busca do 017 achou por tentativa.
A fórmula explica o número que o teste só tinha medido.

Limite honesto: n = 3 fica fora da receita (anel de 2 não
reparte igual), e saber que o chão existe não diz qual
configuração do chão é melhor para cada uso — para isso
vai precisar de outra régua além do Gram.
