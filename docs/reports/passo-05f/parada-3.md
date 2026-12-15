# Passo 5f, Parada 3: o lote 3 (E3 e E4)

**Sessão de validação, 14/12/2026** ([spec-05f](../../plano/spec-05f-verdade-do-polar.md), itens 1 a 3; RD-226, RD-227, RD-231). Sem código em `crates/` e sem mexer em `tools/precisao/`.

## 1. O que foi entregue

- **[lote-3.md](lote-3.md):** as 40 chamadas do E3 (20) e do E4 (20), as tracejadas, numa tabela com as colunas da spec e uma ficha por chamada.
  - Primeiro as 31 de "fonte obrigatório": as das 47 e as em que o Librarian e o mypy discordam ou o mypy não dá alvo.
  - Depois as outras 9: PL-057, PL-063, PL-064, PL-067, PL-068, PL-075, PL-082, PL-086 e PL-095.
  - **N** marca as 3 do arquivo não lido (RD-227): PL-080, PL-084 e PL-092.
- **Os dados:** [dados/notas-lote-3.json](dados/notas-lote-3.json), a leitura do fonte. O lote foi gerado pelo `monta-lote.js` com o `api-201-v2.json`. As linhas dos imports são as do nome, com o `vinculo.js` corrigido na Parada 2. Conferi as 7 citações de import de várias linhas com o `vinculo.js` [verificado].
- **Fora do Git:** `lote-3-gerado.md` em `C:\Users\beatl\librarian-gabaritos\passo-05f\`, a cópia de antes do preenchimento (anotada no `LEIAME.txt`).

## 2. As conferências

- **No fim desta parada** [verificado]:
  - o clone em `d15f7e7`, sem nenhuma mudança;
  - a `.studio` original: Healthchecks `cbf718d99cc6…` (933), ray tracer `44c30cc5b50d…` (43), `facts.jsonl` `57a5546d…`;
  - o recorte em `%TEMP%\librarian-5e-rtpiP9\.studio`: `polar-d2` `77d5301b…`, com 266 arquivos.
- **Nada novo rodou** além do `extrai.js` já feito, do `monta-lote.js` e do `vinculo.js`. Nenhum dos três escreve na `.studio`.

## 3. As contagens do lote (se as propostas forem aceitas)

Numa tracejada, a conta dá `ambigua` se a verdade está entre as candidatas e `candidatos_falsos` se não está (`tools/precisao/portao.js:75-78`). Por isso o `link_falso` não pode acontecer neste lote.

| Estrato | Chamadas | Categoria pela conta do portão |
|---|---:|---|
| E3 | 20 | `ambigua` 3 (PL-063, PL-068, PL-075); `candidatos_falsos` 17 |
| E4 | 20 | `ambigua` 4 (PL-078, PL-082, PL-086, PL-095); `candidatos_falsos` 16 |

- **Os 17 `candidatos_falsos` do E3:**
  - 9 `append` de lista: 8 de `list` e 1 da lista da relação do SQLAlchemy (PL-065). A única candidata é `JobQueueManager.append`.
  - 3 `.is_(None)` de coluna do SQLAlchemy. A candidata é `CustomerComparator.is_`.
  - 2 `session.flush()` do `AsyncSession`. A candidata é `JobQueueManager.flush`.
  - 3 `CountryAlpha2(…)` (dúvida 1).
- **Os 16 `candidatos_falsos` do E4:**
  - 10 `dict.get`;
  - 2 `client.get` do `httpx2`;
  - 1 `str.encode`;
  - 3 `SQLAlchemyMiddleware.get()`, cujo alvo não está no grafo (dúvida 2).
- **Nenhum `link_falso`** (RD-232).
- **O mypy discorda do Librarian em 27 e não dá alvo em 4** (a coluna "obrig." do lote) [verificado].
  - Nas 27 em que discorda, o fonte lhe dá razão em 26: as de fora (`append`, `is_`, `flush`, `get`, `encode`).
  - A exceção é PL-078. O mypy dá o protocolo `RepositoryProtocol.get_one_or_none` (`polar/kit/repository/base.py:88`), que só tem a assinatura. O corpo que roda é o de `RepositoryBase` (`:123`), e é esse que proponho.
  - As 4 sem alvo: PL-076 (`any`, de um `json.loads`) e as 3 `SQLAlchemyMiddleware.get()` ("variável", o `@classmethod`).

## 4. As dúvidas

1. **`CountryAlpha2(…)` (PL-057, PL-064, PL-067): proposta de certeza baixa** [verificado o fonte; a convenção é sua].
   - O que o fonte mostra:
     - em `polar/kit/address.py`, a `class CountryAlpha2(StrEnum)` (`:49`) está dentro de `if TYPE_CHECKING:` (`:47`);
     - em tempo de execução, o nome vale `Annotated[StrEnum("CountryAlpha2", […]), …]` (`:54-55`);
     - a chamada roda a máquina da `enum` do Python, e nenhum corpo do projeto.
   - A proposta é `externo`, e a conta dá `candidatos_falsos`.
   - Se você preferir o tipo que o projeto declara (a classe de `:49`, que é o que o mypy e o Librarian dão), a verdade vira `alvo: CountryAlpha2 (polar/kit/address.py:49)` e a conta dá `ambigua`.
   - Nos dois casos não há `link_falso`, porque a resposta é tracejada.
2. **As 3 `SQLAlchemyMiddleware.get()` (PL-080, PL-084, PL-092) seriam artefatos do recorte** (RD-226) [verificado na conta; a verdade é sua].
   - A verdade proposta é `alvo: SQLAlchemyMiddleware.get (polar/worker/_sqlalchemy.py:106)`, o `@classmethod` de um arquivo que o leitor não lê (RD-227).
   - No recorte, a resposta é tracejada com 5 outros `get`, sem a verdade: a conta dá `candidatos_falsos`.
   - No inteiro, a resposta é lacuna `ABOVE_CANDIDATE_LIMIT`. Com uma verdade no projeto, a conta dá `ambigua` (`tools/precisao/portao.js:74`), e essa regra não olha se o alvo está no grafo.
   - Então a categoria muda entre o recorte e o inteiro com a mesma verdade, o que pela RD-226 é artefato.
   - A previsão da documentação 5f dizia "`candidatos_falsos` nos dois" (`docs/reports/documentacao-5f/parada-1.md:65`). Ela valeria só com uma verdade `externo`, que o fonte não sustenta.
   - Isso mexe na conta das cerca de 18 da Parada 6 (`:67`): essas 3 entram como artefato.
   - As outras 14 das 47 deste lote (2 `flush`, 10 `dict.get`, 2 `client.get`) têm verdade `externo` e dão `candidatos_falsos` nos dois, como a previsão.
3. **PL-082 (`self.set_metadata()`, `polar/invoice/generator.py:658`): verdade `ambigua` com os 3 corpos.**
   - As duas subclasses (`CreditNoteGenerator`, `ReceiptGenerator`) sobrescrevem `set_metadata` e herdam `generate`, então qualquer dos 3 corpos pode rodar [verificado].
   - É uma das linhas da RD-209.
4. **PL-065 (`product.prices.append`):** o rótulo de fora diz a coleção do SQLAlchemy (`InstrumentedList`, uma subclasse de `list`). O mypy dá `builtins.list.append`. A conta só olha se é `externo`, então a categoria é a mesma com qualquer dos dois rótulos.

## 5. O que você valida

- Em [lote-3.md](lote-3.md), as duas últimas colunas de cada linha: **verdade** (`ok` ou a correção) e **como conferiu** (`fonte` ou `tabela`).
- As 31 primeiras são de fonte obrigatório.
- Para conferir no fonte:
  - **`CountryAlpha2`:** `polar/kit/address.py:47-55`;
  - **`SQLAlchemyMiddleware.get`:** `polar/worker/_sqlalchemy.py:101-107` e `polar/worker/__init__.py:30`;
  - **`AsyncSession`:** `polar/kit/db/postgres.py:10-28`;
  - **PL-078:** `polar/kit/repository/base.py:88`, `:123` e `:318-359`;
  - **PL-082:** `polar/invoice/generator.py:657-658` e `:871`, `polar/credit_note/generator.py:136-137`, `polar/receipt/generator.py:173` e `:286`;
  - **PL-095:** `polar/models/order_item.py:104-106` e `polar/models/product_price.py:405`, `:432`, `:452` e `:488`.
- Quando terminar, avise "lote 3 preenchido".

## 6. O que mudou em cada crate (RD-91)

Nenhum crate mudou. Nesta parada, mudou só `docs/reports/passo-05f/`: entraram `lote-3.md`, `parada-3.md` e `dados/notas-lote-3.json`. Na Parada 2, também entrou a seção 9 do `parada-2.md` e as 4 linhas de texto do `lote-1.md`.

## 7. As decisões e as correções antes do preenchimento (15/12/2026)

O usuário conferiu o lote 3, com uma segunda opinião de outro agente (só leitura; concordou com as 40).

**As decisões do usuário:**
1. **`CountryAlpha2` (PL-057, PL-064, PL-067; a dúvida 1 da seção 4).** A verdade é o que roda. Um nome que só existe para o verificador de tipos (`if TYPE_CHECKING:`) não é alvo. Fica `externo`, com certeza `alta`. É decisão nova, a registrar como RD no `decisoes.md` no fechamento do passo (a próxima livre é a RD-233).
2. **`SQLAlchemyMiddleware.get` (PL-080, PL-084, PL-092; a dúvida 2).** A verdade proposta fica. Para a Parada 6:
   - o motivo da marca de artefato diz as duas causas: o limite de candidatas entre o recorte e o inteiro, e o arquivo não lido (RD-227);
   - entra em "Para acompanhar": o portão conta como `ambigua` uma lacuna acima do limite cuja verdade nem está no grafo (`tools/precisao/portao.js:74`).

**As correções de texto** (a verdade não muda), cada uma conferida no fonte antes [verificado]:

| Chamadas | O que mudou na ficha |
|---|---|
| PL-088, PL-091 | O objeto real é um `IsolatedSessionTestClient(httpx2.AsyncClient)` (`tests/fixtures/base.py:16`, criado em `:81`), subclasse do projeto que define só o `__init__` (`:27`) e o `request` (`:34`), não o `get`. Roda o `get` do `httpx2` |
| PL-089 | `JSONEncoder.encode` é o único **método** `encode`; há também a função `encode` em `polar/kit/jwt.py:49` |
| PL-064, PL-067 | O código passa `"FR"`, não `"US"` |
| PL-057, PL-064, PL-067 | Chamar o `Annotated` roda primeiro o `__call__` do alias do `typing`, que chama o `EnumType.__call__`; os dois são de fora. A certeza passa a `alta` |
| PL-078 | A ressalva fechou: das 63 linhas com o mixin, uma é a definição (`polar/kit/repository/base.py:318`) e as outras 62 são classes com `RepositoryBase` nas bases |
| PL-068 | A justificativa cita também `polar/models/subscription.py:394-395`, o tipo de `pending` |
| PL-058, PL-071, PL-074 | Só a formatação: havia crases fora do lugar no "O receptor" (achado do agente, não pedido) |

## 8. O lote 3 preenchido (15/12/2026)

**Como foi preenchido.** A pedido do usuário: `ok` nas 40; `fonte` em 35 (as 31 obrigatórias, PL-057, PL-063, PL-064 e PL-067); `tabela` em 5 (PL-068, PL-075, PL-082, PL-086, PL-095). Desfazendo só as duas colunas, o arquivo fica idêntico à cópia corrigida de antes do preenchimento (`lote-3-corrigido.md`, fora do Git), com 40 linhas mudadas [verificado].

**A conferência** [verificado]:
- **As duas colunas:** as 40 linhas têm as duas preenchidas.
- **O fonte obrigatório:** as 31 estão como `fonte`.
- **As correções:** nenhuma verdade mudou; as 40 estão com certeza `alta`.
- **A categoria pela conta do portão** (o `confere-categoria.js` dá 0 de 201 com leitura diferente da API):
  - E3: `candidatos_falsos` 17, `ambigua` 3;
  - E4: `candidatos_falsos` 16, `ambigua` 4.
- **Os casos de atenção:** nenhum `link_falso` (RD-232) e 3 artefatos do recorte (PL-080, PL-084, PL-092).

**Somando os lotes 1 a 3** (125 chamadas): `correta` 43, `fora_certa` 40, `candidatos_falsos` 35, `ambigua` 7.
