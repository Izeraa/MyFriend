MATEMÁTICA DOS TRIÂNGULOS

OBJETIVO
Reunir as investigações matemáticas desenvolvidas nas conversas: decomposição triangular, multiplicação geométrica, vetores, versores, caminhos, áreas, sobras, desvios e convergência de resultados.

PRINCÍPIO DE INVESTIGAÇÃO
Começar por observações e modelos simples. Distinguir:
- observação
- hipótese
- definição proposta
- cálculo
- demonstração
- questão em aberto

Não declarar uma hipótese como lei matemática sem demonstração suficiente.

CONTINUIDADE
Preservar os experimentos em sua ordem lógica, incluindo tentativas inconclusivas, correções e ideias substituídas. Relacionar os registros desta pasta aos arquivos de ../../DataRabbits/ quando apropriado.

EXPERIMENTOS
- experimentos/068-cascata-de-triangulos-na-esfera.md
  Hipótese de combinar vetores de deslocamento na esfera em uma cascata de triângulos; quatro pontos não coplanares definem um tetraedro com quatro faces triangulares. A análise esclarece cordas versus arcos geodésicos e registra que a utilidade para encontrar a rota ótima ainda não foi simulada.
- experimentos/069-baricentros-dos-tetraedros-na-cascata.md
  Testa distância entre baricentros, posição radial, continuidade direcional e uma combinação dessas medidas para orientar rotas na esfera. Em 12 distribuições por tamanho (8 a 20 pontos), nenhuma variante mostrou vantagem consistente sobre vizinho mais próximo + 2-opt; resultado exploratório, com pesos e amostra limitados.
- experimentos/070-antecipacao-por-baricentros.md
  Testa antecipação recedente de 2 ou 3 entregas usando a mudança angular entre direções radiais dos baricentros de tetraedros consecutivos. Em 12 distribuições por tamanho (8, 10, 12 e 16 pontos), os ganhos foram pequenos e inconsistentes; a janela de 3 passos piorou em 16 pontos. Vantagem geral não demonstrada.
- experimentos/072-matriz-de-diferencas-dos-cruzamentos.md
  Decompõe fatores em algarismos, constrói a matriz de produtos parciais e calcula diferenças entre ligações vizinhas. Demonstra que a matriz de diferenças cruzadas é o produto externo das diferenças dos fatores e, portanto, tem posto no máximo 1. Registra a matriz angular na esfera como hipótese futura; compressão e vantagem computacional ainda não demonstradas.
- experimentos/019-colisao-vetor-residuo-comparacao-Q.md
  Constrói um triângulo isósceles e um escaleno com o mesmo vetor-resíduo (0,5; 0); compara Q após normalizar o perímetro e mostra que Q distingue este par específico, sem provar unicidade da assinatura (Rx,Ry,Q).
- experimentos/001-baricentro-seis-areas-vetores.md
  Triângulo escaleno: seis áreas iguais, soma dos vetores do baricentro aos vértices igual a zero e soma dos versores geralmente não nula.
- experimentos/002-movimento-de-um-vertice.md
  Movimento de C=(4,0) para C=(5,0): recalcula baricentro, vetores, versores, resíduo direcional e seis áreas.
- experimentos/003-componentes-do-residuo-e-expoentes.md
  Compara áreas 0,25, 0,5 e 1; separa Rx, Ry, intensidade e direção do resíduo; testa a hipótese de expoente fracionário e registra por que dois pontos não bastam para confirmar uma lei de potência.
- experimentos/004-bifurcacao-dos-minimos.md
  Varia a altura do triângulo e investiga dois mínimos locais separados por um máximo; registra evidência numérica de uma possível bifurcação sela-nó, ainda sem demonstração analítica.
- experimentos/005-composicao-vetorial-congruencia-lei-dos-cossenos.md
  Agrupamento de triângulos congruentes em grupos diferentes; resíduos individuais dos versores; soma vetorial comutativa e associativa; composição em pares pela Lei dos Cossenos; preservação de orientação e distinção entre módulo e vetor completo.
