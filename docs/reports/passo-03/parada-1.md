# Passo 3, Parada 1: a regra dos ids no código (só leitura e documento)

**Data:** 01/12/2026. **Spec:** [spec-03-ids.md](../../plano/spec-03-ids.md). **Autorização:** usuário, 01/12/2026.

**O que mudou no repositório:** só este relatório e a pasta `dados/` (scripts de leitura e as saídas). Nenhuma linha de `crates/`, `tools/`, fixtures ou `.studio` mudou. Por crate (RD-91): `librarian-core`, `librarian-ingest`, `librarian-studio`, `librarian-evidence`, `librarian-graph-engine`, `librarian-llm-engine`: **nada**.

**A `.studio` original não mudou** [verificado, `hashProject` de `tools/precisao/lib.js:22-37` depois do trabalho]: `healthchecks-25597e41` 932 arquivos, `61cd25c1…`; `renderer-9b78f3a9` 42 arquivos, `612cdbf6…` (os mesmos da linha de base).

**Marcas:** [verificado] = lido no código ou nos dados, ou executado; [leitura] = conclusão minha, não conferida por execução.

**Como os números foram tirados** (todos só leitura, sobre os runs de referência e o índice do passo 0):

| Script (`dados/`) | O que faz | Saída |
|---|---|---|
| `defs.js` | as 2.911 definições do índice SCIP do ray tracer (`librarian-gabaritos/passo-00/saida/renderer.scip`), pelo leitor `tools/precisao/gabarito/scip.js` | `defs.json` (fora do repositório) |
| `match.js` | para cada símbolo do Librarian (edition do run `renderer-9b78f3a9/20261118-020654`), a definição do índice dentro do trecho dele com o mesmo nome e a mesma forma de descritor | `rows.json` (fora) e `scip-rt.txt` |
| `ident.js` | a regra proposta abaixo, sobre a edition e o `graph-v2.json` de um run: identidade de cada símbolo e de cada ocorrência, colisões, e a conferência das `occKey` das fixtures | `ident-rt.txt`, `ident-hc.txt` |
| `cmp.js` | a identidade proposta (Rust) contra o descritor do índice | fim de `scip-rt.txt` |

Os comandos estão no topo de cada saída.

---

## 1. A regra dos descritores

Forma (RD-47): `librarian <linguagem> <projeto> . <descritores>`. Os sufixos são os do SCIP: `/` módulo ou namespace, `#` tipo, `().` função ou método, `.` termo (campo, variável, constante), `[X]` parâmetro de tipo, `` `…` `` para nome fora de `[A-Za-z0-9_+-$]`.

### 1.1 Rust (a régua é o índice do rust-analyzer 1.98.1, RD-67)

| O quê | Regra | Exemplo real |
|---|---|---|
| módulo do arquivo, na biblioteca | `src/lib.rs` é a raiz (sem prefixo); `src/a.rs` → `a/`; `src/a/mod.rs` → `a/`; `src/a/b.rs` → `a/b/`; `mod m { }` dentro do arquivo → `m/` | `matrix/…` (`src/matrix.rs`) |
| **binários, cenas, testes de integração** (todo `.rs` fora de `src/` ou em `src/main.rs`, `src/bin/`) | cada arquivo é a raiz de um alvo de compilação: entra **o caminho do arquivo** como primeiro descritor, entre crases | `` `src/bin/cena_video.rs`/main(). ``; `` `tests/equivalence_boundary.rs`/accepts_equal_values(). `` |
| função | `nome().` | `` camera/tests_camera/… `` |
| item dentro do corpo de uma função | **o módulo de fora**, como o rust-analyzer faz | `camera/tests_camera/digest().` (`src/camera.rs:373`, dentro de `external_scene_render_is_visually_stable`) |
| struct, enum, union, trait, type | `Nome#` | `world/World#` |
| campo; variante | `Tipo#campo.`; `Enum#Variante#` | |
| método de `impl` sem trait | `impl#[Tipo]metodo().` | `` matrix/impl#[`Matrix<3>`]submatrix(). `` × `` matrix/impl#[`Matrix<4>`]submatrix(). `` (`src/matrix.rs:26`, `:91`) |
| **método de `impl` de trait** (o papel, RD-49) | `impl#[Tipo][Trait]metodo().` com o trait escrito como o rust-analyzer escreve: o último segmento do caminho; os argumentos genéricos como escritos, com o próprio tipo do `impl` trocado por `Self`; e, para os traits da biblioteca padrão cujo parâmetro tem `Self` como padrão (`Add`, `Sub`, `Mul`, `Div`, `Rem`, os `Bit*`, `Shl`, `Shr`, os `*Assign`, `PartialEq`, `PartialOrd`), `<Self>` quando o código não escreve argumento | `` matrix/impl#[`Matrix<4>`][`Mul<Self>`]mul(). `` × `` matrix/impl#[`Matrix<4>`][`Mul<Tuple>`]mul(). `` (`src/matrix.rs:262`, escrito `impl ops::Mul for Matrix<4>`; `:279`, `impl ops::Mul<Tuple> for Matrix<4>`); `patterns/impl#[Stripe][Default]default().` |
| método de trait | `Trait#metodo().` | |
| const, static | `NOME.` | |
| o próprio bloco `impl` (o índice não tem símbolo para ele) | `impl#[Tipo]` ou `impl#[Tipo][Trait]`; dois blocos iguais no mesmo módulo, pela ordem | `tuple/impl#[Tuple]` e `tuple/impl#[Tuple](+1)` (`src/tuple.rs:12`, `:118`) |

