# Spec do passo 1: remoção

**Estado:** Parada 3 da sessão de documentação, validada pelo usuário em 30/11/2026. **Passo fechado em 01/12/2026**, com os ajustes das RD-80 a RD-89 (seção "Fechamento", no fim); relatórios em [docs/reports/passo-01/](../reports/passo-01/).

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md). Classificação: [classificacao.md](classificacao.md), partes B1 (LS1), D (DS1 a DS4) e E (ES1 a ES10, EF6). Relatórios citados: [07](../reports/mapeamento/07-envio.md) seções C1 e G, [08](../reports/mapeamento/08-percurso-envelope.md) seções C, E, F e G; [docs/reports/baterias/parada-2.md](../reports/baterias/parada-2.md) (a nova tentativa por CDN).

## Objetivo

Tirar do escopo do Librarian o que sai, antes de qualquer outra mudança, para haver menos código a mexer depois (RD-22, item 1): o Medir, a Escada, a Régua, o portão de mudanças, o Portão 3 do fato, o transporte ao LLM, a prosa, as skills, o SYSTEM, o campo `language` e as baterias que testam o que sai. As três peças da Escada que o ciclo da lacuna usa saem do `ladder` para um módulo próprio.

## RD que cumpre

RD-1, RD-5 e RD-11 (o transporte sai), RD-20 (prosa, skills, SYSTEM, `language`), RD-22 (item 1), RD-23 (o bloco Medir, Escada, Régua, portão de mudanças), RD-41 (o homônimo "resolvido pela medição"), RD-42 (as três peças ficam, num módulo próprio), RD-43 (o Portão 3), RD-44 (as duas baterias), RD-64 (a captura do graph-engine **não** sai), RD-73 (a `tela-estado` ganha a nova tentativa por CDN).

## A regra de "sair" (RD-23)

"Apagar só se necessário. Na dúvida, o código fica no repositório, sem uso e sem melhora." Por isso, cada peça abaixo tem um destino:
- **some da superfície:** a rota sai do `match` de `crates/librarian-studio/src/main.rs:112-275` e a página deixa de chamá-la;
- **vai para um agente** (a classificação E a manda para o agente de experimentos, RD-19): o código fica, sem rota, até a fase dos agentes; a forma (deixar compilado sem uso, ou tirar do build e citar o commit em que estava) é a pergunta da Parada 1 (ver "Conferências do usuário");
- **sobra:** apagado, com o commit anterior citado no relatório da parada.

## O que muda

