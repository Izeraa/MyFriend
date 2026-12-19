# Experimento 020 — busca de colisão da assinatura completa (Rx, Ry, Q)

## Pergunta

Continuação direta do Experimento 019: existem dois triângulos não
congruentes com a mesma assinatura ampliada S(T) = (Rx, Ry, Q)?

O alvo foi a assinatura do triângulo A do Experimento 019:
R = (0,5; 0) e Q ≈ 1,05266807798, lados normalizados
(0,83772234; 0,83772234; 1,32455532).

## Método

Busca numérica em duas frentes, reproduzindo as definições do
Experimento 019 (versores radiais a partir do baricentro, raios
proporcionais aos senos dos intervalos opostos, lados normalizados
para perímetro 3, Q = (a²+b²+c²)/3):

1. Amostragem aleatória de 3.000.000 de pares de direções radiais,
   excluindo formas a menos de 0,1 (soma das diferenças dos lados)
   do triângulo A. O melhor candidato distinto ficou com erro total
   ≈ 0,058 na assinatura — longe de uma colisão.
2. Resolução do sistema de três equações (Rx = 0,5; Ry = 0;
   Q = Q_A) com três incógnitas (rotação global e duas direções
   radiais relativas), a partir de 300 pontos iniciais aleatórios
   (fsolve). Todas as soluções convergentes com erro < 1e-9
   reproduziram o próprio triângulo A (distância de lados ≈ 5e-6,
   resíduo numérico), nenhuma forma distinta.

## Leitura dimensional

O espaço de formas de triângulo com perímetro fixo tem dimensão 2;
somando a rotação global, o domínio tem dimensão 3, igual ao
codomínio (Rx, Ry, Q). Colisões isoladas seriam possíveis em
princípio, mas a busca não encontrou nenhuma para este alvo — o que
é evidência numérica a favor de injetividade local ao redor de A,
não prova global.

## Conclusão

1. Nenhuma colisão da assinatura completa foi encontrada para o alvo
   do Experimento 019, nem por amostragem densa nem por resolução
   do sistema a partir de 300 inícios.
2. Isso não demonstra unicidade global de S(T) = (Rx, Ry, Q).
3. Próximos testes possíveis: repetir a busca para outros alvos
   (incluindo R próximo de 0, perto do equilátero, onde o
   Experimento 014 mostrou relação quadrática), e estudar
   analiticamente o jacobiano da assinatura para mapear onde ela
   pode deixar de ser injetiva.

## Estado epistemológico

- **Cálculo numérico:** amostragem e resolução de sistema.
- **Não demonstrado:** unicidade global da assinatura.
- **Observação:** a assinatura completa resistiu à busca de colisão
  neste alvo; o resíduo sozinho (Experimento 019) não resistia.