**Conferência contra o índice** [verificado, `dados/scip-rt.txt`]:
- Dos 819 símbolos do run, **692 têm definição no índice, e os 692 casam** com a regra acima (o prefixo do caminho do arquivo tirado, porque o índice não o tem).
- Os 127 sem definição no índice: 97 blocos `impl` (o índice não define o bloco); 25 `mod x;` de `src/lib.rs:3-27` (o índice define o módulo no arquivo dele, `src/scene.rs:1`, com o mesmo descritor `scene/`); 5 no código fora do `cfg` ativo (`src/count.rs:116-139`, o limite já registrado na RD-67).
- **Antes de acertar a escrita do trait**, a regra "como escrito" dava 20 diferenças: o rust-analyzer escreve `Mul<Self>` onde o código diz `ops::Mul`, `Equivalence<Self>` onde diz `Equivalence<Camera>` (`src/camera.rs:211`), `Neg` onde diz `ops::Neg`. E 2 diferenças nos itens dentro de função (`digest`, `src/camera.rs:373`; `leaves`, `src/obj.rs:201`): o índice os põe no módulo, não na função de fora.
- **A colisão do passo 0** (`main().` em 18 arquivos do índice): no grafo do run entram 5 binários (`src/bin/*.rs`) e 1 teste de integração (`tests/equivalence_boundary.rs`); as cenas (`caps/`) não entram, porque não estão nas entradas do projeto (`.studio/projects/renderer-9b78f3a9/project.json`, `inputs`: `src`, `tests`, `Cargo.toml`, `Cargo.lock`) [verificado]. Sem o caminho do arquivo, os 5 `main` colidem; **com ele, 0 colisões** entre os 819 [verificado, `ident-rt.txt`].

**Por que o caminho do arquivo e não o nome do alvo** [leitura]: o nome do alvo das cenas está só no `Cargo.toml` (`[[bin]] name = "cap1"`, `path = "caps/cap1.rs"`), que o extrator não lê; e um alvo pode ter o nome de um módulo da biblioteca. O caminho do arquivo é sintático, sempre existe e é único. Mover o arquivo muda a identidade, como a RD-47 já diz para qualquer símbolo.

**O que a regra não cobre** [leitura]: `#[path = "…"]` e módulos ligados por `mod` em outro lugar (o módulo sai do caminho do arquivo); submódulos de um binário (`src/bin/x/helper.rs`), que o ray tracer não tem.

### 1.2 Python (sem índice, RD-66)

| O quê | Regra | Exemplo real |
|---|---|---|
| módulo | o caminho do arquivo com pontos; `__init__.py` é o pacote | `hc/api/models.py` → módulo `hc.api.models` |
| classe; método; função | `Classe#`; `Classe#metodo().`; `funcao().` | **HC-76:** o dono `librarian python healthchecks . hc.api.views/ping().` (`hc/api/views.py:196`); o alvo `… hc.api.models/Check#ping().` (`hc/api/models.py:493`) |
| campo; variável de módulo | `Classe#campo.`; `NOME.` | `hc.api.urls/uuid_urls.` (`hc/api/urls.py:33`) |
| função ou classe aninhada | dentro da de fora: `externa().interna().`, `Externa#Interna#` | [leitura: a convenção do scip-python para função aninhada não foi conferida] |
| **property** (papel, RD-49) | o getter `x().`; o setter `x(setter).`; o deleter `x(deleter).` (o papel no lugar do desambiguador do SCIP) | **Não há setter nem deleter no Healthchecks** [verificado: `grep -rn "\.setter\|\.deleter"` vazio fora do `.venv`; o grep não pega `property(fget, fset)`]. As 28 `@property` são getters: ex. `hc/api/models.py:431` |
| **`def` repetido** (sem papel) | pela ordem no arquivo: `x().`, `x(+1).`, `x(+2).`, com a marca `ORDER_DEPENDENT_IDENTITY` | **o único caso do Healthchecks:** `envsecret` em `hc/settings.py:41`, `:45`, `:49` (dois `@overload` e a implementação) → `hc.settings/envsecret().`, `envsecret(+1).`, `envsecret(+2).` [verificado, `ident-hc.txt`]. **Não há `def` repetido em `if`/`else`** nos dois projetos [verificado: são as únicas repetições de nome qualificado entre os 4.718 símbolos Python] |

