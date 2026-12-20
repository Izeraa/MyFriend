# Experimento 005 — Projeções, meridianos e distorção cartográfica

## Objetivo

Investigar se as relações angulares entre os pontos de uma configuração esférica podem ajudar a descrever ou prever as distorções produzidas por diferentes projeções.

A distorção do mapa-múndi trouxe uma conexão importante: projetar uma esfera em um plano exige deformar pelo menos alguma propriedade geométrica. A pesquisa passa a comparar não apenas posições e distâncias, mas também o tipo e a distribuição da distorção.

## Relação com a pesquisa

Este experimento pertence à **Matemática dos Asiáticos São Alienígenas**, na linha **Matemática das Configurações de Pontos**.

> Uma configuração de pontos não deve ser estudada apenas pelas coordenadas individuais, mas também pelas relações matemáticas entre todos os seus pontos.

A pesquisa não presume que exista uma projeção universalmente melhor. Uma projeção pode preservar uma propriedade e distorcer outra.

## 1. Distinções necessárias

### Meridiano

Um meridiano é um semicírculo de um círculo máximo que liga os polos geográficos. Seu plano contém o eixo de rotação da esfera. Para comparar planos meridianos, a diferença de longitude entre seus planos pode ser considerada módulo 180°. Isso é diferente de comparar direções orientadas ou pontos sobre a esfera.

### Projeção ortográfica

A projeção ortográfica representa pontos da esfera por suas componentes em um plano. Se n é a normal unitária do plano e D é o vetor entre dois pontos, a razão entre o comprimento projetado e o comprimento original da corda é:

\[F=\sqrt{1-\frac{(D\cdot n)^2}{|D|^2}}.\]

Se gamma é o ângulo entre D e n, então:

\[F=|\sin\gamma|.\]

A fórmula mede a preservação da distância entre as projeções dos dois pontos. Ela não mede, por si só, distorção de área ou de ângulo local.

### Projeções cartográficas

Projeções cartográficas transformam coordenadas esféricas em coordenadas planas. Diferentes métodos têm diferentes propriedades:

- **Mercator:** é conforme (preserva ângulos locais), mas sua escala cresce com a latitude e as áreas ficam muito ampliadas perto dos polos. Para a esfera, o fator de escala local é sec(phi) e o fator de área é sec²(phi).
- **Gall–Peters:** é uma projeção cilíndrica equivalente, construída para preservar áreas; formas e ângulos locais são distorcidos.
- **Robinson:** é uma projeção de compromisso, concebida para uma aparência global equilibrada; não é estritamente conforme nem equivalente.

Esses exemplos mostram por que “melhor projeção” precisa sempre indicar qual propriedade está sendo avaliada.

## 2. Relação matemática com a tangente

Na projeção de Mercator esférica, a coordenada vertical é:

\[y=R\ln\left(\tan\left(\frac{\pi}{4}+\frac{\phi}{2}\right)\right),\]

onde R é o raio da esfera e phi é a latitude.

A derivada é:

\[\frac{dy}{d\phi}=R\sec\phi.\]

Isso fornece uma conexão concreta com a ideia da tangente: a função tangente aparece na transformação de latitude, enquanto a taxa de crescimento da coordenada vertical envolve a secante. A escala local da projeção cresce como sec(phi) e diverge quando a latitude se aproxima dos polos.

Importante: isso não demonstra que a tangente determina o melhor meridiano de uma projeção ortográfica. São problemas e métricas diferentes.

## 3. Métricas a comparar

Para cada projeção e configuração, registrar separadamente:

1. **Distâncias:** razão entre distância projetada e distância original, deixando claro se a distância original é corda ou arco geodésico.
2. **Ângulos locais:** variação entre ângulos de pequenos segmentos que partem do mesmo ponto.
3. **Áreas:** razão entre área projetada e área esférica correspondente.
4. **Forma:** variação relativa entre escalas em direções diferentes.
5. **Visibilidade:** pontos ocultos ou não representáveis, quando aplicável.

Não combinar essas métricas em uma única nota sem definir pesos e justificá-los.

## 4. Hipóteses de investigação

- H1: a direção do plano de projeção que melhor preserva as distâncias entre um conjunto finito de pontos depende da configuração completa dos pontos.
- H2: a matriz de direções dos segmentos pode fornecer uma aproximação para prever a direção que maximiza a preservação média.
- H3: a direção que melhor preserva distâncias pode ser diferente daquela que melhor preserva ângulos, áreas ou formas.
- H4: comparar várias projeções pode revelar relações que ficam ocultas em uma única projeção.
- H5: a distribuição angular dos segmentos pode formar uma assinatura útil para descrever o perfil de distorção.

Estas são hipóteses, não resultados demonstrados.

## 5. Modelo de comparação para projeções ortográficas

Para N pontos, há N(N-1)/2 pares. Para cada orientação de projeção lambda, calcular:

\[F_k(\lambda)=\sqrt{1-\frac{(D_k\cdot n_\lambda)^2}{|D_k|^2}}\]

e a média simples:

\[\overline F(\lambda)=\frac{2}{N(N-1)}\sum_k F_k(\lambda).\]

A orientação que maximiza essa média é a melhor apenas segundo esse critério específico e para aquela configuração. Também registrar mínimo, máximo, dispersão e resultados por par, para que a média não esconda perdas severas.

Uma aproximação de primeira ordem pode usar a matriz:

\[M=\frac{1}{K}\sum_{k=1}^{K}v_kv_k^T,\]

onde v_k é a direção horizontal normalizada do segmento k e K=N(N-1)/2. Essa matriz resume parte da distribuição das direções. A aproximação baseada nela não substitui a avaliação da função original; termos de ordem superior podem alterar o ótimo.

## 6. Limites e cuidados

- Projeção ortográfica sobre um plano vertical não é a mesma coisa que uma projeção cartográfica mundial como Mercator.
- A comparação entre cordas 3D e distâncias projetadas não deve ser confundida com comparação entre arcos geodésicos e distâncias cartográficas.
- Uma média de preservação de distâncias não mede conformidade, equivalência de áreas ou qualidade visual.
- Resultados obtidos com nove pontos e quatro orientações são específicos dessa amostra.
- Ângulos próximos de 90° podem ser relevantes em certas fórmulas, mas não constituem automaticamente meridianos especiais.
- Os valores numéricos preliminares de ângulos ótimos apresentados na conversa devem ser tratados como resultados exploratórios ainda não reproduzidos em um script independente. Não são evidência para uma lei geral.

## 7. Próximos testes

1. Implementar as fórmulas de projeção ortográfica e cartográfica em um mesmo programa de teste, mantendo as métricas separadas.
2. Recalcular, de forma reproduzível, a varredura de orientação ortográfica para os nove pontos.
3. Comparar a previsão pela matriz M com a otimização direta e medir o erro angular.
4. Repetir com várias configurações de pontos, incluindo rotações da mesma configuração.
5. Comparar Mercator, Gall–Peters e Robinson usando pontos e pequenas regiões em latitudes controladas.
6. Investigar se uma assinatura compacta da configuração prevê o perfil de distorção.

## Estado

**Pesquisa aberta.** A conexão com cartografia está estabelecida conceitualmente e as fórmulas de referência foram registradas. Ainda não foi executado neste experimento um benchmark reproduzível entre Mercator, Gall–Peters, Robinson e projeções ortográficas. Nenhuma hipótese sobre um meridiano universalmente ótimo foi confirmada.
