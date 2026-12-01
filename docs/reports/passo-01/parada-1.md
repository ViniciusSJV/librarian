# Passo 1, Parada 1: o mapa da remoção

**Data:** 01/12/2026. **Base:** `main` em `83a75fc`, árvore limpa. Fontes do portão `3aeb2fa77adc9ec44716bc113822faa14395b71cb7f7217deb46b4e2b87c4726` (250 arquivos) [verificado: `sourceHash()` de `tools/precisao/lib.js`, rodado nesta parada; é o mesmo hash do passo 0].
**Nada mudou:** só leitura. Nenhum arquivo de `crates/`, das fixtures, da `.studio` ou das baterias foi alterado; nenhum comando de build, teste, portão ou bateria foi rodado; nenhum LLM foi chamado.

**Marcas:** [verificado] = li no código ou rodei um comando de leitura (`grep`, `sed`, `node -e`) nesta parada. [leitura] = conclusão minha a partir do que li, a confirmar.

**O que o `grep` não pega (vale para todo "quem usa" e todo "sem uso" abaixo):** chamada por nome montado em tempo de execução (rota concatenada, `match` por string, macro); uso por reflexão do `serde` (um campo lido só porque está no JSON); uso fora do repositório (scripts de outras pastas, a `.studio`, os projetos analisados); e, na página, chamada a `api(...)` com o caminho guardado numa variável. Para a página procurei também os padrões `'/api/' +` e `` `/api/${`` e não achei nenhum (`index.html`) [verificado].

---

## 1. A tabela das peças (spec-01, "O que muda"), conferida de novo

Coluna "Linhas": as que a spec cita e as que achei hoje. Coluna "Quem usa": só código de produção (fora dos `#[cfg(test)]`), salvo quando digo "testes". O `store.rs` tem o código até a linha 1762 e o módulo de testes de 1763 a 7939 (157 testes) [verificado].

