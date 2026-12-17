# Experimento 018 — Combinações de ângulos notáveis com fechamento do baricentro

## Pergunta

Quais combinações de direções radiais notáveis podem pertencer a um triângulo real cujo baricentro esteja na origem? Que resíduos aparecem nessas configurações?

## Condição geométrica

Se G=(0,0), os vetores posição dos três vértices precisam satisfazer:

```
GA + GB + GC = (0,0)
```

Escrevendo cada vetor como comprimento positivo vezes versor, a condição exige que as três direções admitam uma combinação positiva que feche o triângulo. Para três direções distintas ordenadas ao redor do círculo, isso ocorre quando cada um dos três intervalos angulares consecutivos é menor que 180°.

O resíduo, por outro lado, soma apenas os versores:

```
R = uA + uB + uC
```

Assim, os comprimentos radiais determinam se a configuração é realizável, mas o resíduo depende somente das três direções.

## Teste A — 30°, 90° e 240°

Intervalos angulares consecutivos: 60°, 150° e 150°. Todos são menores que 180°, portanto há fechamento positivo.

Escolhemos comprimentos radiais:

- GA = 1/2
- GB = 1/2
- GC = √3/2

Coordenadas:

- A = (√3/4, 1/4)
- B = (0, 1/2)
- C = (−√3/4, −3/4)

A soma das coordenadas é zero; logo G=(0,0).

Comprimentos dos lados:

- AB = 1/2
- BC = √7/2
- CA = √7/2

O triângulo é isósceles.

Versores:

- uA = (√3/2, 1/2)
- uB = (0, 1)
- uC = (−1/2, −√3/2)

Resíduo:

```
R = ((√3 − 1)/2, (3 − √3)/2)
```

Módulo:

```
|R| = √(4 − 2√3) = √3 − 1 ≈ 0,7320508076
```

## Teste B — 45°, 135° e 240°

Intervalos angulares consecutivos: 90°, 105° e 165°. Todos são menores que 180°, portanto há fechamento positivo.

Escolhemos comprimentos radiais proporcionais a:

- GA = sin(105°)
- GB = sin(165°)
- GC = sin(90°) = 1

Coordenadas exatas equivalentes:

- A = ((1+√3)/4, (1+√3)/4)
- B = ((1−√3)/4, (√3−1)/4)
- C = (−1/2, −√3/2)

A soma das coordenadas é zero; logo G=(0,0).

Comprimentos dos lados:

- AB = 1
- BC = √(10 − 3√3)/2
- CA = √(10 + 3√3)/2

Os três lados são diferentes: o triângulo é escaleno.

Versores:

- uA = (√2/2, √2/2)
- uB = (−√2/2, √2/2)
- uC = (−1/2, −√3/2)

Resíduo:

```
R = (−1/2, √2 − √3/2)
```

Módulo:

```
|R| = √(3 − √6) ≈ 0,7419637843
```

## Teste C — 60°, 150° e 210°

Intervalos angulares consecutivos: 90°, 60° e 210°.

A configuração é impossível para três vetores radiais de comprimentos estritamente positivos que partem do baricentro de um triângulo não degenerado. As direções estão contidas em um semicírculo fechado, e não há combinação positiva que feche o baricentro.

Este é um exemplo de combinação de ângulos notáveis que não pode ser usada como direções radiais de um triângulo válido.

## Comparação

- Teste A: triângulo isósceles, |R| = √3 − 1 ≈ 0,73205.
- Teste B: triângulo escaleno, |R| = √(3 − √6) ≈ 0,74196.
- Teste C: configuração impossível.

## Observações e hipóteses

1. Os exemplos realizáveis produzem expressões exatas com raízes √2, √3 e √6.
2. O triângulo escaleno do Teste B apresenta um módulo ligeiramente maior que o isósceles do Teste A.
3. A escolha das direções não é livre: o fechamento positivo do baricentro impõe uma condição geométrica.
4. O módulo do resíduo é a soma vetorial dos versores e, portanto, depende das direções, não dos comprimentos radiais escolhidos para fechar o baricentro.
5. Os exemplos não demonstram que máximos ou mínimos globais do resíduo ocorram em ângulos notáveis.

## Próximos testes

- Explorar sistematicamente outras triplas de ângulos notáveis com intervalos menores que 180°.
- Comparar resíduos de triângulos isósceles e escalenos.
- Procurar relações entre o módulo do resíduo e o maior intervalo angular entre vetores radiais.
- Investigar se há uma expressão geral para o módulo em função dos três ângulos radiais.

## Classificação epistemológica

- **Construções exatas:** Testes A e B.
- **Impossibilidade geométrica:** Teste C.
- **Observação:** raízes trigonométricas notáveis aparecem nos resíduos.
- **Hipótese em aberto:** determinadas famílias de ângulos notáveis podem revelar padrões ou extremos do resíduo.