- experimentos/006-tres-triangulos-congruentes-rotacoes-120.md
  Teste com três cópias congruentes de um triângulo escaleno, rotacionadas em 0°, 120° e 240°. Cada resíduo individual é não nulo, mas a soma global é zero.
- experimentos/007-composicao-de-tres-triangulos-retangulo-centroides-e-residuos.md
  Decomposição de um retângulo 4×3 em três triângulos; confirma a média ponderada dos baricentros pela área e mostra que essa identidade não implica cancelamento dos resíduos.
- experimentos/012-resposta-linear-a-deformacao-perto-do-equilibrio.md
  Expansão local de primeira ordem para triângulos quase equiláteros; previsão assintótica do terceiro lado ótimo e do resíduo mínimo.
- experimentos/013-assinatura-vetorial-deformacao-tres-lados.md
  Linearização do resíduo perto do equilátero para alterações simultâneas nos três lados; matriz jacobiana de posto 2, núcleo associado à mudança de escala e interpretação inversa com um parâmetro livre.
- experimentos/014-relacao-local-residuo-dispersao.md
  Relação local entre resíduo vetorial e dispersão Q dos lados normalizados; |R|² ≈ (9/2)(Q−1) perto do equilátero, com relação global ainda em aberto.
- experimentos/015-reconstrucao-exata-isosceles-pelo-residuo.md
  Deriva a fórmula exata do resíduo assinado de um triângulo isósceles e sua inversão para recuperar a razão base/lado igual; demonstra a invariância à escala e compara formas com mesmo Q.
- experimentos/016-dois-escalenos-residuos-mesmo-modulo-cancelamento.md
  Busca numericamente dois triângulos escalenos não semelhantes com resíduos de mesmo módulo; mostra como uma rotação relativa permite cancelar os resíduos, registrando limites e questões abertas.
- experimentos/017-direcoes-radiais-angulos-notaveis.md
  Constrói triângulos com direções radiais em ângulos notáveis e calcula resíduos exatos com √2 e √3; corrige a relação anteriormente afirmada para a soma dos ângulos absolutos.
- experimentos/018-combinacoes-angulos-notaveis-fechamento-baricentro.md
  Testa combinações de direções radiais notáveis, verifica o fechamento positivo do baricentro e calcula resíduos exatos; inclui uma configuração impossível.

DIREÇÕES FUTURAS
- futuras-aplicacoes-malhas-3d.md
  Registra como direção futura a possível aplicação dos resíduos em malhas triangulares 3D. O escopo atual permanece concentrado nos triângulos.
- contexto-tecnico-malhas-triangulares.md
  Reúne técnicas consolidadas de malhas triangulares: topologia e geometria, coordenadas baricêntricas, normais, Laplaciano cotangente, critérios de qualidade, robustez numérica e perguntas de pesquisa para comparar o resíduo. É contexto técnico, não validação de uma nova métrica.

ESTADO ATUAL
A investigação conecta decomposição em triângulos, baricentro, vetores e versores. A soma dos vetores posição relativos ao baricentro é sempre nula, enquanto o resíduo da soma dos versores mede um desequilíbrio direcional.

A linearização perto do equilátero fornece uma assinatura vetorial local da deformação. O Experimento 014 acrescenta a dispersão quadrática Q, uma medida exata dos lados normalizados. Perto do equilátero, |R|² ≈ (9/2)(Q−1) na ordem dominante. O Experimento 019 constrói dois triângulos não congruentes com o mesmo vetor-resíduo e mostra que Q distingue esse par específico. A capacidade de identificar unicamente a forma com a assinatura (Rx,Ry,Q) permanece em investigação.

Preservar a distinção entre resultados demonstrados, resultados numéricos e hipóteses. O Experimento 068 inicia a formalização da cascata de triângulos na esfera: a estrutura tetraédrica é uma consequência geométrica de quatro pontos não coplanares, mas seu uso para melhorar rotas permanece em aberto.
