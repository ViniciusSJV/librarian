# Passo 5b, Parada 2: o código das declarações nas rotas

**Data:** 03/12/2026. **Base:** `aea77e7` (passo 5a fechado, CI verde). **Decisões aplicadas:** as da Parada 1 (D1 A, D2 B, D3 B, D4 A, D5 A, D6 B, D7 A, D8 A), validadas pelo usuário. **Nenhum formato gravado mudou**: nem a edition, nem o `graph-v2.json`, nem o perfil, nem as fixtures de formato, nem a `.studio`. Tudo o que é novo é lido na carga, dos bytes guardados da fonte, como no 4b, e só sai nas respostas das rotas `/api/calls` e `/api/used-by`.

Marcação: **[verificado]** é o que foi lido ou executado; **[leitura]** é a interpretação do agente.

## 1. O que mudou em cada crate (RD-91)

| Crate | Mudou? | O quê |
|---|---|---|
| `librarian-ingest` | sim | os fatos lidos na carga (macros, macros definidas, acesso dinâmico); um módulo novo `graph/declare.rs`; os avisos e os selos nas duas rotas; 8 testes novos |
| `librarian-core` | não | o catálogo já tinha os ids e os selos usados (`catalog.rs:67`, `:68`, `:80`, `:81`, `:91`; selos `:349`, `:350`) |
| `librarian-studio` | não | as rotas devolvem o que o `ingest` monta; nenhuma linha mudou |
| `graph-engine`, `librarian-evidence` e os demais | não | — |

`git diff --stat` [verificado]: `extractors/python.rs` +107/−39 (a conta conjunta), `extractors/rust.rs` +84, `graph.rs` +1, `graph/uses.rs` +111, `graph/v2.rs` +48, `resolve.rs` +26; novos `graph/declare.rs` (125 linhas) e `tests/declaracoes_5b.rs`.

### 1.1 Os fatos lidos na carga (nunca gravados)

- `resolve.rs:96-102` [verificado]: o `CallFacts` ganha `macros` (cada invocação, com o nome, o trecho em bytes, a linha e as chamadas escritas nos seus tokens), `macro_definitions` (os `macro_rules!` do arquivo) e `dynamic` (o trecho do nome `getattr` e afins → a função e, quando o 2º argumento é um texto fixo, esse texto). `MacroCall` em `:108`; `DYNAMIC_FUNCTIONS` em `:118` (`getattr`, `setattr`, `hasattr`, `delattr`). `file_facts` passou a `pub(crate)` (`:727`) para o `declare.rs` ler.
- Rust, `extractors/rust.rs:599` [verificado]: o visitante `Macros`. `visit_item_macro` (`:606`) guarda o nome dos `macro_rules!`; `visit_macro` (`:616`) guarda a invocação; `written_calls` (`:638`) acha nos tokens um identificador seguido de `(` (passando por um turbofish), entrando nos grupos e pulando as palavras-chave. Chamado em `:175`.
- Python, `extractors/python.rs:709` [verificado]: o visitante `Reads` (que substitui o `Lambdas` local de antes) junta os lambdas e, em `visit_expr_call` (`:720`), as chamadas por nome a uma das quatro funções. Entra no `CallFacts` em `:205`.

### 1.2 O módulo `graph/declare.rs` (novo)

A cerca da `tests/agnostic.rs` proíbe nomes de linguagem e a palavra "macro" em `graph/v2.rs`; por isso o que depende do que uma linguagem escreve mora aqui, e nada pergunta qual é a linguagem do arquivo: decide a presença do fato (`declare.rs:1-5`) [verificado].

- `occurrence_seals` (`:18`) e `symbol_seals` (`:31`): os selos da ligação (pela ocorrência: `INSIDE_LAMBDA`, `ORDER_DEPENDENT_IDENTITY`) e do nó (`ORDER_DEPENDENT_IDENTITY`).
- `at_call` (`:36`): os detalhes comuns de um aviso sobre uma chamada escrita (`from`, `occurrence`, `text`, `path`, `line`).
- `named_index` (`:41`) e `above_limit_candidates` (`:53`): as candidatas de uma chamada acima do teto, achadas de novo pelo nome escrito entre as que a forma da chamada alcança (o grafo só guarda quantas). Saíram do `uses.rs`, que já fazia isso para o `used_by`.
- `dynamic_access` (`:62`): o `DYNAMIC_ACCESS` de uma chamada que a regra não liga.
- `declared_by_path` (`:73`), `innermost` (`:84`), `project_macros` (`:89`), `macro_notice` (`:97`), `unexpanded` (`:109`): o `MACRO_NOT_EXPANDED` de cada invocação que o chamador escreve (a declaração mais interna em volta dela), mantida só se tem uma chamada escrita nos tokens ou é uma macro do projeto (D2 B).

