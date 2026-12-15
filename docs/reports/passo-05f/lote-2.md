# Passo 5f, lote 2: E2 e E7 (40 chamadas)

**Sessão de validação do passo 5f, Parada 2** (14/12/2026; spec-05f, itens 1 a 3; RD-226, RD-231). O fonte é o clone do Polar inteiro em `C:\Users\beatl\librarian-gabaritos\polar\server\` (`d15f7e7`, limpo; conferido no começo da parada). As respostas: o recorte (run `20261210-054244`, grafo e medidor `passo-05e\final3\pd2.jsonl`), o inteiro (run `20261210-060311`, medidor `final3\pt.jsonl`, o local do alvo pelo id, RD-226), o mypy 2.4.1 (o registro do 5e, `amostra-5f.json`) e a relação e a lista que a API dá (`api-201.json`, adendo da Parada 1). Gerado por `dados/monta-lote.js` a partir de `dados/extrai.js`, `dados/notas-lote-2.json` e do `api-201.json`.

**E2** (25): linha cheia "para fora"; pesa a pergunta 4 (o nome não é do projeto; o caso da RD-202). Na API, as 25 caem na lista `out_of_project`, com certeza `full` [verificado]. **E7** (15): o despacho de tarefas e as rotas; pesam as perguntas 3 e 5 nas linhas cheias. As 8 `@actor(…)` saem `decorates` na API, e só dão `correta` se a verdade disser `relacao: decora` (DEC-40, `tools/precisao/portao.js:49`); as 5 `enqueue_job` saem `calls`; as 2 `@router.get(…)` são tracejadas, das 47.

**A linha do alvo** é a que o portão mostra (`show`, `tools/precisao/portao.js:28`): a do `start_line` da declaração.

**Fonte obrigatório** (RD-231): 18 de 40, marcadas com **F** e listadas primeiro (o porquê na coluna "obrig."). As outras 22 podem ser conferidas sobre a tabela. **N** marca as que tocam um arquivo que o leitor de Python não entende (RD-227).

As duas últimas colunas são suas: **verdade** (`ok`, ou a correção: o alvo como `Rótulo (caminho:linha)`, `externo: …` ou `ambígua: …`) e **como conferiu** (`fonte` ou `tabela`). A coluna "proposta" é do agente: **PROPOSTA**, não verdade (DEC-22).

| # | id | obrig. | ARQUIVO:linha | texto | Librarian (recorte) | mypy | inteiro | proposta | verdade | como conferiu |
|---:|---|---|---|---|---|---|---|---|---|---|
| 1 | PL-034 | **F** (mypy sem alvo) | `tests/invoice/test_generator.py:274` | `pytest.mark.skipif( ` | para fora (`import`) | sem alvo (variavel) | igual | PROPOSTA: externo: pytest: mark.skipif (MarkDecorator) (alta) | ok | fonte |
| 2 | PL-042 | **F** (mypy sem alvo) | `polar/subscription/service.py:499` | `super` | para fora (`scope`) | sem registro | igual | PROPOSTA: externo: builtins: super (alta) | ok | fonte |
| 3 | PL-044 | **F** (mypy sem alvo) | `tests/subscription/test_service.py:10525` | `pytest.mark.parametrize( ` | para fora (`import`) | sem alvo (variavel) | igual | PROPOSTA: externo: pytest: mark.parametrize (MarkDecorator) (alta) | ok | fonte |
| 4 | PL-136 | **F** (E7; das 47; Librarian e mypy discordam) | `polar/subscription/endpoints.py:227` | `router.get( ` | tracejada `homonym` RECEIVER_TYPE_NOT_WRITTEN → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: fastapi.routing.APIRouter.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: fastapi: routing.APIRouter.get (alta) | ok | fonte |
| 5 | PL-137 | **F** (E7) | `polar/order/tasks.py:110` | `actor` | cheia `import` → actor (polar/worker/__init__.py:76) | actor (polar/worker/__init__.py:76) | igual | PROPOSTA: alvo: actor (polar/worker/__init__.py:76) (decora) (alta) | ok | fonte |
| 6 | PL-138 | **F** (E7) | `polar/subscription/service.py:1989` | `enqueue_job` | cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) | enqueue_job (polar/worker/_enqueue.py:388) | igual | PROPOSTA: alvo: enqueue_job (polar/worker/_enqueue.py:388) (alta) | ok | fonte |
| 7 | PL-139 | **F** (E7) | `polar/subscription/tasks.py:146` | `enqueue_job` | cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) | enqueue_job (polar/worker/_enqueue.py:388) | igual | PROPOSTA: alvo: enqueue_job (polar/worker/_enqueue.py:388) (alta) | ok | fonte |
| 8 | PL-140 | **F** (E7) | `polar/subscription/service.py:4479` | `enqueue_job` | cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) | enqueue_job (polar/worker/_enqueue.py:388) | igual | PROPOSTA: alvo: enqueue_job (polar/worker/_enqueue.py:388) (alta) | ok | fonte |
| 9 | PL-141 | **F** (E7) | `polar/receipt/tasks.py:54` | `enqueue_job` | cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) | enqueue_job (polar/worker/_enqueue.py:388) | igual | PROPOSTA: alvo: enqueue_job (polar/worker/_enqueue.py:388) (alta) | ok | fonte |
| 10 | PL-142 | **F** (E7) | `polar/subscription/tasks.py:326` | `actor` | cheia `import` → actor (polar/worker/__init__.py:76) | actor (polar/worker/__init__.py:76) | igual | PROPOSTA: alvo: actor (polar/worker/__init__.py:76) (decora) (alta) | ok | fonte |
| 11 | PL-143 | **F** (E7) | `polar/order/tasks.py:387` | `actor` | cheia `import` → actor (polar/worker/__init__.py:76) | actor (polar/worker/__init__.py:76) | igual | PROPOSTA: alvo: actor (polar/worker/__init__.py:76) (decora) (alta) | ok | fonte |
| 12 | PL-144 | **F** (E7) | `polar/subscription/service.py:4481` | `enqueue_job` | cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) | enqueue_job (polar/worker/_enqueue.py:388) | igual | PROPOSTA: alvo: enqueue_job (polar/worker/_enqueue.py:388) (alta) | ok | fonte |
| 13 | PL-145 | **F** (E7) | `polar/receipt/tasks.py:57` | `actor` | cheia `import` → actor (polar/worker/__init__.py:76) | actor (polar/worker/__init__.py:76) | igual | PROPOSTA: alvo: actor (polar/worker/__init__.py:76) (decora) (alta) | ok | fonte |
| 14 | PL-146 | **F** (E7) | `polar/order/tasks.py:167` | `actor` | cheia `import` → actor (polar/worker/__init__.py:76) | actor (polar/worker/__init__.py:76) | igual | PROPOSTA: alvo: actor (polar/worker/__init__.py:76) (decora) (alta) | ok | fonte |
| 15 | PL-147 | **F** (E7) | `polar/order/tasks.py:291` | `actor` | cheia `import` → actor (polar/worker/__init__.py:76) | actor (polar/worker/__init__.py:76) | igual | PROPOSTA: alvo: actor (polar/worker/__init__.py:76) (decora) (alta) | ok | fonte |
| 16 | PL-148 | **F** (E7; das 47; Librarian e mypy discordam) | `polar/subscription/endpoints.py:120` | `router.get( ` | tracejada `homonym` RECEIVER_TYPE_NOT_WRITTEN → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: fastapi.routing.APIRouter.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: fastapi: routing.APIRouter.get (alta) | ok | fonte |
| 17 | PL-149 | **F** (E7) | `polar/subscription/tasks.py:374` | `actor` | cheia `import` → actor (polar/worker/__init__.py:76) | actor (polar/worker/__init__.py:76) | igual | PROPOSTA: alvo: actor (polar/worker/__init__.py:76) (decora) (alta) | ok | fonte |
| 18 | PL-150 | **F** (E7) | `polar/order/tasks.py:480` | `actor` | cheia `import` → actor (polar/worker/__init__.py:76) | actor (polar/worker/__init__.py:76) | igual | PROPOSTA: alvo: actor (polar/worker/__init__.py:76) (decora) (alta) | ok | fonte |
| 19 | PL-031 | — | `tests/billing_interval/test_service_usage_windows.py:443` | `Decimal` | para fora (`import`) | externo: decimal.Decimal | igual | PROPOSTA: externo: decimal: Decimal (alta) | ok | fonte |
| 20 | PL-032 | — | `polar/models/oauth2_client.py:66` | `mapped_column` | para fora (`import`) | externo: sqlalchemy.orm._orm_constructors.mapped_column | igual | PROPOSTA: externo: sqlalchemy: orm.mapped_column (alta) | ok | fonte |
| 21 | PL-033 | — | `tests/order/test_service.py:5321` | `timedelta` | para fora (`import`) | externo: datetime.timedelta | igual | PROPOSTA: externo: datetime: timedelta (alta) | ok | fonte |
| 22 | PL-035 | — | `polar/subscription/schemas.py:837` | `Field` | para fora (`import`) | externo: pydantic.fields.Field | igual | PROPOSTA: externo: pydantic: Field (alta) | ok | fonte |
| 23 | PL-036 | — | `tests/subscription/test_endpoints.py:780` | `datetime` | para fora (`import`) | externo: datetime.datetime | igual | PROPOSTA: externo: datetime: datetime (alta) | ok | fonte |
| 24 | PL-037 | — | `tests/billing_entry/test_service.py:2743` | `list` | para fora (`scope`) | externo: builtins.list | igual | PROPOSTA: externo: builtins: list (alta) | ok | fonte |
| 25 | PL-038 | — | `tests/invoice/test_generator.py:674` | `any` | para fora (`scope`) | externo: builtins.any | igual | PROPOSTA: externo: builtins: any (alta) | ok | fonte |
| 26 | PL-039 | — | `polar/models/payout_account.py:45` | `mapped_column` | para fora (`import`) | externo: sqlalchemy.orm._orm_constructors.mapped_column | igual | PROPOSTA: externo: sqlalchemy: orm.mapped_column (alta) | ok | fonte |
| 27 | PL-040 | — | `polar/models/customer_seat.py:79` | `mapped_column` | para fora (`import`) | externo: sqlalchemy.orm._orm_constructors.mapped_column | igual | PROPOSTA: externo: sqlalchemy: orm.mapped_column (alta) | ok | fonte |
| 28 | PL-041 | — | `tests/subscription/test_service_billing_intervals.py:445` | `time_machine.travel(revoked_at, tick=False)` | para fora (`import`) | externo: time_machine.travel | igual | PROPOSTA: externo: time_machine: travel (alta) | ok | fonte |
| 29 | PL-043 | — | `tests/subscription/test_endpoints.py:559` | `str` | para fora (`scope`) | externo: builtins.str | igual | PROPOSTA: externo: builtins: str (alta) | ok | fonte |
| 30 | PL-045 | — | `polar/billing_entry/service.py:438` | `dataclasses.replace( ` | para fora (`import`) | externo: dataclasses.replace | igual | PROPOSTA: externo: dataclasses: replace (alta) | ok | fonte |
| 31 | PL-046 | — | `tests/order/test_service.py:6794` | `pytest.raises(PaymentFailed)` | para fora (`import`) | externo: _pytest.raises.raises | igual | PROPOSTA: externo: pytest: raises (alta) | ok | fonte |
| 32 | PL-047 | — | `polar/subscription/service.py:4046` | `str` | para fora (`scope`) | externo: builtins.str | igual | PROPOSTA: externo: builtins: str (alta) | ok | fonte |
| 33 | PL-048 | — | `tests/subscription/test_service.py:12913` | `pytest.raises(PolarRequestValidationError)` | para fora (`import`) | externo: _pytest.raises.raises | igual | PROPOSTA: externo: pytest: raises (alta) | ok | fonte |
| 34 | PL-049 | — | `polar/models/event.py:57` | `isinstance` | para fora (`scope`) | externo: builtins.isinstance | igual | PROPOSTA: externo: builtins: isinstance (alta) | ok | fonte |
| 35 | PL-050 | — | `polar/models/catalog.py:78` | `relationship` | para fora (`import`) | externo: sqlalchemy.orm._orm_constructors.relationship | igual | PROPOSTA: externo: sqlalchemy: orm.relationship (alta) | ok | fonte |
| 36 | PL-051 | — | `tests/subscription/test_service.py:6703` | `timedelta` | para fora (`import`) | externo: datetime.timedelta | igual | PROPOSTA: externo: datetime: timedelta (alta) | ok | fonte |
| 37 | PL-052 | — | `tests/subscription/test_service.py:7354` | `Decimal` | para fora (`import`) | externo: decimal.Decimal | igual | PROPOSTA: externo: decimal: Decimal (alta) | ok | fonte |
| 38 | PL-053 | — | `tests/subscription/test_service.py:2370` | `len` | para fora (`scope`) | externo: builtins.len | igual | PROPOSTA: externo: builtins: len (alta) | ok | fonte |
| 39 | PL-054 | — | `polar/billing_interval/service.py:390` | `set` | para fora (`scope`) | externo: builtins.set | igual | PROPOSTA: externo: builtins: set (alta) | ok | fonte |
| 40 | PL-055 | — | `polar/worker/_health.py:42` | `int` | para fora (`scope`) | externo: builtins.int | igual | PROPOSTA: externo: builtins: int (alta) | ok | fonte |

## As fichas

Em cada ficha: o trecho do fonte (`>` marca a linha da chamada; `|`, as outras linhas da ocorrência), a ocorrência inteira pelos bytes da `occKey`, o dono no grafo do recorte, o que há em volta, o receptor, a classe e as bases, as respostas, a pergunta que decide e a PROPOSTA. A categoria ao lado da proposta é a conta do portão (`classify`, `tools/precisao/portao.js:72-80`, copiada em `dados/categoria.js`) se a proposta for aceita.

### 1. PL-034 · E2 · `tests/invoice/test_generator.py:274` · fonte obrigatório (mypy sem alvo)

```text
   266                          quantity=2,
   267                          unit_amount=30_00,
   268                          amount=60_00,
   269                      ),
   270                  ],
   271                  "notes": "谢谢 / 감사합니다 / ありがとうございます",
   272              },
   273              "unicode_cjk",
>  274              marks=pytest.mark.skipif(
|  275                  not InvoiceGenerator.has_cjk_fallback_fonts(),
|  276                  reason="CJK fallback fonts are not installed",
|  277              ),
   278          ),
   279      ],
