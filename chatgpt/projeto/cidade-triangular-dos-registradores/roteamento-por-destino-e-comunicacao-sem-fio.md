# Estudo 008 — roteamento por destino e comunicação sem fio local

**Estado:** ideia registrada; pesquisa e testes adiados por decisão de Izera (2026-12-21).

## Ideia inicial

Izera propôs combinar duas ideias que já apareceram na pesquisa da Cidade Triangular dos Registradores:

1. Unidades de processamento ou registradores podem enviar dados indicando o destino.
2. A rede pode decidir o próximo caminho usando as conexões disponíveis — radiais, circulares e diagonais — sem exigir que o circuito físico mude de direção.

Exemplo conceitual de pacote:

```text
destino = REGISTRADOR_27
conteudo = ...
```

Cada nó intermediário poderia escolher apenas o próximo vizinho (roteamento por próximo salto), em vez de conhecer antecipadamente todo o percurso.

## Hipótese de roteamento

A geometria triangular e as conexões angulares poderiam oferecer caminhos alternativos para os dados. O destino orientaria as decisões de encaminhamento; as ligações físicas já construídas determinariam por onde o sinal pode passar.

Isso não exige que um fio ou circuito “ande” ou gire fisicamente. A seleção pode ser feita por circuitos de comutação/roteamento que habilitam uma conexão entre várias disponíveis.

## Possível comunicação por micro-ondas

Também foi levantada a possibilidade de usar microantenas e enlaces de rádio de curto alcance entre partes do processador, em vez de depender exclusivamente de conexões metálicas.

É importante distinguir duas escalas:

- **Antenas pequenas em dispositivos e redes:** já são usadas comercialmente em Wi‑Fi, celulares e sistemas 4G/5G, inclusive em conjuntos MIMO e Massive MIMO.
- **Antenas integradas dentro de chips para comunicação entre núcleos (Wireless Network-on-Chip / WiNoC):** continuam sendo uma área de pesquisa, não uma substituição amplamente adotada das interconexões metálicas convencionais.

Os obstáculos discutidos na literatura incluem área ocupada por antenas e transceptores, consumo de energia, aquecimento, eficiência de transmissão/recepção, interferência e multipercurso dentro do encapsulamento, confiabilidade e complexidade de integração. Por isso, propostas de WiNoC tendem a ser híbridas: rádio para alguns enlaces de maior alcance e fios para comunicações locais.

## Limites do registro

- Não foi demonstrado que micro-ondas seriam mais rápidas ou eficientes na Cidade.
- Não foi definido nenhum circuito, frequência, protocolo, antena ou topologia de rádio.
- Não foi demonstrado que registradores individuais devam possuir antenas.
- O roteamento por destino é uma proposta conceitual; precisa ser avaliado separadamente da escolha do meio físico.

## Referências iniciais

- Wireless network-on-chip: a survey — discute antenas integradas, custos de área/energia e desafios de integração: https://ietresearch.onlinelibrary.wiley.com/doi/10.1049/joe.2013.0209
- Metasurface-Programmable Wireless Network-On-Chip — discute limitações de tamanho e potência dos transceptores e efeitos de multipercurso: https://advanced.onlinelibrary.wiley.com/doi/10.1002/advs.202201458
- WirelessInterconnect, VLSILab / Drexel — apresenta interconexões RF sem fio como complemento híbrido às redes metálicas: https://research.coe.drexel.edu/ece/vlsi/index.php/WirelessInterconnect
- Ericsson, Massive MIMO — descreve o uso comercial de conjuntos de antenas em redes 5G: https://www.ericsson.com/en/ran/massive-mimo

## Próxima etapa (quando a pesquisa for retomada)

1. Separar roteamento lógico por destino do meio físico usado para transportar os dados.
2. Comparar enlaces metálicos, rádio de curto alcance e uma arquitetura híbrida.
3. Só então avaliar se a geometria circular/triangular favorece algum arranjo de antenas ou rotas sem fio.

**Nenhum experimento foi iniciado neste estudo.** O objetivo agora é preservar a ideia sem desviar a pesquisa geométrica atual.
