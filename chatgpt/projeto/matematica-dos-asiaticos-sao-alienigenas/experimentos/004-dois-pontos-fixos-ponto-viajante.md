# Experimento 004 — Dois pontos fixos e um ponto viajante

**Linha:** Matemática das Configurações de Pontos  
**Pesquisa:** Matemática dos Asiáticos São Alienígenas  
**Status:** identidade demonstrada; valores da matriz e varredura numérica verificados.

## 1. Pergunta

Fixando dois versores da matriz angular, como varia a independência espacial quando o terceiro versor percorre a esfera? É possível encontrar os valores máximo e mínimo sem testar todos os pontos de uma matriz?

## 2. Configuração usada

Matriz de produtos:

```text
P = [ 2   3   9
      8  12  36
     14  21  63 ]
```

Longitudes atribuídas às linhas: 0°, 120° e 240°.

Latitude atribuída a cada valor p por:

```text
beta(p) = -60° + 120° * (p - 2) / (63 - 2)
```

Cada ponto é convertido em versor da esfera unitária:

```text
U(alpha,beta) = (
  cos(beta)*cos(alpha),
  cos(beta)*sin(alpha),
  sin(beta)
)
```

Foram fixados:
- U: ponto de produto 9, na posição (linha 1, coluna 3), longitude 0°, latitude -46,229508°.
- V: ponto de produto 12, na posição (linha 2, coluna 2), longitude 120°, latitude -40,327869°.

Os ângulos são convertidos para radianos nos cálculos trigonométricos.

## 3. Medida

Para um terceiro versor W, a independência espacial é:

```text
I(U,V,W) = |(U x V) . W|
```

O valor é o módulo do produto misto. Também é a raiz quadrada do determinante da matriz de Gram dos três versores. Geometricamente, mede o volume do paralelepípedo formado por U, V e W.

Não é área de triângulo esférico.

## 4. Identidade para o ponto viajante

Com U e V fixos, defina N = U x V. Para um ponto W de latitude beta e longitude alpha:

```text
W = (cos(beta)cos(alpha),
     cos(beta)sin(alpha),
     sin(beta))
```

Logo:

```text
I(alpha,beta) = |N . W|

= |Nx*cos(beta)*cos(alpha)
 + Ny*cos(beta)*sin(alpha)
 + Nz*sin(beta)|
```

Esta expressão é uma identidade exata, não um ajuste experimental.

Para os dois pontos escolhidos, o cálculo fornece:

```text
N = U x V
  = (0,47675410, 0,72294133, 0,45671964)
```

Portanto:

```text
I(alpha,beta) = |
  0,47675410*cos(beta)*cos(alpha)
+ 0,72294133*cos(beta)*sin(alpha)
+ 0,45671964*sin(beta)
|
```

## 5. Extremos na esfera contínua

Como W é um versor, pela desigualdade de Cauchy-Schwarz:

```text
|(U x V) . W| <= |U x V| * |W| = |U x V|
```

A igualdade ocorre quando W está na direção de U x V ou na direção oposta.

Resultado numérico:

- Norma de N: |U x V| = 0,9790462007.
- Um ponto de máximo: longitude 56,596568°, latitude 27,806985°.
- Ponto antipodal, também máximo em módulo: longitude 236,596568°, latitude -27,806985°.
- Máximo contínuo: I = 0,9790462007.

O mínimo contínuo é zero. Ele ocorre para todo W perpendicular a N, isto é, para todos os pontos da esfera que pertencem ao plano que passa pela origem e contém U e V. A interseção desse plano com a esfera é um grande círculo.

Assim, o mínimo não é um único ponto: é uma família inteira de direções.

## 6. Teste numérico da expressão

Foi feita uma varredura uniforme:
- latitudes de -90° a +90°, em passos de 1°;
- longitudes de 0° a 359°, em passos de 1°;
- total: 181 x 360 = 65.160 direções.

Em cada direção, foram comparados o produto misto direto e a expressão angular expandida.

Resultados:
- maior diferença absoluta entre as duas formas: 3,33 x 10^-16 (erro de arredondamento de ponto flutuante);
- maior valor encontrado na grade: 0,979021691, em longitude 237° e latitude -28°;
- máximo analítico contínuo: 0,979046201;
- menor valor da grade: aproximadamente 0,000089637, em longitude 11° e latitude -53°.

A grade não contém necessariamente os pontos exatos dos extremos. Por isso, o máximo amostrado fica ligeiramente abaixo do máximo analítico e o mínimo amostrado fica ligeiramente acima de zero.

## 7. Teste nos nove pontos originais

Com U e V fixos, o terceiro ponto percorreu os nove versores da matriz:

| Produto de W | Latitude (°) | I |
|---:|---:|---:|
| 2  | -60,000000 | 0,157153763 |
| 3  | -58,032787 | 0,135048878 |
| 9  | -46,229508 | 0,000000000 |
| 8  | -48,196721 | 0,082019266 |
| 12 | -40,327869 | 0,000000000 |
| 36 | 6,885246 | 0,439664540 |
| 14 | -36,393443 | 0,966843281 |
| 21 | -22,622951 | 0,973631678 |
| 63 | 60,000000 | 0,036700489 |

Os zeros correspondem aos pontos fixos U e V, que necessariamente pertencem ao plano gerado por eles. Entre os nove pontos, o produto 21 apresentou o maior valor de I: 0,973631678.

## 8. O que foi estabelecido

1. Para dois versores fixos, a independência espacial do terceiro é o módulo da projeção deste terceiro sobre a normal ao plano dos dois primeiros.
2. O máximo sobre toda a esfera pode ser obtido sem varredura: é |U x V|, atingido nas duas direções normais.
3. O mínimo é zero e ocorre no grande círculo contido no plano dos dois versores fixos.
4. A expressão em latitude e longitude reproduz o produto misto; a comparação numérica confirma a implementação até a precisão de ponto flutuante.
5. Na matriz de nove pontos, o ponto de produto 21 é o mais independente dos dois pontos fixos escolhidos. Isso não significa que seja o melhor ponto para qualquer outro par.

## 9. Limites e próximos testes

- O teste usa uma única matriz de nove pontos e um único par fixo. Não demonstra uma regra universal sobre a distribuição dos produtos da matriz.
- A escolha linear de latitude entre -60° e +60° é uma codificação experimental, não uma propriedade natural dos produtos.
- A identidade é geral para vetores; o que pode revelar propriedades novas é estudar como as configurações e as escolhas dos pontos alteram a normal, seus extremos e suas assinaturas.
- Próximo teste sugerido: repetir o cálculo para todos os pares distintos da matriz, comparar as normas |U x V| e identificar simetrias, repetições e relações com as posições dos elementos.

## 10. Conclusão

Com dois pontos fixos, o problema contínuo deixa de exigir uma busca pela esfera inteira. A geometria fornece diretamente a resposta: a normal U x V indica as duas direções de independência máxima, enquanto o grande círculo do plano de U e V contém todas as direções de independência nula.

A descoberta deste experimento é uma redução geométrica exata do problema, não uma aceleração computacional demonstrada para uma aplicação externa.