### 1.3 `/api/calls` (`graph/v2.rs`)

- `Calls.notices` (`:328`) [verificado]: a lista de avisos no topo, `{id, kind, message, details}` pelo `Notice::to_json` (D1 A). Nenhum campo saiu nem mudou.
- `seals` sempre presente (D7 A) em `OutOfProjectCall` (`:350`), `UnresolvedCall` (`:389`) e `CallLink` (`:446`), e no nó do `used_by` antigo (`UsedNode`, `:189`, preenchido em `:250` e `:607`).
- No percurso: o `MACRO_NOT_EXPANDED` de cada chamador da fronteira (`:631`); o `DYNAMIC_ACCESS` junto da ponta para fora (`:661`) e da chamada sem ligação (`:672`); o motivo da chamada sem ligação como aviso com `count` e, no `ABOVE_CANDIDATE_LIMIT`, as `candidates` (`:666-671`); o `NODE_LIMIT` de cada ligação deixada de fora, com `continue_from` (`:717`), e o do `__init__` que uma instanciação roda e que ficou de fora pelo limite (`:738`) (D6 B).

### 1.4 `/api/used-by` (`graph/uses.rs`)

- `Use.seals` (`:111`), `Aside.seals` (`:124`), `Uses.notices` (`:159`) [verificado].
- Os índices montados uma vez por run: as candidatas acima do teto (`:241-242`), os acessos dinâmicos com texto fixo (`:253`), as invocações de macro por nome escrito (`:260-267`).
- `notices` (`:459`), numa ordem fixa: `ABOVE_CANDIDATE_LIMIT` (`:470`), `MACRO_NOT_EXPANDED` com o `name` da semente (`:476`), `DYNAMIC_ACCESS` (`:481`) e um `NODE_LIMIT` por nó não desenhado, com `continue_from` (`:485`). Os nós de fora são juntados em `:393-430`.
- O `used_by` só declara macro e acesso dinâmico como "pode usar": nunca vira ligação (D2, D3).

## 2. Os testes: um por aviso novo

`crates/librarian-ingest/tests/declaracoes_5b.rs` [verificado: os 8 passam; o 9º, da linha da macro, está na seção 10.2]:

| Aviso ou selo | Rota | Teste |
|---|---|---|
| `MACRO_NOT_EXPANDED` | `/api/calls` | `declaracoes_5b.rs:86` `macro_in_calls_declares_each_invocation_that_may_hide_a_call`: `vec![alvo(), 2]` declarado com `calls: ["alvo"]`; `dobra!(3)` (macro do projeto) com `calls: []`; `println!("pronto")` não declarado |
| `MACRO_NOT_EXPANDED` | `/api/used-by` | `:101` `macro_in_used_by_declares_the_invocations_that_write_the_seed_as_a_call`: o `used_by` de `alvo` traz o `vec!` (linha 6) e o `assert_eq!` (linha 9) com `name: "alvo"`, e nenhuma ligação nova |
| `DYNAMIC_ACCESS` | `/api/calls` | `:150` `getattr_in_calls_is_a_dynamic_access_beside_its_reason`: ao lado do `NO_CANDIDATE_IN_PROJECT`, com `function` e, quando fixo, `name` |
| `DYNAMIC_ACCESS` | `/api/used-by` | `:169` `getattr_in_used_by_only_when_the_fixed_string_is_the_seed_name`: só o texto fixo igual ao nome da semente |
| `NODE_LIMIT` | as duas | `:182` `node_limit_in_calls_and_in_used_by_says_where_to_continue`: um por ligação ou nó de fora, com `continue_from` |
| `NODE_LIMIT` do `__init__` | `/api/calls` | `:204` `the_init_an_instantiation_runs_cut_by_the_node_limit_is_declared` |
| selos de nó e de ligação | as duas | `:218` `seals_are_always_present_and_come_from_the_occurrence_and_the_symbol`: sempre presentes, vazios quando não há |
| `ABOVE_CANDIDATE_LIMIT` e `NO_CANDIDATE_IN_PROJECT` | as duas | `:243` `above_the_candidate_limit_the_notice_gives_the_count_and_the_candidates` |

