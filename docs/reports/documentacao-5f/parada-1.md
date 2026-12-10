# Documentação 5f, Parada 1: a verdade do Polar medida

**Data:** 10/12/2026. **Estado:** aguarda as decisões do usuário (seção 9).

Sessão só de documentação. Nada de código, fixtures, linha de base ou `.studio` original mudou; nada foi instalado. Os scripts e as saídas estão em `C:\Users\beatl\librarian-gabaritos\documentacao-5f\` (com `LEIAME.txt`); no repositório, só [dados/as47.json](dados/as47.json). As `.studio` do 5e em `%TEMP%` foram só lidas; o tempo do portão (seção 5) foi medido numa cópia, apagada no fim, com o hash da origem conferido.

Marcas: **[verificado]** quando lido ou executado nesta sessão; **[leitura]** quando é a minha interpretação; **[estimativa]** quando é conta aproximada, com o método dito.

## 0. Antes de começar [verificado]

A `.studio` original, pelo `hashProject` do portão (`tools/precisao/lib.js:23-37`) e pelo `sha256sum`: Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `.studio/projects/healthchecks/facts.jsonl` `57a5546d…`. A conferência do fim está na seção 10.

## 1. Resumo para decidir

- **As 47 que diferem do inteiro não são do tipo que a RD-209 descreve** (uma subclasse fora do recorte; seção 2). São 26 por causa do limite de candidatas, 12 por um alvo num módulo fora do recorte, 3 por um homônimo de fora, 4 por uma lista maior de homônimos e 2 só pela base ou pelo motivo. Nenhuma é linha cheia no recorte e tracejada no inteiro.
- **Em cerca de 29 das 47, a categoria do portão é a mesma** no recorte e no inteiro: 25 pela pista do mypy e 4 das 6 sem pista, lidas no fonte (seção 2.2; o mypy como pista, não como verdade). Descartar as 47 joga fora chamadas que medem a regra, e não o recorte. *(Corrigido na Parada 2: a primeira versão dizia "cerca de 25".)*
- **Achado novo:** o leitor de Python (`rustpython-parser 0.4.0`) não entende o `except A, B:` do Python 3.14 (PEP 758). Um arquivo assim fica inteiro sem símbolos. São 7 arquivos no recorte (entre eles `polar/order/service.py`, com 112 `def`/`class`) e 40 no inteiro (37 pelo `except`). Pelo menos 328 chamadas do recorte apontam para esses arquivos, e **nenhuma sai linha cheia**. 9 chamadas da amostra tocam nisso (seção 3).
- **O `__getattr__`:** 4 classes no Polar inteiro (1 no recorte), 0 no Healthchecks, 0 no ray tracer; **nenhuma chamada passa por elas** (seção 4).
- **Os singletons:** a regra nova daria cerca de 564 linhas cheias no recorte (o mypy concorda em todas as 563 em que dá alvo) e cerca de 4.762 no inteiro [estimativa]. 12 das 25 chamadas do E8 da amostra mudariam (seção 6).
- **O Polar no portão:** o recorte gera em 17 s com o grafo igual byte a byte ao do 5e; responder a população leva 450 s. O portão passaria de cerca de 5 min para cerca de 15 min [estimativa] (seção 5).

## 2. Item 1: as 47 que diferem do Polar inteiro (RD-209, RD-223) [verificado, onde não diz leitura]

**Como medi.** `scripts\as47.js` sobre `docs/reports/passo-05e/dados/amostra-5f.json`, o recorte chamada a chamada (`passo-05e\tipos\por-chamada-final.jsonl`) e o inteiro (`passo-05e\final3\pt.jsonl`). O grupo é uma regra mecânica sobre as duas respostas; a categoria é a do portão (`classify`, `tools/precisao/portao.js:72-80`), reescrita sobre os rótulos (o inteiro só guarda o rótulo do alvo, sem o local), com a resposta do mypy como pista da verdade. **O mypy não é a verdade** (RD-208): onde ele não dá alvo, a categoria fica "?". A tabela completa, com as 47, está em [dados/as47.json](dados/as47.json).

### 2.1 Os grupos

| Grupo | O porquê | Chamadas | Estratos |
|---|---|---:|---|
| G1 | **O limite de candidatas.** No inteiro, há mais homônimos que o limite e sai lacuna `ABOVE_CANDIDATE_LIMIT`; no recorte, cabem, e sai tracejada | 26 | E3 2, E4 15, E7 2, E8 6, E10 1 |
| G2a | **O alvo (ou a classe do receptor) está num módulo fora do recorte.** No recorte, lacuna (`module_not_analysed`, RD-201) ou tracejada; no inteiro, o alvo aparece | 12 | E5 1, E10 10, E11 1 |
| G2b | **Um homônimo de fora do recorte aparece no inteiro**, e o alvo real é de fora do projeto | 3 | E5 2, E9 1 |
| G3 | **Mais homônimos no inteiro**: a mesma classe, com outra lista de candidatas | 4 | E8 3, E10 1 |
| G4 | **Só a base ou o motivo** (a mesma classe e os mesmos alvos) | 2 | E1 1, E5 1 |

O script põe 4 no G2b e 11 no G2a. Eu movi uma: `polar/receipt/service.py:43`, `PaymentRepository.from_session(session)`, que o script pôs no G2b só porque o mypy não dá alvo ("variável", o `@classmethod`). A classe está em `polar/payment/repository.py:28`, fora do recorte. No inteiro sai linha cheia `type` para `RepositoryBase.from_session`; no recorte, tracejada. Por isso fica no G2a.

Exemplos:
- **G1:** `self.meta.get("signup", {})` (`polar/models/user.py:273`). No recorte, tracejada com 5 métodos `get` do projeto; no inteiro, lacuna acima do limite. O mypy dá `builtins.dict.get`. As duas respostas dão `candidatos_falsos`.
- **G2a:** `create_order` (`tests/order/test_endpoints.py:350`). No recorte, lacuna `module_not_analysed` (`tests/fixtures` está fora); no inteiro, linha cheia `import`. Categoria `sem_candidato` no recorte e `correta` no inteiro.
- **G2b:** `Path(__file__).resolve()` (`polar/invoice/_renderer_bootstrap.py:12`). No recorte, lacuna; no inteiro, tracejada com `CatalogService.resolve | DisputeCaseService.resolve`. O mypy dá `pathlib.Path.resolve`.
- **G3:** `subscription_service.update_product(…)` (`tests/subscription/test_service.py:8159`). Tracejada nos dois, com 1 e com 2 candidatas; o alvo do mypy está nas duas listas.

**Nenhuma das 47 é o caso da RD-209**, a linha cheia no recorte que no inteiro sai tracejada porque uma subclasse fora do recorte sobrescreve. As 3 linhas cheias falsas da RD-209 (`polar/invoice/generator.py:620`, `:658`, `:660`) já saem tracejadas desde que o recorte ganhou `receipt` e `credit_note` (documentação 5e, seção 12.6). As 26 do `repository.update`/`create`, certas por acaso, não caíram na amostra.

### 2.2 A categoria do portão no recorte e no inteiro (o mypy como pista)

| Transição (recorte → inteiro) | Chamadas |
|---|---:|
| `candidatos_falsos` → `candidatos_falsos` | 15 |
| `ambigua` → `ambigua` | 9 |
| `correta` → `correta` | 1 |
| **A mesma categoria** | **25** |
| `sem_candidato` → `correta` | 8 |
| `sem_candidato` → `ambigua` | 3 |
| `sem_candidato` → `candidatos_falsos` | 3 |
| `candidatos_falsos` → `ambigua` | 2 |
| **Categoria diferente** | **16** |
| Sem pista do mypy ("?") | 6 |

As 6 sem pista, lidas no fonte por mim [leitura]:
- `data.get("kwargs", {})` (`polar/worker/_sqs.py:197`): `candidatos_falsos` nos dois;
- `mocker.patch(…)` (`tests/subscription/test_service.py:13070`): `sem_candidato` → `candidatos_falsos`;
- `PaymentRepository.from_session(session)`: `ambigua` → `correta`;
- `SQLAlchemyMiddleware.get()` (3 chamadas): `candidatos_falsos` nos dois. É o efeito da seção 3: o alvo não existe no grafo.

Somando, **a categoria muda em cerca de 18 das 47 e fica igual em cerca de 29** [leitura; a verdade é do usuário].

### 2.3 Na população do recorte

Quantas chamadas do recorte, por estrato, têm resposta diferente da do inteiro (a mesma régua do `amostra-5f.js`):

| Estrato | População | Diferem | Não diferem |
|---|---:|---:|---:|
| E1 | 3.063 | 44 | 3.019 |
| E2 | 5.420 | 9 | 5.411 |
| E3 | 494 | 122 | 372 |
| E4 | 389 | **316** | 73 |
| E5 | 3.000 | 472 | 2.528 |
| E6 | 32 | 0 | 32 |
| E7 | 79 | 15 | 64 |
| E8 | 1.133 | 400 | 733 |
| E9 | 61 | 4 | 57 |
| E10 | 3.464 | **2.374** | 1.090 |
| E11 | 1 | **1** | 0 |

- **No E4, 81% da população difere**: quase todo homônimo do recorte passa do limite no inteiro. As 73 que não diferem são as de lista curta.
- **No E10, 2.175 das 2.374 que diferem são as lacunas `module_not_analysed`** (a razão de ser do estrato, RD-201). Das 1.090 que não diferem, 1.040 são "para fora" da RD-202.

### 2.4 O que sobra em cada opção

| Estrato | Hoje | (a) descartar as 47 | (c) descartar e repor | (d) a marca pela categoria [estimativa pelo mypy] |
|---|---:|---:|---:|---:|
| E1 | 30 | 29 | 30 (1 nova) | 30 |
| E2 | 25 | 25 | 25 | 25 |
| E3 | 20 | 18 | 20 (2) | 20 |
| E4 | 20 | **5** | 20 (15; tiradas 64) | 20 |
| E5 | 25 | 21 | 25 (4) | cerca de 21 |
| E6 | 15 | 15 | 15 | 15 |
| E7 | 15 | 13 | 15 (2) | 15 |
| E8 | 25 | 16 | 25 (9) | 25 |
| E9 | 10 | 9 | 10 (1) | cerca de 9 |
| E10 | 15 | **3** | 15 (12; tiradas 36) | cerca de 4 |
| E11 | 1 | **0** | **0** (a população é 1) | 0 |
| **Total que conta no portão** | 201 | **154** | **200** (46 novas a validar) | **cerca de 183** |

- **(a) Descartar as 47** (a letra da RD-209, item 3). A promessa fica cumprida por excesso: sai também o que não depende do recorte (as cerca de 29 de mesma categoria). O E4 fica com 5, o E10 com 3 e o E11 vazio.
- **(b) Validar as 47 contra a resposta do inteiro.** O portão mede o recorte, não o inteiro: o grafo do inteiro tem 1,8 GB e o `loadGraph` para em cerca de 512 MB (`tools/precisao/lib.js:80-81`; documentação 5e, seção 3). A verdade iria para uma resposta que o portão nunca vê. **Não dá.**
- **(c) Descartar e repor** com a mesma semente, continuando o mesmo gerador (`mulberry32`) depois das 201, só entre as que não diferem. A primeira passada sai igual à amostra, byte a byte; as reposições estão em `as47.json` (`opcao_c`). O custo: 46 chamadas novas a validar. **O viés:** no E4, a reposição só pode vir das 73 de lista curta (19% da população); no E10, das 1.090, quase todas "para fora" da RD-202. O E10 deixa de ter as lacunas da R1, que são o que ele mede. O E11 não tem reposição.
- **(d) A marca pela categoria, depois da verdade** (proposta minha). O usuário valida as 201 contra o fonte inteiro (o clone em `d15f7e7` tem todo o `server/`), então a verdade nunca depende do recorte. Depois, mecanicamente: **é artefato do recorte a chamada em que a categoria do portão para a resposta do recorte difere da categoria para a resposta do inteiro**, as duas com a mesma verdade validada. Os artefatos ficam na fixture com a marca e o motivo e não contam no portão. A promessa da RD-209 vira "nenhuma contagem do portão depende do recorte", que é o que ela protege. As respostas do inteiro já estão gravadas no `amostra-5f.json` (campo `inteiro`): o portão não precisa ler o inteiro.

**O limite de (d)** [leitura]: a marca vale para o código do 5e. Uma regra nova pode fazer uma chamada que hoje não é artefato passar a sê-lo, ou o contrário (os singletons tirariam 8 das 47 da diferença; seção 6). O remédio já é regra desde a RD-221 ("uma mudança de regra se mede também no Polar inteiro"): o passo que muda a regra mede o inteiro fora do portão e atualiza a marca, se for preciso, com a aprovação do usuário. A R1 continua guardada pelos testes de `crates/librarian-ingest/tests/polar_5e.rs`, mesmo com as lacunas do E10 fora da conta.

## 3. Achado: os arquivos que o leitor de Python não entende [verificado]

**O que é.** A edição do recorte tem 7 diagnósticos `python_parse_error` (`diagnostics.json` do run `20261210-054244`). O extrator devolve o erro do `rustpython-parser 0.4.0` (`crates/librarian-ingest/Cargo.toml:13`; `crates/librarian-ingest/src/extractors/python.rs:54`), e o arquivo fica **sem nenhum símbolo e sem nenhuma chamada**. Nos 7, a linha do erro é um `except A, B:` sem parênteses, válido desde o Python 3.14 (PEP 758; o Polar pede `>=3.14`):

| Arquivo | Linha do erro | `def`/`class` no arquivo | Símbolos na edição |
|---|---|---:|---:|
| `polar/kit/http.py` | `:38` `except TypeError, ValueError:` | 26 | 0 |
| `polar/models/checkout.py` | `:372` | 48 | 0 |
| `polar/order/export.py` | `:77` | 6 | 0 |
| `polar/order/service.py` | `:2775` | 112 | 0 |
| `polar/subscription/export.py` | `:89` | 8 | 0 |
| `polar/worker/_asyncio.py` | `:127` | 15 | 0 |
| `polar/worker/_sqlalchemy.py` | `:33` | 13 | 0 |

**No inteiro** (run `20261210-060311`): 40 arquivos, 37 pelo `except A, B:` e 3 por outros erros, com 1.198 `def`/`class` em 29.826 linhas (lista em `saidas\naolidos-inteiro.txt`).

**O efeito nas respostas** (`scripts\naolidos.js`):
- **As chamadas do recorte cujo alvo, pelo mypy, está num arquivo não lido:** 296. Delas, 267 saem lacuna `NO_CANDIDATE_IN_PROJECT` e 29 tracejadas sem o alvo certo (ex.: `order_service.list(…)`, `tests/order/test_service.py:358`, tracejada para `SubscriptionService.list`). **Nenhuma sai linha cheia, nem para o projeto nem para fora.** O mypy dá "variável" para um método decorado, então essas 296 não contam as 32 `SQLAlchemyMiddleware.get()`. Elas também saem tracejadas sem o alvo: dos 7 métodos `get` do recorte, `OrderService.get` e `SQLAlchemyMiddleware.get` não existem na edição. Ao todo, **pelo menos 328**.
- **As chamadas dentro dos arquivos não lidos:** o mypy vê 1.185 no recorte e 8.872 no inteiro. O Librarian não vê nenhuma; elas não estão na população.
- **O aviso:** o `FILE_NOT_READ` sai no dossiê, um por diagnóstico (`crates/librarian-ingest/src/prepare.rs:335-339`). A resposta de cada chamada diz só `NO_CANDIDATE_IN_PROJECT`, sem dizer que o arquivo não foi lido.
- **Na amostra:** 9 chamadas. Seis do E8 são `order_service.…` e saem lacuna, por exemplo `tests/order/test_service.py:5114`. Três do E4 são `SQLAlchemyMiddleware.get()` e saem tracejadas (`polar/order/tasks.py:146`, `:531`; `polar/subscription/tasks.py:318`).

**O que diz o plano.** A RD-33 manda que, até o parser do Ruff (depois do passo 8, antes de uma empresa), o arquivo que o leitor não entende vire lacuna declarada, e registra: "Nenhum piloto usa essa sintaxe hoje" (`docs/plano/decisoes.md:490`). O Polar usa. O comportamento medido é o que a RD-33 pede: lacuna ou tracejada, nunca linha cheia. O que a RD-33 não previa é o tamanho: no inteiro, 40 arquivos e 8.872 chamadas fora da população. É a D2 (seção 9).

## 4. Item 2: o `__getattr__` (RD-218) [verificado, onde não diz leitura]

**O grep** (`def __getattr__` e `def __getattribute__`, nos `.py`):

| Projeto | Arquivos `.py` | Classes com `__getattr__` | Com `__getattribute__` |
|---|---:|---|---:|
| Polar inteiro | 2.444 | 4: `_AttributeOverlay` (`polar/kit/schemas.py:32`), `Metrics`, `MetricsPeriod`, `MetricsTotals` (`polar/metrics/schemas.py:35`, `:58`, `:81`, só dentro de `if TYPE_CHECKING:`) | 0 |
| Recorte | 269 | 1: `_AttributeOverlay` | 0 |
| Healthchecks | 657 | 0 | 0 |
| Ray tracer | 1 (`target/verify_ingest_artifacts.py`, fora das pastas analisadas) | 0 | 0 |

**As chamadas que passam por elas:**
- `_AttributeOverlay` só é construída uma vez e passada ao Pydantic (`polar/kit/schemas.py:43`); nenhuma chamada de método sobre ela. Nenhuma classe do projeto herda das quatro (grep por `class X(…Base…)`).
- Os `Metrics*` só existem para o verificador de tipos; o código lê os campos por `getattr(period, slug, None)` (`polar/metrics/aggregation.py:13`), sem chamar método.
- **O mypy não dá `__getattr__` como alvo de nenhuma chamada** do Polar inteiro (0 ocorrências em `passo-05e\tipos\tipos-polar-hoje.jsonl`, 48,9 MB).
- **O que a regra vê:** nenhuma chamada com receptor dessas classes; nenhuma linha cheia passa por elas [leitura, pelos três pontos acima].

**O que o método não pega:** `__getattr__` atribuído (`__getattr__ = …`; o grep de `__getattr__` em todo o Polar só acha as 4 definições); o `__getattr__` de módulo (PEP 562, que o grep de `def __getattr__` pegaria; nenhum); o `getattr(obj, nome)(…)` (0 no Polar e no Healthchecks pelo grep `getattr\([^)]*\)\(`).

**Hoje, no teste** (`crates/librarian-ingest/tests/tipos_2_3a.rs:405`): `d.herdado()`, com `Dinamico` que tem `__getattr__`, sai tracejada `unique` para `Base.herdado`. A mesma forma sem `__getattr__` sai "para fora" (`:400`, RD-123). O `__getattr__` é o que segura a linha cheia falsa; a tracejada é o lado seguro.

**As opções**, com o efeito medido: (a) o `__getattr__` como candidata da tracejada; (b) um selo de acesso dinâmico na ocorrência (o `DYNAMIC_ACCESS` é do tipo `Gap`, `crates/librarian-core/src/catalog.rs:80`); (c) lacuna; (d) deixar como está, com o limite escrito. **No portão de hoje e no Polar, as quatro dão o mesmo resultado: nenhuma chamada muda**, porque não há chamada real assim. Só o teste sintético muda com (a), (b) ou (c). Não fiz protótipo: sem caso real, ele não mediria nada.

## 5. Item 4: o Polar no portão [verificado, onde não diz leitura]

### 5.1 Como o portão roda hoje

- Os runs de referência vêm de `DEFAULTS` (`tools/precisao/lib.js:8`): `healthchecks/20261118-061046` e `raytracer/20261118-020654`, ou de `--refs` (`tools/precisao/portao.js:518-520`).
- O projeto é lido na raiz gravada no `run.json` (`rec.root`), e o `HEAD` dele tem de ser o do run de referência (`portao.js:522-526`).
- O portão copia os projetos da `.studio` para uma pasta nova em `%TEMP%` (`lib.js:72-77`, `withStudio` em `:178-190`). Na cópia, gera um run novo (`/api/generate`, `portao.js:533`), mede a população, a amostra, a invariante do `used_by` e as `occKey`, roda o `verify-graph` nas edições antigas (`:541-545`) e confere que a original não mudou.
- As línguas são fixas: `LANGS = { hc, rt }` (`portao.js:16`), e a fixture de cada uma é `amostra-${lang}.json` (`:267`). A regra do portão roda por língua (`:360`) e pula a que a linha de base não tem (`:361`).

### 5.2 O tempo, medido

`scripts\tempo-portao.js`, com as funções do próprio `lib.js` (`copyStudio`, `startStudio`, `loadGraph`, `pool`, `answers`) e o `target/release` do repositório (fontes `184761be…`, as do `HEAD`), sobre uma cópia do `polar-d2` de `%TEMP%\librarian-5e-rtpiP9`:

| Etapa | Tempo |
|---|---:|
| Copiar o projeto (266 arquivos) | 0,2 s |
| `/api/generate` (o run novo) | **16,6 s**; o grafo **igual byte a byte** ao do 5e (`graph_sha256`) |
| `loadGraph` (224 MB) | 0,6 s |
| As respostas da população: 2.501 chamadas `obj.metodo()`, 750 donos | **450 s** (0,6 s por pedido) |
| O `/api/used-by` de 300 dos 6.637 símbolos | 3,0 s; **todos: cerca de 65 s** [estimativa] |

A origem em `%TEMP%` não mudou (`77d5301b…`, 266 arquivos).

**O portão com o Polar** [estimativa]: os cerca de 5 min de hoje (`CLAUDE.md`, Comandos), mais cerca de 17 s para gerar, 450 s para a população, 65 s para o `used_by` e de 1 a 2 min para os donos da amostra que ficam fora da população (testes e chamadas de nome simples, `portao.js:270-279`). Dá **cerca de 15 min**. Se o Polar medir só a amostra, sem a população, ficam cerca de 2 a 3 min a mais (a D5 da seção 9).

### 5.3 Onde vive o run de referência do Polar [leitura]

- **(A) Na `.studio` original, com a chave nova `polar-d2`:** o run `20261210-054244` copiado de `%TEMP%` (266 arquivos, cerca de 235 MB), com o `project.json` (as 15 pastas e as 6 `package_roots` da RD-216). É o mesmo mecanismo do Healthchecks e do ray tracer: a conferência do `HEAD` (`d15f7e7`), o `verify-graph` da edição antiga e o "grafo igual". **Os hashes do Healthchecks e do ray tracer não mudam**, porque o `hashProject` é por chave (`lib.js:23-37`). Entra um quarto hash a conferir (`polar-d2`). A `.studio` original muda (uma pasta nova), com backup antes e a aprovação do usuário.
- **(B) Numa `.studio` à parte** (ex.: `C:\Users\beatl\librarian-gabaritos\studio-polar\`): o portão teria de aceitar duas `.studio`. Isso é mais código e um segundo lugar para backup.
- **(C) Gerado a cada rodada a partir do clone**, com a configuração na fixture: perde o `verify-graph` da edição antiga e o "grafo igual", e o portão cria o projeto toda vez (como nos sintéticos, `portao.js:146-147`).

### 5.4 O que o portão precisa ganhar para o terceiro projeto [leitura]

- `LANGS` e `DEFAULTS` com o terceiro projeto, e a fixture `amostra-polar.json`; o texto do relatório deixa de dizer "Python ou Rust".
- **O filtro dos artefatos** (D1): as chamadas marcadas não contam na amostra.
- **A estimativa da população** (`estimate`, `portao.js:341-350`) pesa por `pop.por_estrato[stratum(a)]` (`:263`), que são resoluções. A amostra do Polar usa estratos E1 a E11, e a estimativa sairia zerada: ela tem de ser adaptada ou pulada no Polar.
- O `facts` continua só no Healthchecks (`portao.js:539`).
- **O limite de cerca de 512 MB do `loadGraph`:** o recorte tem 224 MB; se crescer além disso, o portão não o lê (`lib.js:81`). Fica escrito na spec.
- **O hash das fontes não muda** com o `tools/precisao/` (o `sourceHash` só olha `crates/`, `Cargo.toml` e `Cargo.lock`, `lib.js:224-245`). Muda só se entrar código em `crates/`.
- **O `CLAUDE.md`, Comandos:** a linha do portão (o tempo, o terceiro projeto, a quarta conferência de hash). **Nota:** o `CLAUDE.md:44` ainda diz "Fontes `801faa6b…` (244 arquivos), desde o passo 5d", e o 5e fechou com `184761be…` (245). O `CLAUDE.md` fica fora do commit desta sessão; o 5f corrige as duas coisas.

### 5.5 As `.studio` de `%TEMP%` [leitura]

- **O recorte** (`librarian-5e-rtpiP9`) serve de origem do run de referência em (A). Depois de copiado e conferido, pode ser apagado.
- **O inteiro** (`librarian-5e-08BJds`, mais de 1,8 GB) serviu à comparação. As respostas dele já estão no `amostra-5f.json`, e ele se gera de novo do clone em cerca de 9 min (546 s, `docs/reports/passo-05e/parada-2.md`, seção 6) quando um passo precisar medir o inteiro (RD-221).
- **A geração cortada** (`librarian-5e-vjBMmq`) não serve para nada.

Proposta: apagar as três no fechamento do 5f, com a sua autorização, depois de o run de referência estar na `.studio` e conferido. Nesta sessão não apago nada.

## 6. Item 3: os singletons de serviço (RD-204) [estimativa, salvo onde diz verificado]

**Os números do 5e** [verificado: `docs/reports/passo-05e/parada-2.md`, seção 7]: o alcance perdido no recorte é 1.018 (o mypy dá um alvo só e o Librarian dá tracejada ou lacuna). Desses, 766 estão no E8.

**A regra nova, lida do fonte** (`scripts\singletons.js`, por expressão regular; não é a regra):
- um singleton é `nome = Classe(…)` no nível 0 de um `.py`, com `nome` atribuído uma vez só no nível 0 e `Classe` uma classe do projeto;
- a chamada é `cabeça.método(…)`, com a cabeça importada de um singleton ou definida no mesmo arquivo;
- o método é procurado na classe e nos ancestrais do projeto.

| | Recorte | Inteiro |
|---|---:|---:|
| Singletons no fonte (`Classe` do projeto) | 490 no Polar inteiro, 110 de `…Service` | |
| Chamadas por um singleton | 933 | 5.712 |
| O método na própria classe | 564 | 4.758 |
| O método num ancestral do projeto | 0 | 4 |
| Sobrescrito por uma subclasse (despacho) | 0 | 1 |
| Bloqueadas (arquivo fora do recorte ou não lido, seção 3) | 368 | 911 |
| **Linhas cheias novas** | **564** (todas eram tracejadas) | **cerca de 4.762** (3.458 eram tracejadas, 1.304 lacunas) |
| O mypy, nas novas | concorda em 563, discorda em 0, sem alvo em 1 | não medido |

- **No recorte:** `SubscriptionService` 478, `BillingEntryService` 45, `BillingIntervalService` 24, `InvoiceService` 16, `ReceiptService` 1. O `order_service` (284 chamadas) fica de fora porque `polar/order/service.py` não é lido (seção 3).
- **No inteiro:** à frente estão `SubscriptionService` 521, `DeclarativeConfigService` 340, `CheckoutService` 333 e `OrganizationService` 293.
- **Na amostra:** 12 das 25 do E8 mudariam de tracejada para linha cheia (8 delas estão entre as 47; com a regra, deixariam de diferir do inteiro). As outras 13 são `order_service` (6, não lido) e `repository`/`…_repository` (7, outra forma, a do `from_session`).

**O que o método não pega:** o singleton atribuído dentro de um `if` ou `try`; uma classe com o mesmo nome em dois arquivos (37 chamadas no inteiro ficaram de fora por isso); métodos criados por decorator ou por atribuição; a linearização exata das RD-221 e RD-224, só aproximada. O `Settings` (139 chamadas no inteiro) entra porque `settings = Settings()` tem a mesma forma.

**Antes ou depois do 6** [leitura]:
- **Depois do 6:** o veredito guardado é imutável (RD-52). Uma regra nova faz uma edição nova com vereditos novos para essas chamadas, cerca de 4.762 no Polar inteiro. Todo visto dado a uma dessas tracejadas vira "a revisar", porque a lista de candidatas muda (spec-06, itens 3 e 4). A carga inicial gerada das fixtures (RD-55) também é refeita.
- **Antes do 6:** um passo de regra com `--previsao` (as 12 do E8 de `ambigua` a `correta`, se a verdade validada confirmar), medido também no inteiro (RD-221).

## 7. Item 5: as fixtures [verificado, onde não diz leitura]

### 7.1 O formato de hoje e o da amostra do 5e

| Campo | `amostra-hc.json` / `amostra-rt.json` | `amostra-5f.json` |
|---|---|---|
| cabeçalho | `projeto`, `fonte`, `selecao`, `chamadas` | `semente`, `gerador`, `tamanhos`, `populacao`, `sorteadas`, `difere_do_inteiro`, `difere_por`, `chamadas` |
| `id` | `HC-01`…, `RT-01`… | **falta** |
| `parte_c` | sim (as 30 originais) | **falta** (seria `false`) |
| `estrato` | o nome do passo que o criou | `E1`…`E11` |
| `ocorrencia` | `path@início-fim` | `occKey` (o mesmo valor, outro nome) |
| `local` | `path:linha` | `onde` (o mesmo, outro nome) |
| `texto` | sim | sim |
| `dono` | sim | **falta** (sai do grafo) |
| `linha_de_base` | `resolution`, `candidates` (número), `alvos` | `librarian` (sem `candidates`; com `certainty`, `basis`, `reason`, `gap`, `out`, `module_not_analysed`) |
| `verdade` | `alvo`, `externo`, `ambigua`, `relacao`, `executor`, `observacao` | `null` |
| `certeza`, `justificativa`, `verdade_validada_por` | sim | **faltam** |
| `observacao` | 1 entrada no HC | — |
| só no 5e | — | `forma`, `mypy`, `inteiro`, `difere_do_inteiro`, `difere_em` |

**As formas da verdade hoje:** no Healthchecks, `externo` 64, `alvo` 92, `alvo`+`relacao` 6, `ambigua` 5 (4 com `observacao`), `alvo`+`executor` 1, `externo`+`executor` 3; no ray tracer, `alvo` 54 e `externo` 16. **A `certeza`:** `alta` 239, `baixa` 2. **O `verdade_validada_por`** segue a forma `usuário (DD/MM/AAAA, <onde>[; conferido no editor])`.

**As categorias do veredito** (`CATS`, `tools/precisao/portao.js:17`): `correta`, `link_falso`, `candidatos_falsos`, `ambigua`, `sem_candidato`, `fora_certa`, mais `ocorrência não encontrada` (`:282`). O portão as calcula da verdade, sem as guardar na fixture (`classify`, `:72-80`). As da auditoria dos fatos (`nao_depende`, `correto`, `suspeito`, `errado`, `:109-120`) são outra coisa (a Parte E).

### 7.2 A proposta: `tools/precisao/fixtures/amostra-polar.json` [leitura]

```json
{
 "projeto": "polar-d2",
 "fonte": "polarsource/polar @ d15f7e7 (server/), o recorte de 15 pastas (RD-200), com as package_roots da RD-216",
 "selecao": "docs/reports/passo-05e/dados/amostra-5f.js, semente 20261210 (RD-207); a verdade validada no passo 5f; artefatos do recorte pela regra da D1",
 "chamadas": [
  {
   "id": "PL-001", "parte_c": false, "estrato": "E1",
   "ocorrencia": "tests/subscription/test_service.py@120550-120557",
   "local": "tests/subscription/test_service.py:3147",
   "texto": "utc_now", "dono": "<do grafo>",
   "linha_de_base": { "resolution": "import", "candidates": 1, "alvos": ["utc_now (polar/kit/utils.py:5)"] },
   "verdade": { "alvo": "utc_now (polar/kit/utils.py:5)" },
   "certeza": "alta", "justificativa": "…",
   "verdade_validada_por": "usuário (DD/12/2026, lote 1 do 5f; conferido no fonte)",
   "artefato_do_recorte": null,
   "registro_5e": { "mypy": { "…": "…" }, "inteiro": { "…": "…" } }
  }
 ]
}
```

- Os campos que o portão já lê ficam iguais aos do Healthchecks. Os ids vão de `PL-001` a `PL-201`, na ordem da amostra.
- **`artefato_do_recorte`:** `null`, ou `{ "grupo": "G2a", "categoria_no_recorte": "…", "categoria_no_inteiro": "…" }`. O portão não conta a chamada quando há marca.
- **`registro_5e`:** o mypy e a resposta do inteiro, só como registro; o portão não lê.
- **O alvo** escrito como o portão o mostra (`show`, `portao.js:28`): `Rótulo (caminho:linha)`. A primeira rodada do portão confere: um alvo mal escrito aparece como categoria errada.

### 7.3 Como a linha de base é regravada [leitura, pelo que o 5d fez]

1. **O portão contra a linha de base de hoje, com o Polar novo.** O Polar não conta, porque a linha de base não o tem (`portao.js:361`). O Healthchecks e o ray tracer têm de sair sem nenhuma mudança de categoria.
2. **O relatório mostra as contagens do Polar**, que viram o ponto de partida: as categorias, os artefatos à parte e o `link_falso` que houver.
3. **Você aprova** com a palavra escrita.
4. **`--gravar-base`** (`portao.js:566-571`).
5. **O portão de novo, contra a linha de base nova:** APROVADO, sem mudança.

## 8. Item 6: o que olhar em cada chamada [leitura, com os exemplos verificados no fonte]

### 8.1 O que a sessão entrega por chamada (a "ficha")

A sessão extrai, para cada chamada:
- o trecho do fonte, com a linha da chamada marcada;
- **a ocorrência inteira**, do início ao fim: numa cadeia, o método chamado é o **último** antes do parêntese, não o primeiro (exemplo 3);
- a declaração do receptor (a atribuição, o parâmetro com o tipo ou o import);
- a classe e as bases, com `arquivo:linha`;
- as candidatas do Librarian, com o local;
- o alvo do mypy;
- uma **proposta** de verdade, marcada como proposta (DEC-22).

### 8.2 As perguntas, em ordem

1. **Qual é a chamada?** O nome chamado e o receptor (lido na ocorrência inteira).
2. **O que é o receptor?** De onde vem: parâmetro anotado, atribuição, import, `self` ou `cls`, retorno de outra chamada.
3. **Qual é o tipo dele no ponto da chamada?** Inclusive o estreitamento por `isinstance` ou `assert` antes da chamada.
4. **O método está no projeto ou fora?** Procure na classe e nas bases, na ordem do Python. Se tudo for de fora (biblioteca, builtin), a verdade é `externo`.
5. **Se está no projeto, alguma subclasse sobrescreve?** Procure no Polar inteiro, não só no recorte. Se mais de um corpo pode rodar, a verdade é `ambigua` (com a lista); senão, `alvo`.
6. **É construção, decorator ou chamada?** A `relacao` (`instancia`, `decora`), como no Healthchecks (DEC-39, DEC-40).
7. **Quanta certeza?** `alta`, ou `baixa` com o porquê.

**Como a resposta vira categoria** (o portão faz a conta; `portao.js:72-80`):
- linha cheia para o projeto com o alvo certo → `correta`; com outro alvo → `link_falso`;
- "para fora" com a verdade `externo` → `fora_certa`; com um alvo do projeto → `link_falso`;
- tracejada com a verdade entre as candidatas → `ambigua`; sem ela → `candidatos_falsos`;
- lacuna sem candidata → `sem_candidato`; lacuna acima do limite → `ambigua` (verdade no projeto) ou `candidatos_falsos` (verdade `externo`).

**Por estrato, o que pesa mais:**
- **E1 e E7** (linha cheia para o projeto): as perguntas 3 e 5. Aqui mora o `link_falso`.
- **E2 e E6** ("para fora"): a pergunta 4. Confirme que o nome não é do projeto (o caso da RD-202).
- **E3 e E4** (tracejadas): as perguntas 3 e 5. O `isinstance` decide muitas (exemplo 2).
- **E5 e E9** (lacunas): as perguntas 1 e 4. Leia a cadeia inteira (exemplo 3).
- **E8** (singletons e repositórios): a pergunta 2. O singleton é `nome = Classe()` no fim do `service.py`; o repositório vem do `from_session`, que devolve `Self`.
- **E10** (o que o 5e mudou) e **E11**: a pergunta 4. O alvo pode estar fora do recorte; escreva-o com o local do Polar inteiro.

**O papel do mypy:** é uma pista, não a verdade.
- Quando ele concorda com o fonte, a ficha diz isso.
- Quando ele discorda do Librarian, a ficha mostra os dois e a pergunta que decide. Ex.: `self.get_one_or_none(statement)`, `polar/kit/repository/base.py:359`. O mypy dá `RepositoryProtocol.get_one_or_none` (o protocolo); o Librarian, `RepositoryBase.get_one_or_none`. O corpo que roda é o da classe, não o do protocolo.
- Quando ele não dá alvo ("variável", para um método decorado como o `@classmethod`; "any"), a decisão é só do fonte.
- Se ele contrariar o fonte, vale o fonte, e a `justificativa` diz por quê.

### 8.3 Três chamadas reais, preenchidas como exemplo

**Exemplo 1, linha cheia (E1).** `polar/models/product_price.py:319`:

```python
        return self._apply_cap(self.unit_amount * billable_units, label)
```

- **O Librarian:** linha cheia `type` → `MeteredPrice._apply_cap (polar/models/product_price.py:288)`. **O mypy:** o mesmo.
- **No fonte:** o método está em `class ProductPriceMeteredUnit(MeteredPrice, ProductPrice)` (`:298`), então `self` é `ProductPriceMeteredUnit`. O `_apply_cap` existe só em `MeteredPrice` (`:288`; grep `def _apply_cap` em `polar/`: 1). Nenhuma classe herda de `ProductPriceMeteredUnit` (grep em `polar/`; não pega `tests/`).
- **A proposta:** `verdade: { "alvo": "MeteredPrice._apply_cap (polar/models/product_price.py:288)" }`, `certeza: alta` → categoria **`correta`**.

**Exemplo 2, tracejada (E4).** `polar/models/order_item.py:104-106`:

```python
        elif isinstance(price, ProductPriceUnit):
            assert units is not None, "units must be provided for unit-based prices"
            amount = price.calculate_amount(units)
```

- **O Librarian:** tracejada `SAME_NAME_CANDIDATES` → `ProductPriceSeatUnit.calculate_amount (:432)` | `ProductPriceUnit.calculate_amount (:488)`. O tipo escrito é `ProductPrice`; o `isinstance` não é lido.
- **O mypy:** `ProductPriceUnit.calculate_amount (polar/models/product_price.py:488)`, pelo estreitamento.
- **No fonte:** o `isinstance` da linha 104 estreita `price` para `ProductPriceUnit` (`:452`), que define `calculate_amount` em `:488`. Nenhuma classe herda dela (grep em `polar/`).
- **A proposta:** `verdade: { "alvo": "ProductPriceUnit.calculate_amount (polar/models/product_price.py:488)" }`, `certeza: alta` → categoria **`ambigua`** (a verdade está entre as candidatas; a tracejada não mente, só não decide).

**Exemplo 3, lacuna (E5).** `polar/subscription/repository.py:829-841`, a ocorrência `@31100-31629`:

```python
        statement = (
            self.get_base_statement()
            .where(
                Subscription.status == SubscriptionStatus.active,
                …
            )
            .options(*options)
```

- **O Librarian:** lacuna `NO_CANDIDATE_IN_PROJECT`. **O mypy:** sem alvo ("variável": o `options` do SQLAlchemy é decorado).
- **No fonte:** a ocorrência vai de `self.get_base_statement()` até `.options(*options)`, e **a chamada é o `.options(…)`**. O texto da amostra mostra a primeira linha, o que engana. O receptor é um `Select` do SQLAlchemy (o `get_base_statement` devolve `Select[M]`, `polar/kit/repository/base.py:209`). As outras duas ocorrências da mesma linha são o `get_base_statement()`, linha cheia `type`, e o `.where(…)`.
- **A proposta:** `verdade: { "externo": "sqlalchemy: Select.options" }`, `certeza: alta` → categoria **`sem_candidato`**.

### 8.4 O registro do veredito [leitura]

- **Onde o usuário registra:** uma tabela por lote, em `docs/reports/passo-05f/lote-N.md`. Cada linha leva o id, o `ARQUIVO:linha`, a resposta do Librarian, o mypy, a proposta do agente (marcada como proposta) e duas colunas suas: **"verdade"** (`ok`, ou a correção) e **"como conferiu"** (`fonte` ou `tabela`). A sessão transcreve para o `amostra-polar.json`; você não edita o JSON.
- **Os lotes**, das linhas cheias para as lacunas, porque o `link_falso` mora nas linhas cheias:

| Lote | Estratos | Chamadas |
|---|---|---:|
| 1 | E1, E6 | 45 |
| 2 | E2, E7 | 40 |
| 3 | E3, E4 | 40 |
| 4 | E8, E10, E11 | 41 |
| 5 | E5, E9 | 35 |
| | **Total** | **201** |

- **A RD-155 no `verdade_validada_por`:**
  - `usuário (DD/12/2026, lote N do 5f; conferido no fonte)` só quando você abriu o fonte;
  - `usuário (DD/12/2026, lote N do 5f; extraído pelo agente, conferido pelo usuário sobre a tabela)` quando conferiu sobre o trecho que a sessão extraiu.

## 9. Item 7 e as decisões

### 9.1 O tamanho do 5f [leitura]

- **A validação** (sem código): 5 lotes, cerca de 200 chamadas. Com a ficha pronta, de 1 a 2 min por chamada: **de 4 a 7 h do seu tempo**, em 5 paradas. Cabe numa sessão longa ou em duas.
- **O código** (`tools/precisao/`, sem `crates/`): o `amostra-polar.json` gerado da amostra com a verdade, a chave `polar-d2` na `.studio`, o terceiro projeto no portão (o filtro dos artefatos, a estimativa), a linha de base regravada, o `CLAUDE.md` e o `tools/precisao/README.md`. **Uma sessão**, com as rodadas do portão de cerca de 15 min.
- **O `__getattr__`:** nada, se a D3 ficar em (d).
- **Os singletons:** uma regra nova não cabe no mesmo passo da verdade sem confundir a linha de base (D4).

### 9.2 As decisões

As decisões D1 a D6 foram trazidas no chat, com a analogia, as opções, o custo e a recomendação. As escolhas do usuário (10/12/2026) estão em [parada-2.md](parada-2.md), seção 1, e no `decisoes.md` como RD-226 a RD-231.

## 10. A `.studio` original no fim [verificado]

Conferida no fim da Parada 1, igual à do começo: Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `facts.jsonl` `57a5546d…`. A `.studio` continua com as duas chaves (`healthchecks`, `raytracer`). No repositório, só `docs/reports/documentacao-5f/` é novo (`git status`).

## 11. O que mudou em cada crate (RD-91)

Nada. Nenhum arquivo de `crates/` foi tocado.
