# Passo 5e, Parada 1: o ambiente e a previsão

**Data:** 09/12/2026. **Sessão:** a mesma da Parada 0. **Spec:** [spec-05e-polar.md](../../plano/spec-05e-polar.md).

**Nada mudou em `crates/` no repositório.** As mudanças 1 e 2 foram medidas num protótipo, numa cópia de `HEAD` no scratchpad, ligado por chaves. A `.studio` original não foi escrita. As edições dela foram copiadas para fora, só para leitura (seção 10). As fixtures e a linha de base não mudaram. Os scripts e as saídas ficam em `C:\Users\beatl\librarian-gabaritos\passo-05e\` (com `LEIAME.txt`).

## 0. O que veio da Parada 0 e do chat [verificado]

**A capa:**
- Dois commits, com push.
  - `1dd0262b31deab422d7ee5b3980d80aef51e9b89`: os READMEs passam a usar `docs/img/cover/cover.png` e `cover-pt-br.png`; saem `docs/img/cover/base.png`, `docs/img/cover/cover.html` e `docs/img/librarian-cover-pt-BR.jpg`.
  - `e890a2f7586a1e461e9aa9bbb2b5bc2705514372`: saem `docs/img/capa.png`, `cover-en.png`, `cover-pt-BR.png` e `librarian-cover-en.jpg`.
  - Antes do push, `git log origin/main..HEAD` mostrou só esses dois.
- As referências conferidas, por `git grep -n -F <nome>` no repositório inteiro:
  - a `librarian-cover-pt-BR.jpg` só aparecia em texto histórico (`docs/plano/decisoes.md:1206`, `docs/reports/passo-01/parada-2.md:198`);
  - as quatro do segundo commit, só em `CONTEXTO-CONTINUIDADE.md:698` e `docs/reports/mapeamento/01-mapa-geral.md:194`.
- **Ficou** a `docs/img/studio.png`: o `STUDIO.md:3` a exibe.
- O que o grep não pega: um caminho montado em tempo de execução, arquivos fora do Git e links de fora do repositório.
- **CI do push:** run `48416329316` (`e890a2f`). Os jobs `test (ubuntu-latest)` e `test (windows-latest)` estão `completed`/`success`, conferidos pela API pública.

**O `venv-polar`** (autorizado):
- `uv sync --locked --python 3.14.10` em `C:\Users\beatl\librarian-gabaritos\polar\server\`, com `UV_PROJECT_ENVIRONMENT=C:\Users\beatl\librarian-gabaritos\venv-polar`.
- Saída 0 em 50 s; 244 pacotes, inclusive os 15 do OpenTelemetry por git; 485 MB. O log está em `passo-05e\uv-sync.log`.
- O clone do Polar continua limpo (`git status --short --ignored` vazio).

## 1. Item 1: o Python, o mypy e o inventário dos builtins [verificado]

**O Python e o mypy:**
- **A divergência da spec:** a spec cita a documentação do Python **3.14.11**; o `venv-polar` usa o **3.14.10** (`3.14.10 (main, Oct 26 2026, 14:10:46) [MSC v.1944 64 bit (AMD64)]`). É o que já estava instalado, e foi decisão sua no chat.
- **A régua do Polar** usa o mypy **2.4.1** do `uv.lock` do Polar (`uv.lock:2534-2535`), com o pydantic 2.14.4.
- **No Healthchecks**, a régua usou o mesmo mypy **2.4.1**, no `venv-hc`, com o mesmo Python 3.14.10 (`C:\Users\beatl\librarian-gabaritos\passo-00\saida\versoes.json:36-37`).

**O inventário** (`passo-05e\scripts\inventario_builtins.py`; `dir(builtins)` com o `site` carregado, contra a lista lida de `crates/librarian-ingest/src/resolve.rs:124-145`):
- **153 nomes iguais**: os da lista estão todos no módulo, e a lista não tem repetidos.
- **7 a mais no módulo:**
  - os 5 dados de módulo: `__doc__`, `__loader__`, `__name__`, `__package__`, `__spec__`;
  - `__build_class__`, o gancho da instrução `class`;
  - `_IncompleteInputError`, uma exceção privada.
- **Nenhum dos 7 é chamado** no Polar (o `server/` inteiro) nem no Healthchecks [verificado por grep de `\b(nome)\s*\(` nos `.py`]. O que o grep não pega: uma chamada por `getattr(builtins, "…")` ou por outro apelido.
- **Sua decisão (D1-1, opção a):** a lista fica como está, e o código explica os 7 ao lado dela, citando a RD-197. Pela regra da sessão (código em cópia até você validar a Parada 1), o comentário entra no repositório na Parada 2. O texto proposto, em inglês (RD-20), ao lado de `PYTHON_BUILTINS`:

  ```rust
  /// Step 5e (RD-199, RD-197): the inventory of the `builtins` module of Python 3.14.10 (`dir(builtins)`, with the
  /// `site` module) has these same 153 names and 7 more, left out on purpose: the five attributes every module has
  /// (`__doc__`, `__loader__`, `__name__`, `__package__`, `__spec__`), the hook of the `class` statement
  /// (`__build_class__`) and a private exception (`_IncompleteInputError`). None is in the documentation the list
  /// cites. A call to one of them that no scope binds stays a gap.
  ```

## 2. Como medi [verificado]

- **O protótipo** (`passo-05e\scripts\prototipo5e.js`): numa cópia de `HEAD` (`git archive`), com o medidor do 5d (`docs/reports/passo-05d/dados/parada-1/medidor.js`) e o campo da documentação 5e (`documentacao-5e\scripts\medidor5e.js`). As chaves:
  - `LIB5E_MUDA=1`: a R1 e a R2 no `project_module` (`resolve.rs:1536-1539`). É por ele que passam o receptor módulo (`:1178`, `:1187`), o nome (`python_from`, `:2150`; `python_alias`, `:2189`) e, por eles, a base de classe: o `Undecided` cai em `Base::Unknown` (`:1740`), e `chain_classes` dá `None` (`:1881`).
  - `LIB5E_MUDA=2`: o "fim do caminho" (`:1525`) só para uma raiz R1 ou R2, ou para o layout `…/src/<módulo>/` com o módulo logo depois do `src/`.
  - `LIB5E_MUDA=3`: o achado da seção 5.
  - `LIB5E_RAIZES`: as raízes declaradas (R2).
  - Sem chave, o código de hoje.
- **Conferido:** sem chave, a cópia dá as mesmas respostas, chamada a chamada, que o medidor da documentação 5e (`documentacao-5e\med\*-base.jsonl`): Healthchecks 16.287, ray tracer 2.545 e recorte do Polar 17.136, todas iguais.
- **Os runs** (as cópias da `.studio` da documentação 5e, em `%TEMP%`; os ids no `LEIAME.txt`):
  - Healthchecks `20261209-185400` e ray tracer `20261209-185408` (`librarian-precisao-IqZzRu`);
  - o recorte do Polar `polar-d2` `20261209-212519` (`librarian-precisao-Zq2qKH`);
  - o Polar inteiro `20261209-185408` (`librarian-precisao-IqZzRu`).
  - Para o portão, as **edições da `.studio` original** foram copiadas para `passo-05e\orig-copia\` (seção 10).
- **A chave de comparação:** `caminho@início-fim`, como na documentação 5e.
  - No Polar inteiro, 32 chaves se repetem: uma `call_observed` e uma `method_call_observed` com o mesmo trecho, por exemplo `scripts/drop_frame_ancestors_enforced_flag.py@1011-1107`. Lá a comparação usa a `occ`.
  - No recorte, no Healthchecks e no ray tracer não há repetição, e nenhuma das 32 cai num arquivo do recorte.
- As listas completas de cada chamada que muda estão em `passo-05e\cmp\` (`hc-m2.json`, `pd2-m1.json`, `pd2-m2.json`, `pd2-m12.json`, `pd2-m12-m123.json`, `pd2-r2.json`, `pt-m2.json`, `conta126-m12.json`).

## 3. Item 2: as mudanças medidas nos três projetos [verificado]

| | Mudança 1 (R1 + R2) | Mudança 2 (o "fim do caminho") | As duas | + a chave 3 (seção 5) |
|---|---:|---:|---:|---:|
| Healthchecks (16.287 chamadas) | **0** | **15** | 15 | 15 |
| Ray tracer (2.545) | **0** | **0** | 0 | 0 |
| Recorte do Polar (17.136) | **2.423** | **1.041** | 3.464 | 3.465 |

### 3.1 Healthchecks: as 15 da mudança 2

Todas vão de **lacuna `NO_CANDIDATE_IN_PROJECT` a "para fora" (`basis: import`)**, e todas estão certas. Hoje, o import de um módulo da biblioteca padrão ou de um pacote de fora cai num subpacote do projeto com o mesmo nome (`hc/integrations/signal/`, `email/`, `apprise/`; `hc/lib/html.py`, pelo "fim do caminho"):

| Raiz | Chamadas | Onde |
|---|---:|---|
| `signal` | 9 | `hc/api/management/commands/sendalerts.py:180`, `:197`, `:198`; `smtpd.py:143`, `:147`, `:148`; `sendreports.py:96`, `:106`, `:107` |
| `email` | 4 | `hc/api/management/commands/smtpd.py:77`; `hc/front/views.py:786`; `hc/api/views.py:900` (`message_from_bytes`); `hc/integrations/email/transport.py:58` |
| `html` | 1 | `hc/lib/html.py:76` (`unescape`), o caso que a spec previa |
| `apprise` | 1 | `hc/integrations/apprise/transport.py:21` (`apprise.Apprise()`) |

A spec previa só o `hc/lib/html.py:76`, porque a documentação 5e contou só o caso do nome importado. Nenhuma das 15 está nas fixtures (seção 10).

### 3.2 Ray tracer

Nada muda. A R1 e a R2 só agem no Python (`project_module` é só do Python), e o "fim do caminho" é do `module_file`, também do Python.

### 3.3 Recorte do Polar, mudança 1 (R1 + R2): 2.423 chamadas

| Transição | Chamadas | Por raiz | Por forma |
|---|---:|---|---|
| "para fora" → lacuna | 2.274 | `tests.*` 1.692; `polar.*` 520; `polar_currency` 18; sem import 44 (as `super()`) | nome simples 2.104; receptor 126; `super()` 44 |
| "para fora" → tracejada | 100 | `polar.*` 99; sem import 1 | receptor 96; nome simples 4 |
| tracejada → tracejada (só o motivo) | 48 | | os alvos não mudam: 47 de `RECEIVER_TYPE_NOT_WRITTEN` a `SAME_NAME_CANDIDATES` (o receptor vem de um módulo do projeto, não de fora; ex.: `polar/billing_entry/service.py:380`, `price_repository.get_by_id(…)`) |
| "para fora" → **linha cheia** | **1** | | `polar/models/oauth2_token.py:84`, **falsa** (seção 5) |

- **A R2 sozinha** (o recorte com e sem `LIB5E_RAIZES`) muda **exatamente as 18 de `polar_currency`**, de "para fora" a lacuna. As outras raízes declaradas não aparecem nos imports do recorte.
- **O detalhe** "módulo do projeto fora das pastas analisadas": o protótipo o acha pelo import do primeiro nome em **2.230 das 2.274** lacunas novas.
  - Os módulos mais comuns: `tests.fixtures` 1.687, `polar.product` 129, `polar.reducer` 56, `polar.event` 54, `polar.meter` 41 e `polar.exceptions` 41.
  - As 44 `super()` não têm import no caminho. Na Parada 2, o detalhe delas vem do import da base de classe.
- **As 100 tracejadas** caem na regra do nome (`unique` ou homônimos), o que a spec aceita. Exemplo: `polar/billing_interval/service.py:382`, `reducer_service.seal_usage(…)` → `unique` `BillingIntervalService.seal_usage`, a candidata de mesmo nome que existe no recorte. A verdade está fora do recorte (`polar.reducer`); é o E8 (seção 12).

### 3.4 Recorte do Polar, mudança 2: 1.041 chamadas

| Transição | Chamadas | Por raiz |
|---|---:|---|
| lacuna → "para fora" | 1.002 | `sqlalchemy` 967, `json` 18, `math` 11, `jwt` 3, `csv` 1, sem import 2 |
| tracejada → "para fora" | 37 | `sqlalchemy` 37 |
| **linha cheia → "para fora"** | **1** | `jwt`: `polar/kit/jwt.py:77`, `jwt.decode(…)`, que hoje vai para `polar/kit/jwt.py:106` |
| tracejada → tracejada (só o motivo) | 1 | `polar/order/repository.py:159`, de `SAME_NAME_CANDIDATES` a `RECEIVER_TYPE_NOT_WRITTEN` (`func` passa a ser de fora) |

As 2 sem import:
- `polar/kit/jwt.py:66` (`DecodeError`, apelido de `jwt.DecodeError` em `:14`);
- `polar/kit/encryption.py:235` (`super().__init__()`, de uma base de fora).

As duas estão certas.

## 4. Item 2: a conta da seção 12.6 refeita [verificado]

As "para fora" falsas: "para fora" no recorte com o código de hoje e não "para fora" no Polar inteiro (os runs da documentação 5e, código do 5d). O script é `conta126.js`, e a saída, `cmp\conta126-m12.json`.
- O script acha 2.434.
- 52 são o achado 4.2 ao contrário, que a seção 12.6 deixou de fora (`fastapi` 37, `logfire` 15): no inteiro o import cai no SDK ou em `polar/logfire.py`, e o recorte está certo.
- **Sobram as 2.382 da spec.** Com as mudanças 1 e 2:

| Raiz | Falsas | → lacuna | → tracejada | → "para fora" |
|---|---:|---:|---:|---:|
| `tests.*` | 1.692 | **1.692** | 0 | 0 |
| `polar.*` | 619 | **520** | **99** | 0 |
| `polar_currency` | 18 | **18** | 0 | 0 |
| receptor sem import: `super()` | 48 | **44** | 0 | **4** |
| receptor sem import: os mixins | 5 | 0 | 0 | **5** |
| **Total** | **2.382** | **2.274** | **99** | **9** |

- **As 44 `super()`** viram lacuna pela R1 até a base de classe (`resolve.rs:1730` não precisou de mudança: o `Undecided` do `python_from` já cai em `_ => Base::Unknown`, `:1740`).
- **As 4 `super()` que ficam "para fora" estão certas:** `polar/kit/routing.py:20`, `:59`, `:99` e `polar/kit/versioning.py:527`, todas `super().__init__(path, endpoint, **kwargs)` numa subclasse de `APIRoute`, que vem de `fastapi.routing` (`polar/kit/routing.py:9`, `:17`). O Polar inteiro dá lacuna ali só porque, com o código de hoje, toma o `fastapi` pelo SDK (o achado 4.2). Com a mudança 2, o inteiro também passa a "para fora" [leitura, pela mesma regra].
- **As 5 dos mixins** (`polar/kit/repository/base.py:311`, `:315`, `:371`, `:375`, `:422`) ficam "para fora", como a spec previa: o limite da RD-209.
- **Nenhuma das 2.382 sai linha cheia.**

## 5. Achado: com a R1, uma linha cheia falsa nova pelo `fits` do Python [verificado]

**A chamada:** `self.is_expired()` em `polar/models/oauth2_token.py:84`.
- A classe é `OAuth2Token(RecordModel, OAuth2TokenMixin, SubTypeModelMixin)` (`:17`).
- O `is_expired` vem do `OAuth2TokenMixin` do authlib (`:4`).
- **Hoje:** "para fora" por tipo, certo.
- **Com a R1:** linha cheia por tipo para `CustomerOAuthAccount.is_expired` (`polar/models/customer.py:104`), **falsa**.

**O caminho** (pela leitura, com o campo `ch` do medidor):
1. O `SubTypeModelMixin` vem de `polar.oauth2.sub_type`, fora do recorte. Com a R1, a base vira `Base::Unknown`, e a cadeia não diz nada (`Chain::Unknown`).
2. No `resolve`, com uma candidata só, a linha cheia "type" sai quando `!types.is_empty() && self.fits(to, &types)` (`resolve.rs:2517-2519`).
3. O `fits` (`:1091-1097`) depende do `owner_of` (`:777-784`), que só conhece `impl` e `trait` (Rust). Para um método Python, ele dá `None`, e o `fits` devolve `true` para **qualquer** alvo.

**Quanto isso pesa hoje** [verificado com o campo `ch`]:

| | Linhas cheias "type" do Python com a cadeia `Unknown` | Caso |
|---|---:|---|
| Healthchecks | 2 | `hc/api/models.py:758`, `:765`, `self.GetBodyError()` → `Ping.GetBodyError`, a classe aninhada da própria `Ping`: certas |
| Recorte do Polar, hoje | 0 | |
| Recorte do Polar, com as mudanças | 1 | a falsa acima |

**A correção medida** (chave 3): no Python, com a cadeia `Unknown`, esse caminho só dá linha cheia quando o alvo é da própria classe do receptor; senão, fica `unique` (tracejada, `SINGLE_SAME_NAME_CANDIDATE`).
- Efeito: **1 chamada** nos três projetos, a falsa, que vira tracejada.
- As 2 do Healthchecks ficam linha cheia.
- Uma primeira versão, sem a condição da cadeia, tirava também a linha cheia certa de `polar/models/order_item.py:84` (`price.get_unit_noun(units)`, estreitado por `isinstance`, `:83`). A versão medida não a toca.
- É a decisão D1-2.

## 6. Item 2: as linhas cheias do "fim do caminho" e os dois casos citados [verificado]

**No Polar inteiro** (`pt-hoje` contra `pt-m2`, pela `occ`): a mudança 2 tira **14 linhas cheias**, todas para "para fora" (`basis: import`):

| Raiz | Linhas cheias | Onde |
|---|---:|---|
| `jwt` | 9 | `polar/kit/jwt.py:77`; `polar/oauth2/grants/token_exchange.py:178`, `:207`; `tests/backoffice/auth/test_endpoints.py:93`; `tests/auth/sso/test_flow.py:97`; `tests/oauth2/endpoints/test_oauth2.py:1992`; `tests/oauth2/grants/test_token_exchange.py:49`, `:271`; `tests/kit/test_signer.py:199` (`pyjwt.decode`) |
| `logfire` | 2 | `polar/logfire.py:302` (`instrument_fastapi`), `:317` (`instrument_sqlalchemy`) |
| `operator` | 3 | `polar/backoffice/tasks/endpoints.py:27`, `polar/backoffice/components/_datatable.py:222`, `_description_list.py:109`: `from operator import attrgetter` caía em `polar/kit/operator.py`, que tem um `attrgetter` próprio |

- **As 11 da spec** são as 9 de `jwt` e as 2 de `logfire`. As 3 de `operator` são linhas cheias falsas que a documentação 5e não tinha visto. As linhas citadas na tabela são as das chamadas; a spec citava as declarações de destino (`polar/logfire.py:298`, `:316`).
- **`polar/kit/jwt.py:77`:** está entre as 9 e, no recorte, é a única linha cheia que muda (seção 3.4).
- **`hc/lib/html.py:76`:** sai "para fora" (seção 3.1).

**No Polar inteiro, a mudança 2 inteira:** 8.688 chamadas.
- 7.533 de lacuna e 1.132 de tracejada viram "para fora": `sqlalchemy` 7.268, `fastapi` 998, `json` 217, `logfire` 109, `math` 44.
- Mais as 14 linhas cheias, e 9 tracejadas que só mudam o motivo.

**O que ainda não sai "para fora"** com essas raízes no Polar inteiro: 2.157 chamadas (`sqlalchemy` 2.134, `json` 19, `jwt` 2, `fastapi` 2). São todas da forma "receptor": encadeadas a partir de uma função de fora, por exemplo `update(self.model).where(…)` em `polar/billing_entry/repository.py:41` e `jwt.get_unverified_header(token).get(…)` em `polar/kit/jwt.py:63`. É o custo registrado da RD-189 (RD-205), não o "fim do caminho".

## 7. Item 3: as raízes declaradas do Polar (R2) [verificado]

A R1 já pega `polar` e `tests`, as primeiras partes dos caminhos analisados do recorte. A R2 é para o que não tem pasta analisada:

| Raiz | De onde saiu |
|---|---|
| `polar_currency` | membro do workspace `packages/currency` (`server/pyproject.toml:236-237`, `members = ["packages/*", "services/*"]`; `packages/currency/pyproject.toml:2`, `name = "polar-currency"`), módulo `packages/currency/src/polar_currency/` |
| `polar_sdk` | membro `packages/sdk` (`name = "polar-internal-sdk"`), módulo `packages/sdk/src/polar_sdk/` |
| `event_mover` | membro `services/event-mover` (`name = "event-mover"`), módulo `services/event-mover/src/event_mover/` |
| `scripts` | pasta de `server/` com `__init__.py` (113 `.py`) |
| `benchmarks` | pasta de `server/` com `__init__.py` (7 `.py`) |
| `load_tests` | pasta de `server/` com `__init__.py` (10 `.py`) |

Ficam fora da lista:
- `migrations` (230 `.py`, sem `__init__.py`; são as revisões do Alembic, que ninguém importa);
- `docker` (1 `.py`, sem `__init__.py`);
- `emails` e `tinybird` (sem `.py`).

No recorte, só `polar_currency` aparece nos imports (18 chamadas). O `polar_sdk` é importado fora dele (ex.: `polar/integrations/polar/client.py`).

## 8. Item 4: a R1 e a R2 no Rust (RD-210) [verificado, onde não diz leitura]

- **No ray tracer, nenhum caso.** É uma crate só (`renderer`, `Cargo.toml:2`). Os binários usam `renderer::…`, que o `rust_module` leva à lib do mesmo pacote (`resolve.rs:2398-2406`), e os `use` são de `crate` (112), `renderer` (40), `std` (25), `itertools` e `rayon`.
- **Achado, num workspace com várias crates.** O `rust_module` (`resolve.rs:2380-2419`) reconhece só:
  - `crate`, `self` e `super`;
  - um filho do módulo;
  - a partir de um binário, a lib do mesmo pacote.

  Qualquer outro `use outra_crate::…` sai `RustPlace::Outside`, **mesmo quando a outra crate está nas pastas analisadas**, porque a regra não liga o nome da crate (do `Cargo.toml`) à pasta dela. A R1 do Python ("a primeira parte de um caminho analisado") não serve aqui: as pastas são `crates/librarian-core/`, e o nome no código é `librarian_core`.
- **Medido no próprio workspace do Librarian** (`crates/`, uma edição gerada fora do repositório em `passo-05e\librarian-ws\`, com o binário de hoje): 26.977 chamadas Rust.
  - **48 saem "para fora" por import, e as 48 são falsas**: todas de `use librarian_*::…`, crates analisadas do mesmo workspace. Exemplos: `crates/librarian-studio/src/facts.rs:40` (`hash`, de `librarian_ingest`) e `questions.rs:26` (`tokens`).
  - As outras chamadas entre crates saem lacuna ou tracejada (ex.: `Notice::new` em `facts.rs:217`, lacuna). A contagem por cabeça de `use` é aproximada [leitura].
- É a decisão D1-3.

## 9. Item 5: os nomes dos campos novos e o `deny_unknown_fields` [verificado numa cópia]

- **As raízes declaradas:** `package_roots: Vec<String>`, nos dois lugares:
  - no `Config` (`crates/librarian-ingest/src/lib.rs:74-80`);
  - nas `Settings` (`crates/librarian-studio/src/store.rs:177-204`).

  Nos dois, com `#[serde(default, skip_serializing_if = "Vec::is_empty")]`. O `store.rs:353` passa o campo das `Settings` ao `Config`.
- **O detalhe da lacuna:** `module_not_analysed`, nos `details` da nota `NO_CANDIDATE_IN_PROJECT` (montada em `crates/librarian-ingest/src/graph/v2.rs:666`). O valor é o módulo pontuado, por exemplo `"polar.exceptions"` ou `"tests.fixtures.random_objects"`. Para uma `super()`, é o módulo da base. O catálogo e o contrato não mudam (RD-201).
- **O `deny_unknown_fields`:**
  - Um `Config` sem o campo continua sendo lido, porque o `default` dá a lista vazia. Os runs de hoje (Healthchecks, ray tracer e as fixtures) não têm o campo.
  - Com a lista vazia, o campo não é escrito, e os bytes não mudam.
  - Uma edição nova **com** raízes não é lida por um binário antigo [leitura: o `deny_unknown_fields` recusa o campo; é o risco que a spec já escreve].
- **Conferido numa cópia** (`scratchpad\5e\campo`): o campo nos dois lugares, `package_roots: vec![]` nos 32 literais `Config { … }` dos testes e na `Settings` de `store.rs:1443`; nenhuma asserção mudou. `cargo test --workspace --locked` dá saída 0, com **561 passam, 0 falham, 1 ignorado**, os números do 5d.

## 10. Item 6: nenhuma fixture muda [verificado]

- **As fixtures de bytes** passam com o campo novo (seção 9):
  - `crates/librarian-ingest/tests/fixtures/v1/`, pelo `v1_regression.rs`, que lê o `config.json` da fixture (`:115`) e confere os bytes;
  - `crates/librarian-studio/tests/evidence-v1/`, pelo teste de `store.rs:7041`.
- **As fixtures do portão** (`tools/precisao/fixtures/`) não guardam configuração.
- **As edições da `.studio` original**, que o portão lê, são de um perfil mais antigo que os runs medidos: Healthchecks `20261118-061046`, ray tracer `20261118-020654`, o mesmo `config` e outro `extractor`. Copiei as duas edições para `passo-05e\orig-copia\` e rodei o medidor nelas, hoje e com as três chaves:
  - Healthchecks, 16.239 chamadas: as mesmas 15 mudanças da seção 3.1;
  - ray tracer, 2.545: nenhuma.
- **Casadas pela `occKey`** com as fixtures: as 171 de `amostra-hc.json` e as 69 de `amostra-rt.json` casam todas, e **nenhuma das 15 está em nenhuma fixture** (`amostra-hc.json`, `amostra-rt.json`, `amostra-usos.json`, `estrato-unique.json`, `fatos.json`, `niveis.json`).
- A `.studio` original não foi escrita; só as duas pastas de edição foram copiadas.

## 11. Item 7: a previsão do portão [verificado no código de verdade, pelo protótipo]

**Nenhuma mudança de categoria** no Healthchecks nem no ray tracer, igual à previsão da documentação 5e. **Não há `tools/precisao/previsao-passo-05e.json`.**
- A R1 e a R2 não mudam nada nos dois projetos, porque as pastas analisadas são as do projeto inteiro. Isso vale também para a R1 até a base de classe.
- O "fim do caminho" muda 15 chamadas do Healthchecks, nenhuma nas fixtures.
- A chave 3 não muda nada nos dois.

**As baterias de tela podem mudar no Healthchecks:** as 15 saem da lista de lacunas e entram na lista "para fora". Na Parada 2, as baterias dizem se alguma conta isso.

## 12. Item 8: o gabarito de tipos do Polar [verificado]

**Como:**
- O mypy pelo `tools/precisao/gabarito/tipos_py.py`, com o Python do `venv-polar`, numa cópia do `server/` (`passo-05e\tipos\server`).
- Os alvos do CI do Polar (`server/justfile:16-17`): `polar scripts tests benchmarks`, com `--platform linux`.
- A configuração do `[tool.mypy]` do `pyproject.toml` do Polar (`:184-199`, com o `pydantic.mypy`), lida pelo próprio `process_options`.

**O resultado:**
- 2.034 arquivos, 131.343 chamadas, **0 erros do mypy**, 81 s.
- A comparação (`passo-05e\scripts\tipos5e.js`) casa como o `medir.js` (`matchSpan`, `tools/precisao/gabarito/medir.js:89-94`) e leva o alvo à declaração do recorte pelo arquivo, a linha e o nome (`declAt`).
- No recorte: 17.984 chamadas do mypy, 899 sem par; das 17.136 do Librarian, 17.043 com gabarito.

### 12.1 As linhas cheias contra o mypy

| | Hoje | Com as mudanças |
|---|---:|---:|
| Linhas cheias para o projeto | 3.151 | 3.150 |
| concordam | 2.761 | 2.761 |
| **discordam** | **7** | **7** |
| o mypy não dá alvo | 367 (345 variável, 14 sem nó, 7 sem tipo, 1 não referência) | 366 |
| sem gabarito | 16 | 16 |

**As 7 discordâncias não são discordâncias:** são construções de `TypedDict`.
- Para elas, o mypy dá a `TypeInfo` sintética com `linha: -1`, e o casamento pela linha falha. O `fullname` é o mesmo da declaração que o Librarian liga.
- `polar/models/benefit_grant.py:263` → `BenefitGrantError` (`:37`).
- `tests/order/test_tasks.py:1053`, `:1084`, `:1109`, `:1137`, `:1209` → `OrganizationNotificationSettings` (`polar/models/user_organization.py:24`).
- `polar/worker/_enqueue.py:162` → `TaskDict` (`polar/models/task.py:17`).
- **Discordâncias reais nas linhas cheias do recorte: 0**, hoje e com as mudanças.
- A linha cheia falsa da seção 5 (`oauth2_token.py:84`) não aparece aqui porque o mypy dá um alvo de fora (authlib), e o comparador só conta discordância quando o mypy dá alvo do recorte. Ela foi achada pelo medidor.

### 12.2 "Para fora" contra o mypy

| | Hoje | Com as mudanças |
|---|---:|---:|
| "para fora" | 7.827 | 6.492 |
| o mypy concorda (alvo de fora) | 5.093 | 6.036 |
| **o mypy dá um alvo do Polar** | **2.183** | **6** |

As 6 que sobram:
- os 5 mixins da RD-209 (o mypy dá `RepositoryProtocol.get_base_statement` e afins, `polar/kit/repository/base.py:88-104`);
- `polar/kit/jwt.py:66` (`DecodeError`), em que o Librarian está certo: é o apelido `DecodeError = jwt.DecodeError` (`:14`), e o mypy aponta a linha do apelido.

### 12.3 O alcance perdido: as tracejadas e as lacunas em que o mypy dá um alvo só

| Onde está o alvo do mypy | Hoje | Com as mudanças |
|---|---:|---:|
| **no recorte** (o alcance que a regra perde) | **1.018** | **1.018** |
| no Polar, fora do recorte (a lacuna certa numa análise parcial) | 440 | 2.617 |
| fora do projeto (biblioteca) | 3.422 | 2.479 |
| gerado | 1 | 1 |
| **Total** | **4.881** | **6.115** |

O total sobe porque as "para fora" falsas viram lacuna. Quase todas as que entram têm o alvo fora do recorte, onde a lacuna é a resposta certa.

**Por estrato e por motivo, com as mudanças** (os estratos da seção 9 da documentação 5e; a regra de cada um em `tipos5e.js`, `estrato`):

| Estrato | No recorte | Fora do recorte | De fora | Motivos (no recorte) | Exemplos |
|---|---:|---:|---:|---|---|
| E3 tracejada `unique` | 174 | 0 | 312 | `SINGLE_SAME_NAME_CANDIDATE` | de fora: `polar/billing_entry/repository.py:44`, `self.model.order_item_id.is_(None)` → `sqlalchemy …SQLCoreOperations.is_` |
| E4 homônimos e despacho | 48 | 1 | 280 | homônimos 32, `RECEIVER_TYPE_NOT_WRITTEN` 9, `DISPATCH_BODIES` 7 | de fora: `polar/subscription/repository.py:1070`, `direct_prices.get(…)` → `dict.get` |
| E5 lacunas | 0 | 98 | 1.766 | | `polar/billing_entry/repository.py:52`, `self.session.execute(statement)` → `AsyncSession.execute` |
| E7 despacho do framework | 0 | 0 | 22 | | `polar/subscription/endpoints.py:303`, `router.post(…)` → `fastapi …APIRouter.post` |
| **E8 singletons e repositórios** | **766** | 321 | 0 | `unique` 567, homônimos 198, `DISPATCH_BODIES` 1 | ver abaixo |
| E9 encadeadas (RD-189) | 0 | 0 | 60 | | `polar/subscription/repository.py:717`, `joinedload(…).joinedload(…)` |
| E10 as que o passo muda | 30 | 2.196 | 39 | homônimos 30 | `polar/subscription/repository.py:734`, `is_user` → `polar.auth.models.is_user` (fora do recorte) |
| E11 | 0 | 1 | 0 | | `polar/subscription/service.py:2678`, `effective_proration_behavior.is_immediate()` → `polar.enums.SubscriptionProrationBehavior.is_immediate` (fora do recorte) |

Em 1.011 das 6.115, o alvo do mypy está entre as candidatas tracejadas.

**O E8 em destaque (RD-204)** (`x_service.m()`, `repository.m()`, `x_repository.m()`):
- No recorte, o E8 tem **1.133 chamadas**: 801 tracejadas, 302 lacunas e 30 linhas cheias.
- **Em 766, o mypy dá um alvo no recorte, e o Librarian dá tracejada:** 567 `unique` e 198 homônimos. Em quase todas, o alvo certo está entre as candidatas. Exemplos:
  - `polar/billing_interval/service.py:97`, `repository.get_by_subscription(subscription.id)` → `BillingIntervalRepository.get_by_subscription` (`polar/billing_interval/repository.py:18`);
  - `polar/receipt/tasks.py:45`, `receipt_service.generate_order_receipt(…)` → `ReceiptService.generate_order_receipt` (`polar/receipt/service.py:93`);
  - `polar/billing_interval/service.py:125`, `repository.get_by_customer_and_meter(…)`, homônimos → `BillingIntervalRepository.get_by_customer_and_meter` (`:42`).
- Em 321, o alvo está fora do recorte (ex.: `polar/billing_entry/service.py:364`, `reducer_repository.get_by_meter_and_kind(…)` → `polar.reducer.repository.ReducerRepository`).
- **Leitura minha:** o E8 é **75% do alcance perdido no recorte** (766 de 1.018). Nenhuma dessas é linha cheia falsa: o custo é só de alcance. É o número que a RD-204 pede para decidir se a leitura dos singletons vem antes ou depois do 6. A decisão fica para o 5f, com o E8 validado, como a spec diz.

**O que a régua não pega:**
- o mypy não dá alvo para uma variável que guarda uma função (345 das linhas cheias);
- o casamento pela linha falha nos tipos sintéticos (`TypedDict`, seção 12.1);
- as 899 chamadas do mypy sem par no recorte não entram na conta;
- o estrato de cada chamada é por regra escrita (`tipos5e.js`), não validado: o E6 (`Depends`) só pega a chamada `Depends(…)`, não o primeiro uso do parâmetro injetado.

## 13. Decisões que dependem de você

**D1-2. A linha cheia falsa nova pelo `fits` do Python (seção 5): corrigir neste passo?**
- *Em palavras simples:* quando a regra não consegue ver toda a família de uma classe (um pai ficou fora do que foi analisado), ela às vezes aceita como certo qualquer método de mesmo nome que ache, mesmo de outra classe. Hoje isso não acontece no Polar. Com a R1, acontece uma vez.
- *Analogia:* é procurar o dono de uma chave no prédio. Se você não conhece todos os moradores de um apartamento, a regra pega o único chaveiro do prédio com o mesmo nome e diz "é dele", mesmo que seja de outro andar.
- *Opções:*
  - **(a)** Corrigir neste passo, como medido: no Python, com a cadeia sem dizer nada, a linha cheia por esse caminho só sai quando o método é da própria classe do receptor; senão, fica tracejada. Muda 1 chamada nos três projetos (a falsa), e nenhuma linha cheia certa sai. Entra um teste.
  - **(b)** Não corrigir e escrever como limite. A linha cheia falsa fica no recorte do Polar.
- *Recomendação:* **(a)**. A R1 não pode criar uma linha cheia falsa, e o custo medido é zero.

**D1-3. A R1 e a R2 no Rust: neste passo ou no segundo projeto Rust?**
- *Em palavras simples:* no Rust, quando um pedaço do projeto usa outro pedaço (outra "crate"), a regra hoje acha que é coisa de fora, **mesmo que o outro pedaço tenha sido analisado**. No ray tracer isso não acontece. No próprio Librarian, dá 48 chamadas marcadas "de fora" erradamente.
- *Analogia:* é uma empresa com várias filiais. A regra só reconhece quem trabalha na mesma filial; um colega de outra filial é tratado como fornecedor externo, mesmo que o crachá dele seja da empresa.
- *Opções:*
  - **(a)** Deixar como limite escrito neste passo (no código e na spec), com a medida do workspace do Librarian, e corrigir no passo do segundo projeto Rust (RD-210). Lá, a correção é ligar o nome de cada crate (do `Cargo.toml`) à pasta dela, o que vai além da R1 e da R2.
  - **(b)** Pôr agora só a R2 no Rust: um `use` cuja primeira parte é uma raiz declarada vira lacuna, e não "para fora". Resolve o caso declarado, não o da crate analisada.
- *Recomendação:* **(a)**. O caso típico do Rust é a crate analisada, que a R1 e a R2 não resolvem, e o segundo projeto Rust é onde ele vai ser medido.

**D1-4. Os nomes dos campos.**
- *Em palavras simples:* precisamos de dois nomes em inglês: um para a lista de "pastas-raiz que também são do projeto" que a pessoa informa, e outro para a etiqueta que explica uma lacuna ("este módulo é do projeto, mas não foi analisado").
- *Analogia:* é escolher o rótulo de duas gavetas, para que quem abrir depois entenda o que tem dentro.
- *Opções:* **(a)** `package_roots` e `module_not_analysed`; **(b)** `declared_roots` e `project_module_not_analysed`.
- *Recomendação:* **(a)**, mais curtos e no vocabulário do Python (a raiz de um pacote).

**D1-5. As raízes declaradas do Polar.**
- *Em palavras simples:* a lista de nomes que o Librarian deve tratar como "do projeto" mesmo sem tê-los lido.
- *Analogia:* é a lista de convidados da casa: quem está nela é da família, ainda que não esteja na sala.
- *Opções:* **(a)** as 6 da seção 7 (`polar_currency`, `polar_sdk`, `event_mover`, `scripts`, `benchmarks`, `load_tests`); **(b)** só `polar_currency`, a única que aparece no recorte.
- *Recomendação:* **(a)**. Não custa nada no recorte (só o `polar_currency` age) e vale para o Polar inteiro.

**D1-6. O critério de pronto sobre as 48 `super()`.**
- *Em palavras simples:* a spec pede que nenhuma das 48 saia linha cheia. 44 viram lacuna. As outras 4 continuam "para fora", e estão certas: o pai delas é mesmo de fora (do `fastapi`). Era o Polar inteiro que estava errado nelas.
- *Analogia:* das 48 cartas devolvidas por endereço errado, 44 tinham mesmo o endereço errado; 4 estavam certas, e quem errou foi a lista de conferência.
- *Opções:* **(a)** registrar no relatório da Parada 2 que o critério fica cumprido com as 44 e as 4 conferidas certas; **(b)** tratar as 4 como pendência.
- *Recomendação:* **(a)**.

**Informação, não decisão:** no Healthchecks, a mudança 2 muda 15 chamadas, e não 1 como a spec previa (seção 3.1). As 15 estão certas, e nenhuma está nas fixtures. A spec ganha a correção no fechamento, com a sua validação.

## 14. O que mudou em cada crate (RD-91) e os dados

- **No repositório:**
  - `crates/` não mudou. Só este relatório e o da Parada 0 estão sem commit.
  - Os commits e o push da capa: seção 0.
- **Fora do Git** (`C:\Users\beatl\librarian-gabaritos\passo-05e\`, com `LEIAME.txt`):
  - `scripts\`: `prototipo5e.js`, `medir5e.sh`, `compara5e.js`, `conta126.js`, `nas-fixtures.js`, `estratos5e.js`, `tipos5e.js`, `inventario_builtins.py`, `lock.py`;
  - `med\`, `cmp\` e `tipos\`: as saídas do medidor, as comparações e o mypy;
  - `orig-copia\`: as edições copiadas da `.studio` original;
  - `librarian-ws\`: a edição do workspace do Librarian.
- **As cópias no scratchpad** (`C:\Users\beatl\AppData\Local\Temp\claude\s\272272607978\scratchpad\5e\`):
  - `novo` e `novo2`: o protótipo;
  - `campo`: o campo novo e os testes;
  - `target-*`: as compilações.
- **As cópias da `.studio` em `%TEMP%`:** as da documentação 5e (seção 2); nenhuma nova.

**O que validar:**
- as seções 3 a 6, as listas em `cmp\` e a conta da seção 4;
- o achado da seção 5 e a D1-2;
- a seção 8 e a D1-3;
- as decisões D1-4 a D1-6;
- a previsão da seção 11;
- o gabarito da seção 12, em especial o E8.