## 3. As conferências

### 3.1 Testes [verificado]

`cargo test --workspace --locked`: saída 0; **540 passam, 0 falham, 1 ignorado** (532 do 5a + 8 novos). A cerca `tests/agnostic.rs` passa.

### 3.2 Avisos do binário do studio [verificado]

`cargo build --release`: **79 avisos**, os mesmos do 5a (o binário do 5a, compilado à parte a partir de `aea77e7`, também dá 79).

### 3.3 Portão de precisão [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json`: **saída 0, APROVADO, 307 s**. A amostra: Healthchecks 171 (89 corretas, 0 `link_falso`, 16 candidatos falsos, 15 ambíguas, 40 sem candidato, 11 fora certa), ray tracer 70 (52, 0, 1, 2, 10, 5). **Nenhuma chamada mudou de categoria.** A amostra de contagem, a população, os níveis e os fatos iguais aos da linha de base; as `occKey` sem colisão; a `.studio` original inalterada (Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`). Fontes medidas: `ac6fcc48…` (242 arquivos; eram 240, entraram `graph/declare.rs` e `tests/declaracoes_5b.rs`). Saída em [dados/portao-parada-2.txt](dados/portao-parada-2.txt). A linha de base não precisa ser regravada [leitura: só os ids dos runs mudariam].

### 3.4 As 10 baterias de tela, uma rodada isolada cada [verificado]

| Bateria | Verificações | 5b | 5a | Resultado |
|---|---|---|---|---|
| 2.1 | 51 | 24 s (0,4 min) | 0,4 min | ok |
| 2.2 | 56 | 31 s (0,5) | 0,5 | ok |
| 2.3 | 84 | 39 s (0,7) | 0,6 | ok |
| 2.3b | 102 | 58 s (1,0) | 0,9 | ok |
| 2.4a | 88 | 38 s (0,6) | 0,6 | ok |
| 2.4c | 193 | 264 s (4,4) | 4,3 | **1 falha** na 1ª rodada; 3 rodadas isoladas seguidas sem falha (261, 259, 259 s) |
| 2.4d-0 | 240 | 284 s (4,7) | 4,6 | **1 falha** na 1ª rodada; 3 rodadas isoladas seguidas sem falha (276 s cada) |
| 2.4d | 71 | 57 s (0,9) | 0,9 | ok |
| g3 | 14 | 5 s (0,1) | 0,1 | ok |
| tela-estado | 46 | 7 s (0,1) | 0,1 | ok (1 linha "pulada", como antes) |

**Total: 945 verificações**, todas passando nas rodadas finais. As duas falhas da primeira rodada são o mesmo sintoma, "linha não desenhada": a linha da ligação não está no SVG da vista Caminho (`tela-24c.js:95`). O 5a viu o mesmo na 2.4a ("Para acompanhar", `docs/reports/passo-05a/parada-2.md:334-337`). Leio como instabilidade de desenho: o ELK ainda vem do CDN ao abrir a vista Caminho [leitura]. Isso não é efeito do 5b, porque a página não lê nenhum campo novo e as respostas antigas não mudaram [leitura]. Não mexi nas baterias. Saídas em [dados/telas-parada-2.txt](dados/telas-parada-2.txt) e [dados/telas-parada-2-repete.txt](dados/telas-parada-2-repete.txt).

### 3.5 O grep do português (`docs/reports/passo-02/dados/lits.js`) [verificado]

| | Antes (`aea77e7`) | Depois |
|---|---|---|
| Total de literais | 1.810 | 1.814 |
| Código (inglês) | 1.185 | 1.189 |
| Português | 26 | 26 |
| Mistos | 116 | 116 |

Os 4 novos são identificadores: `macro_rules`, e `continue_from` três vezes. O `trait_method` só mudou de arquivo (`uses.rs` → `declare.rs`). O `lits.js` lista por `git ls-files`, então não vê um arquivo ainda não rastreado. Por isso rodei sobre uma cópia git, no scratchpad, que inclui o `declare.rs`.