**Unidade de coluna no Python** (RD-50): declarada **bytes UTF-8**, a mesma da prova. Sem índice para conferir. A régua de reserva (mypy) dá coluna em bytes UTF-8 (`tools/precisao/gabarito/tipos_py.py:13`, diz ser). [leitura: o scip-python, se um dia rodar, deve usar UTF-16, como o pyright em que se baseia; a conversão seria da régua.]

**Colisões no Healthchecks** [verificado, `ident-hc.txt`]: 4.718 símbolos Python, 4.718 identidades distintas; as 3 de `envsecret` levam a marca de ordem.

**Decisão a tomar (D4, abaixo):** a gramática do SCIP não aceita ponto dentro de um nome simples. Escrito como no exemplo da RD-47 (`hc.api.models/Check#ping().`), um leitor de SCIP leria `hc.` e `api.` como dois termos. O correto pela gramática é `` `hc.api.models`/Check#ping(). `` [leitura: acho que é também como o scip-python escreve, mas não há índice para conferir]. Os números deste relatório usam a forma do exemplo; a forma não muda nenhuma contagem.

### 1.3 Lambda e closure (RD-49)

- Não ganham identidade; a chamada de dentro fica com a função de fora, como hoje (RD-69).
- Exemplos reais [verificado, `ident.js` com `OCC`]:
  - `hc/front/views.py:245`, `key=lambda item: item[0].lower()`: a ocorrência `item[0].lower` tem o dono `hc.front.views/checks().`, ordem 1;
  - `hc/front/views.py:1198`, `key=lambda s: s.lower()`: `s.lower` no dono `hc.front.views/badges().`;
  - `src/bin/cena_video.rs:112`, a closure de `.all(|(ox, oz, or)| …)`: `(x-ox).powi`, `(z-oz).powi` e `((x-ox).powi(2)+(z-oz).powi(2)).sqrt` no dono `` `src/bin/cena_video.rs`/main(). ``.
- **A marca `INSIDE_LAMBDA`** (já no catálogo como selo, `crates/librarian-core/src/catalog.rs:344`): é trabalho novo. O extrator passa a dizer onde há lambda (Python) e closure (Rust, todas, inclusive as de cadeia de iteradores que o v7 já trata como laço); o grafo marca a ocorrência que cai dentro. Não muda a identidade nem a ordem.

### 1.4 A chamada no nível do módulo (RD-58)

**Achado que a spec não previu** [verificado]: hoje, uma ocorrência **sem declaração em volta não entra no grafo**. O grafo procura o símbolo mais interno que contém a ocorrência e, sem ele, descarta (`crates/librarian-ingest/src/graph.rs:309-321`, `let Some(owner) = owner else { return };`).
- Casos reais no Healthchecks (por `grep` de linha que começa com uma chamada, na coluna 0): `hc/api/urls.py:30-31` (`register_converter(…)`), `hc/settings.py:21`, `hc/wsgi.py:16`, `hc/accounts/admin.py:301`, `docker/fetchstatus.py:20`. Nenhum deles tem nó no grafo do run [verificado em `urls.py:30`, `admin.py:301`, `settings.py:21`, `wsgi.py:16`]. **O que o grep não pega:** chamada em várias linhas, chamada dentro de `if`/`try` no nível do módulo (ex.: a condição de `hc/settings.py:76`, `if admins := os.getenv("ADMINS")`), decorador fora de declaração.
- No ray tracer não há código solto no nível do módulo (só itens) [leitura].
- **Já entram, com dono:** as chamadas dentro de uma atribuição no nível do módulo, porque a variável é um símbolo que contém o trecho: `hc/api/urls.py:34`, `path(…)`, dono `hc.api.urls/uuid_urls.`; `hc/settings.py:77`, `admins.split`, dono `hc.settings/ADMINS.` [verificado].
- Leitura minha da RD-58: ela vale para a chamada sem nenhuma declaração em volta; a que está numa variável continua com a variável como dono (é "o símbolo que contém a chamada", RD-50). **Decisão D8.**

---

## 2. A chave do projeto, o formato da edition e do grafo, e onde a identidade fica

