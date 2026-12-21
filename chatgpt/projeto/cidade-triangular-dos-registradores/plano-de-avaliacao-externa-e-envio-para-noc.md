# Plano de avaliação externa e envio da Cidade a pesquisadores de NoC

**Estudo 012 — 2026-12-21**  
**Status:** etapa futura; executar somente quando a arquitetura e a documentação estiverem maduras.

## 1. Intenção

Quando a pesquisa da Cidade Triangular dos Registradores / Processador estiver concluída em uma versão apresentável, preparar e enviar a proposta por e-mail a pesquisadores, grupos ou comunidades que trabalham com **Networks-on-Chip (NoC)**.

A intenção é obter uma avaliação técnica independente: críticas, identificação de problemas, comparação com trabalhos existentes e, se houver interesse, possíveis sugestões ou colaborações.

## 2. Não enviar uma ideia incompleta como se fosse um processador validado

Antes do contato, preparar um pacote técnico que separe claramente:

- **Arquitetura proposta:** geometria circular, anéis, losangos, triângulos, registradores e posições dos blocos de processamento.
- **Topologia física:** lista explícita de nós e arestas, incluindo ligações radiais, circulares, diagonais e angulares.
- **Roteamento:** como o destino é identificado e como são escolhidos caminhos radiais, angulares ou mistos.
- **Comunicação:** links bidirecionais ou canais separados, e eventual estudo de comunicação sem fio/WiNoC.
- **Resultados:** simulações reproduzíveis, parâmetros, métricas e limitações.
- **Comparações:** baselines adequados, como mesh, ring, torus, topologias hierárquicas e outras topologias relevantes.
- **Custos físicos:** área de interconexão, número de links, energia, latência, largura de banda, congestionamento e comportamento térmico, quando houver modelos confiáveis.

Hipóteses não testadas devem continuar identificadas como hipóteses. Simulações simplificadas não devem ser apresentadas como medições de silício.

## 3. Preparar o e-mail

O e-mail deverá ser curto, respeitoso e objetivo. Deve:

1. Apresentar a Cidade e a motivação para sua geometria circular e losangular.
2. Explicar as rotas radiais para o centro e as rotas angulares entre bairros.
3. Destacar o que já foi testado e o que permanece hipótese.
4. Incluir o link do repositório e os documentos técnicos essenciais.
5. Fazer perguntas específicas: a topologia é coerente? Quais comparações faltam? Quais gargalos ou custos físicos foram ignorados?
6. Convidar à crítica técnica, sem presumir novidade, superioridade ou interesse em colaboração.

## 4. Escolher destinatários

Pesquisar grupos acadêmicos, laboratórios, autores de artigos e comunidades técnicas que publiquem sobre NoC, interconexões on-chip, roteamento, topologias heterogêneas e arquitetura de computadores.

Priorizar contatos institucionais ou profissionais publicamente indicados para assuntos acadêmicos. Não enviar mensagens em massa; adaptar cada e-mail ao trabalho do destinatário.

## 5. Checklist antes do envio

- [ ] Desenho final legível e com legenda.
- [ ] Grafo da topologia completo, sem ambiguidades sobre cruzamentos e junções.
- [ ] Algoritmo de roteamento descrito.
- [ ] Simulações e scripts disponíveis para reprodução.
- [ ] Comparações com baselines relevantes.
- [ ] Resultados negativos, limitações e hipóteses explicitados.
- [ ] README e documentos revisados.
- [ ] Resumo técnico de uma ou duas páginas preparado.
- [ ] Lista pequena de destinatários relevantes selecionada.
- [ ] E-mail revisado antes do envio.

## 6. Princípio

O objetivo do contato não é anunciar que a Cidade já é melhor que as topologias existentes. É apresentar uma proposta organizada e permitir que pessoas da área ajudem a descobrir se ela tem mérito, onde falha e como pode evoluir.

**Lembrete de marco:** quando Izera e o assistente considerarem a pesquisa e a documentação suficientemente concluídas, retomar este estudo e preparar o envio por e-mail a pesquisadores/comunidades de NoC. Este é um lembrete condicionado à conclusão do projeto, não uma data fixa.
