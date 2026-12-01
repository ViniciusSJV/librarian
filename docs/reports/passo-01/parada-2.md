# Passo 1, Parada 2: a remoção

**Data:** 01/12/2026. **Base:** `main` em `83a75fc` (o "commit anterior" de toda peça apagada abaixo). Nada commitado.
**Decisões aplicadas:** as da Parada 1, seção 9 ([parada-1.md](parada-1.md)): 1 (RD-81) a 9 (RD-89), e a decisão 80 (RD-80, a cidade).
**Marcas:** [verificado] = rodei ou li nesta parada; [leitura] = conclusão minha.

---

## 1. O que saiu, o que mudou e o que ficou sem uso

### 1.1 Rotas (`crates/librarian-studio/src/main.rs`)

Saíram do `match` (`main.rs:112-221` hoje): `/api/send`, `/api/ladder`, `/api/commands`, `/api/commands/approve`, `/api/commands/run`, `/api/executions`, `/api/instrument/run`, `/api/hotspots`, `/api/measure-detail`, `/api/performance-question`, `/api/path-questions` e `/api/modelfiles`. Junto, saíram `send`, `send_value`, o laço da Escada (`ladder`, com `LADDER_NOTHING`) e `choice` [verificado: `grep -n "api/" main.rs` lista só as rotas que ficam].

Mudaram:
- **`/api/status`** (`main.rs:114`) responde só `{ "studio", "data" }` (sem `llm`, `models` e `skills`).
- **`/api/lexicon/suggest`** (`main.rs:201-209`): só monta o pedido (o caminho `manual`, LS1). Um `profile` diferente de `manual` é recusado com frase fixa, e nada é enviado.
- **O `Store` não recebe mais `modelfiles`** (`main.rs:66`). O studio abre sem `modelfiles/` nem `skills/` (seção 3).

Ficam, como decidido: `/api/project/export` (RD-85) e as rotas de agente `continue`, `review`, `facts`, `turns`, `inventory` (RD-84).

### 1.2 Apagados (commit anterior `83a75fc`)

| Peça | Arquivos | Por quê |
|---|---|---|
| Transporte ao LLM (DS3; RD-5, RD-11) | `llm-engine/src/transport.rs`, `ollama/client.rs`, `ollama/mod.rs`, `cli/mod.rs`, `cli/prepare_ollama.rs`, `cli/send_ollama.rs`, `bin/prepare_ollama.rs`, `bin/send_ollama.rs`, `models.rs`; `studio/src/llm.rs`; o `reqwest` dos dois `Cargo.toml` (o do studio estava declarado e sem uso) | sai |
| SYSTEM, catálogo e skills (DS2, DS3) | `modelfiles/` (`catalog.json`, `README.md`, 9 `system/*.txt`), `skills/ponytail/` | sai |
| Biblioteca e skills no `Store` | `library()`, `skills_dir()`, `skills()`, `skill()`, `split_front_matter` (`store.rs`) | sem chamador depois do envio |
| A prosa (DS1) | `AnswerFormat` e `Settings.answer_format` (`store.rs`); o ramo de prosa do `verify_for_send` vira recusa fixa (`store.rs`, "Pergunta em prosa: …"). O registro antigo `question.json` com `"answer_format": "prose"` continua legível; o perfil exportado escreve `"format": "claims"`; o importado não lê mais o formato | sai |
| Portão 3 e o fato de mudança (RD-43) | `change_fact` e o `diff_files` que só ele usava (`facts.rs`). A aprovação de uma HYPOTHESIS é recusada antes das portas 1 e 2, com frase fixa (`facts.rs:46-51`); nada é gravado | sai; deixar o `change_fact` sem o Portão 3 seria aprovar mudança sem conferência |
| As 2 baterias (RD-44, RD-83) | `tests/tela/tela-simplificacao.js`, `tests/tela/tela-passo6.js`; as linhas delas no `telas.js`; a cópia de `modelfiles/` e `skills/` no `telas.js:64` | saem; registradas no `APOSENTADAS.md` |
| A cópia de `modelfiles/` nas 9 baterias (RD-89) | uma linha em cada: `tela-21.js:111`, `tela-22.js:122`, `tela-23.js:120`, `tela-23b.js:122`, `tela-24a.js:113`, `tela-24c.js:130`, `tela-24d0.js:128`, `tela-24d.js:95`, `tela-g3.js:58` | a pasta saiu |

### 1.3 Movido: o ciclo da lacuna (RD-42)

`crates/librarian-studio/src/lacuna.rs` (novo): `outcome` e `lacuna_room`, vindos do `ladder.rs` sem mudança, e a reexportação de `lacuna_names` e `resolve` (que já moravam em `librarian-evidence/src/lacuna.rs`). O `Keeper` usa `crate::lacuna::outcome` (`store.rs:78`). O valor gravado `"ladder::resolve"` (`librarian-ingest/src/evidence.rs:848`) **não mudou** (muda no passo 2).