| Peça | Onde está (relatórios 07 e 08; a conferir de novo na Parada 1) | Destino (classificação) |
|---|---|---|
| Medir tudo: `instrument.rs` (`plan`, `hotspots`, `coverage`), `execute_instrumented` (`execution.rs:313-352`) | `crates/librarian-studio/src/instrument.rs`; rotas `/api/instrument/run` (`main.rs:235-238`), `/api/hotspots` (`:239-245`), `/api/measure-detail` (`:246`) | vai para um agente (ES3) |
| A pergunta de desempenho (`performance_question`, `questions.rs:334`) | rota `/api/performance-question` (`main.rs:247-250`) | vai para um agente (ES3) |
| As leituras da medição: no envelope (o papel `cost`, `called_measured`, `did_not_run`; `envelope.rs:254-262`, `:458`, `:522`), na página (`measuredPicks`, "só o que rodou", `index.html:7545-7564`, `:7590`, `:7603-7605`), na Escada (`main.rs:463`) | — | sobra (ES2, ES4; RD-41) |
| O homônimo "resolvido pela medição": `envelope.rs:259-260` e `index.html:7559-7562` (duas regras diferentes, MAP-O113) | — | sai (RD-41) |
| O campo `measure_at_question` do pacote (`store.rs:990-997`) e a linha da H4 (`store.rs:679-682`) | — | sai (ES5; RD-46). *Leitura do relatório 08:* apagar o campo muda o formato gravado; os registros antigos são laboratório (RD-21) |
| A Escada: o laço (`main.rs:359-473`) e a rota `/api/ladder` (`main.rs:190`) | `crates/librarian-studio/src/ladder.rs` | vai para um agente (ES6) |
| A política de subir de modelo (a ação `ladder` do catálogo, `crates/librarian-llm-engine/src/models.rs:316-327`) | — | sobra (ES7) |
| O portão de mudanças: `ladder::review`, `verdict`, `gain`, `worse`, `counters_gone`, `measurement_issues` (`ladder.rs:1-11`, `:101`, `:122`, `:172`) | — | vai para um agente (ES6) |
| A Régua: `execute` (`execution.rs:253`), a aprovação por hash, a cópia no commit; rotas `/api/commands`, `/api/commands/approve`, `/api/commands/run`, `/api/executions` (`main.rs:214-234`) | `crates/librarian-studio/src/execution.rs` | vai para um agente (ES6) |
| O Portão 3 do fato de mudança (`facts.rs:141-146`) | — | sai (ES8; RD-39, RD-43). Até o passo 8, nenhum fato de mudança é aprovado, e isso fica declarado (RD-43) |
| `ladder::outcome`, `lacuna_names`, `resolve` | lidos pelo `Keeper` (`crates/librarian-studio/src/store.rs:75-79`) e gravados no registro de evidência (`crates/librarian-ingest/src/evidence.rs:848`, o valor `ladder::resolve`) | **ficam**, num módulo do ciclo da lacuna fora do `ladder` (EF6; RD-42). O valor gravado no registro muda no passo 2, não aqui |
| O transporte ao LLM | `crates/librarian-llm-engine/src/transport.rs`, `ollama/`, `cli/prepare_ollama.rs`, `cli/send_ollama.rs`, os binários `prepare_ollama` e `send_ollama`, `models.rs`; no studio, `llm.rs`, `/api/send` (`main.rs:189`), `/api/modelfiles` (`main.rs:274`), a parte LLM de `/api/status` (`main.rs:114-120`), o `task_for_question` (`main.rs:340`) | sai (DS3; RD-5, RD-11) |
| O léxico pelo LLM: `/api/lexicon/suggest` com provedor (`main.rs:255-263`; `store.rs:1190` → `llm::send_lexicon`, `llm.rs:51-53`) | — | sai o envio; fica o caminho `manual`, que monta o pedido sem chamar ninguém (LS1). O léxico fica congelado (RD-27) |
| A prosa: `answer_format` (`store.rs:202-204`, `:228-231`, padrão `Prose`), o ramo de prosa do `verify_for_send` (`store.rs:1091-1099`) e do envio (`main.rs:344-347`) | — | sai (DS1; RD-20): só claims |
| As skills | `skills/` (hoje só `ponytail`), `"skills": []` nas 4 tarefas (`modelfiles/catalog.json:58`, `:71`, `:85`, `:102`), `llm.rs:70`, `transport.rs:88`, `:95`, `store.rs:1331`, a parte de `/api/status` | sai (DS2) |
| O SYSTEM e o catálogo de modelos | `modelfiles/` (`system/*.txt`, `catalog.json`); o studio espera a pasta ao lado dos dados (`main.rs:66`) | sai (DS3) |
| O campo `language` | `store.rs:1682-1688` (`models::Language`; `language_of`) | sai (DS3; RD-20) |
| As instruções ao modelo dentro do query | `crates/librarian-llm-engine/src/claims.rs:213-275`, `claims/english.rs`, `edits.rs:9`, `location.rs:27`, `patch.rs:7`, `text.rs:8`; as 4 instruções padrão do graph-engine (`graph_engine.rs:244-249`) | sai (DS3; RD-20, RD-38). Ver "Riscos": mudam os bytes do query |
| As rotas sem uso pela página | `/api/project/export` (`main.rs:269-272`), `/api/path-questions` (`main.rs:147-154`), `/api/modelfiles` | sai (ES10) |
| As baterias `tela-simplificacao` (47 verificações) e `tela-passo6` (36) | `tools/precisao/telas.js:27-28`; `crates/librarian-studio/tests/tela/` | saem (ES9; RD-44). O relatório da parada lista as 83 verificações que deixam de existir e por quê |
| A abertura da página na `tela-estado`, que fica: hoje sem a nova tentativa por CDN | `crates/librarian-studio/tests/tela/tela-estado.js` (`page.goto` em `:43` e `:286`; a Parada 1 confere) | muda: ganha a mesma nova tentativa das 9 baterias de `docs/reports/` (só quando todas as falhas da abertura são de `cdn.jsdelivr.net`; até 3 vezes; `NOVA TENTATIVA` na saída), aqui porque o passo já muda o hash das fontes (RD-73) |
| A cópia de `skills/` e `modelfiles/` pelas baterias | `tools/precisao/telas.js:64` | muda junto, se as pastas saírem |
| A cidade 3D e o import do three.js (RD-80, RD-86; acrescentada no passo) | `crates/librarian-studio/web/index.html:403-407` (o import map), `:2523-2524` (os imports), `:2540-2569` (a cena), `:6946-7175` (a cidade), `:8274-8317` (rótulos e laço de desenho) | sai; a vista-base do centro vira um painel simples, com o mesmo nome interno. O `/api/graph` fica na página até o passo 8 (RD-56); o ELK, no CDN até o passo 8 (RD-73) |
| A cópia de `modelfiles/` pelas 9 baterias de `docs/reports/` (RD-89; acrescentada no passo) | `tela-21.js:111` e as equivalentes das outras 8 | sai |