| # | Peça | Linhas hoje | Quem usa (produção) | Destino da spec | Proposta |
|---|---|---|---|---|---|
| 1 | **Medir tudo**: `instrument.rs` (`plan` `:108`, `hotspots` `:260`, `coverage` `:388`), `execute_instrumented` | `execution.rs:313-352` ✔; rotas `main.rs:235-238`, `:239-245`, `:246` ✔ | `execute_instrumented` só pela rota. **`instrument::hotspots` também pelo `hotspots_of` (`execution.rs:383-398`), que o `Keeper::hot` (`store.rs:69-71`) e a sugestão do envelope (`store.rs:599`, `:609`) usam: rotas que ficam** (`/api/evidence` H4, `/api/envelope/suggest`) [verificado] | vai para um agente (ES3) | ver decisão (a) e risco R1 |
| 2 | **Pergunta de desempenho** | `questions.rs:334` ✔; rota `main.rs:247-250` ✔ | só a rota; o `questions.rs:5` importa `instrument::KINDS` [verificado] | vai para um agente (ES3) | ver (a) |
| 3 | **Leituras da medição** no envelope e na página | envelope (é `crates/librarian-ingest/src/envelope.rs`): `called_measured` `:262`, papel `cost` `:421`, `did_not_run` `:452-458`, nota `:522` (a spec dizia `:254-262`, `:458`, `:522`: deslocou pouco); página: `measuredPicks` `index.html:7551`, uso `:7597`, filtro "só o que teve contagem" `:7680-7683`, rótulos `:1155-1156`, `:1201`, `:1254-1256`; na Escada `main.rs:463` ✔ | a regra do envelope é da `librarian-ingest`, chamada pela sugestão (`librarian-evidence/src/suggestion.rs:73-76`), que grava a medida no registro da sugestão (`SuggestionMeasure`, `librarian-ingest/src/evidence.rs:2352`) [verificado] | sobra (ES2, ES4; RD-41) | ver risco R1 |
| 4 | **Homônimo "resolvido pela medição"** | `envelope.rs:262` (`called_measured`); página `index.html:7551-7570` (`measuredPicks`) | idem 3 | sai (RD-41) | sai junto do item 3 |
| 5 | **`measure_at_question`** e a linha da H4 | `store.rs:990-997` ✔, `store.rs:679-683` ✔ | o campo é **obrigatório** no pacote: `EvidencePackage.measure` (`evidence.rs:896`), struct com `deny_unknown_fields` (`evidence.rs:883`); o H3 refaz e compara (`librarian-evidence/src/check.rs:226`, `:247`) [verificado] | sai (ES5; RD-46) | ver risco R1 |
| 6 | **A Escada**: o laço e a rota | laço `main.rs:359-473` ✔, rota `main.rs:190` ✔, `ladder.rs` | só a rota; o laço chama `send_value`, `execute`, `hotspots` (`main.rs:405-466`) [verificado] | vai para um agente (ES6) | ver (a) |
| 7 | **Política de subir de modelo** | a ação `ladder` está em `modelfiles/catalog.json:121`; `models.rs:316-327` é **um teste** que a confere, não a política [verificado] | o laço (`main.rs:385`) | sobra (ES7) | sai com `modelfiles/` (item 15) |
| 8 | **Portão de mudanças** (`review`, `verdict`, `gain`, `worse`, `counters_gone`, `measurement_issues`) | `ladder.rs:122`, `:172`, `:230`, `:157`, `:68`, `:101` ✔ | `ladder::review` é chamado **dentro da Régua** (`execution.rs:300`); `verdict`, `gain`, `worse` só pelo laço [verificado] | vai para um agente (ES6) | ver (a) |
| 9 | **A Régua** (`execute`, aprovação por hash, cópia) e 4 rotas | `execution.rs:253` ✔; rotas `main.rs:214-234` ✔ | as rotas; o laço da Escada; o **Portão 3** (`facts.rs:141`) lê `executions()`; o `Keeper::execution` (`store.rs:65-67`) lê `executions/<id>/execution.json` para o H4 [verificado] | vai para um agente (ES6) | ver (a) |
| 10 | **Portão 3** do fato de mudança | `facts.rs:141-146` ✔ (o `Err` em `:145`) | `review` → `change_fact` quando o claim é HYPOTHESIS (`facts.rs:48-49`) [verificado] | sai (ES8; RD-43) | sai; a aprovação de fato de mudança passa a recusar com frase fixa (RD-43) |
| 11 | **`ladder::outcome`, `lacuna_names`, `resolve`** | `outcome` em `ladder.rs:247`; **`lacuna_names` e `resolve` já não moram no `ladder`**: estão em `crates/librarian-evidence/src/lacuna.rs:9` e `:41`, e o `ladder.rs:13` só os reexporta. `lacuna_room` (`ladder.rs:17`) também é do ciclo da lacuna (`store.rs:6620`, `:6657`, testes) [verificado] | `outcome`: `Keeper::lacunas` (`store.rs:75-79`); o valor gravado `"ladder::resolve"` em `evidence.rs:848` | ficam, fora do `ladder` (EF6; RD-42) | mover `outcome` e `lacuna_room` para um módulo do ciclo da lacuna; os testes passam a importar `lacuna_names`/`resolve` de `librarian_evidence::lacuna`; o valor gravado não muda |
| 12 | **Transporte ao LLM** | `llm-engine`: `transport.rs`, `ollama/`, `cli/`, `bin/prepare_ollama.rs`, `bin/send_ollama.rs`, `models.rs`; studio: `llm.rs`, `/api/send` `main.rs:189` ✔, `/api/modelfiles` `:274` ✔, parte LLM de `/api/status` `:114-120` ✔, `task_for_question` `:340` ✔ | o `llm-engine` é usado pelo studio em `llm.rs`, `main.rs:20`, `store.rs` (`models::Library`, `Language`) e, para o **claims**, em `claims.rs`, `facts.rs`, `store.rs` (fica) [verificado]. O `reqwest` só serve ao transporte (`llm-engine/Cargo.toml`) [leitura] | sai (DS3) | sai; o `llm-engine` fica só com `claims` (o portão de claims) |
| 13 | **Léxico pelo LLM** | `main.rs:255-263` ✔; `store.rs:1190` ✔ → `llm.rs:51-53` ✔ | — | sai o envio; fica o `manual` (LS1) | idem; o caminho `manual` usa `language_of` (`store.rs:1178`, `:1182`): ver (b) |
| 14 | **Prosa** | `store.rs:202-204` ✔, `:226-232` ✔, `:1091-1099` ✔, `main.rs:344-347` ✔; também `store.rs:145`, `:437-444`, `:923-947`, `:1038`, `:1245`, `:1490`, `:1525` | as 14 perguntas da `.studio` são todas `claims` [verificado: `grep` em `question.json`] | sai (DS1) | sai |
| 15 | **Skills, SYSTEM, catálogo** | `skills/ponytail/`; `"skills": []` em `catalog.json:58`, `:71`, `:85`, `:102` ✔; `llm.rs:69-70`, `transport.rs:86-95`, `store.rs:1310-1333`; `modelfiles/` (9 `system/*.txt`, `catalog.json`); `main.rs:66` ✔. Na página, o painel "biblioteca" `index.html:464`, `:527` | **as 9 baterias de `docs/reports/` copiam `modelfiles/`** (`tela-21.js:111` e equivalentes): ver risco R4 | sai (DS2, DS3) | sai |
| 16 | **Campo `language`** | `store.rs:1682-1688` ✔; `Settings.language` `store.rs:205-207` | **não é só do transporte:** decide a língua das instruções do claims (`store.rs:930` → `claims.rs` do studio `:209`, `:217`; `llm-engine/src/claims.rs:230-234`) e do pedido manual do léxico (`store.rs:1178-1182`) [verificado] | sai (DS3) | ver (b) |
| 17 | **Instruções ao modelo** | `llm-engine/src/claims.rs:213-275` ✔, `claims/english.rs`, `edits.rs:9`, `location.rs:27`, `patch.rs:7`, `text.rs:8`; `graph_engine.rs:244-249` ✔ | ver (b) | sai (DS3) | ver (b) |
| 18 | **Rotas sem uso pela página** | `/api/project/export` `main.rs:269-272` ✔, `/api/path-questions` `:147-154` ✔, `/api/modelfiles` `:274` ✔ | **`/api/project/export` é chamada pela página** (`index.html:8103`, `:8106`, botão "Exportar", `exportProfile` `:8100`). O relatório 08 já dizia isso (`08-percurso-envelope.md:206`); a classificação ES10 (`classificacao.md:362`) é que diz "sem uso". `/api/path-questions` e `/api/modelfiles`: 0 chamadas na página [verificado] | sai (ES10) | ver decisão (e) |
| 19 | **Baterias `tela-simplificacao` (47) e `tela-passo6` (36)** | `telas.js:27-28` ✔; `crates/librarian-studio/tests/tela/` | só o `telas.js` | saem (RD-44) | seção 3 |
| 20 | **`tela-estado`: nova tentativa por CDN** | `goto` em `tela-estado.js:43` ✔ (Parte A, dentro de `abre()`, `:40-46`) e `:286` ✔ (Parte B) | — | muda (RD-73) | ver seção 4 e decisão (f) |
| 21 | **Cópia de `skills/` e `modelfiles/` pelo `telas.js`** | `telas.js:64` ✔ | só a `tela-passo6` tem `servidor` (`telas.js:28`) [verificado] | muda | sai junto da `tela-passo6` |
| 22 | **A cidade 3D e o import do three.js** (decisão 80) | ver seção 5 | ver seção 5 | — (decisão 80) | ver seção 5 e decisão (g) |