### 1.4 A medição no pacote e na sugestão (RD-88)

- **Uma pergunta nova e uma sugestão nova não leem a medição:** `Store::measure_for_new` (`store.rs`, no fim do código de produção) devolve `Ok(None)`. O pacote grava `measure.at_question` com `read_status: "none"`, e a sugestão grava `SuggestionMeasure::NoMeasure`. O formato não mudou.
- **O `latest_measure` saiu da resposta do `/api/evidence`.**
- **Os registros antigos continuam lidos como foram gravados:** o H4 refaz a sugestão com a medida pelo `Keeper::hot` (`store.rs:69-71`), que usa `hotspots_of` → `instrument::hotspots`. Por isso essas funções **não aparecem como "sem uso"**.

### 1.5 Compilado e sem uso (decisão 1, condição 1)

Lista do compilador (`cargo build -p librarian-studio`, aviso `dead_code`/`unused`) [verificado]. O build não trata aviso como erro (Parada 1, seção 9), então nada foi marcado no código.

- **`execution.rs` (a Régua e o Medir tudo):** `APPROVALS` `:26`, `MEASURE` `:27`, `MAX_REPEAT` `:28`, `MAX_TIMEOUT_S` `:29`, `TAIL` `:38`, `LIMITS` `:39`, `RUNNING` `:42`, `Command` `:46` (e `check` `:67`, `sha256` `:86`), `default_timeout` `:59`, `default_repeat` `:62`, `instrument_of` `:92`, `measurement_of` `:102`, `Measure` `:115`, `Better` `:123`, `measures_of` `:128`, `declared` `:140`; métodos do `Store`: `commands` `:155`, `measure_all` `:174`, `manual_counts` `:209`, `approve_command` `:229`, `approvals` `:242`, `execute` `:253`, `execute_instrumented` `:313`, `latest_measure` `:354`, `latest_measure_read` `:359`, `measure_detail` `:365`, `hotspots` `:377`, `executions` `:400`, `executions_read` `:406`, `diff` `:421`, `copy` `:437`; `ChangeRef` `:519` (e `folder` `:526`), `diff_files` `:532`, `is_measure` `:537`, `chronology` `:547`, `latest_of` `:555`, `baseline_of` `:567`, `compare` `:575`, `copies` `:602`, `lf` `:609`, `Copy` `:619`, `once` `:631`, `measures` `:678`, `origin` `:701`, `series_key` `:708`, `tail` `:716`, `summary` `:722`, `machine` `:759`. **Fica em uso:** `hotspots_of` `:383` (H4 e sugestão).
- **`instrument.rs` (Medir tudo):** `Instrument` `:17` (e `check` `:29`), `Plan` `:39`, `can_place` `:63`, `plan` `:108`. **Ficam em uso:** `hotspots` `:260`, `calls_by_symbol` `:247` e `coverage` `:388` (pelo `hotspots_of`).
- **`ladder.rs` (o portão de mudanças):** `FileChange` `:18`, `file_changes` `:24`, `goes_with_function` `:57`, `counters_gone` `:64`, `measurement_issues` `:97`, `review` `:118`, `project_numbers` `:131`, `moved` `:147`, `worse` `:153`, `verdict` `:168`, `gain` `:226`, `step` `:241`.
- **`questions.rs` (a pergunta de desempenho):** `INTENTS` `:12`, `LISTED` `:14`, `READING` `:16`, `OPTIMIZE` `:18`, `WHERE` `:19`, `IMPROVE` `:20`, `HEAVY` `:21`, `expand` `:25`, `resolve` `:113`, `resolve_each` `:123`, `unresolved` `:187`, **`route` `:218`**, `int` `:238`, `calls` `:254`, `counted` `:260`, `time` `:275`, `coverage_note` `:280`, `rankings` `:289`, `without_calls` `:308`, `performance_question` `:334`.
  - **Correção da Parada 1:** ali eu disse que o `questions::route` (o roteamento D8) "fica". Ele só era chamado pela pergunta de desempenho (`questions.rs:342`), então vai com ela para o agente. Os 3 testes Rust dele continuam (`questions.rs:428-516`).
- **`store.rs`:** `MAX_PATH_QUESTIONS` `:177` e `ask_path` `:465` (a rota `/api/path-questions` saiu, ES10; o código ficou pela RD-23, e os testes de pacote ainda o chamam direto); `Verified::criteria_sha256` `:231`/`:246` (só o envio lia).
- **`lacuna.rs`:** `lacuna_room` `:11` e a reexportação `lacuna_names`/`resolve` `:7`: o ciclo da lacuna (RD-42) fica, e hoje só os testes e as rodadas gravadas o usam.

