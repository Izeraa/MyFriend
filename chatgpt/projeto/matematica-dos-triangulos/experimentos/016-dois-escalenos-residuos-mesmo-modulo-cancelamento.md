# Experimento 016 — Dois triângulos escalenos diferentes com resíduos de mesmo módulo

## Pergunta

Dois triângulos de formatos diferentes podem apresentar resíduos direcionais individuais com o mesmo módulo? Se sim, uma rotação relativa pode fazer os resíduos se cancelarem?

## Definição usada

Para um triângulo de vértices A, B, C e baricentro G:

```
R(T) = (A-G)/|A-G| + (B-G)/|B-G| + (C-G)/|C-G|
```

O resíduo é um vetor adimensional. Seu módulo não depende da escala nem da rotação do triângulo; sua orientação gira junto com o triângulo.

Convenção de lados: a = |BC|, b = |CA|, c = |AB|. Para calcular coordenadas, usamos A=(0,0), B=(c,0), C=(x,y), com x=(b²+c²-a²)/(2c) e y positivo.

## Triângulo 1

Lados:

- a = 6
- b = 5
- c = 4

Coordenadas aproximadas:

- A = (0, 0)
- B = (4, 0)
- C = (0,625; 4,960783708)

Baricentro:

- G ≈ (1,541666667; 1,653594569)

Resíduo calculado pela soma dos três versores:

- R1 ≈ (-0,11927033; -0,32589161)
- |R1| ≈ 0,347031344418

## Triângulo 2

Lados:

- a = 1,2
- b = 1
- c ≈ 1,4880409340228282

Coordenadas aproximadas:

- A = (0, 0)
- B ≈ (1,488040934; 0)
- C ≈ (0,596175072; 0,802854460)

Baricentro:

- G ≈ (0,694738669; 0,267618153)

Resíduo calculado:

- R2 ≈ (-0,16672890; 0,30435543)
- |R2| ≈ 0,347031344419

A diferença entre os módulos calculados é inferior a 10⁻¹² na precisão numérica usada. O valor de c foi encontrado numericamente, resolvendo a condição |R(1,2,1,c)| = |R(6,5,4)|.

## Os formatos são diferentes

Os lados do primeiro triângulo, em ordem crescente e normalizados pelo menor lado, são:

- T1: (1; 1,25; 1,5)

Os do segundo:

- T2: aproximadamente (1; 1,2; 1,488040934)

As razões não coincidem. Portanto, os triângulos não são semelhantes e, em particular, não são congruentes. Ambos são escalenos e satisfazem as desigualdades triangulares.

## Cancelamento por rotação

No referencial local usado nos cálculos, os ângulos dos resíduos são aproximadamente:

- arg(R1) ≈ -110,101695982°
- arg(R2) ≈ 118,714360992°

Para fazer R2 apontar exatamente no sentido oposto a R1, giramos o segundo triângulo por:

- φ ≈ 311,183943026° (sentido anti-horário, módulo 360°)

Após essa rotação ideal:

```
R2_rot = -R1
R1 + R2_rot = (0,0)
```

A igualdade de módulos e o cancelamento são resultados numéricos obtidos com a precisão apresentada. A rotação de alinhamento é determinada pela diferença entre as direções dos resíduos.

## O que este experimento sustenta

1. Triângulos escalenos de formatos não semelhantes podem ter resíduos com o mesmo módulo.
2. O módulo do resíduo, isoladamente, não identifica unicamente o formato de um triângulo escaleno.
3. Quando os módulos são iguais, uma rotação relativa pode alinhar os resíduos em sentidos opostos e produzir cancelamento vetorial.
4. O cancelamento não exige triângulos congruentes nem cópias do mesmo triângulo.

## Limites e cuidados

- A segunda medida de lado foi encontrada por busca numérica; ainda não há uma expressão algébrica fechada para ela.
- Os números apresentados são aproximações decimais. A igualdade exata do módulo não foi demonstrada simbolicamente.
- A rotação de alinhamento é uma operação sobre a orientação do segundo triângulo; não altera seus lados nem seu módulo de resíduo.
- Este experimento não prova que qualquer módulo admissível possa ser obtido por infinitos formatos, nem que a assinatura vetorial completa tenha colisões para toda orientação fixa.

## Próximos testes

1. Procurar uma família contínua de triângulos escalenos com módulo de resíduo constante.
2. Investigar se há uma descrição analítica da condição de igualdade dos módulos.
3. Testar três triângulos não semelhantes, todos com resíduos não nulos, cuja soma vetorial seja zero.
4. Separar sistematicamente duas perguntas: igualdade dos módulos antes da rotação e cancelamento depois de escolher as orientações.

## Classificação epistemológica

- **Definição:** resíduo como soma dos três versores a partir do baricentro.
- **Cálculo numérico:** os dois triângulos apresentados têm módulos de resíduo iguais dentro da precisão informada.
- **Consequência geométrica:** a rotação relativa que põe os resíduos em sentidos opostos permite cancelamento vetorial.
- **Questão em aberto:** obter uma construção algébrica exata para a dupla e estudar a família de soluções.