## 4. O tempo, comparado com o 5a

### 4.1 Portão e baterias

- **Portão:** 307 s no 5b, contra 295 s do binário do 5a medido agora (seção 4.3): **+12 s, cerca de 4%**. O 5a não registrou a sua duração.
- **Baterias:** iguais às do 5a, na casa de ±0,1 min (tabela 3.4). As duas maiores (2.4c e 2.4d-0) ficaram em 4,3 a 4,7 min nos dois.

### 4.2 O custo da leitura das macros e do `getattr` nas rotas [verificado]

O binário do 5a foi compilado a partir de `aea77e7` numa cópia à parte. Sobre a mesma cópia da `.studio` (runs novos `20261203-112111` e `20261203-112118`), a varredura fez `/api/calls` e `/api/used-by` em profundidade 1 para cada símbolo. Isso foi o ray tracer inteiro (819 símbolos) e os 300 primeiros do Healthchecks, duas rodadas alternadas por binário. As contagens das ligações saíram idênticas nos dois binários.

| Projeto | 5a (rodada 1, 2) | 5b (rodada 1, 2) | Diferença |
|---|---|---|---|
| Healthchecks, 300 símbolos (600 pedidos) | 135,5 s, 135,7 s | 139,4 s, 139,5 s | **+2,8%** (cerca de 6 ms por pedido) |
| Ray tracer, 819 símbolos (1.638 pedidos) | 34,7 s, 34,3 s | 39,2 s, 39,5 s | **+14%** (cerca de 3 ms por pedido) |

Onde pesa [leitura do código; não perfilei]:
- No `/api/calls`, cada pedido monta de novo o mapa das declarações por arquivo (`declared_by_path`, `declare.rs:73`), percorrendo todas as arestas `declares`.
- Pelo `Resolver` do pedido, cada pedido também lê os fatos do arquivo do chamador (`unexpanded`, `declare.rs:111`). No Rust, a análise do arquivo agora inclui o visitante das macros.
- Quando há uma invocação sem chamada escrita, cada pedido lê os fatos de todos os arquivos para saber as macros do projeto (`project_macros`, `declare.rs:89`). Isso acontece uma vez por pedido.
- O ray tracer sente mais porque tem macros em quase todo arquivo e o grafo é pequeno: o custo fixo pesa mais por pedido.
- No `/api/used-by`, os índices novos (`uses.rs:241-267`) entram no `UseIndex`, que o studio monta uma vez e guarda para o último run pedido (`studio/src/main.rs:245-257`) [verificado].

**Não pesa a ponto de mudar a decisão D3:** são milissegundos por pedido. Se for preciso, guardar o `declared_by_path` e as macros do projeto junto do grafo carregado tira a maior parte [leitura]. Não fiz, porque não foi pedido. O script e a saída: [dados/tempo-rotas.js](dados/tempo-rotas.js) (os caminhos do scratchpad estão escritos nele) e [dados/tempo-rotas.txt](dados/tempo-rotas.txt).

A varredura do Healthchecks inteiro (4.732 símbolos) levou 36 min só com o binário do 5a. O `/api/used-by` responde 51 vezes truncado ali. Por isso medi numa amostra de 300.