**Custo aceito (RD-81):** o passo 2 traduz esse código (RD-61).

### 1.6 O `grep` do critério de pronto

O resultado e o que cada resto é estão na seção 6.

---

## 2. A página (`crates/librarian-studio/web/index.html`)

**Total:** 71 linhas novas e 880 apagadas [verificado: `git diff --stat`]. A página não chama nenhuma rota que saiu: as 22 que ela chama são todas das que ficam [verificado: `grep -o "/api/..."`]. Os três `<script>` passam no `node --check`.

### 2.1 A cidade (RD-86), dentro do limite

Medido aplicando só os cortes da cidade sobre a página do `HEAD`, numa cópia: **365 linhas apagadas, 17 novas**; e depois **3 novas e 1 trocada** (a declaração de `userMoved`, que era da cena, e o modo `#debug`, que citava `camera`/`controls`).

- **Apagado:** o import map do three.js (`index.html:403-407` no `HEAD`); os imports (`:2523-2524`); a cena (`:2540-2569`: renderer sobre `#scene`, câmera, `OrbitControls`, luzes, `cityGroup`, `raycaster`, `readPalette`); os objetos `dummy`/`tmp`; o voo da câmera; a seleção por clique na cena (`pick`, `hover` e os ouvintes do canvas); o `ResizeObserver`; a seção inteira da cidade (`:6946-7175`: distritos, prédios, arcos, calor, rótulos); os rótulos projetados e o laço de desenho (`placeLabel`, `placeLabels`, `setAnimationLoop`); o `<canvas id="scene">`.
- **Novo:** o painel. `buildCity` escreve na linha de estado do centro a frase `center.empty` ("Abra um ponto no Explorar (Estrutura, Inventário ou uma pergunta) para ver o caminho dele aqui."), ou `status.open` sem grafo. As funções que o resto da página chama ficaram com o mesmo nome e sem 3D: `clearCity`, `buildCity`, `cityStatus`, `placeOf` (devolve `null`), `paintCity`, `fitCity`, `flyTo` e `resize` (vazias). Os rótulos `center.city` e `col.city` passaram de "Cidade" para "Início".
- **Fora da seção da cidade, o que mudou:** só código da cidade que estava dentro de outras funções. Em `activate`, as 5 linhas que enquadravam a câmera (`THREE.Box3`, `flyTo`). No botão de tema, a chamada a `readPalette` (a paleta da cena). A navegação não mudou: a vista-base continua com o nome interno `'city'`, e o Builder, a revisão e o fluxograma voltam para ela como antes.
- **O `/api/graph` continua sendo carregado** (`loadRun`), porque cerca de 35 funções usam o grafo (RD-80: tirá-lo da página é do passo 8).

### 2.2 As outras peças: portas fechadas, carregadores vazios

Para não reescrever mais de 30 funções entrelaçadas (o resumo, a conversa, a revisão, o lote de fatos, o caminho), apliquei à página a mesma regra da decisão 1. **Saíram as portas de entrada**, e **os carregadores devolvem o estado vazio, que agora é o verdadeiro**. **Escolha minha, a validar.**

- **Saíram:** as áreas **Régua** e **Modelos** do menu (`AREAS`), com os painéis; a vista **Onde pesa** do Explorar (`EXPLORE_VIEWS`), com o botão Medir tudo; o diálogo da biblioteca (`openModelfiles`, `showModelfile`, `setModelfiles`); a oferta da **Escada** na vista Pacote (`climbs = false`; `askLadder`, `reviewLadder` e `renderLadder` apagados); o "rodar com a mudança" nas edições (`runWithChange`); a pergunta de desempenho (`askPerf`, `perfCard`, `perfAction`, `runMeasure`, `renderHot`, `hotTarget`, `measureHow`, `measureHunk`, `measureLines`); o seletor de formato (prosa/claims) das configurações; os itens "medida", "comandos" e "contagens manuais" do resumo do projeto; o aviso de run com alterações (a razão dele era a Régua).
- **O compositor** oferece só "Nenhum" (copiar a pergunta e colar a resposta): `profiles()` devolve só `manual`; o `sendTurn` mostra a pergunta para copiar e não envia.
- **Os carregadores:** `loadCommands` (Régua) põe comandos, execuções e contagens vazios sem chamar rota; `loadHot` põe "sem medida"; `paintMeasure` só redesenha o resumo; o inventário não lê mais `/api/executions` (a "Medida por origem" sai, RD-84).
- **Ficou na página sem chamador** (pendência do passo 8, quando o front é refeito): `measuredOrigins`, `measureBlocked`, `manualNote`, `callsText`, `askHotFacts` (e o lote `prepareLot`/`askFacts`, sem botão), `confirmContext`/`numCtx`/`estimateTokens`, `approvedGate`, `measuredPicks` (o filtro "só o que teve contagem" do caminho nunca liga, porque não há medida), `executionLine`/`executionView`/`turnExecutions` (com lista vazia) e as chaves de tradução desses textos.

