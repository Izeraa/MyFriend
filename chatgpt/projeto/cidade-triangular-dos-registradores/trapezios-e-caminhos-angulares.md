# Trapézios e caminhos angulares na Cidade Triangular dos Registradores

**Estudo 007 — 2026-12-21**  
**Status:** modelo geométrico inicial; hipóteses a validar  
**Base:** Cidade circular, plana, com controlador/memória/cache no centro e três anéis de 6, 12 e 18 registradores.

## 1. Observação de origem

A pesquisa retomou uma conexão entre a matemática dos triângulos e a geometria da Cidade. Os triângulos colocados entre anéis circulares podem formar regiões maiores com aparência de trapézios. Essas regiões não são apenas decoração: suas arestas podem representar caminhos físicos de comunicação.

Também surgiu a ideia de que uma formação de dados pode mudar de direção em ângulo e alcançar outro ponto da Cidade sem precisar percorrer primeiro um caminho radial e depois um caminho circular.

## 2. Geometria que será testada

A Cidade é **circular e plana**, não esférica.

- Centro: controlador, memória e cache.
- Anel interno: 6 registradores.
- Anel intermediário: 12 registradores.
- Anel externo: 18 registradores.
- Total: 36 registradores.
- Conexões circulares: ligam vizinhos no mesmo anel.
- Conexões radiais: ligam registradores de anéis diferentes ao longo de linhas que lembram meridianos.
- Conexões diagonais: ligam registradores em anéis diferentes com deslocamento angular.
- Cada aresta considerada no grafo é uma conexão física possível.

A quantidade de registradores dobra de 6 para 12 e aumenta de 12 para 18. Por isso, o encaixe entre anéis não deve ser presumido como uma repetição idêntica: o padrão de ligações e os ângulos precisam ser definidos explicitamente.

## 3. Hipótese dos trapézios

Quando dois anéis com quantidades diferentes de vértices são conectados, as regiões entre as conexões podem formar triângulos e quadriláteros. Alguns quadriláteros podem ser trapezoidais, dependendo da posição angular dos vértices e de quais arestas são ligadas.

Uma região trapezoidal pode ser vista como uma área de transição entre setores dos anéis. Ela pode conter dois triângulos, e uma diagonal interna pode oferecer uma rota alternativa entre vértices.

**Hipótese:** a organização angular dessas regiões pode criar atalhos de comunicação e rotas alternativas, reduzindo o número de transferências ou o comprimento total do percurso.

Isso ainda não é um resultado. Um desenho com uma diagonal mais curta não prova menor latência: cada aresta pode ter custo, largura de banda e congestionamento diferentes.

## 4. Teste A — caminho radial + circular contra caminho diagonal

Para um mesmo par de registradores em anéis diferentes, comparar:

1. **Rota em duas etapas:** deslocar entre anéis radialmente e depois ajustar a posição no anel circular.
2. **Rota diagonal:** atravessar uma ou mais arestas inclinadas entre anéis.
3. **Rota mista:** combinar arestas radiais, circulares e diagonais.

Medidas:
- número de saltos;
- comprimento geométrico total das arestas;
- quantidade de arestas compartilhadas com outras rotas;
- latência estimada sob uma capacidade definida por aresta.

Não misturar número de saltos com distância física: uma rota com menos saltos pode conter uma aresta mais longa.

## 5. Teste B — fluxo de dados em formação angular

Representar um conjunto de dados como uma sequência de transferências entre registradores. Testar se a formação pode avançar em ângulo, atravessando regiões triangulares/trapezoidais, em vez de seguir somente os eixos radial e circular.

Comparar:
- rota exclusivamente radial/circular;
- rota com diagonais;
- rota com diagonais e alternativas em caso de congestionamento.

O objetivo é descobrir se a geometria oferece um caminho mais curto ou mais independente, e não presumir que toda diagonal seja um atalho.

## 6. Teste C — pares funcionais e tráfego simultâneo

Manter as posições funcionais acordadas na representação:
- CPU à esquerda;
- GPU à direita;
- ARM na região superior esquerda;
- NPU na região inferior direita.

Investigar os pares de afinidade propostos:
- GPU ↔ NPU: possível troca de dados entre processamento paralelo e processamento especializado em IA;
- CPU ↔ ARM: possível cooperação entre execução/controle e o sistema ARM, conforme a arquitetura independente proposta.

Executar transferências simultâneas dos dois pares e depois acrescentar uma comunicação cruzada (por exemplo, GPU ↔ CPU). Medir conflitos de arestas, filas e latência.

A proximidade visual dos componentes não garante menor custo: os pontos de ligação reais às arestas da malha precisam ser definidos.

## 7. Modelo computacional necessário

Antes de calcular resultados, registrar uma lista explícita de vértices e arestas. Cada registrador é um vértice. Cada conexão física é uma aresta.

Cada aresta deve ter, inicialmente:
- custo de salto = 1 (modelo topológico);
- comprimento geométrico separado;
- capacidade de tráfego definida;
- identificador para detectar compartilhamento entre rotas.

Depois, repetir com custos proporcionais ao comprimento e com capacidades diferentes. Isso separa três perguntas:
1. A topologia reduz saltos?
2. A geometria reduz distância?
3. O tráfego continua eficiente sob concorrência?

## 8. O que já sabemos e o que ainda não sabemos

### Definições confirmadas
- A Cidade é circular e plana.
- A formação principal usa anéis concêntricos de 6, 12 e 18 registradores.
- As linhas radiais são conexões físicas, não apenas guias visuais.
- Triângulos e suas arestas fazem parte da estrutura de comunicação.
- A inclinação angular pode ser relevante para os caminhos.

### Hipóteses em aberto
- Certos encaixes entre anéis formam regiões trapezoidais úteis.
- Uma diagonal pode substituir uma rota radial + circular.
- Os trapézios podem oferecer caminhos alternativos e reduzir congestionamento.
- Os pares GPU–NPU e CPU–ARM podem se beneficiar de caminhos locais independentes.

### Não demonstrado
- Que a diagonal é sempre mais rápida.
- Que a topologia atual tem menos latência que outras redes.
- Que a forma trapezoidal, por si só, melhora o desempenho.
- Que os testes anteriores de anel simplificado representam a malha triangular completa.

## 9. Próximo passo

Construir o grafo exato da Cidade a partir do desenho aprovado: coordenadas angulares dos 36 registradores e lista de todas as conexões circulares, radiais e diagonais. Só então calcular os caminhos mínimos e simular tráfego simultâneo.

**Conclusão provisória:** os trapézios podem ser regiões de transição importantes na Cidade. A ideia mais promissora a testar é a possibilidade de uma formação de dados mudar de direção através das diagonais da malha, usando a geometria triangular para encontrar rotas alternativas.