### 4.3 O portão com o binário do 5a

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --bin <binário do 5a>` [verificado]: **saída 0, APROVADO, 295 s**, nenhuma chamada mudou de categoria, a `.studio` original inalterada (`cbf718d99cc6…`, `44c30cc5b50d…`). O portão usou esse binário como estava, sem compilar. O do 5b, com o binário do repositório, passou antes pela conferência do `cargo build`, que não tinha nada a compilar: parte dos 12 s pode ser essa conferência [leitura]. Saída em [dados/portao-binario-5a.txt](dados/portao-binario-5a.txt).

## 5. O que o 5b declara nos projetos (amostra da seção 4.2) [verificado]

Soma dos avisos sobre todas as respostas da varredura (cada resposta conta os seus):

| | `/api/calls` | `/api/used-by` |
|---|---|---|
| Ray tracer (819) | `MACRO_NOT_EXPANDED` 377, `NO_CANDIDATE_IN_PROJECT` 547, `ABOVE_CANDIDATE_LIMIT` 173 | `MACRO_NOT_EXPANDED` 1.590, `ABOVE_CANDIDATE_LIMIT` 1.862, `NODE_LIMIT` 27 |
| Healthchecks (300 primeiros) | `NO_CANDIDATE_IN_PROJECT` 985, `ABOVE_CANDIDATE_LIMIT` 51 | `ABOVE_CANDIDATE_LIMIT` 1.378, `NODE_LIMIT` 391 |

- Os 300 primeiros do Healthchecks não passam por nenhum dos 12 `getattr`, `hasattr` e `setattr` da Parada 1. O `DYNAMIC_ACCESS` real está conferido pelos testes (`declaracoes_5b.rs:150`, `:169`), não na varredura.
- Os 391 `NODE_LIMIT` do Healthchecks vêm de **uma** resposta truncada: um nó não desenhado, um aviso (D6 B).
- O `ABOVE_CANDIDATE_LIMIT` do `/api/used-by` bate com a soma dos `above_limit` antigos (1.862 e 1.378): é o mesmo dado, agora também como aviso.

## 6. O que conferir no editor

| Arquivo:linha | O que deve aparecer | O que quer dizer |
|---|---|---|
| `crates/librarian-ingest/src/graph/v2.rs:325-328` | `pub notices: Vec<serde_json::Value>` em `Calls`, com o comentário do D1 | a lista no topo; nenhum campo antigo mudou |
| `graph/v2.rs:349-350`, `:388-389`, `:444-446` | `pub seals: Vec<Seal>` nas três formas de chamada | D7 A: selos sempre presentes |
| `graph/v2.rs:666-671` | o aviso do motivo com `count` e, acima do teto, `candidates` | A4: o motivo vira aviso com detalhes |
| `graph/v2.rs:717` e `:738` | `NODE_LIMIT` com `continue_from` `[to]` e `[walk]` | D6 B: um por ligação de fora, inclusive o `__init__` |
| `graph/uses.rs:459-486` | `fn notices`, na ordem acima do teto, macro, dinâmico, limite | o `used_by` declara o que pode usar, sem virar ligação |
| `graph/declare.rs:109-124` | `unexpanded`: invocação com chamada escrita ou macro do projeto | D2 B |
| `graph/declare.rs:62-70` | `dynamic_access`: `function` e, se fixo, `name` | D3 B |
| `extractors/rust.rs:599-675` | os visitantes `Macros` e `written_calls` | o que se lê dos tokens de uma macro, sem expandir |
| `extractors/python.rs:709-765` | `Reads` com `lambdas` e `dynamic` | o `getattr` e afins lidos na carga |
| `resolve.rs:96-118` | os três campos novos do `CallFacts`, o `MacroCall` e o `DYNAMIC_FUNCTIONS` | fatos de carga, nunca gravados |
| `tests/declaracoes_5b.rs:86-259` | os 9 testes (os 8 da seção 2 e o da seção 10.2) | um por aviso novo |

## 7. Achados

1. **A falha intermitente "linha não desenhada"** apareceu agora na 2.4c e na 2.4d-0; no 5a, na 2.4a. Nas três, a falha aparece uma vez e some nas repetições. Leitura: instabilidade de desenho com o ELK do CDN. **Decisão do usuário** (RD-170): um passo pequeno só das baterias, entre o 5b e o 5c, para achar a causa e corrigir.
2. **A linha de uma macro depois de um shebang:** a suspeita desta Parada não se confirmou. O teste da seção 10.2 dá a linha certa depois de um shebang e depois de um `#![allow(..)]` [verificado].
3. **O `used_by` do Healthchecks inteiro em profundidade 1 leva cerca de 36 min** (4.732 símbolos) já no 5a, antes do 5b. É do percurso de hoje, que o passo 7 refaz, e não deste passo.
4. **As fontes medidas pelo portão** passam de 240 a 242 arquivos (`ac6fcc48…`). A linha "Fontes" do `CLAUDE.md` muda no fechamento.

## 8. Textos propostos (validados e aplicados no fechamento, com as RD-162 a RD-170)

### 8.1 spec-07, item 3, um subitem novo (D4)

> - o arquivo pedido que o perfil não extrai (templates, `.js`, `.css`, outras extensões; relatório 06, MAP-O59) vira `FILE_TYPE_NOT_EXTRACTED`, com o caminho nos detalhes; o aviso nasce com o pedido da entrega, porque até aqui nenhuma rota recebe um arquivo (passo 5b, D4);