---

## 3. Conferências das decisões 7 e 9 [verificado]

Sonda no scratchpad (`sonda.js`): o `librarian_studio` do `target/release` sobre uma raiz com **só** `crates/librarian-studio/web/index.html` (sem `modelfiles/` nem `skills/`), e o Chrome sem janela pelo `playwright-core` das baterias.

```
raiz sem modelfiles: true sem skills: true
/api/status: 200 {"data":"…\\raiz-sonda\\.studio","studio":true}
studio: {"cdn":[],"errors":[],"failed":[]}
estatica: {"cdn":[],"errors":[],"failed":[]}
```

- **Decisão 9:** o `Store` não exige mais `modelfiles/`, e o studio abre sem a pasta.
- **Decisão 7:** a abertura faz **0 pedidos a `cdn.jsdelivr.net`**, tanto no studio quanto na página servida estática (como a Parte A da `tela-estado` a abre), sem erro de script e sem pedido falho. **A nova tentativa não entrou na `tela-estado`.** Motivo: o único pedido ao CDN na abertura era o three.js. O ELK só carrega ao abrir a vista Caminho (`loadElk`), que a Parte A não abre. A `tela-estado` também rodou inteira (seção 5).

---

## 4. Testes

`cargo test --workspace --locked`: **saída 0; 524 passam, 0 falham, 1 ignorado** [verificado]. Antes (`CLAUDE.md`, sobre `75952f8`, mesmas fontes de `83a75fc`): 557 passam, 2 ignorados.

**O que deixou de existir (33 que passavam e 1 ignorado):**
- `llm-engine`, 27 testes e 1 ignorado: `transport.rs` (6), `models.rs` (5), `cli/prepare_ollama.rs` (3), `cli/send_ollama.rs` (14, 1 deles ignorado). Testavam o transporte, a biblioteca e a CLI do Ollama, que saíram.
- `studio`, 7 testes: `the_commands_route_tells_unread_records_from_no_counts` (a rota `/api/commands`); `sends_name_a_profile_of_the_library_and_the_task_comes_from_the_question` (a biblioteca); `the_ladder_checks_the_clients_selection_once_before_anything_runs`, `the_ladder_climbs_on_the_reviewed_package_without_making_another`, `the_ladder_refuses_a_package_that_no_longer_checks_before_anything_runs`, `the_ladder_refuses_what_would_ask_on_its_own_before_anything_runs`, `an_answer_of_the_ladder_starts_no_other_call` (o laço da Escada, apagado do `main.rs`). Também saíram os auxiliares `with_a_gate` e `sends_of`, que só eles usavam.

**Entrou:** `since_step_1_a_new_question_and_a_new_suggestion_read_no_measure`: com uma medida no disco, a pergunta e a sugestão novas gravam "sem medida" (RD-88). No `allow_patch_is_fixed_with_the_question_and_checks_proposed_edits` entraram as asserções da recusa do fato de mudança: a frase fixa, nada gravado em `reviews.jsonl`, nenhum fato (RD-43).

**Ajustados, sem perder o que conferem:**
- **Registros antigos feitos pelos testes "como o código anterior gravava".** Dois ganchos só de teste (`#[cfg(test)]`), `PROSE_FOR_TESTS` e `MEASURE_FOR_TESTS` (`store.rs`, junto de `asks_claims` e `measure_for_new`), fazem a pergunta ser gravada em prosa, ou ler a medição, para os testes do Evidence Builder continuarem a conferir esses formatos (laboratório, RD-21). 14 testes de medida chamam `measures_as_before()`; os de prosa usam `set_format(AnswerFormat::Prose)`. **A produção nunca grava prosa nem lê medida.**
- **Prosa:** onde o teste esperava H3 aprovado numa pergunta em prosa, agora espera a recusa "H3: Pergunta em prosa" (H1 e H2 continuam conferidos antes). No `h3_the_current_code_makes_the_same_package_and_query_again`, 3 casos passaram de prosa para claims, porque o H3 de uma pergunta em prosa para antes de refazer o pacote.
- **Rotas que saíram, com a função que ficou:** os testes de desempenho chamam `performance_question` direto (`asked_through_the_api`); os de pacote por caminho chamam `ask_path` direto; o envio virou o `/api/paste` (o `send_paste_review_and_continue…` passa a usar `01-manual`); o `notes_are_refused…` perdeu os casos de `/api/ladder` e `/api/path-questions`; o `recorded_lacuna_rounds…` espera 404 do `/api/ladder`.
- **`llm-engine/tests/claims.rs`:** saíram só as asserções sobre o pedido ao Ollama (`ollama::request`). O `structured_format_is_optional_and_does_not_rewrite_prompt` virou `the_response_schema_follows_the_policy`. O `hash` e o `now_ms` passaram a ser calculados no próprio teste, e o binário `claims` calcula o seu hash com o `sha2`.

