# Passo 3, Parada 2: o código dos ids

**Data:** 01/12/2026 (rodadas até 02/12/2026, UTC). **Spec:** [spec-03-ids.md](../../plano/spec-03-ids.md). **Decisões:** RD-106 a RD-119 (Parada 1, validada pelo usuário com cinco condições).

**Marcas:** [verificado] = lido no código ou executado; [leitura] = conclusão minha, não conferida por execução.

**A `.studio` original não mudou** [verificado, `hashProject` de `tools/precisao/lib.js` depois de todas as rodadas]: `healthchecks-25597e41` 932 arquivos, `61cd25c1…`; `renderer-9b78f3a9` 42 arquivos, `612cdbf6…`. O ensaio da migração rodou numa cópia (seção 6).

---

## 1. O que mudou, por crate (RD-91)

| Crate | O que mudou |
|---|---|
| `librarian-core` | uma entrada nova no catálogo: `PROJECT_KEY_TAKEN` (tipo `error`; `src/catalog.rs:201`). O teste que conta as entradas passa de 135 para 136 (`tests/catalog.rs:50`). O contrato não muda |
| `librarian-ingest` | o módulo novo `src/identity.rs` (a regra, com 4 testes); o perfil v10 e a versão 2 do formato (`src/lib.rs:59`, `:141-145`, `:393`, `:448`; `src/extractors/mod.rs:440-505`, `:511-519`); os descritores no extrator Rust (`src/extractors/rust.rs:270-305`, `:340-358`) e no Python (`src/extractors/python.rs:849-870`); os trechos de lambda e closure (`rust.rs:202`, `python.rs:88`); a identidade da ocorrência e as marcas no grafo (`src/graph.rs:21-46`, `:154`, `:185-232`; `src/graph/v2.rs`); o teste novo `tests/ids_3.rs` (5 testes) |
| `librarian-studio` | a chave escolhida ao abrir (`src/store.rs:280-335`, `git_url` em `:1546`); a rota manda a chave (`src/main.rs:117-120`); a página pede a chave numa pasta nova (`web/index.html:2960-2971`, textos em `:788-790`, a tradução do erro em `:5704`); um teste novo da chave e uma chave por teste nos testes que já existiam (`store.rs:1804-1849`) |
| `librarian-evidence`, `librarian-graph-engine`, `librarian-llm-engine` | nada |

**Fora de `crates/`:**
- `tools/precisao/lib.js`: a conferência das `occKey` (`occKeyIdentities`, `:94-128`); o `h` saiu do `pool` (só o `amostra.js` o lia);
- `tools/precisao/portao.js`: a conferência no relatório e na regra do portão (`:268`, `:333`, `:438-444`); a chave dos projetos sintéticos (`:114-115`); a opção `--refs` (`:473-476`), usada no ensaio;
- `tools/precisao/amostra.js:4-12`, `:36`: o sorteio por `sha256(semente|occKey)` (RD-119);
- `tools/precisao/README.md`: a opção `--refs`;
- `docs/reports/piloto-1b/dados/g3/tela-g3.js:63-64`: a bateria `g3` abre uma pasta nova e passa a mandar a chave;
- `docs/reports/passo-03/dados/`: `confere-v10.js` e as saídas `confere-v10-rt.txt`, `confere-v10-hc.txt`; `migrar-chaves.js` (o script da migração).

**Documentação** (condições da validação da Parada 1):
- `docs/plano/decisoes.md`: RD-106 a RD-119 (D1 a D14);
- RD-109: o exemplo corrigido em `desenho.md:22`, `:47`; `spec-03-ids.md:28`, `:36`; `spec-00-preparacao.md:34` (nota, o passo está fechado); `contrato/exemplos/hc-76…json`, `vec-len…json` e `LEIAME.md`. O schema não mudou;
- RD-113: o item 8 da `spec-04` e a contagem na previsão da Parada 1 dela;
- RD-111 e RD-114: as duas linhas da `spec-06` (o visto sem a chave do projeto; a marca de ordem como risco a medir);
- `parada-1.md`, risco 9: as strings guardam os espaços.

---

## 2. A regra no código

### 2.1 O formato (RD-112) [verificado]