### 8.2 spec-07, item 3, o subitem dos avisos (D1)

Acrescentar ao fim do subitem "os avisos (`gap` e `cut`, RD-60)…":

> os avisos que `/api/calls` e `/api/used-by` já dão desde o passo 5b (a lista `notices` no topo, com os ids do grafo nos detalhes) ganham aqui o `at_link`, o `at_node` e o `continue_from` do contrato (passo 5b, D1);

### 8.3 spec-07, item 4, ao fim (D5)

> Ao ler as ligações guardadas, o envelope passa a levar também o que as rotas declaram desde o passo 5b: o `MACRO_NOT_EXPANDED`, o `DYNAMIC_ACCESS` e os selos de nó e de ligação. O formato da sugestão gravada muda aqui, uma vez (passo 5b, D5; RD-40).

### 8.4 spec-05, "Divisão", a linha do 5b

> - **5b, as declarações nas rotas:** do A3 ao A5 e os selos de nó e de ligação, em `/api/calls` e `/api/used-by`. **Não muda formato gravado.** Os arquivos não extraídos (A3) e o que o envelope declara ficam para o passo 7 (spec-07, itens 3 e 4).

### 8.5 PLANO, a linha do 5b e a do 7

5b, coluna "O quê":

> Declarar em `/api/calls` e `/api/used-by`, sem mudar formato gravado, o que o Librarian não vê e o que deixou de fora: o conteúdo de macro, o acesso dinâmico, os motivos de "sem ligação" e o `NODE_LIMIT`, numa lista de avisos no topo de cada resposta; os selos de nó e de ligação ligados aqui. A escrita de campo no Python saiu no 5a; os arquivos não extraídos e o envelope, no 7.

5b, coluna das RD: acrescentar "; o que o passo decidiu: RD-162 a RD-NNN" (no fechamento, com as decisões transcritas).

7, coluna "O quê", ao fim:

> ; o envelope leva as declarações e os selos do 5b, e o arquivo pedido que não é extraído vira `FILE_TYPE_NOT_EXTRACTED`.

## 9. O que não fiz

- Nada de commit nem push na Parada 2.
- A `.studio` original não mudou: o portão a conferiu ao fim (seção 3.3). As medições rodaram só em cópias no scratchpad.
- Não regravei a linha de base, não mexi nas fixtures do portão nem nas baterias.
- `docs/plano/00-estado.md` já tem o 5a fechado (pedido no início); a linha do 5b muda no fechamento.

## 10. As conferências pedidas antes do "validado" e o fechamento

### 10.1 Nada gravado mudou [verificado]

Com o binário do 5a (`aea77e7`) e com o do 5b, a mesma cópia da `.studio` gerou um run novo de cada projeto (`POST /api/generate`). Comparei o sha256 do `graph-v2.json` e o de cada arquivo da edition (a lista ordenada `sha256  caminho` de todos os arquivos, e o sha256 dessa lista):

| Projeto | Binário | Run | `graph-v2.json` | Edition |
|---|---|---|---|---|
| Healthchecks | 5a | `20261203-160129` | `9c57d735bc05…` | 576 arquivos, lista `357a5322a645…` |
| Healthchecks | 5b | `20261203-160140` | `9c57d735bc05…` | 576 arquivos, lista `357a5322a645…` |
| Ray tracer | 5a | `20261203-160139` | `fde886be44a1…` | 39 arquivos, lista `44228129be5b…` |
| Ray tracer | 5b | `20261203-160148` | `fde886be44a1…` | 39 arquivos, lista `44228129be5b…` |

**Iguais byte a byte** nos dois projetos. O script e os hashes completos, arquivo por arquivo: [dados/gerados.js](dados/gerados.js), [dados/gerados-5a.json](dados/gerados-5a.json) e [dados/gerados-5b.json](dados/gerados-5b.json).

**A linha do `graph.rs` (+1)** [verificado, `git diff`]: `pub(crate) mod declare;` (`graph.rs:6`), a declaração do módulo novo `graph/declare.rs`. Não muda nada do que o grafo monta.

