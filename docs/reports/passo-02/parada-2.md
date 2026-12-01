# Passo 2, Parada 2: o catálogo no código

**Data:** 01/12/2026. **Base:** `main` em `4386792`. Nada commitado.
**Decisões aplicadas:** as 13 da Parada 1 ([parada-1.md](parada-1.md), seção 12), registradas como RD-92 a RD-104 em [decisoes.md](../../plano/decisoes.md), mais o nome `TEST_ONLY_CANDIDATE` (RD-98), a condição dos scripts (RD-104) e a decisão da seção 8 (RD-105).
**Marcas:** [verificado] = rodei ou li nesta parada; [leitura] = conclusão minha.

---

## 0. Resumo

- **O catálogo existe no código:** `crates/librarian-core/src/catalog.rs`, 135 identificadores (22 `gap`, 8 `cut`, 66 `refusal`, 4 `adjustment`, 35 `error`), cada um com tipo e frase fixa em inglês; o dado vai em `details`. Junto, os 13 selos, o `Basis`, o `CallKind` e o `RelationKind` [verificado].
- **O schema fecha as duas listas abertas** (RD-95, RD-97): `$defs.CatalogId` vira o enum dos 30 `gap` e `cut`; `$defs.Basis` nasce e o `basis` do veredito aponta para ele. Nada mais mudou no contrato. Um teste confere que o catálogo do código e o do schema são iguais [verificado].
- **Toda mensagem que sai pelas rotas vem do catálogo**: a resposta de erro é `{"error": {id, kind, message, details}}` (RD-93), com o tipo da própria entrada (RD-94).
- **O que está gravado ficou como estava** (RD-92), e mais três textos gravados apareceram na Parada 2 pela regra "um teste de bytes quebrou, o texto volta" (seção 6.2).
- **Testes:** `cargo test --workspace --locked` passa: **530 passam, 0 falham, 1 ignorado** (eram 524; entraram 6) [verificado].
- **Portão:** **APROVADO** e igual à linha de base, com o leitor novo sobre o binário do passo 1 e com o código novo (seção 4). **Baterias:** as 10 passam, 945 verificações (seção 5).
- **Os dois códigos de marca que faltavam** viraram entradas (RD-105, seção 8).

---

## 1. O catálogo e o schema

### 1.1 O código [verificado]

- `crates/librarian-core/src/catalog.rs`: `Kind` (os 5 tipos), `Id` (135, gerado por uma macro com o identificador, o tipo e a frase de cada um: `as_str`, `kind`, `message`, `parse`, `ALL`), `Notice` (a entrada como sai: `id`, `details`; `with`, `caused_by`, `to_json`; `Display` é `ID: frase {details}`; implementa `Error`, então vai em qualquer `Box<dyn Error>`), `notice_of` e `notice_for` (um erro de fora do catálogo vira `INTERNAL_ERROR` com `details.cause`), e as listas fechadas `Seal` (13), `Basis` (5), `CallKind` (3), `RelationKind` (4).
- `crates/librarian-core/src/lib.rs:58` liga o módulo; `crates/librarian-core/Cargo.toml` ganha o `serde_json`. O `llm-engine`, o `evidence` e o `studio` passam a depender do `core` por caminho (RD-99). O `Cargo.lock` mudou em 4 linhas, sem baixar nada (`cargo build --offline`).
- As frases são as da Parada 1, seção 3, mais `TEST_ONLY_CANDIDATE` (RD-98), frases para os 9 códigos de `package.rs`, que a Parada 1 listava sem frase, e `PACKAGE_NOT_PERSISTED` e `SELECTION_NOT_PERSISTED` (RD-105).

### 1.2 O schema [verificado]

`docs/plano/contrato/delivery-v0.schema.json` e a cópia em `docs/plano/desenho.md`, seção 10:
- `$defs.CatalogId`: de `pattern` para `enum` com 30 valores; a descrição deixa de citar `refusal` (RD-60, RD-97).
- `$defs.Basis` novo (`name`, `receiver`, `type`, `import`, `scope`); `verdict.basis` passa a `{"$ref": "#/$defs/Basis"}` (RD-95).
- Os dois exemplos do contrato continuam válidos: usam `basis` `name` e `type` e nenhum motivo fora da lista [leitura: conferido pelos valores, sem rodar um validador de schema, que não está instalado].

