# Contexto técnico — técnicas de triângulos em malhas 3D

## Por que este documento existe

Durante a investigação dos resíduos direcionais de triângulos, surgiu uma pergunta importante: será que técnicas já usadas em malhas triangulares de computação gráfica e geometria discreta revelam propriedades, relações ou testes que ainda não consideramos?

Este documento reúne esse contexto para orientar perguntas futuras. Ele não afirma que o resíduo proposto já seja uma métrica de qualidade de malha, nem que substitua operadores conhecidos. A intenção é aprender com ferramentas consolidadas e criar comparações matemáticas verificáveis.

## Escopo e relação com a pesquisa principal

A pesquisa principal continua concentrada em triângulos: baricentro, vetores unitários, resíduo, deformações, assinaturas e composição vetorial.

As malhas 3D entram como contexto técnico e possível campo de aplicação futura. Não estamos mudando agora para uma teoria geral de polígonos ou para implementação em engine.

## 1. Como uma malha triangular é descrita

Uma malha triangular costuma combinar duas camadas:

- **Topologia:** quais vértices existem, quais arestas os conectam e quais trios de vértices formam as faces.
- **Geometria:** as posições dos vértices no espaço, por exemplo em coordenadas 3D.

Essa distinção é importante. A topologia informa a conectividade; a geometria informa forma, tamanho, ângulos e posição. Duas malhas podem ter conectividade semelhante e geometria diferente, ou representar uma superfície semelhante com triangulações distintas.

Em uma malha, uma face triangular é local, mas ela participa de uma estrutura maior: compartilha arestas e vértices com faces vizinhas.

## 2. Coordenadas baricêntricas e interpolação

Uma técnica fundamental é representar um ponto dentro de um triângulo como combinação afim dos vértices:

\[
P=\alpha A+\beta B+\gamma C,
\qquad \alpha+\beta+\gamma=1.
\]

Os coeficientes são coordenadas baricêntricas. Em interpolação linear por partes, valores definidos nos vértices são interpolados no interior da face. As funções-base associadas aos vértices têm propriedades como:

\[
\varphi_i(x_j)=\delta_{ij},
\qquad \sum_i\varphi_i(x)=1,
\qquad \sum_i\varphi_i(x)x_i=x.
\]

A última identidade expressa reprodução exata de posições dentro do triângulo pela interpolação linear.

**Relação com nossa pesquisa:** o baricentro aparece nos dois contextos, mas não devemos confundir os conceitos. Coordenadas baricêntricas são pesos para combinar vértices; nosso resíduo é a soma dos versores que partem do baricentro até os vértices:

\[
\vec R_T=
\frac{\overrightarrow{GA}}{|GA|}
+\frac{\overrightarrow{GB}}{|GB|}
+\frac{\overrightarrow{GC}}{|GC|}.
\]

O vocabulário é relacionado, mas os objetos matemáticos e suas funções são diferentes.

## 3. Normais de faces e vértices

Cada triângulo não degenerado em 3D define um plano e possui uma normal perpendicular a esse plano. Em computação gráfica, é comum trabalhar com normais por face e também com normais por vértice ou por canto, que podem ser interpoladas para produzir aparência visual suave.

**Relação com nosso resíduo:** a normal aponta perpendicularmente ao plano da face; o resíduo definido a partir do baricentro é uma soma de direções que pertencem ao plano da face. Portanto, resíduo e normal não são a mesma grandeza. Em 3D, o resíduo tem três componentes, mas, para uma face isolada não degenerada, ele está contido no plano da face.

Uma futura análise de malha deverá separar:
- orientação do plano da face (normal);
- orientação interna do resíduo no plano;
- orientação global e conectividade entre faces.

## 4. Laplaciano cotangente: informação das faces vizinhas

Um operador conhecido em geometria discreta é o Laplaciano cotangente. Para uma aresta compartilhada por dois triângulos, os pesos frequentemente usam os ângulos opostos a essa aresta:

\[
w_{ij}=\frac{\cot\alpha_{ij}+\cot\beta_{ij}}{2}.
\]

Uma forma de escrever a ação do operador em um vértice é:

\[
L_c(v_i)=\frac{1}{A_i}
\sum_{j\in N(i)}
\frac{\cot\alpha_{ij}+\cot\beta_{ij}}{2}(v_j-v_i),
\]

com convenções de área e sinal que podem variar entre referências e implementações.

O ponto importante para nossa investigação não é adotar agora esse operador, mas observar sua lógica: ele reúne contribuições de triângulos vizinhos e usa informação angular local para construir um comportamento na malha.

Cuidados:
- pesos cotangentes podem ser negativos em configurações obtusas;
- triângulos quase degenerados podem causar problemas numéricos;
- propriedades desejáveis como simetria, positividade e estabilidade dependem da construção e das condições da malha.

**Pergunta futura:** existe uma forma coerente de relacionar resíduos por face à vizinhança de faces, sem confundir uma soma de vetores locais com um operador diferencial discreto?

## 5. Qualidade geométrica de triângulos

Algoritmos de geração e refinamento de malhas usam critérios para detectar triângulos inadequados. Entre as medidas comuns estão:
- menor ângulo interno;
- razão de aspecto;
- razão entre raio da circunferência circunscrita e menor aresta (radius-edge ratio);
- tamanho da face e limites geométricos definidos pela aplicação.

Triângulos muito estreitos, com um ângulo muito pequeno, são frequentemente chamados de *skinny triangles*. Em certos algoritmos de refinamento, circuncentros e critérios de Delaunay são usados para melhorar a malha.

Essas medidas são referências importantes para nossa pesquisa, mas cada uma mede algo específico. Não devemos assumir que o módulo do resíduo é equivalente a qualquer uma delas.

