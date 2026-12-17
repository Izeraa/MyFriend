# Experimento 017 — Direções radiais notáveis e valores trigonométricos exatos

## Pergunta

Quando as direções dos vetores do baricentro aos vértices coincidem com ângulos notáveis do círculo trigonométrico, o resíduo apresenta componentes com valores exatos envolvendo raízes conhecidas?

## Definição

Para vértices A, B, C e baricentro G:

```
R = (A-G)/|A-G| + (B-G)/|B-G| + (C-G)/|C-G|
```

As direções angulares aqui estudadas são as direções absolutas dos vetores GA, GB e GC em um referencial cartesiano comum. Não são, em geral, os ângulos internos do triângulo.

## Teste 1 — direções 0°, 90° e 240°

Escolhemos os vértices:

- A = (1, 0)
- B = (0, √3)
- C = (−1, −√3)

A soma dos vetores posição é zero, portanto o baricentro é G=(0,0).

Comprimentos dos lados:

- AB = 2
- BC = √13
- CA = √7

O triângulo é escaleno.

Versores radiais:

- uA = (1, 0)
- uB = (0, 1)
- uC = (−1/2, −√3/2)

Resíduo exato:

```
R = (1/2, 1 − √3/2)
```

Módulo:

```
|R| = √(2 − √3) ≈ 0,5176380902
```

As componentes incluem 1/2 e √3/2, valores trigonométricos notáveis.

## Teste 2 — direções 0°, 90° e 225°

Vértices:

- A = (1, 0)
- B = (0, 1)
- C = (−1, −1)

Baricentro G=(0,0).

Comprimentos dos lados:

- AB = √2
- BC = √5
- CA = √5

O triângulo é isósceles.

Versores:

- uA = (1, 0)
- uB = (0, 1)
- uC = (−√2/2, −√2/2)

Resíduo exato:

```
R = (1 − √2/2, 1 − √2/2)
```

Módulo:

```
|R| = √2 − 1 ≈ 0,4142135624
```

Aparece √2/2, valor associado a 45°.

## Referência — direções 0°, 120° e 240°

Três vetores unitários separados por 120° somam zero. Essa configuração corresponde ao caso equilátero quando os três vetores radiais têm o mesmo comprimento.

Resíduo:

```
R = (0,0)
```

## Observações

1. Direções radiais escolhidas em ângulos notáveis produzem componentes exatas com senos e cossenos conhecidos.
2. Os exemplos mostram que raízes como √2 e √3 aparecem naturalmente no resíduo.
3. Isso ainda não demonstra que os resíduos extremos de triângulos arbitrários ocorram em ângulos notáveis.
4. Os ângulos absolutos das três direções não são independentes: os três vetores radiais, com seus comprimentos positivos, precisam somar zero porque G é o baricentro.
5. Os intervalos angulares consecutivos em torno de G somam 360°. Não existe uma regra geral de que a soma dos três ângulos absolutos seja 180°.

## Correção de uma afirmação anterior

Uma resposta anterior sugeriu que a soma dos três ângulos absolutos das direções radiais seria congruente a 180° módulo 360°. Essa afirmação é falsa em geral. Por exemplo, no Teste 1, as direções são 0°, 90° e 240°, cuja soma é 330°. A condição correta relevante é o fechamento vetorial:

```
|GA| uA + |GB| uB + |GC| uC = (0,0)
```

## Próximos testes

- Enumerar outras combinações de ângulos notáveis que admitam três comprimentos radiais positivos e fechem o baricentro.
- Comparar resíduo, módulo e forma dos triângulos obtidos.
- Investigar se máximos ou mínimos do módulo aparecem em famílias com ângulos notáveis.
- Distinguir ângulos absolutos das direções radiais, intervalos entre elas e ângulos internos do triângulo.

## Classificação epistemológica

- **Construções exatas:** os dois triângulos apresentados têm coordenadas, baricentros e resíduos calculados exatamente.
- **Observação:** valores trigonométricos notáveis aparecem naturalmente nas componentes.
- **Hipótese em aberto:** combinações de ângulos notáveis podem ajudar a caracterizar resíduos especiais ou extremos.
- **Não demonstrado:** que os extremos gerais do resíduo ocorram necessariamente em ângulos notáveis.
