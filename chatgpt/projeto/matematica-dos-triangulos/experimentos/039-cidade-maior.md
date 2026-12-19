# Experimento 039 — cidade maior, 20 entregas

## Pergunta

O sinal da direção do resíduo (Experimento 030, cidades de 9
entregas) sobrevive numa cidade maior, com 20 entregas? Sem
força bruta para o ótimo, comparo as regras entre si: só
distância contra distância premiando atravessar a favor do
resíduo (α=−0,5) e contra (α=+0,5). 50 cidades.

## Resultado

- A favor do resíduo: razão média 1,0172 contra só distância;
  venceu em 12 de 50 cidades.
- Contra o resíduo: razão média 1,0032; venceu em 15 de 50.

## Leitura honesta

O sinal não sobreviveu à cidade maior do jeito que estava: as
duas regras com resíduo ficaram piores que só distância, e a
que era boa na cidade pequena ficou pior. Pode ser o peso α
grande demais para cidade maior, pode ser o ajuste local
apagando o efeito, pode ser que o sinal do 030 era da cidade
pequena. Registrado como está: aproximação que falhou no
tamanho maior é informação também. Próximo passo se voltar ao
tema: α menor e ajuste local mais fraco.
