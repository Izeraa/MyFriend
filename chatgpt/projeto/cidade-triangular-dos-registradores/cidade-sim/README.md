# CidadeSim

Simulador experimental em Rust para investigar a arquitetura da **Cidade Triangular dos Registradores**.

## Objetivo

Modelar a rede de comunicação por etapas, começando por uma estrutura simples e evoluindo para:

1. setores, losangos e triângulos;
2. links e caminhos;
3. transmissão concorrente de pacotes;
4. filas, buffers e congestionamento;
5. roteamento alternativo e adaptativo;
6. bancos de memória, cache e controladores;
7. comparação com topologias convencionais de NoC.

## Escala inicial de investigação

A pesquisa considera como objetivo arquitetural **1.000 losangos** e uma escala de **1.000 setores**. O simulador mantém essas quantidades como parâmetros separados: a relação exata entre setor e losango, assim como a distribuição e a conectividade, ainda será definida.

Cada losango será representado por quatro triângulos. Isso não significa que cada triângulo seja automaticamente um registrador, núcleo ou conexão.

## Estado atual

**Versão 0.1 — fundação do modelo.**

Nesta primeira etapa, o código define as entidades geométricas e a configuração da Cidade. A topologia física, os links, os roteadores e a transmissão de pacotes ainda não estão implementados.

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