### 2.1 Onde a chave nasce hoje [verificado]

- `crates/librarian-studio/src/store.rs:282-297` (`Store::open`): a chave é `slug(nome da pasta)` + os 8 primeiros hexas do sha256 do caminho em minúsculas (`:288`; `slug` em `:1507-1515`). Abrir a mesma pasta de novo dá a mesma chave e devolve o projeto que já existe.
- A rota: `POST /api/project {root}` (`crates/librarian-studio/src/main.rs:117`); a página manda só a pasta (`crates/librarian-studio/web/index.html:2976`).
- A chave vira o nome da pasta em `.studio/projects/<chave>/` e passa a todas as rotas como `key` (`safe_id`, `store.rs:1496-1505`).
- O `project.json` guarda `name` (o nome da pasta, só para mostrar) e não guarda a chave. O `name` vai para a edition como `config.project` (`store.rs:333`; `crates/librarian-ingest/src/lib.rs:64-68`). Hoje: Healthchecks `name` `healthchecks`; ray tracer `name` `renderer` [verificado, nos dois `project.json` e `manifest.json`].

### 2.2 Proposta

- **Abrir uma pasta nova:** a página pede a chave, já preenchida com o nome da pasta em minúsculas (ex.: `healthchecks`); a pessoa confirma ou troca. Regra: `^[a-z0-9-]+$` (a do contrato, `docs/plano/contrato/delivery-v0.schema.json:11`), até 40 caracteres.
- **Abrir uma pasta que já tem projeto:** o studio acha o projeto pela pasta (o `root` dos `project.json`) e o abre, sem pedir chave. Assim as baterias que abrem o ray tracer pela pasta continuam funcionando sem mudança.
- **Recusas:** chave em uso → erro novo do catálogo, `PROJECT_KEY_TAKEN` (tipo `error`; não muda o contrato); chave fora da regra → `INVALID_REQUEST` com `check: project_key_invalid` (já existe, `catalog.rs:181`).
- **A origem** (RD-48): um arquivo novo, `.studio/projects/<chave>/origin.json`, com a URL do `git remote get-url origin`, quando houver (Healthchecks `https://github.com/healthchecks/healthchecks.git`; ray tracer `https://github.com/ViniciusSJV/renderer.git`) [verificado]. O commit de cada run já fica gravado: `run.json` (`git.head`) e o `manifest.json` da edition.
- O `name` do `project.json` fica como está (só mostra).

### 2.3 O formato novo da edition e do grafo (perfil novo)

- **Perfil v10** (`EXTRACTOR_V10`, `librarian-ingest/0.10.0;…`), com a lista de textos de escopo **igual à do v9, copiada** (RD-92: os do v9 não mudam; os do v10 nascem iguais, porque a identidade não é limite). `graph_version` `rust-python-syntax-graph-v7`. `Registry::current()` passa a ser o v10 (`crates/librarian-ingest/src/extractors/mod.rs:469-471`).
- **`SCHEMA_VERSION` 2 só para o v10** (`lib.rs:24`): o `load` passa a conferir a versão do formato que o perfil grava, em vez de uma só (`lib.rs:433-435`, hoje `manifest.schema_version == SCHEMA_VERSION`). As editions dos perfis v1 a v9 continuam com 1 e abrem como hoje.
- **Na edition:** `symbols.jsonl` ganha, só no v10, `identity` (os descritores) e `order_dependent` (verdadeiro nos símbolos de um grupo repetido sem papel). Campos opcionais, fora do JSON quando ausentes, como o `type_rule` do grafo fez no v9 (`crates/librarian-ingest/src/graph/v2.rs:26-31`). Os registros do v1 ao v9 saem byte a byte iguais.
- **No grafo v2:** o nó de símbolo ganha `identity` e `order_dependent`; o nó de ocorrência ganha `identity` (`owner`, `callee_text`, `order`), `order_dependent` e `inside_lambda`. Também opcionais e só a partir do v10. O `verify` (`v2.rs:119-124`) continua refazendo o grafo e comparando.
- **O id de prova** é o de hoje (`lib.rs:271`, `extractors/rust.rs:235`, `extractors/python.rs:790`, `graph.rs:322`).
- **Onde a regra mora:** os descritores nascem no extrator, que tem a estrutura (o caminho do trait, o tipo do `impl`, os decoradores; `rust.rs:278-287`, `python.rs:783-814`). A ordem e a ocorrência nascem no grafo, que liga a ocorrência ao dono (`graph.rs:309-322`). **Decisão D6:** gravar só os descritores ou o id inteiro.

---

## 3. A identidade da ocorrência e a conferência das `occKey`