- **Perfil v10** (`EXTRACTOR_V10`, `librarian-ingest/0.10.0;…;rust-structural-v8;python-structural-v6`), com os textos de escopo **do v9, os mesmos bytes**. Os textos do v9 viraram constantes (`V9_LIMITS`, `V9_SEARCH_LIMITS`, `V9_SKIPPED_DIRS`, `mod.rs:440-469`), que os dois perfis usam. O `graph_version` do v10 é `rust-python-syntax-graph-v7`. Os textos do v9 não mudaram: o portão confere as editions antigas pelo `verify-graph`, e elas passam (seção 5).
- **`schema_version`:** 2 no v10, 1 nos outros (`mod.rs:516-519`). O `load` confere a versão do perfil da edition (`lib.rs:448`). Uma edition v10 com `schema_version` 1 é recusada (teste `identities_only_in_the_v10_profile`).
- **Os campos novos** são opcionais e ficam fora do JSON quando ausentes:
  - no símbolo: `identity` (os descritores, sem `librarian <linguagem> <projeto> .`; RD-111) e `order_dependent`;
  - no nó do grafo: `identity`, `occurrence` (`owner`, `callee_text`, `order`), `order_dependent` e `inside_lambda`.
  - No v9 nada disso aparece: o teste lê o `symbols.jsonl` e o grafo e não acha os nomes.
- **O id inteiro** é montado com `identity::full(linguagem, chave, descritores)` (`identity.rs:10-12`). Nenhuma rota o entrega ainda: isso é do passo 7 (contrato).

### 2.2 Os descritores [verificado, `tests/ids_3.rs` e `confere-v10-*.txt`]

Rust (RD-106 a RD-108) e Python (RD-109, RD-110), como a Parada 1 escreveu. Os exemplos que o teste fixa:

| Caso | Identidade (descritores) |
|---|---|
| `impl ops::Mul for Matrix<4>` | `` matrix/impl#[`Matrix<4>`][`Mul<Self>`]mul(). `` |
| `impl ops::Mul<Tuple> for Matrix<4>` | `` matrix/impl#[`Matrix<4>`][`Mul<Tuple>`]mul(). `` |
| `impl Equivalence<Matrix<4>> for Matrix<4>` | `` matrix/impl#[`Matrix<4>`][`Equivalence<Self>`]equivalent(). `` |
| dois `impl Tuple` | `matrix/impl#[Tuple]` e `matrix/impl#[Tuple](+1)`, marcados; os métodos sem ordem (`matrix/impl#[Tuple]new().`) |
| função dentro de função | `matrix/inner().` |
| dois binários e um teste de integração | `` `src/bin/a.rs`/main(). ``, `` `src/bin/b.rs`/main(). ``, `` `tests/equivalence_boundary.rs`/accepts_equal_values(). `` |
| classe, método, variável de módulo, função aninhada | `` `hc.api.models`/Check# ``, `` …/Check#ping(). ``, `` …/TIMEOUT. ``, `` …/views().helper(). `` |
| property com setter | `` …/Check#status(). `` e `` …/Check#status(setter). `` |
| dois `@overload` e a implementação | `` …/envsecret(). ``, `(+1)`, `(+2)`, os três marcados |

**Nos dois projetos reais** (editions v10 geradas numa pasta temporária, a partir dos commits congelados):

| | Ray tracer | Healthchecks |
|---|---|---|
| Símbolos; sem identidade; identidades repetidas | 819; 0; 0 | 4.718; 0; 0 |
| Marcados pela ordem | 2 (`src/tuple.rs:12`, `:118`) | 3 (`hc/settings.py:41`, `:45`, `:49`) |
| Contra o índice SCIP do rust-analyzer | **692 iguais, 0 diferentes**; 127 sem definição própria no índice (os mesmos da Parada 1) | não se aplica (RD-66) |
| Contra a conta da Parada 1 | 819 de 819 | 4.718 de 4.718 |

A comparação com a Parada 1 reescreve duas formas que mudaram depois da conta: o módulo Python escapado inteiro (RD-109), e não pedaço a pedaço, e a ordem do `impl` fora do colchete.

### 2.3 A ocorrência (RD-114) [verificado]

| | Ray tracer | Healthchecks |
|---|---|---|
| Ocorrências; chamadas | 7.854; 2.545 | 61.590; 16.239 (o v8 dos runs de referência tinha 56.131; o v9 acrescentou ocorrências, como os `receiver_type`) |
| Sem identidade; identidades repetidas | 0; 0 | 0; 0 |
| Chamadas com a marca de ordem | 1.056 (41,5 %) | 3.855 (23,7 %) |
| Dentro de lambda ou closure (ocorrências; chamadas) | 142; 95 | 7; 3 |
| Contra a conta da Parada 1 | 7.823 iguais; 31 diferem só por espaço dentro de string | 56.101 iguais; 29 só por espaço dentro de string; **1 outra** |