**Tamanho na página** [verificado: lista de funções do módulo]: envio `sendTurn` `index.html:5129`; Régua `loadCommands` `:7316`, `runWithChange` `:5804`; Medir/Onde pesa `:6137-6420` (`resetHot`, `paintMeasure`, `loadHot`, `runMeasure`, `renderHot`, `measureHow`, `askPerf`, `perfCard`…); Escada `askLadder` `:6897`, `renderLadder` `:6927`; léxico `suggestLexicon` `:8029`; exportar `:8100`. [leitura] Algo como mil linhas das 8.317, mais as chaves de tradução.

---

## 2. A linha de base do portão que o passo tem de repetir

- **Onde:** `tools/precisao/linha-de-base.json`, último commit `6254641` (passo 2.4d) [verificado: `git log`]. O passo 0 não a regravou (RD-70).
- **Com que fontes:** a linha de base não guarda o hash das fontes; a última vez que o portão deu **APROVADO, igual a ela**, foi no passo 0, com `--fontes 3aeb2fa77adc9ec44716bc113822faa14395b71cb7f7217deb46b4e2b87c4726` (`docs/reports/passo-00/parada-2.md:108-115`) [verificado]. O hash de hoje é o mesmo.
- **O que tem de repetir** (contagens do arquivo) [verificado: `node -e` sobre o JSON]:

| | Healthchecks | Ray tracer |
|---|---|---|
| População | 1.956 (`no_candidate` 1.313, `unique` 325, `homonym` 187, `type` 91, `above_candidate_limit` 24, `import` 16) | 515 (`no_candidate` 323, `unique` 94, `type` 53, `homonym` 35, `trait_default` 7, `above_candidate_limit` 3) |
| Amostra | correta 96, sem_candidato 51, candidatos_falsos 15, ambígua 8, link_falso 1 | correta 44, sem_candidato 15, ambígua 10, candidatos_falsos 1 |
| Parte C | sem_candidato 16, correta 4 | correta 3, sem_candidato 6, ambígua 1 |
| Invariante do `used_by` | 4.718 símbolos, 565 com calls, 2.156 links, 2.156 usos conferidos, 0 exceções | 819, 117, 868, 868, 0 |

Mais 26 fatos, 162 níveis e 2 editions.

- **Hash novo:** a remoção muda `crates/` e o `Cargo.lock` (o `reqwest` sai com o transporte) [leitura], então a Parada 2 terá outro `--fontes`, como a spec prevê.
- **O portão não usa nada do que sai** [verificado: `grep` de `api/`, `modelfiles`, `skills` em `portao.js`, `lib.js`, `amostra.js`, `estrato-unique.js`]: só `/api/project`, `/api/generate`, `/api/calls` e `/api/used-by`. Ele espera o studio pela conexão, não pelo `/api/status` (`lib.js:61`: "/api/status also needs the Modelfiles, absent from the copy").

---

## 3. As 83 verificações que deixam de existir

Tiradas da rodada 3 do passo 0 (`C:\Users\beatl\librarian-gabaritos\passo-00\baterias\<nome>\rodada-3\<nome>\saida.txt`): 47 + 36 linhas que passam, 0 falhas [verificado]. O número bate com o `telas.js:27-28`.

### `tela-simplificacao` (47): o compositor, a biblioteca de modelos e a Escada

Por que deixa de existir: tudo o que ela confere é o envio a um modelo, a biblioteca (Modelfiles, perfis, skills, idioma) ou a Escada, e tudo isso sai (DS1 a DS3, ES6).

1. composer offers Nenhum and the two profiles of the library
2. profile labels come from the library
3. no #modelfile on the page
4. no #ladderOn on the page
5. no #skillsRow on the page
6. no #editModelfile on the page
7. no #mfSave on the page
8. no #mfNew on the page
9. settings has the project language (pt, en)
10. the library lists the rendered Modelfiles
11. no gemma4 nor gpt-oss
12. the Modelfile text is read only
13. the library says the defaults of each action
14. the composer button prepares
15. the Package view opens
16. the Package view shows H1 to H4
17. the Package view shows the package and its provenance
18. the chosen block says the task and the language
19. no ladder for a question that only locates
20. nothing was sent
21. the question has "Ver pacote"
22. the conversation sends nothing by itself
23. no evidence section left in the conversation
24. Nenhum sends nothing
25. the send names the profile
26. the inspection joins the draft
27. the Selection view is named Seleção
28. the tab says Seleção
29. the composer prepares the selection
30. the Package view opens for the selection
31. still nothing sent
32. Localizar: no ladder in the Package view
33. Melhorar: the Package view offers the ladder with the library model
34. the ladder waits for an approved gate command
35. the chosen block says the change task
36. and still nothing sent
37. the ladder is enabled with an approved gate command
38. the ladder makes one request
39. the ladder climbs on the reviewed package
40. the ladder asks for no automatic round
41. the ladder sends no question of its own
42. the gate is the approved command
43. no send besides the ladder
44. EN: the Package view title
45. EN: the Selection title
46. no failed request but the expected one
47. no error in the console but that 404

**O que deixa de ser conferido na tela e continua valendo** [leitura]: 14-17, 21, 26-30 e 44-45 (preparar, a vista Pacote com H1 a H4, "Ver pacote", juntar ao rascunho, a vista Seleção, os títulos em inglês) não dependem do que sai. Hoje só esta bateria os confere na tela; nenhuma das 10 que ficam tem verificação com esses nomes (procurei "Pacote", "Package", "Seleção" e "Ver pacote" nelas e não achei). Os testes Rust da vista Pacote (`/api/evidence`) continuam.