### 3.1 A regra (RD-50; a forma já está no contrato)

O contrato v0 já fixa a forma: `{owner, callee_text, order}`, sem outro campo (`delivery-v0.schema.json:27-37`); exemplo da HC-76: `owner` `… hc.api.views/ping().`, `callee_text` `check.ping`, `order` 1 (`docs/plano/contrato/exemplos/hc-76.refeito-2026-12-01.json:55-59`). Proposta para preencher:

- **`owner`:** a identidade do símbolo mais interno que contém a chamada (o mesmo dono que o grafo já usa, `graph.rs:309-320`). Sem declaração em volta: o módulo (RD-58; ver D8).
- **`callee_text`:** o texto escrito da chamada **até o parêntese que abre os argumentos**, sem espaços nem quebras de linha. Ex.: `check.ping` (`hc/api/views.py:255`), `ray.set_transform` (`src/world.rs:37`), `self.cleaned_data.get`, `((x-ox).powi(2)+(z-oz).powi(2)).sqrt`. Os argumentos ficam fora: mudar um argumento não muda a identidade.
- **`order`:** a posição entre as chamadas do mesmo dono com o mesmo `callee_text`, pela ordem dos bytes (1, 2, …), contando as dos dois tipos de chamada (`call_observed`, `method_call_observed`) e as de dentro de lambda.
- As ocorrências que não são chamada (acesso a campo, laço, tipo do receptor…) têm a mesma forma no grafo, mais o `kind`, contado à parte. Não vão ao contrato, que só leva ligações de chamada.
- **A marca de ordem** (`ORDER_DEPENDENT_IDENTITY`, RD-49 e RD-50): em toda chamada cujo `callee_text` se repete no dono. Hoje são **1.056 de 2.545 chamadas no ray tracer (41,5 %)** e **3.857 de 16.239 no Healthchecks (23,8 %)** [verificado, contagem de `ident.js`]. Nessas, uma chamada igual acrescentada acima muda a ordem e põe o visto "a revisar".

**Colisões** [verificado, `ident-rt.txt`, `ident-hc.txt`]: 7.854 ocorrências no ray tracer e 56.131 no Healthchecks, todas com identidade distinta; 0 com dono sem identidade. Por construção, a ordem desfaz qualquer empate dentro do dono; então só há colisão se dois donos tiverem a mesma identidade, e a seção 1 mostra que não têm.

### 3.2 A conferência das `occKey` no portão

- Cada entrada com `ocorrencia` (`occKey = path@start-end`, `tools/precisao/lib.js:92`) cai em exatamente uma ocorrência de chamada do grafo. **Resultado de hoje** [verificado]:

| Fixture | Entradas | Achadas | `occKey` distintas | Identidades repetidas | Com ordem > 1 |
|---|---:|---:|---:|---:|---:|
| `amostra-hc.json` | 171 | 171 | 171 | 0 | 16 |
| `amostra-rt.json` | 70 | 70 | 69 | **1 par** | 6 |
| `estrato-unique.json` | 30 (15 + 15) | 30 | 30 | 0 | 2 |

- **O par do ray tracer não é furo da regra:** RT-24 e RT-52 são **a mesma chamada sorteada duas vezes** (`src/world.rs@1163-1189`, `ray.set_transform(inverse)`, estratos `above_candidate_limit` e `type_variavel`; `tools/precisao/fixtures/amostra-rt.json`) [verificado]. Proposta (D10): a conferência conta por `occKey` distinta e lista as entradas que repetem a mesma `occKey` como informação. Assim: **0 colisões**.
- Uma `occKey` pode ter mais de um nó no grafo (o mesmo trecho visto com tipos diferentes, ex. `local_binding` e chamada): 335 no ray tracer e 1.229 no Healthchecks, **nenhuma com duas chamadas** [verificado]. A conferência escolhe a ocorrência de chamada.
- Onde: uma função nova em `tools/precisao/lib.js` e uma linha no relatório do portão; lê o `identity` dos nós do grafo do run novo (que já vem do perfil v10). Não muda nenhuma contagem que o portão compara com a linha de base [leitura; conferido na Parada 2].

### 3.3 O sorteio do `amostra.js`

- Hoje: ordena pelo sha256 do id da ocorrência (`tools/precisao/lib.js:103`, `amostra.js:30`). O id de prova muda com o arquivo; por isso o sorteio mudaria com qualquer byte (MAP-O105).
- Proposta (D14): ordenar por `sha256("<semente>|<occKey>")`, como o `estrato-unique.js` (`:110`, `:120`), com a semente fixa escrita no script. O `amostra.js` não roda no portão (só ele lê o `h`; `grep` em `tools/precisao`) [verificado]; as fixtures já sorteadas não mudam (RD-57). Rodar de novo daria outra amostra, e isso fica dito no cabeçalho do script.

