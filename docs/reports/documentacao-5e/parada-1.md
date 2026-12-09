# Documentação 5e, Parada 1: o Polar medido

**Data:** 09/12/2026. **Base:** `main` em `01f6dcb` (o passo 5d fechado, com o CI verde). Lido: `CLAUDE.md`, [00-estado.md](../../plano/00-estado.md), o [PLANO](../../plano/PLANO.md) (a linha do 5e), as RD-187 a RD-198, a [spec-05d](../../plano/spec-05d-endurecer-a-certeza.md), a seção 1.1 de [documentacao-5d/parada-1.md](../documentacao-5d/parada-1.md) e a seção 1 de [passo-05d/parada-1.md](../passo-05d/parada-1.md).

**Como ler:** [verificado] é o que li no código ou medi rodando; [leitura] é interpretação minha. Cada busca por `grep` diz o que ela não pega. Os caminhos do Polar são relativos a `server/`.

## 0. Antes de começar [verificado]

- **`git status`:** só `docs/plano/00-estado.md` mudado (a linha do CI do 5d), como esperado.
- **O CI do 5d:** run `48345596638`, `head_sha` `01f6dcb48b4e…`, `completed`/`success`; os jobs `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`, pela API pública. Marcado [verificado] em `00-estado.md:128`.
- **A `.studio` original**, no começo e no fim da sessão (`docs/reports/passo-05d/dados/parada-1/hash.js`): Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `facts.jsonl` `57a5546d…`. **Iguais.**

## 1. Resumo para decidir

| Item | O que a medição mostrou |
|---|---|
| **O commit** | `d15f7e7` (09/12/2026 17:47 UTC): o que está em produção (tags `deployed/backend-production` e `-sandbox`) e com o workflow `Server` verde (mypy e ty inclusos). `requires-python = ">=3.14"`; a lista dos builtins do 3.13.18 tem os mesmos nomes da documentação do 3.14.11 |
| **O tamanho** | `server/` inteiro: 2.444 arquivos, cerca de 706 mil linhas, **130.675 chamadas**, 8 Healthchecks. Gerar leva **520 s** (o Healthchecks, 8 s) e o grafo tem **1,8 GB**, que o portão **não consegue ler** (o limite de texto do Node). Só `polar/` e o `polar_currency`: 45.642 chamadas, 65 s, grafo de 563 MB (ainda acima do limite) |
| **O recorte (RD-188)** | Cobrança e assinaturas (5 módulos, com os testes): 67 arquivos, 12.186 chamadas, 10,7 s, grafo de 150 MB. **3.054 chamadas saem linha cheia "para fora" e são falsas** (1.354 `polar.*`, 1.692 `tests.*`, 8 `polar_currency`). Com o projeto inteiro, nenhuma |
| **Achado: o "fim do caminho"** | Um pacote de fora com o nome de um subpacote do projeto é tomado pelo arquivo do projeto (`resolve.rs:1524-1526`). No Polar: `sqlalchemy`, `fastapi`, `json`, `math`, `jwt`, `logfire`; **11 linhas cheias falsas** e cerca de 10,7 mil chamadas lacuna ou tracejadas que deviam sair "para fora". No Healthchecks, 1 chamada (lacuna, fora das fixtures) |
| **RD-189** | **2.544 chamadas** encadeadas a partir de função de fora (`select(…).where(…)` 735), todas lacuna ou tracejada. Só 520 mudam ao desligar a RD-189: nas outras, o achado acima já as tirava do "para fora" |
| **RD-190** | **1 linha cheia** deixa de sair; **0** homônimos que concordam no retorno. Na minha leitura, não é "muitos" |
| **O framework** | O `Depends`: 787 chamadas, **785 lacuna**, mas pelo achado acima, não por perfil; a injeção em si não aparece (nem ligação, nem lacuna). Os singletons `x_service.m()`: 5.137 chamadas, 16 linhas cheias |
| **A régua** | O mypy pelo `tipos_py.py`, a régua do Python de hoje (RD-66), com o ambiente do Polar instalado fora do repositório. Nada instalado nesta sessão |

As decisões, D1 a D10, estão na seção 10.

## 2. Item 1: o commit e a versão do Python [verificado]