### 1.3 Os testes do catálogo [verificado]

`crates/librarian-core/tests/catalog.rs` (5 testes): os `gap` e `cut` do código são o `CatalogId` do schema; `Seal`, `Basis`, `CallKind` e `RelationKind` são os do schema, e o `basis` do veredito aponta para `Basis`; cada identificador tem uma frase, em uma linha, sem `{`, em ASCII, e o total é 135; o `RELATION_KIND_NOT_COMPUTED` é `cut`, como o schema exige; a entrada sai com tipo, frase e detalhes.
`crates/librarian-llm-engine/tests/claims.rs`, `every_check_code_is_a_refusal_of_the_catalog`: os 44 códigos da conferência saem como recusa do catálogo, e só os 4 de permissão levam `details` (RD-104).
**O `call_kind`** (RD-74): o `Answer::relation` passa a devolver `CallKind` (`crates/librarian-ingest/src/graph/v2.rs:393-401`), e o `relation` do `/api/calls` sai com os mesmos bytes (`as_str`).

---

## 2. O que mudou, por crate (RD-91)

- **`librarian-core`:** o catálogo (seção 1) e o `serde_json`.
- **`librarian-ingest`:**
  - o `reason` do `/api/calls` do catálogo (`graph/v2.rs:432-433`, `:549`; RD-96); o `basis` pelo `Basis` (`resolve.rs`, `How::basis`; RD-95);
  - o `type_rule` em inglês (`extractors/rust.rs`, `python_types.rs`, `resolve.rs`; RD-103);
  - erros pelo catálogo em `lib.rs`, `cli.rs`, `search.rs`, `graph.rs`, `graph/uses.rs`, `owner.rs:137`, `envelope.rs:174`, `inventory.rs:350-361`, `prepare.rs`; o `check_quote` (`prepare.rs:565-571`) devolve o motivo como dado (`{check, path, start_line, end_line}`);
  - textos não gravados em inglês: as notas do envelope (`envelope.rs:521-555`), o inventário (`inventory.rs:270-276`, `:326-327`, `:710-776`), os motivos da seleção (`evidence.rs:2630-3034`, que já tinha o resto em inglês);
  - os valores gravados do ciclo da lacuna: `gap_cycle::resolve`, `gap_name`, `server_gap` (`evidence.rs:204`, `:225`, `:842`, `:848`; RD-101).
- **`librarian-evidence`:** as conferências H1 a H3 viram `PACKAGE_CHECK_FAILED` com `details.level` (`integrity`, `sources`, `rebuild`) e `details.check` (`check.rs`, `Level`, `refuse`, `level_of`; RD-102); o módulo `lacuna` vira `gap_cycle` (RD-101); os códigos de `package.rs` em `UPPER_SNAKE` (`acervo_unreadable` → `FACTS_UNREADABLE`); `suggestion.rs` e `selection.rs` em inglês.
- **`librarian-graph-engine`:** o tipo de erro passa de `String` a `Notice` (`DOSSIER_INVALID`, `CAPTURE_CHECK_FAILED`, `SOURCE_CHANGED`, `WRITE_FAILED`) em `graph_engine.rs`, `capture.rs`, `filesystem.rs`, `nature.rs`, `bundle.rs`; o relatório da captura e o escopo da conferência da captura em inglês (RD-64); `BIBLIOTECARIO_METRICS` → `LIBRARIAN_METRICS` (`metrics.rs`; RD-104). O exemplo `examples/export.rs` e o `examples/maintenance` (fora de `crates/`) só se ajustam ao tipo novo.
- **`librarian-llm-engine`:** o `Issue` ganha `details` opcional e o código sai do catálogo (`claims.rs`, `Issue::new`; RD-104); os erros de contexto viram `CLAIMS_CONTEXT_INVALID` (`claims.rs`, `claims/location.rs`).
- **`librarian-studio`:**
  - a resposta de erro (`http.rs`, `Response::error`; `main.rs`, `notice_for`); erros e recusas de `main.rs`, `http.rs`, `store.rs`, `facts.rs`, `claims.rs`, `lexicon.rs` pelo catálogo;
  - o `store.rs:656` (antes `starts_with("H2:")`) decide pelo `details.level` (`librarian_evidence::check::level_of`); o "H3: " montado (`store.rs:1065`) vira o `level` da entrada; o `/api/evidence` dá o `why` de cada conferência como entrada (objeto); os campos `h1` a `h4` ficam (RD-102);
  - as notas do léxico e o motivo de um fato não vigente passam a dado (`{check, word}`, `{check, path, …}`, `{check: "revoked", at, note}`);
  - o código sem rota traduzido no lugar (`questions.rs`, `execution.rs`, `instrument.rs`, `ladder.rs`; RD-100); o módulo `lacuna` vira `gap_cycle` (RD-101); a chave padrão `projeto` → `project` (RD-104) e, acrescentado pela sessão, o rótulo da pasta do usuário → o código `home`, que a página traduz; as saídas de início do processo em inglês (`main.rs:44-77`).