### `tela-passo6` (36): Medir tudo, contagens manuais e "Onde pesa"

Por que deixa de existir: confere o Medir tudo (`instrument`, `/api/hotspots`), as contagens manuais (`manual_counts`, a Régua), a pergunta de desempenho e as notas de medição na conversa, no painel da sugestão e em Investigar. Tudo isso sai (ES2 a ES4, ES6).

1. D7, API: Python sem instrument diz no_source, com um único motivo
2. D6, API: sem execução, manual_counts é vazio e fica fora de measure_all
3. D7, tela: diz que falta fonte Rust, com o botão desligado
4. D7, tela: não sugere declarar instrument
5. sem contagem manual, a conversa segue dizendo que não há medição
6. sem contagem manual, nenhuma menção a contagens manuais
7. sem contagem manual, o painel diz "Sem medição" como antes
8. D6, API: a execução aparece em manual_counts
9. invariante: /api/hotspots continua 404 sem Medir tudo
10. D6, tela: Onde pesa diz que não dá para medir e que há contagens manuais
11. D6, conversa: não diz simplesmente que não há medição
12. D6, conversa: aponta as contagens manuais e Investigar
13. D6, painel: aponta as contagens manuais, sem dizer "Sem medição"
14. invariante: a sugestão continua sem medição, para a seleção
15. invariante: nenhum estado de cobertura por item sem medição
16. D6: as contagens estão mesmo em Investigar, ao montar o inventário
17. em inglês: motivo e nota
18. em inglês: painel
19. trocando para português: a nota muda
20. misto sem Medir tudo: não diz "ainda não medido", e aponta as contagens
21. D8: a mesma rota antes e depois da medição
22. D8: nome de função Python e Rust reconhecidos
23. D8: o que não é função segue sem intenção, antes e depois
24. invariante: a contagem manual não entra em rows
25. invariante: o Python continua sem cobertura, com o motivo da linguagem
26. com Medir tudo: a nota some, e o ranking aparece
27. com Medir tudo: a sugestão mede, e não fala em contagens manuais
28. auditoria: antes da falha, a execução aparece
29. auditoria: depois da falha, manual_counts vem vazio
30. auditoria: Onde pesa não aponta contagens manuais
31. auditoria: a conversa não aponta contagens manuais
32. auditoria: o painel não aponta contagens manuais
33. auditoria: Investigar, com a mesma página, também não mostra as linhas
34. tela estreita: a nota não transborda
35. nenhum envio pela página
36. sem erro de página

**O que continua valendo** [leitura]: 21-23 (D8, o roteamento da pergunta pelo nome da função) é do `questions::route`, que fica; os testes Rust de `questions.rs` (3, `questions.rs:428-516`) continuam a conferi-lo.

### Das baterias que ficam, alguma verificação some com a cidade? Não

Nenhuma das 10 baterias que ficam testa a cidade [verificado: `grep` de `cidade|city|#scene|canvas|centerCity|building|flyTo|camera|THREE` nos 10 arquivos; as únicas linhas achadas são o `#pathCanvas` (o fluxograma), o comentário da nova tentativa por CDN ("the page imports three.js") e um texto de código do ray tracer, `self.camera.validate()`]. O `grep` não pega uma bateria que dependa da cidade sem nomeá-la (por exemplo, clicar por coordenada no centro da tela); li as que clicam por coordenada (`tela-24d.js:117`, `:136`) e elas miram o `#pathCanvas`.

Dos testes Rust, um lê rótulos da cidade na página: `the_page_does_not_say_a_function_did_not_run` (`store.rs:4176-4187`) exige o rótulo `"funções com contagem acima de zero em {districts}"`, que é da medição pintada na cidade. Ele sai com a medição.

---

## 4. A `tela-estado`: o que aborta hoje e onde entra a nova tentativa

- **O que aborta:** só a **Parte B** aborta rotas, pelo `ABORTA` de `tela-estado.js:275` (`send`, `ladder`, `generate`, `instrument/run`, `commands/run`, `commands/approve`, `paste`, `review`, `continue`, `gathered-question`, `ask`, `path-questions`, `lexicon/suggest`, `project/export`), aplicado em `:284` [verificado]. **A Parte B não roda na bateria viva:** o `telas.js:25` exige a linha `-- parte B pulada` e passa sem as variáveis dela (`FORA`, `telas.js:31`). Então as rotas que saem não mudam nada no que a bateria verifica hoje [leitura]. Proposta: não mexer no `ABORTA` (abortar uma rota que não existe é inócuo).
- **Onde entra a nova tentativa:** na Parte A, em `abre()` (`tela-estado.js:40-46`): `page.goto` em `:43` e a espera por `localState` em `:44` (30 s). Ali a página é servida por um servidor estático da própria bateria (`:31-38`), sem `/api`; se o three.js não carrega, o módulo não roda e o `localState` não aparece. A forma seria a das 9 (só quando todas as falhas da abertura são de `cdn.jsdelivr.net`; até 3 vezes; `NOVA TENTATIVA` na saída), sem mudar as 46 verificações.
- **Mas, com a decisão 80, a razão desaparece** [leitura sobre o verificado]: o único pedido ao CDN na abertura é o import do three.js (`index.html:403-407`, `:2523-2524`). O ELK é carregado só ao abrir a vista Caminho (`loadElk`, `index.html:7471-7476`), e a Parte A não abre essa vista. Sem o three.js, a abertura da `tela-estado` não pede nada ao CDN, e a nova tentativa nunca dispararia. Ver decisão (f).

---

## 5. A cidade 3D (decisão 80)

### O que ela usa [verificado]

