# CidadeSim

Simulador experimental em Rust para investigar a arquitetura da **Cidade Triangular dos Registradores**.

## Objetivo

Construir um simulador de redes por ciclos discretos. Ele deverá permitir criar topologias, conectar pontos, transmitir pacotes, observar congestionamento e comparar arquiteturas sob as mesmas condições.

A CidadeSim não pretende simular bilhões de transistores. O foco é estudar a organização da rede, seus caminhos, recursos e comportamento de comunicação.

## Legenda de andamento

- **[confirmado]** — decisão ou etapa estabelecida e registrada.
- **[quase]** — implementação iniciada, mas ainda precisa de validação ou conclusão.
- **[ainda não]** — etapa planejada, ainda não implementada.
- **[futuro]** — possibilidade para uma fase posterior; não é requisito fechado.

Os estados indicam o andamento do projeto, não uma comprovação de desempenho em hardware real.

## Escala inicial de investigação

- **[confirmado]** Objetivo de investigar uma Cidade com 1.000 losangos.
- **[confirmado]** Escala de 1.000 setores aceita como configuração inicial.
- **[confirmado]** Cada losango é composto por quatro triângulos.
- **[ainda não]** Relação exata entre setores e losangos.
- **[ainda não]** Distribuição geométrica definitiva, vizinhanças e conexões físicas.

O simulador mantém a quantidade de setores e losangos como parâmetros separados. Não presume que sejam a mesma entidade nem que cada triângulo seja automaticamente um registrador, núcleo ou conexão.

## Etapas do projeto

### Etapa 0 — Fundação do projeto

- **[confirmado]** Criar o projeto Rust `cidade_sim`.
- **[confirmado]** Criar a estrutura `src/lib.rs` e `src/main.rs`.
- **[confirmado]** Definir entidades iniciais: `Triangle`, `Diamond`, `Sector` e `City`.
- **[confirmado]** Manter a quantidade de setores e losangos configurável.
- **[confirmado]** Compilar o projeto e executar os testes iniciais em um ambiente Rust (Muse, 2026-12-21: 12 testes verdes).

### Etapa 1 — Pontos e conexões

- **[confirmado]** Criar o módulo `network`.
- **[confirmado]** Representar pontos de rede com `NodeId`.
- **[confirmado]** Cadastrar links direcionados ou bidirecionais.
- **[confirmado]** Associar uma capacidade abstrata por ciclo a cada link.
- **[confirmado]** Permitir configurar capacidade compartilhada (half-duplex) ou independente por sentido (full-duplex) em links bidirecionais.
- **[confirmado]** Validar origem, destino, identificador repetido, auto conexão e capacidade zero.
- **[confirmado]** Compilar e executar os testes do módulo de rede.
- **[ainda não]** Definir quais pontos realmente devem ser ligados na geometria da Cidade.

A conexão demonstrativa entre dois setores em `main.rs` serve apenas para testar o cadastro. Ela não define a topologia oficial.

### Etapa 2 — Descoberta de caminhos

- **[confirmado]** Encontrar uma rota entre origem e destino (BFS, `routing.rs`).
- **[confirmado]** Informar a sequência de links utilizada.
- **[confirmado]** Contar saltos e distância lógica.
- **[ainda não]** Encontrar caminhos alternativos.
- **[confirmado]** Detectar destinos sem rota.
- **[confirmado]** Testar ciclos na rede e impedir buscas infinitas.

### Etapa 3 — Pacotes e transmissão

- **[confirmado]** Criar uma estrutura de pacote com origem, destino e tamanho.
- **[confirmado]** Simular avanço da transmissão por ciclos discretos.
- **[confirmado]** Respeitar a capacidade de cada link.
- **[confirmado]** Registrar entrega, espera e falha de entrega.

### Etapa 4 — Concorrência, filas e congestionamento

- **[confirmado]** Permitir vários pacotes simultâneos.
- **[quase]** Criar filas e buffers nos pontos de rede (fila simples por link).
- **[ainda não]** Medir utilização dos links e pontos.
- **[quase]** Medir vazão, latência e tamanho das filas (ciclos e espera total).
- **[ainda não]** Identificar gargalos e disputas por recursos.
- **[ainda não]** Comparar caminhos compartilhados e fisicamente independentes.

### Etapa 5 — Roteamento e controle adaptativo

- **[ainda não]** Escolher rotas alternativas quando houver congestionamento.
- **[ainda não]** Comparar roteamento fixo, distribuído e híbrido.
- **[ainda não]** Investigar prioridades e justiça entre fluxos.
- **[ainda não]** Testar redistribuição de solicitações entre regiões.

### Etapa 6 — Memória e controladores

- **[ainda não]** Modelar bancos de memória.
- **[ainda não]** Modelar cache e dados compartilhados.
- **[ainda não]** Investigar diretórios centrais e regionais.
- **[ainda não]** Modelar coerência e transferência de autoridade.
- **[ainda não]** Representar controlador de memória e controlador de vídeo.

### Etapa 7 — Geometria da Cidade Triangular