## 6. Robustez numérica

Triângulos quase degenerados exigem atenção especial. Áreas muito pequenas podem aparecer em denominadores de fórmulas geométricas, tornando cálculos sensíveis a arredondamentos. Fórmulas com cotangentes também podem apresentar valores extremos perto de configurações degeneradas.

Nosso cálculo de resíduo também precisa de salvaguardas:
- rejeitar triângulos degenerados, nos quais o baricentro coincide com um vértice ou os versores deixam de estar definidos;
- usar precisão adequada;
- verificar a área antes de calcular coordenadas e direções;
- testar casos próximos do limite de degeneração;
- distinguir erro numérico de uma propriedade matemática.

## 7. O que nosso resíduo pode acrescentar — hipótese, não conclusão

O resíduo é adimensional e invariável à escala uniforme. Seu módulo é invariável a rotações e reflexões do triângulo, enquanto sua direção muda conforme a orientação escolhida no referencial.

Na teoria desenvolvida até aqui, o resíduo individual é nulo exatamente no caso equilátero. Isso o torna um candidato interessante para investigar afastamento do equilíbrio equilateral. Porém:
- não foi demonstrado que o módulo ordene todos os triângulos de acordo com qualidade;
- não foi demonstrado que ele seja equivalente a menor ângulo ou razão de aspecto;
- triângulos escaleno diferentes podem exigir mais informações do que apenas o módulo;
- o vetor depende de uma convenção de orientação e de um referencial para comparações entre faces.

A hipótese de trabalho é que o resíduo possa oferecer uma descrição complementar: um vetor de desequilíbrio direcional interno da face. A utilidade prática disso ainda precisa ser testada.

## 8. Experimento comparativo proposto

Quando retomarmos a comparação, começar com um conjunto pequeno e controlado de triângulos 2D:

1. equilátero;
2. isósceles não equilátero;
3. escaleno;
4. triângulo estreito com menor ângulo pequeno.

Para cada triângulo, registrar:
- lados e ângulos internos;
- área e perímetro;
- menor ângulo;
- uma razão de aspecto escolhida e definida explicitamente;
- vetor-resíduo \((R_x,R_y)\);
- módulo \(|R|\) e direção.

Manter uma convenção de escala, por exemplo perímetro fixo, para não misturar forma com tamanho. Comparar os resultados e procurar tanto correlações quanto contraexemplos.

Depois, se os resultados justificarem, investigar:
- famílias contínuas de triângulos;
- se duas formas distintas podem ter o mesmo módulo de resíduo;
- se o vetor completo distingue casos que o módulo não distingue;
- o comportamento perto de triângulos degenerados.

## 9. Questão crucial: subdivisão e dependência da triangulação

Uma superfície pode ser representada por diferentes triangulações. Por isso, uma pergunta importante para qualquer métrica aplicada a malhas é: o resultado descreve a forma da superfície ou depende de como ela foi dividida em faces?

Um teste futuro consiste em subdividir uma região triangular em triângulos menores e comparar:
- resíduos individuais das novas faces;
- soma vetorial dos resíduos;
- soma dos módulos;
- medidas geométricas da região original.

Não se deve esperar automaticamente que essas quantidades sejam preservadas. A experiência deve revelar se existe alguma regra de composição ou se a medida depende da discretização.

## 10. Soma de resíduos em uma malha

A soma vetorial global pode esconder cancelamentos entre faces. Por isso, uma investigação futura deve distinguir pelo menos:

1. **Resíduos locais:** cada face conserva seu próprio vetor.
2. **Soma dos módulos:** \(\sum_f |R_f|\), que não permite cancelamento por sentidos opostos.
3. **Soma vetorial:** \(\sum_f \vec R_f\), que pode cancelar componentes.
4. **Distribuição espacial:** onde estão as faces com resíduos maiores e como se relacionam com as vizinhas.

Como cada resíduo pertence ao plano de sua face, todos podem ser representados em coordenadas 3D globais, mas a interpretação da soma depende da orientação consistente da malha e do referencial comum.

## Fontes técnicas consultadas

- TU Dortmund — *A Hands-On Introduction to Discrete Differential Operators on Polygon Meshes: Laplacian on Triangle Meshes*: https://cg.cs.tu-dortmund.de/decker/eg26-course/02_triangle_laplacian-deck.html
- libigl — *Tutorial*: https://libigl.github.io/tutorial/
- CGAL — *Mesh Criteria*: https://doc.cgal.org/4.13.1/Mesh_2/classMeshingCriteria__2.html
- Stony Brook — *Triangular Mesh Generation in R2*: https://www3.cs.stonybrook.edu/~gu/lectures/2020/Lecture_23/Mesh2d.pdf
- Cambridge — material de aula sobre *Discrete Laplace-Beltrami* (referência consultada durante o levantamento).
- TU Dortmund — material de robustez numérica para operadores discretos em malhas triangulares (referência consultada durante o levantamento).

## Estado epistemológico e decisões

**Contexto técnico:** as malhas triangulares usam topologia, geometria, interpolação baricêntrica, normais, operadores discretos e critérios de qualidade.

**Definições conhecidas:** o resíduo é a soma dos versores do baricentro aos vértices; não é uma normal nem uma coordenada baricêntrica.

**Hipóteses:** o resíduo pode ser uma medida complementar de desequilíbrio geométrico local.

**Ainda não demonstrado:** sua utilidade como métrica de qualidade de malha, sua relação geral com medidas tradicionais e sua estabilidade sob subdivisão.

**Decisão de escopo:** manter a pesquisa atual centrada na matemática dos triângulos. Usar este documento como contexto e fonte de perguntas para experimentos futuros, sem antecipar aplicações ou conclusões.
