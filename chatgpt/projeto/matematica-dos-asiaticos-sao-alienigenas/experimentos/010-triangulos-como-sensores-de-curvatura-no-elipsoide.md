# Experimento 010 — Triângulos como sensores de curvatura no elipsoide

## Pergunta

É possível estimar a curvatura gaussiana local de uma superfície terrestre usando a área e os ângulos internos de pequenos triângulos geodésicos?

A investigação parte da ideia de tratar cada triângulo como uma pequena unidade de medição. O objetivo não é substituir a geodesia, mas verificar se diferentes caminhos — ângulos, áreas, curvatura teórica e relações vetoriais — convergem para a mesma descrição geométrica.

## 1. Fundamento matemático estabelecido: Gauss–Bonnet

Para um triângulo geodésico simples, cujos três lados são geodésicas da superfície, o teorema local de Gauss–Bonnet estabelece:

\[
E=\alpha+\beta+\gamma-\pi
=\int_T K\,dA.
\]

Aqui:
- \(\alpha,\beta,\gamma\) são os ângulos internos, em radianos;
- \(K\) é a curvatura gaussiana;
- \(dA\) é o elemento de área da superfície;
- \(E\) é o excesso angular.

Na esfera de raio \(R\), \(K=1/R^2\) é constante e, portanto, \(A=R^2E\). No elipsoide, a curvatura varia com a latitude; em geral, não se pode substituir a integral por uma curvatura constante multiplicada pela área sem introduzir uma aproximação.

## 2. WGS 84: curvatura gaussiana teórica

Parâmetros:
- semieixo maior \(a=6\,378\,137\) m;
- achatamento \(f=1/298.257223563\);
- primeira excentricidade ao quadrado \(e^2=f(2-f)\).

Os raios principais de curvatura são:

\[
N(\varphi)=\frac{a}{\sqrt{1-e^2\sin^2\varphi}},
\]

\[
M(\varphi)=\frac{a(1-e^2)}{(1-e^2\sin^2\varphi)^{3/2}}.
\]

A curvatura gaussiana é:

\[
K(\varphi)=\frac{1}{M(\varphi)N(\varphi)}
=\frac{(1-e^2\sin^2\varphi)^2}{a^2(1-e^2)}.
\]

A latitude \(\varphi\) é a latitude geodésica. A fórmula mostra que a curvatura gaussiana do elipsoide oblato WGS 84 varia com a latitude e é independente da longitude.

### Comparação com uma esfera de mesma área superficial

Para referência, o raio da esfera com a mesma área superficial do elipsoide WGS 84 é aproximadamente 6.371.007,181 m. A tabela mostra a diferença percentual entre a curvatura do elipsoide e a curvatura dessa esfera:

| Latitude | Diferença relativa de K |
|---:|---:|
| 0° | +0,4490% |
| 15° | +0,3589% |
| 30° | +0,1131% |
| 45° | −0,2223% |
| 60° | −0,5571% |
| 75° | −0,8019% |
| 90° | −0,8914% |

Esses valores são cálculos diretos da fórmula acima, arredondados. A comparação usa uma esfera de mesma área superficial; não significa que exista uma única esfera que reproduza todas as propriedades métricas do elipsoide.

## 3. Estimativa da curvatura por um triângulo

Definimos a curvatura média sobre o triângulo:

\[
\bar K_T=\frac{1}{A_T}\int_T K\,dA.
\]

Pelo teorema de Gauss–Bonnet:

\[
\boxed{\bar K_T=\frac{E}{A_T}}
\]

Essa expressão é exata para a curvatura média da região triangular, desde que:
- o contorno seja composto por três geodésicas;
- os ângulos sejam os ângulos internos entre as tangentes das geodésicas;
- a área e os ângulos pertençam à mesma superfície e à mesma região delimitada.

Para estimar a curvatura local em um ponto, usamos triângulos cada vez menores que contenham ou se aproximem desse ponto. Sob condições regulares, a média \(\bar K_T\) tende à curvatura local quando o diâmetro do triângulo tende a zero.

**Distinção importante:** \(E/A_T\) não é, em geral, a curvatura no centro do triângulo. Para triângulos finitos, é uma média ponderada pela área.

## 4. Hipótese experimental

**H1:** triângulos geodésicos menores permitem estimar a curvatura gaussiana local com erro menor, desde que os cálculos de área e ângulos tenham precisão suficiente.

**H2:** para triângulos de mesmo tamanho aproximado, a estimativa \(E/A_T\) muda sistematicamente com a latitude no WGS 84, acompanhando a curvatura teórica.

**H3:** triângulos de formatos e orientações diferentes, mas concentrados na mesma região, convergem para a mesma curvatura local quando seu tamanho diminui.

As hipóteses são testáveis e não devem ser tratadas como resultados antes da execução dos experimentos.

## 5. Plano de teste reproduzível