- **[ainda não]** Formalizar a disposição dos triângulos e losangos.
- **[quase]** Representar caminhos radiais, circulares e angulares (`city_topology.rs`: circulares + radiais).
- **[ainda não]** Diferenciar caminhos internos e externos.
- **[ainda não]** Definir cruzamentos, portas e recursos compartilhados.
- **[quase]** Gerar a topologia a partir dos parâmetros geométricos (anéis 6k).
- **[ainda não]** Testar a escala de 1.000 setores e 1.000 losangos.

A geometria só será considerada uma rede física quando suas conexões, portas, roteadores e capacidades estiverem explicitamente representados no modelo.

### Etapa 8 — Processadores e cargas de trabalho

- **[futuro]** Representar CPU, GPU, ARM e NPU como componentes separados.
- **[futuro]** Modelar cargas de trabalho e padrões de comunicação.
- **[futuro]** Investigar posicionamento adaptável conforme o perfil de uso.
- **[futuro]** Medir gargalos entre processamento, memória e comunicação.

### Etapa 9 — Comparação e avaliação externa

- **[futuro]** Comparar a Cidade Triangular com malhas e outras topologias de NoC.
- **[futuro]** Repetir os testes com a mesma demanda e capacidades equivalentes.
- **[futuro]** Registrar resultados favoráveis e desfavoráveis à Cidade.
- **[futuro]** Preparar documentação técnica e solicitar avaliação de pesquisadores e comunidades de NoC.

## Métricas que queremos acompanhar

- Vazão: quantidade de dados ou pacotes entregues por unidade de tempo.
- Latência: tempo entre envio e entrega.
- Saltos: quantidade de links percorridos.
- Congestionamento: espera e ocupação de filas.
- Utilização: quanto da capacidade de cada recurso está sendo usado.
- Paralelismo: quantos fluxos avançam simultaneamente.
- Independência: quais recursos físicos são compartilhados entre rotas.
- Custo: quantidade de links, portas, buffers e recursos necessários.

Sempre que possível, apresentar números absolutos e percentuais. Um percentual de comparação não deve ser confundido com capacidade física.

## Revisão técnica atual

- **[confirmado]** Corrigido o avanço entre saltos para que o pacote mantenha seu tamanho original em cada link.
- **[confirmado]** A busca BFS agora rejeita origem ou destino que não existam na rede, inclusive quando origem e destino são iguais.
- **[confirmado]** Pacotes de tamanho zero são contabilizados como falha.
- **[confirmado]** A fila usa rotação por ciclo para evitar que a ordem inicial tenha prioridade permanente.
- **[confirmado]** A simulação registra latência total dos pacotes entregues.
- **[confirmado]** Disponibilizar `DuplexMode::HalfDuplex` e `DuplexMode::FullDuplex` como configurações do simulador.
- **[confirmado]** Manter `simulate()` como compatibilidade e padrão half-duplex; usar `simulate_with_mode()` para escolher explicitamente o modelo.
- **[confirmado]** No full-duplex, cada sentido possui capacidade própria; tráfego no mesmo sentido continua disputando a mesma capacidade.
- **[ainda não]** Validar a revisão com compilação e `cargo test` em ambiente Rust.

## Modelos de duplex

O simulador permite comparar dois comportamentos sem escolher antecipadamente qual será usado na arquitetura final:

- **Half-duplex:** os dois sentidos de um link bidirecional compartilham a mesma capacidade por ciclo. Se a capacidade for 1, um pacote pode avançar em apenas um dos sentidos por ciclo.
- **Full-duplex:** cada sentido tem sua própria capacidade por ciclo. Com capacidade 1, um pacote pode avançar em cada sentido no mesmo ciclo; dois pacotes no mesmo sentido continuam disputando a capacidade daquele sentido.

Exemplo de uso em Rust:

```rust
use cidade_sim::{simulate_with_mode, DuplexMode};

let resultado_half = simulate_with_mode(&network, &packets, DuplexMode::HalfDuplex);
let resultado_full = simulate_with_mode(&network, &packets, DuplexMode::FullDuplex);
```

Esses modos são abstrações de comunicação. Não afirmam que os futuros enlaces da Cidade serão fisicamente half-duplex ou full-duplex. A comparação deve manter iguais a topologia, os pacotes e as capacidades nominais.

## Regras de pesquisa

1. Toda simulação deve declarar suas premissas.
2. Exemplos com números inventados devem ser identificados como ilustrativos.
3. Caminhos desenhados em direções diferentes não são automaticamente conexões físicas independentes.
4. Mais setores não garantem, sozinhos, mais vazão: links, portas, roteadores, buffers e endpoints também limitam a rede.
5. Comparações devem usar a mesma demanda e condições equivalentes.
6. Se outra topologia apresentar resultado melhor, isso também será registrado.

## Executar

Na pasta `cidade-sim`:

```bash
cargo run
cargo test
```

## Princípio

**A CidadeSim deve ajudar a descobrir o que funciona, o que não funciona e por quê — não apenas confirmar a ideia inicial.**