---

## 4. Os testes afetados

**Hoje:** 530 passam, 1 ignorado (passo 2). O relatório 06, G, contou 9 arquivos e 44 testes do extrator e da edition; hoje `editions.rs` tem 13 e `v1_regression.rs` tem 8 (`grep -c '#\[test\]'`) [verificado].

| Testes | O que acontece [leitura, a conferir rodando na Parada 2] |
|---|---|
| `v1_regression.rs` (8), `graph_v2.rs` (5), `prepare.rs` (8) — leem `tests/fixtures/v1/` | nada: o perfil v1 não muda e não ganha identidade; os registros e o grafo saem byte a byte iguais. O teste que troca `schema_version` para 2 numa cópia do v1 (`v1_regression.rs:254`) continua recusado, porque o v1 exige 1 |
| os que geram com perfil antigo (`generate_with_profile`: `g6.rs`, `g6d.rs`, `python.rs`, `v5.rs`, `v7.rs`, `v8.rs`, `tipos_2_3a.rs`, `agnostic.rs`) | nada |
| os que geram com o perfil atual (`generate`: `editions.rs`, `agnostic.rs`, `calls.rs`, os do passo 2.x…) | passam a gerar v10. Como nenhum compara bytes de símbolo ou do grafo gerado com arquivo gravado, a expectativa é que passem. **Risco:** os pacotes congelados de `tests/evidence-fixtures/` (`agnostic.rs:1581-1583`, `:2435`, `:3202`). Eles não mudam se a identidade não entrar no query, no bundle nem no pacote, e a proposta é não entrar neste passo (ela chega ao agente no passo 7). Se algum quebrar, paro e digo por quê antes de mexer (RD-57, RD-92) |
| os testes do studio que chamam `store.open(root)` (`store.rs:1794`, `:1847`, `:1997`, `:2001`, `:2063`) | mudam de assinatura (a chave) |
| novos | a regra dos descritores (os exemplos deste relatório, em projetos escritos pelo teste); o critério de pronto "uma linha no topo muda a prova e não a identidade"; a chave (formato, repetida, pasta já aberta); a ordem e as marcas; a `occKey` |

**O `v1_regression.rs`** (conferência do usuário pedida pela spec): opções em D13.

---

## 5. O plano da migração da `.studio` (Parada 3)

**O que guarda a chave hoje** [verificado, `grep -rl` do texto das chaves dentro de `.studio/projects`]:
- **o nome da pasta** (`healthchecks-25597e41`, `renderer-9b78f3a9`);
- **48 arquivos do Healthchecks** (16 envios × `send.json`, `attempt/prepared.json`, `attempt/result.json`), com o **caminho absoluto** de quando foram gravados, nos campos `directory` (`send.json:499` no turno 01) e `query_source_path` (`prepared.json:54`, `result.json:57`). Esses caminhos só são mostrados (`store.rs:1300`); nenhum código abre arquivo por eles [verificado: `git grep` de `"directory"` e `query_source_path` em `crates/`]. O ray tracer: 0 arquivos.

