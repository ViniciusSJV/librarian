# Passo 5f, Parada 5: o lote 5 (E5 e E9)

**Sessão de validação, 15/12/2026** ([spec-05f](../../plano/spec-05f-verdade-do-polar.md), itens 1 a 3; RD-226, RD-231). Sem código em `crates/` e sem mexer em `tools/precisao/`. É o último lote.

## 1. O que foi entregue

- **[lote-5.md](lote-5.md):** as 35 chamadas do E5 (25) e do E9 (10), com uma ficha por chamada. **As 35 são de fonte obrigatório:** em 26 o mypy discorda do Librarian, e em 9 ele não dá alvo.
- **Os dados:** [dados/notas-lote-5.json](dados/notas-lote-5.json), a leitura do fonte, e [dados/preenche.js](dados/preenche.js), que preenche as duas colunas quando o usuário pede e faz a conferência de sempre.
- **O lote 4:** as decisões, as correções e a conferência do preenchimento estão em [parada-4.md](parada-4.md), seções 7 e 8. A correção do lote 2 está em [parada-2.md](parada-2.md), seção 10.
- **Fora do Git:** `lote-2-antes-sqlalchemy.md`, `lote-4-corrigido.md` e `lote-5-gerado.md` em `C:\Users\beatl\librarian-gabaritos\passo-05f\` (anotados no `LEIAME.txt`).

## 2. As conferências

- **Nesta parada** [verificado]:
  - o clone em `d15f7e7`, sem nenhuma mudança;
  - a `.studio` original: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`;
  - o recorte em `%TEMP%`: `polar-d2` `77d5301b…`, com 266 arquivos.
- **As linhas citadas** no receptor e na classe de cada ficha foram comparadas com o texto do fonte [verificado].
- **O `mocker.patch` (PL-110)** foi lido no `pytest_mock` do `venv-polar`, sem rodar nada [verificado].

## 3. As contagens do lote (se as propostas forem aceitas)

| Estrato | Chamadas | Categoria no recorte | Artefatos (RD-226) |
|---|---:|---|---|
| E5 | 25 | `sem_candidato` 25 | 4: PL-111 (`ambigua` no inteiro); PL-109, PL-110 e PL-112 (`candidatos_falsos` no inteiro) |
| E9 | 10 | `sem_candidato` 9; `candidatos_falsos` 1 (PL-185) | 1: PL-176 (`candidatos_falsos` no inteiro) |

- **Nenhum `link_falso`**, no recorte nem no inteiro (RD-232).
- **A verdade:** 31 são de fora; 4 são do projeto (PL-100, PL-107, PL-111, PL-117).

**A soma dos 5 lotes** (201 chamadas), com este aceito:

| Categoria | Chamadas |
|---|---:|
| `correta` | 43 |
| `fora_certa` | 43 |
| `ambigua` | 27 |
| `candidatos_falsos` | 38 |
| `sem_candidato` | 50 |
| `link_falso` | 0 |

**Os artefatos das 47: 21**, contra a previsão de cerca de 18 (`docs/reports/documentacao-5f/parada-1.md:67`). A diferença são as 3 `SQLAlchemyMiddleware.get()`, que a previsão dava como `candidatos_falsos` nos dois (Parada 3).

## 4. As dúvidas

1. **`save_fixture(…)` (PL-100, PL-107): o alvo é a função interna.** O teste recebe um parâmetro chamado `save_fixture`, e o chama.
   - O pytest já rodou o fixture `save_fixture` (`tests/fixtures/database.py:206`) e entregou ao teste a função que ele devolve: `_save_fixture` (`:198`), criada dentro de `save_fixture_factory` (`:197`).
   - Pelo critério do "que roda", proponho `save_fixture_factory._save_fixture (tests/fixtures/database.py:198)`, com o nome que o grafo do inteiro lhe dá [verificado].
   - A conta dá `sem_candidato` nos dois lados com qualquer alvo.
2. **`cls(…)` (PL-117): o alvo é a classe `BillingEntry`**, com `relacao: instancia`, como nas criações de objeto do lote 1 (DEC-39).
   - A classe não tem `__init__` próprio: o código que roda é o do SQLAlchemy. Se a decisão "a verdade é o que roda" valesse aqui ao pé da letra, o alvo seria de fora.
   - Recomendo manter a classe: o que a linha faz é criar um `BillingEntry`, e a DEC-39 já trata a criação assim.
   - A conta dá `sem_candidato` com qualquer uma das duas.
3. **PL-185 (`AESGCM(…).encrypt`) é a única tracejada do lote, e a candidata está errada.** O Librarian aponta `EncryptedString.encrypt`, da própria classe em volta, mas o objeto é do `cryptography`.

## 5. O que você valida