## O que não muda

- A regra de ligação, o grafo, o extrator, o percurso (`calls_from`, `UseIndex`): nada. O portão mede isso (abaixo).
- **A captura de execução do graph-engine** (`graph_engine/capture.rs`, `filesystem.rs:18-87`, a validação de `test_run` em `graph_engine.rs:428-470`): **fica**, congelada e sem uso (RD-64); a spec do passo 1 é o lugar de dizer por quê.
- **O ray tracer:** `src/count.rs` e os binários `src/bin/librarian_measure*.rs` ficam; são drivers do gabarito do 2.4e e 3 entradas de `amostra-rt.json` os citam (relatório 08, F; MAP-O115).
- O congelado (RD-27): o léxico (exceto o envio pelo LLM), a busca, o acervo, o perfil do Django, o parser do Ruff.
- As rotas que ficam (relatório 08, C): `status` (só studio e dados), `browse`, `project`, `generate`, `graph`, `calls`, `used-by`, e as "Contrato" (`ask`, `gathered-question`, `evidence`, `paste`, `lexicon/check`, a parte mecânica de `envelope/suggest`). As de agente que não executam nem medem (`continue`, `review`, `facts`, `turns`, `inventory`) ficam por ora; o destino delas é da fase dos agentes.
- O hash das fontes do portão muda (o passo mexe em `crates/`): é esperado.

## Paradas da sessão de implementação

- **Parada 1 (o mapa da remoção, só leitura):** conferir de novo cada `ARQUIVO:linha` da tabela no código de hoje; listar, para cada peça, quem a usa (`grep`, dizendo o que ele não pega); listar os testes e as baterias afetados, com as verificações que deixam de existir; propor o destino final de cada peça. Pare e peça ao usuário as decisões da seção "Conferências do usuário".
- **Parada 2 (a remoção):** o código; os testes ajustados; o portão; as baterias que ficam (10 de 12); o relatório com o que saiu, o commit anterior de cada peça apagada e o que deixou de ser verificado.

## Critério de pronto

- Nenhuma rota da tabela responde; a página não as chama.
- `cargo test --workspace --locked` passa; as 10 baterias que ficam passam (na forma do `CLAUDE.md`, "Comandos"; RD-71, RD-73). A `tela-estado` **não** ganha a nova tentativa por CDN: com a cidade e o three.js fora (RD-80), a abertura da página não pede nada ao CDN, conferido (RD-87).
- A página não importa o three.js nem desenha a cidade (RD-80, RD-86).
- O portão de precisão: APROVADO, igual à linha de base.
- `grep` de `instrument|hotspots|ladder|execute_instrumented|skills|answer_format|Prose|language_of|transport::` em `crates/` só acha o que a Parada 1 decidiu deixar (dizendo o que o grep não pega).
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