- **A "outra" é o seu caso da D9:** em `hc/lib/html.py`, `TextOnlyParser#get_text()` chama `"".join` e `" ".join`. A conta da Parada 1 juntava as duas (a segunda com ordem 2); agora são `callee_text` diferentes, cada uma com ordem 1.
- **O teste da condição 1** (`identity.rs`, `callee_text_keeps_strings_and_comments`): `"".join` ≠ `" ".join` e `", ".join` ≠ `",".join`. Também cobre a string tripla do Python, o comentário (`#`, `//`, `/* */`, que ficam como escritos), a string crua do Rust (`r#"a ( b"#`), o char `'('` e a quebra de linha numa cadeia. Fora da chamada (laço, acesso), cada sequência de espaços vira um espaço só.
- **A chamada dentro de uma variável do módulo** tem a variável como dono (RD-113): `` `hc.api.models`/TIMEOUT. `` → `int`, ordem 1 (teste). A regra do dono-módulo está em `identity::module` e testada (`` `hc.api.urls`/ ``, `crate/`, `world/`, `` `src/bin/cena_video.rs`/ ``). A entrada dessas chamadas no grafo é do passo 4 (spec-04, item 8).
- **A lambda no Python:** o visitante do `rustpython-ast` não desce no valor de um argumento nomeado (`generic_visit_keyword` é vazio, como também o dos argumentos, da compreensão, do `with` e do `case`; `rustpython-ast-0.4.0/src/gen/visitor.rs:713-756`) [verificado]. Sem isso, `key=lambda …` não era visto. O coletor de lambdas desce nesses cinco (`python.rs:88-135`).
- **Só no perfil v10 (RD-92)** [verificado]: o coletor é uma estrutura nova (`Lambdas`, dentro de `anonymous_spans`), e não o visitante dos perfis antigos. Os visitantes dos perfis antigos não mudaram o que visitam: o `visit_keyword` do `Walker` (símbolos e ocorrências, `python.rs:1251`) e o do `Scopes` (os fatos da regra, `:683`) estão como estavam (`git diff`: no `Walker` só entram o campo `ids`, falso fora do v10, `:725-726`, e a identidade no `declare_in`, `None` fora do v10, `:849-868`). O `anonymous_spans` devolve vazio fora do v10 (`python.rs:89-91`; no Rust, fora do v10, `rust.rs:203-205`). E o grafo só o chama no v10 (`graph.rs:153-155`, `registry.identities()`). Conferido por execução: o teste `identities_only_in_the_v10_profile` gera o v9 e não acha `identity`, `order_dependent` nem `inside_lambda` nos registros nem no grafo; o `v1_regression.rs` reproduz byte a byte as fixtures do v1; e o portão passa as editions v8 dos runs de referência pelo `verify-graph`, que refaz a extração e o grafo e compara (seção 5).

### 2.4 O critério "uma linha no topo" [verificado, `a_line_on_top_changes_the_proof_and_not_the_identity`]

Com uma linha de comentário acrescentada no topo de `src/matrix.rs` e de `hc/api/models.py`:
- os ids de prova dos símbolos dos dois arquivos mudam;
- as identidades de todos os símbolos ficam iguais;
- as de todas as ocorrências também (dono, texto chamado, ordem e as marcas).

---

## 3. A chave do projeto (RD-48, RD-116) [verificado]

- `Store::open(root, key)` (`store.rs:286-317`):
  - **Pasta que já tem projeto:** abre o que existe, com ou sem chave. A busca compara, sem diferença de maiúsculas, o `root` do `project.json` e a pasta de onde o projeto foi aberto (`origin.json`) (`project_of`, `:319-335`).
  - **Pasta nova sem chave:** recusa `INVALID_REQUEST`, `check: project_key_required`, com `suggested` = o nome da pasta.
  - **Chave fora da regra** (`^[a-z0-9-]{1,40}$`): `INVALID_REQUEST`, `check: project_key_invalid`.
  - **Chave em uso:** `PROJECT_KEY_TAKEN`. O `create_dir` falha se a pasta já existe, então não há como duas aberturas dividirem a mesma chave.
  - **Origem:** grava `origin.json` com `opened`, `git_url` (de `git remote get-url origin`) e `recorded_at`.
- **A página:** a primeira tentativa manda só a pasta. Se a resposta é `project_key_required`, ela pergunta a chave já preenchida e tenta de novo; cancelar não abre nada.
- **Teste:** `the_key_of_a_project_is_chosen_checked_and_unique`.