- **A página** (`crates/librarian-studio/web/index.html`): seção 3.

---

## 3. A página [verificado]

Uma tabela por identificador e uma função (`CATALOG_PT`, `catalogText`, `issueKey`, `checkText`, junto da tabela `ISSUES`), usadas por todo lugar que mostra o que o servidor disse:
- o erro de uma rota (`api`, `new Error(catalogText(data.error))`), aceitando também `error` em texto, como a `tela-estado` o serve (`tela-estado.js:35`);
- as recusas da conferência (`ISSUES[issueKey(i)]`: o código em minúsculas, a permissão pelo `details.permission`), com as duas que não tinham texto (`edits_unbalanced`, `text_line_lacks_named_code`; MAP-O91);
- o `reason` do `/api/calls` e as chaves `path.unresolved.*` em `UPPER_SNAKE` (RD-96); o `basis` `name` no lugar de `graph_edge`;
- o `why` das conferências do `/api/evidence`, o motivo de um fato, as notas e o erro do léxico, o rótulo `home` do seletor de pasta;
- `serverText` agora traduz nos dois sentidos: o inglês fixo que o servidor passou a mandar (o `LIMITS` dos fatos, o `verified` da geração, a nota "No baseline") para o português, e o português que ficou gravado (RD-92) para o inglês.
- Conferido: os 3 blocos `<script>` compilam (`new Function`). A interação é conferida pelas baterias (seção 5).

---

## 4. O portão de precisão

**O leitor** (RD-96): `tools/precisao/lib.js` ganha `reasonOf` e `readCalls`, que traduzem o `unresolved[].reason` do `/api/calls` de volta aos nomes de antes; `portao.js` (a leitura de `:93-105` e o invólucro que guarda as respostas para a invariante, `:217-221`), `estrato-unique.js:88` e `gabarito/librarian.js:78` passam por ele. A tradução é idempotente [verificado: `readCalls` duas vezes dá o mesmo]. A linha de base e as fixtures não mudaram.