- **O three.js:** o import map `index.html:403-407` e os imports `:2523-2524` (`three` e `OrbitControls`). A cena é montada no topo do módulo, `:2540-2568` (renderer sobre `#scene`, câmera, luzes, `cityGroup`, `raycaster`, `readPalette`).
- **As funções da cidade:** `clearCity` `:6956`, `cityFunctions` `:6964`, `cityCalls` `:6981`, `buildCity` `:7001`, `cityStatus` `:7099`, `buildingOf` `:7102`, `placeOf` `:7112`, `heatColor` `:7125`, `paintCity` `:7126`, `fitCity` `:7159`, `flyTo`, `hover`, `pick`, `resize`, `placeLabel` `:8275`, `placeLabels` `:8284` e o `projected` `:8274`.
- **A carga dela:** o `/api/graph` (`index.html:3489`, dentro do `loadRun`), o `graph-v2.json` inteiro: 153.198.416 bytes no Healthchecks e 20.821.823 no ray tracer (MAP-O107, `08-percurso-envelope.md:240`).
- **A medição pintada nela:** `paintMeasure` `:6198` e `heatColor` (prédios "quentes" pelo Medir tudo); sai de qualquer jeito com a medição.

### O que mais na página chama o `/api/graph` ou usa o que ele carrega [verificado]

- O `/api/graph` só é chamado num lugar (`:3489`). O que ele carrega vai para o `state` (`ingest`, `:2576-2600`: `state.graph`, `nodes`, `edges`, `index`, `out`, `inn`).
- **Esse `state` é usado por cerca de 35 funções que não são da cidade:** a inspeção (`inspect`, `selectNode`, `showProvenance`), o caminho (`openPath`, `renderPath`, `renderPathPoint`, `drawPath`), os usos (`showUse`, `renderUses`, `usesCount`, `foldUses`, `foldMany`), os nomes (`itemName`, `resolveItem`, `selectedItem`), o rascunho (`enterDraft`, `newSelection`), a busca (`attachSearch`, `showMatches`, `lightActive`), os fatos (`joinFact`, `factDeclaration`, `askFacts`), o inventário e a conversa (`renderTurn`, `continueTurn`). Contei por `grep` de `state.(graph|nodes|edges|index|out|inn)`; o `grep` não pega acesso por desestruturação ou por outro nome.
- Isso confirma o que a decisão 80 já diz: o `/api/graph` fica no back-end **e na página**; tirá-lo da página é do passo 8 (RD-56).

### Quem depende da cidade em si [verificado]

**A cidade é a vista-base do centro.** O código diz: "The city is the base and never closes" (`index.html:4044-4046`). As quatro vistas do centro são `['city', 'path', 'builder', 'review']` (`:4051`); `showCenter` cai na cidade quando a vista pedida não está aberta (`:4058`); fechar o fluxograma, o Builder ou a revisão volta para a cidade (`closePathView` `:7975`, `closeBuilder` `:4466`, `closeReview` `:6447`, `renderCenter` `:4068-4070`); há um botão para ela (`#centerCity`, `:4104`) e um título de coluna (`col.city`, `:4124`); e a navegação guardada no navegador grava `center: 'city'` (`:3786`, `applyKeptNav` `:4038`).

Fora das funções da cidade, estas chamam a cena ou a câmera: `focusNode` (`flyTo`, `:2741`), `activate` (acende a busca na cidade e voa até ela, `:5243-5252`), `showColumn` (redimensiona a cidade, `:4140`), `setLang` (rótulos), `loadRun`, `openRun`, `clearGraph`, `graphFailed`, `showRunNote` (estado da cidade), `renderHot`/`paintMeasure` (calor). Ao todo, **cerca de 20 funções fora da cidade** citam algo dela [verificado: `grep` de `city|cityGroup|flyTo|renderer.|camera.|controls.|raycaster|scene|heatColor|projected|THREE`, agrupado pela função que contém a linha].

### Testes que a cobrem e que deixam de existir

- Nas baterias: nenhum (seção 3).
- No Rust: o `store.rs:4176-4187` (rótulo `{districts}`), que já sai com a medição.

### A condição da decisão 80 se cumpre? **Sim, nas duas partes. Paro aqui, como a decisão manda.**

1. **"Outra parte da página depende da cidade ou do que ela carrega":** sim. O que ela carrega (`state`, do `/api/graph`) serve a 35 funções; isso não impede tirar a cidade, porque a carga fica. Mas a cidade em si é a vista-base do centro, e a navegação, o Builder, a revisão, o fluxograma e a ativação de uma pergunta voltam para ela ou mexem nela.
2. **"Tirar a cidade pede mudar mais que ela e o import":** sim. Pede mudar umas 20 funções fora dela e decidir **o que aparece no centro quando nada está aberto**.

Ver decisão (g).

---

## 6. As decisões para o usuário

Cada uma com as opções, o custo e a minha recomendação. Os números de testes são **teto** [leitura]: contei testes cujo corpo cita uma palavra da peça (`awk` sobre os `#[test]`); a contagem não sabe se a citação quebra o teste.

### (a) As peças que "vão para um agente": compiladas sem uso, ou fora do build?

Peças: Medir tudo (`instrument.rs`, `execute_instrumented`), a pergunta de desempenho, a Escada (o laço do `main.rs`), o portão de mudanças e a Régua (`execution.rs`).

O que pesa:
- **Em qualquer opção, as rotas saem e os testes que passam por elas mudam.** 20 testes do `store.rs` chamam por `api(...)` (`store.rs:6170`) uma rota que sai (`/api/ladder` 7, `/api/send` 5, `/api/path-questions` 3, `/api/performance-question` 3, `/api/hotspots` 2 e outras) [verificado, contagem por `awk`].
- **Parte do Medir tudo é lida por rotas que ficam:** o `hotspots_of` → `instrument::hotspots` serve ao H4 (`Keeper::hot`) e à sugestão do envelope (risco R1). Tirar o `instrument.rs` do build obriga a resolver R1 antes.
- **A Régua e o portão de mudanças estão entrelaçados:** `execute` chama `ladder::review` (`execution.rs:300`).
- O CI só roda `cargo test` (`.github/workflows/ci.yml:12`); código sem uso só dá aviso, não quebra o build [verificado].

