# Experimento 064 — duas famílias de triângulos: ida e volta

## Ideia (Izera, 2026-12-20)

Se a lógica é geométrica, formamos triângulos para ida e para
a volta — duas famílias. É como jogar uma maçã para cima e
cair: a família vai e a família volta. A prioridade talvez
não seja o mais perto se ele está na outra família; o caminho
começa pelo ângulo mais perto do primeiro e segundo ponto e
deixa um caminho para voltar.

## Teste

Cidade plana, eixo esquerda→direita divide as entregas em
família de ida (acima) e família de volta (abaixo); rota vai
por uma, volta pela outra. Contra guloso + 2-opt:

- 12 entregas: famílias 1,1512 da referência
- 20 entregas: famílias 1,4055

No círculo 2D, famílias por metade também perderam do
guloso (1,39–1,55 contra 1,03).

## Leitura honesta

A ideia da maçã está certa na forma — toda rota fechada tem
ida e volta — mas dividir por metade fixa erra a fronteira:
entrega perto da linha cai na família errada e a rota cruza
para buscar. A família certa não é metade do mapa, é a que a
própria rota desenha. Prioridade por família só ajuda se a
fronteira for a da rota, não a do desenho inicial.