---

### 4.1 Os ganchos só de teste: como estão isolados e a prova [verificado]

- **Isolamento: `#[cfg(test)]`** (não é feature do Cargo), em `crates/librarian-studio/src/store.rs`:
  - `MEASURE_FOR_TESTS`: o `thread_local!` em `:1624-1627` (com `#[cfg(test)]` em `:1624`); o único uso de produção é o bloco `#[cfg(test)]` dentro de `measure_for_new` (`:1615-1618`). Fora do teste, `measure_for_new` devolve `Ok(None)`.
  - `PROSE_FOR_TESTS`: o `thread_local!` em `:1640-1643` (`#[cfg(test)]` em `:1640`); o único uso de produção é o bloco `#[cfg(test)]` dentro de `asks_claims` (`:1633-1636`). Fora do teste, `asks_claims` devolve `true`.
  - Os auxiliares que os ligam (`set_format`, `measures_as_before`, `format_now`) estão no `mod tests` (`#[cfg(test)]`, `store.rs:1657`).
- **A prova de compilação:** numa cópia temporária do `store.rs`, acrescentei fora de `cfg(test)` uma função que só usa os dois nomes (`#[cfg(not(test))] fn prova_ganchos() { PROSE_FOR_TESTS.with(|_| ()); MEASURE_FOR_TESTS.with(|_| ()); }`) e compilei o studio como o build normal (`cargo build --release --locked -p librarian-studio --target-dir <scratchpad>`). O compilador recusou: `error[E0425]: cannot find value \`PROSE_FOR_TESTS\` in this scope` e o mesmo para `MEASURE_FOR_TESTS`. **No build normal, os dois nomes não existem.** O `store.rs` foi restaurado e conferido byte a byte (`cmp`; SHA-256 `afa6380e…` antes e depois).
- **O `grep` nos binários:** `target/release/librarian_studio.exe` (o binário que o studio, o portão e as baterias usam) tem **0** ocorrências de `PROSE_FOR_TESTS`, `MEASURE_FOR_TESTS` e `measures_as_before`. O binário de teste (`target/debug/deps/librarian_studio-5ddd5dcd9eeb81c3.exe`) tem 4, 3 e 15: o `grep` acha os nomes quando eles estão lá. Este `grep` só apoia; a prova é a de compilação, porque um binário otimizado não precisa guardar nomes.
- **Eles saem no passo 5, junto do formato antigo** (spec-05, item 9).

## 5. As 10 baterias [verificado]

Uma rodada isolada de cada (`bash docs/reports/baterias/dados/rodadas.sh C:\Users\beatl\librarian-gabaritos\passo-01\baterias 1 …`), na forma do `CLAUDE.md`. O resumo está em `C:\Users\beatl\librarian-gabaritos\passo-01\baterias\resumo.txt`:

| Bateria | Verificações | Passam | Falham | Novas tentativas por CDN | Tempo |
|---|---|---|---|---|---|
| 2.1 | 51 | 51 | 0 | 0 | 25 s |
| 2.2 | 56 | 56 | 0 | 0 | 31 s |
| 2.3 | 84 | 84 | 0 | 0 | 39 s |
| 2.3b | 102 | 102 | 0 | 0 | 53 s |
| 2.4a | 88 | 88 | 0 | 0 | 36 s |
| 2.4c | 193 | 193 | 0 | 0 | 255 s |
| 2.4d-0 | 240 | 240 | 0 | 0 | 269 s |
| 2.4d | 71 | 71 | 0 | 0 | 55 s |
| g3 | 14 | 14 | 0 | 0 | 5 s |
| `tela-estado` (Parte A) | 46 | 46 | 0 | 0 | 7 s |

**Total: 945 verificações, todas passam.** Nenhuma nova tentativa por CDN em nenhuma, o que bate com a abertura sem CDN (seção 3). A `tela-estado` tem a linha `-- parte B pulada` que o `telas.js` exige.

## 6. O portão de precisão [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --saida C:\Users\beatl\librarian-gabaritos\passo-01\portao`