```

- **A ocorrência** `tests/invoice/test_generator.py@10029-10191` (linhas 274–277, `method_call_observed`): `pytest.mark.skipif( not InvoiceGenerator.has_cjk_fallback_fonts(), reason="CJK fallback fonts are not installed", )`. `pytest.mark.skipif(…)` dentro do `pytest.param(…, marks=…)` da lista do `@pytest.mark.parametrize` (linhas 274-277): o método chamado é o `skipif`, o último antes do parêntese; o `InvoiceGenerator.has_cjk_fallback_fonts()` do argumento é outra ocorrência. [verificado]
- **O dono** no grafo do recorte: `test_generator` (function) [verificado].
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável": o `mark.skipif` é um atributo do `MarkGenerator`); decide o fonte.
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `import pytest` (`tests/invoice/test_generator.py:7`); `pytest.mark.skipif` é um `MarkDecorator` do pytest; o `server/` não tem módulo `pytest` [verificado].
- **A pergunta que decide:** o receptor `pytest.mark` é de fora? Sim: o módulo `pytest`.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"pytest: mark.skipif (MarkDecorator)"}`, certeza `alta`. `import pytest` (tests/invoice/test_generator.py:7); pytest.mark.skipif é do pytest. O mypy não dá alvo (atributo do MarkGenerator). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 2. PL-042 · E2 · `polar/subscription/service.py:499` · fonte obrigatório (mypy sem alvo)

```text
   491      ) -> None:
   492          self.subscription = subscription
   493          self.meter_period_end = meter_period_end
   494          message = (
   495              f"Subscription {subscription.id} meter clock is more than one period "
   496              f"behind (period end {meter_period_end.isoformat()}, now "
   497              f"{now.isoformat()}); halting the meter cycle pending manual intervention."
   498          )
>  499          super().__init__(message)
   500  
   501  
```

- **A ocorrência** `polar/subscription/service.py@17809-17814` (linhas 499, `call_observed`): `super`. `super()` na linha 499 (`super().__init__(message)`): a ocorrência é a chamada `super()` em si; o `.__init__(message)` é outra ocorrência. [verificado]
- **O dono** no grafo do recorte: `SubscriptionMeterCycleLag.__init__` (method) [verificado].
- **Em volta** (leitura do texto): `def __init__( self, subscription: Subscription, meter_period_end: datetime, now: datetime ) -> None:` (:489) ⊂ `class SubscriptionMeterCycleLag(SubscriptionError):` (:486).
- **O receptor:** não há: `super` é nome simples, dentro de `SubscriptionMeterCycleLag.__init__` (`polar/subscription/service.py:489`; a classe em `:486`, `class SubscriptionMeterCycleLag(SubscriptionError)`) [verificado].
- **O Librarian (recorte):** para fora (`scope`), `basis` `scope`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem registro. Sem registro: o gabarito de tipos do 5e não tem esta ocorrência (o mypy registra o `super().__init__`, não o `super()`); decide o fonte.
- **O inteiro:** para fora (`scope`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** Nenhum vínculo de `super` em `polar/subscription/service.py`: é o builtin [verificado].
- **A pergunta que decide:** o nome `super` é o builtin? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: super"}`, certeza `alta`. `super()` é o builtin; nenhum vínculo de super em polar/subscription/service.py. Não confundir com o `.__init__` da mesma linha (RD-217), que é outra ocorrência. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 3. PL-044 · E2 · `tests/subscription/test_service.py:10525` · fonte obrigatório (mypy sem alvo)

```text
 10517          with pytest.raises(NotASeatBasedSubscription):
 10518              async with SubscriptionUpdateContext(
 10519                  session, subscription, subscription_service
 10520              ) as ctx:
 10521                  await subscription_service.update_seats(
 10522                      session, ctx, subscription, seats=10
 10523                  )
 10524  
>10525      @pytest.mark.parametrize(
|10526          "proration_behavior",
|10527          list(SubscriptionProrationBehavior),
|10528      )
 10529      async def test_unchanged_seats(
 10530          self,
```

- **A ocorrência** `tests/subscription/test_service.py@391079-391187` (linhas 10525–10528, `method_call_observed`): `pytest.mark.parametrize( "proration_behavior", list(SubscriptionProrationBehavior), )`. `@pytest.mark.parametrize(…)`, decorador do método de teste `test_unchanged_seats` (linhas 10525-10528); o `list(…)` do argumento é outra ocorrência. [verificado]
- **O dono** no grafo do recorte: `TestUpdateSeats.test_unchanged_seats` (method) [verificado].
- **Em volta** (leitura do texto): `class TestUpdateSeats:` (:10083).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `import pytest` (`tests/subscription/test_service.py:8`); o `server/` não tem módulo `pytest` [verificado].
- **A pergunta que decide:** o receptor `pytest.mark` é de fora? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"pytest: mark.parametrize (MarkDecorator)","relacao":"decora"}`, certeza `alta`. `import pytest` (tests/subscription/test_service.py:8); decorador do pytest no método de teste. O mypy não dá alvo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 4. PL-136 · E7 · `polar/subscription/endpoints.py:227` · fonte obrigatório (E7; das 47; Librarian e mypy discordam)

```text
   219      if (
   220          subscription.cancel_at_period_end or subscription.ends_at
   221      ) and subscription.ended_at:
   222          raise ResourceNotFound()
   223  
   224      return await subscription_service.calculate_charge_preview(session, subscription)
   225  
   226  