Selecionar centros em latitudes como 0°, 30°, 45°, 60° e 80°, com longitudes variadas. Em cada centro, construir triângulos geodésicos com escalas lineares aproximadas de 10 km, 50 km, 100 km e 500 km.

Para cada triângulo:

1. Gerar seus três vértices por problemas geodésicos diretos, usando distâncias e azimutes definidos.
2. Calcular os três lados e os azimutes inversos com um algoritmo geodésico elipsoidal.
3. Obter os ângulos internos a partir das direções tangentes das geodésicas em cada vértice.
4. Calcular a área geodésica do polígono limitado pelas três geodésicas.
5. Calcular \(E=\alpha+\beta+\gamma-\pi\).
6. Estimar \(\bar K_T=E/A_T\).
7. Comparar com \(K(\varphi_c)\), a curvatura teórica no centro, e também com uma média de \(K\) sobre a região, se disponível.
8. Repetir com diferentes orientações e formas de triângulo.

Erro relativo para comparação com a curvatura no centro:

\[
\varepsilon_c=
\frac{|\bar K_T-K(\varphi_c)|}{K(\varphi_c)}.
\]

Para evitar confundir erro de aproximação espacial com erro numérico, registrar separadamente:
- erro de integração/área;
- erro angular;
- erro numérico do algoritmo geodésico;
- diferença entre curvatura média da região e curvatura no centro.

### Ferramentas de referência

GeographicLib implementa algoritmos geodésicos para elipsoides e cálculo de área de polígonos geodésicos. É uma referência adequada para validar distâncias e áreas, independentemente de uma implementação própria futura em Rust ou C.

## 6. Onde entram nossos versores e produtos?

Em cada vértice, as geodésicas incidentes definem direções tangentes à superfície. Podemos representar essas direções por versores no plano tangente local.

O produto escalar entre dois versores tangentes fornece o cosseno do ângulo interno:

\[
u\cdot v=\cos\theta.
\]

O produto vetorial pode fornecer a orientação normal ao plano tangente local, desde que os vetores estejam representados no mesmo referencial tridimensional e sejam tangentes à superfície no mesmo ponto.

**Cuidado:** versores tangentes em vértices diferentes pertencem a planos tangentes diferentes. Não se deve comparar diretamente seus componentes como se estivessem no mesmo plano sem definir transporte ou um referencial comum. Uma possibilidade é transportar vetores ao longo de geodésicas; outra é expressar cada um em uma base local Leste-Norte e comparar apenas invariantes apropriados.

A assinatura triangular experimental pode incluir:

\[
S_T=(A,\alpha,\beta,\gamma,\bar K_T,
u_1\cdot v_1,u_2\cdot v_2,u_3\cdot v_3).
\]

Os últimos três produtos são os cossenos dos ângulos internos locais. Essa assinatura descreve o triângulo; não é, por si só, um identificador universal da superfície.

## 7. Limitações e cuidados

- A Terra física tem relevo, marés, variações temporais e um campo gravitacional; WGS 84 é um elipsoide de referência, não a superfície física exata.
- A latitude usada nas fórmulas é geodésica, não geocêntrica.
- Os lados do triângulo são geodésicas do elipsoide, não cordas retas no espaço.
- Para triângulos grandes, a curvatura varia dentro da região; \(E/A\) representa a média integrada.
- Triângulos degenerados, autointersectantes ou com escolha ambígua de região exigem tratamento separado.
- A aproximação local deve ser avaliada com mais de uma forma e orientação de triângulo.
- Um resultado numérico isolado não demonstra convergência; é necessário estudar a sequência de tamanhos e a estabilidade dos erros.

## 8. Estado do experimento

**Fundamento teórico estabelecido; plano experimental definido; validação numérica da malha de triângulos ainda pendente.**

A fórmula de Gauss–Bonnet e a curvatura gaussiana do elipsoide são resultados clássicos. A proposta de usar uma família de triângulos de diferentes escalas, formas e orientações como sensores numéricos é a linha experimental desta pesquisa.

Os números preliminares de triângulos 9–12–21 discutidos anteriormente não são reutilizados aqui como resultados validados: precisam ser recalculados por um fluxo reproduzível de geodésicas, ângulos e áreas elipsoidais.

## 9. Referências

- Otto Forster, *The Theorem of Gauß-Bonnet in Complex Analysis* (inclui a formulação para triângulos geodésicos): https://www.math.lmu.de/~forster/eprints/gaussbonnet.pdf
- Wolfram MathWorld, *Gauss-Bonnet Formula*: https://mathworld.wolfram.com/Gauss-BonnetFormula.html
- Charles F. F. Karney, *Algorithms for geodesics*, Journal of Geodesy 87 (2013): https://doi.org/10.1007/s00190-012-0578-z
- GeographicLib, *Geodesics on an ellipsoid*: https://geographiclib.sourceforge.io/html/python/geodesics.html
- TUM, *Fundamentals of Flight Mechanics*, parâmetros WGS 84 e raios de curvatura: https://mediatum.ub.tum.de/doc/1237119/1237119.pdf
