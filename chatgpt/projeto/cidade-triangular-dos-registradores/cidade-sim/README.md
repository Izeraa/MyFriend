# CidadeSim

Simulador experimental em Rust para investigar a arquitetura da **Cidade Triangular dos Registradores**.

## Objetivo

Modelar a rede de comunicação por etapas, começando por uma estrutura simples e evoluindo para:

1. setores, losangos e triângulos;
2. pontos de rede e links direcionados ou bidirecionais;
3. caminhos e roteamento;
4. transmissão concorrente de pacotes;
5. filas, buffers e congestionamento;
6. roteamento alternativo e adaptativo;
7. bancos de memória, cache e controladores;
8. comparação com topologias convencionais de NoC.

## Escala inicial de investigação

A pesquisa considera como objetivo arquitetural **1.000 losangos** e uma escala de **1.000 setores**. O simulador mantém essas quantidades como parâmetros separados: a relação exata entre setor e losango, assim como a distribuição e a conectividade, ainda será definida.

Cada losango será representado por quatro triângulos. Isso não significa que cada triângulo seja automaticamente um registrador, núcleo ou conexão.

## Estado atual

**Versão 0.2 — entidades e grafo básico de conexões.**

O código define triângulos, losangos, setores e pontos de rede. O módulo `network` permite cadastrar conexões direcionadas ou bidirecionais, com capacidade abstrata por ciclo, e valida origem, destino, identificadores e capacidade. A demonstração cria uma ligação entre dois setores apenas para exercitar a estrutura; ela não representa a topologia definitiva da Cidade.

As simulações serão tratadas como experimentos: hipóteses e parâmetros serão identificados, e resultados não serão apresentados como medições de hardware real.

## Executar

```bash
cargo run
```

Executar os testes:

```bash
cargo test
```

## Princípio

A CidadeSim deve comparar arquiteturas sob condições equivalentes e registrar também resultados desfavoráveis à proposta triangular.