| Opção | O que muda | Custo |
|---|---|---|
| **A. Compiladas, sem rota** | Saem as rotas e o laço da Escada do `main.rs`; `instrument.rs`, `ladder.rs` (menos o que vai para o ciclo da lacuna), `execution.rs` e `questions::performance_question` ficam compilados, com os testes de unidade deles. | Menor. Ajustar os 20 testes que passam por rota. O critério do `grep` (`instrument|hotspots|ladder|execute_instrumented`) continua achando esses módulos, e a Parada 2 lista o que ficou. |
| **B. Fora do build, commit citado** | Apagar os arquivos e citar `83a75fc`. | Maior. Antes, resolver R1 (o H4 e a sugestão sem a medição); somem os testes de `instrument.rs` (5), `ladder.rs` (11), `execution.rs` (3), `questions.rs` (os de desempenho) e boa parte dos 84 do `store.rs` que citam a medição. Arrisca mudar o comportamento de rotas que ficam. |
| **C. Misto** | Fora do build só o que nada que fica usa (o laço, `verdict`/`gain`/`worse`, `execute_instrumented`, `plan`, `performance_question`, a aprovação); compilado o lado de leitura que o Evidence Builder ainda lê. | Médio, mas exige separar arquivos agora, o que é mexer no código congelado só para arrumar. |

**Recomendação: A.** É a regra da RD-23 ("na dúvida, fica sem uso"), não toca no que o H4 e a sugestão leem, e deixa a escolha final para a fase dos agentes, que vai saber o que quer reaproveitar.

### (b) As instruções ao modelo saem aqui ou no passo 5?

O que fixa os bytes hoje [verificado]:
- **Fixtures com as instruções:** 19 arquivos JSON com o campo `"instructions"`. Com as 4 instruções padrão do graph-engine: `legacy-v0.1/query-all.json` (o teste diz "never regenerate them to pass", `legacy_exports.rs:2`), `evidence-fixtures/congelada.query.json` e os 2 `prepared/bundle/query.json` do `evidence-v1`. Com as instruções do claims em português: `evidence-fixtures/fatos.query.json`, `simples.query.json` e os 2 `claims/query.json` do `evidence-v1`. Os outros têm instruções do projeto.
- **Testes que conferem byte a byte:** `claims::verify` (`studio/src/claims.rs:230-241`) refaz o query e recusa qualquer byte diferente. Os pacotes do `evidence-v1` têm o hash fixado em `store.rs:7761-7762` ("these bytes, pinned here"), e o `librarian-evidence/tests/independence.rs` (5 testes) lê os mesmos arquivos. No `llm-engine/tests/claims.rs`, 4 testes conferem as instruções (`:24`, `:424-441`, `:493-497`, `:595-598`).
- **A `.studio` real:** as 14 perguntas gravadas têm as 4 instruções padrão no `prepared/bundle/query.json`, e 30 `query.json` têm as instruções do claims [verificado: `grep`]. Se as instruções mudarem, **o H1 a H3 de todas as 14 passa a recusar** no `/api/evidence` (rota que fica), porque o código novo não refaz os bytes gravados [leitura].
- **O `language`** decide qual conjunto de instruções vai (`claims.rs:230-234`) e a língua do pedido manual do léxico (`store.rs:1178-1182`, congelado). Tirar o `language` sem tirar as instruções deixa o inglês sem caminho; os dois andam juntos.

| Opção | Custo |
|---|---|
| **Aqui (passo 1)** | Regravar ou trocar pelo menos 8 fixtures que hoje são "congeladas" (e o hash fixado do `evidence-v1`), o que a RD-57 e o próprio teste proíbem sem passo próprio; ajustar 4 + 5 + os testes do `store.rs` que citam o `language` (15, teto); e as 14 perguntas da `.studio` ficam sem H1 a H3. |
| **No passo 5 (o contrato)** | Nenhum agora. O passo 5 muda o query de qualquer jeito (o contrato v0), e ali a troca dos bytes é o objetivo, não um efeito colateral. |

**Recomendação: passo 5, com o `language` junto.** O passo 1 tira a prosa, as skills, o SYSTEM, o catálogo e o transporte, mas deixa o query como está.

### (c) As 83 verificações (e as da cidade)

A lista está na seção 3. Das baterias que ficam, nenhuma verificação some com a cidade. **Recomendação:** aceitar as 83 como saem, e registrar no relatório da Parada 2 que 15 delas (as de preparar/Pacote/Seleção e as do roteamento D8) testavam coisas que ficam e passam a ser conferidas só pelos testes Rust.

### (d) As rotas "de agente" que ficam por ora (`continue`, `review`, `facts`, `turns`, `inventory`)

O que conferi [verificado]:
- `review` → `facts.rs:27`; para HYPOTHESIS, `change_fact` (`facts.rs:48-49`) depende do Portão 3 (`:141-146`), que sai. Proposta: o fato de mudança passa a ser recusado com uma frase fixa, como a RD-43 manda ("até o passo 8, nenhum fato de mudança é aprovado").
- `continue` (`store.rs:805`) usa `claims::resolved`; não toca no que sai.
- `turns` (`store.rs:375`) e `inventory`/`inventory/investigate` (`store.rs:702`, `:730`) não chamam o que sai. Na página, o inventário lê `/api/executions` para a "Medida por origem" (`measuredOrigins`, `index.html:6137`); essa leitura sai com a Régua (sobra, ES2).
- **Os sends antigos continuam legíveis:** `turns`, `review` e `facts` leem o `send.json` gravado. O `/api/paste` (fica) grava um send sem chamar ninguém, então ainda dá para ter respostas novas.