**Prova 1, só o leitor** [verificado]: o portão com o leitor novo sobre o binário de antes, compilado do `HEAD` (`4386792`) numa cópia de trabalho à parte (`git worktree`, `cargo build --release --locked`), com `--bin` apontando para ele: **APROVADO**, saída 0. A comparação campo a campo do `resultado.json` com `tools/precisao/linha-de-base.json` só acha `binario`, `quando`, `projetos.hc.run_novo` e `projetos.rt.run_novo`, como no passo 1. A tabela não muda nada quando o nome é o antigo.

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --bin <cópia do HEAD>/target/release --saida <scratchpad>/portao-leitor-binario-antigo`

**Prova 2, o código novo** [verificado]: `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --saida <scratchpad>/portao-passo2`: **APROVADO**, saída 0; o binário compilado na hora, fontes `2102d3682bda747c8047a2cb826a026055dc1aab39aa48937d8902145e9299a3` (241 arquivos; eram 239 com `1d715027…`: entraram `catalog.rs` e `tests/catalog.rs`). A mesma comparação acha só os mesmos 4 campos: **as ligações não mudaram** (amostras, população, Parte C, invariante do `used_by`, fatos e níveis iguais). As editions antigas passam no `verify-graph`. `--gravar-base` não foi usado; proponho não regravar.

**Prova 3, as fontes finais** [verificado]: depois da RD-105 (os dois códigos de marca, `store.rs` e o catálogo), `cargo test --workspace --locked` de novo (530 passam, 0 falham, 1 ignorado) e o portão de novo (`--saida <scratchpad>/portao-passo2-final`): **APROVADO**, saída 0, fontes `5ac2085fc44b8698a161a7db7ec69a19e0bc58936cef0e0a0ee37c58596014da` (241 arquivos), de novo só com `binario`, `quando` e os dois `run_novo` diferentes. As baterias não rodaram de novo: a mudança é o valor gravado na marca quando a gravação falha (caminho que nenhuma bateria percorre) e duas linhas na tabela `CATALOG_PT` da página.

---

## 5. As baterias

**O que mudou nelas** (só o valor esperado; o número de verificações é o mesmo) [verificado]:
- `basis`: `graph_edge` → `receiver` onde a resolução é `receiver`, `name` nas outras (2.1, 2.2, 2.3, 2.3b, 2.4a);
- `type_rule`: `construtor`, `propriedade`, `classe` → `constructor`, `property`, `class` (2.4c, 2.4d-0);
- `reason === 'NO_CANDIDATE_IN_PROJECT'` e a chave `path.unresolved.why.NO_CANDIDATE_IN_PROJECT` (2.2); `count('NODE_LIMIT')` (g3).

**Rodadas** [verificado]: uma rodada isolada de cada (`bash docs/reports/baterias/dados/rodadas.sh <pasta> 1 2.1 2.2 2.3 2.3b 2.4a 2.4c 2.4d-0 2.4d g3 tela-estado`), sobre o binário da prova 2: **as 10 passam inteiras**, 945 verificações, 0 falhas, 0 novas tentativas por CDN: 2.1 51, 2.2 56, 2.3 84, 2.3b 102, 2.4a 88, 2.4c 193, 2.4d-0 240, 2.4d 71, g3 14, `tela-estado` 46 (com a linha "pulada" da Parte B aposentada, como no passo 1). Cerca de 13 minutos.

---

## 6. O `grep` de português do critério de pronto

### 6.1 Os scripts (RD-104) [verificado]

Em `docs/reports/passo-02/dados/`, rodados da raiz do repositório:
- `node docs/reports/passo-02/dados/lits.js . <saida.json> [<commit>]`: os literais de texto e código dos `.rs` de `crates/` sem os testes, com a língua estimada (o método do relatório 09). Sem o commit, lê a pasta; com ele, o commit.
- `node docs/reports/passo-02/dados/cruza.js <saida-do-lits.json> <raiz> <arquivo>...`: procura em cada arquivo (bateria, teste) os pedaços fixos (12 caracteres ou mais) dos textos do back-end e uma lista de códigos.
- `node docs/reports/passo-02/dados/issues.js crates/librarian-studio/web/index.html`: os textos da página para as recusas da conferência e quantos códigos têm texto (hoje 44 de 44).

### 6.2 O que sobra [verificado: `lits.js` sobre a pasta]

1.649 literais (560 textos: 80 marcados português, 125 misturados, 262 inglês, 93 sem marcador); eram 815 textos no começo do passo. Os misturados são, na maioria, inglês com "no" ou "de" (o marcador é palavra; *o método não distingue*). O português que sobra, todo justificado:

| Onde | O quê | Por quê |
|---|---|---|
| `ingest/src/extractors/mod.rs` | textos de escopo dos perfis (em inglês; marcados por palavras) | manifesto da edition (parada-1, seção 2.2) |
| `llm-engine/src/claims.rs`, `claims/english.rs`, `edits.rs`, `location.rs`, `patch.rs`, `text.rs`; `graph_engine.rs:245-248` | as instruções ao modelo | RD-82 |
| `ingest/src/prepare.rs` (frases das fichas, limites do bundle, explicações dos acréscimos) | gravados no bundle e no query | RD-92 |
| `graph_engine.rs` (escopos), `graph_engine/nature.rs:22-24`, `graph_engine/bundle.rs:67-72` | gravados no bundle e no `origin.json` (14 arquivos da `.studio` e 2 fixtures para o `bundle.rs`) | RD-92 |
| `studio/src/claims.rs:12`; `studio/src/facts.rs:22` | o escopo do contexto de claims; a autoria do fato | gravados (RD-92) |
| `ingest/src/inventory.rs:64` | as descrições das regras embutidas | gravadas no registro da sugestão (achado da Parada 2) |
| `ingest/src/owner.rs:298` | a nota do dono | limite do bundle, classificado pelo texto no pacote (achado da Parada 2: o teste `every_producer_of_limits_has_its_input_rule_class_and_provenance` quebrou e o texto voltou) |
| `studio/src/instrument.rs:58-59`, `:139-153`, `:334-340`, `:429-435`; `studio/src/execution.rs:39` | limites e motivos da medição; o `LIMITS` da execução | gravados no registro da sugestão e nas execuções do `evidence-v1`, que o H4 refaz (achado da Parada 2) |
| `studio/src/lexicon.rs:49-66` | as instruções do pedido manual do léxico | a mesma razão da RD-82 (escolhidas pelo `language`) |
| `ingest/src/search.rs:20` | as stop words embutidas | dado |
| `studio/src/main.rs:260`, `:266`; `store.rs:910` | só de teste (`#[cfg(test)]`, perfil de teste) | fora do que sai |
| a palavra `LACUNA` do formato da resposta | `claims.rs` | RD-92, R5 da Parada 1 |

