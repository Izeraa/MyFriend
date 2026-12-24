# Análise técnica — círculo de 1.000 losangos, caches e linhas radiais

**Data:** 2026-12-24  
**Arquivo analisado:** `circulo_1000_cache_linhas_radiais.svg` (arquivo enviado na conversa)  
**Escopo:** inspeção estrutural dos elementos SVG, coordenadas, contagens e relações entre as camadas. Esta análise não valida desempenho elétrico nem uma NoC física.

## 1. Distribuição dos 1.000 losangos

A leitura do SVG encontrou exatamente 1.000 grupos de losangos (`d0` a `d999`).

| Bloco | Losangos |
|---|---:|
| Controlador | 40 |
| L1 | 28 |
| L2 | 57 |
| L3 | 124 |
| CPU | 195 |
| GPU | 215 |
| Vídeo | 30 |
| Livres | 271 |
| Borda | 40 |
| **Total** | **1.000** |

A soma fecha sem diferença. As três caches somam **209 losangos** (L1 + L2 + L3). CPU, GPU e vídeo somam 440. Os 40 losangos da borda estão separados dos 271 losangos livres.

## 2. Camadas e elementos encontrados

O SVG separa a geometria em camadas nomeadas:

- `Losangos`: 1.000 polígonos, cada um acompanhado por quatro linhas internas. São 4.000 linhas internas.
- `Contorno`: um círculo.
- `Linhas_ao_nucleo`: 960 linhas, uma para cada losango que não pertence ao bloco Controlador.
- `Linhas_memoria`: 209 linhas, uma para cada losango das caches L1, L2 e L3.
- `Pontos_centros`: 960 círculos, um para cada ponto inicial das linhas radiais.
- `Setas`: quatro linhas e quatro polígonos, organizados visualmente como duas setas com contorno.
- `Rotulos` e `Legenda`: identificações e resumo da distribuição.

O arquivo contém 5.173 elementos SVG do tipo `line`: 4.000 linhas internas dos losangos, 960 linhas radiais, 209 linhas na camada de memória e quatro linhas usadas nas setas. Essa contagem é de elementos gráficos, não de conexões físicas independentes.

## 3. Resultado importante: as linhas de memória são duplicatas das radiais

As **209 linhas** da camada `Linhas_memoria` têm exatamente as mesmas coordenadas das 209 linhas correspondentes da camada `Linhas_ao_nucleo`. Os rótulos de bloco também coincidem:

- L1: 28 linhas;
- L2: 57 linhas;
- L3: 124 linhas.

Portanto, essas linhas não acrescentam 209 trajetos geométricos independentes. Elas destacam, em outra camada, os mesmos trajetos radiais que já estão desenhados.

Isso pode ser intencional como destaque visual, mas precisa ficar explícito na documentação. Se a intenção era desenhar conexões próprias entre L3, L2, L1 e o controlador, elas ainda não aparecem como trajetos separados.

## 4. Topologia geométrica observada

As 960 linhas radiais começam nos 960 pontos da camada `Pontos_centros`. Cada ponto inicial corresponde a um losango fora do bloco Controlador. A identificação por índice e categoria confere: as linhas `l40` a `l999` acompanham os losangos `d40` a `d999`, sem divergência de categoria.

As linhas terminam em **80 coordenadas distintas** ao redor do núcleo. Cada uma dessas 80 coordenadas recebe exatamente **12 linhas**.

- Raio aproximado dos pontos iniciais: de 130,31 a 460,91 unidades SVG.
- Raio aproximado dos pontos finais: de 77,95 a 78,06 unidades SVG.
- Os pontos finais ficam, portanto, sobre uma circunferência de raio aproximado 78, em torno do centro geométrico (600, 600).

A leitura mais segura é: o desenho representa uma **topologia geométrica em estrela**, na qual os trajetos partem dos losangos externos e chegam a 80 posições de acesso ao redor do núcleo. Cada posição recebe 12 trajetos.

Essas 80 posições são pontos geométricos de chegada no SVG; não devem ser chamadas automaticamente de portas, roteadores ou núcleos físicos. O arquivo não define o circuito que atenderia cada grupo de 12 conexões.

### Distribuição das linhas radiais por bloco

| Bloco de origem | Linhas até o núcleo |
|---|---:|
| Livres | 271 |
| GPU | 215 |
| CPU | 195 |
| L3 | 124 |
| L2 | 57 |
| Borda | 40 |
| Vídeo | 30 |
| L1 | 28 |
| **Total** | **960** |

Um detalhe importante: há linhas radiais também para os losangos classificados como **livres** e **borda**. Se essas linhas forem apenas possibilidades ou reservas de roteamento, convém identificá-las como rotas potenciais. Se forem conexões ativas, então os espaços livres e a borda deixam de ser apenas áreas sem função de comunicação.