**Recomendação:** ficam, como a spec diz, com o Portão 3 virando recusa fixa e a "Medida por origem" saindo da página.

### (e) Nova: o `/api/project/export`, que a página usa

A spec o põe entre as rotas "sem uso pela página" (ES10), mas a página o chama no botão "Exportar" das configurações (`index.html:8100-8110`). Opções: **(1)** sai a rota e sai o botão (umas 15 linhas da página e as chaves `export.*`); **(2)** fica até a fase dos agentes, como as rotas de agente. **Recomendação: (2).** Ele não executa, não mede e não fala com modelo: grava o perfil do projeto no próprio projeto. Tirá-lo é decisão de produto, não remoção.

### (f) Nova: a nova tentativa por CDN na `tela-estado`

Com a decisão 80, a abertura da página deixa de pedir qualquer coisa ao CDN (seção 4). Opções: **(1)** pôr a nova tentativa assim mesmo, como a spec e a RD-73 mandam (umas 15 linhas; nunca dispara); **(2)** não pôr, e registrar na RD-80 que o motivo da RD-73 para a `tela-estado` deixou de existir. **Recomendação: (2).** Seria código que nunca roda. Isso também mexe no critério de pronto da spec-01 ("a `tela-estado` já com a nova tentativa por CDN"), que eu atualizaria ao fechar o passo. Depende de (g): se a cidade ficar, vale (1).

### (g) Nova: a cidade 3D (a condição da decisão 80 se cumpriu)

| Opção | O que muda | Custo |
|---|---|---|
| **1. Tirar, com um centro vazio no lugar** | Saem o import, a cena, as funções da cidade e as chamadas a elas nas ~20 funções de fora. A vista-base continua existindo com o **mesmo nome interno** (`'city'`), mas mostra um painel simples (por exemplo: "Abra um ponto no Explorar para ver o caminho"). A navegação guardada, o Builder, a revisão e o fluxograma continuam voltando para ela, sem mudança de lógica. | Médio: umas 300 a 400 linhas da página [leitura]. Não muda nenhuma das 10 baterias que ficam. O nome `'city'` fica no código até o passo 8. |
| **2. Tirar e refazer o centro** | Como 1, mas a vista-base ganha outro nome e outro conteúdo (por exemplo, a lista da Estrutura). | Maior: mexe na navegação guardada no navegador (`center: 'city'`) e no que as baterias abrem. É trabalho de front, que é do passo 8. |
| **3. Deixar a cidade até o passo 8** | Nada muda na página por causa da cidade; a decisão 80 fica para o passo 8, junto do `/api/graph`. | Nenhum agora. O three.js continua no CDN, e a nova tentativa da `tela-estado` (f, opção 1) continua necessária. |

**Recomendação: 1.** Tira o three.js e a dependência do CDN na abertura (a razão da decisão 80) sem redesenhar a navegação, que é do passo 8.

---

## 7. Riscos que a spec-01 não previu

- **R1. A medição está dentro do Evidence Builder, não só no studio.** A sugestão do envelope lê a última medição (`store.rs:599`, `:609`) e grava `SuggestionMeasure` no registro (`evidence.rs:2352`, `:2387`); o pacote grava `measure.at_question` e `measure.selection_basis` (`evidence.rs:714-722`, `:896`, obrigatório, com `deny_unknown_fields`); o H3 refaz e compara `measure` (`check.rs:226`, `:247`); o H4 refaz a sugestão com a medida via `Keeper::hot` (`suggestion.rs:126-140`). A spec só cita o campo `measure_at_question` e a linha da H4 no `store.rs`. **Tirar o campo do pacote é mudar o formato do pacote** (formato 3, ou o contrato): os 14 pacotes da `.studio` e o `evidence-v1` deixariam de ser lidos ou de passar no H3. Proposta [leitura]: no passo 1, **parar de ler a medição para perguntas novas**, sem mudar o formato. O `MeasureRead::None` (`package.rs:95`) já existe e grava `read_status: "none"`. Assim, o `latest_measure` sai do `/api/evidence` (`store.rs:679-683`), a sugestão nova sai sem medida, e os registros antigos continuam lidos como foram gravados. Tirar o campo do formato fica para o passo do contrato. A `.studio` real tem **0 execuções** (`find .studio -name execution.json` → 0) [verificado], então nenhum registro dela tem medida. **Isto pede a sua decisão** (é uma mudança no que a spec chama de "sai").
- **R2. O `language` não é só do transporte** (item 16): decide as instruções do claims e o pedido manual do léxico, que é congelado (RD-27). Ligado a (b).
- **R3. `lacuna_names` e `resolve` já estão fora do `ladder`** (`librarian-evidence/src/lacuna.rs`). O que se move é só `outcome` e `lacuna_room`; o trabalho é menor que o previsto.
- **R4. As 9 baterias de `docs/reports/` copiam `modelfiles/`** (`fs.cpSync`, ex. `tela-21.js:111`, `tela-g3.js:58`). Se a pasta sair, as 9 quebram ao montar a raiz. Ou mudam as 9 (uma linha cada; não mexe no hash das fontes, que só conta `crates/`), ou `modelfiles/` fica até o passo 8. Proposta: mudar as 9 (tirar a linha). Elas também exigem `/api/status` com 2xx na abertura (`tela-21.js:27`), e o `/api/status` continua respondendo, só com `studio` e `data`.
- **R5. O `Cargo.lock` muda** quando o `reqwest` sai com o transporte. O `cargo test --locked` recusa um `Cargo.toml` que não bate com o lock, então a Parada 2 precisa regravar o lock. Só remove entradas; não baixa nem instala nada [leitura].
- **R6. A classificação ES10 erra sobre o `/api/project/export`** (decisão e).
- **R7. A cidade é a vista-base do centro** (decisão g); a spec não falava dela.
- **R8. O `models.rs:316-327` citado na spec é um teste**, não a política da Escada; a política está em `modelfiles/catalog.json:121` e sai com a pasta.
- **R9. O H4 e o `Keeper::execution`** leem `executions/<id>/execution.json` (`store.rs:65-67`). Com a Régua sem rota, nenhuma execução nova aparece; as antigas continuam lidas (opção A da decisão a).