**Fora do catálogo, ainda em minúsculas:** os códigos de ajuste (`citation_range_from_quote` e os outros três; gravados em 21 arquivos da `.studio`; entram no resultado no passo 5, parada-1, seção 3.4), os códigos do envelope e o `no_lexical_evidence` (gravados, RD-92) e nada mais.

---

## 7. Testes [verificado]

`cargo test --workspace --locked`: **saída 0; 530 passam, 0 falham, 1 ignorado.** Entraram 6 (os 5 de `crates/librarian-core/tests/catalog.rs` e `every_check_code_is_a_refusal_of_the_catalog`).

**O que mudou nos testes:** só o que eles fixavam como texto ou código:
- os códigos (`reason`, `basis`, `type_rule`, os códigos de claims em `UPPER_SNAKE`, os valores do ciclo da lacuna) em `ingest/tests` (`g3`, `resolve`, `resolve_forma`, `calls`, `usos_2_4d`, `tipos_2_3a`, `retorno_2_3c`, `heranca_2_4b`, `despacho_2_4c`, `classe_nome_2_4d0`, `agnostic`) e em `llm-engine/tests/claims.rs` (o ajudante `codes` mostra a permissão como `PERMISSION_NOT_GRANTED:<permissão>`);
- as frases traduzidas (`ingest/tests/agnostic.rs`, `envelope.rs`, `inventory.rs`, `prepare.rs`, `g6d.rs`; `graph-engine/tests/content.rs`, `public_pipeline.rs` e o módulo de testes do `capture.rs`; `studio/src/ladder.rs` e o módulo de testes do `store.rs`), que passam a conferir o identificador e o `check`;
- no `store.rs`, um ajudante `brief` resume a entrada como "nível: check: parte: causa" (ex.: `integrity: package_not_the_marked_one`, `sources: units: TextDiffers …`, `rebuild: package_differs: query`), e as tabelas de casos do H1 a H3 passaram a esse resumo; cada caso continua conferido.
- **Sem mudança e passando:** as fixtures `legacy-v0.1` (`legacy_exports.rs`), os bytes fixados do `evidence-v1` (`store.rs` e `evidence/tests/independence.rs`), o golden do registro da sugestão: os bytes gravados não mudaram.

---

## 8. Decidido na Parada 2, e achados