**Achado da parada (não previsto):** a cópia de trabalho das medições fica fora da `.studio`, em `%TEMP%\librarian-copies\<chave>\…` (`crates/librarian-studio/src/execution.rs:444`, `:602-606`). Antes a chave levava o hash da pasta e era única por máquina; com a chave escolhida, duas instalações com o mesmo nome de projeto dividiriam a cópia.
- Os testes do studio que medem passaram a falhar quando rodavam juntos (44 falhas, "This copy already has another change applied"). Agora cada teste usa uma chave própria (`test_key`, `store.rs:1804-1808`). Com isso, os 44 voltam a passar.
- O código da execução é do Medir, sem rota desde o passo 1 e congelado (RD-27, RD-81). Não mexi nele. Fica registrado em `docs/plano/PLANO.md`, "Depois do passo 8", na linha dos agentes (pedido do usuário na validação da Parada 2).

---

## 4. Testes [verificado]

`cargo test --workspace --locked`: **saída 0; 540 passam, 0 falham, 1 ignorado** (eram 530):
- os 10 novos são os 4 de `identity.rs`, os 5 de `tests/ids_3.rs` e o da chave no studio;
- nenhum teste de bytes fixados quebrou: os `tests/fixtures/v1/` (o `v1_regression.rs`, RD-118, sem mudança), os pacotes congelados de `tests/evidence-fixtures/` e o `graph_v2.rs`;
- os testes já existentes que mudaram: as 30 chamadas de `store.open` nos testes do studio ganharam a chave, e o total do catálogo passou a 136.

---

## 5. O portão de precisão [verificado]

| Rodada | Comando | Resultado |
|---|---|---|
| sobre a `.studio` original | `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --saida C:/Users/beatl/librarian-gabaritos/passo-03/portao-original` | saída 0, **APROVADO**. Fontes `cd9908f0…` (243 arquivos). Contra a linha de base, o `resultado.json` só difere em `run_novo` (os dois), `binario`, `quando` e no campo novo `ocorrencias` |
| sobre o ensaio migrado (seção 6) | o mesmo, com `--studio C:/Users/beatl/librarian-gabaritos/passo-03/ensaio/.studio --refs hc=healthchecks/20261118-061046,rt=raytracer/20261118-020654 --saida …/portao-ensaio` | saída 0, **APROVADO**. Contra a rodada da original, só mudam as chaves (`editions[].projeto`, `studio_original`), os ids dos runs e a data |

**A conferência das `occKey`** (no relatório do portão, seção "Identidades das ocorrências das fixtures"):

| Projeto | Fixture | Entradas | `occKey` distintas | Fora de uma chamada só | Sem identidade | Colisões | `occKey` repetida na fixture |
|---|---|---|---|---|---|---|---|
| Python | `amostra-hc` | 171 | 171 | 0 | 0 | 0 | — |
| Python | `estrato-unique` | 15 | 15 | 0 | 0 | 0 | — |
| Rust | `amostra-rt` | 70 | 69 | 0 | 0 | 0 | `src/world.rs@1163-1189` (RT-24, RT-52) |
| Rust | `estrato-unique` | 15 | 15 | 0 | 0 | 0 | — |

A regra do portão ganhou uma condição: reprova se uma `occKey` não cair numa chamada só com identidade, ou se duas `occKey` distintas tiverem a mesma identidade. A linha de base não foi regravada.

---

## 6. O ensaio da migração, numa cópia [verificado]

- **Cópia:** `cp -a .studio C:/Users/beatl/librarian-gabaritos/passo-03/ensaio/.studio`, conferida por `hashProject` (os mesmos 932 e 42).
- **Comando:**
  ```
  node docs/reports/passo-03/dados/migrar-chaves.js --studio C:/Users/beatl/librarian-gabaritos/passo-03/ensaio/.studio \
    --backup C:/Users/beatl/librarian-backups/2026-11-30/studio --bin target/release
  ```
- **Resultado** (saída 0; registro em `…/ensaio/.studio/migracoes/2026-12-02T02-13-43-199Z-chaves.json`):

| De → para | Antes | Depois | Faltando | Diferentes | Novos | Com a chave antiga no conteúdo | Backup igual |
|---|---|---|---|---|---|---|---|
| `healthchecks-25597e41` → `healthchecks` | 932, `61cd25c1…` | 933, `c2afce2d…` | 0 | 0 | `origin.json` | 48 (RD-117: ficam) | sim |
| `renderer-9b78f3a9` → `raytracer` | 42, `612cdbf6…` | 43, `63dfca2f…` | 0 | 0 | `origin.json` | 0 | sim |