- Em [lote-5.md](lote-5.md), as duas últimas colunas de cada linha: **verdade** (`ok` ou a correção) e **como conferiu** (todas `fonte`).
- Para conferir no fonte:
  - **`save_fixture`:** `tests/fixtures/database.py:194-207`;
  - **PL-103 e PL-108:** `polar/kit/repository/base.py:251-269`;
  - **PL-106:** `polar/kit/services.py:11` e `:42-43`, `polar/kit/db/postgres.py:16` e `polar/kit/extensions/sqlalchemy/sql.py:2`;
  - **PL-109:** `polar/worker/_health.py:223-225`;
  - **PL-111:** `polar/billing_interval/service.py:27` e `:195-197`, `polar/reducer/bucket_repository.py:257` e `:477`;
  - **PL-112:** `polar/worker/_httpx.py:13-29`;
  - **PL-117:** `polar/models/billing_entry.py:39` e `:144-151`;
  - **PL-118:** `polar/invoice/generator.py:15`, `:285` e `:627`;
  - **PL-119:** `polar/kit/address.py:242` e `:350`;
  - **PL-185:** `polar/kit/encryption.py:24`, `:167` e `:174`.
- Quando terminar, avise "lote 5 preenchido". Depois vem a Parada 6: a fixture, as marcas de artefato e as contagens finais.

## 6. O que mudou em cada crate (RD-91)

Nenhum crate mudou. Nesta parada, mudou só `docs/reports/passo-05f/`: entraram `lote-5.md`, `parada-5.md`, `dados/notas-lote-5.json` e `dados/preenche.js`; o `lote-4.md` e o `dados/notas-lote-4.json` foram corrigidos, e o `lote-4.md`, preenchido; o `lote-2.md`, o `dados/notas-lote-2.json` e o `parada-2.md` tiveram a frase do `sqlalchemy` corrigida; o `parada-4.md` ganhou as seções 7 e 8.

## 7. As decisões e as correções antes do preenchimento (15/12/2026)

O usuário conferiu o lote 5, com uma segunda opinião de outro agente (só leitura; concordou com 33, corrigiu 2 e confirmou os lotes 2 e 4).

**A correção da verdade (PL-181 e PL-183)** [verificado]: `externo: sqlalchemy: orm.strategy_options.Load.options`. O `contains_eager` devolve um `Load`; o `_AbstractLoad.options`, que eu propus, só levanta `NotImplementedError` (`sqlalchemy/orm/strategy_options.py:876-883`, no `venv-polar`), e roda o `Load.options` (`:1194-1195`). A categoria continua `sem_candidato`. Na tabela, a proposta fica como estava e a correção vai na coluna "verdade"; a ficha ganhou a linha "CORREÇÃO DO USUÁRIO".

**As decisões do usuário:**
1. **`save_fixture` (PL-100, PL-107):** o alvo é a função interna `_save_fixture`.
2. **`cls(…)` (PL-117):** o alvo é a classe `BillingEntry`, com `relacao: instancia`.
3. **As duas completam a 233** (o texto junto está em [parada-6.md](parada-6.md), seção 5): construir um objeto aponta para a classe, mesmo sem `__init__` próprio; e uma verdade de fora nomeia o corpo que roda, nunca um método abstrato da base.

**As outras verdades de fora, pela regra nova** [verificado]: procurei no `venv-polar` um `raise NotImplementedError` no corpo do `joinedload` e do `raiseload` do `_AbstractLoad`, do `is_`, do `options`, do `select_from`, do `where` e do `all` do SQLAlchemy, do `get_actor` do dramatiq, do `get` e do `aclose` do `httpx2`, do `run` do uvicorn, do `set_text_color` do fpdf e do `get` do FastAPI. Nenhum tem. Só as duas corrigidas caíam num método abstrato.

**As correções de texto** (a verdade não muda), cada uma conferida no fonte [verificado]:

| Chamadas | O que mudou na ficha |
|---|---|
| PL-178 | O broker real é o `RoutingRedisBroker` do projeto (`polar/worker/_broker.py:184`), que só sobrescreve o `enqueue` (`:193`); roda o `get_actor` do dramatiq |
| PL-101, PL-102, PL-120 | O `client` é o `IsolatedSessionTestClient` (`tests/fixtures/base.py:16`), cujo `request` (`:34-38`) devolve o `httpx2.Response` |
| PL-100, PL-107 | Há mais um `save_fixture` em `benchmarks/conftest.py:121`, que não alcança esses testes |

## 8. O lote 5 preenchido (15/12/2026)

**Como foi preenchido.** A pedido do usuário, com o `dados/preenche.js`: `ok` em 33, a correção em 2 (PL-181 e PL-183), `fonte` nas 35. Desfazendo só as duas colunas, o arquivo fica idêntico ao de antes do preenchimento (`lote-5-corrigido.md`, fora do Git) [verificado].

**A conferência** [verificado]: as 35 linhas têm as duas colunas, todas `fonte`; as categorias são as da seção 3; nenhum `link_falso` (RD-232); 5 artefatos. O `confere-categoria.js` dá 0 de 201 com leitura diferente da API.
