# Passo 5f, lote 5: E5 e E9 (35 chamadas)

**Sessão de validação do passo 5f, Parada 5** (15/12/2026; spec-05f, itens 1 a 3; RD-226, RD-231). O último lote. O fonte é o clone do Polar inteiro em `C:\Users\beatl\librarian-gabaritos\polar\server\` (`d15f7e7`, limpo). As respostas são as mesmas dos lotes anteriores: o recorte (run `20261210-054244`), o inteiro (run `20261210-060311`, o local do alvo pelo id), o mypy 2.4.1 (o registro do 5e) e a API (`api-201-v2.json`). Gerado por `dados/monta-lote.js` a partir de `dados/extrai.js` e `dados/notas-lote-5.json`.

**E5** (25): as lacunas. **E9** (10): as cadeias (`a(…).b(…)`), em que a chamada é a do último método. Numa lacuna fora do limite, a conta dá `sem_candidato` com qualquer verdade (`tools/precisao/portao.js:74`): a verdade aqui serve à fixture e aos artefatos.

**A linha do alvo** é a que o portão mostra (`show`, `tools/precisao/portao.js:28`): a do `start_line` da declaração.

**Fonte obrigatório** (RD-231): 35 de 35, marcadas com **F** e listadas primeiro (o porquê na coluna "obrig."). As outras 0 podem ser conferidas sobre a tabela. **N** marca as que tocam um arquivo que o leitor de Python não entende (RD-227).

As duas últimas colunas são suas: **verdade** (`ok`, ou a correção: o alvo como `Rótulo (caminho:linha)`, `externo: …` ou `ambígua: …`) e **como conferiu** (`fonte` ou `tabela`). A coluna "proposta" é do agente: **PROPOSTA**, não verdade (DEC-22).

| # | id | obrig. | ARQUIVO:linha | texto | Librarian (recorte) | mypy | inteiro | proposta | verdade | como conferiu |
|---:|---|---|---|---|---|---|---|---|---|---|
| 1 | PL-096 | **F** (Librarian e mypy discordam) | `tests/subscription/test_service.py:2861` | `enqueue_job_mock.assert_any_call( ` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: unittest.mock.NonCallableMock.assert_any_call | igual | PROPOSTA: externo: unittest.mock: NonCallableMock.assert_any_call (alta) | ok | fonte |
| 2 | PL-097 | **F** (Librarian e mypy discordam) | `polar/kit/jwk.py:28` | `raw.startswith("{")` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: builtins.str.startswith | igual | PROPOSTA: externo: builtins: str.startswith (alta) | ok | fonte |
| 3 | PL-098 | **F** (Librarian e mypy discordam) | `polar/subscription/repository.py:1188` | `result.scalars().unique().all()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.engine.result.ScalarResult.all | igual | PROPOSTA: externo: sqlalchemy: ScalarResult.all (alta) | ok | fonte |
| 4 | PL-099 | **F** (Librarian e mypy discordam) | `tests/subscription/test_service.py:5679` | `enqueue_job_mock.assert_has_calls( ` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: unittest.mock.NonCallableMock.assert_has_calls | igual | PROPOSTA: externo: unittest.mock: NonCallableMock.assert_has_calls (alta) | ok | fonte |
| 5 | PL-100 | **F** (mypy sem alvo) | `tests/order/test_service.py:4398` | `save_fixture` | lacuna `NO_CANDIDATE_IN_PROJECT` | sem alvo (variavel) | igual | PROPOSTA: alvo: save_fixture_factory._save_fixture (tests/fixtures/database.py:198) (alta) | ok | fonte |
| 6 | PL-101 | **F** (Librarian e mypy discordam) | `tests/subscription/test_endpoints.py:2733` | `response.json()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: httpx2._models.Response.json | igual | PROPOSTA: externo: httpx2: Response.json (alta) | ok | fonte |
| 7 | PL-102 | **F** (Librarian e mypy discordam) | `tests/subscription/test_endpoints.py:658` | `response.json()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: httpx2._models.Response.json | igual | PROPOSTA: externo: httpx2: Response.json (alta) | ok | fonte |
| 8 | PL-103 | **F** (mypy sem alvo) | `polar/subscription/repository.py:830` | `self.get_base_statement() ` | lacuna `NO_CANDIDATE_IN_PROJECT` | sem alvo (variavel) | igual | PROPOSTA: externo: sqlalchemy: Select.options (alta) | externo: sqlalchemy: sql.base.Executable.options | fonte |
| 9 | PL-104 | **F** (Librarian e mypy discordam) | `tests/billing_entry/test_repository_benchmark.py:466` | `result.scalars().all()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.engine.result.ScalarResult.all | igual | PROPOSTA: externo: sqlalchemy: ScalarResult.all (alta) | ok | fonte |
| 10 | PL-105 | **F** (mypy sem alvo) | `tests/subscription/test_endpoints_change_preview.py:188` | `select(func.count()).select_from(BillingEntry)` | lacuna `NO_CANDIDATE_IN_PROJECT` | sem alvo (variavel) | igual | PROPOSTA: externo: sqlalchemy: Select.select_from (alta) | ok | fonte |
| 11 | PL-106 | **F** (mypy sem alvo) | `polar/kit/services.py:42` | `sql.update(self.model) ` | lacuna `NO_CANDIDATE_IN_PROJECT` | sem alvo (variavel) | igual | PROPOSTA: externo: sqlalchemy: Update.where (alta) | externo: sqlalchemy: sql.dml.DMLWhereBase.where | fonte |
| 12 | PL-107 | **F** (mypy sem alvo) | `tests/subscription/test_tasks.py:697` | `save_fixture` | lacuna `NO_CANDIDATE_IN_PROJECT` | sem alvo (variavel) | igual | PROPOSTA: alvo: save_fixture_factory._save_fixture (tests/fixtures/database.py:198) (alta) | ok | fonte |
| 13 | PL-108 | **F** (mypy sem alvo) | `polar/kit/repository/base.py:353` | `self.get_base_statement(include_deleted=include_deleted) ` | lacuna `NO_CANDIDATE_IN_PROJECT` | sem alvo (variavel) | igual | PROPOSTA: externo: sqlalchemy: Select.options (alta) | externo: sqlalchemy: sql.base.Executable.options | fonte |
| 14 | PL-109 | **F** (das 47; Librarian e mypy discordam) | `polar/worker/_health.py:225` | `server.run()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: uvicorn.server.Server.run | **difere** (G4): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: uvicorn: Server.run (alta) | ok | fonte |
| 15 | PL-110 | **F** (das 47; mypy sem alvo) | `tests/subscription/test_service.py:13070` | `mocker.patch( ` | lacuna `NO_CANDIDATE_IN_PROJECT` | sem alvo (variavel) | **difere** (G2b): tracejada `homonym` SAME_NAME_CANDIDATES → FileService.patch (polar/file/service.py:91) | PROPOSTA: externo: pytest_mock: MockerFixture._Patcher.__call__ (alta) | ok | fonte |
| 16 | PL-111 | **F** (das 47; Librarian e mypy discordam) | `polar/billing_interval/service.py:195` | `ReducerBucketRepository.from_session( ` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:polar.reducer.bucket_repository.ReducerBucketRepository.get_window_totals | **difere** (G2a): tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → ReducerBucketRepository.get_window_totals (polar/reducer/bucket_repository.py:477) | PROPOSTA: alvo: ReducerBucketRepository.get_window_totals (polar/reducer/bucket_repository.py:477) (alta) | ok | fonte |
| 17 | PL-112 | **F** (das 47; Librarian e mypy discordam) | `polar/worker/_httpx.py:19` | `_httpx.aclose()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: httpx2._client.AsyncClient.aclose | **difere** (G2b): tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SlackClient.aclose (polar/integrations/slack/client.py:221) | PROPOSTA: externo: httpx2: AsyncClient.aclose (alta) | ok | fonte |
| 18 | PL-113 | **F** (Librarian e mypy discordam) | `polar/worker/_metrics.py:57` | `message.options.pop("prometheus_start_time", None)` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: builtins.dict.pop | igual | PROPOSTA: externo: builtins: dict.pop (alta) | ok | fonte |
| 19 | PL-114 | **F** (Librarian e mypy discordam) | `polar/billing_entry/repository.py:177` | `(await self.session.scalars(statement)).all()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.engine.result.ScalarResult.all | igual | PROPOSTA: externo: sqlalchemy: ScalarResult.all (alta) | ok | fonte |
| 20 | PL-115 | **F** (Librarian e mypy discordam) | `polar/kit/jwk.py:25` | `value.strip()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: builtins.str.strip | igual | PROPOSTA: externo: builtins: str.strip (alta) | ok | fonte |
| 21 | PL-116 | **F** (Librarian e mypy discordam) | `tests/order/test_service.py:2930` | `send_webhook_mock.assert_any_await( ` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: unittest.mock.AsyncMockMixin.assert_any_await | igual | PROPOSTA: externo: unittest.mock: AsyncMockMixin.assert_any_await (alta) | ok | fonte |
| 22 | PL-117 | **F** (mypy sem alvo) | `polar/models/billing_entry.py:151` | `cls` | lacuna `NO_CANDIDATE_IN_PROJECT` | sem alvo (variavel) | igual | PROPOSTA: alvo: BillingEntry (polar/models/billing_entry.py:39) (instancia) (alta) | ok | fonte |
| 23 | PL-118 | **F** (Librarian e mypy discordam) | `polar/invoice/generator.py:627` | `self.set_text_color(*self.muted_text_color)` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: fpdf.fpdf.FPDF.set_text_color | igual | PROPOSTA: externo: fpdf: FPDF.set_text_color (alta) | ok | fonte |
| 24 | PL-119 | **F** (mypy sem alvo) | `tests/order/test_service.py:676` | `AddressInput.model_validate(address_update)` | lacuna `NO_CANDIDATE_IN_PROJECT` | sem alvo (variavel) | igual | PROPOSTA: externo: pydantic: BaseModel.model_validate (alta) | ok | fonte |
| 25 | PL-120 | **F** (Librarian e mypy discordam) | `tests/order/test_endpoints.py:1180` | `response.json()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: httpx2._models.Response.json | igual | PROPOSTA: externo: httpx2: Response.json (alta) | ok | fonte |
| 26 | PL-176 | **F** (das 47; Librarian e mypy discordam) | `polar/invoice/_renderer_bootstrap.py:12` | `Path(__file__).resolve()` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: pathlib.Path.resolve | **difere** (G2b): tracejada `homonym` RECEIVER_TYPE_NOT_WRITTEN → DisputeCaseService.resolve (polar/dispute/dispute_case.py:336); CatalogService.resolve (polar/catalog/service.py:580) | PROPOSTA: externo: pathlib: Path.resolve (alta) | ok | fonte |
| 27 | PL-177 | **F** (Librarian e mypy discordam) | `polar/order/repository.py:599` | `selectinload(Order.items) ` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.orm.strategy_options._AbstractLoad.joinedload | igual | PROPOSTA: externo: sqlalchemy: orm.strategy_options._AbstractLoad.joinedload (alta) | ok | fonte |
| 28 | PL-178 | **F** (Librarian e mypy discordam) | `polar/worker/_runner.py:122` | `dramatiq.get_broker().get_actor(actor_name)` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: dramatiq.broker.Broker.get_actor | igual | PROPOSTA: externo: dramatiq: Broker.get_actor (alta) | ok | fonte |
| 29 | PL-179 | **F** (Librarian e mypy discordam) | `polar/subscription/tasks.py:202` | `selectinload(Subscription.meters).joinedload(SubscriptionMeter.meter)` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.orm.strategy_options._AbstractLoad.joinedload | igual | PROPOSTA: externo: sqlalchemy: orm.strategy_options._AbstractLoad.joinedload (alta) | ok | fonte |
| 30 | PL-180 | **F** (Librarian e mypy discordam) | `polar/subscription/repository.py:717` | `joinedload(Subscription.customer).joinedload(Customer.organization)` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.orm.strategy_options._AbstractLoad.joinedload | igual | PROPOSTA: externo: sqlalchemy: orm.strategy_options._AbstractLoad.joinedload (alta) | ok | fonte |
| 31 | PL-181 | **F** (Librarian e mypy discordam) | `polar/subscription/service.py:745` | `contains_eager(Subscription.product).options( ` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.orm.strategy_options._AbstractLoad.options | igual | PROPOSTA: externo: sqlalchemy: orm.strategy_options._AbstractLoad.options (alta) | externo: sqlalchemy: orm.strategy_options.Load.options | fonte |
| 32 | PL-182 | **F** (Librarian e mypy discordam) | `polar/order/repository.py:624` | `selectinload(Order.items) ` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.orm.strategy_options._AbstractLoad.joinedload | igual | PROPOSTA: externo: sqlalchemy: orm.strategy_options._AbstractLoad.joinedload (alta) | ok | fonte |
| 33 | PL-183 | **F** (Librarian e mypy discordam) | `polar/subscription/repository.py:1111` | `contains_eager(SubscriptionProductPrice.subscription).options( ` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.orm.strategy_options._AbstractLoad.options | igual | PROPOSTA: externo: sqlalchemy: orm.strategy_options._AbstractLoad.options (alta) | externo: sqlalchemy: orm.strategy_options.Load.options | fonte |
| 34 | PL-184 | **F** (Librarian e mypy discordam) | `polar/subscription/repository.py:1112` | `joinedload(Subscription.customer).raiseload(Customer.owner)` | lacuna `NO_CANDIDATE_IN_PROJECT` | externo: sqlalchemy.orm.strategy_options._AbstractLoad.raiseload | igual | PROPOSTA: externo: sqlalchemy: orm.strategy_options._AbstractLoad.raiseload (alta) | ok | fonte |
| 35 | PL-185 | **F** (Librarian e mypy discordam) | `polar/kit/encryption.py:167` | `AESGCM(data_key).encrypt( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → EncryptedString.encrypt (polar/kit/encryption.py:174) | externo: cryptography.hazmat.bindings._rust.openssl.aead.AESGCM.encrypt | igual | PROPOSTA: externo: cryptography: AESGCM.encrypt (alta) | ok | fonte |

## As fichas

Em cada ficha: o trecho do fonte (`>` marca a linha da chamada; `|`, as outras linhas da ocorrência), a ocorrência inteira pelos bytes da `occKey`, o dono no grafo do recorte, o que há em volta, o receptor, a classe e as bases, as respostas, a pergunta que decide e a PROPOSTA. A categoria ao lado da proposta é a conta do portão (`classify`, `tools/precisao/portao.js:72-80`, copiada em `dados/categoria.js`) se a proposta for aceita.

### 1. PL-096 · E5 · `tests/subscription/test_service.py:2861` · fonte obrigatório (Librarian e mypy discordam)

```text
  2853          billing_entry = billing_entries[0]
  2854          assert (
  2855              billing_entry.start_timestamp == updated_subscription.current_period_start
  2856          )
  2857          assert billing_entry.end_timestamp == updated_subscription.current_period_end
  2858          assert billing_entry.direction == BillingEntryDirection.debit
  2859          assert billing_entry.product_price_id == price.id
  2860  
> 2861          enqueue_job_mock.assert_any_call(
| 2862              "order.create_subscription_order",
| 2863              subscription.id,
| 2864              OrderBillingReasonInternal.subscription_cycle,
| 2865              cutoff=previous_current_period_end.isoformat(),
| 2866              period_start=ANY,
| 2867          )
  2868  
  2869          enqueue_job_mock.assert_any_call(
```

- **A ocorrência** `tests/subscription/test_service.py@109157-109431` (linhas 2861–2867, `method_call_observed`): `enqueue_job_mock.assert_any_call( "order.create_subscription_order", subscription.id, OrderBillingReasonInternal.subscription_cycle, cutoff=previous_current_period_end.isoformat(), period_start=ANY, )`. `enqueue_job_mock.assert_any_call(…)`: o método `assert_any_call`. [verificado]
- **O dono** no grafo do recorte: `TestCycle.test_pending_update_product` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_pending_update_product( self, session: AsyncSession, enqueue_job_mock: MagicMock, enqueue_email_mock: Mag` (:2803) ⊂ `class TestCycle:` (:1860).
- **O receptor:** o parâmetro `enqueue_job_mock: MagicMock` (`tests/subscription/test_service.py:2806`), do fixture de `:272`, que devolve `mocker.patch("polar.subscription.service.enqueue_job")` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: unittest.mock.NonCallableMock.assert_any_call (`unittest.mock.NonCallableMock.assert_any_call`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"unittest.mock: NonCallableMock.assert_any_call"}`, certeza `alta`. enqueue_job_mock é um MagicMock (tests/subscription/test_service.py:2806, fixture em :272); assert_any_call é do unittest.mock. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 2. PL-097 · E5 · `polar/kit/jwk.py:28` · fonte obrigatório (Librarian e mypy discordam)

```text
    20  )
    21  
    22  
    23  def load_jwks(value: str) -> KeySet:
    24      """Read a key set from a path, or from the document itself."""
    25      raw = value.strip()
    26      # The setting may carry the JWKS document itself instead of a path, for
    27      # hosts where keys come from an environment variable (e.g. Vercel).
>   28      if raw.startswith("{"):
    29          try:
    30              return KeySet.import_key_set(json.loads(raw))
```

- **A ocorrência** `polar/kit/jwk.py@854-873` (linhas 28, `method_call_observed`): `raw.startswith("{")`. `raw.startswith("{")`: o método `startswith`. [verificado]
- **O dono** no grafo do recorte: `load_jwks` (function) [verificado].
- **Em volta** (leitura do texto): `def load_jwks(value: str) -> KeySet:` (:23).
- **O receptor:** `raw = value.strip()` (`polar/kit/jwk.py:25`), com `value: str` (`:23`) [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.str.startswith (`builtins.str.startswith`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: str.startswith"}`, certeza `alta`. raw é uma str (polar/kit/jwk.py:23, :25); str.startswith é do Python. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 3. PL-098 · E5 · `polar/subscription/repository.py:1188` · fonte obrigatório (Librarian e mypy discordam)

```text
  1180                      joinedload(Subscription.subscription_product_prices).options(
  1181                          joinedload(SubscriptionProductPrice.product_price),
  1182                      ),
  1183                      raiseload(Subscription.meters),
  1184                  )
  1185              )
  1186          )
  1187          result = await self.session.execute(statement)
> 1188          return result.scalars().unique().all()
  1189  
  1190      def _find_metered_price_in_subscription(
```

- **A ocorrência** `polar/subscription/repository.py@46329-46360` (linhas 1188, `method_call_observed`): `result.scalars().unique().all()`. `result.scalars().unique().all()`: o último método da cadeia, `all` (o `scalars` e o `unique` são outras chamadas). [verificado]
- **O dono** no grafo do recorte: `SubscriptionProductPriceRepository._get_active_seats_for_customers` (method) [verificado].
- **Em volta** (leitura do texto): `async def _get_active_seats_for_customers( self, customer_ids: Sequence[UUID] ) -> Sequence[CustomerSeat]:` (:1158) ⊂ `class SubscriptionProductPriceRepository( RepositorySoftDeletionIDMixin[SubscriptionProductPrice, UUID], RepositorySoftD` (:1028).
- **O receptor:** `result = await self.session.execute(statement)` (`polar/subscription/repository.py:1187`); o `.scalars().unique()` dá um `ScalarResult` do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.engine.result.ScalarResult.all (`sqlalchemy.engine.result.ScalarResult.all`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ScalarResult.all"}`, certeza `alta`. result vem de session.execute (polar/subscription/repository.py:1187), e .scalars().unique() dá um ScalarResult; all é do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 4. PL-099 · E5 · `tests/subscription/test_service.py:5679` · fonte obrigatório (Librarian e mypy discordam)

```text
  5671          )
  5672          subscription.status = status
  5673  
  5674          # then
  5675          session.expunge_all()
  5676  
  5677          await subscription_service.enqueue_benefits_grants(session, subscription)
  5678  
> 5679          enqueue_job_mock.assert_has_calls(
| 5680              [
| 5681                  call(
| 5682                      "benefit.enqueue_benefits_grants",
| 5683                      task="grant",
| 5684                      customer_id=subscription.customer_id,
| 5685                      product_id=product.id,
| 5686                      subscription_id=subscription.id,
| 5687                      delay=None,
| 5688                  )
| 5689              ]
| 5690          )
  5691  
  5692      @pytest.mark.parametrize(
```

- **A ocorrência** `tests/subscription/test_service.py@215290-215688` (linhas 5679–5690, `method_call_observed`): `enqueue_job_mock.assert_has_calls( [ call( "benefit.enqueue_benefits_grants", task="grant", customer_id=subscription.customer_id, product_id=product.id, subscription_id=subscription.id, delay=None, ) ] )`. `enqueue_job_mock.assert_has_calls(…)`: o método `assert_has_calls`. [verificado]
- **O dono** no grafo do recorte: `TestEnqueueBenefitsGrants.test_active_subscription` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_active_subscription( self, status: SubscriptionStatus, mocker: MockerFixture, session: AsyncSession, save` (:5655) ⊂ `class TestEnqueueBenefitsGrants:` (:5622).
- **O receptor:** `enqueue_job_mock = mocker.patch("polar.subscription.service.enqueue_job")` (`tests/subscription/test_service.py:5665`), um mock do `unittest.mock` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: unittest.mock.NonCallableMock.assert_has_calls (`unittest.mock.NonCallableMock.assert_has_calls`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"unittest.mock: NonCallableMock.assert_has_calls"}`, certeza `alta`. enqueue_job_mock vem de mocker.patch (tests/subscription/test_service.py:5665); assert_has_calls é do unittest.mock. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 5. PL-100 · E5 · `tests/order/test_service.py:4398` · fonte obrigatório (mypy sem alvo)

```text
  4390              subtotal_amount=1000,
  4391              tax_amount=200,
  4392              billing_address=customer_with_address.billing_address,
  4393          )
  4394  
  4395          order.tax_processor = TaxProcessor.stripe
  4396          order.tax_calculation_processor_id = "tax_calc_expired_123"
  4397          order.tax_behavior = TaxBehavior.exclusive
> 4398          await save_fixture(order)
  4399  
  4400          payment = await create_payment(
```

- **A ocorrência** `tests/order/test_service.py@157722-157734` (linhas 4398, `call_observed`): `save_fixture`. Nome simples `save_fixture(…)`: o valor do parâmetro é chamado. [verificado]
- **O dono** no grafo do recorte: `TestHandlePayment.test_tax_recalculated_on_calculation_expired_error` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_tax_recalculated_on_calculation_expired_error( self, enqueue_job_mock: MagicMock, tax_service_mock: Magic` (:4365) ⊂ `class TestHandlePayment:` (:4146).
- **O receptor:** o parâmetro `save_fixture: SaveFixture` (`tests/order/test_service.py:4371`), com o tipo em `tests/fixtures/database.py:194`, um `Callable`. O pytest o preenche com o fixture `save_fixture` (`:205-207`), que devolve `save_fixture_factory(session)`, e essa função devolve a função interna `_save_fixture` (`:198`, devolvida em `:202`). Nenhum `conftest.py` de `tests/order` ou de `tests/subscription` o redefine: os outros `save_fixture` são de `tests/oauth2` e de `benchmarks/conftest.py:121`, que não alcançam este teste [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: um parâmetro chamado não aponta para nenhuma declaração. O arquivo do alvo está fora do recorte, mas no inteiro, onde ele está, a resposta é a mesma: não é artefato.
- **A pergunta que decide:** que corpo roda? A função interna `_save_fixture`: o fixture devolve a função, e a chamada a executa. Não é o fixture `save_fixture` (`:206`), que o pytest já chamou antes.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"save_fixture_factory._save_fixture (tests/fixtures/database.py:198)"}`, certeza `alta`. save_fixture é o valor do fixture (tests/fixtures/database.py:206), que devolve save_fixture_factory(session); a chamada roda a função interna _save_fixture (:198). O mypy não dá alvo (um Callable). → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 6. PL-101 · E5 · `tests/subscription/test_endpoints.py:2733` · fonte obrigatório (Librarian e mypy discordam)

```text
  2725                  )
  2726              )
  2727  
  2728          response = await client.get(
  2729              f"/v1/subscriptions/{subscription.id}/billing-intervals"
  2730          )
  2731  
  2732          assert response.status_code == 200
> 2733          [usage] = response.json()
  2734          assert usage["interval"]["meter"]["id"] == str(meter.id)
  2735          assert usage["interval"]["product"]["id"] == str(product.id)
```

- **A ocorrência** `tests/subscription/test_endpoints.py@93014-93029` (linhas 2733, `method_call_observed`): `response.json()`. `response.json()`: o método `json`. [verificado]
- **O dono** no grafo do recorte: `TestListBillingIntervals.test_generations_by_order` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_generations_by_order( self, save_fixture: SaveFixture, client: AsyncClient, user_organization: UserOrgani` (:2661) ⊂ `class TestListBillingIntervals:` (:2633).
- **O receptor:** `response = await client.get(…)` (`tests/subscription/test_endpoints.py:2728`), a resposta do cliente HTTP do teste. O `client` é um `IsolatedSessionTestClient` (`tests/fixtures/base.py:16`), cujo `request` (`:34-38`) devolve o `httpx2.Response` do `super().request(…)` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: httpx2._models.Response.json (`httpx2._models.Response.json`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"httpx2: Response.json"}`, certeza `alta`. response é um httpx2.Response, devolvido pelo request do IsolatedSessionTestClient (tests/fixtures/base.py:34-38) (tests/subscription/test_endpoints.py:2728); json é do httpx2. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 7. PL-102 · E5 · `tests/subscription/test_endpoints.py:658` · fonte obrigatório (Librarian e mypy discordam)

```text
   650          )
   651  
   652          assert response.status_code == 422
   653          assert {
   654              "type": "missing",
   655              "loc": ["body", "SubscriptionCreateExternalCustomer", "product_id"],
   656          } in [
   657              {"type": error["type"], "loc": error["loc"]}
>  658              for error in response.json()["detail"]
   659          ]
   660  
```

- **A ocorrência** `tests/subscription/test_endpoints.py@22046-22061` (linhas 658, `method_call_observed`): `response.json()`. `response.json()`: o método `json`. [verificado]
- **O dono** no grafo do recorte: `TestCreateSubscription.test_external_product_id_before_2027_01` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_external_product_id_before_2027_01( self, save_fixture: SaveFixture, client: AsyncClient, organization: O` (:629) ⊂ `class TestCreateSubscription:` (:401).
- **O receptor:** `response = await client.post(…)` (`tests/subscription/test_endpoints.py:644`), a resposta do cliente HTTP do teste. O `client` é um `IsolatedSessionTestClient` (`tests/fixtures/base.py:16`), cujo `request` (`:34-38`) devolve o `httpx2.Response` do `super().request(…)` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: httpx2._models.Response.json (`httpx2._models.Response.json`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"httpx2: Response.json"}`, certeza `alta`. response é um httpx2.Response, devolvido pelo request do IsolatedSessionTestClient (tests/fixtures/base.py:34-38) (tests/subscription/test_endpoints.py:644); json é do httpx2. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 8. PL-103 · E5 · `polar/subscription/repository.py:830` · fonte obrigatório (mypy sem alvo)

```text
   822                      Subscription.id, Subscription.current_period_end
   823                  ),
   824              )
   825              .correlate(Subscription)
   826              .exists()
   827          )
   828  
   829          statement = (
>  830              self.get_base_statement()
|  831              .where(
|  832                  Subscription.status == SubscriptionStatus.active,
|  833                  ~Subscription.cancel_at_period_end,
|  834                  ~Subscription.pause_at_period_end,
|  835                  Subscription.current_period_end.isnot(None),
|  836                  Subscription.current_period_end > now,
|  837                  Subscription.current_period_end <= reminder_window_end,
|  838                  long_cycle_condition,
|  839                  ~dedup_subquery,
|  840              )
|  841              .options(*options)
   842          )
   843          return await self.get_all(statement)
```

- **A ocorrência** `polar/subscription/repository.py@31100-31629` (linhas 830–841, `method_call_observed`): `self.get_base_statement() .where( Subscription.status == SubscriptionStatus.active, ~Subscription.cancel_at_period_end, ~Subscription.pause_at_period_end, Subscription.current_period_end.isnot(None), Subscription.current_period_end > now, Subscription.current_period_end <= reminder_wi …`. `self.get_base_statement().where(…).options(*options)`: o último método da cadeia, `options` (o `get_base_statement` e o `where` são outras chamadas). [verificado]
- **O dono** no grafo do recorte: `SubscriptionRepository.get_subscriptions_needing_renewal_reminder` (method) [verificado].
- **Em volta** (leitura do texto): `async def get_subscriptions_needing_renewal_reminder( self, now: datetime, reminder_window_end: datetime, *, options: Op` (:782) ⊂ `class SubscriptionRepository( RepositorySortingMixin[Subscription, SubscriptionSortProperty], RepositorySoftDeletionIDMi` (:104).
- **O receptor:** o resultado de `self.get_base_statement().where(…)`; o `get_base_statement` do projeto devolve um `Select` do SQLAlchemy (`polar/kit/repository/base.py:261-269`), e o `where` devolve outro `Select` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: Select.options"}`, certeza `alta`. get_base_statement devolve um Select (polar/kit/repository/base.py:261-269), e .where(…) outro; options é do SQLAlchemy. O mypy não dá alvo. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.
- **CORREÇÃO DO USUÁRIO** (vale no lugar da proposta): `{"externo":"sqlalchemy: sql.base.Executable.options"}`. get_base_statement devolve um Select (polar/kit/repository/base.py:261-269), e .where(…) outro; o options é definido em Executable (sqlalchemy/sql/base.py:1553, no venv-polar), e o Select o herda. O mypy não dá alvo. → categoria pelo portão: **sem_candidato** (recorte), **sem_candidato** (inteiro).

### 9. PL-104 · E5 · `tests/billing_entry/test_repository_benchmark.py:466` · fonte obrigatório (Librarian e mypy discordam)

```text
   458      held: list[BillingEntry] = []
   459  
   460      print("\n resident   before fix    after fix")
   461      loaded = 0
   462      for index, level in enumerate(levels):
   463          result = await session.execute(
   464              select(BillingEntry).where(BillingEntry.id.in_(fillers[loaded:level]))
   465          )
>  466          held.extend(result.scalars().all())
   467          loaded = level
   468          resident = len(list(session.identity_map.all_states()))
```

- **A ocorrência** `tests/billing_entry/test_repository_benchmark.py@15588-15610` (linhas 466, `method_call_observed`): `result.scalars().all()`. `result.scalars().all()`: o último método da cadeia, `all`. [verificado]
- **O dono** no grafo do recorte: `test_per_batch_cost_scales_with_identity_map` (function) [verificado].
- **Em volta** (leitura do texto): `async def test_per_batch_cost_scales_with_identity_map( session: AsyncSession, save_fixture: SaveFixture, organization: ` (:423).
- **O receptor:** `result = await session.execute(…)` (`tests/billing_entry/test_repository_benchmark.py:463`); o `.scalars()` dá um `ScalarResult` do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.engine.result.ScalarResult.all (`sqlalchemy.engine.result.ScalarResult.all`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ScalarResult.all"}`, certeza `alta`. result vem de session.execute (tests/billing_entry/test_repository_benchmark.py:463); .scalars().all() é do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 10. PL-105 · E5 · `tests/subscription/test_endpoints_change_preview.py:188` · fonte obrigatório (mypy sem alvo)

```text
   180          assert (
   181              await session.scalar(
   182                  select(Subscription.product_id).where(
   183                      Subscription.id == subscription_id
   184                  )
   185              )
   186              == product.id
   187          )
>  188          assert await session.scalar(select(func.count()).select_from(BillingEntry)) == 0
   189  
```

- **A ocorrência** `tests/subscription/test_endpoints_change_preview.py@5959-6005` (linhas 188, `method_call_observed`): `select(func.count()).select_from(BillingEntry)`. `select(func.count()).select_from(BillingEntry)`: o método `select_from`. [verificado]
- **O dono** no grafo do recorte: `TestPreviewChange.test_nothing_is_persisted` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_nothing_is_persisted( self, save_fixture: SaveFixture, session: AsyncSession, client: AsyncClient, user_o` (:152) ⊂ `class TestPreviewChange:` (:26).
- **O receptor:** `select(func.count())`, com `from sqlalchemy import select` (`tests/subscription/test_endpoints_change_preview.py:5`): um `Select` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: Select.select_from"}`, certeza `alta`. select vem do sqlalchemy (tests/subscription/test_endpoints_change_preview.py:5); select_from é do Select do SQLAlchemy. O mypy não dá alvo. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 11. PL-106 · E5 · `polar/kit/services.py:42` · fonte obrigatório (mypy sem alvo)

```text
    34  
    35      async def get_by(self, session: AsyncSession, **clauses: Any) -> ModelType | None:
    36          query = sql.select(self.model).filter_by(**clauses)
    37          res = await session.execute(query)
    38          return res.scalars().unique().one_or_none()
    39  
    40      async def soft_delete(self, session: AsyncSession, id: UUID) -> None:
    41          stmt = (
>   42              sql.update(self.model)
|   43              .where(self.model.id == id, ~self.model.is_deleted)
    44              .values(
    45                  deleted_at=utc_now(),
```

- **A ocorrência** `polar/kit/services.py@1391-1478` (linhas 42–43, `method_call_observed`): `sql.update(self.model) .where(self.model.id == id, ~self.model.is_deleted)`. `sql.update(self.model).where(…)`: o método `where` (o `sql.update` e o `.values(…)` que vem depois são outras chamadas). [verificado]
- **O dono** no grafo do recorte: `ResourceServiceReader.soft_delete` (method) [verificado].
- **Em volta** (leitura do texto): `async def soft_delete(self, session: AsyncSession, id: UUID) -> None:` (:40) ⊂ `class ResourceServiceReader[ModelType: RecordModel]: def __init__(self, model: type[ModelType]) -> None:` (:15).
- **O receptor:** `sql.update(self.model)`; o `sql` vem de `.db.postgres` (`polar/kit/services.py:11`), que o reexporta de `polar/kit/extensions/sqlalchemy/sql.py` (`polar/kit/db/postgres.py:16`), e esse módulo do projeto só repassa o `update` do `sqlalchemy.sql` (`polar/kit/extensions/sqlalchemy/sql.py:2`): um `Update` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o módulo `sql` é do projeto; o método também? Não: ele só repassa o `update` do SQLAlchemy, e o `where`, que o `Update` herda, é definido em `DMLWhereBase`, também do SQLAlchemy.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: Update.where"}`, certeza `alta`. sql.update é o update do sqlalchemy.sql, repassado por polar/kit/extensions/sqlalchemy/sql.py:2; where é do Update do SQLAlchemy. O mypy não dá alvo. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.
- **CORREÇÃO DO USUÁRIO** (vale no lugar da proposta): `{"externo":"sqlalchemy: sql.dml.DMLWhereBase.where"}`. sql.update é o update do sqlalchemy.sql, repassado por polar/kit/extensions/sqlalchemy/sql.py:2, e devolve um Update; o where é definido em DMLWhereBase (sqlalchemy/sql/dml.py:1541, no venv-polar), e o Update o herda. O mypy não dá alvo. → categoria pelo portão: **sem_candidato** (recorte), **sem_candidato** (inteiro).

### 12. PL-107 · E5 · `tests/subscription/test_tasks.py:697` · fonte obrigatório (mypy sem alvo)

```text
   689          product_recurring_free_price: Product,
   690          customer: Customer,
   691          payment_method: PaymentMethod,
   692          organization: Organization,
   693          conversion_reason: str,
   694      ) -> None:
   695          enqueue_job_mock = mocker.patch("polar.subscription.service.enqueue_job")
   696          customer.billing_address = Address(country=CountryAlpha2("FR"))
>  697          await save_fixture(customer)
   698          discount = None
   699          if conversion_reason == "customer_payment_method":
```

- **A ocorrência** `tests/subscription/test_tasks.py@26342-26354` (linhas 697, `call_observed`): `save_fixture`. Nome simples `save_fixture(…)`: o valor do parâmetro é chamado. [verificado]
- **O dono** no grafo do recorte: `TestSubscriptionCycle.test_trial_converts` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_trial_converts( self, mocker: MockerFixture, session: AsyncSession, save_fixture: SaveFixture, product: P` (:683) ⊂ `class TestSubscriptionCycle:` (:289).
- **O receptor:** o parâmetro `save_fixture: SaveFixture` (`tests/subscription/test_tasks.py:687`), com o tipo em `tests/fixtures/database.py:194`, um `Callable`. O pytest o preenche com o fixture `save_fixture` (`:205-207`), que devolve `save_fixture_factory(session)`, e essa função devolve a função interna `_save_fixture` (`:198`, devolvida em `:202`). Nenhum `conftest.py` de `tests/order` ou de `tests/subscription` o redefine: os outros `save_fixture` são de `tests/oauth2` e de `benchmarks/conftest.py:121`, que não alcançam este teste [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: um parâmetro chamado não aponta para nenhuma declaração. O arquivo do alvo está fora do recorte, mas no inteiro, onde ele está, a resposta é a mesma: não é artefato.
- **A pergunta que decide:** que corpo roda? A função interna `_save_fixture`: o fixture devolve a função, e a chamada a executa. Não é o fixture `save_fixture` (`:206`), que o pytest já chamou antes.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"save_fixture_factory._save_fixture (tests/fixtures/database.py:198)"}`, certeza `alta`. save_fixture é o valor do fixture (tests/fixtures/database.py:206), que devolve save_fixture_factory(session); a chamada roda a função interna _save_fixture (:198). O mypy não dá alvo (um Callable). → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 13. PL-108 · E5 · `polar/kit/repository/base.py:353` · fonte obrigatório (mypy sem alvo)

```text
   345          id: ID_TYPE,
   346          *,
   347          options: Options = (),
   348          include_deleted: bool = False,
   349          for_update: bool = False,
   350          nowait: bool = False,
   351      ) -> MODEL_DELETED_AT_ID | None:
   352          statement = (
>  353              self.get_base_statement(include_deleted=include_deleted)
|  354              .where(self.model.id == id)
|  355              .options(*options)
   356          )
   357          if for_update:
```

- **A ocorrência** `polar/kit/repository/base.py@12055-12184` (linhas 353–355, `method_call_observed`): `self.get_base_statement(include_deleted=include_deleted) .where(self.model.id == id) .options(*options)`. `self.get_base_statement(…).where(…).options(*options)`: o último método da cadeia, `options`. [verificado]
- **O dono** no grafo do recorte: `RepositorySoftDeletionIDMixin.get_by_id` (method) [verificado].
- **Em volta** (leitura do texto): `async def get_by_id( self: RepositorySoftDeletionProtocol[MODEL_DELETED_AT_ID], id: ID_TYPE, *, options: Options = (), i` (:343) ⊂ `class RepositorySoftDeletionIDMixin[ MODEL_DELETED_AT_ID: ModelDeletedAtIDProtocol,  # type: ignore[type-arg] ID_TYPE, ]` (:318).
- **O receptor:** o resultado de `self.get_base_statement(…).where(…)`; o `get_base_statement` devolve um `Select` do SQLAlchemy (o protocolo em `polar/kit/repository/base.py:251-253`, o corpo em `:261-269`) [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: Select.options"}`, certeza `alta`. get_base_statement devolve um Select (polar/kit/repository/base.py:251-253 e :261-269), e .where(…) outro; options é do SQLAlchemy. O mypy não dá alvo. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.
- **CORREÇÃO DO USUÁRIO** (vale no lugar da proposta): `{"externo":"sqlalchemy: sql.base.Executable.options"}`. get_base_statement devolve um Select (polar/kit/repository/base.py:251-253 e :261-269), e .where(…) outro; o options é definido em Executable (sqlalchemy/sql/base.py:1553, no venv-polar), e o Select o herda. O mypy não dá alvo. → categoria pelo portão: **sem_candidato** (recorte), **sem_candidato** (inteiro).

### 14. PL-109 · E5 · `polar/worker/_health.py:225` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   217          touch_scheduler_heartbeat()
   218          set_heartbeat_checker(is_scheduler_heartbeat_fresh)
   219      app = create_app(database=database)
   220      config = uvicorn.Config(
   221          app, host=HTTP_HOST, port=HTTP_PORT, log_level="error", access_log=False
   222      )
   223      server = uvicorn.Server(config)
   224      try:
>  225          server.run()
   226      except asyncio.CancelledError:
   227          pass
```

- **A ocorrência** `polar/worker/_health.py@7907-7919` (linhas 225, `method_call_observed`): `server.run()`. `server.run()`: o método `run`. [verificado]
- **O dono** no grafo do recorte: `_run_server` (function) [verificado].
- **Em volta** (leitura do texto): `def _run_server(*, database: bool) -> int:` (:212).
- **O receptor:** `server = uvicorn.Server(config)` (`polar/worker/_health.py:223`), com `import uvicorn` (`:15`) [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) e 1 no medidor (todas as declarações com o nome) [verificado, no grafo].
- **O mypy:** externo: uvicorn.server.Server.run (`uvicorn.server.Server.run`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em gap (grupo G4) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora. Das 47 (G4): no inteiro há mais declarações `run` que o limite, e sai lacuna `ABOVE_CANDIDATE_LIMIT` (`tools/precisao/portao.js:74`). **Com a verdade de fora, a conta dá `sem_candidato` no recorte e `candidatos_falsos` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"uvicorn: Server.run"}`, certeza `alta`. server é um uvicorn.Server (polar/worker/_health.py:223); run é do uvicorn. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **candidatos_falsos** no inteiro (**seria artefato do recorte**, RD-226).

### 15. PL-110 · E5 · `tests/subscription/test_service.py:13070` · fonte obrigatório (das 47; mypy sem alvo)

```text
 13062          self,
 13063          mocker: MockerFixture,
 13064          session: AsyncSession,
 13065          save_fixture: SaveFixture,
 13066          product: Product,
 13067          customer: Customer,
 13068      ) -> None:
 13069          mocker.patch.object(subscription_service, "_send_webhook")
>13070          send_to_org_members_mock = mocker.patch(
|13071              "polar.subscription.service.notifications_service.send_to_org_members"
|13072          )
 13073          subscription = await create_trialing_subscription(
 13074              save_fixture, product=product, customer=customer
```

- **A ocorrência** `tests/subscription/test_service.py@485610-485718` (linhas 13070–13072, `method_call_observed`): `mocker.patch( "polar.subscription.service.notifications_service.send_to_org_members" )`. `mocker.patch("…")`: chama o atributo `patch` do `mocker`. [verificado]
- **O dono** no grafo do recorte: `TestNewSubscriptionNotification.test_trialing_sends_new_trial` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_trialing_sends_new_trial( self, mocker: MockerFixture, session: AsyncSession, save_fixture: SaveFixture, ` (:13061) ⊂ `class TestNewSubscriptionNotification:` (:13060).
- **O receptor:** `mocker: MockerFixture` (`tests/subscription/test_service.py:13063`), com `from pytest_mock import MockerFixture` (`:13`). No `pytest_mock`, `self.patch` é um objeto `_Patcher`, e a chamada roda o `__call__` dele (`pytest_mock/plugin.py:119`, `:289` e `:435-487`, no `venv-polar`) [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → FileService.patch (polar/file/service.py:91) — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G2b) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora. Das 47 (G2b): no inteiro aparece um homônimo errado, `FileService.patch` (`polar/file/service.py:91`), e sai tracejada. **Com a verdade de fora, a conta dá `sem_candidato` no recorte e `candidatos_falsos` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"pytest_mock: MockerFixture._Patcher.__call__"}`, certeza `alta`. mocker é um MockerFixture do pytest_mock (tests/subscription/test_service.py:13063, :13); mocker.patch(…) roda o __call__ do _Patcher, de fora. O mypy não dá alvo (um atributo). → categoria pelo portão: **sem_candidato** no recorte, **candidatos_falsos** no inteiro (**seria artefato do recorte**, RD-226).

### 16. PL-111 · E5 · `polar/billing_interval/service.py:195` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   187  
   188          identities = get_customer_identities(customer)
   189          reducer = await ReducerRepository.from_session(session).get_by_meter_and_kind(
   190              meter_id, ReducerKind.usage
   191          )
   192          if reducer is None or not windows:
   193              return [IntervalUsage(interval, ()) for interval in intervals]
   194          function = reducer.aggregation.func
>  195          usage_totals = await ReducerBucketRepository.from_session(
|  196              session
|  197          ).get_window_totals(
|  198              reducer, identities, [(window.start, window.end) for window in windows]
|  199          )
   200  
   201          type GroupKey = tuple[UUID | None, bool]
```

- **A ocorrência** `polar/billing_interval/service.py@7218-7402` (linhas 195–199, `method_call_observed`): `ReducerBucketRepository.from_session( session ).get_window_totals( reducer, identities, [(window.start, window.end) for window in windows] )`. `ReducerBucketRepository.from_session(session).get_window_totals(…)`: o último método da cadeia, `get_window_totals` (o `from_session` é outra chamada). [verificado]
- **O dono** no grafo do recorte: `BillingIntervalService._get_meter_usage` (method) [verificado].
- **Em volta** (leitura do texto): `async def _get_meter_usage( self, session: AsyncReadSession, subscription: Subscription, meter_id: UUID, intervals: Sequ` (:171) ⊂ `class BillingIntervalService:` (:83).
- **O receptor:** `ReducerBucketRepository.from_session(session)`, com o import em `polar/billing_interval/service.py:27`; o `from_session` de `RepositoryBase` devolve `cls(session)` (`polar/kit/repository/base.py:243-245`), um `ReducerBucketRepository` [verificado].
- **A classe e as bases:** `class ReducerBucketRepository(RepositoryBase[ReducerBucket])` (`polar/reducer/bucket_repository.py:257`), sem subclasses; `get_window_totals` em `:477`, o único do `server/`. O arquivo está fora do recorte: a resposta traz `module_not_analysed` `polar.reducer.bucket_repository` (RD-211) [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.reducer.bucket_repository.ReducerBucketRepository.get_window_totals (`polar.reducer.bucket_repository.ReducerBucketRepository.get_window_totals`). O mypy dá o mesmo alvo, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → ReducerBucketRepository.get_window_totals (polar/reducer/bucket_repository.py:477) — **difere** do recorte em classe, certainty, resolution, reason, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `ReducerBucketRepository`; há um corpo só. Das 47 (G2a): o alvo não está no recorte. **Com essa verdade, a conta dá `sem_candidato` no recorte e `ambigua` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"ReducerBucketRepository.get_window_totals (polar/reducer/bucket_repository.py:477)"}`, certeza `alta`. from_session devolve um ReducerBucketRepository (polar/billing_interval/service.py:27, :195); get_window_totals só existe em polar/reducer/bucket_repository.py:477, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **ambigua** no inteiro (**seria artefato do recorte**, RD-226).

### 17. PL-112 · E5 · `polar/worker/_httpx.py:19` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
    11  
    12  
    13  _httpx: httpx2.AsyncClient | None = None
    14  
    15  
    16  async def _close_client() -> None:
    17      global _httpx
    18      if _httpx is not None:
>   19          await _httpx.aclose()
    20          log.info("Closed HTTPX client")
    21          _httpx = None
```

- **A ocorrência** `polar/worker/_httpx.py@415-430` (linhas 19, `method_call_observed`): `_httpx.aclose()`. `_httpx.aclose()`: o método `aclose`. [verificado]
- **O dono** no grafo do recorte: `_close_client` (function) [verificado].
- **Em volta** (leitura do texto): `async def _close_client() -> None:` (:16).
- **O receptor:** a variável do módulo `_httpx: httpx2.AsyncClient | None` (`polar/worker/_httpx.py:13`), com o `None` tirado em `:18`; o objeto é criado em `:27`, direto do `httpx2` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: httpx2._client.AsyncClient.aclose (`httpx2._client.AsyncClient.aclose`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SlackClient.aclose (polar/integrations/slack/client.py:221) — **difere** do recorte em classe, certainty, resolution, reason, gap, alvos (grupo G2b) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora. Das 47 (G2b): no inteiro aparece um homônimo errado, `SlackClient.aclose` (`polar/integrations/slack/client.py:221`), e sai tracejada. **Com a verdade de fora, a conta dá `sem_candidato` no recorte e `candidatos_falsos` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"httpx2: AsyncClient.aclose"}`, certeza `alta`. _httpx é um httpx2.AsyncClient (polar/worker/_httpx.py:13, criado em :27); aclose é do httpx2. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **candidatos_falsos** no inteiro (**seria artefato do recorte**, RD-226).

### 18. PL-113 · E5 · `polar/worker/_metrics.py:57` · fonte obrigatório (Librarian e mypy discordam)

```text
    49      def after_process_message(
    50          self,
    51          broker: dramatiq.Broker,
    52          message: dramatiq.MessageProxy,
    53          *,
    54          result: Any | None = None,
    55          exception: BaseException | None = None,
    56      ) -> None:
>   57          start_time: float | None = message.options.pop("prometheus_start_time", None)
    58          queue_name = message.queue_name or "default"
    59          if start_time is not None:
```

- **A ocorrência** `polar/worker/_metrics.py@1914-1964` (linhas 57, `method_call_observed`): `message.options.pop("prometheus_start_time", None)`. `message.options.pop(…)`: o método `pop`. [verificado]
- **O dono** no grafo do recorte: `PrometheusMiddleware.after_process_message` (method) [verificado].
- **Em volta** (leitura do texto): `def after_process_message( self, broker: dramatiq.Broker, message: dramatiq.MessageProxy, *, result: Any \| None = None, ` (:49) ⊂ `class PrometheusMiddleware(dramatiq.Middleware):` (:18).
- **O receptor:** `message.options`, com `message: dramatiq.MessageProxy` (`polar/worker/_metrics.py:52`): o `options` da mensagem do dramatiq, um `dict` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.dict.pop (`builtins.dict.pop`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.pop"}`, certeza `alta`. message é uma mensagem do dramatiq (polar/worker/_metrics.py:52), e options é um dict; dict.pop é do Python. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 19. PL-114 · E5 · `polar/billing_entry/repository.py:177` · fonte obrigatório (Librarian e mypy discordam)

```text
   169                  BillingEntry.deleted_at.is_(None),
   170                  BillingEntry.order_item_id.is_(None),
   171                  BillingEntry.start_timestamp < before,
   172                  price.ProductPriceMeteredUnit.meter_id == meter_id,
   173              )
   174              .group_by(BillingEntry.product_price_id)
   175              .order_by(func.min(BillingEntry.start_timestamp))
   176          )
>  177          return (await self.session.scalars(statement)).all()
   178  
   179      async def link_pending_by_subscription_and_price(
```

- **A ocorrência** `polar/billing_entry/repository.py@7264-7309` (linhas 177, `method_call_observed`): `(await self.session.scalars(statement)).all()`. `(await self.session.scalars(statement)).all()`: o último método, `all`. [verificado]
- **O dono** no grafo do recorte: `BillingEntryRepository.get_pending_metered_price_ids` (method) [verificado].
- **Em volta** (leitura do texto): `async def get_pending_metered_price_ids( self, subscription_id: UUID, meter_id: UUID, *, before: datetime ) -> Sequence[` (:156) ⊂ `class BillingEntryRepository( RepositorySoftDeletionIDMixin[BillingEntry, UUID], RepositorySoftDeletionMixin[BillingEntr` (:29).
- **O receptor:** `await self.session.scalars(statement)`: o `self.session` é o `AsyncSession` do `RepositoryBase` (`polar/kit/repository/base.py:116-117`), e o `scalars` devolve um `ScalarResult` do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.engine.result.ScalarResult.all (`sqlalchemy.engine.result.ScalarResult.all`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ScalarResult.all"}`, certeza `alta`. self.session é o AsyncSession (polar/kit/repository/base.py:116-117); (await …scalars(…)).all() é de um ScalarResult do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 20. PL-115 · E5 · `polar/kit/jwk.py:25` · fonte obrigatório (Librarian e mypy discordam)

```text
    17      "If you're in local development, you can generate a JWKS file "
    18      "by running the following command:\n"
    19      "uv run task generate_dev_jwks"
    20  )
    21  
    22  
    23  def load_jwks(value: str) -> KeySet:
    24      """Read a key set from a path, or from the document itself."""
>   25      raw = value.strip()
    26      # The setting may carry the JWKS document itself instead of a path, for
    27      # hosts where keys come from an environment variable (e.g. Vercel).
```

- **A ocorrência** `polar/kit/jwk.py@682-695` (linhas 25, `method_call_observed`): `value.strip()`. `value.strip()`: o método `strip`. [verificado]
- **O dono** no grafo do recorte: `load_jwks` (function) [verificado].
- **Em volta** (leitura do texto): `def load_jwks(value: str) -> KeySet:` (:23).
- **O receptor:** o parâmetro `value: str` de `load_jwks` (`polar/kit/jwk.py:23`) [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: builtins.str.strip (`builtins.str.strip`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: str.strip"}`, certeza `alta`. value: str (polar/kit/jwk.py:23); str.strip é do Python. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 21. PL-116 · E5 · `tests/order/test_service.py:2930` · fonte obrigatório (Librarian e mypy discordam)

```text
  2922  
  2923          send_webhook_mock = mocker.patch.object(order_service, "send_webhook")
  2924  
  2925          order = await order_service.create_subscription_order(
  2926              session, subscription, OrderBillingReasonInternal.subscription_cycle
  2927          )
  2928  
  2929          assert order.next_payment_attempt_at is not None
> 2930          send_webhook_mock.assert_any_await(
| 2931              session, order, WebhookEventType.order_updated
| 2932          )
  2933  
  2934      async def test_cycle_does_not_send_confirmation_email_before_payment(
```

- **A ocorrência** `tests/order/test_service.py@105724-105830` (linhas 2930–2932, `method_call_observed`): `send_webhook_mock.assert_any_await( session, order, WebhookEventType.order_updated )`. `send_webhook_mock.assert_any_await(…)`: o método `assert_any_await`. [verificado]
- **O dono** no grafo do recorte: `TestCreateSubscriptionOrder.test_missing_payment_method_emits_order_updated_with_dunning_state` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_missing_payment_method_emits_order_updated_with_dunning_state( self, mocker: MockerFixture, calculate_tax` (:2891) ⊂ `class TestCreateSubscriptionOrder:` (:1457).
- **O receptor:** `send_webhook_mock = mocker.patch.object(order_service, "send_webhook")` (`tests/order/test_service.py:2923`); o método trocado é `async`, e o mock é um `AsyncMock` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: unittest.mock.AsyncMockMixin.assert_any_await (`unittest.mock.AsyncMockMixin.assert_any_await`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"unittest.mock: AsyncMockMixin.assert_any_await"}`, certeza `alta`. send_webhook_mock vem de mocker.patch.object (tests/order/test_service.py:2923); assert_any_await é do unittest.mock. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 22. PL-117 · E5 · `polar/models/billing_entry.py:151` · fonte obrigatório (mypy sem alvo)

```text
   143  
   144      @classmethod
   145      def from_metered_event(
   146          cls,
   147          customer: "Customer",
   148          subscription_product_price: "SubscriptionProductPrice",
   149          event: "Event",
   150      ) -> Self:
>  151          return cls(
   152              start_timestamp=event.timestamp,
   153              end_timestamp=event.timestamp,
```

- **A ocorrência** `polar/models/billing_entry.py@5218-5221` (linhas 151, `call_observed`): `cls`. Nome simples `cls(…)`: cria um objeto da classe recebida. [verificado]
- **O dono** no grafo do recorte: `BillingEntry.from_metered_event` (method) [verificado].
- **Em volta** (leitura do texto): `def from_metered_event( cls, customer: "Customer", subscription_product_price: "SubscriptionProductPrice", event: "Event` (:145) ⊂ `class BillingEntry(RecordModel):` (:39).
- **O receptor:** `cls`, o primeiro parâmetro do `@classmethod` `BillingEntry.from_metered_event` (`polar/models/billing_entry.py:144-146`), que devolve `Self` [verificado].
- **A classe e as bases:** `class BillingEntry(RecordModel)` (`polar/models/billing_entry.py:39`), sem subclasses no `server/`: `cls` só pode ser `BillingEntry`. Nem ela nem `Model` (`polar/kit/db/models/base.py:39`) define `__init__`; o construtor é o do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: não liga o `cls` à classe em volta.
- **A pergunta que decide:** que classe é criada? `BillingEntry`. Pela convenção das criações de objeto (DEC-39), o alvo é a classe, com a relação `instancia`, como no lote 1, mesmo sem `__init__` próprio.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"BillingEntry (polar/models/billing_entry.py:39)","relacao":"instancia"}`, certeza `alta`. cls no classmethod from_metered_event (polar/models/billing_entry.py:144-146) é BillingEntry (:39), sem subclasses; a chamada cria um objeto dela. O mypy não dá alvo. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 23. PL-118 · E5 · `polar/invoice/generator.py:627` · fonte obrigatório (Librarian e mypy discordam)

```text
   619              self.current_font_is_set_on_page = False
   620              self._render_page_footer(page, pages)
   621          self.in_footer = False
   622          self.current_font_is_set_on_page = False
   623  
   624      def _render_page_footer(self, page: int, pages: int) -> None:
   625          self.set_y(-self.b_margin)
   626          self.set_font(style="", size=self.footer_font_size)
>  627          self.set_text_color(*self.muted_text_color)
   628          self.cell(self.epw / 2, 10, f"{self.data.number}", align=Align.L)
   629          self.cell(self.epw / 2, 10, f"Page {page} of {pages}", align=Align.R)
```

- **A ocorrência** `polar/invoice/generator.py@22567-22610` (linhas 627, `method_call_observed`): `self.set_text_color(*self.muted_text_color)`. `self.set_text_color(…)`: o método `set_text_color`. [verificado]
- **O dono** no grafo do recorte: `InvoiceGenerator._render_page_footer` (method) [verificado].
- **Em volta** (leitura do texto): `def _render_page_footer(self, page: int, pages: int) -> None:` (:624) ⊂ `class InvoiceGenerator(FPDF):` (:285).
- **O receptor:** `self`, em `InvoiceGenerator._render_page_footer` (`polar/invoice/generator.py:624`) [verificado].
- **A classe e as bases:** `class InvoiceGenerator(FPDF)` (`polar/invoice/generator.py:285`), com `from fpdf import FPDF` (`:15`). Nem ela nem as subclasses `CreditNoteGenerator` e `ReceiptGenerator` definem `set_text_color`; não há nenhum no `server/` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: fpdf.fpdf.FPDF.set_text_color (`fpdf.fpdf.FPDF.set_text_color`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** alguma classe do projeto sobrescreve? Não: roda o do `FPDF`, de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fpdf: FPDF.set_text_color"}`, certeza `alta`. InvoiceGenerator herda de FPDF (polar/invoice/generator.py:285, import em :15); set_text_color é do fpdf, e nenhuma classe do projeto o define. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 24. PL-119 · E5 · `tests/order/test_service.py:676` · fonte obrigatório (mypy sem alvo)

```text
   668              billing_address=Address.model_validate(set_address),
   669          )
   670  
   671          updated_order = await order_service.update(
   672              session,
   673              order,
   674              OrderUpdate(
   675                  billing_name=None,
>  676                  billing_address=AddressInput.model_validate(address_update),
   677              ),
   678          )
```

- **A ocorrência** `tests/order/test_service.py@22408-22451` (linhas 676, `method_call_observed`): `AddressInput.model_validate(address_update)`. `AddressInput.model_validate(…)`: o método `model_validate`, chamado pela classe. [verificado]
- **O dono** no grafo do recorte: `TestUpdate.test_unlocked_field_update` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_unlocked_field_update( self, set_address: AddressDict, address_update: AddressDict, save_fixture: SaveFix` (:657) ⊂ `class TestUpdate:` (:546).
- **O receptor:** a classe `AddressInput`, por `from polar.kit.address import AddressInput` (`tests/order/test_service.py:51`) [verificado].
- **A classe e as bases:** `class AddressInput(Address)` (`polar/kit/address.py:350`), `class Address(BaseModel)` (`:242`). Não há nenhum `def model_validate` em `polar/`, `tests/` e `scripts/` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável"); decide o fonte.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** alguma classe do projeto sobrescreve? Não: roda o do `BaseModel`, de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"pydantic: BaseModel.model_validate"}`, certeza `alta`. AddressInput (polar/kit/address.py:350) herda de Address e de BaseModel; model_validate é do pydantic, e o projeto não o sobrescreve. O mypy não dá alvo. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 25. PL-120 · E5 · `tests/order/test_endpoints.py:1180` · fonte obrigatório (Librarian e mypy discordam)

```text
  1172                  "organization_id": str(off_session_organization.id),
  1173                  "external_customer_id": customer_external_id.external_id,
  1174                  "external_product_id": "topup",
  1175              },
  1176          )
  1177  
  1178          assert response.status_code == 422
  1179          assert {
> 1180              (error["type"], tuple(error["loc"])) for error in response.json()["detail"]
  1181          } >= {("missing", ("body", "customer_id")), ("missing", ("body", "product_id"))}
  1182  
```

- **A ocorrência** `tests/order/test_endpoints.py@39481-39496` (linhas 1180, `method_call_observed`): `response.json()`. `response.json()`: o método `json`. [verificado]
- **O dono** no grafo do recorte: `TestCreateOrder.test_external_ids_before_2027_01` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_external_ids_before_2027_01( self, client: AsyncClient, user_organization: UserOrganization, off_session_` (:1162) ⊂ `class TestCreateOrder:` (:917).
- **O receptor:** `response = await client.post(…)` (`tests/order/test_endpoints.py:1169`), a resposta do cliente HTTP do teste. O `client` é um `IsolatedSessionTestClient` (`tests/fixtures/base.py:16`), cujo `request` (`:34-38`) devolve o `httpx2.Response` do `super().request(…)` [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: httpx2._models.Response.json (`httpx2._models.Response.json`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"httpx2: Response.json"}`, certeza `alta`. response é um httpx2.Response, devolvido pelo request do IsolatedSessionTestClient (tests/fixtures/base.py:34-38) (tests/order/test_endpoints.py:1169); json é do httpx2. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 26. PL-176 · E9 · `polar/invoice/_renderer_bootstrap.py:12` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
     4  from importlib import import_module
     5  from pathlib import Path
     6  
     7  from .renderer import build_renderer_env
     8  
     9  renderer_env = build_renderer_env()
    10  os.environ.clear()
    11  os.environ.update(renderer_env)
>   12  os.chdir(Path(__file__).resolve().parents[2])
    13  
    14  import_module("polar.invoice.render")
```

- **A ocorrência** `polar/invoice/_renderer_bootstrap.py@305-329` (linhas 12, `method_call_observed`): `Path(__file__).resolve()`. `Path(__file__).resolve()`: o método `resolve` (o `Path(…)` é outra chamada). [verificado]
- **O dono** no grafo do recorte: `polar.invoice._renderer_bootstrap` (module) [verificado].
- **O receptor:** `Path(__file__)`, com `from pathlib import Path` (`polar/invoice/_renderer_bootstrap.py:5`) [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: pathlib.Path.resolve (`pathlib.Path.resolve`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** tracejada `homonym` RECEIVER_TYPE_NOT_WRITTEN → DisputeCaseService.resolve (polar/dispute/dispute_case.py:336); CatalogService.resolve (polar/catalog/service.py:580) — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G2b) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora. Das 47 (G2b): no inteiro aparecem dois homônimos errados, `DisputeCaseService.resolve` e `CatalogService.resolve`, e sai tracejada. **Com a verdade de fora, a conta dá `sem_candidato` no recorte e `candidatos_falsos` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"pathlib: Path.resolve"}`, certeza `alta`. Path vem do pathlib (polar/invoice/_renderer_bootstrap.py:5); resolve é do Python. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **candidatos_falsos** no inteiro (**seria artefato do recorte**, RD-226).

### 27. PL-177 · E9 · `polar/order/repository.py:599` · fonte obrigatório (Librarian e mypy discordam)

```text
   591          self, *, product_load: "_AbstractLoad | None" = None
   592      ) -> Options:
   593          return (
   594              joinedload(Order.customer),
   595              joinedload(Order.organization),
   596              joinedload(Order.discount),
   597              product_load if product_load else joinedload(Order.product),
   598              joinedload(Order.subscription).joinedload(Subscription.customer),
>  599              selectinload(Order.items)
|  600              .joinedload(OrderItem.product_price)
|  601              .joinedload(ProductPrice.product),
   602          )
   603  
```

- **A ocorrência** `polar/order/repository.py@22302-22424` (linhas 599–601, `method_call_observed`): `selectinload(Order.items) .joinedload(OrderItem.product_price) .joinedload(ProductPrice.product)`. `selectinload(…).joinedload(…).joinedload(…)`: o último método da cadeia, `joinedload`. [verificado]
- **O dono** no grafo do recorte: `OrderRepository.get_eager_options` (method) [verificado].
- **Em volta** (leitura do texto): `def get_eager_options( self, *, product_load: "_AbstractLoad \| None" = None ) -> Options:` (:590) ⊂ `class OrderRepository( RepositorySortingMixin[Order, OrderSortProperty], RepositorySoftDeletionIDMixin[Order, UUID], Rep` (:88).
- **O receptor:** o resultado de `selectinload(…).joinedload(…)`, com `selectinload` importado de `sqlalchemy.orm` (`polar/order/repository.py:19`): uma opção de carga do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm.strategy_options._AbstractLoad.joinedload (`sqlalchemy.orm.strategy_options._AbstractLoad.joinedload`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.strategy_options._AbstractLoad.joinedload"}`, certeza `alta`. selectinload vem do sqlalchemy (polar/order/repository.py:19); joinedload é da opção de carga do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 28. PL-178 · E9 · `polar/worker/_runner.py:122` · fonte obrigatório (Librarian e mypy discordam)

```text
   114  
   115  def compute_retry_backoff(
   116      actor_name: str, receive_count: int, exception: BaseException | None = None
   117  ) -> int:
   118      """Seconds to delay the next redelivery, mirroring Dramatiq's Retries middleware."""
   119      max_backoff_seconds = math.ceil(DEFAULT_MAX_BACKOFF / 1000)
   120      if isinstance(exception, Retry) and exception.delay is not None:
   121          return min(math.ceil(exception.delay / 1000), max_backoff_seconds)
>  122      actor = dramatiq.get_broker().get_actor(actor_name)
   123      min_backoff = actor.options.get(
   124          "min_backoff", settings.WORKER_MIN_BACKOFF_MILLISECONDS
```

- **A ocorrência** `polar/worker/_runner.py@4573-4616` (linhas 122, `method_call_observed`): `dramatiq.get_broker().get_actor(actor_name)`. `dramatiq.get_broker().get_actor(actor_name)`: o último método da cadeia, `get_actor`. [verificado]
- **O dono** no grafo do recorte: `compute_retry_backoff` (function) [verificado].
- **Em volta** (leitura do texto): `def compute_retry_backoff( actor_name: str, receive_count: int, exception: BaseException \| None = None ) -> int:` (:115).
- **O receptor:** `dramatiq.get_broker()`, com `import dramatiq` (`polar/worker/_runner.py:11`): o broker real é um `RoutingRedisBroker` do projeto (`polar/worker/_broker.py:184`, criado em `:287` e registrado em `polar/worker/__init__.py:69`) [verificado].
- **A classe e as bases:** `class RoutingRedisBroker(RedisBroker)` (`polar/worker/_broker.py:184`) só sobrescreve o `enqueue` (`:193`): roda o `get_actor` do dramatiq, que está em `Broker` (`dramatiq/broker.py:246`, no `venv-polar`) [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: dramatiq.broker.Broker.get_actor (`dramatiq.broker.Broker.get_actor`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** a subclasse do projeto sobrescreve o `get_actor`? Não: roda o do dramatiq, de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"dramatiq: Broker.get_actor"}`, certeza `alta`. dramatiq.get_broker() devolve um RoutingRedisBroker (polar/worker/_broker.py:184), subclasse do projeto que só sobrescreve enqueue; roda o get_actor do dramatiq. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 29. PL-179 · E9 · `polar/subscription/tasks.py:202` · fonte obrigatório (Librarian e mypy discordam)

```text
   194  async def subscription_update_meters(
   195      subscription_id: Annotated[uuid.UUID, LoggableField],
   196  ) -> None:
   197      session = SQLAlchemyMiddleware.get()
   198      repository = SubscriptionRepository.from_session(session)
   199      subscription = await repository.get_by_id(
   200          subscription_id,
   201          options=(
>  202              selectinload(Subscription.meters).joinedload(SubscriptionMeter.meter),
   203              joinedload(Subscription.customer),
   204              joinedload(Subscription.organization),
```

- **A ocorrência** `polar/subscription/tasks.py@7331-7400` (linhas 202, `method_call_observed`): `selectinload(Subscription.meters).joinedload(SubscriptionMeter.meter)`. `selectinload(…).joinedload(…)`: o último método da cadeia, `joinedload`. [verificado]
- **O dono** no grafo do recorte: `subscription_update_meters` (function) [verificado].
- **Em volta** (leitura do texto): `async def subscription_update_meters( subscription_id: Annotated[uuid.UUID, LoggableField], ) -> None:` (:194).
- **O receptor:** o resultado de `selectinload(…)`, com `selectinload` importado de `sqlalchemy.orm` (`polar/subscription/tasks.py:7`): uma opção de carga do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm.strategy_options._AbstractLoad.joinedload (`sqlalchemy.orm.strategy_options._AbstractLoad.joinedload`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.strategy_options._AbstractLoad.joinedload"}`, certeza `alta`. selectinload vem do sqlalchemy (polar/subscription/tasks.py:7); joinedload é da opção de carga do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 30. PL-180 · E9 · `polar/subscription/repository.py:717` · fonte obrigatório (Librarian e mypy discordam)

```text
   709          return await self.get_one_or_none(statement)
   710  
   711      def get_eager_options(
   712          self, *, product_load: "_AbstractLoad | None" = None
   713      ) -> Options:
   714          if product_load is None:
   715              product_load = joinedload(Subscription.product)
   716          return (
>  717              joinedload(Subscription.customer).joinedload(Customer.organization),
   718              joinedload(Subscription.organization),
   719              product_load.options(
```

- **A ocorrência** `polar/subscription/repository.py@26683-26750` (linhas 717, `method_call_observed`): `joinedload(Subscription.customer).joinedload(Customer.organization)`. `joinedload(…).joinedload(…)`: o último método da cadeia, `joinedload`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionRepository.get_eager_options` (method) [verificado].
- **Em volta** (leitura do texto): `def get_eager_options( self, *, product_load: "_AbstractLoad \| None" = None ) -> Options:` (:711) ⊂ `class SubscriptionRepository( RepositorySortingMixin[Subscription, SubscriptionSortProperty], RepositorySoftDeletionIDMi` (:104).
- **O receptor:** o resultado de `joinedload(…)`, com `joinedload` importado de `sqlalchemy.orm` (`sqlalchemy.orm.strategy_options`) (`polar/subscription/repository.py:22`): uma opção de carga do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm.strategy_options._AbstractLoad.joinedload (`sqlalchemy.orm.strategy_options._AbstractLoad.joinedload`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.strategy_options._AbstractLoad.joinedload"}`, certeza `alta`. joinedload vem do sqlalchemy (polar/subscription/repository.py:22); joinedload é da opção de carga do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 31. PL-181 · E9 · `polar/subscription/service.py:745` · fonte obrigatório (Librarian e mypy discordam)

```text
   737                  )
   738  
   739          if metadata is not None:
   740              statement = apply_metadata_clause(Subscription, statement, metadata)
   741  
   742          statement = repository.apply_sorting(statement, sorting)
   743  
   744          statement = statement.options(
>  745              contains_eager(Subscription.product).options(
|  746                  undefer(Product.is_deletable),
|  747                  selectinload(Product.product_medias),
|  748                  selectinload(Product.attached_custom_fields),
|  749              ),
   750              contains_eager(Subscription.discount).options(
   751                  selectinload(Discount.organization),
```

- **A ocorrência** `polar/subscription/service.py@26840-27066` (linhas 745–749, `method_call_observed`): `contains_eager(Subscription.product).options( undefer(Product.is_deletable), selectinload(Product.product_medias), selectinload(Product.attached_custom_fields), )`. `contains_eager(…).options(…)`: o último método da cadeia, `options`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService.list` (method) [verificado].
- **Em volta** (leitura do texto): `async def list( self, session: AsyncReadSession, auth_subject: AuthSubject[User \| Organization], *, organization_id: Seq` (:637) ⊂ `class SubscriptionService:` (:636).
- **O receptor:** o resultado de `contains_eager(…)`, com `contains_eager` importado de `sqlalchemy.orm` (`polar/subscription/service.py:15`): uma opção de carga do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm.strategy_options._AbstractLoad.options (`sqlalchemy.orm.strategy_options._AbstractLoad.options`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.strategy_options._AbstractLoad.options"}`, certeza `alta`. contains_eager vem do sqlalchemy (polar/subscription/service.py:15); options é da opção de carga do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.
- **CORREÇÃO DO USUÁRIO** (vale no lugar da proposta): `{"externo":"sqlalchemy: orm.strategy_options.Load.options"}`. contains_eager (polar/subscription/service.py:745) devolve um Load; o _AbstractLoad.options só levanta NotImplementedError (sqlalchemy/orm/strategy_options.py:876-883, no venv-polar), e roda o Load.options (:1194-1195). O mypy dá a declaração abstrata da base. → categoria pelo portão: **sem_candidato** (recorte), **sem_candidato** (inteiro).

### 32. PL-182 · E9 · `polar/order/repository.py:624` · fonte obrigatório (Librarian e mypy discordam)

```text
   616              contains_eager(Order.discount).options(
   617                  selectinload(Discount.organization),
   618                  raiseload(Discount.discount_products),
   619              ),
   620              joinedload(Order.subscription).options(
   621                  joinedload(Subscription.customer),
   622                  raiseload(Subscription.discount),
   623              ),
>  624              selectinload(Order.items)
|  625              .joinedload(OrderItem.product_price)
|  626              .joinedload(ProductPrice.product)
   627              .options(*skip_product_collections),
   628          )
```

- **A ocorrência** `polar/order/repository.py@23316-23438` (linhas 624–626, `method_call_observed`): `selectinload(Order.items) .joinedload(OrderItem.product_price) .joinedload(ProductPrice.product)`. `selectinload(…).joinedload(…).joinedload(…)`: o último método da cadeia, `joinedload`. [verificado]
- **O dono** no grafo do recorte: `OrderRepository.get_list_eager_options` (method) [verificado].
- **Em volta** (leitura do texto): `def get_list_eager_options(self) -> Options:` (:604) ⊂ `class OrderRepository( RepositorySortingMixin[Order, OrderSortProperty], RepositorySoftDeletionIDMixin[Order, UUID], Rep` (:88).
- **O receptor:** o resultado de `selectinload(…).joinedload(…)`, com `selectinload` importado de `sqlalchemy.orm` (`polar/order/repository.py:19`): uma opção de carga do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm.strategy_options._AbstractLoad.joinedload (`sqlalchemy.orm.strategy_options._AbstractLoad.joinedload`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.strategy_options._AbstractLoad.joinedload"}`, certeza `alta`. selectinload vem do sqlalchemy (polar/order/repository.py:19); joinedload é da opção de carga do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 33. PL-183 · E9 · `polar/subscription/repository.py:1111` · fonte obrigatório (Librarian e mypy discordam)

```text
  1103                  Subscription.billable,
  1104                  Subscription.customer_id == sa.any_(customer_ids_parameter),
  1105              )
  1106              # In case customer has several subscriptions, take the earliest one
  1107              .distinct(Subscription.customer_id)
  1108              .order_by(Subscription.customer_id, Subscription.started_at.asc())
  1109              .options(
  1110                  contains_eager(SubscriptionProductPrice.product_price),
> 1111                  contains_eager(SubscriptionProductPrice.subscription).options(
| 1112                      joinedload(Subscription.customer).raiseload(Customer.owner),
| 1113                      raiseload(Subscription.subscription_product_prices),
| 1114                      raiseload(Subscription.meters),
| 1115                  ),
  1116              )
  1117          )
```

- **A ocorrência** `polar/subscription/repository.py@42809-43099` (linhas 1111–1115, `method_call_observed`): `contains_eager(SubscriptionProductPrice.subscription).options( joinedload(Subscription.customer).raiseload(Customer.owner), raiseload(Subscription.subscription_product_prices), raiseload(Subscription.meters), )`. `contains_eager(…).options(…)`: o último método da cadeia, `options`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionProductPriceRepository._get_direct_subscription_prices` (method) [verificado].
- **Em volta** (leitura do texto): `async def _get_direct_subscription_prices( self, customer_ids: Sequence[UUID], meter_id: UUID ) -> dict[UUID, CustomerSu` (:1081) ⊂ `class SubscriptionProductPriceRepository( RepositorySoftDeletionIDMixin[SubscriptionProductPrice, UUID], RepositorySoftD` (:1028).
- **O receptor:** o resultado de `contains_eager(…)`, com `contains_eager` importado de `sqlalchemy.orm` (`polar/subscription/repository.py:20`): uma opção de carga do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm.strategy_options._AbstractLoad.options (`sqlalchemy.orm.strategy_options._AbstractLoad.options`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.strategy_options._AbstractLoad.options"}`, certeza `alta`. contains_eager vem do sqlalchemy (polar/subscription/repository.py:20); options é da opção de carga do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.
- **CORREÇÃO DO USUÁRIO** (vale no lugar da proposta): `{"externo":"sqlalchemy: orm.strategy_options.Load.options"}`. contains_eager (polar/subscription/repository.py:1111) devolve um Load; o _AbstractLoad.options só levanta NotImplementedError (sqlalchemy/orm/strategy_options.py:876-883, no venv-polar), e roda o Load.options (:1194-1195). O mypy dá a declaração abstrata da base. → categoria pelo portão: **sem_candidato** (recorte), **sem_candidato** (inteiro).

### 34. PL-184 · E9 · `polar/subscription/repository.py:1112` · fonte obrigatório (Librarian e mypy discordam)

```text
  1104                  Subscription.customer_id == sa.any_(customer_ids_parameter),
  1105              )
  1106              # In case customer has several subscriptions, take the earliest one
  1107              .distinct(Subscription.customer_id)
  1108              .order_by(Subscription.customer_id, Subscription.started_at.asc())
  1109              .options(
  1110                  contains_eager(SubscriptionProductPrice.product_price),
  1111                  contains_eager(SubscriptionProductPrice.subscription).options(
> 1112                      joinedload(Subscription.customer).raiseload(Customer.owner),
  1113                      raiseload(Subscription.subscription_product_prices),
  1114                      raiseload(Subscription.meters),
```

- **A ocorrência** `polar/subscription/repository.py@42893-42952` (linhas 1112, `method_call_observed`): `joinedload(Subscription.customer).raiseload(Customer.owner)`. `joinedload(…).raiseload(…)`: o último método da cadeia, `raiseload`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionProductPriceRepository._get_direct_subscription_prices` (method) [verificado].
- **Em volta** (leitura do texto): `async def _get_direct_subscription_prices( self, customer_ids: Sequence[UUID], meter_id: UUID ) -> dict[UUID, CustomerSu` (:1081) ⊂ `class SubscriptionProductPriceRepository( RepositorySoftDeletionIDMixin[SubscriptionProductPrice, UUID], RepositorySoftD` (:1028).
- **O receptor:** o resultado de `joinedload(…)`, com `joinedload` importado de `sqlalchemy.orm` (`sqlalchemy.orm.strategy_options`) (`polar/subscription/repository.py:22`): uma opção de carga do SQLAlchemy [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.orm.strategy_options._AbstractLoad.raiseload (`sqlalchemy.orm.strategy_options._AbstractLoad.raiseload`). O mypy dá o alvo de fora; o fonte lhe dá razão. A discordância é só esta: o Librarian diz que não sabe.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá lacuna: nenhuma declaração do projeto com esse nome cabe aqui. Ele não afirma que o alvo é de fora, e a conta dá `sem_candidato`.
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.strategy_options._AbstractLoad.raiseload"}`, certeza `alta`. joinedload vem do sqlalchemy (polar/subscription/repository.py:22); raiseload é da opção de carga do SQLAlchemy. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 35. PL-185 · E9 · `polar/kit/encryption.py:167` · fonte obrigatório (Librarian e mypy discordam)

```text
   159          self.encrypted_value = encrypted_value
   160          self.context = dict(context)
   161  
   162      @staticmethod
   163      def _seal(
   164          data_key: bytes, wrapped: bytes, plaintext: str, context: dict[str, str]
   165      ) -> str:
   166          nonce = os.urandom(NONCE_SIZE)
>  167          ciphertext = AESGCM(data_key).encrypt(
|  168              nonce, plaintext.encode("utf-8"), _encode_context(context)
|  169          )
   170          return ".".join(
   171              (VERSION, _b64encode(wrapped), _b64encode(nonce), _b64encode(ciphertext))
```

- **A ocorrência** `polar/kit/encryption.py@6410-6518` (linhas 167–169, `method_call_observed`): `AESGCM(data_key).encrypt( nonce, plaintext.encode("utf-8"), _encode_context(context) )`. `AESGCM(data_key).encrypt(…)`: o método `encrypt` (o `AESGCM(…)` é outra chamada). [verificado]
- **O dono** no grafo do recorte: `EncryptedString._seal` (method) [verificado].
- **Em volta** (leitura do texto): `def _seal( data_key: bytes, wrapped: bytes, plaintext: str, context: dict[str, str] ) -> str:` (:163) ⊂ `class EncryptedString:` (:151).
- **O receptor:** `AESGCM(data_key)`, com `from cryptography.hazmat.primitives.ciphers.aead import AESGCM` (`polar/kit/encryption.py:24`) [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → EncryptedString.encrypt (polar/kit/encryption.py:174) [method] [verificado, no grafo].
- **O mypy:** externo: cryptography.hazmat.bindings._rust.openssl.aead.AESGCM.encrypt (`cryptography.hazmat.bindings._rust.openssl.aead.AESGCM.encrypt`). O mypy dá o `encrypt` do `cryptography` e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → EncryptedString.encrypt (polar/kit/encryption.py:174) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada para `EncryptedString.encrypt` (`polar/kit/encryption.py:174`), o único `encrypt` do projeto e da própria classe em volta, mas o objeto é um `AESGCM`: a candidata está errada, e a conta dá `candidatos_falsos` [verificado].
- **A pergunta que decide:** o receptor é do projeto? Não: o método é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"cryptography: AESGCM.encrypt"}`, certeza `alta`. AESGCM vem do cryptography (polar/kit/encryption.py:24); encrypt é dele. A candidata EncryptedString.encrypt (:174) não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.