>  227  @router.get(
|  228      "/{id}/meter-charge-preview",
|  229      summary="Preview Usage Charge For Subscription",
|  230      response_model=SubscriptionMeterChargePreview,
|  231      responses={404: SubscriptionNotFound},
|  232      tags=[APITag.private],
|  233  )
   234  async def get_meter_charge_preview(
   235      id: SubscriptionID,
```

- **A ocorrência** `polar/subscription/endpoints.py@7684-7911` (linhas 227–233, `method_call_observed`): `router.get( "/{id}/meter-charge-preview", summary="Preview Usage Charge For Subscription", response_model=SubscriptionMeterChargePreview, responses={404: SubscriptionNotFound}, tags=[APITag.private], )`. `@router.get(…)`, decorador do endpoint `get_meter_charge_preview`: o método chamado é o `get` do `router`. [verificado]
- **O dono** no grafo do recorte: `get_meter_charge_preview` (function) [verificado].
- **O receptor:** `router = APIRouter(prefix="/subscriptions", …)` (`polar/subscription/endpoints.py:64`), com `from polar.routing import APIRouter` (`:26`) [verificado].
- **A classe e as bases:** `APIRouter = get_api_router_class(APIRoute)` (`polar/routing.py:23`), que devolve `class _CustomAPIRouter(_APIRouter)` (`polar/kit/routing.py:185`), subclasse do `fastapi.APIRouter` (`polar/kit/routing.py:7`) que só redefine o `__init__` (`:186-190`). Nenhum `get` no projeto nessa classe: roda o `fastapi.routing.APIRouter.get` [verificado]. **As candidatas:** a API dá `candidates` 5, as 5 da lista (o número que o portão lê, `tools/precisao/lib.js:164`, e o que vai para a fixture). O medidor dá 7: todas as declarações chamadas `get` no grafo do recorte (`crates/librarian-ingest/src/graph/v2.rs:202`, "how many declarations the written name matched"), com as 5 da lista e mais 2 funções de endpoint, `get (polar/subscription/endpoints.py:151)` e `get (polar/order/endpoints.py:159)` (as duas, `@router.get("/PL-136", …)` sobre `async def get(`), que uma chamada com receptor não alcança. Não falta candidata na lista, e nenhuma das 7 é o `get` do FastAPI: o grafo só tem declarações do projeto [verificado].
- **O Librarian (recorte):** tracejada `homonym` RECEIVER_TYPE_NOT_WRITTEN, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: fastapi.routing.APIRouter.get (`fastapi.routing.APIRouter.get`). O mypy dá `fastapi.routing.APIRouter.get`, de fora, e o Librarian, 5 candidatas `get` do projeto: discordam; o fonte dá razão ao mypy.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** a classe do `router` (ou alguma base do projeto) define `get`? Não: só o `__init__`; o `get` é do FastAPI. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois, e não é artefato.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: routing.APIRouter.get","relacao":"decora"}`, certeza `alta`. router = APIRouter(...) (polar/subscription/endpoints.py:64); APIRouter é o _CustomAPIRouter de polar/kit/routing.py:185, subclasse do fastapi.APIRouter que só redefine __init__. O get é do FastAPI; as 5 candidatas do Librarian são outros get do projeto. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 5. PL-137 · E7 · `polar/order/tasks.py:110` · fonte obrigatório (E7)

```text
   102          actor_name,
   103          *args,
   104          delay=int(remaining_grace_period.total_seconds() * 1000),
   105          **kwargs,
   106      )
   107      return True
   108  
   109  
>  110  @actor(actor_name="order.created", priority=TaskPriority.LOW)
   111  async def order_created(order_id: Annotated[uuid.UUID, LoggableField]) -> None:
   112      session = SQLAlchemyMiddleware.get()
```

- **A ocorrência** `polar/order/tasks.py@3432-3437` (linhas 110, `call_observed`): `actor`. `@actor(…)`, decorador da função `order_created`: a chamada é a fábrica `actor`, que roda quando o módulo carrega e devolve o decorador (DEC-40). [verificado]
- **O dono** no grafo do recorte: `order_created` (function) [verificado].
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) → actor (polar/worker/__init__.py:76) [function] [verificado, no grafo].
- **O mypy:** actor (polar/worker/__init__.py:76) (`polar.worker.actor`). 
- **O inteiro:** cheia `import` → actor (polar/worker/__init__.py:76) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import actor` (`polar/order/tasks.py:29`, no import entre parênteses aberto em `:24`); `def actor[**P, R](` no nível do módulo em `polar/worker/__init__.py:76`, a função do próprio Polar que embrulha o `dramatiq.actor` (importado como `_actor`, `:9`). Os outros `def actor` do `server/` são métodos do SDK em `packages/sdk/` [verificado].
- **A pergunta que decide:** o nome é a função do projeto, e a chamada está num decorador? Sim e sim: a verdade leva `relacao: decora` (DEC-40); sem ela, a conta do portão daria `link_falso` (`portao.js:49`).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"actor (polar/worker/__init__.py:76)","relacao":"decora"}`, certeza `alta`. `from polar.worker import actor` (polar/order/tasks.py:29); a fábrica de decorador do Polar em polar/worker/__init__.py:76, chamada no decorador de order_created. A API dá `decorates`. O mypy concorda com o alvo. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 6. PL-138 · E7 · `polar/subscription/service.py:1989` · fonte obrigatório (E7)

```text
  1981      def _enqueue_meter_cycle_order(
  1982          self, subscription: Subscription, cutoff: datetime
  1983      ) -> None:
  1984          """
  1985          Enqueue a meter-cycle order for usage before ``cutoff``.
  1986          Snapshots the current product and prices so a product switch in
  1987          the meantime still bills the old product's usage.
  1988          """
> 1989          enqueue_job(
  1990              "order.create_meter_cycle_order",
  1991              subscription.id,
```

- **A ocorrência** `polar/subscription/service.py@81353-81364` (linhas 1989, `call_observed`): `enqueue_job`. Nome simples `enqueue_job(…)`, em `SubscriptionService._enqueue_meter_cycle_order` (`:1981`). [verificado]
- **O dono** no grafo do recorte: `SubscriptionService._enqueue_meter_cycle_order` (method) [verificado].
- **Em volta** (leitura do texto): `def _enqueue_meter_cycle_order( self, subscription: Subscription, cutoff: datetime ) -> None:` (:1981) ⊂ `class SubscriptionService:` (:636).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) e 2 no medidor (todas as declarações com o nome) → enqueue_job (polar/worker/_enqueue.py:388) [function] [verificado, no grafo].
- **O mypy:** enqueue_job (polar/worker/_enqueue.py:388) (`polar.worker._enqueue.enqueue_job`). 
- **O inteiro:** cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import enqueue_job` (`polar/subscription/service.py:149`); `polar/worker/__init__.py:20-26` reexporta `enqueue_job` de `._enqueue`, sem redefinir; `def enqueue_job(` no nível do módulo em `polar/worker/_enqueue.py:388`, o único no nível do módulo; há um método homônimo em `JobQueueManager` (`:86`), que o import de `polar.worker` não alcança [verificado].
- **A pergunta que decide:** pelo reexporte, qual corpo roda? O de `polar/worker/_enqueue.py:388`. A API conta 1 candidata, e o medidor 2 (o método `JobQueueManager.enqueue_job` entra na conta do nome, mas não numa chamada de nome simples).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"enqueue_job (polar/worker/_enqueue.py:388)"}`, certeza `alta`. `from polar.worker import enqueue_job` (polar/subscription/service.py:149), reexportado de polar/worker/_enqueue.py:388 (polar/worker/__init__.py:20-26). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 7. PL-139 · E7 · `polar/subscription/tasks.py:146` · fonte obrigatório (E7)

```text
   138      that floods the webhooks queue.
   139      """
   140      session = SQLAlchemyMiddleware.get()
   141      has_more = await subscription_service.cancel_for_organization(
   142          session, organization_id
   143      )
   144  
   145      if has_more:
>  146          enqueue_job(
   147              "subscription.cancel_for_organization",
   148              organization_id=organization_id,
```

- **A ocorrência** `polar/subscription/tasks.py@5375-5386` (linhas 146, `call_observed`): `enqueue_job`. Nome simples `enqueue_job(…)`, em `subscription_cancel_for_organization` (`:129`). [verificado]
- **O dono** no grafo do recorte: `subscription_cancel_for_organization` (function) [verificado].
- **Em volta** (leitura do texto): `async def subscription_cancel_for_organization( organization_id: Annotated[uuid.UUID, LoggableField], ) -> None:` (:129).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) e 2 no medidor (todas as declarações com o nome) → enqueue_job (polar/worker/_enqueue.py:388) [function] [verificado, no grafo].
- **O mypy:** enqueue_job (polar/worker/_enqueue.py:388) (`polar.worker._enqueue.enqueue_job`). 
- **O inteiro:** cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import enqueue_job` (`polar/subscription/tasks.py:22`, no import entre parênteses aberto em `:16`); `polar/worker/__init__.py:20-26` reexporta `enqueue_job` de `._enqueue`, sem redefinir; `def enqueue_job(` no nível do módulo em `polar/worker/_enqueue.py:388`, o único no nível do módulo; há um método homônimo em `JobQueueManager` (`:86`), que o import de `polar.worker` não alcança [verificado].
- **A pergunta que decide:** pelo reexporte, qual corpo roda? O de `polar/worker/_enqueue.py:388`. A API conta 1 candidata, e o medidor 2 (o método `JobQueueManager.enqueue_job` entra na conta do nome, mas não numa chamada de nome simples).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"enqueue_job (polar/worker/_enqueue.py:388)"}`, certeza `alta`. `from polar.worker import enqueue_job` (polar/subscription/tasks.py:22), reexportado de polar/worker/_enqueue.py:388 (polar/worker/__init__.py:20-26). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 8. PL-140 · E7 · `polar/subscription/service.py:4479` · fonte obrigatório (E7)

```text
  4471          if became_revoked:
  4472              await self._on_subscription_revoked(
  4473                  session,
  4474                  subscription,
  4475                  past_due=became_past_due,
  4476                  notify_customer=notify_customer,
  4477              )
  4478  
> 4479          enqueue_job("customer.state_changed", subscription.customer_id)
  4480          # The change may move the customer to another meter version.
  4481          enqueue_job("reducer.resend_billed_versions", subscription.customer_id)
```

- **A ocorrência** `polar/subscription/service.py@182030-182041` (linhas 4479, `call_observed`): `enqueue_job`. Nome simples `enqueue_job(…)`, em `SubscriptionService._after_subscription_updated` (`:4389`). [verificado]
- **O dono** no grafo do recorte: `SubscriptionService._after_subscription_updated` (method) [verificado].
- **Em volta** (leitura do texto): `async def _after_subscription_updated( self, session: AsyncSession, subscription: Subscription, *, previous_status: Subs` (:4389) ⊂ `class SubscriptionService:` (:636).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) e 2 no medidor (todas as declarações com o nome) → enqueue_job (polar/worker/_enqueue.py:388) [function] [verificado, no grafo].
- **O mypy:** enqueue_job (polar/worker/_enqueue.py:388) (`polar.worker._enqueue.enqueue_job`). 
- **O inteiro:** cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import enqueue_job` (`polar/subscription/service.py:149`); `polar/worker/__init__.py:20-26` reexporta `enqueue_job` de `._enqueue`, sem redefinir; `def enqueue_job(` no nível do módulo em `polar/worker/_enqueue.py:388`, o único no nível do módulo; há um método homônimo em `JobQueueManager` (`:86`), que o import de `polar.worker` não alcança [verificado].
- **A pergunta que decide:** pelo reexporte, qual corpo roda? O de `polar/worker/_enqueue.py:388`. A API conta 1 candidata, e o medidor 2 (o método `JobQueueManager.enqueue_job` entra na conta do nome, mas não numa chamada de nome simples).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"enqueue_job (polar/worker/_enqueue.py:388)"}`, certeza `alta`. `from polar.worker import enqueue_job` (polar/subscription/service.py:149), reexportado de polar/worker/_enqueue.py:388 (polar/worker/__init__.py:20-26). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 9. PL-141 · E7 · `polar/receipt/tasks.py:54` · fonte obrigatório (E7)

```text
    46      except TimeoutLockError:
    47          # Another worker is already rendering. Re-enqueue with a delay
    48          # so the latest refund state isn't lost when their render
    49          # completes against an older snapshot.
    50          log.info(
    51              "receipt render: lock contention, re-enqueueing",
    52              order_id=str(order_id),
    53          )
>   54          enqueue_job("receipt.render", order_id, delay=RENDER_RETRY_DELAY_MS)
    55  
    56  
```

- **A ocorrência** `polar/receipt/tasks.py@1646-1657` (linhas 54, `call_observed`): `enqueue_job`. Nome simples `enqueue_job(…)`, em `_run_receipt_render` (`:36`). [verificado]
- **O dono** no grafo do recorte: `_run_receipt_render` (function) [verificado].
- **Em volta** (leitura do texto): `async def _run_receipt_render(order_id: uuid.UUID) -> None:` (:36).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) e 2 no medidor (todas as declarações com o nome) → enqueue_job (polar/worker/_enqueue.py:388) [function] [verificado, no grafo].
- **O mypy:** enqueue_job (polar/worker/_enqueue.py:388) (`polar.worker._enqueue.enqueue_job`). 
- **O inteiro:** cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import enqueue_job` (`polar/receipt/tasks.py:17`, no import entre parênteses aberto em `:11`); `polar/worker/__init__.py:20-26` reexporta `enqueue_job` de `._enqueue`, sem redefinir; `def enqueue_job(` no nível do módulo em `polar/worker/_enqueue.py:388`, o único no nível do módulo; há um método homônimo em `JobQueueManager` (`:86`), que o import de `polar.worker` não alcança [verificado].
- **A pergunta que decide:** pelo reexporte, qual corpo roda? O de `polar/worker/_enqueue.py:388`. A API conta 1 candidata, e o medidor 2 (o método `JobQueueManager.enqueue_job` entra na conta do nome, mas não numa chamada de nome simples).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"enqueue_job (polar/worker/_enqueue.py:388)"}`, certeza `alta`. `from polar.worker import enqueue_job` (polar/receipt/tasks.py:17), reexportado de polar/worker/_enqueue.py:388 (polar/worker/__init__.py:20-26). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 10. PL-142 · E7 · `polar/subscription/tasks.py:326` · fonte obrigatório (E7)

```text
   318      session = SQLAlchemyMiddleware.get()
   319      repository = SubscriptionRepository.from_session(session)
   320      subscription_ids = await repository.get_grace_expired_past_due_ids(now)
   321  
   322      for subscription_id in subscription_ids:
   323          enqueue_job("subscription.enqueue_benefits_grants", subscription_id)
   324  
   325  
>  326  @actor(
   327      actor_name="subscription.scan_trial_conversion_reminders",
   328      cron_trigger=CronTrigger.from_crontab("30 * * * *"),
```

- **A ocorrência** `polar/subscription/tasks.py@11478-11483` (linhas 326, `call_observed`): `actor`. `@actor(…)`, decorador da função `scan_trial_conversion_reminders`: a chamada é a fábrica `actor`, que roda quando o módulo carrega e devolve o decorador (DEC-40). [verificado]
- **O dono** no grafo do recorte: `scan_trial_conversion_reminders` (function) [verificado].
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) → actor (polar/worker/__init__.py:76) [function] [verificado, no grafo].
- **O mypy:** actor (polar/worker/__init__.py:76) (`polar.worker.actor`). 
- **O inteiro:** cheia `import` → actor (polar/worker/__init__.py:76) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import actor` (`polar/subscription/tasks.py:21`, no import entre parênteses aberto em `:16`); `def actor[**P, R](` no nível do módulo em `polar/worker/__init__.py:76`, a função do próprio Polar que embrulha o `dramatiq.actor` (importado como `_actor`, `:9`). Os outros `def actor` do `server/` são métodos do SDK em `packages/sdk/` [verificado].
- **A pergunta que decide:** o nome é a função do projeto, e a chamada está num decorador? Sim e sim: a verdade leva `relacao: decora` (DEC-40); sem ela, a conta do portão daria `link_falso` (`portao.js:49`).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"actor (polar/worker/__init__.py:76)","relacao":"decora"}`, certeza `alta`. `from polar.worker import actor` (polar/subscription/tasks.py:21); a fábrica de decorador do Polar em polar/worker/__init__.py:76, chamada no decorador de scan_trial_conversion_reminders. A API dá `decorates`. O mypy concorda com o alvo. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 11. PL-143 · E7 · `polar/order/tasks.py:387` · fonte obrigatório (E7)

```text
   379          # or charge.succeeded yet!
   380          if can_retry():
   381              raise Retry() from e
   382          # Raise the exception to be notified about it
   383          else:
   384              raise
   385  
   386  
>  387  @actor(
   388      actor_name="order.update_product_benefits_grants",
   389      priority=TaskPriority.MEDIUM,
```

- **A ocorrência** `polar/order/tasks.py@13468-13473` (linhas 387, `call_observed`): `actor`. `@actor(…)`, decorador da função `update_product_benefits_grants`: a chamada é a fábrica `actor`, que roda quando o módulo carrega e devolve o decorador (DEC-40). [verificado]
- **O dono** no grafo do recorte: `update_product_benefits_grants` (function) [verificado].
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) → actor (polar/worker/__init__.py:76) [function] [verificado, no grafo].
- **O mypy:** actor (polar/worker/__init__.py:76) (`polar.worker.actor`). 
- **O inteiro:** cheia `import` → actor (polar/worker/__init__.py:76) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import actor` (`polar/order/tasks.py:29`, no import entre parênteses aberto em `:24`); `def actor[**P, R](` no nível do módulo em `polar/worker/__init__.py:76`, a função do próprio Polar que embrulha o `dramatiq.actor` (importado como `_actor`, `:9`). Os outros `def actor` do `server/` são métodos do SDK em `packages/sdk/` [verificado].
- **A pergunta que decide:** o nome é a função do projeto, e a chamada está num decorador? Sim e sim: a verdade leva `relacao: decora` (DEC-40); sem ela, a conta do portão daria `link_falso` (`portao.js:49`).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"actor (polar/worker/__init__.py:76)","relacao":"decora"}`, certeza `alta`. `from polar.worker import actor` (polar/order/tasks.py:29); a fábrica de decorador do Polar em polar/worker/__init__.py:76, chamada no decorador de update_product_benefits_grants. A API dá `decorates`. O mypy concorda com o alvo. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 12. PL-144 · E7 · `polar/subscription/service.py:4481` · fonte obrigatório (E7)

```text
  4473                  session,
  4474                  subscription,
  4475                  past_due=became_past_due,
  4476                  notify_customer=notify_customer,
  4477              )
  4478  
  4479          enqueue_job("customer.state_changed", subscription.customer_id)
  4480          # The change may move the customer to another meter version.
> 4481          enqueue_job("reducer.resend_billed_versions", subscription.customer_id)
  4482  
  4483      async def _on_subscription_updated(
```

- **A ocorrência** `polar/subscription/service.py@182173-182184` (linhas 4481, `call_observed`): `enqueue_job`. Nome simples `enqueue_job(…)`, em `SubscriptionService._after_subscription_updated` (`:4389`). [verificado]
- **O dono** no grafo do recorte: `SubscriptionService._after_subscription_updated` (method) [verificado].
- **Em volta** (leitura do texto): `async def _after_subscription_updated( self, session: AsyncSession, subscription: Subscription, *, previous_status: Subs` (:4389) ⊂ `class SubscriptionService:` (:636).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) e 2 no medidor (todas as declarações com o nome) → enqueue_job (polar/worker/_enqueue.py:388) [function] [verificado, no grafo].
- **O mypy:** enqueue_job (polar/worker/_enqueue.py:388) (`polar.worker._enqueue.enqueue_job`). 
- **O inteiro:** cheia `import` → enqueue_job (polar/worker/_enqueue.py:388) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import enqueue_job` (`polar/subscription/service.py:149`); `polar/worker/__init__.py:20-26` reexporta `enqueue_job` de `._enqueue`, sem redefinir; `def enqueue_job(` no nível do módulo em `polar/worker/_enqueue.py:388`, o único no nível do módulo; há um método homônimo em `JobQueueManager` (`:86`), que o import de `polar.worker` não alcança [verificado].
- **A pergunta que decide:** pelo reexporte, qual corpo roda? O de `polar/worker/_enqueue.py:388`. A API conta 1 candidata, e o medidor 2 (o método `JobQueueManager.enqueue_job` entra na conta do nome, mas não numa chamada de nome simples).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"enqueue_job (polar/worker/_enqueue.py:388)"}`, certeza `alta`. `from polar.worker import enqueue_job` (polar/subscription/service.py:149), reexportado de polar/worker/_enqueue.py:388 (polar/worker/__init__.py:20-26). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 13. PL-145 · E7 · `polar/receipt/tasks.py:57` · fonte obrigatório (E7)

```text
    49          # completes against an older snapshot.
    50          log.info(
    51              "receipt render: lock contention, re-enqueueing",
    52              order_id=str(order_id),
    53          )
    54          enqueue_job("receipt.render", order_id, delay=RENDER_RETRY_DELAY_MS)
    55  
    56  
>   57  @actor(
    58      actor_name="receipt.render",
    59      priority=TaskPriority.LOW,
```

- **A ocorrência** `polar/receipt/tasks.py@1721-1726` (linhas 57, `call_observed`): `actor`. `@actor(…)`, decorador da função `receipt_render`: a chamada é a fábrica `actor`, que roda quando o módulo carrega e devolve o decorador (DEC-40). [verificado]
- **O dono** no grafo do recorte: `receipt_render` (function) [verificado].
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) → actor (polar/worker/__init__.py:76) [function] [verificado, no grafo].
- **O mypy:** actor (polar/worker/__init__.py:76) (`polar.worker.actor`). 
- **O inteiro:** cheia `import` → actor (polar/worker/__init__.py:76) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import actor` (`polar/receipt/tasks.py:16`, no import entre parênteses aberto em `:11`); `def actor[**P, R](` no nível do módulo em `polar/worker/__init__.py:76`, a função do próprio Polar que embrulha o `dramatiq.actor` (importado como `_actor`, `:9`). Os outros `def actor` do `server/` são métodos do SDK em `packages/sdk/` [verificado].
- **A pergunta que decide:** o nome é a função do projeto, e a chamada está num decorador? Sim e sim: a verdade leva `relacao: decora` (DEC-40); sem ela, a conta do portão daria `link_falso` (`portao.js:49`).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"actor (polar/worker/__init__.py:76)","relacao":"decora"}`, certeza `alta`. `from polar.worker import actor` (polar/receipt/tasks.py:16); a fábrica de decorador do Polar em polar/worker/__init__.py:76, chamada no decorador de receipt_render. A API dá `decorates`. O mypy concorda com o alvo. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 14. PL-146 · E7 · `polar/order/tasks.py:167` · fonte obrigatório (E7)

```text
   159      if payment_id is not None:
   160          payment = await PaymentRepository.from_session(session).get_by_id(payment_id)
   161          if payment is None:
   162              raise PaymentDoesNotExist(payment_id)
   163  
   164      await order_service.create_wallet_order(session, wallet_transaction, payment)
   165  
   166  
>  167  @actor(
   168      actor_name="order.create_subscription_order",
   169      priority=TaskPriority.LOW,
```

- **A ocorrência** `polar/order/tasks.py@5625-5630` (linhas 167, `call_observed`): `actor`. `@actor(…)`, decorador da função `create_subscription_order`: a chamada é a fábrica `actor`, que roda quando o módulo carrega e devolve o decorador (DEC-40). [verificado]
- **O dono** no grafo do recorte: `create_subscription_order` (function) [verificado].
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) → actor (polar/worker/__init__.py:76) [function] [verificado, no grafo].
- **O mypy:** actor (polar/worker/__init__.py:76) (`polar.worker.actor`). 
- **O inteiro:** cheia `import` → actor (polar/worker/__init__.py:76) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import actor` (`polar/order/tasks.py:29`, no import entre parênteses aberto em `:24`); `def actor[**P, R](` no nível do módulo em `polar/worker/__init__.py:76`, a função do próprio Polar que embrulha o `dramatiq.actor` (importado como `_actor`, `:9`). Os outros `def actor` do `server/` são métodos do SDK em `packages/sdk/` [verificado].
- **A pergunta que decide:** o nome é a função do projeto, e a chamada está num decorador? Sim e sim: a verdade leva `relacao: decora` (DEC-40); sem ela, a conta do portão daria `link_falso` (`portao.js:49`).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"actor (polar/worker/__init__.py:76)","relacao":"decora"}`, certeza `alta`. `from polar.worker import actor` (polar/order/tasks.py:29); a fábrica de decorador do Polar em polar/worker/__init__.py:76, chamada no decorador de create_subscription_order. A API dá `decorates`. O mypy concorda com o alvo. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 15. PL-147 · E7 · `polar/order/tasks.py:291` · fonte obrigatório (E7)

```text
   283          price_ids=price_ids,
   284          product=product,
   285          period_start=(
   286              datetime.fromisoformat(period_start) if period_start is not None else None
   287          ),
   288      )
   289  
   290  
>  291  @actor(
   292      actor_name="order.trigger_payment",
   293      priority=TaskPriority.LOW,
```

- **A ocorrência** `polar/order/tasks.py@10026-10031` (linhas 291, `call_observed`): `actor`. `@actor(…)`, decorador da função `trigger_payment`: a chamada é a fábrica `actor`, que roda quando o módulo carrega e devolve o decorador (DEC-40). [verificado]
- **O dono** no grafo do recorte: `trigger_payment` (function) [verificado].
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) → actor (polar/worker/__init__.py:76) [function] [verificado, no grafo].
- **O mypy:** actor (polar/worker/__init__.py:76) (`polar.worker.actor`). 
- **O inteiro:** cheia `import` → actor (polar/worker/__init__.py:76) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import actor` (`polar/order/tasks.py:29`, no import entre parênteses aberto em `:24`); `def actor[**P, R](` no nível do módulo em `polar/worker/__init__.py:76`, a função do próprio Polar que embrulha o `dramatiq.actor` (importado como `_actor`, `:9`). Os outros `def actor` do `server/` são métodos do SDK em `packages/sdk/` [verificado].
- **A pergunta que decide:** o nome é a função do projeto, e a chamada está num decorador? Sim e sim: a verdade leva `relacao: decora` (DEC-40); sem ela, a conta do portão daria `link_falso` (`portao.js:49`).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"actor (polar/worker/__init__.py:76)","relacao":"decora"}`, certeza `alta`. `from polar.worker import actor` (polar/order/tasks.py:29); a fábrica de decorador do Polar em polar/worker/__init__.py:76, chamada no decorador de trigger_payment. A API dá `decorates`. O mypy concorda com o alvo. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 16. PL-148 · E7 · `polar/subscription/endpoints.py:120` · fonte obrigatório (E7; das 47; Librarian e mypy discordam)

```text
   112      )
   113      return ListResource.from_paginated_results(
   114          [SubscriptionSchema.model_validate(result) for result in results],
   115          count,
   116          pagination,
   117      )
   118  
   119  
>  120  @router.get(
|  121      "/export",
|  122      summary="Export Subscriptions",
|  123      response_class=CSVStreamingResponse,
|  124      tags=[APITag.private],
|  125  )
   126  async def export(
   127      auth_subject: auth.SubscriptionsRead,
```

- **A ocorrência** `polar/subscription/endpoints.py@3997-4134` (linhas 120–125, `method_call_observed`): `router.get( "/export", summary="Export Subscriptions", response_class=CSVStreamingResponse, tags=[APITag.private], )`. `@router.get(…)`, decorador do endpoint `export`: o método chamado é o `get` do `router`. [verificado]
- **O dono** no grafo do recorte: `export` (function) [verificado].
- **O receptor:** `router = APIRouter(prefix="/subscriptions", …)` (`polar/subscription/endpoints.py:64`), com `from polar.routing import APIRouter` (`:26`) [verificado].
- **A classe e as bases:** `APIRouter = get_api_router_class(APIRoute)` (`polar/routing.py:23`), que devolve `class _CustomAPIRouter(_APIRouter)` (`polar/kit/routing.py:185`), subclasse do `fastapi.APIRouter` (`polar/kit/routing.py:7`) que só redefine o `__init__` (`:186-190`). Nenhum `get` no projeto nessa classe: roda o `fastapi.routing.APIRouter.get` [verificado]. **As candidatas:** a API dá `candidates` 5, as 5 da lista (o número que o portão lê, `tools/precisao/lib.js:164`, e o que vai para a fixture). O medidor dá 7: todas as declarações chamadas `get` no grafo do recorte (`crates/librarian-ingest/src/graph/v2.rs:202`, "how many declarations the written name matched"), com as 5 da lista e mais 2 funções de endpoint, `get (polar/subscription/endpoints.py:151)` e `get (polar/order/endpoints.py:159)` (as duas, `@router.get("/PL-148", …)` sobre `async def get(`), que uma chamada com receptor não alcança. Não falta candidata na lista, e nenhuma das 7 é o `get` do FastAPI: o grafo só tem declarações do projeto [verificado].
- **O Librarian (recorte):** tracejada `homonym` RECEIVER_TYPE_NOT_WRITTEN, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: fastapi.routing.APIRouter.get (`fastapi.routing.APIRouter.get`). O mypy dá `fastapi.routing.APIRouter.get`, de fora, e o Librarian, 5 candidatas `get` do projeto: discordam; o fonte dá razão ao mypy.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** a classe do `router` (ou alguma base do projeto) define `get`? Não: só o `__init__`; o `get` é do FastAPI. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois, e não é artefato.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: routing.APIRouter.get","relacao":"decora"}`, certeza `alta`. router = APIRouter(...) (polar/subscription/endpoints.py:64); APIRouter é o _CustomAPIRouter de polar/kit/routing.py:185, subclasse do fastapi.APIRouter que só redefine __init__. O get é do FastAPI; as 5 candidatas do Librarian são outros get do projeto. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 17. PL-149 · E7 · `polar/subscription/tasks.py:374` · fonte obrigatório (E7)

```text
   366          )
   367          return
   368  
   369      await subscription_service.send_trial_conversion_reminder_email(
   370          session, subscription
   371      )
   372  
   373  
>  374  @actor(
   375      actor_name="subscription.cancel_expired_trial_ended",
   376      priority=TaskPriority.LOW,
```

- **A ocorrência** `polar/subscription/tasks.py@13066-13071` (linhas 374, `call_observed`): `actor`. `@actor(…)`, decorador da função `cancel_expired_trial_ended`: a chamada é a fábrica `actor`, que roda quando o módulo carrega e devolve o decorador (DEC-40). [verificado]
- **O dono** no grafo do recorte: `cancel_expired_trial_ended` (function) [verificado].
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) → actor (polar/worker/__init__.py:76) [function] [verificado, no grafo].
- **O mypy:** actor (polar/worker/__init__.py:76) (`polar.worker.actor`). 
- **O inteiro:** cheia `import` → actor (polar/worker/__init__.py:76) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import actor` (`polar/subscription/tasks.py:21`, no import entre parênteses aberto em `:16`); `def actor[**P, R](` no nível do módulo em `polar/worker/__init__.py:76`, a função do próprio Polar que embrulha o `dramatiq.actor` (importado como `_actor`, `:9`). Os outros `def actor` do `server/` são métodos do SDK em `packages/sdk/` [verificado].
- **A pergunta que decide:** o nome é a função do projeto, e a chamada está num decorador? Sim e sim: a verdade leva `relacao: decora` (DEC-40); sem ela, a conta do portão daria `link_falso` (`portao.js:49`).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"actor (polar/worker/__init__.py:76)","relacao":"decora"}`, certeza `alta`. `from polar.worker import actor` (polar/subscription/tasks.py:21); a fábrica de decorador do Polar em polar/worker/__init__.py:76, chamada no decorador de cancel_expired_trial_ended. A API dá `decorates`. O mypy concorda com o alvo. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 18. PL-150 · E7 · `polar/order/tasks.py:480` · fonte obrigatório (E7)

```text
   472  )
   473  async def order_invoice(
   474      order_id: Annotated[uuid.UUID, LoggableField],
   475      force: Annotated[bool, LoggableField] = False,
   476  ) -> None:
   477      await _run_order_invoice(order_id, force=force)
   478  
   479  
>  480  @actor(
   481      actor_name="order.process_dunning",
   482      cron_trigger=CronTrigger.from_crontab("0 * * * *"),
```

- **A ocorrência** `polar/order/tasks.py@16512-16517` (linhas 480, `call_observed`): `actor`. `@actor(…)`, decorador da função `process_dunning`: a chamada é a fábrica `actor`, que roda quando o módulo carrega e devolve o decorador (DEC-40). [verificado]
- **O dono** no grafo do recorte: `process_dunning` (function) [verificado].
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` 1 na API (o que o portão lê) → actor (polar/worker/__init__.py:76) [function] [verificado, no grafo].
- **O mypy:** actor (polar/worker/__init__.py:76) (`polar.worker.actor`). 
- **O inteiro:** cheia `import` → actor (polar/worker/__init__.py:76) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.worker import actor` (`polar/order/tasks.py:29`, no import entre parênteses aberto em `:24`); `def actor[**P, R](` no nível do módulo em `polar/worker/__init__.py:76`, a função do próprio Polar que embrulha o `dramatiq.actor` (importado como `_actor`, `:9`). Os outros `def actor` do `server/` são métodos do SDK em `packages/sdk/` [verificado].
- **A pergunta que decide:** o nome é a função do projeto, e a chamada está num decorador? Sim e sim: a verdade leva `relacao: decora` (DEC-40); sem ela, a conta do portão daria `link_falso` (`portao.js:49`).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"actor (polar/worker/__init__.py:76)","relacao":"decora"}`, certeza `alta`. `from polar.worker import actor` (polar/order/tasks.py:29); a fábrica de decorador do Polar em polar/worker/__init__.py:76, chamada no decorador de process_dunning. A API dá `decorates`. O mypy concorda com o alvo. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 19. PL-031 · E2 · `tests/billing_interval/test_service_usage_windows.py:443`

```text
   435          assert charge.lines == tuple(
   436              MeterChargeLine(price_ids[price], Decimal(units), Decimal(share))
   437              for price, units, share in expected_lines
   438          )
   439  
   440      @pytest.mark.parametrize(
   441          ("new_price_values", "last_reset_at", "expected_new_units"),
   442          [
>  443              pytest.param((), PERIOD_START, Decimal(2), id="without-usage"),
   444              pytest.param(("carol",), PERIOD_START, Decimal(3), id="with-usage"),
   445              pytest.param((), SWITCH, Decimal(0), id="without-usage-after-a-reset"),
```

- **A ocorrência** `tests/billing_interval/test_service_usage_windows.py@15877-15884` (linhas 443, `call_observed`): `Decimal`. Decimal: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `TestGetMeterCharge.test_unique_counts_the_values_of_the_periods_earlier_windows` (method) [verificado].
- **Em volta** (leitura do texto): `def test_a_price_the_subscription_returns_to( self, function: AggregationFunction, expected_lines: list[tuple[str, int, ` (:398) ⊂ `class TestGetMeterCharge:` (:238).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: decimal.Decimal (`decimal.Decimal`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from decimal import Decimal` (`tests/billing_interval/test_service_usage_windows.py:3`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"decimal: Decimal"}`, certeza `alta`. `from decimal import Decimal` (tests/billing_interval/test_service_usage_windows.py:3); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 20. PL-032 · E2 · `polar/models/oauth2_client.py:66`

```text
    58          Uuid,
    59          ForeignKey("agents.id", ondelete="cascade"),
    60          nullable=True,
    61          unique=True,
    62          index=True,
    63          default=None,
    64      )
    65  
>   66      user_id: Mapped[UUID | None] = mapped_column(
    67          Uuid, ForeignKey("users.id"), nullable=True, index=True
    68      )
```

- **A ocorrência** `polar/models/oauth2_client.py@2454-2467` (linhas 66, `call_observed`): `mapped_column`. mapped_column: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `OAuth2Client.user_id` (field) [verificado].
- **Em volta** (leitura do texto): `class OAuth2Client(RateLimitGroupMixin, RecordModel, OAuth2ClientMixin):` (:27).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm._orm_constructors.mapped_column (`sqlalchemy.orm._orm_constructors.mapped_column`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from sqlalchemy.orm import mapped_column` (`polar/models/oauth2_client.py:6`), o único vínculo do nome no arquivo; o import é absoluto e vai à biblioteca (o pacote do projeto com esse nome, `polar/kit/extensions/sqlalchemy`, só se alcança pelo caminho inteiro ou por import relativo, como em `polar/kit/db/postgres.py:16`), e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.mapped_column"}`, certeza `alta`. `from sqlalchemy.orm import mapped_column` (polar/models/oauth2_client.py:6); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 21. PL-033 · E2 · `tests/order/test_service.py:5321`

```text
  5313          product: Product,
  5314      ) -> None:
  5315          # Given
  5316          subscription = await create_subscription(
  5317              save_fixture,
  5318              product=product,
  5319              customer=customer,
  5320              status=SubscriptionStatus.past_due,
> 5321              past_due_at=utc_now() - timedelta(days=past_due_days_ago),
  5322          )
  5323          order = await create_order(
```

- **A ocorrência** `tests/order/test_service.py@192435-192444` (linhas 5321, `call_observed`): `timedelta`. timedelta: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `TestHandlePaymentFailure.test_consecutive_retry_without_a_charge_follows_schedule` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_consecutive_retry_without_a_charge_follows_schedule( self, past_due_days_ago: int, failed_payments: int, ` (:5305) ⊂ `class TestHandlePaymentFailure:` (:4686).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: datetime.timedelta (`datetime.timedelta`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from datetime import timedelta` (`tests/order/test_service.py:3`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"datetime: timedelta"}`, certeza `alta`. `from datetime import timedelta` (tests/order/test_service.py:3); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 22. PL-035 · E2 · `polar/subscription/schemas.py:837`

```text
   829  class SubscriptionMeterChargePreview(Schema):
   830      """Preview of the metered usage billed at the end of the current meter cycle."""
   831  
   832      metered_amount: int = Field(description="Metered usage amount in cents.")
   833      subtotal_amount: int = Field(
   834          description="Subtotal amount in cents, before discount and tax."
   835      )
   836      discount_amount: int = Field(description="Discount amount in cents.")
>  837      net_amount: int = Field(description="Net amount in cents, before taxes.")
   838      tax_amount: int = Field(description="Tax amount in cents.")
   839      total_amount: int = Field(
```

- **A ocorrência** `polar/subscription/schemas.py@29822-29827` (linhas 837, `call_observed`): `Field`. Field: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `SubscriptionMeterChargePreview.net_amount` (field) [verificado].
- **Em volta** (leitura do texto): `class SubscriptionMeterChargePreview(Schema):` (:829).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: pydantic.fields.Field (`pydantic.fields.Field`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from pydantic import (… Field …)` (`polar/subscription/schemas.py:14`, no import entre parênteses aberto em `:7`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"pydantic: Field"}`, certeza `alta`. `from pydantic import Field` (polar/subscription/schemas.py:14); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 23. PL-036 · E2 · `tests/subscription/test_endpoints.py:780`

```text
   772          product: Product,
   773          customer: Customer,
   774          product_organization_second: Product,
   775      ) -> None:
   776          subscription = await create_active_subscription(
   777              save_fixture,
   778              product=product,
   779              customer=customer,
>  780              started_at=datetime(2023, 1, 1, tzinfo=UTC),
   781          )
   782          response = await client.patch(
```

- **A ocorrência** `tests/subscription/test_endpoints.py@26018-26026` (linhas 780, `call_observed`): `datetime`. datetime: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `TestSubscriptionProductUpdate.test_extraneous_tier` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_extraneous_tier( self, client: AsyncClient, subscription: Subscription, save_fixture: SaveFixture, user_o` (:766) ⊂ `class TestSubscriptionProductUpdate:` (:685).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: datetime.datetime (`datetime.datetime`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from datetime import datetime` (`tests/subscription/test_endpoints.py:2`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"datetime: datetime"}`, certeza `alta`. `from datetime import datetime` (tests/subscription/test_endpoints.py:2); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 24. PL-037 · E2 · `tests/billing_entry/test_service.py:2743`

```text
  2735              period_start=period_start,
  2736          ) as order_items:
  2737              assert [(item.product_price, item.amount) for item in order_items] == [
  2738                  (old_price, 2_50),
  2739                  (new_price, 3_50),
  2740                  (old_price, 7_00),
  2741              ]
  2742              await create_order(
> 2743                  save_fixture, customer=customer, order_items=list(order_items)
  2744              )
  2745  
```

- **A ocorrência** `tests/billing_entry/test_service.py@99049-99053` (linhas 2743, `call_observed`): `list`. Nome simples `list(…)`, num método de teste. [verificado]
- **O dono** no grafo do recorte: `TestCreateOrderItemsFromReducers.test_charges_a_peak_on_each_run_of_a_price_the_subscription_returns_to` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_charges_a_peak_on_each_run_of_a_price_the_subscription_returns_to( self, save_fixture: SaveFixture, sessi` (:2661) ⊂ `class TestCreateOrderItemsFromReducers:` (:1781).
- **O Librarian (recorte):** para fora (`scope`), `basis` `scope`, `candidates` 3 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.list (`builtins.list`). 
- **O inteiro:** para fora (`scope`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** Nenhum vínculo de `list` em `tests/billing_entry/test_service.py` (import, `def`, `class` ou atribuição) e nenhum parâmetro com esse nome no `def` em volta: é o builtin [verificado].
- **A pergunta que decide:** o nome é um builtin sem nada do projeto que o esconda? Sim (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: list"}`, certeza `alta`. Builtin do Python; nenhum vínculo de `list` em tests/billing_entry/test_service.py. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 25. PL-038 · E2 · `tests/invoice/test_generator.py:674`

```text
   666          )
   667  
   668          uncovered = [
   669              f"U+{code_point:04X}"
   670              for start, end, script in UNICODE_RANGE_TO_SCRIPT
   671              if script in cjk_scripts
   672              for code_point in range(start, end + 1)
   673              if not InvoiceGenerator.is_cjk(chr(code_point))
>  674              and not any(low <= code_point <= high for low, high in excluded_ranges)
   675          ]
   676  
```

- **A ocorrência** `tests/invoice/test_generator.py@24239-24242` (linhas 674, `call_observed`): `any`. Nome simples `any(…)`, num método de teste. [verificado]
- **O dono** no grafo do recorte: `TestFontLoading.test_cjk_code_point_ranges_cover_cjk_scripts` (method) [verificado].
- **Em volta** (leitura do texto): `def test_cjk_code_point_ranges_cover_cjk_scripts(self) -> None:` (:651) ⊂ `class TestFontLoading:` (:650).
- **O Librarian (recorte):** para fora (`scope`), `basis` `scope`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.any (`builtins.any`). 
- **O inteiro:** para fora (`scope`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** Nenhum vínculo de `any` em `tests/invoice/test_generator.py` (import, `def`, `class` ou atribuição) e nenhum parâmetro com esse nome no `def` em volta: é o builtin [verificado].
- **A pergunta que decide:** o nome é um builtin sem nada do projeto que o esconda? Sim (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: any"}`, certeza `alta`. Builtin do Python; nenhum vínculo de `any` em tests/invoice/test_generator.py. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 26. PL-039 · E2 · `polar/models/payout_account.py:45`

```text
    37          String(100), nullable=True, default=None, index=True
    38      )
    39      open_collective_slug: Mapped[str | None] = mapped_column(
    40          String(255), nullable=True, default=None, deferred=True
    41      )
    42  
    43      email: Mapped[str | None] = mapped_column(String(254), nullable=True, default=None)
    44  
>   45      country: Mapped[str] = mapped_column(String(2), nullable=False)
    46      currency: Mapped[str] = mapped_column(String(3))
    47  
```

- **A ocorrência** `polar/models/payout_account.py@1670-1683` (linhas 45, `call_observed`): `mapped_column`. mapped_column: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `PayoutAccount.country` (field) [verificado].
- **Em volta** (leitura do texto): `class PayoutAccount(RecordModel):` (:27).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm._orm_constructors.mapped_column (`sqlalchemy.orm._orm_constructors.mapped_column`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from sqlalchemy.orm import mapped_column` (`polar/models/payout_account.py:6`), o único vínculo do nome no arquivo; o import é absoluto e vai à biblioteca (o pacote do projeto com esse nome, `polar/kit/extensions/sqlalchemy`, só se alcança pelo caminho inteiro ou por import relativo, como em `polar/kit/db/postgres.py:16`), e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.mapped_column"}`, certeza `alta`. `from sqlalchemy.orm import mapped_column` (polar/models/payout_account.py:6); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 27. PL-040 · E2 · `polar/models/customer_seat.py:79`

```text
    71              "customer_seats_order_id_lower_email_active_key",
    72              "order_id",
    73              func.lower(Column("email")),
    74              unique=True,
    75              postgresql_where=text("status != 'revoked'"),
    76          ),
    77      )
    78  
>   79      subscription_id: Mapped[UUID | None] = mapped_column(
    80          Uuid,
    81          ForeignKey("subscriptions.id", ondelete="cascade"),
```

- **A ocorrência** `polar/models/customer_seat.py@2508-2521` (linhas 79, `call_observed`): `mapped_column`. mapped_column: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `CustomerSeat.subscription_id` (field) [verificado].
- **Em volta** (leitura do texto): `class CustomerSeat(RecordModel):` (:36).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm._orm_constructors.mapped_column (`sqlalchemy.orm._orm_constructors.mapped_column`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from sqlalchemy.orm import mapped_column` (`polar/models/customer_seat.py:19`), o único vínculo do nome no arquivo; o import é absoluto e vai à biblioteca (o pacote do projeto com esse nome, `polar/kit/extensions/sqlalchemy`, só se alcança pelo caminho inteiro ou por import relativo, como em `polar/kit/db/postgres.py:16`), e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.mapped_column"}`, certeza `alta`. `from sqlalchemy.orm import mapped_column` (polar/models/customer_seat.py:19); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 28. PL-041 · E2 · `tests/subscription/test_service_billing_intervals.py:445`

```text
   437          product_recurring_metered: Product,
   438          customer: Customer,
   439      ) -> None:
   440          revoked_at = START + timedelta(days=1)
   441          with time_machine.travel(START, tick=False):
   442              subscription = await create_recorded_subscription(
   443                  session, save_fixture, product_recurring_metered, customer
   444              )
>  445          with time_machine.travel(revoked_at, tick=False):
   446              async with SubscriptionUpdateContext(
   447                  session, subscription, subscription_service
```

- **A ocorrência** `tests/subscription/test_service_billing_intervals.py@15548-15591` (linhas 445, `method_call_observed`): `time_machine.travel(revoked_at, tick=False)`. time_machine.travel(revoked_at, tick=False): a chamada é o nome importado de uma biblioteca. O receptor é o módulo `time_machine`; o método chamado é `travel`. [verificado]
- **O dono** no grafo do recorte: `TestReinstate.test_opens_new_interval_after_gap` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_opens_new_interval_after_gap( self, session: AsyncSession, save_fixture: SaveFixture, product_recurring_m` (:433) ⊂ `class TestReinstate:` (:432).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: time_machine.travel (`time_machine.travel`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `import time_machine` (`tests/subscription/test_service_billing_intervals.py:6`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"time_machine: travel"}`, certeza `alta`. `import time_machine` (tests/subscription/test_service_billing_intervals.py:6); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 29. PL-043 · E2 · `tests/subscription/test_endpoints.py:559`

```text
   551                  "external_product_id": "free",
   552                  "external_customer_id": customer_external_id.external_id,
   553              },
   554          )
   555  
   556          assert response.status_code == 201
   557          json = response.json()
   558          assert json["product_id"] == str(current.id)
>  559          assert json["customer_id"] == str(customer_external_id.id)
   560          assert json["status"] == SubscriptionStatus.active
   561  
```

- **A ocorrência** `tests/subscription/test_endpoints.py@18536-18539` (linhas 559, `call_observed`): `str`. Nome simples `str(…)`, num método de teste. [verificado]
- **O dono** no grafo do recorte: `TestCreateSubscription.test_valid_with_external_ids` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_valid_with_external_ids( self, save_fixture: SaveFixture, client: AsyncClient, organization: Organization` (:525) ⊂ `class TestCreateSubscription:` (:401).
- **O Librarian (recorte):** para fora (`scope`), `basis` `scope`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.str (`builtins.str`). 
- **O inteiro:** para fora (`scope`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** Nenhum vínculo de `str` em `tests/subscription/test_endpoints.py` (import, `def`, `class` ou atribuição) e nenhum parâmetro com esse nome no `def` em volta: é o builtin [verificado].
- **A pergunta que decide:** o nome é um builtin sem nada do projeto que o esconda? Sim (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: str"}`, certeza `alta`. Builtin do Python; nenhum vínculo de `str` em tests/subscription/test_endpoints.py. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 30. PL-045 · E2 · `polar/billing_entry/service.py:438`

```text
   430                      if price_id not in charged_price_ids
   431                  ),
   432                  *charge.lines,
   433              ),
   434          )
   435          amount = await self.get_reducer_charge_amount(session, charge)
   436          items: dict[uuid.UUID, OrderItem] = {}
   437          for price_id, units in legacy_units.items():
>  438              charge = dataclasses.replace(
|  439                  charge,
|  440                  units=charge.units + units,
|  441                  lines=tuple(
|  442                      dataclasses.replace(line, units=line.units + units)
|  443                      if line.product_price_id == price_id
|  444                      else line
|  445                      for line in charge.lines
|  446                  ),
|  447              )
   448              amount_with_legacy = await self.get_reducer_charge_amount(session, charge)
   449              price = cast(
```

- **A ocorrência** `polar/billing_entry/service.py@18002-18365` (linhas 438–447, `method_call_observed`): `dataclasses.replace( charge, units=charge.units + units, lines=tuple( dataclasses.replace(line, units=line.units + units) if line.product_price_id == price_id else line for line in charge.lines ), )`. dataclasses.replace( charge, units=charge.units + units, lines=tuple( dataclasses.replace(line, units=line.units + units) if line.product_price_id == price_id else line for line in charge.lines ), ): a chamada é o nome importado de uma biblioteca. A ocorrência é o `dataclasses.replace(charge, …)` de fora (linhas 438-446); o de dentro, na linha 443, é outra ocorrência. [verificado]
- **O dono** no grafo do recorte: `BillingEntryService._get_legacy_order_items` (method) [verificado].
- **Em volta** (leitura do texto): `async def _get_legacy_order_items( self, session: AsyncSession, charge: MeterCharge, legacy_units: dict[uuid.UUID, Decim` (:414) ⊂ `class BillingEntryService:` (:92).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: dataclasses.replace (`dataclasses.replace`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `import dataclasses` (`polar/billing_entry/service.py:2`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"dataclasses: replace"}`, certeza `alta`. `import dataclasses` (polar/billing_entry/service.py:2); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 31. PL-046 · E2 · `tests/order/test_service.py:6794`

```text
  6786                      "interval_count": subscription.recurring_interval_count + 2,
  6787                  },
  6788              }
  6789          }
  6790          handle_payment_failure_mock = mocker.patch.object(
  6791              order_service, "handle_payment_failure", new=AsyncMock()
  6792          )
  6793  
> 6794          with pytest.raises(PaymentFailed):
  6795              await order_service.trigger_payment(session, order, payment_method)
  6796  
```

- **A ocorrência** `tests/order/test_service.py@245338-245366` (linhas 6794, `method_call_observed`): `pytest.raises(PaymentFailed)`. pytest.raises(PaymentFailed): a chamada é o nome importado de uma biblioteca. O receptor é o módulo `pytest`. [verificado]
- **O dono** no grafo do recorte: `TestTriggerPayment.test_shared_payment_token_granted_for_another_interval` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_shared_payment_token_granted_for_another_interval( self, stripe_service_mock: MagicMock, mocker: MockerFi` (:6753) ⊂ `class TestTriggerPayment:` (:6219).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: _pytest.raises.raises (`_pytest.raises.raises`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `import pytest` (`tests/order/test_service.py:8`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"pytest: raises"}`, certeza `alta`. `import pytest` (tests/order/test_service.py:8); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 32. PL-047 · E2 · `polar/subscription/service.py:4046`

```text
  4038              self._promote_units_for_unit_transition(
  4039                  subscription, currency_prices, proration_behavior, product.id
  4040              )
  4041              event = build_system_event(
  4042                  SystemEvent.subscription_product_updated,
  4043                  customer=subscription.customer,
  4044                  organization=subscription.organization,
  4045                  metadata={
> 4046                      "subscription_id": str(subscription.id),
  4047                      "old_product_id": str(subscription.product.id),
  4048                      "new_product_id": str(product.id),
```

- **A ocorrência** `polar/subscription/service.py@164509-164512` (linhas 4046, `call_observed`): `str`. Nome simples `str(…)`, em `SubscriptionService._compute_change_preview` (`:3983`). [verificado]
- **O dono** no grafo do recorte: `SubscriptionService._compute_change_preview` (method) [verificado].
- **Em volta** (leitura do texto): `async def _compute_change_preview( self, session: AsyncSession, subscription: Subscription, *, product_id: uuid.UUID \| N` (:3983) ⊂ `class SubscriptionService:` (:636).
- **O Librarian (recorte):** para fora (`scope`), `basis` `scope`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.str (`builtins.str`). 
- **O inteiro:** para fora (`scope`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** Nenhum vínculo de `str` em `polar/subscription/service.py` (import, `def`, `class` ou atribuição) e nenhum parâmetro com esse nome no `def` em volta: é o builtin [verificado].
- **A pergunta que decide:** o nome é um builtin sem nada do projeto que o esconda? Sim (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: str"}`, certeza `alta`. Builtin do Python; nenhum vínculo de `str` em polar/subscription/service.py. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 33. PL-048 · E2 · `tests/subscription/test_service.py:12913`

```text
 12905          # Given: Subscription with no pending update
 12906          subscription = await create_active_subscription(
 12907              save_fixture,
 12908              product=product,
 12909              customer=customer,
 12910          )
 12911  
 12912          # When/Then: Should raise validation error
>12913          with pytest.raises(PolarRequestValidationError) as exc_info:
 12914              async with SubscriptionUpdateContext(
 12915                  session, subscription, subscription_service
```

- **A ocorrência** `tests/subscription/test_service.py@479875-479917` (linhas 12913, `method_call_observed`): `pytest.raises(PolarRequestValidationError)`. pytest.raises(PolarRequestValidationError): a chamada é o nome importado de uma biblioteca. O receptor é o módulo `pytest`. [verificado]
- **O dono** no grafo do recorte: `TestClearPendingUpdate.test_clear_pending_update_no_pending` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_clear_pending_update_no_pending( self, session: AsyncSession, save_fixture: SaveFixture, product: Product` (:12898) ⊂ `class TestClearPendingUpdate:` (:12860).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: _pytest.raises.raises (`_pytest.raises.raises`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `import pytest` (`tests/subscription/test_service.py:8`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"pytest: raises"}`, certeza `alta`. `import pytest` (tests/subscription/test_service.py:8); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 34. PL-049 · E2 · `polar/models/event.py:57`

```text
    49  
    50  class EventSource(StrEnum):
    51      system = "system"
    52      user = "user"
    53  
    54  
    55  class CustomerComparator(Relationship.Comparator[Customer]):
    56      def __eq__(self, other: object) -> ColumnElement[bool]:  # type: ignore[override]
>   57          if isinstance(other, Customer):
    58              clause = Event.customer_id == other.id
    59              if other.external_id is not None:
```

- **A ocorrência** `polar/models/event.py@1240-1250` (linhas 57, `call_observed`): `isinstance`. Nome simples `isinstance(…)`, em `CustomerComparator.__eq__` (`:56`). [verificado]
- **O dono** no grafo do recorte: `CustomerComparator.__eq__` (method) [verificado].
- **Em volta** (leitura do texto): `def __eq__(self, other: object) -> ColumnElement[bool]:  # type: ignore[override]` (:56) ⊂ `class CustomerComparator(Relationship.Comparator[Customer]):` (:55).
- **O Librarian (recorte):** para fora (`scope`), `basis` `scope`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.isinstance (`builtins.isinstance`). 
- **O inteiro:** para fora (`scope`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** Nenhum vínculo de `isinstance` em `polar/models/event.py` (import, `def`, `class` ou atribuição) e nenhum parâmetro com esse nome no `def` em volta: é o builtin [verificado].
- **A pergunta que decide:** o nome é um builtin sem nada do projeto que o esconda? Sim (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: isinstance"}`, certeza `alta`. Builtin do Python; nenhum vínculo de `isinstance` em polar/models/event.py. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 35. PL-050 · E2 · `polar/models/catalog.py:78`

```text
    70          return relationship("Organization", lazy="raise")
    71  
    72      @declared_attr
    73      def parent(cls) -> Mapped["Catalog | None"]:
    74          return relationship("Catalog", remote_side="Catalog.id", lazy="raise")
    75  
    76      @declared_attr
    77      def product_members(cls) -> Mapped[list["CatalogProduct"]]:
>   78          return relationship(
    79              "CatalogProduct",
    80              lazy="raise",
```

- **A ocorrência** `polar/models/catalog.py@2432-2444` (linhas 78, `call_observed`): `relationship`. relationship: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `Catalog.product_members` (method) [verificado].
- **Em volta** (leitura do texto): `def product_members(cls) -> Mapped[list["CatalogProduct"]]:` (:77) ⊂ `class Catalog(RecordModel):` (:31).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm._orm_constructors.relationship (`sqlalchemy.orm._orm_constructors.relationship`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from sqlalchemy.orm import relationship` (`polar/models/catalog.py:16`), o único vínculo do nome no arquivo; o import é absoluto e vai à biblioteca (o pacote do projeto com esse nome, `polar/kit/extensions/sqlalchemy`, só se alcança pelo caminho inteiro ou por import relativo, como em `polar/kit/db/postgres.py:16`), e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.relationship"}`, certeza `alta`. `from sqlalchemy.orm import relationship` (polar/models/catalog.py:16); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 36. PL-051 · E2 · `tests/subscription/test_service.py:6703`

```text
  6695              webhook_service_send_mock,
  6696              WebhookEventType.subscription_updated,
  6697              organization,
  6698              updated,
  6699          )
  6700  
  6701      @pytest.mark.parametrize(
  6702          "trial_extension",
> 6703          [timedelta(0), timedelta(days=30)],
  6704          ids=["unchanged_trial_end", "extended_trial"],
  6705      )
```

- **A ocorrência** `tests/subscription/test_service.py@249271-249280` (linhas 6703, `call_observed`): `timedelta`. timedelta: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `TestUpdate.test_next_period_interval_change_with_trial_end_bills_one_full_period` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_product_and_discount_update_with_discount_for_new_product( self, session: AsyncSession, save_fixture: Sav` (:6645) ⊂ `class TestUpdate:` (:6019).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: datetime.timedelta (`datetime.timedelta`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from datetime import UTC, datetime, timedelta` (`tests/subscription/test_service.py:4`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"datetime: timedelta"}`, certeza `alta`. `from datetime import UTC, datetime, timedelta` (tests/subscription/test_service.py:4); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 37. PL-052 · E2 · `tests/subscription/test_service.py:7354`

```text
  7346          )
  7347  
  7348          product = await create_product(
  7349              save_fixture,
  7350              organization=organization,
  7351              recurring_interval=SubscriptionRecurringInterval.month,
  7352              prices=[
  7353                  (meter_a, Decimal(100), None, "usd"),
> 7354                  (meter_b, Decimal(50), None, "usd"),
  7355                  (meter_c, Decimal(25), None, "usd"),
  7356              ],
```

- **A ocorrência** `tests/subscription/test_service.py@274395-274402` (linhas 7354, `call_observed`): `Decimal`. Decimal: a chamada é o nome importado de uma biblioteca. [verificado]
- **O dono** no grafo do recorte: `TestUpdateProduct.test_meters_remove_multiple` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_meters_remove_multiple( self, session: AsyncSession, save_fixture: SaveFixture, customer: Customer, organ` (:7302) ⊂ `class TestUpdateProduct:` (:6823).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: decimal.Decimal (`decimal.Decimal`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from decimal import Decimal` (`tests/subscription/test_service.py:5`), o único vínculo do nome no arquivo; o `server/` não tem módulo com o nome da biblioteca, e nenhum parâmetro do `def` em volta tem esse nome [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do import de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"decimal: Decimal"}`, certeza `alta`. `from decimal import Decimal` (tests/subscription/test_service.py:5); nada do projeto com esse nome no arquivo. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 38. PL-053 · E2 · `tests/subscription/test_service.py:2370`

```text
  2362          )
  2363          assert event.customer_id == customer.id
  2364          assert event.organization_id == customer.organization_id
  2365  
  2366          billing_entry_repository = BillingEntryRepository.from_session(session)
  2367          billing_entries = await billing_entry_repository.get_pending_by_subscription(
  2368              subscription.id
  2369          )
> 2370          assert len(billing_entries) == 0
  2371  
  2372          enqueue_job_mock.assert_any_call(
```

- **A ocorrência** `tests/subscription/test_service.py@88628-88631` (linhas 2370, `call_observed`): `len`. Nome simples `len(…)`, num método de teste. [verificado]
- **O dono** no grafo do recorte: `TestCycle.test_cancel_at_period_end` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_cancel_at_period_end( self, session: AsyncSession, enqueue_job_mock: MagicMock, enqueue_email_mock: Magic` (:2308) ⊂ `class TestCycle:` (:1860).
- **O Librarian (recorte):** para fora (`scope`), `basis` `scope`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.len (`builtins.len`). 
- **O inteiro:** para fora (`scope`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** Nenhum vínculo de `len` em `tests/subscription/test_service.py` (import, `def`, `class` ou atribuição) e nenhum parâmetro com esse nome no `def` em volta: é o builtin [verificado].
- **A pergunta que decide:** o nome é um builtin sem nada do projeto que o esconda? Sim (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: len"}`, certeza `alta`. Builtin do Python; nenhum vínculo de `len` em tests/subscription/test_service.py. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 39. PL-054 · E2 · `polar/billing_interval/service.py:390`

```text
   382              usage, bucket_ids = await reducer_service.seal_usage(
   383                  session,
   384                  subscription.customer,
   385                  meter_ids,
   386                  windows=split_windows(windows, at=period_starts),
   387                  cutoff=cutoff,
   388              )
   389          if usage.keys() != set(meter_ids):
>  390              raise ReducerUsageUnavailable(subscription, set(meter_ids) - usage.keys())
   391          charges = await self._get_meter_charges(
   392              session,
```

- **A ocorrência** `polar/billing_interval/service.py@15190-15193` (linhas 390, `call_observed`): `set`. Nome simples `set(…)`, em `BillingIntervalService.seal_usage` (`:357`). [verificado]
- **O dono** no grafo do recorte: `BillingIntervalService.seal_usage` (method) [verificado].
- **Em volta** (leitura do texto): `async def seal_usage( self, session: AsyncSession, subscription: Subscription, meter_ids: Iterable[UUID], *, period_star` (:357) ⊂ `class BillingIntervalService:` (:83).
- **O Librarian (recorte):** para fora (`scope`), `basis` `scope`, `candidates` 1 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.set (`builtins.set`). 
- **O inteiro:** para fora (`scope`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** Nenhum vínculo de `set` em `polar/billing_interval/service.py` (import, `def`, `class` ou atribuição) e nenhum parâmetro com esse nome no `def` em volta: é o builtin [verificado].
- **A pergunta que decide:** o nome é um builtin sem nada do projeto que o esconda? Sim (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: set"}`, certeza `alta`. Builtin do Python; nenhum vínculo de `set` em polar/billing_interval/service.py. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 40. PL-055 · E2 · `polar/worker/_health.py:42`

```text
    34  from polar.logging import configure as configure_logging
    35  from polar.postgres import AsyncEngine, create_async_engine
    36  from polar.redis import REDIS_CONNECTION_OPTIONS, Redis
    37  from polar.webhook.repository import WebhookEventRepository
    38  
    39  log: Logger = structlog.get_logger()
    40  
    41  HTTP_HOST = os.getenv("dramatiq_prom_host", "0.0.0.0")
>   42  HTTP_PORT = int(os.getenv("dramatiq_prom_port", "9191"))
    43  
    44  SCHEDULER_HEARTBEAT_PATH = (
```

- **A ocorrência** `polar/worker/_health.py@1431-1434` (linhas 42, `call_observed`): `int`. Nome simples `int(…)`, no nível do módulo. [verificado]
- **O dono** no grafo do recorte: `HTTP_PORT` (variable) [verificado].
- **O Librarian (recorte):** para fora (`scope`), `basis` `scope`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.int (`builtins.int`). 
- **O inteiro:** para fora (`scope`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** Nenhum vínculo de `int` em `polar/worker/_health.py` (import, `def`, `class` ou atribuição) e nenhum parâmetro com esse nome no `def` em volta: é o builtin [verificado].
- **A pergunta que decide:** o nome é um builtin sem nada do projeto que o esconda? Sim (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: int"}`, certeza `alta`. Builtin do Python; nenhum vínculo de `int` em polar/worker/_health.py. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.
