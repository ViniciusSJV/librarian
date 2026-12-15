# Passo 5f, lote 3: E3 e E4 (40 chamadas)

**Sessão de validação do passo 5f, Parada 3** (14/12/2026; spec-05f, itens 1 a 3; RD-226, RD-231). O fonte é o clone do Polar inteiro em `C:\Users\beatl\librarian-gabaritos\polar\server\` (`d15f7e7`, limpo; conferido no começo da parada). As respostas: o recorte (run `20261210-054244`, grafo e medidor `passo-05e\final3\pd2.jsonl`), o inteiro (run `20261210-060311`, medidor `final3\pt.jsonl`, o local do alvo pelo id, RD-226), o mypy 2.4.1 (o registro do 5e) e a resposta da API (`api-201-v2.json`: a lista, a relação e o `candidates`). Gerado por `dados/monta-lote.js` a partir de `dados/extrai.js` e `dados/notas-lote-3.json`. As linhas dos imports são as do nome, com o `vinculo.js` corrigido na Parada 2.

**E3** (20) e **E4** (20): as tracejadas. Pesam as perguntas 3 (o tipo do receptor, com o `isinstance` e o `assert`) e 5 (alguma subclasse sobrescreve). Numa tracejada, a conta dá `ambigua` se a verdade está entre as candidatas, e `candidatos_falsos` se não está (`tools/precisao/portao.js:75-78`); o `link_falso` não acontece aqui. **N** marca as 3 `SQLAlchemyMiddleware.get()` do arquivo não lido (RD-227).

**A linha do alvo** é a que o portão mostra (`show`, `tools/precisao/portao.js:28`): a do `start_line` da declaração, a do decorador num método decorado.

**Fonte obrigatório** (RD-231): 31 de 40, marcadas com **F** e listadas primeiro (o porquê na coluna "obrig."). As outras 9 podem ser conferidas sobre a tabela. **N** marca as que tocam um arquivo que o leitor de Python não entende (RD-227).

As duas últimas colunas são suas: **verdade** (`ok`, ou a correção: o alvo como `Rótulo (caminho:linha)`, `externo: …` ou `ambígua: …`) e **como conferiu** (`fonte` ou `tabela`). A coluna "proposta" é do agente: **PROPOSTA**, não verdade (DEC-22).

| # | id | obrig. | ARQUIVO:linha | texto | Librarian (recorte) | mypy | inteiro | proposta | verdade | como conferiu |
|---:|---|---|---|---|---|---|---|---|---|---|
| 1 | PL-056 | **F** (das 47; Librarian e mypy discordam) | `tests/subscription/test_service.py:7385` | `session.flush()` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.flush (polar/worker/_enqueue.py:106) | externo: sqlalchemy.ext.asyncio.session.AsyncSession.flush | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: sqlalchemy: ext.asyncio.AsyncSession.flush (alta) | ok | fonte |
| 2 | PL-058 | **F** (Librarian e mypy discordam) | `polar/subscription/repository.py:932` | `BenefitGrant.deleted_at.is_(None)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CustomerComparator.is_ (polar/models/event.py:71) | externo: sqlalchemy.sql.elements.SQLCoreOperations.is_ | igual | PROPOSTA: externo: sqlalchemy: ColumnOperators.is_ (alta) | ok | fonte |
| 3 | PL-059 | **F** (das 47; Librarian e mypy discordam) | `tests/subscription/test_service.py:10298` | `session.flush()` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.flush (polar/worker/_enqueue.py:106) | externo: sqlalchemy.ext.asyncio.session.AsyncSession.flush | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: sqlalchemy: ext.asyncio.AsyncSession.flush (alta) | ok | fonte |
| 4 | PL-060 | **F** (Librarian e mypy discordam) | `polar/receipt/generator.py:67` | `items.append(InvoiceHeadingItem(label="Date paid", value=self.paid_at)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) | externo: builtins.list.append | igual | PROPOSTA: externo: builtins: list.append (alta) | ok | fonte |
| 5 | PL-061 | **F** (Librarian e mypy discordam) | `polar/invoice/service.py:147` | `items.append( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) | externo: builtins.list.append | igual | PROPOSTA: externo: builtins: list.append (alta) | ok | fonte |
| 6 | PL-062 | **F** (Librarian e mypy discordam) | `polar/billing_interval/service.py:268` | `usages.append(IntervalUsage(interval, tuple(groups)))` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) | externo: builtins.list.append | igual | PROPOSTA: externo: builtins: list.append (alta) | ok | fonte |
| 7 | PL-065 | **F** (Librarian e mypy discordam) | `tests/subscription/test_service.py:10478` | `product.prices.append(seat_price)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) | externo: builtins.list.append | igual | PROPOSTA: externo: sqlalchemy: orm.collections.InstrumentedList.append (list) (alta) | ok | fonte |
| 8 | PL-066 | **F** (Librarian e mypy discordam) | `polar/kit/pagination.py:165` | `param_names.append(display_as_type(param))` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) | externo: builtins.list.append | igual | PROPOSTA: externo: builtins: list.append (alta) | ok | fonte |
| 9 | PL-069 | **F** (Librarian e mypy discordam) | `polar/subscription/service.py:966` | `subscription_product_prices.append( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) | externo: builtins.list.append | igual | PROPOSTA: externo: builtins: list.append (alta) | ok | fonte |
| 10 | PL-070 | **F** (Librarian e mypy discordam) | `tests/billing_interval/test_service_usage_windows.py:60` | `subscriptions.append(subscription)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) | externo: builtins.list.append | igual | PROPOSTA: externo: builtins: list.append (alta) | ok | fonte |
| 11 | PL-071 | **F** (Librarian e mypy discordam) | `polar/subscription/repository.py:152` | `SubscriptionUpdate.applied_at.is_(None)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CustomerComparator.is_ (polar/models/event.py:71) | externo: sqlalchemy.sql.elements.SQLCoreOperations.is_ | igual | PROPOSTA: externo: sqlalchemy: ColumnOperators.is_ (alta) | ok | fonte |
| 12 | PL-072 | **F** (Librarian e mypy discordam) | `polar/kit/pagination.py:87` | `results.append(queried_data[0])` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) | externo: builtins.list.append | igual | PROPOSTA: externo: builtins: list.append (alta) | ok | fonte |
| 13 | PL-073 | **F** (Librarian e mypy discordam) | `polar/billing_interval/service.py:237` | `groups_by_interval[interval.id].append((key, group_totals, generations` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) | externo: builtins.list.append | igual | PROPOSTA: externo: builtins: list.append (alta) | ok | fonte |
| 14 | PL-074 | **F** (Librarian e mypy discordam) | `polar/order/repository.py:540` | `Payment.deleted_at.is_(None)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CustomerComparator.is_ (polar/models/event.py:71) | externo: sqlalchemy.sql.elements.SQLCoreOperations.is_ | igual | PROPOSTA: externo: sqlalchemy: ColumnOperators.is_ (alta) | ok | fonte |
| 15 | PL-076 | **F** (das 47; mypy sem alvo) | `polar/worker/_sqs.py:197` | `data.get("kwargs", {})` | tracejada `homonym` RECEIVER_TYPE_NOT_WRITTEN → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | sem alvo (any) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 16 | PL-077 | **F** (das 47; Librarian e mypy discordam) | `polar/models/user.py:273` | `self.meta.get("signup", {})` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: builtins.dict.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 17 | PL-078 | **F** (Librarian e mypy discordam) | `polar/kit/repository/base.py:359` | `self.get_one_or_none(statement)` | tracejada `homonym` SAME_NAME_CANDIDATES → RepositoryBase.get_one_or_none (polar/kit/repository/base.py:123) | RepositoryProtocol.get_one_or_none (polar/kit/repository/base.py:88) | igual | PROPOSTA: alvo: RepositoryBase.get_one_or_none (polar/kit/repository/base.py:123) (alta) | ok | fonte |
| 18 | PL-079 | **F** (das 47; Librarian e mypy discordam) | `polar/models/custom_field.py:217` | `self.properties.get("ge")` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: typing.Mapping.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 19 | PL-080 | **F** (das 47; mypy sem alvo) **N** | `polar/order/tasks.py:146` | `SQLAlchemyMiddleware.get()` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | sem alvo (variavel) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: SQLAlchemyMiddleware.get (polar/worker/_sqlalchemy.py:106) (alta) | ok | fonte |
| 20 | PL-081 | **F** (das 47; Librarian e mypy discordam) | `polar/worker/aws_lambda.py:51` | `event.get("Records", [])` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: builtins.dict.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 21 | PL-083 | **F** (das 47; Librarian e mypy discordam) | `polar/models/organization.py:809` | `self.feature_settings.get("disputes_enabled", False)` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: builtins.dict.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 22 | PL-084 | **F** (das 47; mypy sem alvo) **N** | `polar/subscription/tasks.py:318` | `SQLAlchemyMiddleware.get()` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | sem alvo (variavel) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: SQLAlchemyMiddleware.get (polar/worker/_sqlalchemy.py:106) (alta) | ok | fonte |
| 23 | PL-085 | **F** (das 47; Librarian e mypy discordam) | `polar/models/dispute.py:181` | `self.order.organization.feature_settings.get( ` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: builtins.dict.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 24 | PL-087 | **F** (das 47; Librarian e mypy discordam) | `polar/worker/sqs.py:52` | `response.get("Messages", [])` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: typing.Mapping.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 25 | PL-088 | **F** (das 47; Librarian e mypy discordam) | `tests/subscription/test_endpoints.py:210` | `client.get( ` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: httpx2._client.AsyncClient.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: httpx2: AsyncClient.get (alta) | ok | fonte |
| 26 | PL-089 | **F** (Librarian e mypy discordam) | `polar/kit/crypto.py:36` | `token.encode("ascii")` | tracejada `homonym` SAME_NAME_CANDIDATES → JSONEncoder.encode (polar/worker/_encoder.py:18) | externo: builtins.str.encode | igual | PROPOSTA: externo: builtins: str.encode (alta) | ok | fonte |
| 27 | PL-090 | **F** (das 47; Librarian e mypy discordam) | `polar/models/merchant_migration.py:184` | `self.source_credentials.get("store_id")` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: builtins.dict.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 28 | PL-091 | **F** (das 47; Librarian e mypy discordam) | `tests/order/test_endpoints.py:105` | `client.get("/v1/orders/")` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: httpx2._client.AsyncClient.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: httpx2: AsyncClient.get (alta) | ok | fonte |
| 29 | PL-092 | **F** (das 47; mypy sem alvo) **N** | `polar/order/tasks.py:531` | `SQLAlchemyMiddleware.get()` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | sem alvo (variavel) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: SQLAlchemyMiddleware.get (polar/worker/_sqlalchemy.py:106) (alta) | ok | fonte |
| 30 | PL-093 | **F** (das 47; Librarian e mypy discordam) | `polar/models/custom_field.py:191` | `self.properties.get("ge")` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: typing.Mapping.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 31 | PL-094 | **F** (das 47; Librarian e mypy discordam) | `polar/models/member.py:97` | `self._oauth_accounts.get(account_key)` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.get (polar/subscription/service.py:763); ResourceServiceReader.get (polar/kit/services.py:19); JobQueueManager.get (polar/worker/_enqueue.py:380); RedisMiddleware.get (polar/worker/_redis.py:33); HTTPXMiddleware.get (polar/worker/_httpx.py:38) | externo: builtins.dict.get | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: externo: builtins: dict.get (alta) | ok | fonte |
| 32 | PL-057 | — | `tests/invoice/test_render.py:32` | `CountryAlpha2` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CountryAlpha2 (polar/kit/address.py:49) | CountryAlpha2 (polar/kit/address.py:49) | igual | PROPOSTA: externo: enum: EnumType.__call__ sobre a StrEnum montada em CountryAlpha2 (polar/kit/address.py:55; Annotated) (alta) | ok | fonte |
| 33 | PL-063 | — | `tests/order/test_service.py:5911` | `payment_method.set_deleted_at()` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → TimestampedModel.set_deleted_at (polar/kit/db/models/base.py:67) | TimestampedModel.set_deleted_at (polar/kit/db/models/base.py:67) | igual | PROPOSTA: alvo: TimestampedModel.set_deleted_at (polar/kit/db/models/base.py:67) (alta) | ok | fonte |
| 34 | PL-064 | — | `tests/order/test_service.py:2141` | `CountryAlpha2` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CountryAlpha2 (polar/kit/address.py:49) | CountryAlpha2 (polar/kit/address.py:49) | igual | PROPOSTA: externo: enum: EnumType.__call__ sobre a StrEnum montada em CountryAlpha2 (polar/kit/address.py:55; Annotated) (alta) | ok | fonte |
| 35 | PL-067 | — | `tests/order/test_service.py:1836` | `CountryAlpha2` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CountryAlpha2 (polar/kit/address.py:49) | CountryAlpha2 (polar/kit/address.py:49) | igual | PROPOSTA: externo: enum: EnumType.__call__ sobre a StrEnum montada em CountryAlpha2 (polar/kit/address.py:55; Annotated) (alta) | ok | fonte |
| 36 | PL-068 | — | `tests/subscription/test_service_units.py:523` | `pending.apply_update()` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionUpdate.apply_update (polar/models/subscription_update.py:131) | SubscriptionUpdate.apply_update (polar/models/subscription_update.py:131) | igual | PROPOSTA: alvo: SubscriptionUpdate.apply_update (polar/models/subscription_update.py:131) (alta) | ok | tabela |
| 37 | PL-075 | — | `polar/models/user.py:124` | `self.refresh_token_encrypted.decrypt(id=str(self.id))` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → EncryptedString.decrypt (polar/kit/encryption.py:208) | EncryptedString.decrypt (polar/kit/encryption.py:208) | igual | PROPOSTA: alvo: EncryptedString.decrypt (polar/kit/encryption.py:208) (alta) | ok | tabela |
| 38 | PL-082 | — | `polar/invoice/generator.py:658` | `self.set_metadata()` | tracejada `homonym` DISPATCH_BODIES → InvoiceGenerator.set_metadata (polar/invoice/generator.py:871); CreditNoteGenerator.set_metadata (polar/credit_note/generator.py:137); ReceiptGenerator.set_metadata (polar/receipt/generator.py:286) | InvoiceGenerator.set_metadata (polar/invoice/generator.py:871) | igual | PROPOSTA: ambígua: InvoiceGenerator.set_metadata (polar/invoice/generator.py:871); CreditNoteGenerator.set_metadata (polar/credit_note/generator.py:137); ReceiptGenerator.set_metadata (polar/receipt/generator.py:286) (alta) | ok | tabela |
| 39 | PL-086 | — | `polar/billing_entry/service.py:201` | `comparisons[meter_id].to_dict()` | tracejada `homonym` SAME_NAME_CANDIDATES → Quantities.to_dict (polar/billing_entry/comparison.py:42); Comparison.to_dict (polar/billing_entry/comparison.py:91); Address.to_dict (polar/kit/address.py:273) | Comparison.to_dict (polar/billing_entry/comparison.py:91) | igual | PROPOSTA: alvo: Comparison.to_dict (polar/billing_entry/comparison.py:91) (alta) | ok | tabela |
| 40 | PL-095 | — | `polar/models/order_item.py:106` | `price.calculate_amount(units)` | tracejada `homonym` SAME_NAME_CANDIDATES → ProductPriceSeatUnit.calculate_amount (polar/models/product_price.py:432); ProductPriceUnit.calculate_amount (polar/models/product_price.py:488) | ProductPriceUnit.calculate_amount (polar/models/product_price.py:488) | igual | PROPOSTA: alvo: ProductPriceUnit.calculate_amount (polar/models/product_price.py:488) (alta) | ok | tabela |

## As fichas

Em cada ficha: o trecho do fonte (`>` marca a linha da chamada; `|`, as outras linhas da ocorrência), a ocorrência inteira pelos bytes da `occKey`, o dono no grafo do recorte, o que há em volta, o receptor, a classe e as bases, as respostas, a pergunta que decide e a PROPOSTA. A categoria ao lado da proposta é a conta do portão (`classify`, `tools/precisao/portao.js:72-80`, copiada em `dados/categoria.js`) se a proposta for aceita.

### 1. PL-056 · E3 · `tests/subscription/test_service.py:7385` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
  7377          ) as ctx:
  7378              updated_subscription = await subscription_service.update_product(
  7379                  session,
  7380                  ctx,
  7381                  subscription,
  7382                  product_id=new_product.id,
  7383                  proration_behavior=SubscriptionProrationBehavior.prorate,
  7384              )
> 7385          await session.flush()
  7386  
  7387          assert updated_subscription.product == new_product
```

- **A ocorrência** `tests/subscription/test_service.py@275496-275511` (linhas 7385, `method_call_observed`): `session.flush()`. `session.flush()`. [verificado]
- **O dono** no grafo do recorte: `TestUpdateProduct.test_meters_remove_multiple` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_meters_remove_multiple( self, session: AsyncSession, save_fixture: SaveFixture, customer: Customer, organ` (:7302) ⊂ `class TestUpdateProduct:` (:6823).
- **O receptor:** o parâmetro `session: AsyncSession` (`tests/subscription/test_service.py:7304`, em `TestUpdateProduct.test_meters_remove_multiple`), com `from polar.postgres import AsyncSession` (`:87`) [verificado].
- **A classe e as bases:** `polar.postgres` reexporta o `AsyncSession` de `polar/kit/db/postgres.py:28`, um `NewType` sobre o `sqlalchemy.ext.asyncio.AsyncSession` (`:10`, `:18`, `:28`): o objeto é o do SQLAlchemy, e o `flush` é de fora. A candidata do Librarian, `JobQueueManager.flush (polar/worker/_enqueue.py:106)`, é de outra classe [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.flush (polar/worker/_enqueue.py:106) [method] [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.ext.asyncio.session.AsyncSession.flush (`sqlalchemy.ext.asyncio.session.AsyncSession.flush`). O mypy dá `AsyncSession.flush` do SQLAlchemy e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, resolution, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** o tipo do receptor é do projeto? Não: o `NewType` não cria classe; o `flush` é do SQLAlchemy. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ext.asyncio.AsyncSession.flush"}`, certeza `alta`. session: AsyncSession, NewType sobre o AsyncSession do SQLAlchemy (polar/kit/db/postgres.py:28); flush é do SQLAlchemy. A candidata JobQueueManager.flush não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 2. PL-058 · E3 · `polar/subscription/repository.py:932` · fonte obrigatório (Librarian e mypy discordam)

```text
   924          ].as_integer()
   925  
   926          active_grant_exists = (
   927              select(BenefitGrant.id)
   928              .where(
   929                  BenefitGrant.subscription_id == Subscription.id,
   930                  BenefitGrant.granted_at.is_not(None),
   931                  BenefitGrant.revoked_at.is_(None),
>  932                  BenefitGrant.deleted_at.is_(None),
   933              )
   934              .correlate(Subscription)
```

- **A ocorrência** `polar/subscription/repository.py@35141-35174` (linhas 932, `method_call_observed`): `BenefitGrant.deleted_at.is_(None)`. `BenefitGrant.deleted_at.is_(None)`: o método `is_` da coluna. [verificado]
- **O dono** no grafo do recorte: `SubscriptionRepository.get_grace_expired_past_due_ids` (method) [verificado].
- **Em volta** (leitura do texto): `async def get_grace_expired_past_due_ids(self, now: datetime) -> Sequence[UUID]:` (:921) ⊂ `class SubscriptionRepository( RepositorySortingMixin[Subscription, SubscriptionSortProperty], RepositorySoftDeletionIDMi` (:104).
- **O receptor:** `BenefitGrant.deleted_at`, o atributo de classe de um modelo do SQLAlchemy (o import em `polar/subscription/repository.py:54`), dentro de `SubscriptionRepository.get_grace_expired_past_due_ids` (`:921`); a coluna `deleted_at` vem de `TimestampedModel` (`polar/kit/db/models/base.py:60`) [verificado].
- **A classe e as bases:** A coluna é um `Mapped[… | None] = mapped_column(…)`: o atributo de classe é um `InstrumentedAttribute`, e o `is_` é do `ColumnOperators` do SQLAlchemy. A candidata do Librarian, `CustomerComparator.is_ (polar/models/event.py:71)`, é de um `Comparator` de `hybrid_property` de outro modelo [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → CustomerComparator.is_ (polar/models/event.py:71) [method] [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.sql.elements.SQLCoreOperations.is_ (`sqlalchemy.sql.elements.SQLCoreOperations.is_`). O mypy dá `SQLCoreOperations.is_`, de fora, e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CustomerComparator.is_ (polar/models/event.py:71) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** o receptor é uma coluna do SQLAlchemy? Sim: o `is_` é de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ColumnOperators.is_"}`, certeza `alta`. BenefitGrant.deleted_at é uma coluna mapeada; is_ é do SQLAlchemy. A candidata CustomerComparator.is_ (polar/models/event.py:71) é de outro tipo e não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 3. PL-059 · E3 · `tests/subscription/test_service.py:10298` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
 10290          ) as ctx:
 10291              updated = await subscription_service.update_seats(
 10292                  session,
 10293                  ctx,
 10294                  subscription,
 10295                  seats=5,
 10296                  proration_behavior=SubscriptionProrationBehavior.prorate,
 10297              )
>10298          await session.flush()
 10299  
 10300          # Then: Successfully updated
```

- **A ocorrência** `tests/subscription/test_service.py@382985-383000` (linhas 10298, `method_call_observed`): `session.flush()`. `session.flush()`. [verificado]
- **O dono** no grafo do recorte: `TestUpdateSeats.test_seat_decrease_successful` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_seat_decrease_successful( self, session: AsyncSession, save_fixture: SaveFixture, frozen_time: datetime, ` (:10252) ⊂ `class TestUpdateSeats:` (:10083).
- **O receptor:** o parâmetro `session: AsyncSession` (`tests/subscription/test_service.py:10254`, em `TestUpdateSeats.test_seat_decrease_successful`), com `from polar.postgres import AsyncSession` (`:87`) [verificado].
- **A classe e as bases:** `polar.postgres` reexporta o `AsyncSession` de `polar/kit/db/postgres.py:28`, um `NewType` sobre o `sqlalchemy.ext.asyncio.AsyncSession` (`:10`, `:18`, `:28`): o objeto é o do SQLAlchemy, e o `flush` é de fora. A candidata do Librarian, `JobQueueManager.flush (polar/worker/_enqueue.py:106)`, é de outra classe [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.flush (polar/worker/_enqueue.py:106) [method] [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.ext.asyncio.session.AsyncSession.flush (`sqlalchemy.ext.asyncio.session.AsyncSession.flush`). O mypy dá `AsyncSession.flush` do SQLAlchemy e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, resolution, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** o tipo do receptor é do projeto? Não: o `NewType` não cria classe; o `flush` é do SQLAlchemy. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ext.asyncio.AsyncSession.flush"}`, certeza `alta`. session: AsyncSession, NewType sobre o AsyncSession do SQLAlchemy (polar/kit/db/postgres.py:28); flush é do SQLAlchemy. A candidata JobQueueManager.flush não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 4. PL-060 · E3 · `polar/receipt/generator.py:67` · fonte obrigatório (Librarian e mypy discordam)

```text
    59      def heading_items(self) -> list[InvoiceHeadingItem]:
    60          items: list[InvoiceHeadingItem] = []
    61          if self.invoice_number is not None:
    62              items.append(
    63                  InvoiceHeadingItem(label="Invoice number", value=self.invoice_number)
    64              )
    65          items.append(InvoiceHeadingItem(label="Receipt number", value=self.number))
    66          if self.paid_at is not None:
>   67              items.append(InvoiceHeadingItem(label="Date paid", value=self.paid_at))
    68          else:
    69              items.append(InvoiceHeadingItem(label="Date of issue", value=self.date))
```

- **A ocorrência** `polar/receipt/generator.py@2093-2164` (linhas 67, `method_call_observed`): `items.append(InvoiceHeadingItem(label="Date paid", value=self.paid_at))`. `items.append(…)`: o método `append`. [verificado]
- **O dono** no grafo do recorte: `Receipt.heading_items` (method) [verificado].
- **Em volta** (leitura do texto): `def heading_items(self) -> list[InvoiceHeadingItem]:` (:59) ⊂ `class Receipt(Invoice):` (:51).
- **O receptor:** `items: list[InvoiceHeadingItem] = []` (`polar/receipt/generator.py:60`), em `Receipt.heading_items` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.append (polar/worker/_enqueue.py:99) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.list.append (`builtins.list.append`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada pelo nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`) para `JobQueueManager.append (polar/worker/_enqueue.py:99)`, o único `append` do projeto; o objeto nunca é um `JobQueueManager`.
- **A pergunta que decide:** o receptor é uma lista? Sim: o `append` é o de `list` (pergunta 3), de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: list.append"}`, certeza `alta`. O receptor é uma lista (items: list[InvoiceHeadingItem] = [] (polar/receipt/generator.py:60), em Receipt.heading_items); list.append é do Python. A candidata JobQueueManager.append não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 5. PL-061 · E3 · `polar/invoice/service.py:147` · fonte obrigatório (Librarian e mypy discordam)

```text
   139              InvoiceItem(
   140                  description="Payout fees",
   141                  quantity=1,
   142                  unit_amount=current_payout_fees_amount,
   143                  amount=current_payout_fees_amount,
   144              ),
   145          ]
   146          if cancelled_payout_fees_amount != 0:
>  147              items.append(
|  148                  InvoiceItem(
|  149                      description="Cancelled payout fees",
|  150                      quantity=1,
|  151                      unit_amount=cancelled_payout_fees_amount,
|  152                      amount=cancelled_payout_fees_amount,
|  153                  )
|  154              )
   155  
   156          invoice = Invoice(
```

- **A ocorrência** `polar/invoice/service.py@5515-5804` (linhas 147–154, `method_call_observed`): `items.append( InvoiceItem( description="Cancelled payout fees", quantity=1, unit_amount=cancelled_payout_fees_amount, amount=cancelled_payout_fees_amount, ) )`. `items.append(…)`: o método `append`. [verificado]
- **O dono** no grafo do recorte: `InvoiceService.create_payout_invoice` (method) [verificado].
- **Em volta** (leitura do texto): `async def create_payout_invoice(self, session: AsyncSession, payout: Payout) -> str:` (:85) ⊂ `class InvoiceService:` (:41).
- **O receptor:** `items = [InvoiceItem(…), …]`, uma lista literal (`polar/invoice/service.py:126`), em `InvoiceService.create_payout_invoice` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.append (polar/worker/_enqueue.py:99) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.list.append (`builtins.list.append`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada pelo nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`) para `JobQueueManager.append (polar/worker/_enqueue.py:99)`, o único `append` do projeto; o objeto nunca é um `JobQueueManager`.
- **A pergunta que decide:** o receptor é uma lista? Sim: o `append` é o de `list` (pergunta 3), de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: list.append"}`, certeza `alta`. O receptor é uma lista (items = [InvoiceItem(…), …], uma lista literal (polar/invoice/service.py:126), em InvoiceService.create_payout_invoice); list.append é do Python. A candidata JobQueueManager.append não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 6. PL-062 · E3 · `polar/billing_interval/service.py:268` · fonte obrigatório (Librarian e mypy discordam)

```text
   260                          group_totals.end,
   261                          units,
   262                          credits.get((key, group_totals.start), Decimal(0)),
   263                          get_amount(interval, units),
   264                          tuple(generations),
   265                      )
   266                  )
   267              groups.sort(key=lambda group: group.period_start, reverse=True)
>  268              usages.append(IntervalUsage(interval, tuple(groups)))
   269          return usages
   270  
```

- **A ocorrência** `polar/billing_interval/service.py@10200-10253` (linhas 268, `method_call_observed`): `usages.append(IntervalUsage(interval, tuple(groups)))`. `usages.append(…)`: o método `append`. [verificado]
- **O dono** no grafo do recorte: `BillingIntervalService._get_meter_usage` (method) [verificado].
- **Em volta** (leitura do texto): `async def _get_meter_usage( self, session: AsyncReadSession, subscription: Subscription, meter_id: UUID, intervals: Sequ` (:171) ⊂ `class BillingIntervalService:` (:83).
- **O receptor:** `usages: list[IntervalUsage] = []` (`polar/billing_interval/service.py:252`), em `BillingIntervalService._get_meter_usage` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.append (polar/worker/_enqueue.py:99) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.list.append (`builtins.list.append`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada pelo nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`) para `JobQueueManager.append (polar/worker/_enqueue.py:99)`, o único `append` do projeto; o objeto nunca é um `JobQueueManager`.
- **A pergunta que decide:** o receptor é uma lista? Sim: o `append` é o de `list` (pergunta 3), de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: list.append"}`, certeza `alta`. O receptor é uma lista (usages: list[IntervalUsage] = [] (polar/billing_interval/service.py:252), em BillingIntervalService._get_meter_usage); list.append é do Python. A candidata JobQueueManager.append não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 7. PL-065 · E3 · `tests/subscription/test_service.py:10478` · fonte obrigatório (Librarian e mypy discordam)

```text
 10470              seat_tiers={
 10471                  "tiers": [
 10472                      {"min_seats": 2, "max_seats": 20, "price_per_seat": 1000},
 10473                  ],
 10474              },
 10475              product=product,
 10476          )
 10477          await save_fixture(seat_price)
>10478          product.prices.append(seat_price)
 10479          await save_fixture(product)
 10480  
```

- **A ocorrência** `tests/subscription/test_service.py@389515-389548` (linhas 10478, `method_call_observed`): `product.prices.append(seat_price)`. `product.prices.append(seat_price)`: o método `append` da coleção `product.prices`. [verificado]
- **O dono** no grafo do recorte: `TestUpdateSeats.test_seats_within_custom_limits` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_seats_within_custom_limits( self, session: AsyncSession, save_fixture: SaveFixture, customer: Customer, o` (:10454) ⊂ `class TestUpdateSeats:` (:10083).
- **O receptor:** `product.prices`, a relação `Product.prices` (`polar/models/product.py:189`, `@declared_attr` que devolve `relationship("ProductPrice", …)` com `Mapped[list["ProductPrice"]]`). Em tempo de execução é a lista instrumentada do SQLAlchemy (`InstrumentedList`, subclasse de `list`) [verificado o tipo; a classe da coleção, leitura da documentação do SQLAlchemy].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.append (polar/worker/_enqueue.py:99) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.list.append (`builtins.list.append`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada pelo nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`) para `JobQueueManager.append (polar/worker/_enqueue.py:99)`, o único `append` do projeto; o objeto nunca é um `JobQueueManager`.
- **A pergunta que decide:** o receptor é uma coleção de fora? Sim: a lista da relação do SQLAlchemy.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: orm.collections.InstrumentedList.append (list)"}`, certeza `alta`. product.prices é a relação Product.prices (polar/models/product.py:189), uma lista do SQLAlchemy; o append é de fora. O mypy dá builtins.list.append, do mesmo lado de fora. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 8. PL-066 · E3 · `polar/kit/pagination.py:165` · fonte obrigatório (Librarian e mypy discordam)

```text
   157          """
   158          param_names = []
   159          for param in params:
   160              if hasattr(param, "__metadata__"):
   161                  for metadata in param.__metadata__:
   162                      if isinstance(metadata, ClassName):
   163                          param_names.append(metadata.name)
   164              else:
>  165                  param_names.append(display_as_type(param))
   166  
   167          params_component = ", ".join(param_names)
```

- **A ocorrência** `polar/kit/pagination.py@5169-5211` (linhas 165, `method_call_observed`): `param_names.append(display_as_type(param))`. `param_names.append(…)`: o método `append`. [verificado]
- **O dono** no grafo do recorte: `ListResource.model_parametrized_name` (method) [verificado].
- **Em volta** (leitura do texto): `def model_parametrized_name(cls, params: tuple[TypeForm[Any], ...]) -> str:` (:152) ⊂ `class ListResource[T: Any](BaseModel):` (:135).
- **O receptor:** `param_names = []` (`polar/kit/pagination.py:158`), em `ListResource.model_parametrized_name` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.append (polar/worker/_enqueue.py:99) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.list.append (`builtins.list.append`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada pelo nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`) para `JobQueueManager.append (polar/worker/_enqueue.py:99)`, o único `append` do projeto; o objeto nunca é um `JobQueueManager`.
- **A pergunta que decide:** o receptor é uma lista? Sim: o `append` é o de `list` (pergunta 3), de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: list.append"}`, certeza `alta`. O receptor é uma lista (param_names = [] (polar/kit/pagination.py:158), em ListResource.model_parametrized_name); list.append é do Python. A candidata JobQueueManager.append não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 9. PL-069 · E3 · `polar/subscription/service.py:966` · fonte obrigatório (Librarian e mypy discordam)

```text
   958          # For unit-based products, determine initial units from the price floor
   959          units: int | None = None
   960          unit_price = currency_prices.get_unit_price()
   961          if unit_price is not None:
   962              units = unit_price.get_minimum_purchasable_units()
   963  
   964          subscription_product_prices: list[SubscriptionProductPrice] = []
   965          for price in currency_prices:
>  966              subscription_product_prices.append(
|  967                  SubscriptionProductPrice.from_price(price, seats=seats, units=units)
|  968              )
   969  
   970          current_period_start = utc_now()
```

- **A ocorrência** `polar/subscription/service.py@35744-35880` (linhas 966–968, `method_call_observed`): `subscription_product_prices.append( SubscriptionProductPrice.from_price(price, seats=seats, units=units) )`. `subscription_product_prices.append(…)`: o método `append`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService.create` (method) [verificado].
- **Em volta** (leitura do texto): `async def create( self, session: AsyncSession, subscription_create: SubscriptionCreate \| SubscriptionCreateExternal, aut` (:783) ⊂ `class SubscriptionService:` (:636).
- **O receptor:** `subscription_product_prices: list[SubscriptionProductPrice] = []` (`polar/subscription/service.py:964`), em `SubscriptionService.create` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.append (polar/worker/_enqueue.py:99) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.list.append (`builtins.list.append`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada pelo nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`) para `JobQueueManager.append (polar/worker/_enqueue.py:99)`, o único `append` do projeto; o objeto nunca é um `JobQueueManager`.
- **A pergunta que decide:** o receptor é uma lista? Sim: o `append` é o de `list` (pergunta 3), de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: list.append"}`, certeza `alta`. O receptor é uma lista (subscription_product_prices: list[SubscriptionProductPrice] = [] (polar/subscription/service.py:964), em SubscriptionService.create); list.append é do Python. A candidata JobQueueManager.append não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 10. PL-070 · E3 · `tests/billing_interval/test_service_usage_windows.py:60` · fonte obrigatório (Librarian e mypy discordam)

```text
    52                  customer=customer,
    53                  status=SubscriptionStatus.active,
    54                  started_at=started_at,
    55                  current_period_start=started_at,
    56              )
    57              await billing_interval_service.record_subscription(
    58                  session, subscription, effective_at=started_at
    59              )
>   60              subscriptions.append(subscription)
    61          earlier = subscriptions[0]
    62          earlier.deleted_at = LATER
```

- **A ocorrência** `tests/billing_interval/test_service_usage_windows.py@2271-2305` (linhas 60, `method_call_observed`): `subscriptions.append(subscription)`. `subscriptions.append(…)`: o método `append`. [verificado]
- **O dono** no grafo do recorte: `TestGetUsageWindows.test_soft_deleted_earlier_subscription_owns_the_overlap` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_soft_deleted_earlier_subscription_owns_the_overlap( self, session: AsyncSession, save_fixture: SaveFixtur` (:39) ⊂ `class TestGetUsageWindows:` (:38).
- **O receptor:** `subscriptions = []` (`tests/billing_interval/test_service_usage_windows.py:47`) [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.append (polar/worker/_enqueue.py:99) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.list.append (`builtins.list.append`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada pelo nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`) para `JobQueueManager.append (polar/worker/_enqueue.py:99)`, o único `append` do projeto; o objeto nunca é um `JobQueueManager`.
- **A pergunta que decide:** o receptor é uma lista? Sim: o `append` é o de `list` (pergunta 3), de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: list.append"}`, certeza `alta`. O receptor é uma lista (subscriptions = [] (tests/billing_interval/test_service_usage_windows.py:47)); list.append é do Python. A candidata JobQueueManager.append não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 11. PL-071 · E3 · `polar/subscription/repository.py:152` · fonte obrigatório (Librarian e mypy discordam)

```text
   144          customer_ids: Sequence[UUID] | None = None,
   145      ) -> Sequence[CatalogMigrationProductCounts]:
   146          """Per live product, count the subscriptions a catalog migration moves,
   147          and split the ones it leaves alone into canceling, already switching to
   148          the live version, and with another change pending. By product name."""
   149          live_product = aliased(Product)
   150          switching = sa.exists().where(
   151              SubscriptionUpdate.subscription_id == Subscription.id,
>  152              SubscriptionUpdate.applied_at.is_(None),
   153              SubscriptionUpdate.deleted_at.is_(None),
   154              SubscriptionUpdate.product_id == live_product.id,
```

- **A ocorrência** `polar/subscription/repository.py@4818-4857` (linhas 152, `method_call_observed`): `SubscriptionUpdate.applied_at.is_(None)`. `SubscriptionUpdate.applied_at.is_(None)`: o método `is_` da coluna. [verificado]
- **O dono** no grafo do recorte: `SubscriptionRepository.count_catalog_migration_by_product` (method) [verificado].
- **Em volta** (leitura do texto): `async def count_catalog_migration_by_product( self, organization_id: UUID, *, customer_ids: Sequence[UUID] \| None = None` (:140) ⊂ `class SubscriptionRepository( RepositorySortingMixin[Subscription, SubscriptionSortProperty], RepositorySoftDeletionIDMi` (:104).
- **O receptor:** `SubscriptionUpdate.applied_at`, o atributo de classe de um modelo do SQLAlchemy (o import em `polar/subscription/repository.py:65`), dentro de `SubscriptionRepository.count_catalog_migration_by_product` (`:140`); a coluna em `polar/models/subscription_update.py:53` [verificado].
- **A classe e as bases:** A coluna é um `Mapped[… | None] = mapped_column(…)`: o atributo de classe é um `InstrumentedAttribute`, e o `is_` é do `ColumnOperators` do SQLAlchemy. A candidata do Librarian, `CustomerComparator.is_ (polar/models/event.py:71)`, é de um `Comparator` de `hybrid_property` de outro modelo [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → CustomerComparator.is_ (polar/models/event.py:71) [method] [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.sql.elements.SQLCoreOperations.is_ (`sqlalchemy.sql.elements.SQLCoreOperations.is_`). O mypy dá `SQLCoreOperations.is_`, de fora, e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CustomerComparator.is_ (polar/models/event.py:71) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** o receptor é uma coluna do SQLAlchemy? Sim: o `is_` é de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ColumnOperators.is_"}`, certeza `alta`. SubscriptionUpdate.applied_at é uma coluna mapeada; is_ é do SQLAlchemy. A candidata CustomerComparator.is_ (polar/models/event.py:71) é de outro tipo e não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 12. PL-072 · E3 · `polar/kit/pagination.py:87` · fonte obrigatório (Librarian e mypy discordam)

```text
    79          paginated = paginated.add_columns(count_clause)
    80          result = await session.execute(paginated)
    81          results: list[Any] = []
    82          count = 0
    83          for row in result.unique().all():
    84              (*queried_data, c) = row._tuple()
    85              count = int(c)
    86              if len(queried_data) == 1:
>   87                  results.append(queried_data[0])
    88              else:
    89                  results.append(queried_data)
```

- **A ocorrência** `polar/kit/pagination.py@2767-2798` (linhas 87, `method_call_observed`): `results.append(queried_data[0])`. `results.append(…)`: o método `append`. [verificado]
- **O dono** no grafo do recorte: `paginate` (function) [verificado].
- **Em volta** (leitura do texto): `async def paginate( session: AsyncReadSession, statement: Select[*tuple[Any, ...]], *, pagination: PaginationParams, cou` (:67).
- **O receptor:** `results: list[Any] = []` (`polar/kit/pagination.py:81`), em `paginate` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.append (polar/worker/_enqueue.py:99) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.list.append (`builtins.list.append`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada pelo nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`) para `JobQueueManager.append (polar/worker/_enqueue.py:99)`, o único `append` do projeto; o objeto nunca é um `JobQueueManager`.
- **A pergunta que decide:** o receptor é uma lista? Sim: o `append` é o de `list` (pergunta 3), de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: list.append"}`, certeza `alta`. O receptor é uma lista (results: list[Any] = [] (polar/kit/pagination.py:81), em paginate); list.append é do Python. A candidata JobQueueManager.append não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 13. PL-073 · E3 · `polar/billing_interval/service.py:237` · fonte obrigatório (Librarian e mypy discordam)

```text
   229                      )
   230                      for generation, order_id in sorted(
   231                          rows, key=lambda key: (key[0], key[1] is None, str(key[1]))
   232                      )
   233                  ]
   234                  group_totals = merge_totals(
   235                      [total for totals in rows.values() for total in totals]
   236                  )
>  237                  groups_by_interval[interval.id].append((key, group_totals, generations))
   238  
   239          credits = await self._get_group_credits(
```

- **A ocorrência** `polar/billing_interval/service.py@8934-9006` (linhas 237, `method_call_observed`): `groups_by_interval[interval.id].append((key, group_totals, generations))`. `groups_by_interval[interval.id].append(…)`: o método `append`. [verificado]
- **O dono** no grafo do recorte: `BillingIntervalService._get_meter_usage` (method) [verificado].
- **Em volta** (leitura do texto): `async def _get_meter_usage( self, session: AsyncReadSession, subscription: Subscription, meter_id: UUID, intervals: Sequ` (:171) ⊂ `class BillingIntervalService:` (:83).
- **O receptor:** `groups_by_interval: dict[UUID, list[…]] = defaultdict(list)` (`polar/billing_interval/service.py:217-219`): o valor de cada chave é uma lista [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → JobQueueManager.append (polar/worker/_enqueue.py:99) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.list.append (`builtins.list.append`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → JobQueueManager.append (polar/worker/_enqueue.py:99) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada pelo nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`) para `JobQueueManager.append (polar/worker/_enqueue.py:99)`, o único `append` do projeto; o objeto nunca é um `JobQueueManager`.
- **A pergunta que decide:** o receptor é uma lista? Sim: o `append` é o de `list` (pergunta 3), de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: list.append"}`, certeza `alta`. O receptor é uma lista (groups_by_interval: dict[UUID, list[…]] = defaultdict(list) (polar/billing_interval/service.py:217-219): o valor de cada chave é uma lista); list.append é do Python. A candidata JobQueueManager.append não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 14. PL-074 · E3 · `polar/order/repository.py:540` · fonte obrigatório (Librarian e mypy discordam)

```text
   532              .where(
   533                  Order.deleted_at.is_(None),
   534                  Order.status == OrderStatus.pending,
   535                  Order.created_at > since,
   536                  func.coalesce(Order.modified_at, Order.created_at) < older_than,
   537                  select(Payment.id)
   538                  .where(
   539                      Payment.order_id == Order.id,
>  540                      Payment.deleted_at.is_(None),
   541                      Payment.status == PaymentStatus.succeeded,
   542                      func.coalesce(Payment.modified_at, Payment.created_at) < older_than,
```

- **A ocorrência** `polar/order/repository.py@20014-20042` (linhas 540, `method_call_observed`): `Payment.deleted_at.is_(None)`. `Payment.deleted_at.is_(None)`: o método `is_` da coluna. [verificado]
- **O dono** no grafo do recorte: `OrderRepository.get_pending_with_succeeded_payment_ids` (method) [verificado].
- **Em volta** (leitura do texto): `async def get_pending_with_succeeded_payment_ids( self, since: datetime, older_than: datetime, *, limit: int ) -> tuple[` (:527) ⊂ `class OrderRepository( RepositorySortingMixin[Order, OrderSortProperty], RepositorySoftDeletionIDMixin[Order, UUID], Rep` (:88).
- **O receptor:** `Payment.deleted_at`, o atributo de classe de um modelo do SQLAlchemy (o import em `polar/order/repository.py:54`), dentro de `OrderRepository.get_pending_with_succeeded_payment_ids` (`:527`); a coluna `deleted_at` vem de `TimestampedModel` (`polar/kit/db/models/base.py:60`) [verificado].
- **A classe e as bases:** A coluna é um `Mapped[… | None] = mapped_column(…)`: o atributo de classe é um `InstrumentedAttribute`, e o `is_` é do `ColumnOperators` do SQLAlchemy. A candidata do Librarian, `CustomerComparator.is_ (polar/models/event.py:71)`, é de um `Comparator` de `hybrid_property` de outro modelo [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → CustomerComparator.is_ (polar/models/event.py:71) [method] [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.sql.elements.SQLCoreOperations.is_ (`sqlalchemy.sql.elements.SQLCoreOperations.is_`). O mypy dá `SQLCoreOperations.is_`, de fora, e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CustomerComparator.is_ (polar/models/event.py:71) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** o receptor é uma coluna do SQLAlchemy? Sim: o `is_` é de fora (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ColumnOperators.is_"}`, certeza `alta`. Payment.deleted_at é uma coluna mapeada; is_ é do SQLAlchemy. A candidata CustomerComparator.is_ (polar/models/event.py:71) é de outro tipo e não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 15. PL-076 · E4 · `polar/worker/_sqs.py:197` · fonte obrigatório (das 47; mypy sem alvo)

```text
   189      )
   190  
   191  
   192  def parse_envelope(body: str) -> Envelope:
   193      data = json.loads(body)
   194      return Envelope(
   195          actor=data["actor"],
   196          args=data.get("args", []),
>  197          kwargs=data.get("kwargs", {}),
   198          correlation_id=data.get("correlation_id"),
   199          attempt=data.get("attempt", 1),
```

- **A ocorrência** `polar/worker/_sqs.py@6110-6132` (linhas 197, `method_call_observed`): `data.get("kwargs", {})`. `data.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `parse_envelope` (function) [verificado].
- **Em volta** (leitura do texto): `def parse_envelope(body: str) -> Envelope:` (:192).
- **O receptor:** `data = json.loads(body)` (`polar/worker/_sqs.py:193`), em `parse_envelope`, com `import json` (`:2`); a linha de antes já lê `data["actor"]` [verificado].
- **O Librarian (recorte):** tracejada `homonym` RECEIVER_TYPE_NOT_WRITTEN, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** sem alvo (any). Sem alvo (`any`: o `json.loads` devolve `Any`); decide o fonte.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: o `json.loads` do corpo de um envelope (um objeto JSON) devolve um `dict`. O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (o json.loads do corpo de um envelope (um objeto JSON) devolve um dict.); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 16. PL-077 · E4 · `polar/models/user.py:273` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   265  
   266      @can_authenticate.inplace.expression
   267      @classmethod
   268      def _can_authenticate_expression(cls) -> ColumnElement[bool]:
   269          return and_(~cls.is_deleted, cls.blocked_at.is_(None))
   270  
   271      @property
   272      def signup_attribution(self) -> dict[str, Any]:
>  273          return self.meta.get("signup", {})
   274  
   275      @signup_attribution.setter
```

- **A ocorrência** `polar/models/user.py@9541-9568` (linhas 273, `method_call_observed`): `self.meta.get("signup", {})`. `self.meta.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `User.signup_attribution` (method) [verificado].
- **Em volta** (leitura do texto): `def signup_attribution(self) -> dict[str, Any]:` (:272) ⊂ `class User(RecordModel):` (:174).
- **O receptor:** `self.meta`, em `User.signup_attribution` (`polar/models/user.py:272`); o campo é `meta: Mapped[dict[str, Any]] = mapped_column(JSONB, …)` (`:248`) [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.dict.get (`builtins.dict.get`). O mypy dá `dict.get` e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: um JSONB mapeado como `dict`. O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (um JSONB mapeado como dict.); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 17. PL-078 · E4 · `polar/kit/repository/base.py:359` · fonte obrigatório (Librarian e mypy discordam)

```text
   351      ) -> MODEL_DELETED_AT_ID | None:
   352          statement = (
   353              self.get_base_statement(include_deleted=include_deleted)
   354              .where(self.model.id == id)
   355              .options(*options)
   356          )
   357          if for_update:
   358              statement = statement.with_for_update(of=self.model, nowait=nowait)
>  359          return await self.get_one_or_none(statement)
   360  
   361  
```

- **A ocorrência** `polar/kit/repository/base.py@12323-12354` (linhas 359, `method_call_observed`): `self.get_one_or_none(statement)`. `self.get_one_or_none(statement)` (o exemplo da documentação 5f, seção 8.2). [verificado]
- **O dono** no grafo do recorte: `RepositorySoftDeletionIDMixin.get_by_id` (method) [verificado].
- **Em volta** (leitura do texto): `async def get_by_id( self: RepositorySoftDeletionProtocol[MODEL_DELETED_AT_ID], id: ID_TYPE, *, options: Options = (), i` (:343) ⊂ `class RepositorySoftDeletionIDMixin[ MODEL_DELETED_AT_ID: ModelDeletedAtIDProtocol,  # type: ignore[type-arg] ID_TYPE, ]` (:318).
- **O receptor:** `self`, anotado `self: RepositorySoftDeletionProtocol[MODEL_DELETED_AT_ID]` (`polar/kit/repository/base.py:344`), em `RepositorySoftDeletionIDMixin.get_by_id` (`:343`; a classe em `:318`) [verificado].
- **A classe e as bases:** O mixin não define `get_one_or_none`. Os dois `def get_one_or_none` do `server/` são o do protocolo `RepositoryProtocol` (`:88`, só a assinatura, `...`) e o de `RepositoryBase` (`:123`). O mixin entra em classes que herdam também de `RepositoryBase` (ex.: `SubscriptionRepository`, `polar/subscription/repository.py:104-109`), e nenhuma o sobrescreve: roda o de `RepositoryBase` [verificado]. Das 63 linhas com o mixin, uma é a definição (`:318`) e as outras 62 são classes que têm `RepositoryBase` nas bases [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 1 na API (o que o portão lê) e 2 no medidor (todas as declarações com o nome) → RepositoryBase.get_one_or_none (polar/kit/repository/base.py:123) [method] [verificado, no grafo].
- **O mypy:** RepositoryProtocol.get_one_or_none (polar/kit/repository/base.py:88) (`polar.kit.repository.base.RepositoryProtocol.get_one_or_none`). O mypy dá `RepositoryProtocol.get_one_or_none` (o protocolo, `:88`), e o Librarian `RepositoryBase.get_one_or_none` (`:123`): discordam. O corpo que roda é o da classe, não o do protocolo.
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → RepositoryBase.get_one_or_none (polar/kit/repository/base.py:123) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** o corpo que roda é o do protocolo ou o da classe? O da classe: o protocolo só declara a assinatura.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"RepositoryBase.get_one_or_none (polar/kit/repository/base.py:123)"}`, certeza `alta`. self é anotado com o protocolo (polar/kit/repository/base.py:344), mas o objeto é um repositório que herda de RepositoryBase, cujo get_one_or_none (:123) é o único corpo; o do protocolo (:88) é só a assinatura. O mypy dá o protocolo. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 18. PL-079 · E4 · `polar/models/custom_field.py:217` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   209      )
   210  
   211      __mapper_args__ = {
   212          "polymorphic_identity": CustomFieldType.date,
   213          "polymorphic_load": "inline",
   214      }
   215  
   216      def get_field_definition(self, required: bool) -> tuple[Any, Any]:
>  217          ge = self.properties.get("ge")
   218          ge_date = datetime.fromtimestamp(ge, UTC).date() if ge else None
   219          le = self.properties.get("le")
```

- **A ocorrência** `polar/models/custom_field.py@6769-6794` (linhas 217, `method_call_observed`): `self.properties.get("ge")`. `self.properties.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `CustomFieldDate.get_field_definition` (method) [verificado].
- **Em volta** (leitura do texto): `def get_field_definition(self, required: bool) -> tuple[Any, Any]:` (:216) ⊂ `class CustomFieldDate(CustomField):` (:203).
- **O receptor:** `self.properties`, em `CustomFieldDate.get_field_definition` (`polar/models/custom_field.py:216`); o campo é `Mapped[CustomFieldDateProperties]` (`:207`), um `TypedDict` (`:77`) [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: typing.Mapping.get (`typing.Mapping.get`). O mypy dá `Mapping.get` (o `TypedDict`), de fora, e discorda do Librarian.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: um `TypedDict` sobre JSONB é um `dict` em tempo de execução. O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (um TypedDict sobre JSONB é um dict em tempo de execução.); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 19. PL-080 · E4 · `polar/order/tasks.py:146` · fonte obrigatório (das 47; mypy sem alvo) · arquivo não lido (RD-227)

```text
   138      await order_service.handle_payment(session, order, payment)
   139  
   140  
   141  @actor(actor_name="order.wallet_order", priority=TaskPriority.HIGH)
   142  async def wallet_order(
   143      wallet_transaction_id: Annotated[uuid.UUID, LoggableField],
   144      payment_id: Annotated[uuid.UUID | None, LoggableField] = None,
   145  ) -> None:
>  146      session = SQLAlchemyMiddleware.get()
   147      repository = WalletTransactionRepository.from_session(session)
   148      wallet_transaction = await repository.get_by_id(
```

- **A ocorrência** `polar/order/tasks.py@4881-4907` (linhas 146, `method_call_observed`): `SQLAlchemyMiddleware.get()`. `SQLAlchemyMiddleware.get()`: o método `get`, chamado pela classe, em `wallet_order`. [verificado]
- **O dono** no grafo do recorte: `wallet_order` (function) [verificado].
- **Em volta** (leitura do texto): `async def wallet_order( wallet_transaction_id: Annotated[uuid.UUID, LoggableField], payment_id: Annotated[uuid.UUID \| No` (:142).
- **O receptor:** a classe `SQLAlchemyMiddleware`, por `from polar.worker import SQLAlchemyMiddleware` (`polar/order/tasks.py:26`, no import entre parênteses aberto em `:24`), reexportada de `polar/worker/_sqlalchemy.py` (`polar/worker/__init__.py:30`) [verificado].
- **A classe e as bases:** `class SQLAlchemyMiddleware(dramatiq.Middleware)` (`polar/worker/_sqlalchemy.py:101`); `get` é `@classmethod` (`:106`, o `def` em `:107`, `-> AsyncSession`). **O arquivo não é lido** pelo leitor de Python (o `except A, B:` da `:33`, RD-227): a classe e o método não estão no grafo, nem no recorte nem no inteiro. As 5 candidatas do Librarian são outros `get` do projeto [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável", o `@classmethod`); decide o fonte.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual corpo roda? O `SQLAlchemyMiddleware.get` do projeto, num arquivo que o Librarian não lê. Das 47 (G1): no inteiro, lacuna acima do limite. **Com a verdade no projeto, a conta dá `candidatos_falsos` no recorte (a tracejada não tem a verdade) e `ambigua` no inteiro (a lacuna acima do limite com verdade no projeto, `tools/precisao/portao.js:74`): pela RD-226, é artefato do recorte.** A previsão da documentação 5f (`docs/reports/documentacao-5f/parada-1.md:65`, "`candidatos_falsos` nos dois") não valia para essa verdade.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SQLAlchemyMiddleware.get (polar/worker/_sqlalchemy.py:106)"}`, certeza `alta`. `from polar.worker import SQLAlchemyMiddleware` (polar/order/tasks.py:26), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod). → categoria pelo portão: **candidatos_falsos** no recorte, **ambigua** no inteiro (**seria artefato do recorte**, RD-226).

### 20. PL-081 · E4 · `polar/worker/aws_lambda.py:51` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
    43  consumer_scheduler_client = get_consumer_scheduler_client()
    44  
    45  _REMAINING_TIME_MARGIN_SECONDS = 5
    46  
    47  
    48  def handler(event: dict[str, Any], context: Any) -> dict[str, Any]:
    49      batch_item_failures: list[dict[str, str]] = []
    50      try:
>   51          for record in event.get("Records", []):
    52              message_id = record["messageId"]
    53              with contextlib.ExitStack() as stack:
```

- **A ocorrência** `polar/worker/aws_lambda.py@1538-1562` (linhas 51, `method_call_observed`): `event.get("Records", [])`. `event.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `handler` (function) [verificado].
- **Em volta** (leitura do texto): `def handler(event: dict[str, Any], context: Any) -> dict[str, Any]:` (:48).
- **O receptor:** o parâmetro `event: dict[str, Any]` de `handler` (`polar/worker/aws_lambda.py:48`) [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.dict.get (`builtins.dict.get`). O mypy dá `dict.get` e discorda do Librarian.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: anotado `dict[str, Any]`. O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (anotado dict[str, Any].); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 21. PL-083 · E4 · `polar/models/organization.py:809` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   801      @property
   802      def is_sso_enabled(self) -> bool:
   803          return self.feature_settings.get("sso_enabled", False)
   804  
   805      @property
   806      def is_dispute_auto_accept_enabled(self) -> bool:
   807          """Auto-accept is useless without the dispute dashboard: the merchant
   808          would have no thread to read and no way to respond to stop it."""
>  809          return self.feature_settings.get("disputes_enabled", False) and (
   810              self.feature_settings.get("dispute_auto_accept_enabled", False)
   811          )
```

- **A ocorrência** `polar/models/organization.py@25957-26009` (linhas 809, `method_call_observed`): `self.feature_settings.get("disputes_enabled", False)`. `self.feature_settings.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `Organization.is_dispute_auto_accept_enabled` (method) [verificado].
- **Em volta** (leitura do texto): `def is_dispute_auto_accept_enabled(self) -> bool:` (:806) ⊂ `class Organization(RateLimitGroupMixin, RecordModel):` (:568).
- **O receptor:** `self.feature_settings`, em `Organization.is_dispute_auto_accept_enabled` (`polar/models/organization.py:806`); o campo é `Mapped[dict[str, Any]]` (`:797`) [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.dict.get (`builtins.dict.get`). O mypy dá `dict.get` e discorda do Librarian.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: um JSONB mapeado como `dict`. O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (um JSONB mapeado como dict.); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 22. PL-084 · E4 · `polar/subscription/tasks.py:318` · fonte obrigatório (das 47; mypy sem alvo) · arquivo não lido (RD-227)

```text
   310      actor_name="subscription.scan_grace_expired_revocations",
   311      cron_trigger=CronTrigger.from_crontab("0 * * * *"),
   312      priority=TaskPriority.LOW,
   313  )
   314  async def scan_grace_expired_revocations() -> None:
   315      """Check grace expiry even when no dunning retry is scheduled."""
   316      now = utc_now()
   317  
>  318      session = SQLAlchemyMiddleware.get()
   319      repository = SubscriptionRepository.from_session(session)
   320      subscription_ids = await repository.get_grace_expired_past_due_ids(now)
```

- **A ocorrência** `polar/subscription/tasks.py@11179-11205` (linhas 318, `method_call_observed`): `SQLAlchemyMiddleware.get()`. `SQLAlchemyMiddleware.get()`: o método `get`, chamado pela classe, em `scan_grace_expired_revocations`. [verificado]
- **O dono** no grafo do recorte: `scan_grace_expired_revocations` (function) [verificado].
- **Em volta** (leitura do texto): `async def scan_grace_expired_revocations() -> None:` (:314).
- **O receptor:** a classe `SQLAlchemyMiddleware`, por `from polar.worker import SQLAlchemyMiddleware` (`polar/subscription/tasks.py:19`, no import entre parênteses aberto em `:16`), reexportada de `polar/worker/_sqlalchemy.py` (`polar/worker/__init__.py:30`) [verificado].
- **A classe e as bases:** `class SQLAlchemyMiddleware(dramatiq.Middleware)` (`polar/worker/_sqlalchemy.py:101`); `get` é `@classmethod` (`:106`, o `def` em `:107`, `-> AsyncSession`). **O arquivo não é lido** pelo leitor de Python (o `except A, B:` da `:33`, RD-227): a classe e o método não estão no grafo, nem no recorte nem no inteiro. As 5 candidatas do Librarian são outros `get` do projeto [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável", o `@classmethod`); decide o fonte.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual corpo roda? O `SQLAlchemyMiddleware.get` do projeto, num arquivo que o Librarian não lê. Das 47 (G1): no inteiro, lacuna acima do limite. **Com a verdade no projeto, a conta dá `candidatos_falsos` no recorte (a tracejada não tem a verdade) e `ambigua` no inteiro (a lacuna acima do limite com verdade no projeto, `tools/precisao/portao.js:74`): pela RD-226, é artefato do recorte.** A previsão da documentação 5f (`docs/reports/documentacao-5f/parada-1.md:65`, "`candidatos_falsos` nos dois") não valia para essa verdade.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SQLAlchemyMiddleware.get (polar/worker/_sqlalchemy.py:106)"}`, certeza `alta`. `from polar.worker import SQLAlchemyMiddleware` (polar/subscription/tasks.py:19), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod). → categoria pelo portão: **candidatos_falsos** no recorte, **ambigua** no inteiro (**seria artefato do recorte**, RD-226).

### 23. PL-085 · E4 · `polar/models/dispute.py:181` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   173      @property
   174      def evidence_requirements(self) -> list[DisputeEvidenceRequirement]:
   175          return get_evidence_requirements(self.reason)
   176  
   177      @property
   178      def merchant_evidence_due_by(self) -> datetime | None:
   179          # Merchants on the disputes dashboard send evidence to Polar, which needs
   180          # time to review it before the processor's deadline.
>  181          disputes_enabled = self.order.organization.feature_settings.get(
|  182              "disputes_enabled", False
|  183          )
   184          if disputes_enabled and self.evidence_due_by is not None:
   185              return self.evidence_due_by - EVIDENCE_REVIEW_MARGIN
```

- **A ocorrência** `polar/models/dispute.py@6097-6192` (linhas 181–183, `method_call_observed`): `self.order.organization.feature_settings.get( "disputes_enabled", False )`. `self.order.organization.feature_settings.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `Dispute.merchant_evidence_due_by` (method) [verificado].
- **Em volta** (leitura do texto): `def merchant_evidence_due_by(self) -> datetime \| None:` (:178) ⊂ `class Dispute(RecordModel):` (:100).
- **O receptor:** a cadeia `self.order.organization.feature_settings`, em `Dispute.merchant_evidence_due_by` (`polar/models/dispute.py:178`); o último campo é `Organization.feature_settings: Mapped[dict[str, Any]]` (`polar/models/organization.py:797`) [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.dict.get (`builtins.dict.get`). O mypy dá `dict.get` e discorda do Librarian.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: o último elo é o `dict` de `Organization.feature_settings`. O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (o último elo é o dict de Organization.feature_settings.); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 24. PL-087 · E4 · `polar/worker/sqs.py:52` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
    44              for url in queue_urls:
    45                  response = await asyncio.to_thread(
    46                      client.receive_message,
    47                      QueueUrl=url,
    48                      MaxNumberOfMessages=10,
    49                      WaitTimeSeconds=2,
    50                      MessageSystemAttributeNames=["ApproximateReceiveCount"],
    51                  )
>   52                  for message in response.get("Messages", []):
    53                      with sentry_sdk.isolation_scope():
    54                          envelope = parse_envelope(message["Body"])
```

- **A ocorrência** `polar/worker/sqs.py@1657-1685` (linhas 52, `method_call_observed`): `response.get("Messages", [])`. `response.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `_poll_loop` (function) [verificado].
- **Em volta** (leitura do texto): `async def _poll_loop(actors: list[str], max_iterations: int) -> None:` (:35).
- **O receptor:** `response = await asyncio.to_thread(client.receive_message, …)` (`polar/worker/sqs.py:45-50`), em `_poll_loop`: a resposta do `receive_message` do cliente SQS do boto3 [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: typing.Mapping.get (`typing.Mapping.get`). O mypy dá `Mapping.get` (o `TypedDict` do stub do boto3), de fora, e discorda do Librarian.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: a resposta do boto3 é um `dict` (o mypy a lê como um `TypedDict`). O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (a resposta do boto3 é um dict (o mypy a lê como um TypedDict).); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 25. PL-088 · E4 · `tests/subscription/test_endpoints.py:210` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   202              recurring_interval=SubscriptionRecurringInterval.month,
   203              external_id="pro",
   204          )
   205          for product in (old_pro, new_pro, product_second):
   206              await create_active_subscription(
   207                  save_fixture, product=product, customer=customer
   208              )
   209  
>  210          response = await client.get(
|  211              "/v1/subscriptions/", params={"external_product_id": "pro"}
|  212          )
   213  
   214          assert response.status_code == 200
```

- **A ocorrência** `tests/subscription/test_endpoints.py@6749-6844` (linhas 210–212, `method_call_observed`): `client.get( "/v1/subscriptions/", params={"external_product_id": "pro"} )`. `client.get(…)`: o método `get` do cliente HTTP do teste. [verificado]
- **O dono** no grafo do recorte: `TestListSubscriptions.test_external_product_id` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_external_product_id( self, save_fixture: SaveFixture, client: AsyncClient, user_organization: UserOrganiz` (:182) ⊂ `class TestListSubscriptions:` (:76).
- **O receptor:** o parâmetro `client: AsyncClient` (`tests/subscription/test_endpoints.py:185`, em `TestListSubscriptions.test_external_product_id`), com `from httpx2 import AsyncClient` (`:7`) [verificado]. O objeto real vem do fixture `client` (`tests/fixtures/base.py:62`), que cria um `IsolatedSessionTestClient` (`:81`) [verificado].
- **A classe e as bases:** `class IsolatedSessionTestClient(httpx2.AsyncClient)` (`tests/fixtures/base.py:16`), uma subclasse do projeto. Ela define só o `__init__` (`:27`) e o `request` (`:34`), não o `get`: roda o `get` do `httpx2` [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: httpx2._client.AsyncClient.get (`httpx2._client.AsyncClient.get`). O mypy dá `httpx2._client.AsyncClient.get`, de fora, e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** alguma subclasse do projeto sobrescreve o `get`? Não: o objeto é um `IsolatedSessionTestClient`, que só sobrescreve o `request`; o `get` é o do `httpx2`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"httpx2: AsyncClient.get"}`, certeza `alta`. client: AsyncClient, de `from httpx2 import AsyncClient` (tests/subscription/test_endpoints.py:7); o objeto é um IsolatedSessionTestClient (tests/fixtures/base.py:16, criado em :81), subclasse do projeto que sobrescreve request (:34) e não get; roda o get do httpx2. Nenhuma das 5 candidatas get do projeto roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 26. PL-089 · E4 · `polar/kit/crypto.py:36` · fonte obrigatório (Librarian e mypy discordam)

```text
    28      checksum = zlib.crc32(token.encode("utf-8")) & 0xFFFFFFFF
    29      checksum_base62 = _crc32_to_base62(checksum)
    30  
    31      # Concatenate the prefix, token, and checksum
    32      return f"{prefix}{token}{checksum_base62}"
    33  
    34  
    35  def _digest(token: str, secret: str) -> str:
>   36      hash = hmac.new(secret.encode("ascii"), token.encode("ascii"), hashlib.sha256)
    37      return hash.hexdigest()
    38  
```

- **A ocorrência** `polar/kit/crypto.py@1094-1115` (linhas 36, `method_call_observed`): `token.encode("ascii")`. `token.encode("ascii")`. [verificado]
- **O dono** no grafo do recorte: `_digest` (function) [verificado].
- **Em volta** (leitura do texto): `def _digest(token: str, secret: str) -> str:` (:35).
- **O receptor:** o parâmetro `token: str` de `_digest` (`polar/kit/crypto.py:35`) [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 1 na API (o que o portão lê) e 2 no medidor (todas as declarações com o nome) → JSONEncoder.encode (polar/worker/_encoder.py:18) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.str.encode (`builtins.str.encode`). O mypy dá `str.encode` e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → JSONEncoder.encode (polar/worker/_encoder.py:18) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com `JSONEncoder.encode (polar/worker/_encoder.py:18)`, o único método `encode` do projeto (há também a função `encode` em `polar/kit/jwt.py:49`, no nível do módulo); o objeto é uma `str` [verificado].
- **A pergunta que decide:** o receptor é uma `str`? Sim: o `encode` é de fora.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: str.encode"}`, certeza `alta`. token: str (polar/kit/crypto.py:35); str.encode é do Python. A candidata JSONEncoder.encode não roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 27. PL-090 · E4 · `polar/models/merchant_migration.py:184` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   176  
   177          Whitelist the specific public fields rather than dumping the credentials
   178          blob, so secrets can't leak by accident. The fields vary by provider.
   179          """
   180          if not self.source_credentials:
   181              return None
   182          if self.source_platform == MerchantMigrationSourcePlatform.lemon_squeezy:
   183              return {
>  184                  "store_id": self.source_credentials.get("store_id"),
   185                  "store_name": self.source_credentials.get("store_name"),
   186              }
```

- **A ocorrência** `polar/models/merchant_migration.py@6920-6959` (linhas 184, `method_call_observed`): `self.source_credentials.get("store_id")`. `self.source_credentials.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `MerchantMigration.source` (method) [verificado].
- **Em volta** (leitura do texto): `def source(self) -> dict[str, Any] \| None:` (:174) ⊂ `class MerchantMigration(RecordModel):` (:76).
- **O receptor:** `self.source_credentials`, em `MerchantMigration.source` (`polar/models/merchant_migration.py:174`); o campo é `Mapped[dict[str, Any]]` (`:103`) [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.dict.get (`builtins.dict.get`). O mypy dá `dict.get` e discorda do Librarian.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: um JSONB mapeado como `dict`. O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (um JSONB mapeado como dict.); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 28. PL-091 · E4 · `tests/order/test_endpoints.py:105` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
    97              amounts={"usd": 1000},
    98              duration=DiscountDuration.forever,
    99              organization=organization,
   100          )
   101          await create_order(
   102              save_fixture, product=product, customer=customer, discount=discount
   103          )
   104  
>  105          response = await client.get("/v1/orders/")
   106  
   107          assert response.status_code == 200
```

- **A ocorrência** `tests/order/test_endpoints.py@3203-3228` (linhas 105, `method_call_observed`): `client.get("/v1/orders/")`. `client.get(…)`: o método `get` do cliente HTTP do teste. [verificado]
- **O dono** no grafo do recorte: `TestListOrders.test_fixed_discount` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_fixed_discount( self, save_fixture: SaveFixture, client: AsyncClient, user_organization: UserOrganization` (:85) ⊂ `class TestListOrders:` (:49).
- **O receptor:** o parâmetro `client: AsyncClient` (`tests/order/test_endpoints.py:88`, em `TestListOrders.test_fixed_discount`), com `from httpx2 import AsyncClient` (`:6`) [verificado]. O objeto real vem do fixture `client` (`tests/fixtures/base.py:62`), que cria um `IsolatedSessionTestClient` (`:81`) [verificado].
- **A classe e as bases:** `class IsolatedSessionTestClient(httpx2.AsyncClient)` (`tests/fixtures/base.py:16`), uma subclasse do projeto. Ela define só o `__init__` (`:27`) e o `request` (`:34`), não o `get`: roda o `get` do `httpx2` [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: httpx2._client.AsyncClient.get (`httpx2._client.AsyncClient.get`). O mypy dá `httpx2._client.AsyncClient.get`, de fora, e discorda do Librarian; o fonte dá razão ao mypy.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** alguma subclasse do projeto sobrescreve o `get`? Não: o objeto é um `IsolatedSessionTestClient`, que só sobrescreve o `request`; o `get` é o do `httpx2`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"httpx2: AsyncClient.get"}`, certeza `alta`. client: AsyncClient, de `from httpx2 import AsyncClient` (tests/order/test_endpoints.py:6); o objeto é um IsolatedSessionTestClient (tests/fixtures/base.py:16, criado em :81), subclasse do projeto que sobrescreve request (:34) e não get; roda o get do httpx2. Nenhuma das 5 candidatas get do projeto roda. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 29. PL-092 · E4 · `polar/order/tasks.py:531` · fonte obrigatório (das 47; mypy sem alvo) · arquivo não lido (RD-227)

```text
   523  
   524  @actor(
   525      actor_name="order.process_stale_payment_lock",
   526      priority=TaskPriority.MEDIUM,
   527  )
   528  async def process_stale_payment_lock(
   529      order_id: Annotated[uuid.UUID, LoggableField],
   530  ) -> None:
>  531      session = SQLAlchemyMiddleware.get()
   532      order_repository = OrderRepository.from_session(session)
   533      order = await order_repository.get_by_id(
```

- **A ocorrência** `polar/order/tasks.py@18310-18336` (linhas 531, `method_call_observed`): `SQLAlchemyMiddleware.get()`. `SQLAlchemyMiddleware.get()`: o método `get`, chamado pela classe, em `process_stale_payment_lock`. [verificado]
- **O dono** no grafo do recorte: `process_stale_payment_lock` (function) [verificado].
- **Em volta** (leitura do texto): `async def process_stale_payment_lock( order_id: Annotated[uuid.UUID, LoggableField], ) -> None:` (:528).
- **O receptor:** a classe `SQLAlchemyMiddleware`, por `from polar.worker import SQLAlchemyMiddleware` (`polar/order/tasks.py:26`, no import entre parênteses aberto em `:24`), reexportada de `polar/worker/_sqlalchemy.py` (`polar/worker/__init__.py:30`) [verificado].
- **A classe e as bases:** `class SQLAlchemyMiddleware(dramatiq.Middleware)` (`polar/worker/_sqlalchemy.py:101`); `get` é `@classmethod` (`:106`, o `def` em `:107`, `-> AsyncSession`). **O arquivo não é lido** pelo leitor de Python (o `except A, B:` da `:33`, RD-227): a classe e o método não estão no grafo, nem no recorte nem no inteiro. As 5 candidatas do Librarian são outros `get` do projeto [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável", o `@classmethod`); decide o fonte.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual corpo roda? O `SQLAlchemyMiddleware.get` do projeto, num arquivo que o Librarian não lê. Das 47 (G1): no inteiro, lacuna acima do limite. **Com a verdade no projeto, a conta dá `candidatos_falsos` no recorte (a tracejada não tem a verdade) e `ambigua` no inteiro (a lacuna acima do limite com verdade no projeto, `tools/precisao/portao.js:74`): pela RD-226, é artefato do recorte.** A previsão da documentação 5f (`docs/reports/documentacao-5f/parada-1.md:65`, "`candidatos_falsos` nos dois") não valia para essa verdade.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SQLAlchemyMiddleware.get (polar/worker/_sqlalchemy.py:106)"}`, certeza `alta`. `from polar.worker import SQLAlchemyMiddleware` (polar/order/tasks.py:26), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod). → categoria pelo portão: **candidatos_falsos** no recorte, **ambigua** no inteiro (**seria artefato do recorte**, RD-226).

### 30. PL-093 · E4 · `polar/models/custom_field.py:191` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   183      )
   184  
   185      __mapper_args__ = {
   186          "polymorphic_identity": CustomFieldType.number,
   187          "polymorphic_load": "inline",
   188      }
   189  
   190      def get_field_definition(self, required: bool) -> tuple[Any, Any]:
>  191          ge = self.properties.get("ge")
   192          le = self.properties.get("le")
   193          return (
```

- **A ocorrência** `polar/models/custom_field.py@5949-5974` (linhas 191, `method_call_observed`): `self.properties.get("ge")`. `self.properties.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `CustomFieldNumber.get_field_definition` (method) [verificado].
- **Em volta** (leitura do texto): `def get_field_definition(self, required: bool) -> tuple[Any, Any]:` (:190) ⊂ `class CustomFieldNumber(CustomField):` (:177).
- **O receptor:** `self.properties`, em `CustomFieldNumber.get_field_definition` (`polar/models/custom_field.py:190`); o campo é `Mapped[CustomFieldNumberProperties]` (`:181`), um `TypedDict` (`:73`) [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: typing.Mapping.get (`typing.Mapping.get`). O mypy dá `Mapping.get` (o `TypedDict`), de fora, e discorda do Librarian.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: um `TypedDict` sobre JSONB é um `dict` em tempo de execução. O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (um TypedDict sobre JSONB é um dict em tempo de execução.); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 31. PL-094 · E4 · `polar/models/member.py:97` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
    89      @declared_attr
    90      def customer(cls) -> Mapped["Customer"]:
    91          return relationship("Customer", lazy="raise", back_populates="members")
    92  
    93      async def get_oauth_account(
    94          self, account_id: str, platform: CustomerOAuthPlatform
    95      ) -> CustomerOAuthAccount | None:
    96          account_key = platform.get_account_key(account_id)
>   97          oauth_account_data = self._oauth_accounts.get(account_key)
    98          if oauth_account_data is None:
    99              return None
```

- **A ocorrência** `polar/models/member.py@3419-3456` (linhas 97, `method_call_observed`): `self._oauth_accounts.get(account_key)`. `self._oauth_accounts.get(…)`: o método `get`. [verificado]
- **O dono** no grafo do recorte: `Member.get_oauth_account` (method) [verificado].
- **Em volta** (leitura do texto): `async def get_oauth_account( self, account_id: str, platform: CustomerOAuthPlatform ) -> CustomerOAuthAccount \| None:` (:93) ⊂ `class Member(RecordModel):` (:25).
- **O receptor:** `self._oauth_accounts`, em `Member.get_oauth_account` (`polar/models/member.py:93`); o campo é `Mapped[dict[str, dict[str, Any]]]` (`:85`) [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome) → SubscriptionService.get (polar/subscription/service.py:763) [method]; ResourceServiceReader.get (polar/kit/services.py:19) [method]; JobQueueManager.get (polar/worker/_enqueue.py:380) [method]; RedisMiddleware.get (polar/worker/_redis.py:33) [method]; HTTPXMiddleware.get (polar/worker/_httpx.py:38) [method] [verificado, no grafo].
- **O mypy:** externo: builtins.dict.get (`builtins.dict.get`). O mypy dá `dict.get` e discorda do Librarian.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **No fonte:** O Librarian dá uma tracejada com as 5 candidatas `get` do projeto que um receptor pode alcançar (a API conta 5; o medidor, 7, com as 2 funções de endpoint, parada-2.md, seção 7).
- **A pergunta que decide:** o receptor é um dicionário? Sim: um JSONB mapeado como `dict`. O `get` é o do `dict`, de fora. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade `externo`, a conta dá `candidatos_falsos` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"builtins: dict.get"}`, certeza `alta`. O receptor é um dict (um JSONB mapeado como dict.); dict.get é do Python. Nenhuma das 5 candidatas get do projeto roda. → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 32. PL-057 · E3 · `tests/invoice/test_render.py:32`

```text
    24          number="12345",
    25          date=datetime.datetime(2025, 1, 1, 0, 0, 0, tzinfo=datetime.UTC),
    26          seller_name="Polar Software Inc",
    27          seller_address=Address(
    28              line1="123 Polar St",
    29              city="San Francisco",
    30              state="CA",
    31              postal_code="94107",
>   32              country=CountryAlpha2("US"),
    33          ),
    34          customer_name="John Doe",
```

- **A ocorrência** `tests/invoice/test_render.py@863-876` (linhas 32, `call_observed`): `CountryAlpha2`. Nome simples `CountryAlpha2("US")`. [verificado]
- **O dono** no grafo do recorte: `invoice` (function) [verificado].
- **Em volta** (leitura do texto): `def invoice() -> Invoice:` (:22).
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → CountryAlpha2 (polar/kit/address.py:49) [class] [verificado, no grafo].
- **O mypy:** CountryAlpha2 (polar/kit/address.py:49) (`polar.kit.address.CountryAlpha2`). O mypy dá a classe de `:49`, porque lê o ramo do `TYPE_CHECKING`; concorda com o Librarian, mas contra o que roda.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CountryAlpha2 (polar/kit/address.py:49) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.kit.address import CountryAlpha2` (`tests/invoice/test_render.py:16`). Em `polar/kit/address.py`, a `class CountryAlpha2(StrEnum)` da linha 49 está dentro de `if TYPE_CHECKING:` (`:47`): só o verificador de tipos a vê. Em tempo de execução vale o `else:` (`:54`): `CountryAlpha2 = Annotated[StrEnum("CountryAlpha2", […]), WithJsonSchema(…)]` (`:55`), uma variável do projeto com uma enum montada pelo `StrEnum` de fora. Chamar o `Annotated` roda primeiro o `__call__` do alias do `typing`, que chama o `EnumType.__call__` do Python, e este procura o membro `"US"`; os dois são de fora. No grafo há os dois: a classe de `:49` e a variável de `:55` [verificado].
- **A pergunta que decide:** que corpo roda? Nenhum do projeto: a classe de `:49` não existe em tempo de execução; roda a máquina da `enum` do Python sobre uma enum que o projeto monta na variável de `:55`. **Decisão do usuário (15/12/2026):** a verdade é o que roda; um nome que só existe para o verificador de tipos (`if TYPE_CHECKING:`) não é alvo.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"enum: EnumType.__call__ sobre a StrEnum montada em CountryAlpha2 (polar/kit/address.py:55; Annotated)"}`, certeza `alta`. A class CountryAlpha2 de polar/kit/address.py:49 fica sob `if TYPE_CHECKING:` e não existe em tempo de execução; o nome vale Annotated[StrEnum("CountryAlpha2", …)] (:55), e a chamada roda o __call__ do alias do typing, que chama o EnumType.__call__ do Python; os dois são de fora. Pela decisão do usuário (15/12/2026), um nome que só existe para o verificador de tipos não é alvo. O mypy dá a classe de :49 (o ramo do TYPE_CHECKING). → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 33. PL-063 · E3 · `tests/order/test_service.py:5911`

```text
  5903          order = await create_order(
  5904              save_fixture,
  5905              product=product,
  5906              customer=customer,
  5907              subscription=subscription,
  5908              status=OrderStatus.pending,
  5909          )
  5910          payment_method = await create_payment_method(save_fixture, customer=customer)
> 5911          payment_method.set_deleted_at()
  5912          await save_fixture(payment_method)
  5913  
```

- **A ocorrência** `tests/order/test_service.py@213650-213681` (linhas 5911, `method_call_observed`): `payment_method.set_deleted_at()`. `payment_method.set_deleted_at()`. [verificado]
- **O dono** no grafo do recorte: `TestProcessDunningOrder.test_process_dunning_order_soft_deleted_payment_method` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_process_dunning_order_soft_deleted_payment_method( self, enqueue_job_mock: MagicMock, session: AsyncSessi` (:5890) ⊂ `class TestProcessDunningOrder:` (:5793).
- **O receptor:** `payment_method = await create_payment_method(save_fixture, customer=customer)` (`tests/order/test_service.py:5910`); `create_payment_method` devolve `PaymentMethod` (`tests/fixtures/random_objects.py:2571-2579`) [verificado].
- **A classe e as bases:** `class PaymentMethod(RecordModel)` (`polar/models/payment_method.py:26`); `class RecordModel(IDModel, TimestampedModel)` (`polar/kit/db/models/base.py:107`); `TimestampedModel.set_deleted_at` (`:67`), o único `def set_deleted_at` do `server/` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → TimestampedModel.set_deleted_at (polar/kit/db/models/base.py:67) [method] [verificado, no grafo].
- **O mypy:** TimestampedModel.set_deleted_at (polar/kit/db/models/base.py:67) (`polar.kit.db.models.base.TimestampedModel.set_deleted_at`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → TimestampedModel.set_deleted_at (polar/kit/db/models/base.py:67) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** alguma classe no caminho sobrescreve? Não: há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"TimestampedModel.set_deleted_at (polar/kit/db/models/base.py:67)"}`, certeza `alta`. payment_method é um PaymentMethod (tests/fixtures/random_objects.py:2579), que herda de RecordModel e TimestampedModel; set_deleted_at só existe em polar/kit/db/models/base.py:67. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 34. PL-064 · E3 · `tests/order/test_service.py:2141`

```text
  2133          organization: Organization,
  2134          product: Product,
  2135          setup: ProrationFixture,
  2136          payment_method: PaymentMethod,
  2137      ) -> None:
  2138          customer = await create_customer(
  2139              save_fixture,
  2140              organization=organization,
> 2141              billing_address=Address(country=CountryAlpha2("FR")),
  2142          )
  2143          subscription = await create_active_subscription(
```

- **A ocorrência** `tests/order/test_service.py@77361-77374` (linhas 2141, `call_observed`): `CountryAlpha2`. Nome simples `CountryAlpha2("FR")`. [verificado]
- **O dono** no grafo do recorte: `TestCreateSubscriptionOrder.test_cycle_proration_discount` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_cycle_proration_discount( self, calculate_tax_mock: MagicMock, enqueue_job_mock: MagicMock, save_fixture:` (:2127) ⊂ `class TestCreateSubscriptionOrder:` (:1457).
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → CountryAlpha2 (polar/kit/address.py:49) [class] [verificado, no grafo].
- **O mypy:** CountryAlpha2 (polar/kit/address.py:49) (`polar.kit.address.CountryAlpha2`). O mypy dá a classe de `:49`, porque lê o ramo do `TYPE_CHECKING`; concorda com o Librarian, mas contra o que roda.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CountryAlpha2 (polar/kit/address.py:49) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.kit.address import CountryAlpha2` (`tests/order/test_service.py:52`). Em `polar/kit/address.py`, a `class CountryAlpha2(StrEnum)` da linha 49 está dentro de `if TYPE_CHECKING:` (`:47`): só o verificador de tipos a vê. Em tempo de execução vale o `else:` (`:54`): `CountryAlpha2 = Annotated[StrEnum("CountryAlpha2", […]), WithJsonSchema(…)]` (`:55`), uma variável do projeto com uma enum montada pelo `StrEnum` de fora. Chamar o `Annotated` roda primeiro o `__call__` do alias do `typing`, que chama o `EnumType.__call__` do Python, e este procura o membro `"FR"`; os dois são de fora. No grafo há os dois: a classe de `:49` e a variável de `:55` [verificado].
- **A pergunta que decide:** que corpo roda? Nenhum do projeto: a classe de `:49` não existe em tempo de execução; roda a máquina da `enum` do Python sobre uma enum que o projeto monta na variável de `:55`. **Decisão do usuário (15/12/2026):** a verdade é o que roda; um nome que só existe para o verificador de tipos (`if TYPE_CHECKING:`) não é alvo.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"enum: EnumType.__call__ sobre a StrEnum montada em CountryAlpha2 (polar/kit/address.py:55; Annotated)"}`, certeza `alta`. A class CountryAlpha2 de polar/kit/address.py:49 fica sob `if TYPE_CHECKING:` e não existe em tempo de execução; o nome vale Annotated[StrEnum("CountryAlpha2", …)] (:55), e a chamada roda o __call__ do alias do typing, que chama o EnumType.__call__ do Python; os dois são de fora. Pela decisão do usuário (15/12/2026), um nome que só existe para o verificador de tipos não é alvo. O mypy dá a classe de :49 (o ramo do TYPE_CHECKING). → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 35. PL-067 · E3 · `tests/order/test_service.py:1836`

```text
  1828          save_fixture: SaveFixture,
  1829          session: AsyncSession,
  1830          product: Product,
  1831          organization: Organization,
  1832      ) -> None:
  1833          customer = await create_customer(
  1834              save_fixture,
  1835              organization=organization,
> 1836              billing_address=Address(country=CountryAlpha2("FR")),
  1837          )
  1838          subscription = await create_active_subscription(
```

- **A ocorrência** `tests/order/test_service.py@63999-64012` (linhas 1836, `call_observed`): `CountryAlpha2`. Nome simples `CountryAlpha2("FR")`. [verificado]
- **O dono** no grafo do recorte: `TestCreateSubscriptionOrder.test_cycle_no_payment_method` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_cycle_no_payment_method( self, calculate_tax_mock: MagicMock, enqueue_job_mock: MagicMock, save_fixture: ` (:1824) ⊂ `class TestCreateSubscriptionOrder:` (:1457).
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → CountryAlpha2 (polar/kit/address.py:49) [class] [verificado, no grafo].
- **O mypy:** CountryAlpha2 (polar/kit/address.py:49) (`polar.kit.address.CountryAlpha2`). O mypy dá a classe de `:49`, porque lê o ramo do `TYPE_CHECKING`; concorda com o Librarian, mas contra o que roda.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → CountryAlpha2 (polar/kit/address.py:49) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.kit.address import CountryAlpha2` (`tests/order/test_service.py:52`). Em `polar/kit/address.py`, a `class CountryAlpha2(StrEnum)` da linha 49 está dentro de `if TYPE_CHECKING:` (`:47`): só o verificador de tipos a vê. Em tempo de execução vale o `else:` (`:54`): `CountryAlpha2 = Annotated[StrEnum("CountryAlpha2", […]), WithJsonSchema(…)]` (`:55`), uma variável do projeto com uma enum montada pelo `StrEnum` de fora. Chamar o `Annotated` roda primeiro o `__call__` do alias do `typing`, que chama o `EnumType.__call__` do Python, e este procura o membro `"FR"`; os dois são de fora. No grafo há os dois: a classe de `:49` e a variável de `:55` [verificado].
- **A pergunta que decide:** que corpo roda? Nenhum do projeto: a classe de `:49` não existe em tempo de execução; roda a máquina da `enum` do Python sobre uma enum que o projeto monta na variável de `:55`. **Decisão do usuário (15/12/2026):** a verdade é o que roda; um nome que só existe para o verificador de tipos (`if TYPE_CHECKING:`) não é alvo.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"enum: EnumType.__call__ sobre a StrEnum montada em CountryAlpha2 (polar/kit/address.py:55; Annotated)"}`, certeza `alta`. A class CountryAlpha2 de polar/kit/address.py:49 fica sob `if TYPE_CHECKING:` e não existe em tempo de execução; o nome vale Annotated[StrEnum("CountryAlpha2", …)] (:55), e a chamada roda o __call__ do alias do typing, que chama o EnumType.__call__ do Python; os dois são de fora. Pela decisão do usuário (15/12/2026), um nome que só existe para o verificador de tipos não é alvo. O mypy dá a classe de :49 (o ramo do TYPE_CHECKING). → categoria pelo portão: **candidatos_falsos** no recorte, **candidatos_falsos** no inteiro.

### 36. PL-068 · E3 · `tests/subscription/test_service_units.py:523`

```text
   515              )
   516  
   517          assert subscription.product == unit_product
   518          assert subscription.units == 3
   519          pending = subscription.pending_update
   520          assert pending is not None
   521          assert pending.units == 2
   522  
>  523          updated = pending.apply_update()
   524  
   525          assert updated.product == other_product
```

- **A ocorrência** `tests/subscription/test_service_units.py@19528-19550` (linhas 523, `method_call_observed`): `pending.apply_update()`. `pending.apply_update()`. [verificado]
- **O dono** no grafo do recorte: `TestUnitProductChange.test_scheduled_switch_away_from_unit_product_clears_units_on_apply` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_scheduled_switch_away_from_unit_product_clears_units_on_apply( self, session: AsyncSession, save_fixture:` (:479) ⊂ `class TestUnitProductChange:` (:424).
- **O receptor:** `pending = subscription.pending_update` (`tests/subscription/test_service_units.py:519`), com `assert pending is not None` (`:520`); `Subscription.pending_update` é a relação `Mapped["SubscriptionUpdate | None"]` (`polar/models/subscription.py:394-395`) [verificado].
- **A classe e as bases:** `class SubscriptionUpdate(RecordModel)` (`polar/models/subscription_update.py:22`), sem subclasses no `server/`; `apply_update` em `:131`, o único do `server/` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionUpdate.apply_update (polar/models/subscription_update.py:131) [method] [verificado, no grafo].
- **O mypy:** SubscriptionUpdate.apply_update (polar/models/subscription_update.py:131) (`polar.models.subscription_update.SubscriptionUpdate.apply_update`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionUpdate.apply_update (polar/models/subscription_update.py:131) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** o tipo, depois do `assert`, é `SubscriptionUpdate`? Sim; há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionUpdate.apply_update (polar/models/subscription_update.py:131)"}`, certeza `alta`. pending = subscription.pending_update, relação Mapped["SubscriptionUpdate | None"] (polar/models/subscription.py:394-395), estreitada pelo assert (tests/subscription/test_service_units.py:519-520); apply_update só em polar/models/subscription_update.py:131. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 37. PL-075 · E3 · `polar/models/user.py:124`

```text
   116      async def get_access_token(self) -> str:
   117          if self.access_token_encrypted is None:
   118              raise ValueError("access_token_encrypted is required")
   119          return await self.access_token_encrypted.decrypt(id=str(self.id))
   120  
   121      async def get_refresh_token(self) -> str | None:
   122          if self.refresh_token_encrypted is None:
   123              return None
>  124          return await self.refresh_token_encrypted.decrypt(id=str(self.id))
   125  
   126      async def to_dataclass(self, scope: list[str]) -> OAuth2EnrollmentDataclass:
```

- **A ocorrência** `polar/models/user.py@4033-4086` (linhas 124, `method_call_observed`): `self.refresh_token_encrypted.decrypt(id=str(self.id))`. `self.refresh_token_encrypted.decrypt(id=str(self.id))`. [verificado]
- **O dono** no grafo do recorte: `OAuthAccount.get_refresh_token` (method) [verificado].
- **Em volta** (leitura do texto): `async def get_refresh_token(self) -> str \| None:` (:121) ⊂ `class OAuthAccount(RecordModel):` (:68).
- **O receptor:** `self.refresh_token_encrypted`, em `OAuthAccount.get_refresh_token` (`polar/models/user.py:121`), depois de `if self.refresh_token_encrypted is None:` (`:122`); o campo é `Mapped[EncryptedString | None] = mapped_column(…)` (`:84`) [verificado].
- **A classe e as bases:** `class EncryptedString:` (`polar/kit/encryption.py:151`), sem subclasses no `server/`; `decrypt` em `:208`, o único `def decrypt` do `server/` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → EncryptedString.decrypt (polar/kit/encryption.py:208) [method] [verificado, no grafo].
- **O mypy:** EncryptedString.decrypt (polar/kit/encryption.py:208) (`polar.kit.encryption.EncryptedString.decrypt`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → EncryptedString.decrypt (polar/kit/encryption.py:208) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** o tipo, depois do `None`, é `EncryptedString`? Sim; há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"EncryptedString.decrypt (polar/kit/encryption.py:208)"}`, certeza `alta`. refresh_token_encrypted é Mapped[EncryptedString | None] (polar/models/user.py:84), com o None tirado antes (:122); decrypt só em polar/kit/encryption.py:208. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 38. PL-082 · E4 · `polar/invoice/generator.py:658`

```text
   650  
   651      def _render_label(self, text: str, **kwargs: Any) -> None:
   652          self.set_font(style="")
   653          self.set_text_color(*self.muted_text_color)
   654          self.cell(h=self.cell_height(), text=self._shape_text(text), **kwargs)
   655          self.set_text_color(*self.primary_text_color)
   656  
   657      def generate(self) -> None:
>  658          self.set_metadata()
   659          self.add_page()
   660          self._render_body()
```

- **A ocorrência** `polar/invoice/generator.py@23887-23906` (linhas 658, `method_call_observed`): `self.set_metadata()`. `self.set_metadata()`. [verificado]
- **O dono** no grafo do recorte: `InvoiceGenerator.generate` (method) [verificado].
- **Em volta** (leitura do texto): `def generate(self) -> None:` (:657) ⊂ `class InvoiceGenerator(FPDF):` (:285).
- **O receptor:** `self`, em `InvoiceGenerator.generate` (`polar/invoice/generator.py:657`; a classe em `:285`) [verificado].
- **A classe e as bases:** `set_metadata` existe em `InvoiceGenerator` (`:871`), `CreditNoteGenerator(InvoiceGenerator)` (`polar/credit_note/generator.py:136`, o método em `:137`) e `ReceiptGenerator(InvoiceGenerator)` (`polar/receipt/generator.py:173`, o método em `:286`). As duas subclasses não sobrescrevem `generate`: um `CreditNoteGenerator` ou um `ReceiptGenerator` roda esta linha com o próprio `set_metadata`. Não há outras subclasses de `InvoiceGenerator` no `server/` [verificado].
- **O Librarian (recorte):** tracejada `homonym` DISPATCH_BODIES, `basis` `type`, `candidates` 3 na API (o que o portão lê) → InvoiceGenerator.set_metadata (polar/invoice/generator.py:871) [method]; CreditNoteGenerator.set_metadata (polar/credit_note/generator.py:137) [method]; ReceiptGenerator.set_metadata (polar/receipt/generator.py:286) [method] [verificado, no grafo].
- **O mypy:** InvoiceGenerator.set_metadata (polar/invoice/generator.py:871) (`polar.invoice.generator.InvoiceGenerator.set_metadata`). O mypy dá `InvoiceGenerator.set_metadata` (o tipo estático) e não vê o despacho; o Librarian dá as 3 (`DISPATCH_BODIES`).
- **O inteiro:** tracejada `homonym` DISPATCH_BODIES → InvoiceGenerator.set_metadata (polar/invoice/generator.py:871); CreditNoteGenerator.set_metadata (polar/credit_note/generator.py:137); ReceiptGenerator.set_metadata (polar/receipt/generator.py:286) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** alguma subclasse sobrescreve? Sim, duas, e herdam o `generate`: os 3 corpos podem rodar (pergunta 5). É uma das 3 linhas da RD-209 (`:658`), que já saem tracejadas.
- **PROPOSTA** (do agente; aguarda o usuário): `{"ambigua":["InvoiceGenerator.set_metadata (polar/invoice/generator.py:871)","CreditNoteGenerator.set_metadata (polar/credit_note/generator.py:137)","ReceiptGenerator.set_metadata (polar/receipt/generator.py:286)"],"observacao":"despacho polimórfico: as duas subclasses sobrescrevem set_metadata e herdam generate"}`, certeza `alta`. self em InvoiceGenerator.generate (polar/invoice/generator.py:657); CreditNoteGenerator e ReceiptGenerator sobrescrevem set_metadata e herdam generate, então os 3 corpos podem rodar. O mypy dá só o tipo estático. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 39. PL-086 · E4 · `polar/billing_entry/service.py:201`

```text
   193                              credits=credits,
   194                              net=max(Decimal(0), usage - credits),
   195                          ),
   196                          cutoff=reducer_cutoff,
   197                      )
   198                  span.set_attribute(
   199                      "quantities",
   200                      {
>  201                          str(meter_id): comparisons[meter_id].to_dict()
   202                          if meter_id in comparisons
   203                          else {"legacy": legacy[meter_id].to_dict(), "reducer": None}
```

- **A ocorrência** `polar/billing_entry/service.py@7766-7797` (linhas 201, `method_call_observed`): `comparisons[meter_id].to_dict()`. `comparisons[meter_id].to_dict()`. [verificado]
- **O dono** no grafo do recorte: `BillingEntryService._create_order_items` (method) [verificado].
- **Em volta** (leitura do texto): `async def _create_order_items( self, session: AsyncSession, subscription: Subscription, line_items: AsyncIterable[ tuple` (:94) ⊂ `class BillingEntryService:` (:92).
- **O receptor:** `comparisons: dict[uuid.UUID, Comparison] = {}` (`polar/billing_entry/service.py:182`), em `BillingEntryService._create_order_items` [verificado].
- **A classe e as bases:** `class Comparison` (dataclass, `polar/billing_entry/comparison.py:73-74`), sem subclasses no `server/`; `to_dict` em `:91`. As outras candidatas, `Quantities.to_dict` (`:42`) e `Address.to_dict` (`polar/kit/address.py:273`), são de outras classes [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 3 na API (o que o portão lê) → Quantities.to_dict (polar/billing_entry/comparison.py:42) [method]; Comparison.to_dict (polar/billing_entry/comparison.py:91) [method]; Address.to_dict (polar/kit/address.py:273) [method] [verificado, no grafo].
- **O mypy:** Comparison.to_dict (polar/billing_entry/comparison.py:91) (`polar.billing_entry.comparison.Comparison.to_dict`). 
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → Quantities.to_dict (polar/billing_entry/comparison.py:42); Comparison.to_dict (polar/billing_entry/comparison.py:91); Address.to_dict (polar/kit/address.py:273) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é o tipo do valor do dicionário? `Comparison`; há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"Comparison.to_dict (polar/billing_entry/comparison.py:91)"}`, certeza `alta`. comparisons: dict[uuid.UUID, Comparison] (polar/billing_entry/service.py:182); Comparison.to_dict em polar/billing_entry/comparison.py:91, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 40. PL-095 · E4 · `polar/models/order_item.py:106`

```text
    98              amount = price.price_amount
    99          elif isinstance(price, ProductPriceCustom):
   100              assert amount is not None, "amount must be provided for custom prices"
   101          elif isinstance(price, ProductPriceSeatUnit):
   102              assert seats is not None, "seats must be provided for seat-based prices"
   103              amount = price.calculate_amount(seats)
   104          elif isinstance(price, ProductPriceUnit):
   105              assert units is not None, "units must be provided for unit-based prices"
>  106              amount = price.calculate_amount(units)
   107          return cls(
   108              label=label
```

- **A ocorrência** `polar/models/order_item.py@4162-4191` (linhas 106, `method_call_observed`): `price.calculate_amount(units)`. `price.calculate_amount(units)` (o exemplo 2 da documentação 5f, seção 8.3). [verificado]
- **O dono** no grafo do recorte: `OrderItem.from_price` (method) [verificado].
- **Em volta** (leitura do texto): `def from_price( cls, price: ProductPrice, tax_amount: int, amount: int \| None = None, seats: int \| None = None, units: i` (:88) ⊂ `class OrderItem(RecordModel):` (:23).
- **O receptor:** o parâmetro `price: ProductPrice` de `OrderItem.from_price` (`polar/models/order_item.py:90`), estreitado por `elif isinstance(price, ProductPriceUnit):` (`:104`) [verificado].
- **A classe e as bases:** `class ProductPriceUnit(TieredPrice, ProductPrice)` (`polar/models/product_price.py:452`), com `calculate_amount` em `:488`; nenhuma subclasse de `ProductPriceUnit` no `server/`. A outra candidata, `ProductPriceSeatUnit.calculate_amount` (`:432`), é de uma classe irmã (`:405`), que o `isinstance` exclui [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 2 na API (o que o portão lê) → ProductPriceSeatUnit.calculate_amount (polar/models/product_price.py:432) [method]; ProductPriceUnit.calculate_amount (polar/models/product_price.py:488) [method] [verificado, no grafo].
- **O mypy:** ProductPriceUnit.calculate_amount (polar/models/product_price.py:488) (`polar.models.product_price.ProductPriceUnit.calculate_amount`). O mypy dá `ProductPriceUnit.calculate_amount`, pelo estreitamento; o Librarian não lê o `isinstance` e dá as duas.
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → ProductPriceSeatUnit.calculate_amount (polar/models/product_price.py:432); ProductPriceUnit.calculate_amount (polar/models/product_price.py:488) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** depois do `isinstance`, qual corpo roda? O de `ProductPriceUnit` (pergunta 3).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"ProductPriceUnit.calculate_amount (polar/models/product_price.py:488)"}`, certeza `alta`. O isinstance de polar/models/order_item.py:104 estreita price para ProductPriceUnit (polar/models/product_price.py:452), cujo calculate_amount está em :488, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.