**O script** (proposta; nada roda antes da Parada 2 validada):
1. Confere o backup do passo 0 (`C:\Users\beatl\librarian-backups\2026-11-30\`, pelo manifesto de lá).
2. Lê a lista de arquivos e o SHA-256 de cada um, antes.
3. **Copia** `healthchecks-25597e41` para `healthchecks` e `renderer-9b78f3a9` para `raytracer` (recusa se o destino existe). Não apaga nada.
4. Escreve `origin.json` em cada projeto novo.
5. Lê a lista e os hashes depois e grava o registro `.studio/migracoes/<data>-chaves.json`: de onde, para onde, quando, os dois agregados (`hashProject`) e a lista arquivo a arquivo.
6. Confere: os mesmos 932 e 42 caminhos relativos com o mesmo SHA-256; o único arquivo a mais em cada um é o `origin.json`. **Os 48 caminhos antigos dentro dos envios não são reescritos** (são o registro do que aconteceu; RD-21); o registro os lista. Os runs antigos abrem (ou são recusados) do mesmo jeito: `verify-graph` nos dois runs e `GET /api/project` e `/api/turns` nas duas chaves novas.
7. O portão roda sobre a `.studio` migrada.
8. A pasta antiga só sai depois do "validado" do usuário.

**O que muda junto, na mesma parada** (lista do `git grep` das chaves fora do histórico) [verificado]:
- `tools/precisao/lib.js:8` (`DEFAULTS`) → `healthchecks/20261118-061046` e `raytracer/20261118-020654`;
- `tools/precisao/README.md:15`;
- as baterias que copiam a `.studio` pelas chaves: `docs/reports/fase-2/dados/2.1/tela-21.js:109-110,167`; `2.2/tela-22.js:120-121,191`; `2.3/tela-23.js:118-119,196`; `2.3b/tela-23b.js:120-121,223`; `2.4a/tela-24a.js:111-112,180`; `2.4c/tela-24c.js:128-129,255`; `2.4d0/tela-24d0.js:126-127,244`; `2.4d/tela-24d.js:92`.

**O que fica com a chave antiga, de propósito:**
- `tools/precisao/fixtures/amostra-hc.json:2`, `amostra-rt.json:2`, `fatos.json:2` (`"projeto": "<chave antiga>"`): as fixtures não mudam (RD-57). O portão não lê esse campo (só lê `chamadas`; o `.projeto` que ele lê é `hc`/`rt`, em `amostra-usos`, `portao.js:191`) [verificado por `grep`];
- `tools/precisao/linha-de-base.json:2989`, `:2996`, `:7675-7690`: as chaves antigas aparecem em `editions[].projeto` e em `studio_original`. A comparação com a base é por contagens (`portao.js:316-345`) [leitura]: o ensaio da Parada 2 confere que o portão sai APROVADO sem regravar a base; se não sair, paro e trago (`--gravar-base` só com a sua aprovação);
- os relatórios e dados antigos em `docs/reports/` (histórico).

**Na página:** o estado de navegação guardado no navegador é por chave (`librarian.nav.v1:<chave>`); depois da migração, a navegação salva do projeto antigo não é achada. Só interface; nada se perde nos dados.

---

## 6. Riscos que a spec não previu

1. **Chamadas no nível do módulo fora do grafo** (seção 1.4): a RD-58 dá a regra, mas hoje essas ocorrências nem existem (`graph.rs:321`). Pô-las no grafo muda o grafo e pode mexer nas contagens de usos do portão.
2. **Abrir projeto sem chave quebra quem abre por código:** o próprio portão abre os projetos sintéticos pela pasta (`tools/precisao/portao.js:114`), e também `docs/reports/fase-2/dados/2.3/tela-23.js:128`, `2.3b/tela-23b.js:133` e `docs/reports/piloto-1b/dados/g3/tela-g3.js:63` (projetos novos). Esses quatro passam a mandar a chave (uma linha cada). A `sonda-limpar.js:79` (`docs/reports/baterias/dados/`) também, se for rodada de novo.
3. **As baterias e o portão citam as chaves antigas** (seção 5): mudam na Parada 3, junto com a pasta. Até lá, nada muda.
4. **Os runs de referência são do perfil v8** (`manifest.json`, `extractor` `librarian-ingest/0.8.0…`) [verificado], não do v9. Eles nunca terão identidade (editions imutáveis, RD-21). "Todo símbolo e toda ocorrência têm identidade" vale para os runs novos (os que o portão gera a cada rodada).
5. **A marca de ordem cobre muita coisa:** 41,5 % das chamadas do ray tracer e 23,8 % das do Healthchecks (seção 3.1). Ela não muda nada neste passo; pesa no passo 6 (vistos "a revisar").
6. **A escrita do módulo Python** (D4): a forma do exemplo da RD-47 e do exemplo do contrato não segue a gramática do SCIP.
7. **Os `impl` não têm símbolo no índice:** a identidade do bloco é nossa, e os dois `impl Tuple` de `src/tuple.rs:12` e `:118` dependem da ordem.
8. **A escrita do trait depende de uma lista fixa de traits da biblioteca padrão** (os que têm `Self` como padrão). Um trait de fora dessa lista com parâmetro padrão daria descritor diferente do índice; a conferência do Rust contra o índice (critério de pronto) acusaria.
9. **O `callee_text` sem espaços** (ajustado na validação, RD-114): saem só os espaços e quebras de linha **de fora de strings e comentários** (`x - ox` vira `x-ox`); **dentro de string ficam**, porque `"".join` e `" ".join` são chamadas diferentes, como `", ".join` e `",".join`. Um teste cobre esses casos.

---

## 7. Decisões para o usuário

Em linguagem simples. Recomendação em **negrito**.

| # | Pergunta | Opções | Recomendação |
|---|---|---|---|
| D1 | Nos binários e no teste de integração do Rust (onde o índice repete `main().`), o que distingue? | A: o caminho do arquivo (`` `src/bin/cena_video.rs`/main(). ``). B: o nome do alvo de compilação (exige ler o `Cargo.toml`) | **A** |
| D2 | O trait do `impl` no Rust: como o rust-analyzer escreve (último segmento, o tipo do `impl` vira `Self`, `Self` padrão nos operadores da biblioteca padrão), ou como o código escreve? | A: como o rust-analyzer (692 de 692 casam). B: como escrito (20 não casam) | **A** |
| D3 | Função dentro de função no Rust: fica no módulo (como o índice) ou dentro da função de fora? | A: no módulo (casa com o índice; repetição vira ordem). B: dentro da função | **A** |
| D4 | O módulo do Python no id | A: entre crases, pela gramática do SCIP (`` `hc.api.models`/Check#ping(). ``); os exemplos da RD-47 e do contrato são corrigidos no texto (o schema aceita as duas). B: como o exemplo da RD-47, sem crases. C: o caminho do arquivo (a reserva). Rodar o scip-python no Docker responderia de vez, mas é instalação (RD-66) | **A**, sem Docker agora |
| D5 | Os três `envsecret` (dois `@overload` e a implementação): ordem ou papel? | A: ordem (`envsecret().`, `(+1)`, `(+2)`), com a marca, como a RD-49 diz para quem não tem papel. B: tratar `@overload` como papel | **A** |
| D6 | O que fica gravado na edition e no grafo | A: só os descritores (sem o `librarian <linguagem> <projeto> .`); o id inteiro é montado ao ler, com a chave do projeto. Renomear o projeto não mexe em edition. B: o id inteiro, com a chave dentro da edition | **A** |
| D7 | O formato novo | perfil v10 com os textos de escopo iguais aos do v9; `SCHEMA_VERSION` 2 só para o v10; campos novos opcionais, ausentes nos perfis antigos (os arquivos antigos ficam byte a byte iguais) | **assim** |
| D8 | Chamada no nível do módulo sem declaração em volta (hoje fora do grafo) | A: neste passo, só a regra (dono = o módulo, `` `hc.api.urls`/ ``) e o teste dela; a entrada dessas chamadas no grafo fica registrada para um passo que possa mudar o grafo. B: pôr no grafo agora (muda o grafo; pode mudar contagens do portão). E: a chamada dentro de uma variável do módulo continua com a variável como dono | **A**, e confirmar o "E" |
| D9 | A ordem e a marca da ocorrência | `callee_text` até os argumentos, sem espaços; `order` entre as chamadas iguais do mesmo dono; a marca em toda chamada cujo texto se repete no dono (24–42 % hoje) | **assim** |
| D10 | RT-24 e RT-52 (a mesma chamada duas vezes na fixture) | A: a conferência conta por `occKey` distinta e lista a repetição como informação (0 colisões). B: tratar como colisão | **A** |
| D11 | A chave ao abrir | pasta nova: a página pede a chave, já preenchida com o nome da pasta; pasta já aberta: abre o que existe; chave em uso: `PROJECT_KEY_TAKEN` (erro novo no catálogo); a origem num `origin.json` | **assim** |
| D12 | Na migração, os 48 caminhos antigos dentro dos envios do Healthchecks | A: ficam como estão (são registro), listados no registro da migração. B: reescrever | **A** |
| D13 | O `v1_regression.rs` | A: fica como está (continua passando, porque o v1 não muda). B: sai, com o perfil v1 (é regra que só mantém o passado conferível, RD-21) | **A** |
| D14 | O sorteio do `amostra.js` | A: `sha256("<semente>|<occKey>")`, como o `estrato-unique.js`. B: a própria `occKey` em ordem alfabética | **A** |
| — | Os nomes dos projetos (spec) | `healthchecks` e `raytracer` | confirmar |

---

## 8. O que validar

| Onde | O que deve aparecer |
|---|---|
| `docs/reports/passo-03/dados/scip-rt.txt`, última linha | `{ same: 692, diff: 0, noScip: 127 }` |
| `docs/reports/passo-03/dados/ident-rt.txt` | 819 símbolos, 819 identidades; 2 com ordem (`impl Tuple`); a colisão RT-24/RT-52 e o motivo (seção 3.2) |
| `docs/reports/passo-03/dados/ident-hc.txt` | 4.718 símbolos, 4.718 identidades; 3 com ordem (`envsecret`); 0 colisões nas `occKey` |
| `crates/librarian-ingest/src/graph.rs:321` | o `return` que tira do grafo a ocorrência sem dono (seção 1.4) |
| `crates/librarian-studio/src/store.rs:288` | a chave de hoje: nome da pasta + 8 hexas do caminho |
| `docs/plano/contrato/delivery-v0.schema.json:27-37` | a forma da ocorrência que a proposta preenche |
| seção 7 | as decisões D1 a D14 e os nomes dos projetos |