- **O clone:** `C:\Users\beatl\librarian-gabaritos\polar\`, sem blobs (`--filter=blob:none`) e com checkout esparso só de `server/`; no commit fixo, `git status` limpo. Nada foi instalado.
- **O commit proposto: `d15f7e7beb7d6e825d39fc576b6a1983dde3031d`** ("Backoffice: show the customer portal link on the organization page (#18053)", 09/12/2026 17:47 UTC). Por quê:
  - o repositório é muito ativo (15 commits em `main` só em 09/12/2026); um commit fixo de qualquer jeito;
  - é o que está em produção: as tags `deployed/backend-production` e `deployed/backend-sandbox` apontam para ele (as tags andam; o hash fica);
  - o workflow `Server` passou nele (run `48366661972`, `push`, `success`; também o `merge_group`, run `48365933082`). Esse workflow roda `just typecheck` (`.github/workflows/test_server.yaml:132-135`), que é `mypy … polar scripts tests benchmarks` e `ty check packages/ services/` (`server/justfile:16-18`): o código está limpo para o mypy, o que ajuda a régua de tipos (D8).
  - Não há tag de versão do servidor (só as `deployed/*`).
- **O Python:** `requires-python = ">=3.14"` (`server/pyproject.toml:5`); `server/.python-version` diz `3.14`. O mypy do projeto é o 2.4.1, com o plugin `pydantic.mypy` (`uv.lock:2534-2535`; `pyproject.toml:184-192`).
- **A lista dos builtins (RD-197) serve?** A lista do código (`PYTHON_BUILTINS`, `crates/librarian-ingest/src/resolve.rs:120-145`) foi comparada, nome a nome, com as páginas da documentação do **3.14.11** (`functions.html`, `constants.html`, `exceptions.html` e o "What's New in 3.14"), lidas por um subagente de leitura da web: os mesmos 71 nomes de funções, as mesmas 12 constantes, as mesmas 71 exceções e avisos; nenhum nome novo e nenhum removido no 3.14. **Serve** [verificado pela leitura das páginas; não é um inventário do módulo `builtins`, como no 5d]. O código continua citando o 3.13.18; a spec pode registrar que a lista vale também para o 3.14.11 (D1).

## 3. Item 2: o tamanho [verificado]

**Como medi.** Como no 5d (seção 1 de [passo-05d/parada-1.md](../passo-05d/parada-1.md)): duas cópias de `HEAD` (`git archive`) no scratchpad, `base` (só o medidor do 5d, `docs/reports/passo-05d/dados/parada-1/medidor.js`, mais um campo só de leitura) e `novo` (o mesmo e o protótipo atrás da chave `LIB5E_ANTES`, seções 5 e 6). Os runs foram gerados pelo studio da `base` em cópias da `.studio` em `%TEMP%`, nunca na original. **A `novo` sem chave saiu idêntica à `base`, chamada a chamada, nos três projetos.** Scripts, protótipo e saídas em `C:\Users\beatl\librarian-gabaritos\documentacao-5e\` (com `LEIAME.txt`).

**O protótipo conferido contra o 5d:** no Healthchecks (run novo, 16.287 chamadas), desligar a RD-189 muda 70 chamadas (14 tracejadas `unique` e 56 lacunas, as "7 + 49" da spec-05d) e desligar a RD-190 muda 5 (4 `unique`, 1 homônimo), os números do 5d; o ray tracer não muda com nenhuma das duas.

**O tamanho e o tempo** (Polar inteiro = as `inputs` que o studio sugere, todo o `server/`):

| | Fontes | Símbolos | Nós | Chamadas | Gerar | Grafo | Medidor (uma passada) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Healthchecks (run novo) | 657 | 4.732 | 67.078 | 16.287 | 7,9 s | 172 MB | 8 s |
| Ray tracer (run novo) | 34 | 819 | 8.707 | 2.545 | 0,6 s | — | — |
| **Polar inteiro** | 2.444 | 58.010 | 743.293 | **130.675** | **520 s** | **1,8 GB** | 422 s |
| Polar, produção (`polar/`, `packages/currency`) | 1.187 | 21.468 | 249.292 | 45.642 | 65 s | 563 MB | 57 s |
| Polar, cobrança e assinaturas (seção 4) | 67 | 2.507 | 62.127 | 12.186 | 10,7 s | 150 MB | 6 s |

Duas conferências do que o tamanho custa [verificado]:
- **O `/api/calls`** responde no Polar inteiro, em 5 a 8 s por pedido (`polar/subscription/endpoints.py`, a função de `:82`).
- **O portão lê o grafo inteiro no Node** (`loadGraph`, `tools/precisao/lib.js:80`): no Polar inteiro, `ERR_STRING_TOO_LONG` ("Cannot create a string longer than 0x1fffffe8 characters", cerca de 512 MB). O de produção (563 MB) também passa do limite; o de cobrança (150 MB), não.

**Por módulo** (arquivos, linhas e `def` contados por `tamanho.js`, por expressão regular: um `def` dentro de uma string de várias linhas conta, e um lambda não; as chamadas e as respostas são as do medidor, como o `/api/calls` as dá). Os 20 maiores módulos de produção, e o total de cada pasta; a tabela completa está em `documentacao-5e\tabela-modulos.md`:

| Módulo | Arquivos | Linhas | `def` | Chamadas | Linha cheia | Para fora | Tracejada | Lacuna |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `polar/backoffice` | 120 | 29.039 | 683 | 7.132 | 1.221 | 3.752 | 861 | 1.298 |
| `polar/models` | 123 | 15.818 | 774 | 2.908 | 266 | 1.652 | 57 | 933 |
| `polar/merchant_migration` | 21 | 15.547 | 580 | 1.753 | 699 | 365 | 195 | 494 |
| `polar/integrations` | 79 | 14.327 | 567 | 2.625 | 813 | 842 | 248 | 722 |
| `polar/subscription` | 11 | 9.752 | 267 | 1.961 | 725 | 419 | 291 | 526 |
| `polar/benefit` | 56 | 7.432 | 205 | 1.474 | 517 | 292 | 157 | 508 |
| `polar/organization` | 11 | 6.897 | 215 | 1.313 | 453 | 298 | 211 | 351 |
| `polar/customer_portal` | 58 | 6.880 | 171 | 1.267 | 353 | 261 | 149 | 504 |
| `polar/order` | 10 | 6.775 | 168 | 629 | 152 | 154 | 50 | 273 |
| `polar/declarative_config` | 14 | 6.321 | 141 | 1.169 | 455 | 336 | 176 | 202 |
| `polar/organization_review` | 29 | 6.276 | 144 | 916 | 230 | 269 | 220 | 197 |
| `polar/event` | 10 | 6.256 | 152 | 456 | 52 | 277 | 11 | 116 |
| `polar/checkout` | 13 | 6.222 | 128 | 1.129 | 351 | 366 | 164 | 248 |
| `polar/kit` | 46 | 5.019 | 317 | 1.010 | 146 | 392 | 96 | 376 |
| `polar/product` | 15 | 4.641 | 146 | 943 | 222 | 305 | 113 | 303 |
| `polar/(raiz)` | 23 | 4.535 | 189 | 823 | 140 | 337 | 54 | 292 |
| `polar/webhook` | 11 | 4.357 | 175 | 797 | 280 | 172 | 103 | 242 |
| `polar/auth` | 28 | 4.222 | 171 | 897 | 292 | 181 | 73 | 351 |
| `polar/reducer` | 8 | 4.162 | 120 | 1.321 | 292 | 237 | 235 | 557 |
| `polar/observability` | 41 | 3.802 | 145 | 701 | 154 | 197 | 82 | 268 |
| **`polar/*` (total)** | **1.185** | **235.921** | **7.816** | **45.610** | **12.114** | **14.072** | **5.398** | **14.026** |
| **`tests/*` (total)** | **721** | **285.718** | **10.627** | **61.334** | **23.788** | **15.130** | **7.295** | **15.121** |
| `migrations` | 230 | 21.315 | 477 | 9.227 | 35 | 4.862 | 3 | 4.327 |
| `scripts` | 113 | 21.626 | 514 | 6.685 | 1.116 | 2.129 | 852 | 2.588 |
| `packages` (o SDK gerado e o `polar_currency`) | 173 | 139.662 | 2.364 | 7.139 | 2.325 | 2.170 | 2.281 | 363 |
| `benchmarks`, `load_tests`, `services`, `docker` | 22 | 2.370 | 107 | 680 | 213 | 183 | 57 | 227 |

"Linha cheia" é a ligação de linha cheia a uma declaração do projeto; "para fora", a linha cheia para fora (`out_of_project`, sempre `full` na rota, `crates/librarian-ingest/src/graph/v2.rs:655`). Parte das lacunas é o achado da seção 4.2 (o `sqlalchemy` tomado por módulo do projeto).

## 4. Item 3: o recorte (RD-188)

### 4.1 Onde a regra decide "de fora" hoje [verificado]

As linhas que valem hoje: **`module_file`, `resolve.rs:1516-1527`, e `project_module`, `:1536-1539`**, com o limite escrito no comentário de `:1529-1535` (as "1531-1535" do chat são parte desse comentário). As `1454-1473` da documentação 5d são de antes do 5d: o código andou.

- `project_module` diz que um nome pontuado é do projeto quando `module_file` acha o arquivo, ou quando algum caminho analisado começa com a pasta dele (`:1537-1538`).
- `module_file` acha `a/b.py` ou `a/b/__init__.py` entre os caminhos analisados (`self.paths`); não achando, e sem ponto na frente, aceita **"a única fonte que termina assim"** (`:1524-1526`), pensado para o pacote dentro de `src/`.
- Quem usa: `module` (o receptor, `:1148-1188`) e `python_from` (o nome importado, `:2140`).

### 4.2 Achado: o "fim do caminho" pega pacote de fora [verificado]

O recurso de `:1524-1526` não olha se o import é de fora: `import jwt` vira `polar/kit/jwt.py`, porque é a única fonte terminada em `/jwt.py`. Medido sobre o Polar inteiro (as chamadas cujo import de fora coincide com a única fonte do projeto que termina no mesmo caminho):

| Pacote de fora | Tomado por | Chamadas | Hoje |
|---|---|---:|---|
| `sqlalchemy` | `polar/kit/extensions/sqlalchemy/__init__.py` | 9.272 | lacuna 8.169, tracejada 1.233 (ex.: `select` sai `unique` para uma função `select` do projeto), "para fora" 147 |
| `fastapi` | `packages/sdk/src/polar_sdk/integrations/fastapi/__init__.py` | 1.001 | lacuna 1.000, tracejada 2 |
| `json` | `polar/kit/json.py` | 236 | lacuna 218, tracejada 18 |
| `logfire` | `polar/logfire.py` | 111 | lacuna 109, **linha cheia falsa 2** |
| `math` | `polar/kit/math.py` | 44 | lacuna 44 |
| `jwt` | `polar/kit/jwt.py` | 25 | lacuna 16, **linha cheia falsa 9** |

(As contagens por resposta somam um pouco diferente do total porque uma chamada pode ter o nome e o receptor importados; o script é `documentacao-5e\scripts` e a saída `fim-unico.json`.) `polar_sdk` e `polar_currency` também passam por esse recurso, mas são legítimos: são pacotes do workspace (`server/pyproject.toml:236-237`, `members = ["packages/*", "services/*"]`) com layout `src/`.

**As 11 linhas cheias falsas, conferidas no código:**
- `logfire.instrument_fastapi(…)` em `polar/logfire.py:302`, dentro da própria `def instrument_fastapi` (`:298`), sai `full:import` para ela mesma; o `import logfire` de `:6` é o pacote de fora. O mesmo em `:317` (`instrument_sqlalchemy`, `:316`).
- `jwt.decode(…)` e `jwt.encode(…)` saem `full:import` para `async def decode` (`polar/kit/jwt.py:106`) e `async def encode` (`:49`); o `import jwt` é o PyJWT (`polar/kit/jwt.py:6`). Em `polar/kit/jwt.py:77`, `polar/oauth2/grants/token_exchange.py:178` e `:207`, `tests/oauth2/endpoints/test_oauth2.py:1992`, `tests/kit/test_signer.py:199`, `tests/backoffice/auth/test_endpoints.py:93`, `tests/auth/sso/test_flow.py:97`, `tests/oauth2/grants/test_token_exchange.py:49` e `:271`.

**No Healthchecks:** 1 chamada, `unescape(part)` (`hc/lib/html.py:76`, de `from html import unescape`, `:4`), tomada por `hc/lib/html.py`: sai lacuna em vez de "para fora". Não está em nenhuma fixture (`grep` em `tools/precisao/fixtures/*.json`). **No ray tracer:** nenhuma.

O que a medição não pega: só conta imports lidos pelo medidor (o do nome simples e o do primeiro nome do receptor); um import de fora que o recurso tomaria e que só aparece num caminho de tipo não entra.

### 4.3 O recorte de cobrança e assinaturas [verificado]

O exemplo da RD-187: `polar/` e `tests/` de `subscription`, `billing_entry`, `billing_interval`, `order` e `invoice` (as `inputs` aceitam subpastas). Das 12.186 chamadas, 1.562 linhas cheias, 6.363 "para fora", 961 tracejadas, 3.300 lacunas. **Das 6.363 "para fora", 3.054 são falsas**, por import de um módulo do repositório fora do recorte:

| Raiz do import | Chamadas | Os maiores |
|---|---:|---|
| `polar.*` | 1.354 | `polar.kit` 497, `polar.models` 254, `polar.product` 140, `polar.worker` 91, `polar.reducer` 72, `polar.event` 67 |
| `tests.*` (as fixtures dos testes) | 1.692 | |
| `polar_currency` | 8 | |

610 delas estão em `polar/` e 752 em `tests/`, entre as `polar.*` e `polar_currency`. Exemplos: `pg_advisory_xact_lock` (`polar/billing_entry/repository.py:268`, de `polar.kit.db.locking`), `is_member` (`polar/subscription/repository.py:752`, de `polar.auth.models`), `OrderItem` (`polar/subscription/service.py:4319`, de `polar.models`). Lista inteira em `documentacao-5e\recorte-fora-falsos.json`.

**No recorte de produção** (`polar/` e `packages/currency`), **17 falsas**, todas `polar_sdk` (o SDK de `packages/sdk`, fora do recorte). As 18 com raiz `polar` são reexportações de nomes de fora e estão certas (abaixo).

**Com o projeto inteiro, nenhum "para fora" vai para o projeto.** As 20 chamadas "para fora" com import `polar.*` são nomes de fora reexportados por módulos do projeto: o `CronTrigger` do `apscheduler` (`polar/worker/__init__.py:8`, 17 chamadas em `*/tasks.py`), o `Redis` (`polar/redis.py:13`; `benchmarks/conftest.py:90`) e o `Session` do SQLAlchemy (`polar/kit/db/postgres.py:14`; `tests/oauth2/conftest.py:60`). Todas as outras 140 raízes "para fora" não são pastas nem pacotes do repositório [verificado contra as pastas de `server/` e os pacotes de `packages/*/src` e `services/*`].

### 4.4 Como a regra pode saber que um módulo é do projeto e está fora do recorte [leitura, com o custo medido onde dá]

Quando souber, a chamada sai lacuna (RD-188, a condição do usuário). As opções:

- **R1, as raízes pelas pastas analisadas.** Um import cuja primeira parte é a de algum caminho analisado (`polar`, `tests`) é do projeto, mesmo sem o arquivo. Só lê `self.paths`, que já existe; nenhum campo novo. **No recorte de cobrança, pega 3.046 das 3.054** (falham as 8 `polar_currency`); no de produção, nenhuma das 17 (`polar_sdk` não tem pasta analisada). Risco: um pacote de fora com o nome de uma pasta de primeiro nível do projeto vira lacuna (o lado seguro).
- **R2, as raízes declaradas.** A pessoa declara as raízes dos pacotes do projeto ao abrir o projeto (no Polar: `polar`, `polar_currency`, `polar_sdk`, `tests`, `event_mover`…). Pega as 3.054 e as 17. Pede um campo novo nas `Settings` (`crates/librarian-studio/src/store.rs:177`) e que ele seja gravado no run, para a regra ler o mesmo que a edição (a regra lê a edição, não o disco).
- **R3, as raízes pelo `pyproject.toml`.** O nome do projeto e os membros do workspace (`server/pyproject.toml:2`, `:236-237`, e o `pyproject.toml` de cada membro). Pega as 3.054 e as 17, sem a pessoa. Pede ler um formato de empacotamento por ecossistema (no Rust, o `[workspace]` do `Cargo.toml`), gravado no run; outro leitor a manter.
- **R4, o disco fora das `inputs`.** Ao gerar, gravar a lista dos módulos Python que existem sob a raiz do projeto, também fora das pastas analisadas. Pega tudo o que está no repositório; pede um campo novo na edição (formato novo, como o perfil v11) e lê o disco fora do que a pessoa escolheu analisar.

**O motivo da lacuna:** (a) reaproveitar `NO_CANDIDATE_IN_PROJECT` (o contrato não muda; a frase "No declaration of the project matches the call." fica imprecisa: a declaração existe, só não foi lida), com um detalhe que diga "módulo do projeto fora das pastas analisadas"; ou (b) um id novo no catálogo (ex.: `MODULE_NOT_ANALYSED`): a lista `CatalogId` do contrato v0 é fechada (RD-95, `docs/plano/contrato/delivery-v0.schema.json`), então é versão nova do contrato (RD-74).

**E o achado da seção 4.2** se resolve no mesmo lugar: o "fim do caminho" (`:1524-1526`) só valeria para uma raiz que a regra sabe ser do projeto (R1 a R4), ou só para o layout `…/src/<pacote>/`.

## 5. Item 4: o custo de alcance da RD-189 [verificado]

**Pela forma** (as chamadas de método cujo receptor tem uma chamada ou um índice, e cujo primeiro nome é importado de um pacote de fora, pela raiz do import): **2.544 chamadas no Polar inteiro**, 1.383 delas em `polar/` (3,0% das 45.610 de produção). **Hoje: 2.397 lacunas** (2.390 `NO_CANDIDATE_IN_PROJECT`, 7 `ABOVE_CANDIDATE_LIMIT`) **e 147 tracejadas** (121 homônimos, 26 `unique`); nenhuma linha cheia e nenhuma "para fora".

**Por raiz:** `sqlalchemy` 2.132, `alembic` 181, `datetime` 41, `base64` 24, `hashlib` 24, `pathlib` 20, `json` 19, `opentelemetry` 14, `dramatiq` 12. **Os padrões mais comuns** (o primeiro nome e o método da chamada): `select(…).where` 735, `select(…).join` 171, `op(…).autocommit_block` 160, `update(…).where` 119, `update(…).values` 116, `select(…).order_by` 114, `delete(…).where` 96, `select(…).limit` 84, `select(…).select_from` 79, `func(…).label` 51, `select(…).options` 49, `select(…).exists` 41, `select(…).group_by` 38, `joinedload(…).joinedload` 37; `TypeAdapter(…).validate_python` 5.

**Dez exemplos:**
1. `polar/billing_entry/repository.py:68`: `select(self.model).where(self.model.subscription_id == subscription_id)`, lacuna.
2. `polar/billing_entry/repository.py:41`: `update(self.model).where(…)`, lacuna.
3. `polar/billing_entry/repository.py:165`: `select(BillingEntry.product_price_id).join(price, …)`, lacuna.
4. `polar/billing_entry/repository.py:236`: `update(BillingEntry).where(…).values(order_item_id=…)`, lacuna.
5. `polar/billing_entry/repository.py:245`: `select(updated.c.id).order_by(updated.c.id.desc()).limit(1)`, lacuna.
6. `polar/email/repository.py:66`: `delete(EmailLog).where(EmailLog.created_at < before)`, lacuna.
7. `polar/transaction/export.py:182`: `selectinload(Transaction.order).selectinload(Order.product)`, lacuna.
8. `polar/kit/versioning.py:412`: `TypeAdapter(…).validate_python(…)`, lacuna.
9. `polar/integrations/plain/endpoints.py:28`: `hmac.new(…).hexdigest()`, lacuna.
10. `polar/kit/signer.py:241`: `base64.urlsafe_b64encode(value).rstrip(b"=")`, lacuna.

**Pela chave do protótipo** (`LIB5E_ANTES=9`, a RD-189 desligada, contra o código de hoje): **520 mudam** (`fora:import` antes; hoje 494 lacunas e 26 tracejadas: 23 homônimos `RECEIVER_TYPE_NOT_WRITTEN`, 2 `unique`, 1 `TEST_ONLY_CANDIDATE`); 181 delas em `migrations/versions`. **A diferença entre 2.544 e 520 é o achado da seção 4.2:** sem a RD-189, `select(…)` cairia em `module` com `from sqlalchemy import select`, e o `sqlalchemy` tomado pelo projeto (`project_module` verdadeiro) devolve `None` (`resolve.rs:1178`, `:1187`), sem "para fora". Corrigido o achado, o custo da RD-189 no Polar fica perto das 2.544 [leitura: não medido com a correção, porque a correção não foi escrita].

O que a medição não pega: o receptor encadeado a partir de um **método** de fora sem import no primeiro nome (`session.execute(…).scalars()`, com `session` parâmetro) não entra na forma; esse caso é o da regra do `x.m()` de sempre, que a RD-189 não muda.

## 6. Item 5: o custo da RD-190 [verificado]

Com a chave `LIB5E_ANTES=0` (a RD-190 desligada: o `binding_targets` do `ed9325f`, `resolve.rs:1276-1304` de lá, para o que não é chamada de método do Rust), contra o código de hoje: **1 linha cheia deixa de sair** no Polar inteiro (130.675 chamadas):

- `effective_proration_behavior.is_immediate()` (`polar/subscription/service.py:2678`): hoje tracejada `unique` (`SINGLE_SAME_NAME_CANDIDATE`), antes linha cheia `type`; o alvo é o mesmo, `SubscriptionProrationBehavior.is_immediate`. A variável vem de `subscription_update.get_effective_proration_behavior()`, que se liga por `unique`.

**Homônimos que concordam no retorno: 0** (o medidor dá, para cada chamada que liga o receptor, a resolução e o retorno de cada alvo; nenhuma das que mudam é homônimo).

**É "muitos"?** [leitura] Não: 1 em 130.675, e o alvo continua entre as candidatas. As duas ideias que só reabririam com números altos (a dependência registrada, a opção C da D3 do 5d, e os homônimos que concordam no retorno) não têm caso no Polar. Recomendo não reabrir (D7).

[leitura] O número é baixo também porque poucos receptores do Polar têm o tipo pelo retorno de uma chamada do projeto ligada só pelo nome: o caso típico, `x = service.m(); x.y()`, já falha antes, no `service.m()` (seção 7.2).

## 7. Item 6: o framework [verificado]

Os perfis de framework estão congelados até o passo 8 (RD-27).

### 7.1 O `Depends`

- **Quantos:** `Depends(` aparece 885 vezes em `polar/` (`grep`; não pega um `Depends` importado com outro nome nem escrito sem o parêntese colado); o medidor vê **787 chamadas a `Depends`** (785 em `polar/`, 1 em `tests/`, 1 em `packages/`; 631 com observador função, 153 variável, 3 método). As formas: `Depends(get_db_session)` 411, `Depends(get_db_read_session)` 150, `Depends(SortingGetter…)` 31, `Depends(get_redis)` 29 (`grep`); 43 aliases `X = Annotated[…, Depends(…)]`.
- **Exemplo:** `session: AsyncReadSession = Depends(get_db_read_session)` (`polar/subscription/endpoints.py:88`), com `from fastapi import Depends` (`:6`).
- **O que o Librarian faz:**
  - **A chamada `Depends(…)`: 785 lacunas `NO_CANDIDATE_IN_PROJECT` e 2 "para fora".** Não por falta de perfil: pelo achado da seção 4.2, o `fastapi` é tomado pelo arquivo do SDK, `project_module` dá verdadeiro e o escopo dá `Undecided` (`python_from`, `resolve.rs:2150`). As 2 "para fora" são `from fastapi.params import Depends` (`polar/file/auth.py:16`, `:24`), que o recurso não pega. Corrigido o achado, as 787 sairiam **linha cheia para fora** (`basis` `import`), que está certo: o `Depends` é do FastAPI.
  - **A injeção** (o FastAPI chama `get_db_session` e passa o resultado como `session`): **não aparece de jeito nenhum**, nem ligação, nem lacuna. `get_db_session` está ali como valor, não como chamada; o medidor não acha nenhuma chamada escrita a `get_db_session`, `get_db_read_session` ou `get_redis`. **Então não sai lacuna, como a RD-187 esperava: não sai nada.**
  - O tipo do parâmetro injetado (`AsyncSession`, `AsyncReadSession`) vem escrito, e é de fora: `session.execute(…)` sai pela regra do tipo, como em qualquer parâmetro.
- **O aviso que existe e não é emitido:** `DECORATOR_NOT_EVALUATED` está no catálogo e no contrato (`crates/librarian-core/src/catalog.rs:83`; `docs/plano/contrato/delivery-v0.schema.json:72`), mas nenhum código do núcleo o emite (só a tradução da página, `crates/librarian-studio/web/index.html:5632`) [`grep` em `crates`, `tools` e `docs/plano`; não pega um id montado por texto].

### 7.2 Os singletons de serviço e os repositórios

- **O desenho:** `subscription = SubscriptionService()` no fim do `service.py` (`polar/subscription/service.py`, última linha; a classe em `:636`), importado como `from .service import subscription as subscription_service` (`polar/subscription/endpoints.py:60`) e chamado `subscription_service.get(session, auth_subject, id)` (`:170`). 69 `service.py` com `nome = XService()` no nível do módulo (`grep`).
- **O que o Librarian faz: 5.137 chamadas `x_service.m()`** (receptor cujo primeiro nome termina em `_service`): **16 linhas cheias**, 3.180 tracejadas (1.933 `unique`, 1.247 homônimos), 1.940 lacunas (1.398 acima do teto, 542 sem candidata), 1 "para fora". O receptor é ligado pelo import a uma variável do módulo, e a regra não lê o tipo dela (o construtor escrito na atribuição): cai na regra do nome. Exemplos: `benefit_grant_service.create(…)` (`polar/benefit/grant/endpoints.py:49`), lacuna acima do teto; `organization_email_service.send_code(…)` (`polar/organization_email/endpoints.py:56`), homônimos `OrganizationEmailService.send_code | CustomerSessionService.send_code`; `organization_email_service.get_current(…)` (`:39`), `unique`.
- **O repositório:** `XRepository.from_session(session)`, 2.601 chamadas, 1.920 linhas cheias `type` (o nome da classe é escrito). Mas o uso, `repository.m()` (2.547): 232 linhas cheias, 1.332 tracejadas (686 `unique`, 374 homônimos, 272 `DISPATCH_BODIES`), 983 lacunas. Ex.: `repository.get_base_statement()` (`polar/customer_portal/endpoints/member.py:64`), `DISPATCH_BODIES`; `repository.paginate(…)` (`:67`), linha cheia.
- [leitura] É o caso de "empresa" que a RD-187 pediu: o caminho `endpoint → service → repository` sai quase todo tracejado ou lacuna. Não é falso (a tracejada e a lacuna dizem que não sabem), mas o percurso do passo 7 pararia nas pontas "não seguidas". A leitura que faltaria é de linguagem, não de framework: o tipo de uma variável de módulo atribuída uma vez por construtor de uma classe do projeto (D6).

### 7.3 O despacho

- **As tarefas:** `enqueue_job("ator", …)`: 170 chamadas, todas linha cheia `import` para `enqueue_job` (`polar/worker/_enqueue.py:388`), que está certo; 102 levam o nome do ator como texto fixo (`grep`). **O ator chamado pelo texto não é ligado** (nem lacuna): é despacho por texto. O decorator `@actor(…)`: 198 chamadas, linha cheia `import` para `polar.worker.actor`; 197 `@actor(` em `polar/` (`grep`).
- **As rotas:** os decorators `router.get(…)`, `router.post(…)` e afins: 553 chamadas, 309 lacunas acima do teto, 195 sem candidata, 49 homônimos. A função do endpoint não tem quem a chame no código (quem chama é o FastAPI); nenhum aviso diz isso (seção 7.1).
- **Os eventos e webhooks** (`webhook_service.send(…)`, `event_service.…`, `publish`): 266 chamadas, 93 acima do teto, 117 sem candidata, 56 tracejadas. Ex.: `webhook_service.send(…)` (`polar/license_key/service.py:259`), lacuna acima do teto.

## 8. Item 7: a régua e o gabarito de tipos [leitura; nada instalado]

**A régua do Python hoje** é o mypy pelo `tools/precisao/gabarito/tipos_py.py` (a lógica do `dmypy inspect --show definition`, numa passada), mais a execução; o scip-python ficou de fora por quebrar no Windows (RD-66). As opções para o Polar:

- **G1 (recomendada): o mypy pelo `tipos_py.py`, sobre todo o `polar/` (e os testes do recorte).** É a régua de hoje, sem ferramenta nova; o Polar passa no mypy no commit proposto (o CI exige, seção 2), com a configuração dele (`pyproject.toml:184-192`, o plugin `pydantic.mypy`). Gera o alvo de cada chamada para toda a população, não só para a amostra (a lição da RD-187). **Instalar:** o Python 3.14 (o `requires-python`), o `uv`, e as dependências do Polar pelo `uv sync --locked` (246 pacotes no `uv.lock`) num ambiente fora do repositório, ex.: `C:\Users\beatl\librarian-gabaritos\venv-polar\` (como o `venv-hc`). **Risco não conferido:** algum pacote sem roda para o Windows com o 3.14; os marcadores do `uv.lock` já tiram o `uvloop` no `win32` (`uv.lock:4670`), e o resto só se sabe instalando.
- **G2: o scip-python no Linux (WSL).** O mesmo SCIP da régua do Rust (RD-67) e ids na gramática do SCIP; o defeito da RD-66 é só do Windows. Pede o WSL, o Node, o scip-python e as mesmas dependências do Polar no Linux.
- **G3: o pyright ou o ty por LSP ("ir para a definição").** Pede escrever um cliente LSP; o `ty` é novo (o Polar o usa só em `packages/` e `services/`, `justfile:18`).
- **A execução** (a outra metade da régua de hoje): a suíte do Polar pede Postgres, Redis e outros serviços. [leitura] Fica de fora, ou como reserva, a decidir; o mypy sozinho é a régua de tipos.

## 9. Item 8: a amostra e o lugar no portão [leitura]

**Os estratos**, sorteados com **semente fixa, registrada no relatório** (proposta: `20261210`, a data da Parada 1 do 5e, como no 5d), pela ocorrência (`occKey`, RD-119), sobre a população do recorte escolhido (D2). Cada chamada vai com a resposta do Librarian e a do gabarito de tipos (D8), e o usuário decide a verdade:

| Estrato | O que entra | Tamanho |
|---|---|---:|
| E1 | Linha cheia para o projeto, por `basis` (`type`, `import`, `scope`, `receiver`) | 30 |
| E2 | Linha cheia para fora (inclusive as reexportações, como o `CronTrigger`) | 25 |
| E3 | Tracejada `unique` | 20 |
| E4 | Tracejada de homônimos e `DISPATCH_BODIES` | 20 |
| E5 | Lacunas (`NO_CANDIDATE_IN_PROJECT`, `ABOVE_CANDIDATE_LIMIT`, `RECEIVER_TYPE_NOT_WRITTEN`) | 25 |
| E6 | Injeção: a chamada `Depends(…)` e o primeiro uso do parâmetro injetado | 15 |
| E7 | Despacho: `enqueue_job`, `@actor`, os decorators de rota, os webhooks e eventos | 15 |
| E8 | Singletons e repositórios: `x_service.m()` e `repository.m()` | 25 |
| E9 | As encadeadas a partir de função de fora (RD-189) | 10 |
| E10 | As que o passo mudar (o recorte, o "fim do caminho"): todas, se forem poucas; senão, 15 | até 15 |
| E11 | A da RD-190 (`polar/subscription/service.py:2678`) | 1 |
| | **Total** | **cerca de 200** |

[leitura] O tamanho fica entre o do Healthchecks (171) e o do ray tracer (70) somados (`tools/precisao/fixtures/amostra-hc.json`, `amostra-rt.json`); o gabarito de tipos cobre a população inteira, e a amostra é o que passa pelos olhos do usuário.

**O lugar no portão:** fixtures novas são verdade validada pelo usuário, num passo próprio (RD-21, RD-57). Então:
- **No 5e:** a mudança na regra (o recorte e o "fim do caminho") passa pelo portão de hoje, Healthchecks e ray tracer, com `--previsao` se mudar alguma categoria (o caso do `html` não está nas fixtures); o Polar é medido pelo gabarito de tipos, como conferência, sem reprovar.
- **Num passo próprio, depois do 5e e antes do 6** (o nome a decidir, ex.: 5f): o usuário valida a amostra, as fixtures `amostra-polar.json` entram, o portão ganha o terceiro projeto e a linha de base é regravada com a aprovação dele.
- **O portão precisa ler o grafo do Polar:** com o projeto inteiro ou com o recorte de produção, o `loadGraph` falha (seção 3); com o recorte de cobrança, não. Ler o grafo em partes é trabalho no `tools/precisao/`.

## 10. As decisões

Cada uma: a pergunta em linguagem simples, uma analogia, as opções, o custo e a minha recomendação [leitura].

### D1. O commit do Polar e a lista do Python

**Em uma frase:** que versão do Polar congelar como o "texto da prova".
**Analogia:** escolher a edição de um livro para a prova: a edição que está nas livrarias e foi revisada.
- **A (recomendada):** `d15f7e7`, o que está em produção, com o CI do servidor verde (mypy incluso). A lista dos builtins do 3.13.18 fica, com a spec registrando que vale para o 3.14.11 (os mesmos nomes).
- **B:** um commit mais antigo, de uma data redonda. Sem ganho: não há tag de versão do servidor.

**Custo:** nenhum; o clone já está no commit.

### D2. O tamanho: inteiro ou recorte

**Em uma frase:** analisar o servidor todo ou só uma parte.
**Analogia:** testar o corretor ortográfico num livro inteiro ou em dois capítulos: o livro inteiro mostra mais, mas a correção à mão fica impossível e a impressora não aguenta o arquivo.
- **A, o servidor inteiro:** 130.675 chamadas, 520 s para gerar, grafo de 1,8 GB; o portão não lê (precisaria ler o grafo em partes), o `/api/calls` leva 5 a 8 s. Não exercita o limite da RD-188 (nenhum falso nele).
- **B, só produção (`polar/`, `packages/currency`):** 45.642 chamadas, 65 s, grafo de 563 MB; o portão ainda não lê. 17 falsos "para fora" (`polar_sdk`).
- **C (recomendada), cobrança e assinaturas** (a sugestão da RD-187): 12.186 chamadas, 10,7 s, 150 MB; o portão lê. Exercita o limite da RD-188 em 3.054 chamadas, e também o "fim do caminho" (o `sqlalchemy` aparece em todo repositório).
- **D, cobrança e assinaturas mais o núcleo** (`polar/models`, `polar/kit`, `polar/worker`): menos chamadas cortadas pelo recorte, porque os modelos são o tipo de quase todo receptor; não medido.

**Custo da C:** os modelos (`polar.models`) ficam fora, então os receptores tipados por eles ficam lacuna; o estrato E8 sai menor. [leitura] Para testar a regra, a C basta; a D é o meio-termo se você quiser os modelos dentro.

### D3. Como a regra sabe que um módulo é do projeto e ficou fora do recorte

**Em uma frase:** como distinguir "isto é de outra empresa" de "isto é nosso, mas não li".
**Analogia:** um carteiro que só conhece as ruas do seu bairro: uma carta para outra rua da mesma cidade não é "do exterior".
- **R1, pelas pastas analisadas:** sem campo novo; pega 3.046 das 3.054 do recorte C (falham as 8 `polar_currency`).
- **R2, raízes declaradas pela pessoa:** pega todas; campo novo nas `Settings`, gravado no run.
- **R3, pelo `pyproject.toml`:** pega todas sem a pessoa; um leitor de empacotamento por ecossistema.
- **R4, o disco fora das `inputs`:** pega tudo do repositório; formato novo da edição.
- **(recomendada) R1 com R2:** R1 resolve o caso comum sem dado novo, e R2 cobre os pacotes do workspace fora das pastas analisadas; nas duas, uma raiz que não se sabe é de fora continua decidida como hoje.

**E o motivo da lacuna:** (a, recomendada) reaproveitar `NO_CANDIDATE_IN_PROJECT` com um detalhe "módulo do projeto fora das pastas analisadas", sem mudar o contrato; (b) um id novo, que é versão nova do contrato (RD-74, RD-95).

### D4. O achado do "fim do caminho"

**Em uma frase:** a regra confunde um pacote de fora com uma pasta do projeto de mesmo nome.
**Analogia:** achar que "Paris" no endereço é a cidade da França porque existe uma rua Paris no bairro.
- **A (recomendada): o recurso de `resolve.rs:1524-1526` só vale para uma raiz que a regra sabe ser do projeto (D3) ou para o layout `…/src/<pacote>/`.** Acaba com as 11 linhas cheias falsas; cerca de 10,7 mil chamadas do Polar passam de lacuna ou tracejada a linha cheia "para fora" (as do `sqlalchemy`, `fastapi`, `json`, `math`, `jwt`, `logfire`); no Healthchecks, 1 (`hc/lib/html.py:76`, fora das fixtures). Entra no 5e, junto do recorte (é o mesmo lugar do código).
- **B: tirar o recurso.** Perde o `polar_sdk` e o `polar_currency` (layout `src/`), que viram "de fora" falsos.
- **C: deixar como está, com o limite escrito.** O passo 6 guardaria 11 linhas cheias falsas.

**Custo da A:** a previsão do portão (o Healthchecks não deve mudar na amostra; a conferir na Parada 1 da implementação) e os testes de um pacote de fora com nome de subpacote do projeto.

### D5. O `Depends` e os decorators do framework, sem perfil

**Em uma frase:** o que dizer quando quem chama uma função é o framework, não o código.
**Analogia:** uma peça de teatro em que o diretor chama os atores por trás das cortinas: o roteiro não diz quem entra, só que alguém vai entrar.
- **A (recomendada para o 5e): sem perfil, com o limite escrito na spec.** Corrigido o D4, a chamada `Depends(…)` sai linha cheia para fora (certo: é do FastAPI); a injeção e a rota continuam sem aparecer, e a spec escreve esse limite. Os perfis seguem congelados até o 8 (RD-27).
- **B: uma lacuna geral de linguagem**, "função do projeto passada como valor a uma chamada de fora" (o `Depends(get_db_session)`, mas também `map(f, …)`), e o `DECORATOR_NOT_EVALUATED`, que já existe no contrato, emitido nos decorators de fora. Não é perfil de framework; pede uma regra nova e, para o caso do valor, talvez um id novo (versão do contrato). 787 `Depends`, 553 decorators de rota e 198 `@actor` no Polar.
- **C: o perfil do FastAPI.** Contra a RD-27, a não ser que você reabra.

**Custo:** A, nenhum código além do D4; B, uma regra e o contrato.

### D6. Os singletons de serviço

**Em uma frase:** `subscription = SubscriptionService()` diz qual é a classe, mas a regra não lê isso quando o nome é importado.
**Analogia:** uma placa na porta dizendo "Contabilidade", que o carteiro não lê porque a carta chega pelo apelido do setor.
- **A (recomendada): fica como está, com o limite escrito; a ideia vai para o PLANO.** As 5.137 chamadas `x_service.m()` continuam tracejadas ou lacuna, nunca falsas; o estrato E8 mede na verdade validada quantas o código decidiria.
- **B: no 5e, ler o tipo de uma variável de módulo atribuída uma vez por construtor de classe do projeto.** Ganha alcance no caso típico de empresa; é regra nova num passo que é de medir, com previsão e conferência próprias.

**Custo da A:** o percurso do passo 7 para muito cedo no Polar; **da B:** o 5e cresce, e o risco de uma variável reatribuída.

### D7. As RD-189 e RD-190: reabrir alguma coisa?

**Em uma frase:** o preço medido das duas regras de segurança do 5d pede voltar atrás?
**Analogia:** um cinto de segurança que às vezes trava: vale ver quantas vezes trava antes de tirar.
- **RD-190:** 1 caso, 0 homônimos que concordam. **Não reabrir** (recomendado).
- **RD-189:** 2.544 encadeadas lacuna ou tracejada (3,0% da produção), nenhuma falsa. **Não reabrir agora** (recomendado); a ideia dos stubs (typeshed) fica para depois do 8, como está no PLANO. A outra opção é antecipar a leitura dos stubs, que pede uma fonte de fora e uma régua para ela.

### D8. A régua de tipos

**Em uma frase:** quem diz, para cada chamada, qual função de verdade roda.
**Analogia:** a chave de respostas da prova: tem de vir de alguém confiável e do mesmo livro.
- **G1 (recomendada):** o mypy pelo `tipos_py.py`, com o ambiente do Polar (Python 3.14, `uv`, `uv sync --locked`) em `C:\Users\beatl\librarian-gabaritos\venv-polar\`, instalado no começo do 5e com a sua autorização.
- **G2:** o scip-python no WSL.
- **G3:** pyright ou ty por LSP.
- **A execução:** de fora, ou só de reserva (pede Postgres e Redis).

**Custo da G1:** instalar e conferir que o `uv sync` funciona no Windows; se não funcionar, a G2.

### D9. A amostra

**Em uma frase:** quais chamadas passam pelos seus olhos.
**Analogia:** a fiscalização de uma obra: olhar um pouco de cada tipo de serviço, não só o que mudou hoje.
- **A (recomendada):** os 11 estratos da seção 9, cerca de 200 chamadas, semente `20261210` registrada.
- **B:** menor (cerca de 100: 10 por estrato), mais barata, com menos poder de achar erro por estrato.

### D10. O lugar do Polar no portão e o nome da spec

**Em uma frase:** quando o Polar começa a reprovar passos.
**Analogia:** um juiz novo só entra no tribunal depois de jurar.
- **A (recomendada):** no 5e, o Polar é medido pelo gabarito como conferência, sem reprovar; o portão continua com Healthchecks e ray tracer. A verdade do Polar num **passo próprio** entre o 5e e o 6 (você valida a amostra; entram as fixtures; a linha de base é regravada); o 6 passa a depender dele.
- **B:** a validação da amostra como última parada do 5e. Mistura a regra e a verdade num passo só.
- **O nome da spec:** proponho `docs/plano/spec-05e-polar.md`.

**Custo:** um passo a mais antes do 6, e o `tools/precisao/` aprender a ler o grafo em partes, se a D2 não for a C.

## 11. O que mudou em cada crate (RD-91) e os dados

- **Nenhuma crate mudou.** O protótipo e o medidor viveram só nas cópias do scratchpad (`C:\Users\beatl\AppData\Local\Temp\claude\s\761150597044\scratchpad\5e\`: `base\`, `novo\`), copiados para `C:\Users\beatl\librarian-gabaritos\documentacao-5e\` (scripts, o diff do protótipo, as saídas do medidor, as análises e o `LEIAME.txt`).
- **No repositório:** este relatório; `docs/plano/00-estado.md` (o CI do 5d marcado [verificado]; depois da D2, uma linha em "Para acompanhar": o porte do Polar inteiro para os passos 6 e 7).
- **Fora do Git:** o clone do Polar em `C:\Users\beatl\librarian-gabaritos\polar\` (`d15f7e7`); as cópias da `.studio` com os runs em `%TEMP%` (`librarian-precisao-IqZzRu`, `-ZDTRUk`, `-gtRl9m` e, da D2, `-ZDeCmq`, `-gRFY1T` e `-Zq2qKH` (o recorte escolhido); os ids no `LEIAME.txt`).
- **A `.studio` original:** os mesmos três hashes antes e depois (seção 0).

## 12. D2: os recortes C+M e D medidos (decisão do usuário, 09/12/2026) [verificado, onde não diz leitura]

**Como medi.** Como na seção 3. Os runs vieram do studio da `base` (o código de `01f6dcb` com o medidor), cada um numa cópia nova da `.studio` em `%TEMP%` (`librarian-precisao-ZDeCmq`, `polar-cm`, run `20261209-205149`; `librarian-precisao-gRFY1T`, `polar-d`, run `20261209-205205`); o medidor da `base` rodou sobre a edition de cada run. O `loadGraph` é o de `tools/precisao/lib.js:80`, chamado sozinho no Node (`--max-old-space-size=8192`).

**"Por causa do recorte"** é a comparação de cada chamada do recorte com a mesma chamada no Polar inteiro (o mesmo arquivo e os mesmos bytes, o mesmo commit): a resposta mudou e só o recorte explica. A raiz é a do import que a regra leu (o do primeiro nome do receptor, senão o do nome simples). Scripts `recorte5e.js`, `recorte5e-det.js` e `recorte5e-tab.js`, saída `documentacao-5e\recortes-d2.json`. O que a comparação não pega: uma chamada que muda no recorte para a mesma classe (ex.: tracejada com outra lista de alvos) não conta; e o inteiro não é a verdade, só a resposta da regra com tudo à vista.

### 12.1 Os quatro recortes

| | C: cobrança e assinaturas | C+M: C mais `polar/models` | D: C+M mais `polar/kit` e `polar/worker` | Produção (seção 3) |
|---|---:|---:|---:|---:|
| Fontes / símbolos | 67 / 2.507 | 190 / 5.431 | 259 / 6.544 | 1.187 / 21.468 |
| Chamadas | 12.186 | 15.094 | 16.896 | 45.642 |
| Gerar | 10,7 s | 15,9 s | 18,0 s | 65 s |
| Grafo (`graph-v2.json`) | 149 MB | 200 MB | 220 MB | 562 MB |
| O `loadGraph` lê? | sim (0,4 s) | sim (0,6 s, 218 MB no heap) | sim (0,6 s, 242 MB no heap) | não (`ERR_STRING_TOO_LONG`) |
| Medidor (uma passada) | 6 s | 9 s | 12 s | 57 s |
| Linha cheia / para fora / tracejada / lacuna | 1.562 / 6.363 / 961 / 3.300 | 1.850 / 8.692 / 1.167 / 3.385 | 3.063 / 7.767 / 1.766 / 4.300 | 12.090 / 15.072 / 5.532 / 12.948 |

O grafo cresce com as chamadas, não com os arquivos: os testes de cobrança (`tests/subscription`, `tests/order`…) são a maior parte dos 149 MB de C [leitura, pela conta de chamadas por pasta da seção 3].

### 12.2 O que o recorte faz com as respostas, por raiz

**"Para fora" falsa** (fora no recorte; no inteiro, linha cheia, tracejada ou lacuna):

| Raiz | C | C+M | D | Pega com R1 / R2 (seção 4.4) |
|---|---:|---:|---:|---|
| `tests.*` (quase tudo `tests.fixtures`) | 1.692 | 1.692 | 1.692 | R1 |
| `polar.*` | 1.354 | 1.238 | 609 | R1 |
| `polar_currency` | 8 | 10 | 10 | R2 |
| sem import (receptor: `super().__init__`, `self.create` de uma base fora do recorte) | 36 | 41 | 47 | [leitura] depende de onde a regra decide o tipo do receptor; não medido |
| **Total** | **3.090** | **2.981** | **2.358** | |

Os maiores `polar.*` de D: `polar.product` 150, `polar.reducer` 72, `polar.event` 68, `polar.meter` 44, `polar.exceptions` 41, `polar.config` 21, `polar.observability` 19, `polar.auth` 16. Em C, `polar.kit` 497 e `polar.models` 254; em C+M, `polar.kit` 611 (os modelos importam o kit). As C batem com a seção 4.3: 1.354 + 1.692 + 8 = 3.054, mais as 36 do receptor, que a conta por import não via.

**Não entram como falsas** os "para fora" de `sqlalchemy`, `fastapi`, `json`, `math` e `logfire` que no inteiro são lacuna ou tracejada: é o achado da seção 4.2 ao contrário (o recorte está certo e o inteiro, errado). São 219 em C, 1.005 em C+M e 50 em D.

**Lacuna a mais** (lacuna no recorte; no inteiro, linha cheia ou tracejada). É o recorte dizendo que não sabe, o lado que a RD-188 aceita; conta o que se perde:

| De onde | C | C+M | D |
|---|---:|---:|---:|
| receptor sem import (o tipo ou as candidatas estão fora: `self.session.add`, `self.get_base_statement()`) | 695 | 625 | 426 |
| `polar.*` | 167 | 168 | 34 |
| import relativo (`from .x import y`) | 88 | 88 | 25 |
| achado 4.2 (`sqlalchemy` tomado por `polar/kit/extensions/sqlalchemy`, que só D analisa) | 6 | 4 | 88 |
| outro de fora | 3 | 3 | 2 |
| **Total** (no inteiro: linha cheia / tracejada / para fora) | **959** (325 / 631 / 3) | **888** (309 / 576 / 3) | **575** (22 / 553 / 0) |

### 12.3 Dois efeitos do recorte que não são lacuna nem "para fora"

- **Linha cheia no recorte que no inteiro é tracejada:** 3 em C e C+M, 26 em D.
  - As 3 de C, C+M e D são **linhas cheias falsas**: `self._render_page_footer(…)`, `self.set_metadata()` e `self._render_body()` (`polar/invoice/generator.py:620`, `:658`, `:660`) saem para os métodos de `InvoiceGenerator`. `ReceiptGenerator` e `CreditNoteGenerator` herdam dela (`polar/receipt/generator.py:173`, `polar/credit_note/generator.py:136`) e sobrescrevem esses métodos (`polar/receipt/generator.py:179`, `:193`, `:286`; `polar/credit_note/generator.py:137`). Estão fora do recorte, então o despacho (DISPATCH_BODIES) não as vê. É o limite da RD-188 no despacho, um caso que a seção 4 não previa.
  - As outras 23, só em D, são `repository.update`/`create` em `polar/subscription/service.py` (ex.: `:1013`, `:2979`), ligadas a `RepositoryBase.update`/`create` (`polar/kit/repository/base.py:113`). No inteiro, a resposta é tracejada com `CustomerRepository.update`/`create`, porque o `from_session` devolve `Self` (`polar/kit/repository/base.py:244`), a regra lê `Self` como `RepositoryBase`, e `CustomerRepository` (`polar/customer/repository.py:85`, `:92`, `:119`) sobrescreve os dois métodos. Na verdade, essas linhas cheias estão certas: `SubscriptionRepository`, `SubscriptionUpdateRepository` e `BillingEntryRepository` não sobrescrevem `update` nem `create` [verificado por grep nos `repository.py` de `polar/`; não pega uma sobrescrita em arquivo de outro nome]. Mas a regra chega nelas só por não ver a subclasse irmã.
- **Tracejada com a lista menor:** no inteiro, lacuna `ABOVE_CANDIDATE_LIMIT`; no recorte, menos homônimos cabem no limite e sai tracejada (ex.: `seat_prices.get(customer_id)`, `polar/subscription/repository.py:1070`, com 1 candidata em C e 5 em D). São 308 em C, 361 em C+M e 661 em D. A lista é a das declarações analisadas (RD-188), não a do repositório [leitura].

### 12.4 D traz o achado da seção 4.2 para dentro do recorte

Com `polar/kit` analisado, `import sqlalchemy` volta a cair em `polar/kit/extensions/sqlalchemy/__init__.py` (`resolve.rs:1524-1526`). Em D, das chamadas com import de `sqlalchemy`: 1.175 lacunas, 39 tracejadas e 1.480 "para fora". Com `json`, `math` e `jwt`: 32 lacunas ou tracejadas. E há **1 linha cheia falsa**: `jwt.decode(…)` em `polar/kit/jwt.py:77`, ligada ao `decode` de `:106`. Em C e C+M o achado quase não aparece (o kit fica fora). Corrigido o achado (D4, RD-202), essas chamadas viram "para fora". Para a amostra, isso é bom: o recorte D mostra a correção da D4.

### 12.5 A recomendação

**D**, o maior recorte medido que o portão lê com folga: 220 MB (o limite pedido é cerca de 400 MB; o `loadGraph` para em cerca de 512 MB), 18 s para gerar, 16.896 chamadas.
- Em relação a C, os "para fora" falsos caem de 3.090 para 2.358 e as lacunas a mais, de 959 para 575.
- Os modelos ficam dentro, então os receptores tipados por eles entram no estrato E8.
- O kit traz o achado da D4 e o `RepositoryBase`, a base de todo repositório.
- O que fica: 1.692 falsos de `tests.fixtures` (R1 os pega), 609 de `polar.*` (R1), 10 de `polar_currency` (R2) e 47 do receptor, mais as 3 linhas cheias falsas do despacho. O limite do despacho vai escrito na spec.

**A folga permite crescer** [leitura, não medido]. Com `polar/product`, `polar/reducer`, `polar/event` e `polar/meter`, os quatro maiores `polar.*` que ficam, sairiam 334 dos 609 falsos de `polar.*`. Se o grafo crescer na proporção de C+M para D (cerca de 20 MB a cada 70 fontes), ficaria bem abaixo de 400 MB. Medir só se você quiser esse recorte maior.

### 12.6 O recorte escolhido: D mais as subclasses do `InvoiceGenerator` (decisão do usuário, 09/12/2026) [verificado]

Os módulos: `polar/receipt` (`class ReceiptGenerator(InvoiceGenerator)`, `polar/receipt/generator.py:173`) e `polar/credit_note` (`class CreditNoteGenerator(InvoiceGenerator)`, `polar/credit_note/generator.py:136`). São 10 arquivos e 888 linhas. Entram só as pastas de `polar/`, sem `tests/receipt` e `tests/credit_note`, como os outros módulos acrescentados ao D. O run é `polar-d2`, `20261209-212519`, na cópia `librarian-precisao-Zq2qKH`.

| | D | D + `receipt` + `credit_note` |
|---|---:|---:|
| Fontes / símbolos / nós | 259 / 6.544 / 92.121 | 269 / 6.637 / 93.394 |
| Chamadas | 16.896 | 17.136 |
| Gerar | 18,0 s | 17,3 s |
| Grafo | 220 MB | **223 MB** |
| O `loadGraph` lê? | sim (0,6 s, 242 MB no heap) | **sim (0,7 s, 246 MB no heap)** |
| Linha cheia / para fora / tracejada / lacuna | 3.063 / 7.767 / 1.766 / 4.300 | 3.151 / 7.827 / 1.786 / 4.372 |
| "Para fora" falsas (`tests.*` / `polar.*` / `polar_currency` / receptor) | 2.358 (1.692 / 609 / 10 / 47) | 2.382 (1.692 / 619 / 18 / 53) |
| Lacunas a mais | 575 | 583 |
| Tracejada com a lista menor | 661 | 668 |

- **(a)** O grafo tem 223 MB, abaixo de cerca de 400 MB, e o `loadGraph` lê.
- **(b)** As 3 linhas cheias falsas deixaram de ser linha cheia. `polar/invoice/generator.py:620`, `:658` e `:660` saem tracejadas (`homonym`, `DISPATCH_BODIES`), com as mesmas candidatas do Polar inteiro: `InvoiceGenerator._render_page_footer | ReceiptGenerator._render_page_footer`; `InvoiceGenerator.set_metadata | CreditNoteGenerator.set_metadata | ReceiptGenerator.set_metadata`; `InvoiceGenerator._render_body | ReceiptGenerator._render_body`.
- **(c)** As 23 do `repository.update`/`create` não mudam: continuam linhas cheias para `RepositoryBase`, porque o `CustomerRepository` segue fora. Entram 3 do mesmo tipo, vindas dos módulos novos: `polar/credit_note/service.py:87` (`repository.create`), `:123` (`repository.update`) e `polar/receipt/service.py:111` (`order_repository.update`). Nenhuma das 26 linhas cheias que o inteiro dá tracejadas é falsa [as três classes conferidas na seção 12.3; as 3 novas, pelo mesmo `from_session` sem sobrescrita, leitura].

A saída está em `documentacao-5e\recortes-d2b.json`, e o medidor em `med\pd2-base.jsonl`.

### 12.7 O grafo já guarda "função citada como valor"? (RD-203) [verificado no código e no grafo de 12.6]

**Sim, como ocorrência ligada pelo nome. Não como ligação resolvida.**
- O extrator do Python grava um nó `name_reference` para todo nome lido como valor que não é local. O próprio comentário cita o caso: "a name read as a value (`Depends(get_db)`, `with _lock:`), unless it is local" (`crates/librarian-ingest/src/extractors/python.rs:811-816`).
- Os candidatos são `variable`, `function` e `class` (`python.rs:136`).
- O grafo liga a ocorrência às declarações de mesmo nome por arestas `name_candidate`, e só a guarda quando há alguma (`matched_only`, `python.rs:163-169`; `crates/librarian-ingest/src/graph.rs:399-401`). Se o mesmo arquivo declara o nome no nível de cima, só essa declaração é candidata (`file_scoped`, `python.rs:172-178`; `graph.rs:392-398`). Senão, todos os homônimos do projeto são candidatos.
- O "quem usa" mostra essas ocorrências como uso pelo nome, tipo `name` (`crates/librarian-ingest/src/graph/uses.rs:51-52`, `:276-281`, `:318`).
- O `resolve.rs` não lê `name_reference`: a regra só responde chamadas.

**No grafo de 12.6:** 4.744 nós `name_reference`, todos com candidata. 302 arestas vão para `function`, em 187 ocorrências. Exemplo certo: `default=get_expires_at` (`polar/models/customer_email_verification.py:25`). Exemplo falso: `defaultdict(list)` (`polar/billing_interval/service.py:821`) vai para dois métodos `list` do projeto, porque o nome casa e o builtin não é visto.

**O que o método não pega:**
- O import. O nome casa com qualquer homônimo, então não há linha cheia nem "para fora".
- O nome sem declaração no recorte. `Depends(get_db_read_session)` (`polar/subscription/endpoints.py:88`) não vira nó em 12.6, porque `get_db_read_session` está em `polar/postgres`, fora do recorte.
- Quem recebe o valor. O grafo não sabe que é o `Depends`, nem que o valor vai para algo de fora.
- A função citada por atributo. `Depends(modulo.f)` é `attribute_access`, cujas candidatas são só `field` (`python.rs:144`).
- O nome local (`python.rs:813`).

**Para o aviso do passo 7:** a ocorrência existe, mas o aviso de "função do projeto passada como valor a algo de fora" precisa saber duas coisas que o grafo não guarda: que o nome é a função pelo import, e que o chamador é de fora [leitura].

### 12.8 A R1 pega as "para fora" falsas do receptor? (RD-201) [leitura do código; não medido]

**Não, se ficar só no import.** Das 53 de 12.6 (47 em D), 48 são `super().x(…)`. Exemplo: `polar/billing_interval/service.py:70`; no inteiro, linha cheia para `PolarError.__init__`. O caminho no código:
1. A base escrita, `PolarError`, vem de `from polar.exceptions import …`, e `polar/exceptions` está fora do recorte.
2. `python_from` decide `Scoped::Outside(Import)` (`crates/librarian-ingest/src/resolve.rs:2150-2151`).
3. `base` faz dela um `Base::Outside` (`resolve.rs:1730-1736`).
4. A cadeia de bases não acha o método (`chain_classes`, `resolve.rs:1880`; `left_by_chain` dá `Chain::Nobody`, `:2036`).
5. A resposta é `OutOfChain` (`resolve.rs:2475-2476`), que sai linha cheia para fora com base `type` (`crates/librarian-ingest/src/graph/v2.rs:506`).

Se a R1 mudar só o que `python_from` devolve, `base` continua a tratar o resultado como "de fora", porque junta `Scoped::Nothing` e `Scoped::Outside` na mesma linha (`:1730`). **Para pegar as 48, a R1 precisa chegar à base:** uma base de módulo do projeto fora das pastas analisadas vira `Base::Unknown`. Aí `chain_classes` devolve `None` (`:1881`), e a chamada cai na regra do nome (lacuna ou tracejada).

Os outros lugares que leem um import como "de fora" e que a R1 precisa alcançar no Python:
- o receptor módulo (`module`, `:1174-1187`);
- o nome (`python_from`, `:2142-2151`; `python_alias`, `:2184-2190`);
- o tipo escrito (`TypeAt::Outside`, `:945`);
- o retorno (`ByReturn::Outside`, `:1338`, `:1394`);
- a busca na cadeia (`Search::Outside`, `:1809`).

**As outras 5** são `self.get_base_statement()`, `self.get_one_or_none()` e `self.update()` em mixins sem base de `polar/kit/repository/base.py` (`:311`, `:315`, `:371`, `:375`, `:422`). Os mixins não têm base escrita (`:282`, `:365`, `:400`), então não há import no caminho, e a R1 não as toca. A resposta depende das subclasses que a regra vê, o mesmo limite da RD-209.