- **Os runs antigos abrem do mesmo jeito:** o `verify-graph` dá a mesma saída na pasta antiga e na nova ("Graph matches verified snapshots"). O `/api/project` (fora a chave) e o `/api/turns` respondem igual pelas duas chaves: 14 perguntas no Healthchecks, 0 no ray tracer.
- **O agregado muda só pelo `origin.json`:** os 932 e os 42 arquivos têm os mesmos bytes.
- **O portão sobre a cópia migrada:** APROVADO (seção 5).
- **Nada foi apagado,** nem na cópia: as pastas antigas continuam ao lado das novas.

**Na Parada 3** (depois da sua validação), o mesmo script roda na `.studio` real. Junto mudam o `tools/precisao/lib.js:8` (`DEFAULTS`), o `tools/precisao/README.md:15` e as chaves das 8 baterias de `docs/reports/fase-2/dados/` (lista em `parada-1.md`, seção 5). A pasta antiga só sai com o seu "validado".

---

## 7. As baterias de tela

**As 10 com uma rodada isolada, sem falha: 945 verificações, o mesmo total do passo 2** [verificado]. Comando: `bash docs/reports/baterias/dados/rodadas.sh C:/Users/beatl/librarian-gabaritos/passo-03/baterias 1 2.1 2.2 2.3 2.3b 2.4a 2.4c 2.4d-0 2.4d g3 tela-estado`; resumo em `C:Userseatllibrarian-gabaritospasso-03ateriasesumo.txt` (02/12/2026, 02:22 a 02:35 UTC).

| Bateria | Verificações | Passam | Nova tentativa por CDN |
|---|---:|---:|---:|
| 2.1 | 51 | 51 | 0 |
| 2.2 | 56 | 56 | 0 |
| 2.3 | 84 | 84 | 0 |
| 2.3b | 102 | 102 | 0 |
| 2.4a | 88 | 88 | 0 |
| 2.4c | 193 | 193 | 0 |
| 2.4d-0 | 240 | 240 | 0 |
| 2.4d | 71 | 71 | 0 |
| g3 | 14 | 14 | 0 |
| tela-estado | 46 | 46 | 0 (a linha "pulada" é a parte B, como sempre) |

As baterias que abrem o ray tracer e o Healthchecks pela pasta acharam o projeto que já existe na cópia, sem pedir chave. A g3 abre uma pasta nova e manda a chave `sintetico`.

---

## 8. O grep de português [verificado]

`node docs/reports/passo-02/dados/lits.js . <saída>`, sobre a pasta e sobre o commit `b91f4a2` (o fim do passo 2), comparados:
- **o que entrou no back-end:** 8 literais, nenhum em português nem misturado: 5 códigos e 1 texto em inglês; os 2 sem marcador são o `expect("occurrence node")` de `graph.rs:223`, `:228`;
- **o português novo está só na página** (front): o pedido da chave e a tradução de `PROJECT_KEY_TAKEN`.

---

## 9. O que validar

| Onde | O que deve aparecer |
|---|---|
| `crates/librarian-ingest/src/identity.rs:115-173` (a função) e `:305-331` (o teste) | o `callee_text`: espaços fora de strings e comentários saem; os testes com `"".join`, `" ".join`, `", ".join`, `",".join` |
| `crates/librarian-ingest/tests/ids_3.rs` | os exemplos da tabela 2.2; a ocorrência; a linha no topo; o v9 sem identidade e o v10 com a versão 2 |
| `crates/librarian-ingest/src/extractors/mod.rs:440-505` | os textos do v9 em constantes, usados sem mudança pelo v9 e pelo v10 |
| `crates/librarian-studio/src/store.rs:280-335` | a abertura com a chave, as recusas e o `origin.json` |
| `docs/reports/passo-03/dados/confere-v10-rt.txt`, `confere-v10-hc.txt` | 0 sem identidade, 0 repetidas; 692 iguais ao índice; a "outra" diferença do Healthchecks é `"".join` × `" ".join` |
| `C:\Users\beatl\librarian-gabaritos\passo-03\portao-original\relatorio.md` e `portao-ensaio\relatorio.md` | APROVADO; a tabela das `occKey` |
| o registro do ensaio (`…\ensaio\.studio\migracoes\…-chaves.json`) | os mesmos caminhos e bytes; o `origin.json`; os 48 arquivos com a chave antiga listados |
| seção 3, o achado | a cópia das medições pela chave, fora da `.studio` |