## 5. O que o desenho permite concluir

1. A malha mantém exatamente 1.000 losangos.
2. As caches estão separadas em três grupos quantificados: L1 (28), L2 (57) e L3 (124).
3. Cada losango fora do bloco Controlador possui uma linha desenhada em direção ao anel de acesso do núcleo.
4. Os 960 trajetos chegam a 80 posições distintas, com 12 trajetos por posição.
5. As 209 linhas de memória são uma sobreposição exata de trajetos radiais já existentes.
6. A borda tem 40 losangos próprios e também possui 40 linhas radiais em direção ao núcleo.

## 6. Pontos que ainda não estão definidos ou precisam ser revistos

### 6.1 Caminho L3 → L2 → L1 → controlador

A legenda informa o fluxo `L3 → L2 → L1 → controlador`. Entretanto, as linhas das caches terminam diretamente no anel de acesso ao núcleo, assim como as linhas dos outros blocos. Não há, neste SVG, ligações geométricas explícitas entre L3 e L2, entre L2 e L1 ou entre L1 e o controlador como uma cadeia de nós.

As duas setas desenhadas na região inferior sugerem direção visual, mas não definem a direção de todas as 960 linhas nem implementam por si só a cadeia da legenda.

**Decisão pendente:** esclarecer se as linhas de memória devem ser apenas destaque dos caminhos radiais ou se devem representar uma rede separada entre os níveis de cache.

### 6.2 Capacidade de acesso ao núcleo

Cada uma das 80 posições finais recebe 12 linhas. Isso é uma concentração geométrica de 12 trajetos por ponto. Sem roteadores, buffers, arbitragem, largura de banda e regras de acesso, não é possível afirmar que essas 12 conexões possam operar simultaneamente.

**Hipótese para simulação:** tratar cada posição final como um ponto de entrada/saída candidato e testar congestionamento, filas, latência e compartilhamento entre as 12 linhas.

### 6.3 Borda como rota periférica

A hipótese anterior do projeto era investigar a borda externa como caminho periférico alternativo entre componentes. Neste SVG, porém, os 40 losangos da borda possuem linhas que apontam para o núcleo. Não há uma trilha circunferencial explícita ligando componentes ao longo da borda.

**Decisão pendente:** separar a ligação radial borda→núcleo de uma possível rota periférica ao redor da circunferência. A segunda continua sendo hipótese, não uma conexão demonstrada.

### 6.4 Cache no núcleo central

O núcleo está rotulado como **Controlador Principal** e seus 40 losangos estão classificados como `Controlador`. O SVG identifica L1, L2 e L3 em regiões externas, mas não identifica separadamente uma cache central dentro do núcleo.

A arquitetura planejada para o núcleo central prevê dois elementos: Controlador Principal e Cache. É necessário esclarecer se a cache central está representada por alguma parte dos 40 losangos do núcleo ou se ainda precisa ser identificada no desenho.

### 6.5 Sentido e tipo das conexões

O SVG usa linhas comuns, sem atributos que definam direção de tráfego, origem/destino lógico, largura de banda, prioridade ou tipo de mensagem. A aparência de uma linha não permite concluir se a ligação é unidirecional, bidirecional ou compartilhada.

## 7. Próxima etapa recomendada

Antes de redesenhar ou pintar os losangos, criar um modelo explícito de conexões. Cada ligação deverá ter, no mínimo:

- identificador próprio;
- origem e destino;
- categoria: radial, entre caches, periférica ou outra;
- sentido: unidirecional ou bidirecional;
- ponto de entrada/saída no núcleo;
- custo geométrico (comprimento);
- capacidade e regra de compartilhamento, quando definidas.

Depois disso, simular os 80 pontos de chegada, os grupos de 12 trajetos e possíveis rotas alternativas. A comparação com uma NoC convencional deverá usar cargas equivalentes e métricas como comprimento de rota, latência, congestionamento, largura de banda e consumo estimado.

## 8. Conclusão

O SVG é consistente na contagem dos 1.000 losangos. Ele apresenta 960 trajetos radiais que chegam a 80 posições no anel do núcleo, com 12 trajetos por posição. As 209 linhas da camada de memória são duplicatas geométricas de linhas radiais existentes, não uma rede separada entre L3, L2, L1 e controlador.

O desenho é uma boa hipótese geométrica para continuar a pesquisa, mas ainda não especifica uma NoC funcional. A próxima etapa deve definir nós, conexões, direção, compartilhamento e rotas alternativas antes de qualquer conclusão sobre desempenho.