- **APROVADO**, saída 0. Fontes `64ea1311d169bbcedce580d423448c790f3c16a9e57371baa86659a7062b590b` (239 arquivos; eram 250 com `3aeb2fa7…`). O binário foi compilado na hora (identidade `recorded:83a75fc…:true`, árvore com mudanças).
- **Igual à linha de base:** a comparação campo a campo do `resultado.json` com `tools/precisao/linha-de-base.json` só acha `projetos.hc.run_novo`, `projetos.rt.run_novo`, `binario` e `quando`, como no passo 0. **As ligações não mudaram:** amostras, população, Parte C, invariante do `used_by`, fatos e níveis iguais.
- **Segunda rodada, nas fontes do commit:** depois da validação, a correção do comentário do `language_of` (seção 13) mudou `crates/`, e as fontes passaram a `1d715027738d4716060da5a880488661697e6eb574c41163ce818b4a583529b8` (239 arquivos). Rodei de novo o `cargo test --workspace --locked` (524 passam, 0 falham, 1 ignorado) e o portão travado nelas (`--fontes 1d715027…`, saída em `C:Userseatllibrarian-gabaritospasso-01portao-final`): **APROVADO**, saída 0, de novo só com `run_novo`, `binario` e `quando` diferentes. As baterias não rodaram de novo: o código mudou só num comentário do `store.rs`, e a página não mudou.
- `--gravar-base` não foi usado; proponho não regravar.
- As editions antigas passam no `verify-graph`.

### O `grep` do critério de pronto

`grep -rn -E "instrument|hotspots|ladder|execute_instrumented|skills|answer_format|Prose|language_of|transport::" crates/` ainda acha linhas em 29 arquivos [verificado]. Cada grupo é o que o passo decidiu deixar:

- **O que vai para um agente, compilado e sem rota (RD-81):** `execution.rs`, `instrument.rs`, `ladder.rs`, `questions.rs`, os `mod instrument;`/`mod ladder;` (`main.rs:10-11`) e os testes deles no `store.rs`.
- **A leitura da medição dos registros antigos (RD-88):** `hotspots_of` no `Keeper` (`store.rs:70`) e na sugestão (`store.rs:596`).
- **O `answer_format` e o `language_of` (RD-82):** o campo gravado em cada `question.json` e lido nos registros (`store.rs:145`, `:424-431`, `:918`, `:1023`, `:1077`; `librarian-evidence/tests/independence.rs:126`); o `language_of` (`store.rs:1164`, `:1648`), que escolhe a língua das instruções do claims e do pedido manual do léxico.
- **`Prose` no formato do pacote (RD-88, passo 5):** `Representation::Prose` e `Form::Prose` (`librarian-ingest/src/evidence.rs:194`, `:990`, `:1098-1106`, `:1424`, `:2003`, `:2190-2225`; `librarian-evidence/src/package.rs:189`, `:235`), que ainda leem os pacotes gravados em prosa.
- **`ladder` como nome gravado:** o valor `ladder::resolve` (`evidence.rs:848`; muda no passo 2) e a origem `ladder` das perguntas gravadas (`store.rs:567`, `:1673`; `evidence.rs:168`).
- **Comentários:** `lacuna.rs:3-5`, `main.rs:255`, `:262`, `store.rs:498`, `:547`; `evidence.rs:7` ("SYSTEM, skills…": o que o pacote não é); `graph_engine/metrics.rs:36` ("instrumentadas", outro sentido).
- **O perfil exportado:** `store.rs:1228` mantém as chaves `instrument` e `measures` do `librarian.json` do projeto ao exportar, sem lê-las (RD-85).
- **As baterias aposentadas** de `crates/librarian-studio/tests/tela/` (`tela-projeto.js`, `tela-builder.js`, `tela-4b.js` e outras 11), que não rodam. Na `tela-estado`, as 3 linhas são da Parte B, aposentada.
- **A página** (`index.html`, 71 linhas): as chaves de tradução dos textos que saíram, os comentários e o código sem chamador da seção 2.2 (pendência do passo 8).

**O que o `grep` não pega:** nomes montados em tempo de execução e o uso pelo `serde` (um campo lido porque está no JSON). E ele acha a palavra também onde ela tem outro sentido, como em "instrumentadas".

## 7. A `.studio` original [verificado]

Inalterada: `healthchecks-25597e41`, 932 arquivos, `61cd25c10688…`; `renderer-9b78f3a9`, 42 arquivos, `612cdbf65e15…`. São os mesmos hashes do início desta sessão e da linha de base, pelo `hashProject` antes da remoção e depois do portão, e pelo próprio portão. Os testes, as baterias e o portão trabalharam sobre cópias.

## 8. O que deixou de ser verificado