**Por que o `Reads` do `python.rs` não muda as marcas `INSIDE_LAMBDA` gravadas** [verificado, `git diff`]:
- O `INSIDE_LAMBDA` gravado vem do `anonymous_spans` (`python.rs:109-120`), que antes usava o visitante local `Lambdas` e agora usa o `Reads`.
- O `visit_expr_lambda` e as cinco sobrescritas que entram onde o visitante padrão para são as mesmas, linha por linha: `visit_keyword`, `visit_arguments`, `visit_comprehension`, `visit_withitem` e `visit_match_case`.
- A única sobrescrita nova é o `visit_expr_call` (`python.rs:720`). Ela guarda o acesso dinâmico e termina em `self.generic_visit_expr_call(node)`, que é o que o visitante padrão faz. A ordem e o alcance da visita, portanto, não mudam, e as faixas de lambda saem as mesmas.
- Os dois campos novos ficam fora do grafo: o `dynamic` vai só para o `CallFacts` da carga (`python.rs:205`), e o `anonymous_spans` devolve só `found.lambdas`.
- A tabela acima confere isso nos bytes: o `graph-v2.json` do Healthchecks, que leva as marcas, sai igual.

**Dois comentários deslocados, corrigidos.** Ao conferir o diff, achei dois comentários de documentação que o código novo tinha separado do item a que pertencem:
- o do BOM, que voltou para cima de `fn parse` (`python.rs:766-767`);
- o "Step 2.3c" do `Returns`, que voltou para cima de `struct Returns` (`rust.rs:676-677`).

Só comentários: os bytes gerados não mudam.

### 10.2 A linha da macro depois de um shebang e de um atributo interno [verificado]

Teste novo: `tests/declaracoes_5b.rs:121`, `the_line_of_a_macro_is_the_line_in_the_file_after_a_shebang_or_an_inner_attribute`.
- Os dois arquivos: um Rust que começa com `#!/usr/bin/env rust-script` e outro que começa com `#![allow(dead_code)]`, cada um com `vec![alvo(), 2]` na linha 6.
- O `MACRO_NOT_EXPANDED` sai na linha 6 nos dois, no `/api/calls` de `chama` e no `/api/used-by` de `alvo`.
- O teste também confere que a linha 6 do texto é a do `vec!`.

**A linha sai certa sem correção.** O `syn::parse_file` tira o shebang mas deixa a quebra de linha, e o atributo interno é analisado; em nenhum dos casos as linhas deslocam. O deslocamento em bytes já era somado pelo `offset` (`rust.rs:302-306`). O achado 2 da seção 7 foi corrigido.

### 10.3 Os testes [verificado]

`cargo test --workspace --locked`: **541 passam, 0 falham, 1 ignorado** (532 do 5a + 9 novos em `tests/declaracoes_5b.rs`).

### 10.4 O portão sobre as fontes finais [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json`, sobre as fontes `031f5d0d…` (242 arquivos; os dois comentários e o teste novo mudaram o hash de `ac6fcc48…`): **saída 0, APROVADO, 343 s**. Os 343 s incluem 27 s de compilação, porque as fontes tinham mudado. As mesmas contagens da seção 3.3 (Healthchecks 89, 0, 16, 15, 40, 11; ray tracer 52, 0, 1, 2, 10, 5). **Nenhuma chamada mudou de categoria**, as `occKey` sem colisão, e a `.studio` original inalterada (`cbf718d99cc6…`, `44c30cc5b50d…`). Compilação com 79 avisos. Saída em [dados/portao-final.txt](dados/portao-final.txt).

### 10.5 O fechamento

- **Decisões:** RD-162 a RD-170 em `docs/plano/decisoes.md`; a RD-170 é o passo pequeno das baterias (seção 7, achado 1).
- **Textos da seção 8:** aplicados na spec-07 (itens 3 e 4), na spec-05 ("Divisão") e no PLANO (5b, 7 e a linha nova do passo pequeno das baterias, antes do 5c).
- **`00-estado.md`:** o 5b concluído; o próximo trabalho; "Para acompanhar" (a falha da vista Caminho e o custo de tempo das rotas).
- **`CLAUDE.md`, "Comandos":** as fontes, o portão e os testes.
- **READMEs** (inglês e pt-BR): o 5b como feito na tabela dos passos, e a nota das macros ("desde o passo 5b as rotas declaram cada macro que pode esconder uma").
- **A linha de base não foi regravada.**