**As ligações não mudam.** O portão tem de dar APROVADO, com as mesmas contagens da linha de base (amostras, população, usos, invariante do `used_by`), sobre o hash de fontes novo. Uma diferença em qualquer contagem é defeito da remoção. O portão não usa nada do que sai (relatório 08, F: `grep` em `portao.js`, `lib.js`, `telas.js`, `amostra.js`, `estrato-unique.js`, 0 linhas).

## Riscos

- **Os bytes do query mudam** se as instruções saírem (`claims.rs:213-275`) e se o `language` sair: os testes que fixam bytes mudam junto (a conferência byte a byte do query, `claims::verify`; as fixtures `legacy-v0.1` do graph-engine, relatório 02, MAP-O14). Se o volume for grande, a alternativa é deixar as instruções para o passo 5 (o contrato); decisão na Parada 1.
- **O studio exige `modelfiles/`** ao lado dos dados (`main.rs:66`): tirar a pasta pede mudar o `Store` junto.
- **O `Keeper` e o registro de evidência dependem do `ladder`** (`store.rs:75-79`, `evidence.rs:848`): mover as três peças sem mudar o valor gravado (o nome muda no passo 2).
- **`tela-estado.js` aborta as rotas que saem** (`:275`, relatório 08, F): conferir que continua passando; a nova tentativa por CDN entra junto, sem mudar o número de verificações (RD-73).
- **O pacote grava `measure_at_question`:** os pacotes antigos continuam com o campo; o código novo não pode recusar lê-los se ainda precisar deles (são laboratório, RD-21).

## Conferências do usuário

- Para cada peça que "vai para um agente": deixar compilada e sem uso, ou tirar do build e citar o commit onde estava.
- Se as instruções ao modelo saem aqui ou no passo 5.
- A lista das 83 verificações das duas baterias que deixam de existir.
- Que as rotas "de agente" que não executam (`continue`, `review`, `facts`, `turns`, `inventory`) ficam por ora.

## Fechamento (01/12/2026)

O que o passo fez diferente da tabela acima, por decisão do usuário nas Paradas 1 e 2 ([parada-1.md](../reports/passo-01/parada-1.md), seção 9; [parada-2.md](../reports/passo-01/parada-2.md)):

- **As peças que "vão para um agente"** ficam compiladas e sem rota (RD-81); a lista do que ficou sem uso, com `ARQUIVO:linha`, está na Parada 2, seção 1.5.
- **As instruções ao modelo e o campo `language` ficam** até o passo 5 (RD-82). O `grep` do critério de pronto acha `language_of` (`store.rs`, a língua das instruções do claims e do pedido manual do léxico) e `answer_format` (o campo gravado em cada `question.json`, lido para os registros antigos), pelo que esta decisão deixa; a Parada 2, seção 6, diz cada resto.
- **O campo `measure_at_question` não sai do pacote** (RD-88): o formato não muda; a pergunta e a sugestão novas gravam "sem medida"; o `latest_measure` sai do `/api/evidence`. Tirar o campo é do passo 5.
- **O `/api/project/export` fica** (RD-85): a página o usa (botão "Exportar"); a classificação ES10 errava.
- **As três peças do ciclo da lacuna:** `lacuna_names` e `resolve` já estavam no `librarian-evidence`; o que saiu do `ladder` foi `outcome` e `lacuna_room`, para `crates/librarian-studio/src/lacuna.rs` (RD-42).
- **As 83 verificações** saem com as duas baterias; as 12 que testavam o que fica vão para a spec-08 (RD-83).
- **A `tela-estado`** não ganhou a nova tentativa por CDN (RD-87); o `ABORTA` dela (Parte B, aposentada) não mudou.