- **As 83 verificações das duas baterias** (Parada 1, seção 3). **As 15 que testavam o que fica** (decisão 3, RD-83; entram na spec-08 no fechamento):
  - da `tela-simplificacao`: 14 "the composer button prepares", 15 "the Package view opens", 16 "the Package view shows H1 to H4", 17 "the Package view shows the package and its provenance", 21 "the question has \"Ver pacote\"", 26 "the inspection joins the draft", 27 "the Selection view is named Seleção", 28 "the tab says Seleção", 29 "the composer prepares the selection", 30 "the Package view opens for the selection", 44 "EN: the Package view title", 45 "EN: the Selection title";
  - da `tela-passo6`: 21 "D8: a mesma rota antes e depois da medição", 22 "D8: nome de função Python e Rust reconhecidos", 23 "D8: o que não é função segue sem intenção, antes e depois". **Correção:** na Parada 1 eu disse que o D8 ficava; ele vai com a pergunta de desempenho (seção 1.5). Então essas 3 não testam mais "o que fica" no Librarian. Proponho tirá-las da lista da spec-08 (ficam 12).
- **Os 34 testes Rust** da seção 4.
- **O H3 de perguntas em prosa** (agora sempre recusado) e **o `latest_measure` do `/api/evidence`**.

## 9. Riscos e achados desta parada

- **Os testes de medida e prosa dependem de ganchos só de teste** (seção 4). Eles não existem no binário de produção (`#[cfg(test)]`), mas são uma porta para o comportamento anterior dentro da suíte. O passo 5, ao tirar o campo da medição e a prosa do formato, apaga os dois.
- **O `README.md` da raiz** ainda cita `modelfiles/` (`README.md:127`, `:196`). É histórico pela regra do `CLAUDE.md`, não está na spec e não mexi.
- **As duas baterias foram apagadas, e não só aposentadas** (a regra antiga do `APOSENTADAS.md` era manter o arquivo). Segui a spec ("saem", RD-44) e registrei no `APOSENTADAS.md` o commit onde estão.
- **A recusa nova do fato de mudança e a do pedido de léxico com perfil são frases em português**, como as vizinhas. O catálogo único em inglês com identificador (RD-54, RD-60) nasce no passo 2, que as traduz.

## 10. Os READMEs e a capa (RD-90)

O `README.md`, o `README.pt-BR.md` e a capa `docs/img/librarian-cover-pt-BR.jpg` chegaram sem commit. Conferi e corrigi:

- **O papel do `librarian-evidence`:** a linha "O registro das evidências de cada pergunta" era palpite. O papel, pelo `crates/librarian-evidence/src/lib.rs:1-7`, é o **Evidence Builder**: monta, confere e refaz o pacote de evidências de cada pergunta e a sugestão do envelope, só com os dados que recebe; não lê arquivo, não chama o Git nem um modelo. O link apontava para `crates/` e passou para `crates/librarian-evidence/README.md` (nos dois).
- **Os links** [verificado: cada caminho existe]: `LICENSE`, `docs/historico/`, `docs/plano/contrato/delivery-v0.schema.json`, `docs/plano/contrato/exemplos/`, os READMEs de `librarian-ingest`, `librarian-llm-engine`, `librarian-studio` e `librarian-evidence`, `crates/librarian-graph-engine/WORKFLOW-V0.1.md`, `docs/plano/`, `docs/reports/`, `docs/plano/visao-e-metodo.md`, `00-estado.md`, `PLANO.md`, `decisoes.md`, `docs/reports/PILOTO-1-HEALTHCHECKS.md`, `STUDIO.cmd` e a capa. A âncora `#restructuring-status` do inglês corresponde ao título "## Restructuring status"; a do português, `#estado-da-reestruturação`, a "## Estado da reestruturação" (o GitHub mantém o acento). O `librarian-core` não tem README e aparece sem link nos dois.
- **O passo 1, comparado com o que esta parada fez:**
  - A tabela "Estado da reestruturação" (RD-90): passo 1 **feito**, com "Régua" e "skills" na lista do que saiu.
  - O ELK: os dois diziam que a primeira abertura da página baixa o ELK. Não é assim: ele só carrega ao abrir a vista Caminho. Agora dizem "ao abrir a vista Caminho pela primeira vez… o resto da página não baixa nada".
  - O `librarian-llm-engine`: "o envio ao modelo sai na reestruturação" virou "saiu no passo 1".
  - O `librarian-studio`: "o balcão onde a pessoa busca, navega e dá o visto" virou "navega pelo grafo, segue as chamadas e prepara as perguntas (o visto chega no passo 6)". O visto não existe ainda (passo 6), e a busca de nó é do passo 8.
  - A cidade 3D e o three.js: os dois os põem entre o que sai no passo 1, o que bate.
