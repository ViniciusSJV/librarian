# Spec do passo 8: o front simples

**Estado:** Parada 4 da sessão de documentação, validada pelo usuário em 30/11/2026.

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md). Desenho: [desenho.md](desenho.md), seção 9b. Classificação: [classificacao.md](classificacao.md), parte E (EF3, E-muda 5 e 7, EFa4). Relatório citado: [08](../reports/mapeamento/08-percurso-envelope.md) seção C (as rotas) e MAP-O107.

## Objetivo

Um front simples para a pessoa: abrir o projeto, achar um nó por busca ou por um índice pedidos ao servidor, ver quem chama e o que é chamado (linha cheia, tracejada, lacuna), e dar o visto em cada ligação. Ele mostra com fidelidade o que o Librarian guardou e deixa a pessoa validar; quem diz se as ligações estão certas é o portão de precisão (RD-37).

## RD que cumpre

RD-27 (o passo 8), RD-35 (o visto é seguido pelo percurso), RD-37 (o critério de pronto), RD-56 (sem o grafo inteiro: busca e índice pelo servidor), RD-73 (terceiros sem CDN). E o vocabulário e o catálogo: o front traduz pelo identificador (RD-20, RD-60).

## Como é hoje

- A página (`crates/librarian-studio/web/index.html`) carrega o `graph-v2.json` inteiro ao abrir um run (`index.html:3489`; `/api/graph`, `main.rs:176-180`): 153.198.416 bytes no Healthchecks, 20.821.823 no ray tracer (MAP-O107).
- Ela chama 36 rotas (relatório 08, C); o front simples precisa de poucas: `status` (só studio e dados), `browse`, `project`, `generate`, `calls`, `used-by` (EF3).
- Não há rota para gravar a validação de uma ligação (EFa4): ela nasce no passo 6.

## O que muda

1. **A busca de nó no servidor** (RD-56): por nome ou por arquivo, em páginas. Rota nova.
2. **O índice navegável** (RD-56): pastas → arquivos → símbolos de cada arquivo, cada nível pedido ao servidor em páginas, quando aberto. Cumpre "abrir o projeto e navegar" sem saber o nome (RD-27). Rota nova.
3. **A vizinhança sob demanda** (RD-56): a partir do nó escolhido, quem chama e o que é chamado, pelas ligações guardadas e pelo percurso do passo 7 (profundidade e limite pedidos pela página, dentro do teto 6 e 120). Cada ligação mostrada como está guardada: a certeza (cheia, tracejada, lacuna), as candidatas, o motivo, o visto e a ponta "não seguida".
4. **O visto pela página**: a pessoa confirma uma candidata (ou "fora do projeto"), descarta uma candidata, ou retira um visto, pela rota do passo 6. Depois de recarregar, o visto continua e o percurso passa a seguir a ligação (RD-35).
5. **O que ficou de fora** aparece declarado: os cortes (`DEPTH_LIMIT`, `NODE_LIMIT`, com o ponto de onde continuar), as lacunas e as pontas "não seguidas", com a frase traduzida pelo identificador do catálogo.
6. **O `/api/graph` inteiro sai da página** (RD-56). Se uma ferramenta de fora precisar do grafo completo, vira exportação pedida de propósito.
7. **A página de hoje:** o que dela não entra no front simples sai da página (E-muda 7: as rotas "Contrato" ficam no back-end, chamadas pelos agentes; as de agente, que saíram ou ficaram congeladas). A forma (página nova ao lado, ou a de hoje reduzida) é a pergunta da Parada 1.
8. **Terceiros sem CDN** (RD-73): o front não pede nada a `cdn.jsdelivr.net`. **O three.js já saiu no passo 1, com a cidade 3D** (RD-80, RD-86), e a abertura da página não pede mais nada ao CDN (conferido, RD-87). Falta o ELK do fluxograma, que a página ainda busca no CDN ao abrir a vista Caminho (`loadElk`, `index.html`): o que o front simples precisar de terceiros vem de cópia local servida pelo studio.

