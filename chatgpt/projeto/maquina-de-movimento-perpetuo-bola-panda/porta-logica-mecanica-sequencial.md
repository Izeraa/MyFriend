# Porta lógica mecânica sequencial A → B → C

Data: 2026-12-28  
Projeto: Máquina de Movimento Perpétuo — Bola Panda

## Objetivo conceitual

Investigar uma porta lógica puramente mecânica, sem eletrônica, acionada pelo movimento da gangorra e por três condições físicas A, B e C. A sequência válida é obrigatoriamente A → B → C. A barra mecânica registra o progresso e libera um mecanismo somente quando as três condições ocorrem na ordem correta.

Esta é uma arquitetura conceitual. Não foi construída nem validada experimentalmente. Os mecanismos e comportamentos descritos são hipóteses de engenharia a investigar.

## Arquitetura principal

### 1. Barra deslizante com entalhes em escada

- Uma barra deslizante possui entalhes ou posições escalonadas.
- A condição A permite o primeiro avanço.
- Somente depois do avanço de A o entalhe correspondente a B fica alinhado com o atuador de B.
- B permite o segundo avanço.
- Somente depois de B o atuador de C consegue alcançar sua posição de acionamento.
- C completa a sequência e libera a saída mecânica.
- Uma condição fora de ordem encontra uma superfície de bloqueio e não deve avançar a barra.

A barra funciona como memória mecânica de estado: sua posição representa o progresso da sequência.

### 2. Catraca e bloqueio de repetição — disparo por evento

Problema identificado: uma condição pode permanecer ativa durante parte significativa do ciclo. Se o atuador empurrar continuamente, a barra poderia avançar mais de uma posição quando o próximo entalhe se alinhasse.

Solução conceitual:
- Usar uma lingueta/catraca que produza um único avanço na transição da condição desligada para ligada (borda de subida).
- Enquanto a condição permanecer ligada, o atuador não deve produzir outro avanço.
- Para armar novamente, a condição precisa desligar e depois ligar outra vez.
- A histerese mecânica ajuda a evitar rearme provocado por vibração na fronteira.

Exemplo de histerese discutido: ligar por volta de 10° e considerar desligado somente abaixo de 7°. Esses valores são ilustrativos, não parâmetros definidos do projeto.

Isso equivale a um detector mecânico de borda: a ocorrência do evento importa, não a permanência do nível ativo.

Questão ainda aberta: se A ligar, desligar e ligar novamente enquanto a barra já está no estágio de espera por B, o segundo evento A deve ser ignorado ou deve cancelar/reiniciar a sequência? A hipótese inicial é impedir que A avance novamente enquanto a barra aguarda B, mas a política de eventos repetidos precisa ser definida.

### 3. Reset por came, mola de retorno e batente zero

Decisões conceituais:
- Um came associado à região central da gangorra inicia o reset ao final de cada ciclo.
- O came deve ter curso suficiente para recolher a barra até a posição inicial.
- Uma mola de retorno auxilia o recolhimento.
- Um batente físico define a posição zero.

Ressalva mecânica importante: encostar no batente não prova, por si só, que todas as linguetas e travas foram liberadas. Uma trava ainda engatada pode bloquear o retorno ou manter a barra sob carga.

Por isso, a sequência de reset a investigar é:
1. Liberar as linguetas e travas que retêm a barra.
2. Recolher a barra.
3. Encostar no batente físico de zero.

O batente define a referência geométrica, mas não substitui a liberação correta das travas.

### 4. Sequência incompleta: cancelar no reset

Foram comparadas duas políticas:
- Esperar: preservar A e B até C aparecer, mesmo em outro ciclo.
- Cancelar: apagar o progresso incompleto no reset de cada ciclo.

Decisão conceitual preferida: cancelar no reset.

Assim, se A e B ocorrerem, mas C não chegar antes do fim do ciclo, o came deve limpar o estado e a barra deve voltar ao zero. A memória lógica fica limitada a uma volta da gangorra, evitando combinar eventos de ciclos diferentes.

### 5. Prioridade entre C e reset

Questão aberta identificada: o que acontece se C for acionada exatamente quando o came começa a resetar a barra?

Hipótese preferida até agora: o reset tem prioridade. Uma região de bloqueio mecânico antes ou durante o reset impediria novos avanços enquanto a barra estiver sendo recolhida.

A fronteira temporal precisa ser definida geometricamente: em que posição/ângulo da gangorra o mecanismo deixa de aceitar eventos e passa a aceitar somente o reset?

## Fluxo lógico conceitual

- Estado 0: barra no zero, pronta para A.
- Evento A válido: barra avança para o estágio de B.
- Evento B válido: barra avança para o estágio de C.
- Evento C válido: sequência completa, saída mecânica liberada.
- Fim do ciclo: reset limpa estados incompletos e retorna a barra ao zero.
- Evento fora de ordem: não avança.
- Condição mantida ligada: não gera avanços repetidos.

## Princípios e ressalvas de engenharia

- **Intertravamento sequencial:** a geometria da barra determina quais atuadores podem agir em cada estágio.
- **Disparo por borda:** um evento de ativação gera um avanço; permanência do sinal não repete a ação.
- **Histerese:** limiares diferentes para ligar e desligar reduzem oscilações e falsos acionamentos próximos da fronteira.
- **Memória mecânica:** a posição da barra armazena o estado da sequência.
- **Fail-safe pretendido:** uma sequência incompleta não libera a saída; o reset deve limpar o estado. Isso ainda precisa ser demonstrado mecanicamente.
- **Falhas possíveis:** atrito, desalinhamento, carga lateral na barra, lingueta presa, mola de retorno insuficiente, batente mal posicionado e reset parcial.
- **Energia:** armar, deslocar e resetar as travas exige trabalho mecânico. Nenhum desses mecanismos cria energia; o custo deve ser contabilizado no sistema completo.

## Próximas questões de investigação

1. Definir o que fazer com uma nova borda de A enquanto a barra já aguarda B.
2. Definir a geometria e a ordem de liberação das travas antes do recolhimento da barra.
3. Definir o ponto angular/região mecânica em que o reset passa a ter prioridade sobre novos eventos.
4. Entender como confirmar que a barra e todas as linguetas realmente retornaram ao estado inicial.
5. Investigar como evitar que vibração, folga ou rebote provoquem avanço falso.

## Limites desta etapa

Até esta atualização:
- Não construir protótipo.
- Não executar simulação.
- Não declarar a arquitetura validada.
- Continuar investigando cada peça e suas interações antes de fechar o desenho.

A documentação registra decisões provisórias e perguntas abertas para preservar a continuidade entre conversas.