- **Dois códigos de marca sem entrada no catálogo** [verificado]: quando o pacote ou o registro da seleção não podem ser gravados, a marca da pergunta grava `{"error": "persistence_failed"}` ou `{"error": "selection_persistence_failed"}` (`crates/librarian-studio/src/store.rs:923-924`, `:1613-1615`), e a recusa sai como `PACKAGE_MISSING` com esse `code`. Os outros 9 códigos de marca são os de `package.rs`, que viraram entradas. A Parada 1 não os listou (o método só lia `package.rs`). **Decidido (RD-105, opção A com a regra da RD-92):** duas entradas `error`, `PACKAGE_NOT_PERSISTED` e `SELECTION_NOT_PERSISTED`; o v0 não muda.
  - **O grep** [verificado, só leitura]: `git grep -l -F` nos arquivos de teste que não são `.rs` (as fixtures) e `grep -rl -F` na `.studio/projects`, por `persistence_failed` e `selection_persistence_failed`: **0 arquivos** nos dois lugares; só o `store.rs` os escrevia. Também não há marca com `"error"` em nenhum `question.json` da `.studio` (`grep -rhoE` por `"error": "…"`: nenhuma). Então foram trocados já (`store.rs:923-924`, `:1613-1615`, e os testes que os fixavam).
  - **O que o grep não pega:** um registro fora destas duas pastas (outra `.studio`, um backup como `C:Userseatllibrarian-backups`, a `.studio` de outra máquina) e um valor que não esteja escrito por extenso (num arquivo comprimido, ou só pelo hash, como o pacote guarda os artefatos). Uma marca gravada com o nome antigo seria lida como hoje: o `check.rs` só a repassa em `details.code` da recusa `PACKAGE_MISSING`, sem conferir o valor.
- **A `tela-estado` depois da RD-105** [verificado]: `node tools/precisao/telas.js --so tela-estado`, sobre o binário das fontes finais `5ac2085f…`: **ok**, 46 verificações, 46 passam, 0 falham, a linha "pulada" da Parte B aposentada, 0 novas tentativas por CDN, 7 s. Ela abre a página que mudou (as duas linhas novas da `CATALOG_PT`).
- **Os READMEs dos crates** citam o nome antigo do módulo (`crates/librarian-evidence/README.md:41`, `lacuna.rs`, `lacuna_names`) e o valor `server_lacuna` (`crates/librarian-studio/README.md:44`). Pela RD-91, a documentação fica para depois do passo 8; não mexi. Se confundir, é uma linha em cada.
- **O `git mv`** dos dois módulos do ciclo da lacuna deixou os renomes no índice (não é commit).
- **O `estrato-unique.js`** imprime o `type_rule` em inglês daqui em diante; a fixture dele (`tools/precisao/fixtures/estrato-unique.json`) tem os nomes antigos dentro das frases, e não muda (RD-57).
- **O status HTTP** de cada erro ficou o de antes (quase tudo 400); um status por identificador é melhora, não tradução.

---

## 9. A `.studio` original

Não mudou [verificado]: as duas rodadas do portão trabalharam sobre cópias e conferem a original antes e depois (`studio_original`, sem falha). Nesta parada a original só foi lida (`grep`).

---

## 10. Os documentos do fechamento

- `docs/plano/decisoes.md`: RD-92 a RD-104 (as decisões 1 a 13 da Parada 1, na ordem) e o título com a faixa nova.
- `docs/plano/spec-02-ingles-e-catalogo.md`: a seção "Fechamento".
- `docs/plano/spec-05-lacunas-e-selos.md`: o item 10 (o que o passo 2 deixou gravado passa ao catálogo no passo 5).
- `docs/plano/spec-04-marca-de-teste-e-unique.md` e `spec-04b-tipo-escrito.md`: os motivos com nome (`TEST_ONLY_CANDIDATE`, `SINGLE_SAME_NAME_CANDIDATE`, `RECEIVER_TYPE_NOT_WRITTEN`).
- `docs/plano/contrato/delivery-v0.schema.json` e `docs/plano/desenho.md`, seção 10: as duas listas fechadas.
- `README.md` e `README.pt-BR.md`: o passo 2 "feito" na tabela (RD-90).
- `docs/plano/00-estado.md`: o passo 2 fechado; o próximo é o passo 3.
- `CLAUDE.md`: a faixa de RD e a tabela de comandos (fontes `5ac2085f…`, 241 arquivos; o portão; os testes).
- `docs/plano/PLANO.md`: a faixa de RD.

---

## 11. O que validar

1. O catálogo no código (`crates/librarian-core/src/catalog.rs`) e o teste contra o schema (`crates/librarian-core/tests/catalog.rs`).
2. O schema: `$defs.CatalogId` e `$defs.Basis` em `docs/plano/contrato/delivery-v0.schema.json`.
3. Uma resposta de erro de rota (ex.: `GET /api/turns?key=x&run=y` dá `{"error": {"id": "NOT_FOUND", …}}`).
4. O resto de português justificado (seção 6.2).
5. A decisão da seção 8 (os dois códigos de marca).
6. O portão e as baterias (seções 4 e 5).