---

## 8. O que validar

- Seção 1: cada linha da tabela (as marcas ✔ são as que conferi iguais às da spec).
- Seção 2: as contagens da linha de base e o hash `3aeb2fa7…`.
- Seção 3: as 83 verificações (`saida.txt` da rodada 3 do passo 0).
- Seção 5: a conclusão de que a condição da decisão 80 se cumpriu.
- Seção 6: as decisões (a) a (g), uma por vez.
- Seção 7: o R1, que muda o que a spec chama de "sai" para o `measure_at_question`.

---

## 9. Decisões do usuário

### Decisão 1 (a): opção A, as peças ficam compiladas e sem rota (01/12/2026)

- O Medir tudo, a pergunta de desempenho, a Escada (o laço sai do `main.rs`, mas `ladder.rs` fica, menos o que vai para o ciclo da lacuna), o portão de mudanças e a Régua **ficam compilados e sem rota**.
- **Condição 1:** o relatório da Parada 2 lista cada módulo e cada função que ficou sem uso, com `ARQUIVO:linha` (a lista sai do código depois da remoção, não da tabela da seção 1).
- **Condição 2:** se o build tratar aviso como erro, o "sem uso" é marcado no próprio código, com a referência à RD, sem mudar comportamento. **Hoje o build não trata aviso como erro** [verificado: não há `.cargo/config`; nenhum `deny(warnings)`, `deny(dead_code)` ou `-D warnings` em `crates/`, `Cargo.toml` ou `.github/`; o CI só roda `cargo test --workspace --locked`, `ci.yml:12`]. Então a marcação não é obrigatória. Se a Parada 2 achar o contrário, marca como a condição diz.
- **Custo aceito:** esse código continua no repositório, e o passo 2 o traduz junto do resto (RD-61).
- **Registro:** no fechamento do passo, esta decisão entra no `decisoes.md` como **RD-81**. A da cidade 3D é a **RD-80**.

### Decisão 2 (b): o texto de instruções e o `language` ficam até o passo 5 (01/12/2026)

- Neste passo saem a prosa, as skills, o SYSTEM, o catálogo de modelos e o envio. **O texto de instruções da pergunta e o `language` ficam como estão** (`llm-engine/src/claims.rs:213-275`, `claims/english.rs`, `edits.rs:9`, `location.rs:27`, `patch.rs:7`, `text.rs:8`, `graph_engine.rs:244-249`; `store.rs:205-207`, `:1682-1688`).
- **Consequências, a levar às specs no fechamento do passo:**
  1. **spec-02:** o texto de instruções e o `language` ficam fora da tradução do passo 2 (RD-61), para não mudar os bytes conferidos antes do passo 5.
  2. **spec-01, critério de pronto:** o `grep` de `answer_format` e `language_of` acha o que fica por esta decisão. O relatório da Parada 2 diz em `ARQUIVO:linha` o que ficou e por quê.
  3. **spec-05:** tirar o texto de instruções e o `language` é objetivo do passo 5. Vão junto a regravação das 8 fixtures congeladas (RD-57: o passo 5 é o passo próprio), os testes que fixam esses bytes e o H1 a H3 das 14 perguntas da `.studio` (laboratório, RD-21).
- **Registro:** no fechamento, entra no `decisoes.md` como **RD-82**.

### Decisões 3 a 9 (01/12/2026)

No fechamento, entram no `decisoes.md` como **RD-83 a RD-89**, nesta ordem.

- **3 (c), RD-83: A.** As 83 verificações saem. As 15 que testavam o que fica vão listadas na Parada 2 e, no fechamento, entram na **spec-08** como o que a bateria nova do front tem de cobrir.
- **4 (d), RD-84: A.** `continue`, `review`, `facts`, `turns` e `inventory` ficam. O fato de mudança passa a ser recusado (RD-43), e a "Medida por origem" sai da página.
- **5 (e), RD-85: A.** O `/api/project/export` e o botão "Exportar" ficam até a fase dos agentes.
- **6 (g), RD-86: A, com limite.** Saem a cidade e o three.js, e a vista-base vira um painel simples, com o mesmo nome interno. **Limite:** fora da cidade, a única mudança é trocar a vista pelo painel; se o diff passar disso, parar e trazer. O relatório separa linhas apagadas de linhas novas.
- **7 (f), RD-87: A, conferida.** Rodar a `tela-estado` uma vez contando os pedidos ao CDN na abertura. Se for zero, a nova tentativa não entra, e o porquê fica registrado. Se não for zero, entra, como manda a RD-73.
- **8 (R1), RD-88: A.** O formato do pacote não muda. Perguntas novas não leem a medição e gravam `read_status: "none"`; os registros antigos continuam lidos como foram gravados. Tirar o campo da medição do formato é do **passo 5**: no fechamento, a spec-05 recebe isso junto das fixtures da decisão 2.
- **9 (R4), RD-89: A.** Sai a linha que copia `modelfiles/` nas 9 baterias de `docs/reports/`. A Parada 2 confirma que o `Store` deixa de exigir `modelfiles/` (`main.rs:66`) e que o studio abre sem a pasta.
