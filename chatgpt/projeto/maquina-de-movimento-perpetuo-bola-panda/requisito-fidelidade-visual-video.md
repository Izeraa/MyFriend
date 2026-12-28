# Requisito de fidelidade visual na geração de vídeos

**Data:** 2026-12-28  
**Projeto:** Máquina de Movimento Perpétuo — Bola Panda / Bola Porco-Espinho  
**Status:** requisito de representação visual; não é validação física do mecanismo.

## Problema observado

Durante a criação de imagens estáticas, a configuração do mecanismo pode aparecer corretamente. Porém, ao gerar um vídeo a partir da mesma ideia, o modelo pode reinterpretar a máquina e alterar a posição ou orientação dos componentes.

Isso produz um vídeo que já não representa a configuração definida no projeto, mesmo quando a imagem de referência estava correta.

## Regra principal

A imagem estática aprovada deve ser tratada como referência geométrica obrigatória para o vídeo.

O vídeo deve preservar a mesma máquina durante todos os quadros. Não reinterpretar, reposicionar, girar, substituir, acrescentar ou remover componentes sem autorização explícita.

## Elementos que devem permanecer consistentes

- Duas molas magnéticas principais deitadas na horizontal, uma em cada extremidade da caixa, apontadas uma para a outra e para a bola.
- Bola no percurso central, com contato físico com as molas quando o movimento assim exigir.
- Duas espiras condutoras posicionadas sobre as molas magnéticas principais, conforme a imagem de referência aprovada.
- Duas molas auxiliares inclinadas aproximadamente 45° sob a gangorra.
- Caixa transparente e demais componentes da estrutura, mantendo suas posições relativas.

A configuração visual deve seguir a referência aprovada mais recente do projeto. Se houver conflito entre referências, interromper e pedir esclarecimento em vez de inventar uma nova disposição.

## Movimento permitido

O vídeo pode animar apenas os movimentos compatíveis com o mecanismo definido, por exemplo:
- deslocamento da bola ao longo dos trilhos;
- compressão e expansão das molas por contato físico;
- oscilação da gangorra;
- movimento da água, se representado.

A animação não deve alterar a orientação estrutural das molas nem fazer componentes saltarem de posição entre quadros. A interação magnética não deve substituir silenciosamente o contato físico definido para a compressão das molas.

## Verificação antes de aceitar um vídeo

1. Conferir o primeiro, o meio e o último trecho do vídeo.
2. Verificar se as molas principais continuam horizontais e voltadas para a bola.
3. Verificar se as espiras permanecem sobre as molas correspondentes.
4. Verificar se as molas auxiliares continuam inclinadas sob a gangorra.
5. Verificar se a bola mantém o percurso e o contato mecânico previstos.
6. Rejeitar ou corrigir o vídeo se a geometria mudar sem autorização.

## Texto de instrução para ferramentas de geração de vídeo

“Use a imagem aprovada como referência estrutural obrigatória. Preserve exatamente a geometria, a orientação, a posição relativa e a quantidade de todos os componentes durante todo o vídeo. Não reinterprete nem redesenhe a máquina. As duas molas magnéticas principais devem permanecer horizontais, uma em cada extremidade, apontadas para a bola. Mantenha as duas espiras sobre suas respectivas molas e as duas molas auxiliares inclinadas aproximadamente 45° sob a gangorra. Anime somente os movimentos mecânicos previstos, sem mudar a estrutura entre quadros. Se não conseguir preservar a configuração, não invente outra.”

## Observação

Este requisito trata da fidelidade visual entre imagem e vídeo. Ele não comprova que o mecanismo funciona, nem valida os resultados das simulações. A física e o balanço energético continuam precisando de análise independente.
