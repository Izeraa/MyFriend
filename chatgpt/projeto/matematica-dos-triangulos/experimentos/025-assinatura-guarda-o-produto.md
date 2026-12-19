# Experimento 025 — a assinatura guarda o produto?

## Pergunta

Continuação do Experimento 024: a assinatura (Rx, Ry, Q) do
triângulo retângulo de catetos a e b guarda o produto a·b de
jeito legível, sem contar peça por peça?

## Resultado numérico

| a | b | a·b | Rx | Ry | \|R\| | Q |
|---:|---:|---:|---:|---:|---:|---:|
| 3 | 4 | 12 | −0,1191 | −0,4184 | 0,4350 | 1,0417 |
| 6 | 8 | 48 | −0,1191 | −0,4184 | 0,4350 | 1,0417 |
| 5 | 12 | 60 | 0,0516 | −0,7123 | 0,7142 | 1,1267 |
| 1 | 1 | 1 | −0,2599 | −0,2599 | 0,3675 | 1,0294 |
| 2 | 2 | 4 | −0,2599 | −0,2599 | 0,3675 | 1,0294 |
| 4 | 1 | 4 | −0,8723 | 0,0806 | 0,8760 | 1,2255 |
| 1 | 4 | 4 | 0,0806 | −0,8723 | 0,8760 | 1,2255 |

## Leitura

A assinatura sozinha não guarda o produto: 3×4 e 6×8 têm a mesma
assinatura e produtos 12 e 48. A assinatura é cega para escala —
ela guarda a forma (a razão a/b), não o tamanho.

Mas isso separa o cálculo em duas partes limpas:

- **Forma:** a assinatura diz a razão entre os catetos.
- **Escala:** um único número de tamanho (perímetro, hipotenusa)
  fixa o resto.
- **Produto:** a·b = escala² × f(forma). Dobrar a escala
  quadruplica o produto — o expoente 2 do Experimento 022
  aparece de novo, agora como lei do produto.

Trocar a e b espelha a assinatura (Rx ↔ Ry) e o produto não
muda: a comutatividade da multiplicação vira simetria da forma.

## Conclusão honesta

Multiplicar por assinatura não dispensa a escala; dispensa a
contagem. A forma carrega a razão, a escala carrega o tamanho, e
o produto é a composição dos dois — que é exatamente o desenho
da pesquisa: compor formas é compor cálculos, mas cada peça
guarda só a parte dela.