- **Só no inglês, a forma:** faltava linha em branco antes do `---` (ele aparecia como texto dentro do bloco HTML) e depois de duas listas ("gap" e "Requests"), o que fazia o parágrafo seguinte virar parte do último item.
- **A capa** bate com a RD-90: o terceiro quadro é "Agentes / Interpretam fora do núcleo", o terceiro item do painel é "Selos e lacunas", e o logo ficou.
- **Achado, sem mudança (RD-91):** os READMEs dos crates `librarian-studio` e `librarian-llm-engine`, para onde os READMEs da raiz apontam, ainda descrevem o que saiu (`/api/send`, `/api/status` com Ollama, `/api/modelfiles`, `catalog.json`, os binários `prepare_ollama` e `send_ollama`). Pela RD-91, a documentação nova fica para depois do passo 8. Se isso confundir, a limpeza pode ser antecipada.

## 11. O que mudou em cada crate (RD-91)

- **`librarian-llm-engine`:** fica só o `claims` (o contrato de afirmações e a conferência mecânica) e o binário `claims`. Saíram o transporte, o Ollama, a CLI, a biblioteca de modelos e o `reqwest`.
- **`librarian-studio`:** sem envio, sem biblioteca, sem prosa nova, sem 12 rotas, sem Portão 3; o ciclo da lacuna está em `lacuna.rs`; Medir, Régua, Escada e pergunta de desempenho estão compilados e sem rota; a página sem cidade 3D, sem three.js e sem as áreas Régua e Modelos; 2 baterias a menos.
- **`librarian-ingest`, `librarian-evidence`, `librarian-graph-engine`, `librarian-core`:** nada mudou (as ligações iguais, pelo portão).

## 12. Os documentos do fechamento

- `docs/plano/decisoes.md`: as RD-80 a RD-91, e o título com a faixa nova.
- `docs/plano/spec-01-remocao.md`: o estado, as duas peças novas na tabela (a cidade e a cópia de `modelfiles/` nas 9 baterias), o critério de pronto (a `tela-estado` sem a nova tentativa; a página sem three.js) e a seção "Fechamento".
- `docs/plano/spec-02-ingles-e-catalogo.md`: o texto de instruções e o `language` fora da tradução (RD-82).
- `docs/plano/spec-05-lacunas-e-selos.md`: os itens 8 (instruções, `language`, as 8 fixtures, os testes, o H1 a H3 das 14 perguntas) e 9 (o campo da medição sai do formato, e com ele os ganchos de teste e a prosa lida).
- `docs/plano/spec-08-front-simples.md`: o item 8 (o three.js já saiu; falta o ELK) e o item 5 do critério (as 12 verificações, RD-83).
- `docs/plano/PLANO.md`: a faixa de RD, a linha do passo 1 e a RD-91 em "Depois do passo 8".
- `docs/plano/00-estado.md`: o passo 1 fechado; o próximo é o passo 2.
- `CLAUDE.md`: a faixa de RD, a regra "até lá" (RD-91), a tabela de comandos (fontes, portão, testes, baterias) e o congelado.
- `crates/librarian-studio/tests/tela/APOSENTADAS.md` e `README.md`: as duas baterias que saíram.

## 13. O que validar

- **Validado pelo usuário em 01/12/2026, com quatro ajustes feitos antes do commit:** (1) os ganchos de teste, com a prova (seção 4.1) e a saída deles no passo 5 escrita na spec-05; (2) o código da página sem chamador listado na spec-08, item 9, como pendência do passo 8; (3) uma linha de "desatualizado" no topo dos READMEs do `librarian-llm-engine` e do `librarian-studio`; (4) a spec-04b com o estado "documentação 2, validada pelo usuário em 01/12/2026". Junto, corrigi um defeito meu: ao inserir os ganchos, o comentário de documentação do `language_of` tinha ficado em cima do `impl Store` novo (`store.rs:1645-1647`); voltou para o lugar, sem mudar código.
- **O código:** a seção 1 (rotas, apagados, movido, medição, sem uso), com atenção à 1.4 (`measure_for_new`) e ao `facts.rs:46-51` (a recusa do fato de mudança).
- **A página:** a seção 2. A 2.1 é o limite da RD-86. **A 2.2 é escolha minha:** portas fechadas e carregadores vazios, em vez de apagar todo o código de leitura.
- **Os testes:** a seção 4, em especial os dois ganchos só de teste (`PROSE_FOR_TESTS`, `MEASURE_FOR_TESTS`).
- **A correção do D8** (seções 1.5 e 8): ficam 12 verificações para a spec-08, e não 15.
- **Os READMEs** (seção 10) e **os documentos do fechamento** (seção 12), com as RD-80 a RD-91 no `decisoes.md`.
- **O commit único** (o passo 1, os READMEs e a capa), só depois do seu "validado".
