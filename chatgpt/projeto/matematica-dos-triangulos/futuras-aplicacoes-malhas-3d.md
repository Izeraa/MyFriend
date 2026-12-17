# Direção futura — Triângulos e malhas 3D

## Ideia registrada

Foi levantada a possibilidade de aplicar futuramente os estudos sobre resíduos direcionais de triângulos à análise de malhas triangulares usadas em computação gráfica, jogos e modelos 3D.

A observação que motivou a ideia é que triângulos são uma representação fundamental de superfícies 3D em muitas etapas dos pipelines gráficos. Uma malha pode conter milhares ou milhões de faces triangulares, oferecendo um campo de investigação para as propriedades geométricas que estamos estudando.

## Escopo atual: permanecer nos triângulos

Esta anotação **não altera o escopo da investigação atual**. O foco continua sendo compreender profundamente o triângulo: seu baricentro, seus versores, seu resíduo vetorial, suas deformações, suas assinaturas e as condições de composição e cancelamento.

Não vamos iniciar agora uma teoria geral de polígonos, quadriláteros ou outras formas. A possibilidade de estudar outras formas fica registrada apenas como direção futura, sem competir com a pesquisa atual.

## Possíveis aplicações futuras em malhas triangulares

Depois de consolidar a matemática dos triângulos, poderemos investigar:

1. Calcular o resíduo individual de cada face triangular de uma malha 3D.
2. Estudar distribuições locais de resíduos em regiões da superfície.
3. Comparar soma vetorial dos resíduos com soma de seus módulos, observando que cancelamentos podem esconder desequilíbrios locais.
4. Medir como os resíduos mudam quando vértices são deslocados e a malha é deformada.
5. Investigar a influência de subdividir uma face em triângulos menores, distinguindo propriedades da forma de propriedades dependentes da triangulação.
6. Comparar o método com métricas já utilizadas para qualidade de malhas, curvatura, normais e deformação.

## Cuidados matemáticos previstos

- Em 3D, cada resíduo é um vetor com três componentes.
- A soma global exige um referencial comum e uma convenção coerente de orientação.
- O resíduo de cada triângulo é definido relativamente ao seu próprio baricentro; não deve ser confundido com a normal da face.
- A soma dos resíduos pode sofrer cancelamentos. Por isso, analisar apenas o vetor global pode ocultar padrões locais.
- O centroide dos vértices, o centroide da área e o baricentro de uma face triangular são conceitos que precisam ser usados com precisão.
- Uma aplicação só deverá ser considerada útil após testes e comparação com métodos existentes.

## Relação possível com WolfStorm/VulkanFox

A computação gráfica do WolfStorm/VulkanFox pode futuramente servir como ambiente de experimentação e visualização de malhas triangulares. Isso é uma possibilidade de integração, não uma implementação decidida.

## Estado epistemológico

- **Observação estabelecida:** malhas triangulares são amplamente usadas na representação e renderização de superfícies 3D.
- **Ideia de pesquisa:** usar resíduos direcionais triangulares para estudar propriedades locais e globais dessas malhas.
- **Ainda não demonstrado:** que o resíduo ofereça métricas melhores, mais baratas ou complementares de valor prático em relação às técnicas existentes.
- **Decisão de escopo:** continuar primeiro a investigação matemática dos triângulos isolados e de suas composições. Outras formas e aplicações 3D ficam para etapas futuras.