9. **O código da página de hoje que ficou sem chamador no passo 1** (RD-81, RD-86; `docs/reports/passo-01/parada-2.md`, seção 2.2): pendência deste passo, que sai com a página de hoje. Linhas do `crates/librarian-studio/web/index.html` no fecho do passo 1:
   - **Carregadores que devolvem vazio, sem chamar rota:** `loadCommands` `:6653` (Régua: comandos, execuções e contagens vazios), `loadHot` `:5999` (medição: "sem medida"), `paintMeasure` `:5996` (só redesenha o resumo), `resetHot` `:5975`, `renderHot` `:6007`; o compositor com só "Nenhum": `profiles` `:3412` e `sendTurn` `:4993` (mostra a pergunta para copiar, não envia); a Escada nunca oferecida (`climbs = false`, `:6149`).
   - **A cidade como nomes vazios** (a vista-base é o painel simples, RD-86): `flyTo` `:2654`, `resize` `:2781`, `clearCity` `:6490`, `buildCity` `:6493`, `cityStatus` `:6496`, `placeOf` `:6497`, `paintCity` `:6500`, `fitCity` `:6501`.
   - **Sem chamador ou só com chamadores mortos:** `measuredOrigins` `:5938`, `hot`/`hotBatch`/`hotPicked` `:5956`, `ladderChoice` `:5959`, `ladderLabel` `:5960`, `factChoice` `:5961`, `countedLines` `:5965`, `callsText` `:5967`, `runsText` `:5969`, `hotStatus` `:5974`, `measureBlocked` `:5989`, `manualCounts` `:5992`, `manualNote` `:5993`, `prepareLot` `:6215`, `askFacts` `:6345`, `askHotFacts` `:6350`, `confirmContext` `:5065`, `numCtx` `:5063`, `approvedGate` `:4063`, `turnExecutions` `:5103`, `executionLine` `:6665`, `executionView` `:6677`, `measuredOn` `:6811` e `measuredPicks` `:6817` (o filtro "só o que teve contagem" do caminho nunca liga); e as chaves de tradução desses textos.

## O que não muda

- **O back-end do percurso e das ligações** (passos 6 e 7): o front só lê e grava vistos pela rota que existe.
- **O congelado** (RD-27): léxico, busca por pergunta, acervo, agentes. A busca de nó do item 1 não é a busca por pergunta (que é do léxico): é por nome ou arquivo.
- **A régua**: o portão continua sendo quem diz se a ligação está certa (RD-37).

## Paradas da sessão de implementação

- **Parada 1 (só leitura e documento):** o desenho das telas (abrir, buscar, índice, vizinhança, visto, o que ficou de fora), as rotas novas e as que saem da página, o que acontece com a página de hoje e com as baterias que a testam (as 10 que ficaram depois do passo 1), e o sorteio do critério de pronto (abaixo), com a semente. Pare para o usuário validar.
- **Parada 2 (o código):** as rotas, o front, as baterias novas do front; os testes; o portão.
- **Parada 3 (a volta no trajeto conhecido):** o critério de pronto, feito com o usuário.

## Critério de pronto (RD-37: a "volta no trajeto conhecido")

No Healthchecks e no ray tracer:
1. um sorteio de cerca de 20 chamadas da verdade validada (amostras HC e RT), estratificado (cheia, tracejada com 1 candidata, tracejada com várias, lacuna), aparece no front **exatamente como está guardado** (estado, candidatas, motivo); cada uma é achada pela busca ou pelo índice (RD-56);
2. o usuário dá o visto numa tracejada, recarrega a página, e o visto continua lá, e o percurso passa a segui-la (RD-35);
3. uma tracejada sem visto aparece como "não seguida", com as candidatas (RD-36);
4. o que ficou de fora (limites, lacunas) aparece declarado;
5. a bateria nova do front cobre o que as baterias do passo 1 conferiam e continua valendo (RD-83): preparar uma pergunta pelo compositor e pela seleção; a vista Pacote abrir e mostrar H1 a H4, o pacote e a proveniência; a pergunta ter "Ver pacote"; a inspeção juntar ao rascunho; a vista Seleção com esse nome, na aba e no título; os títulos da vista Pacote e da Seleção em inglês (as 12 da `tela-simplificacao` listadas em `docs/reports/passo-01/parada-2.md`, seção 8; as 3 do D8 não entram, porque o roteamento foi com a pergunta de desempenho para o agente).

**Fora do critério** (RD-37): conferir no front todas as 241 chamadas da verdade (é trabalho do portão); uma ligação que aparece errada porque a regra ainda erra não reprova o front.

Também: a página não pede mais o `/api/graph` nem nada a um CDN; `docs/plano/00-estado.md` atualizado; com o passo 8 feito, o congelado da RD-27 deixa de estar congelado (o PLANO segue com o que vem depois do 8).

## O que o portão de precisão mede

**As ligações não mudam:** mesmas contagens. O front não muda nenhum veredito; os vistos gravados pela página não entram na classificação do portão (passo 6).

## Riscos

- **A página de hoje e as baterias dela:** as baterias vivas testam a página atual (a vista das chamadas e dos usos, os homônimos, o `chosen`); com a página trocada, elas saem ou são refeitas para o front novo. Cada verificação que deixar de existir vai listada, como no passo 1.
- **O volume do índice e da busca** no Healthchecks (61.506 nós no grafo, MAP-O107): por isso tudo em páginas, pelo servidor.
- **O visto dado pela página** é de pessoa: a rota não tem como provar quem está do outro lado. *Leitura minha:* identificar a pessoa (`by`) fica para quando o Librarian for a uma empresa (desenho, seção 10, "Para depois").

## Conferências do usuário

- O desenho das telas e o destino da página de hoje (Parada 1).
- O sorteio das cerca de 20 chamadas, com a semente.
- A volta no trajeto conhecido (Parada 3), feita pelo usuário.
