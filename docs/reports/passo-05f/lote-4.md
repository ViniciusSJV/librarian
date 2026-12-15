# Passo 5f, lote 4: E8 e E10 e E11 (41 chamadas)

**Sessão de validação do passo 5f, Parada 4** (15/12/2026; spec-05f, itens 1 a 3; RD-226, RD-227, RD-231). O fonte é o clone do Polar inteiro em `C:\Users\beatl\librarian-gabaritos\polar\server\` (`d15f7e7`, limpo). As respostas são as mesmas dos lotes anteriores: o recorte (run `20261210-054244`), o inteiro (run `20261210-060311`, o local do alvo pelo id), o mypy 2.4.1 (o registro do 5e) e a API (`api-201-v2.json`). Gerado por `dados/monta-lote.js` a partir de `dados/extrai.js` e `dados/notas-lote-4.json`. As linhas dos imports são as do nome.

**E8** (25): os receptores `*_service` e de repositório. **E10** (15) e **E11** (1): pesam os alvos fora do recorte, e é aqui que aparecem quase todos os artefatos (RD-226): a ficha diz a categoria nos dois lados. **N** marca as 6 `order_service.…`, cujo arquivo o leitor de Python não lê (RD-227).

**A linha do alvo** é a que o portão mostra (`show`, `tools/precisao/portao.js:28`): a do `start_line` da declaração, a do decorador num método decorado. Num método com `@overload`, é a do corpo, que é o que roda.

**Fonte obrigatório** (RD-231): 28 de 41, marcadas com **F** e listadas primeiro (o porquê na coluna "obrig."). As outras 13 podem ser conferidas sobre a tabela. **N** marca as que tocam um arquivo que o leitor de Python não entende (RD-227).

As duas últimas colunas são suas: **verdade** (`ok`, ou a correção: o alvo como `Rótulo (caminho:linha)`, `externo: …` ou `ambígua: …`) e **como conferiu** (`fonte` ou `tabela`). A coluna "proposta" é do agente: **PROPOSTA**, não verdade (DEC-22).

| # | id | obrig. | ARQUIVO:linha | texto | Librarian (recorte) | mypy | inteiro | proposta | verdade | como conferiu |
|---:|---|---|---|---|---|---|---|---|---|---|
| 1 | PL-151 | **F** (Librarian e mypy discordam) **N** | `polar/order/tasks.py:583` | `order_service.void_pending_orders_for_subscription(session, subscripti` | lacuna `NO_CANDIDATE_IN_PROJECT` | fora_do_recorte:polar.order.service.OrderService.void_pending_orders_for_subscription | igual | PROPOSTA: alvo: OrderService.void_pending_orders_for_subscription (polar/order/service.py:3471) (alta) | ok | fonte |
| 2 | PL-152 | **F** (das 47) | `tests/subscription/test_service.py:6044` | `subscription_service.update( ` | tracejada `homonym` SAME_NAME_CANDIDATES → RepositoryProtocol.update (polar/kit/repository/base.py:104); RepositoryBase.update (polar/kit/repository/base.py:220); SubscriptionService.update (polar/subscription/service.py:2156) | SubscriptionService.update (polar/subscription/service.py:2156) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: SubscriptionService.update (polar/subscription/service.py:2156) (alta) | ok | fonte |
| 3 | PL-155 | **F** (das 47) | `tests/subscription/test_service.py:5963` | `subscription_service.list( ` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.list (polar/subscription/service.py:637) | SubscriptionService.list (polar/subscription/service.py:637) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: SubscriptionService.list (polar/subscription/service.py:637) (alta) | ok | fonte |
| 4 | PL-156 | **F** (das 47) | `tests/subscription/test_service.py:440` | `subscription_service.create( ` | tracejada `homonym` SAME_NAME_CANDIDATES → RepositoryProtocol.create (polar/kit/repository/base.py:102); RepositoryBase.create (polar/kit/repository/base.py:212); SubscriptionService.create (polar/subscription/service.py:783) | SubscriptionService.create (polar/subscription/service.py:783) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: SubscriptionService.create (polar/subscription/service.py:783) (alta) | ok | fonte |
| 5 | PL-158 | **F** (Librarian e mypy discordam) **N** | `tests/order/test_service.py:5114` | `order_service.handle_payment_failure(session, order)` | lacuna `NO_CANDIDATE_IN_PROJECT` | fora_do_recorte:polar.order.service.OrderService.handle_payment_failure | igual | PROPOSTA: alvo: OrderService.handle_payment_failure (polar/order/service.py:3664) (alta) | ok | fonte |
| 6 | PL-159 | **F** (das 47) | `tests/subscription/test_service.py:5864` | `subscription_service.list( ` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.list (polar/subscription/service.py:637) | SubscriptionService.list (polar/subscription/service.py:637) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: SubscriptionService.list (polar/subscription/service.py:637) (alta) | ok | fonte |
| 7 | PL-164 | **F** (das 47) | `tests/subscription/test_service.py:5614` | `subscription_service._send_webhook( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionService._send_webhook (polar/subscription/service.py:4853) | SubscriptionService._send_webhook (polar/subscription/service.py:4853) | **difere** (G3): tracejada `homonym` SAME_NAME_CANDIDATES → ProductService._send_webhook (polar/product/service.py:1158); DiscountService._send_webhook (polar/discount/service.py:600); SubscriptionService._send_webhook (polar/subscription/service.py:4853); DisputeService._send_webhook (polar/dispute/service.py:364); BenefitGrantService._send_webhook (polar/benefit/grant/service.py:1033) | PROPOSTA: alvo: SubscriptionService._send_webhook (polar/subscription/service.py:4853) (alta) | ok | fonte |
| 8 | PL-165 | **F** (das 47) | `tests/subscription/test_service.py:8159` | `subscription_service.update_product( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionService.update_product (polar/subscription/service.py:2532) | SubscriptionService.update_product (polar/subscription/service.py:2532) | **difere** (G3): tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.update_product (polar/subscription/service.py:2532); CustomerSubscriptionService.update_product (polar/customer_portal/service/subscription.py:308) | PROPOSTA: alvo: SubscriptionService.update_product (polar/subscription/service.py:2532) (alta) | ok | fonte |
| 9 | PL-167 | **F** (Librarian e mypy discordam) **N** | `tests/order/test_service.py:6433` | `order_service.trigger_payment(session, order, payment_method)` | lacuna `NO_CANDIDATE_IN_PROJECT` | fora_do_recorte:polar.order.service.OrderService.trigger_payment | igual | PROPOSTA: alvo: OrderService.trigger_payment (polar/order/service.py:2135) (alta) | ok | fonte |
| 10 | PL-168 | **F** (das 47) | `tests/subscription/test_service_prorations.py:1330` | `subscription_service.update_product( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionService.update_product (polar/subscription/service.py:2532) | SubscriptionService.update_product (polar/subscription/service.py:2532) | **difere** (G3): tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.update_product (polar/subscription/service.py:2532); CustomerSubscriptionService.update_product (polar/customer_portal/service/subscription.py:308) | PROPOSTA: alvo: SubscriptionService.update_product (polar/subscription/service.py:2532) (alta) | ok | fonte |
| 11 | PL-170 | **F** (Librarian e mypy discordam) **N** | `tests/order/test_service.py:9616` | `order_service._on_order_paid(session, order)` | lacuna `NO_CANDIDATE_IN_PROJECT` | fora_do_recorte:polar.order.service.OrderService._on_order_paid | igual | PROPOSTA: alvo: OrderService._on_order_paid (polar/order/service.py:3515) (alta) | ok | fonte |
| 12 | PL-171 | **F** (das 47) | `polar/subscription/tasks.py:114` | `subscription_service.cycle(session, ctx, subscription)` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.cycle (polar/subscription/service.py:1359) | SubscriptionService.cycle (polar/subscription/service.py:1359) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: SubscriptionService.cycle (polar/subscription/service.py:1359) (alta) | ok | fonte |
| 13 | PL-172 | **F** (Librarian e mypy discordam) **N** | `tests/order/test_service.py:6920` | `order_service.trigger_payment(session, order, payment_method)` | lacuna `NO_CANDIDATE_IN_PROJECT` | fora_do_recorte:polar.order.service.OrderService.trigger_payment | igual | PROPOSTA: alvo: OrderService.trigger_payment (polar/order/service.py:2135) (alta) | ok | fonte |
| 14 | PL-174 | **F** (das 47) | `polar/order/tasks.py:412` | `repository.get_by_id(order_id, options=repository.get_eager_options())` | tracejada `homonym` SAME_NAME_CANDIDATES → RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:322); RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:332); RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:343) | RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:322) | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:343) (alta) | ok | fonte |
| 15 | PL-175 | **F** (Librarian e mypy discordam) **N** | `tests/order/test_service.py:6463` | `order_service.trigger_payment(session, order, payment_method)` | lacuna `NO_CANDIDATE_IN_PROJECT` | fora_do_recorte:polar.order.service.OrderService.trigger_payment | igual | PROPOSTA: alvo: OrderService.trigger_payment (polar/order/service.py:2135) (alta) | ok | fonte |
| 16 | PL-186 | **F** (das 47; Librarian e mypy discordam) | `polar/order/amounts.py:70` | `tax_calculation_service.calculate( ` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:polar.tax.calculation.TaxCalculationService.calculate | **difere** (G2a): tracejada `homonym` SAME_NAME_CANDIDATES → TaxServiceProtocol.calculate (polar/tax/calculation/base.py:200); TaxCalculationService.calculate (polar/tax/calculation/__init__.py:86); StripeTaxService.calculate (polar/tax/calculation/stripe.py:109); Tiers.calculate (polar/product/tiers.py:79); NumeralTaxService.calculate (polar/tax/calculation/numeral.py:191) | PROPOSTA: alvo: TaxCalculationService.calculate (polar/tax/calculation/__init__.py:86) (alta) | ok | fonte |
| 17 | PL-187 | **F** (das 47; Librarian e mypy discordam) | `polar/subscription/service.py:3720` | `organization_repository.get_by_id( ` | tracejada `homonym` SAME_NAME_CANDIDATES → RepositoryIDMixin.get_by_id (polar/kit/repository/base.py:292); RepositoryIDMixin.get_by_id (polar/kit/repository/base.py:302); RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:322); RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:332); RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:343); RepositoryIDMixin.get_by_id (polar/kit/repository/base.py:283) | fora_do_recorte:polar.organization.repository.OrganizationRepository.get_by_id | **difere** (G1): lacuna `ABOVE_CANDIDATE_LIMIT` | PROPOSTA: alvo: OrganizationRepository.get_by_id (polar/organization/repository.py:141) (alta) | ok | fonte |
| 18 | PL-189 | **F** (das 47; Librarian e mypy discordam) | `polar/worker/aws_lambda.py:31` | `configure_logging` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:polar.logging.configure | **difere** (G2a): cheia `import` → configure (polar/logging.py:197) | PROPOSTA: alvo: configure (polar/logging.py:197) (alta) | ok | fonte |
| 19 | PL-191 | **F** (das 47; Librarian e mypy discordam) | `tests/order/test_endpoints.py:350` | `create_order` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:tests.fixtures.random_objects.create_order | **difere** (G2a): cheia `import` → create_order (tests/fixtures/random_objects.py:1125) | PROPOSTA: alvo: create_order (tests/fixtures/random_objects.py:1125) (alta) | ok | fonte |
| 20 | PL-192 | **F** (das 47; mypy sem alvo) | `polar/receipt/service.py:43` | `PaymentRepository.from_session(session)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → RepositoryBase.from_session (polar/kit/repository/base.py:243) | sem alvo (variavel) | **difere** (G2a): cheia `type` → RepositoryBase.from_session (polar/kit/repository/base.py:243) | PROPOSTA: alvo: RepositoryBase.from_session (polar/kit/repository/base.py:243) (alta) | ok | fonte |
| 21 | PL-193 | **F** (das 47; Librarian e mypy discordam) | `tests/subscription/test_service.py:3664` | `create_active_subscription` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:tests.fixtures.random_objects.create_active_subscription | **difere** (G2a): cheia `import` → create_active_subscription (tests/fixtures/random_objects.py:1454) | PROPOSTA: alvo: create_active_subscription (tests/fixtures/random_objects.py:1454) (alta) | ok | fonte |
| 22 | PL-194 | **F** (das 47; Librarian e mypy discordam) | `tests/order/test_service.py:476` | `create_order` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:tests.fixtures.random_objects.create_order | **difere** (G2a): cheia `import` → create_order (tests/fixtures/random_objects.py:1125) | PROPOSTA: alvo: create_order (tests/fixtures/random_objects.py:1125) (alta) | ok | fonte |
| 23 | PL-195 | **F** (das 47; Librarian e mypy discordam) | `tests/subscription/test_endpoints.py:478` | `create_product` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:tests.fixtures.random_objects.create_product | **difere** (G2a): cheia `import` → create_product (tests/fixtures/random_objects.py:562) | PROPOSTA: alvo: create_product (tests/fixtures/random_objects.py:562) (alta) | ok | fonte |
| 24 | PL-196 | **F** (das 47; Librarian e mypy discordam) | `tests/subscription/test_endpoints.py:377` | `create_canceled_subscription` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:tests.fixtures.random_objects.create_canceled_subscription | **difere** (G2a): cheia `import` → create_canceled_subscription (tests/fixtures/random_objects.py:1494) | PROPOSTA: alvo: create_canceled_subscription (tests/fixtures/random_objects.py:1494) (alta) | ok | fonte |
| 25 | PL-197 | **F** (das 47; Librarian e mypy discordam) | `polar/subscription/service.py:900` | `customer_repository.get_readable_by_id( ` | tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionRepository.get_readable_by_id (polar/subscription/repository.py:680); OrderRepository.get_readable_by_id (polar/order/repository.py:329) | fora_do_recorte:polar.customer.repository.CustomerRepository.get_readable_by_id | **difere** (G3): tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionRepository.get_readable_by_id (polar/subscription/repository.py:680); OrderRepository.get_readable_by_id (polar/order/repository.py:329); MeterRepository.get_readable_by_id (polar/meter/repository.py:117); CustomerRepository.get_readable_by_id (polar/customer/repository.py:376); ProductPriceRepository.get_readable_by_id (polar/product/repository.py:671); CatalogMigrationRepository.get_readable_by_id (polar/catalog_migration/repository.py:29) | PROPOSTA: alvo: CustomerRepository.get_readable_by_id (polar/customer/repository.py:376) (alta) | ok | fonte |
| 26 | PL-199 | **F** (das 47; Librarian e mypy discordam) | `polar/subscription/service.py:2556` | `is_seat_price` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:polar.product.guard.is_seat_price | **difere** (G2a): cheia `import` → is_seat_price (polar/product/guard.py:61) | PROPOSTA: alvo: is_seat_price (polar/product/guard.py:61) (alta) | ok | fonte |
| 27 | PL-200 | **F** (das 47; Librarian e mypy discordam) | `tests/subscription/test_endpoints.py:3117` | `create_subscription` | lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`) | fora_do_recorte:tests.fixtures.random_objects.create_subscription | **difere** (G2a): cheia `import` → create_subscription (tests/fixtures/random_objects.py:1308) | PROPOSTA: alvo: create_subscription (tests/fixtures/random_objects.py:1308) (alta) | ok | fonte |
| 28 | PL-201 | **F** (das 47; Librarian e mypy discordam) | `polar/subscription/service.py:2678` | `effective_proration_behavior.is_immediate()` | lacuna `NO_CANDIDATE_IN_PROJECT` | fora_do_recorte:polar.enums.SubscriptionProrationBehavior.is_immediate | **difere** (G2a): tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionProrationBehavior.is_immediate (polar/enums.py:121) | PROPOSTA: alvo: SubscriptionProrationBehavior.is_immediate (polar/enums.py:121) (alta) | ok | fonte |
| 29 | PL-153 | — | `tests/subscription/test_service.py:2552` | `billing_entry_repository.get_pending_by_subscription( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) | BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) | igual | PROPOSTA: alvo: BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) (alta) | ok | tabela |
| 30 | PL-154 | — | `tests/subscription/test_service.py:4283` | `subscription_service.pause(session, ctx, subscription)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionService.pause (polar/subscription/service.py:3399) | SubscriptionService.pause (polar/subscription/service.py:3399) | igual | PROPOSTA: alvo: SubscriptionService.pause (polar/subscription/service.py:3399) (alta) | ok | tabela |
| 31 | PL-157 | — | `tests/subscription/test_service.py:3575` | `subscription_service.cycle_meters(session, subscription)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionService.cycle_meters (polar/subscription/service.py:2031) | SubscriptionService.cycle_meters (polar/subscription/service.py:2031) | igual | PROPOSTA: alvo: SubscriptionService.cycle_meters (polar/subscription/service.py:2031) (alta) | ok | tabela |
| 32 | PL-160 | — | `tests/subscription/test_repository.py:309` | `repository.get_by_customers_and_meter([seat_holder.id], meter.id)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) | SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) | igual | PROPOSTA: alvo: SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) (alta) | ok | tabela |
| 33 | PL-161 | — | `tests/subscription/test_service.py:8956` | `subscription_service.update_trial( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionService.update_trial (polar/subscription/service.py:2918) | SubscriptionService.update_trial (polar/subscription/service.py:2918) | igual | PROPOSTA: alvo: SubscriptionService.update_trial (polar/subscription/service.py:2918) (alta) | ok | tabela |
| 34 | PL-162 | — | `tests/subscription/test_service.py:2094` | `billing_entry_repository.get_pending_by_subscription( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) | BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) | igual | PROPOSTA: alvo: BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) (alta) | ok | tabela |
| 35 | PL-163 | — | `tests/subscription/test_repository.py:156` | `repository.get_by_customers_and_meter([customer.id], meter.id)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) | SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) | igual | PROPOSTA: alvo: SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) (alta) | ok | tabela |
| 36 | PL-166 | — | `tests/subscription/test_service.py:11720` | `subscription_update_repository.get_unapplied_by_subscription_id( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionUpdateRepository.get_unapplied_by_subscription_id (polar/subscription/repository.py:1246) | SubscriptionUpdateRepository.get_unapplied_by_subscription_id (polar/subscription/repository.py:1246) | igual | PROPOSTA: alvo: SubscriptionUpdateRepository.get_unapplied_by_subscription_id (polar/subscription/repository.py:1246) (alta) | ok | tabela |
| 37 | PL-169 | — | `tests/subscription/test_repository.py:511` | `repository.get_subscriptions_needing_trial_conversion_reminder( ` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionRepository.get_subscriptions_needing_trial_conversion_reminder (polar/subscription/repository.py:845) | SubscriptionRepository.get_subscriptions_needing_trial_conversion_reminder (polar/subscription/repository.py:845) | igual | PROPOSTA: alvo: SubscriptionRepository.get_subscriptions_needing_trial_conversion_reminder (polar/subscription/repository.py:845) (alta) | ok | tabela |
| 38 | PL-173 | — | `tests/invoice/test_service.py:94` | `invoice_service.compute_order_checksum(order_with_billing)` | tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → InvoiceService.compute_order_checksum (polar/invoice/service.py:42) | InvoiceService.compute_order_checksum (polar/invoice/service.py:42) | igual | PROPOSTA: alvo: InvoiceService.compute_order_checksum (polar/invoice/service.py:42) (alta) | ok | tabela |
| 39 | PL-188 | — | `polar/models/pledge.py:150` | `TIMESTAMP` | para fora (`import`) | externo: sqlalchemy.sql.sqltypes.TIMESTAMP | igual | PROPOSTA: externo: sqlalchemy: TIMESTAMP (alta) | ok | tabela |
| 40 | PL-190 | — | `polar/models/support_case.py:148` | `ForeignKey` | para fora (`import`) | externo: sqlalchemy.sql.schema.ForeignKey | igual | PROPOSTA: externo: sqlalchemy: ForeignKey (alta) | ok | tabela |
| 41 | PL-198 | — | `polar/models/discount.py:81` | `ForeignKey` | para fora (`import`) | externo: sqlalchemy.sql.schema.ForeignKey | igual | PROPOSTA: externo: sqlalchemy: ForeignKey (alta) | ok | tabela |

## As fichas

Em cada ficha: o trecho do fonte (`>` marca a linha da chamada; `|`, as outras linhas da ocorrência), a ocorrência inteira pelos bytes da `occKey`, o dono no grafo do recorte, o que há em volta, o receptor, a classe e as bases, as respostas, a pergunta que decide e a PROPOSTA. A categoria ao lado da proposta é a conta do portão (`classify`, `tools/precisao/portao.js:72-80`, copiada em `dados/categoria.js`) se a proposta for aceita.

### 1. PL-151 · E8 · `polar/order/tasks.py:583` · fonte obrigatório (Librarian e mypy discordam) · arquivo não lido (RD-227)

```text
   575      subscription_repository = SubscriptionRepository.from_session(session)
   576      subscription = await subscription_repository.get_by_id(
   577          subscription_id, options=subscription_repository.get_eager_options()
   578      )
   579      if subscription is None:
   580          raise SubscriptionDoesNotExist(subscription_id)
   581  
   582      try:
>  583          await order_service.void_pending_orders_for_subscription(session, subscription)
   584      except PaymentAlreadyInProgress:
   585          # Retry because we might be currently processing the last order of the subscription
```

- **A ocorrência** `polar/order/tasks.py@20288-20361` (linhas 583, `method_call_observed`): `order_service.void_pending_orders_for_subscription(session, subscription)`. `order_service.void_pending_orders_for_subscription(…)`: o método `void_pending_orders_for_subscription`. [verificado]
- **O dono** no grafo do recorte: `void_pending_orders_for_subscription` (function) [verificado].
- **Em volta** (leitura do texto): `async def void_pending_orders_for_subscription( subscription_id: Annotated[uuid.UUID, LoggableField], ) -> None:` (:570).
- **O receptor:** `order_service`, por `from .service import order as order_service` (`polar/order/tasks.py:40`); em `polar/order/service.py:4028`, o objeto é `order = OrderService()` [verificado].
- **A classe e as bases:** `class OrderService` (`polar/order/service.py:396`), sem bases e sem subclasses no `server/`; `void_pending_orders_for_subscription` em `:3471` [verificado]. **O arquivo não é lido** pelo leitor de Python (o `except A, B:` da `:2775`, RD-227): a classe e o método não estão no grafo, nem no recorte nem no inteiro. A função do mesmo nome em `polar/order/tasks.py:570`, que contém esta chamada, é outra [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) e 1 no medidor (todas as declarações com o nome) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.order.service.OrderService.void_pending_orders_for_subscription (`polar.order.service.OrderService.void_pending_orders_for_subscription`). O mypy dá o alvo, num arquivo que o Librarian não lê; o fonte lhe dá razão.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `OrderService`, criado no próprio módulo; há um corpo só. O Librarian dá lacuna porque o arquivo não é lido: a conta dá `sem_candidato` nos dois, e não é artefato.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"OrderService.void_pending_orders_for_subscription (polar/order/service.py:3471)"}`, certeza `alta`. order_service é OrderService() (polar/order/service.py:4028), importado em polar/order/tasks.py:40; void_pending_orders_for_subscription em polar/order/service.py:3471, sem subclasses. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 2. PL-152 · E8 · `tests/subscription/test_service.py:6044` · fonte obrigatório (das 47)

```text
  6036              save_fixture,
  6037              organization=organization,
  6038              recurring_interval=SubscriptionRecurringInterval.month,
  6039          )
  6040  
  6041          async with SubscriptionUpdateContext(
  6042              session, subscription, subscription_service
  6043          ) as ctx:
> 6044              updated = await subscription_service.update(
| 6045                  session,
| 6046                  ctx,
| 6047                  subscription,
| 6048                  update=SubscriptionUpdateBase(product_id=new_product.id),
| 6049              )
  6050  
  6051          assert updated.product == new_product
```

- **A ocorrência** `tests/subscription/test_service.py@226722-226919` (linhas 6044–6049, `method_call_observed`): `subscription_service.update( session, ctx, subscription, update=SubscriptionUpdateBase(product_id=new_product.id), )`. `subscription_service.update(…)`: o método `update`. [verificado]
- **O dono** no grafo do recorte: `TestUpdate.test_product_update_prorate` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_product_update_prorate( self, session: AsyncSession, save_fixture: SaveFixture, customer: Customer, organ` (:6020) ⊂ `class TestUpdate:` (:6019).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service.py:127`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `update` em `:2156` [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 3 na API (o que o portão lê) e 5 no medidor (todas as declarações com o nome) → RepositoryProtocol.update (polar/kit/repository/base.py:104) [method]; RepositoryBase.update (polar/kit/repository/base.py:220) [method]; SubscriptionService.update (polar/subscription/service.py:2156) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.update (polar/subscription/service.py:2156) (`polar.subscription.service.SubscriptionService.update`). 
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade no projeto, a conta dá `ambigua` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.update (polar/subscription/service.py:2156)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; update em polar/subscription/service.py:2156, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 3. PL-155 · E8 · `tests/subscription/test_service.py:5963` · fonte obrigatório (das 47)

```text
  5955          )
  5956  
  5957          for query, expected in [
  5958              ("customer.second", by_customer),
  5959              (str(by_id.id), by_id),
  5960              (str(customer_second.id), by_customer),
  5961              (external_id, by_external_id),
  5962          ]:
> 5963              results, count = await subscription_service.list(
| 5964                  session,
| 5965                  auth_subject,
| 5966                  query=query,
| 5967                  pagination=PaginationParams(1, 10),
| 5968              )
  5969              assert count == 1
  5970              assert results[0].id == expected.id
```

- **A ocorrência** `tests/subscription/test_service.py@224272-224453` (linhas 5963–5968, `method_call_observed`): `subscription_service.list( session, auth_subject, query=query, pagination=PaginationParams(1, 10), )`. `subscription_service.list(…)`: o método `list`. [verificado]
- **O dono** no grafo do recorte: `TestList.test_query_filter` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_query_filter( self, auth_subject: AuthSubject[User], session: AsyncSession, save_fixture: SaveFixture, us` (:5928) ⊂ `class TestList:` (:5843).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service.py:127`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `list` em `:637` [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 1 na API (o que o portão lê) e 3 no medidor (todas as declarações com o nome) → SubscriptionService.list (polar/subscription/service.py:637) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.list (polar/subscription/service.py:637) (`polar.subscription.service.SubscriptionService.list`). 
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade no projeto, a conta dá `ambigua` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.list (polar/subscription/service.py:637)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; list em polar/subscription/service.py:637, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 4. PL-156 · E8 · `tests/subscription/test_service.py:440` · fonte obrigatório (das 47)

```text
   432                  product_id=product.id, external_customer_id=customer.external_id
   433              )
   434              if external_customer
   435              else SubscriptionCreateCustomer(
   436                  product_id=product.id, customer_id=customer.id
   437              )
   438          )
   439  
>  440          subscription = await subscription_service.create(
|  441              session, subscription_create, auth_subject
|  442          )
   443  
   444          assert subscription.status == SubscriptionStatus.trialing
```

- **A ocorrência** `tests/subscription/test_service.py@15402-15497` (linhas 440–442, `method_call_observed`): `subscription_service.create( session, subscription_create, auth_subject )`. `subscription_service.create(…)`: o método `create`. [verificado]
- **O dono** no grafo do recorte: `TestCreate.test_valid_trial` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_valid_trial( self, save_fixture: SaveFixture, session: AsyncSession, auth_subject: AuthSubject[User], pro` (:409) ⊂ `class TestCreate:` (:294).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service.py:127`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `create` em `:783` [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 3 na API (o que o portão lê) e 6 no medidor (todas as declarações com o nome) → RepositoryProtocol.create (polar/kit/repository/base.py:102) [method]; RepositoryBase.create (polar/kit/repository/base.py:212) [method]; SubscriptionService.create (polar/subscription/service.py:783) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.create (polar/subscription/service.py:783) (`polar.subscription.service.SubscriptionService.create`). 
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade no projeto, a conta dá `ambigua` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.create (polar/subscription/service.py:783)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; create em polar/subscription/service.py:783, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 5. PL-158 · E8 · `tests/order/test_service.py:5114` · fonte obrigatório (Librarian e mypy discordam) · arquivo não lido (RD-227)

```text
  5106          order.next_payment_attempt_at = None
  5107          await save_fixture(order)
  5108  
  5109          mock_mark_past_due = mocker.patch(
  5110              "polar.subscription.service.subscription.mark_past_due"
  5111          )
  5112  
  5113          # When
> 5114          result_order = await order_service.handle_payment_failure(session, order)
  5115  
  5116          # Then
```

- **A ocorrência** `tests/order/test_service.py@185045-185097` (linhas 5114, `method_call_observed`): `order_service.handle_payment_failure(session, order)`. `order_service.handle_payment_failure(…)`: o método `handle_payment_failure`. [verificado]
- **O dono** no grafo do recorte: `TestHandlePaymentFailure.test_first_dunning_attempt_skips_ended_subscription` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_first_dunning_attempt_skips_ended_subscription( self, session: AsyncSession, save_fixture: SaveFixture, c` (:5082) ⊂ `class TestHandlePaymentFailure:` (:4686).
- **O receptor:** `order_service`, por `from polar.order.service import order as order_service` (`tests/order/test_service.py:117`); em `polar/order/service.py:4028`, o objeto é `order = OrderService()`. Nenhum mock desse método no corpo deste teste [verificado].
- **A classe e as bases:** `class OrderService` (`polar/order/service.py:396`), sem bases e sem subclasses no `server/`; `handle_payment_failure` em `:3664` [verificado]. **O arquivo não é lido** pelo leitor de Python (o `except A, B:` da `:2775`, RD-227): a classe e o método não estão no grafo, nem no recorte nem no inteiro.
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.order.service.OrderService.handle_payment_failure (`polar.order.service.OrderService.handle_payment_failure`). O mypy dá o alvo, num arquivo que o Librarian não lê; o fonte lhe dá razão.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `OrderService`, criado no próprio módulo; há um corpo só. O Librarian dá lacuna porque o arquivo não é lido: a conta dá `sem_candidato` nos dois, e não é artefato.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"OrderService.handle_payment_failure (polar/order/service.py:3664)"}`, certeza `alta`. order_service é OrderService() (polar/order/service.py:4028), importado em tests/order/test_service.py:117; handle_payment_failure em polar/order/service.py:3664, sem subclasses. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 6. PL-159 · E8 · `tests/subscription/test_service.py:5864` · fonte obrigatório (das 47)

```text
  5856              customer=customer,
  5857              started_at=datetime(2023, 1, 1, tzinfo=UTC),
  5858              ended_at=datetime(2023, 6, 15, tzinfo=UTC),
  5859          )
  5860  
  5861          # then
  5862          session.expunge_all()
  5863  
> 5864          results, count = await subscription_service.list(
| 5865              session, auth_subject, pagination=PaginationParams(1, 10)
| 5866          )
  5867  
  5868          assert len(results) == 0
```

- **A ocorrência** `tests/subscription/test_service.py@221120-221228` (linhas 5864–5866, `method_call_observed`): `subscription_service.list( session, auth_subject, pagination=PaginationParams(1, 10) )`. `subscription_service.list(…)`: o método `list`. [verificado]
- **O dono** no grafo do recorte: `TestList.test_user_not_organization_member` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_user_not_organization_member( self, auth_subject: AuthSubject[User], session: AsyncSession, save_fixture:` (:5845) ⊂ `class TestList:` (:5843).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service.py:127`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `list` em `:637` [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 1 na API (o que o portão lê) e 3 no medidor (todas as declarações com o nome) → SubscriptionService.list (polar/subscription/service.py:637) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.list (polar/subscription/service.py:637) (`polar.subscription.service.SubscriptionService.list`). 
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade no projeto, a conta dá `ambigua` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.list (polar/subscription/service.py:637)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; list em polar/subscription/service.py:637, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 7. PL-164 · E8 · `tests/subscription/test_service.py:5614` · fonte obrigatório (das 47)

```text
  5606          product: Product,
  5607          subscription: Subscription,
  5608          webhook_service_send_mock: AsyncMock,
  5609      ) -> None:
  5610          product.deleted_at = utc_now()
  5611          await save_fixture(product)
  5612          session.expunge_all()
  5613  
> 5614          await subscription_service._send_webhook(
| 5615              session, subscription, WebhookEventType.subscription_updated
| 5616          )
  5617  
  5618          webhook_service_send_mock.assert_not_called()
```

- **A ocorrência** `tests/subscription/test_service.py@213325-213445` (linhas 5614–5616, `method_call_observed`): `subscription_service._send_webhook( session, subscription, WebhookEventType.subscription_updated )`. `subscription_service._send_webhook(…)`: o método `_send_webhook`. [verificado]
- **O dono** no grafo do recorte: `TestSendWebhook.test_product_deleted` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_product_deleted( self, session: AsyncSession, save_fixture: SaveFixture, product: Product, subscription: ` (:5602) ⊂ `class TestSendWebhook:` (:5601).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service.py:127`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `_send_webhook` em `:4853` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionService._send_webhook (polar/subscription/service.py:4853) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService._send_webhook (polar/subscription/service.py:4853) (`polar.subscription.service.SubscriptionService._send_webhook`). 
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → ProductService._send_webhook (polar/product/service.py:1158); DiscountService._send_webhook (polar/discount/service.py:600); SubscriptionService._send_webhook (polar/subscription/service.py:4853); DisputeService._send_webhook (polar/dispute/service.py:364); BenefitGrantService._send_webhook (polar/benefit/grant/service.py:1033) — **difere** do recorte em resolution, reason, alvos (grupo G3) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. Das 47 (G3): no inteiro há mais candidatas, e a verdade está nas duas listas: `ambigua` nos dois. Nenhum mock de `_send_webhook` neste teste (os 2 do arquivo ficam em outros testes, `:13069` e `:13096`).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService._send_webhook (polar/subscription/service.py:4853)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; _send_webhook em polar/subscription/service.py:4853, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 8. PL-165 · E8 · `tests/subscription/test_service.py:8159` · fonte obrigatório (das 47)

```text
  8151              current_period_start=current_period_start,
  8152              current_period_end=current_period_end,
  8153          )
  8154          assert len(subscription.prices) == 1
  8155  
  8156          async with SubscriptionUpdateContext(
  8157              session, subscription, subscription_service
  8158          ) as ctx:
> 8159              updated_subscription = await subscription_service.update_product(
| 8160                  session,
| 8161                  ctx,
| 8162                  subscription,
| 8163                  product_id=product.id,
| 8164                  proration_behavior=SubscriptionProrationBehavior.next_period,
| 8165              )
  8166  
  8167          assert updated_subscription.product == product_recurring_multiple_currencies
```

- **A ocorrência** `tests/subscription/test_service.py@304641-304890` (linhas 8159–8165, `method_call_observed`): `subscription_service.update_product( session, ctx, subscription, product_id=product.id, proration_behavior=SubscriptionProrationBehavior.next_period, )`. `subscription_service.update_product(…)`: o método `update_product`. [verificado]
- **O dono** no grafo do recorte: `TestUpdateProduct.test_next_period_behavior_changed_current_period_end` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_next_period_behavior_changed_current_period_end( self, session: AsyncSession, save_fixture: SaveFixture, ` (:8134) ⊂ `class TestUpdateProduct:` (:6823).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service.py:127`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `update_product` em `:2532` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionService.update_product (polar/subscription/service.py:2532) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.update_product (polar/subscription/service.py:2532) (`polar.subscription.service.SubscriptionService.update_product`). 
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.update_product (polar/subscription/service.py:2532); CustomerSubscriptionService.update_product (polar/customer_portal/service/subscription.py:308) — **difere** do recorte em resolution, reason, alvos (grupo G3) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. Das 47 (G3): no inteiro há mais candidatas, e a verdade está nas duas listas: `ambigua` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.update_product (polar/subscription/service.py:2532)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; update_product em polar/subscription/service.py:2532, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 9. PL-167 · E8 · `tests/order/test_service.py:6433` · fonte obrigatório (Librarian e mypy discordam) · arquivo não lido (RD-227)

```text
  6425              message="Your card was declined.",
  6426              param="card",
  6427              code="card_declined",
  6428          )
  6429          stripe_service_mock.create_payment_intent.side_effect = card_error
  6430  
  6431          # When/Then
  6432          with pytest.raises(PaymentFailed):
> 6433              await order_service.trigger_payment(session, order, payment_method)
  6434  
  6435          # Verify lock is released on failure
```

- **A ocorrência** `tests/order/test_service.py@232184-232245` (linhas 6433, `method_call_observed`): `order_service.trigger_payment(session, order, payment_method)`. `order_service.trigger_payment(…)`: o método `trigger_payment`. [verificado]
- **O dono** no grafo do recorte: `TestTriggerPayment.test_card_error_raises_card_payment_failed` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_card_error_raises_card_payment_failed( self, stripe_service_mock: MagicMock, session: AsyncSession, save_` (:6405) ⊂ `class TestTriggerPayment:` (:6219).
- **O receptor:** `order_service`, por `from polar.order.service import order as order_service` (`tests/order/test_service.py:117`); em `polar/order/service.py:4028`, o objeto é `order = OrderService()`. Nenhum mock desse método no corpo deste teste [verificado].
- **A classe e as bases:** `class OrderService` (`polar/order/service.py:396`), sem bases e sem subclasses no `server/`; `trigger_payment` em `:2135` [verificado]. **O arquivo não é lido** pelo leitor de Python (o `except A, B:` da `:2775`, RD-227): a classe e o método não estão no grafo, nem no recorte nem no inteiro.
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) e 1 no medidor (todas as declarações com o nome) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.order.service.OrderService.trigger_payment (`polar.order.service.OrderService.trigger_payment`). O mypy dá o alvo, num arquivo que o Librarian não lê; o fonte lhe dá razão.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `OrderService`, criado no próprio módulo; há um corpo só. O Librarian dá lacuna porque o arquivo não é lido: a conta dá `sem_candidato` nos dois, e não é artefato.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"OrderService.trigger_payment (polar/order/service.py:2135)"}`, certeza `alta`. order_service é OrderService() (polar/order/service.py:4028), importado em tests/order/test_service.py:117; trigger_payment em polar/order/service.py:2135, sem subclasses. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 10. PL-168 · E8 · `tests/subscription/test_service_prorations.py:1330` · fonte obrigatório (das 47)

```text
  1322              previous_period_end = subscription.current_period_end
  1323  
  1324              frozen_time.move_to(time_of_update)
  1325  
  1326              # Actually update subscription
  1327              async with SubscriptionUpdateContext(
  1328                  session, subscription, subscription_service
  1329              ) as ctx:
> 1330                  updated_subscription = await subscription_service.update_product(
| 1331                      session,
| 1332                      ctx,
| 1333                      subscription,
| 1334                      product_id=new_product.id,
| 1335                      discount=new_discount_arg,
| 1336                      proration_behavior=SubscriptionProrationBehavior.prorate,
| 1337                  )
  1338  
  1339              billing_entry_repository = BillingEntryRepository.from_session(session)
```

- **A ocorrência** `tests/subscription/test_service_prorations.py@56459-56780` (linhas 1330–1337, `method_call_observed`): `subscription_service.update_product( session, ctx, subscription, product_id=new_product.id, discount=new_discount_arg, proration_behavior=SubscriptionProrationBehavior.prorate, )`. `subscription_service.update_product(…)`: o método `update_product`. [verificado]
- **O dono** no grafo do recorte: `TestUpdateProductProrations.test_proration_with_discount_change` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_proration_with_discount_change( self, old_discount: tuple[DiscountType, int] \| None, new_discount: tuple[` (:1240) ⊂ `class TestUpdateProductProrations:` (:154).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service_prorations.py:43`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `update_product` em `:2532` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionService.update_product (polar/subscription/service.py:2532) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.update_product (polar/subscription/service.py:2532) (`polar.subscription.service.SubscriptionService.update_product`). 
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionService.update_product (polar/subscription/service.py:2532); CustomerSubscriptionService.update_product (polar/customer_portal/service/subscription.py:308) — **difere** do recorte em resolution, reason, alvos (grupo G3) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. Das 47 (G3): no inteiro há mais candidatas, e a verdade está nas duas listas: `ambigua` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.update_product (polar/subscription/service.py:2532)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service_prorations.py:43; update_product em polar/subscription/service.py:2532, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 11. PL-170 · E8 · `tests/order/test_service.py:9616` · fonte obrigatório (Librarian e mypy discordam) · arquivo não lido (RD-227)

```text
  9608          order = await create_order(
  9609              save_fixture,
  9610              product=product,
  9611              customer=customer,
  9612              subscription=subscription,
  9613              billing_reason=billing_reason,
  9614          )
  9615  
> 9616          await order_service._on_order_paid(session, order)
  9617  
  9618          assert (
```

- **A ocorrência** `tests/order/test_service.py@342919-342963` (linhas 9616, `method_call_observed`): `order_service._on_order_paid(session, order)`. `order_service._on_order_paid(…)`: o método `_on_order_paid`. [verificado]
- **O dono** no grafo do recorte: `TestSubscriptionRenewalNotification.test_enqueued_for_renewal_orders` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_enqueued_for_renewal_orders( self, billing_reason: OrderBillingReasonInternal, enqueue_job_mock: MagicMoc` (:9596) ⊂ `class TestSubscriptionRenewalNotification:` (:9588).
- **O receptor:** `order_service`, por `from polar.order.service import order as order_service` (`tests/order/test_service.py:117`); em `polar/order/service.py:4028`, o objeto é `order = OrderService()`. Nenhum mock desse método no corpo deste teste [verificado].
- **A classe e as bases:** `class OrderService` (`polar/order/service.py:396`), sem bases e sem subclasses no `server/`; `_on_order_paid` em `:3515` [verificado]. **O arquivo não é lido** pelo leitor de Python (o `except A, B:` da `:2775`, RD-227): a classe e o método não estão no grafo, nem no recorte nem no inteiro.
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.order.service.OrderService._on_order_paid (`polar.order.service.OrderService._on_order_paid`). O mypy dá o alvo, num arquivo que o Librarian não lê; o fonte lhe dá razão.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `OrderService`, criado no próprio módulo; há um corpo só. O Librarian dá lacuna porque o arquivo não é lido: a conta dá `sem_candidato` nos dois, e não é artefato.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"OrderService._on_order_paid (polar/order/service.py:3515)"}`, certeza `alta`. order_service é OrderService() (polar/order/service.py:4028), importado em tests/order/test_service.py:117; _on_order_paid em polar/order/service.py:3515, sem subclasses. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 12. PL-171 · E8 · `polar/subscription/tasks.py:114` · fonte obrigatório (das 47)

```text
   106              if (
   107                  subscription.organization.can_renew_subscriptions
   108                  and await subscription_service.should_expire_trial(
   109                      session, subscription
   110                  )
   111              ):
   112                  await subscription_service.expire_trial(session, ctx, subscription)
   113              else:
>  114                  await subscription_service.cycle(session, ctx, subscription)
   115  
   116          # A zero-day reactivation period ends the trial and revokes it right away
```

- **A ocorrência** `polar/subscription/tasks.py@3970-4024` (linhas 114, `method_call_observed`): `subscription_service.cycle(session, ctx, subscription)`. `subscription_service.cycle(…)`: o método `cycle`. [verificado]
- **O dono** no grafo do recorte: `subscription_cycle` (function) [verificado].
- **Em volta** (leitura do texto): `async def subscription_cycle( subscription_id: Annotated[uuid.UUID, LoggableField], force: Annotated[bool, LoggableField` (:59).
- **O receptor:** `subscription_service`, por `from .service import subscription as subscription_service` (`polar/subscription/tasks.py:29`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `cycle` em `:1359` [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 1 na API (o que o portão lê) e 2 no medidor (todas as declarações com o nome) → SubscriptionService.cycle (polar/subscription/service.py:1359) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.cycle (polar/subscription/service.py:1359) (`polar.subscription.service.SubscriptionService.cycle`). 
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade no projeto, a conta dá `ambigua` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.cycle (polar/subscription/service.py:1359)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em polar/subscription/tasks.py:29; cycle em polar/subscription/service.py:1359, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 13. PL-172 · E8 · `tests/order/test_service.py:6920` · fonte obrigatório (Librarian e mypy discordam) · arquivo não lido (RD-227)

```text
  6912              product=product,
  6913              customer=customer,
  6914              subscription=subscription,
  6915              status=OrderStatus.pending,
  6916              billing_reason=OrderBillingReasonInternal.subscription_cycle_after_trial,
  6917          )
  6918          await save_fixture(order)
  6919  
> 6920          await order_service.trigger_payment(session, order, payment_method)
  6921  
  6922          stripe_service_mock.create_payment_intent.assert_called_once()
```

- **A ocorrência** `tests/order/test_service.py@249822-249883` (linhas 6920, `method_call_observed`): `order_service.trigger_payment(session, order, payment_method)`. `order_service.trigger_payment(…)`: o método `trigger_payment`. [verificado]
- **O dono** no grafo do recorte: `TestTriggerPayment.test_statement_descriptor_after_trial` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_statement_descriptor_after_trial( self, stripe_service_mock: MagicMock, session: AsyncSession, save_fixtu` (:6897) ⊂ `class TestTriggerPayment:` (:6219).
- **O receptor:** `order_service`, por `from polar.order.service import order as order_service` (`tests/order/test_service.py:117`); em `polar/order/service.py:4028`, o objeto é `order = OrderService()`. Nenhum mock desse método no corpo deste teste [verificado].
- **A classe e as bases:** `class OrderService` (`polar/order/service.py:396`), sem bases e sem subclasses no `server/`; `trigger_payment` em `:2135` [verificado]. **O arquivo não é lido** pelo leitor de Python (o `except A, B:` da `:2775`, RD-227): a classe e o método não estão no grafo, nem no recorte nem no inteiro.
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) e 1 no medidor (todas as declarações com o nome) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.order.service.OrderService.trigger_payment (`polar.order.service.OrderService.trigger_payment`). O mypy dá o alvo, num arquivo que o Librarian não lê; o fonte lhe dá razão.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `OrderService`, criado no próprio módulo; há um corpo só. O Librarian dá lacuna porque o arquivo não é lido: a conta dá `sem_candidato` nos dois, e não é artefato.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"OrderService.trigger_payment (polar/order/service.py:2135)"}`, certeza `alta`. order_service é OrderService() (polar/order/service.py:4028), importado em tests/order/test_service.py:117; trigger_payment em polar/order/service.py:2135, sem subclasses. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 14. PL-174 · E8 · `polar/order/tasks.py:412` · fonte obrigatório (das 47)

```text
   404      actor_name="order.confirmation_email",
   405      priority=TaskPriority.LOW,
   406  )
   407  async def order_confirmation_email(
   408      order_id: Annotated[uuid.UUID, LoggableField],
   409  ) -> None:
   410      session = SQLAlchemyMiddleware.get()
   411      repository = OrderRepository.from_session(session)
>  412      order = await repository.get_by_id(order_id, options=repository.get_eager_options())
   413      if order is None:
   414          raise OrderDoesNotExist(order_id)
```

- **A ocorrência** `polar/order/tasks.py@14306-14376` (linhas 412, `method_call_observed`): `repository.get_by_id(order_id, options=repository.get_eager_options())`. `repository.get_by_id(order_id, options=…)`: o método `get_by_id` (o `repository.get_eager_options()` do argumento é outra chamada). [verificado]
- **O dono** no grafo do recorte: `order_confirmation_email` (function) [verificado].
- **Em volta** (leitura do texto): `async def order_confirmation_email( order_id: Annotated[uuid.UUID, LoggableField], ) -> None:` (:407).
- **O receptor:** `repository = OrderRepository.from_session(session)` (`polar/order/tasks.py:411`), com `from .repository import OrderRepository` (`:34`) [verificado].
- **A classe e as bases:** `class OrderRepository(RepositorySortingMixin, RepositorySoftDeletionIDMixin, RepositorySoftDeletionMixin, RepositoryBase)` (`polar/order/repository.py:88-93`), sem `get_by_id` próprio e sem subclasses. O `get_by_id` vem de `RepositorySoftDeletionIDMixin`: em `polar/kit/repository/base.py`, `:322` e `:332` são `@overload` (só a assinatura, `...`), e o corpo está em `:343` [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 3 na API (o que o portão lê) e 6 no medidor (todas as declarações com o nome) → RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:322) [method]; RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:332) [method]; RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:343) [method] [verificado, no grafo].
- **O mypy:** RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:322) (`polar.kit.repository.base.RepositorySoftDeletionIDMixin.get_by_id`). O mypy dá a primeira `@overload` (`:322`), que é a primeira linha da função para ele; não roda.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual das três declarações roda? A de `:343`: as duas `@overload` são só assinaturas, e a última definição é a que fica na classe. **Decisão do usuário (15/12/2026):** a verdade é a definição com corpo; uma declaração `@overload` não é alvo. Das 47 (G1): no inteiro, lacuna acima do limite; com a verdade no projeto, a conta dá `ambigua` nos dois.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:343)"}`, certeza `alta`. repository é um OrderRepository (polar/order/tasks.py:411), que herda get_by_id de RepositorySoftDeletionIDMixin; o corpo está em polar/kit/repository/base.py:343, e :322 e :332 são @overload, sem corpo. O mypy dá a primeira @overload. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 15. PL-175 · E8 · `tests/order/test_service.py:6463` · fonte obrigatório (Librarian e mypy discordam) · arquivo não lido (RD-227)

```text
  6455          await save_fixture(order)
  6456  
  6457          # Mock Stripe service to raise APIConnectionError
  6458          api_error = stripe_lib.APIConnectionError("Network connection failed")
  6459          stripe_service_mock.create_payment_intent.side_effect = api_error
  6460  
  6461          # When/Then - should raise the original exception, not CardPaymentFailed
  6462          with pytest.raises(stripe_lib.APIConnectionError) as exc_info:
> 6463              await order_service.trigger_payment(session, order, payment_method)
  6464  
  6465          assert str(exc_info.value) == "Network connection failed"
```

- **A ocorrência** `tests/order/test_service.py@233348-233409` (linhas 6463, `method_call_observed`): `order_service.trigger_payment(session, order, payment_method)`. `order_service.trigger_payment(…)`: o método `trigger_payment`. [verificado]
- **O dono** no grafo do recorte: `TestTriggerPayment.test_other_stripe_errors_not_converted` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_other_stripe_errors_not_converted( self, stripe_service_mock: MagicMock, session: AsyncSession, save_fixt` (:6439) ⊂ `class TestTriggerPayment:` (:6219).
- **O receptor:** `order_service`, por `from polar.order.service import order as order_service` (`tests/order/test_service.py:117`); em `polar/order/service.py:4028`, o objeto é `order = OrderService()`. Nenhum mock desse método no corpo deste teste [verificado].
- **A classe e as bases:** `class OrderService` (`polar/order/service.py:396`), sem bases e sem subclasses no `server/`; `trigger_payment` em `:2135` [verificado]. **O arquivo não é lido** pelo leitor de Python (o `except A, B:` da `:2775`, RD-227): a classe e o método não estão no grafo, nem no recorte nem no inteiro.
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) e 1 no medidor (todas as declarações com o nome) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.order.service.OrderService.trigger_payment (`polar.order.service.OrderService.trigger_payment`). O mypy dá o alvo, num arquivo que o Librarian não lê; o fonte lhe dá razão.
- **O inteiro:** lacuna `NO_CANDIDATE_IN_PROJECT` — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `OrderService`, criado no próprio módulo; há um corpo só. O Librarian dá lacuna porque o arquivo não é lido: a conta dá `sem_candidato` nos dois, e não é artefato.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"OrderService.trigger_payment (polar/order/service.py:2135)"}`, certeza `alta`. order_service é OrderService() (polar/order/service.py:4028), importado em tests/order/test_service.py:117; trigger_payment em polar/order/service.py:2135, sem subclasses. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **sem_candidato** no inteiro.

### 16. PL-186 · E10 · `polar/order/amounts.py:70` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
    62          taxable_amount != 0
    63          and product.is_tax_applicable
    64          and billing_address is not None
    65      ):
    66          try:
    67              (
    68                  tax_calculation,
    69                  tax_processor,
>   70              ) = await tax_calculation_service.calculate(
|   71                  reference,
|   72                  currency,
|   73                  # Stripe doesn't support calculating negative tax amounts
|   74                  taxable_amount if taxable_amount >= 0 else -taxable_amount,
|   75                  tax_behavior_option,
|   76                  product.tax_code,
|   77                  billing_address,
|   78                  [tax_id] if tax_id is not None else [],
|   79                  tax_exempted,
|   80              )
    81          except TaxCalculationLogicalError:
    82              # The subscription flow tolerates an uncomputable tax (the
```

- **A ocorrência** `polar/order/amounts.py@1937-2388` (linhas 70–80, `method_call_observed`): `tax_calculation_service.calculate( reference, currency, # Stripe doesn't support calculating negative tax amounts taxable_amount if taxable_amount >= 0 else -taxable_amount, tax_behavior_option, product.tax_code, billing_address, [tax_id] if tax_id is not None els …`. `tax_calculation_service.calculate(…)`: o método `calculate`. [verificado]
- **O dono** no grafo do recorte: `calculate_tax` (function) [verificado].
- **Em volta** (leitura do texto): `async def calculate_tax( *, reference: str, taxable_amount: int, tax_behavior_option: TaxBehaviorOption, currency: str, ` (:36).
- **O receptor:** `tax_calculation_service`, por `from polar.tax.calculation import tax_calculation as tax_calculation_service` (`polar/order/amounts.py:15`); em `polar/tax/calculation/__init__.py:362`, `tax_calculation = TaxCalculationService()` [verificado].
- **A classe e as bases:** `class TaxCalculationService` (`polar/tax/calculation/__init__.py:83`), sem bases e sem subclasses; `calculate` em `:86`. O arquivo está fora do recorte. No inteiro, a verdade é uma das 5 candidatas [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) e 1 no medidor (todas as declarações com o nome) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.tax.calculation.TaxCalculationService.calculate (`polar.tax.calculation.TaxCalculationService.calculate`). O mypy dá `TaxCalculationService.calculate`, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → TaxServiceProtocol.calculate (polar/tax/calculation/base.py:200); TaxCalculationService.calculate (polar/tax/calculation/__init__.py:86); StripeTaxService.calculate (polar/tax/calculation/stripe.py:109); Tiers.calculate (polar/product/tiers.py:79); NumeralTaxService.calculate (polar/tax/calculation/numeral.py:191) — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `TaxCalculationService`. Das 47 (G2a): o alvo não está no recorte. **Com essa verdade, a conta dá `sem_candidato` no recorte e `ambigua` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"TaxCalculationService.calculate (polar/tax/calculation/__init__.py:86)"}`, certeza `alta`. tax_calculation_service é TaxCalculationService() (polar/tax/calculation/__init__.py:362), importado em polar/order/amounts.py:15; calculate em :86, sem subclasses, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **ambigua** no inteiro (**seria artefato do recorte**, RD-226).

### 17. PL-187 · E10 · `polar/subscription/service.py:3720` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
  3712          if subscription.status != SubscriptionStatus.past_due:
  3713              return False
  3714  
  3715          product_repository = ProductRepository.from_session(session)
  3716          product = await product_repository.get_by_id(subscription.product_id)
  3717          assert product is not None
  3718  
  3719          organization_repository = OrganizationRepository.from_session(session)
> 3720          organization = await organization_repository.get_by_id(
| 3721              product.organization_id, include_deleted=True, include_blocked=True
| 3722          )
  3723          assert organization is not None
  3724  
```

- **A ocorrência** `polar/subscription/service.py@151257-151383` (linhas 3720–3722, `method_call_observed`): `organization_repository.get_by_id( product.organization_id, include_deleted=True, include_blocked=True )`. `organization_repository.get_by_id(…, include_deleted=True, include_blocked=True)`: o método `get_by_id`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService._revoke_stops_collection` (method) [verificado].
- **Em volta** (leitura do texto): `async def _revoke_stops_collection( self, session: AsyncSession, subscription: Subscription ) -> bool:` (:3702) ⊂ `class SubscriptionService:` (:636).
- **O receptor:** `organization_repository = OrganizationRepository.from_session(session)` (`polar/subscription/service.py:3719`), com o import em `:132` [verificado].
- **A classe e as bases:** `class OrganizationRepository` (`polar/organization/repository.py:110`) tem o próprio `get_by_id`, com o `include_blocked` que os mixins não têm: os dois `@overload` estão em `:118` e `:129` (os `def` em `:119` e `:130`), e o corpo está em `:141`. Não tem subclasses no `server/`. O arquivo está fora do recorte; as 6 candidatas do Librarian são as dos dois mixins, e nenhuma roda [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 6 na API (o que o portão lê) → RepositoryIDMixin.get_by_id (polar/kit/repository/base.py:292) [method]; RepositoryIDMixin.get_by_id (polar/kit/repository/base.py:302) [method]; RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:322) [method]; RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:332) [method]; RepositorySoftDeletionIDMixin.get_by_id (polar/kit/repository/base.py:343) [method]; RepositoryIDMixin.get_by_id (polar/kit/repository/base.py:283) [method] [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.organization.repository.OrganizationRepository.get_by_id (`polar.organization.repository.OrganizationRepository.get_by_id`). O mypy dá `OrganizationRepository.get_by_id`, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** lacuna `ABOVE_CANDIDATE_LIMIT` — **difere** do recorte em classe, certainty, reason, gap, alvos (grupo G1) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** a classe sobrescreve o `get_by_id` do mixin? Sim, e roda o dela (`:141`). **Decisão do usuário (15/12/2026):** a verdade é a definição com corpo; uma declaração `@overload` não é alvo. Das 47 (G1): no inteiro, lacuna acima do limite. **Com essa verdade, a conta dá `candidatos_falsos` no recorte e `ambigua` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"OrganizationRepository.get_by_id (polar/organization/repository.py:141)"}`, certeza `alta`. organization_repository é um OrganizationRepository (polar/subscription/service.py:3719), que sobrescreve get_by_id; o corpo está em polar/organization/repository.py:141 (os @overload em :118 e :129 são só a assinatura). O arquivo está fora do recorte. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **ambigua** no inteiro (**seria artefato do recorte**, RD-226).

### 18. PL-189 · E10 · `polar/worker/aws_lambda.py:31` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
    23      schedule_delayed_message,
    24      send_delayed_message,
    25      send_to_dlq,
    26      set_message_visibility,
    27  )
    28  
    29  configure_sentry(aws_lambda=True)
    30  configure_logfire("worker")
>   31  configure_logging(logfire=True)
    32  
    33  log: Logger = structlog.get_logger()
```

- **A ocorrência** `polar/worker/aws_lambda.py@770-787` (linhas 31, `call_observed`): `configure_logging`. Nome simples `configure_logging(…)`. [verificado]
- **O dono** no grafo do recorte: `polar.worker.aws_lambda` (module) [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.logging.configure (`polar.logging.configure`). O mypy dá a mesma função, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** cheia `import` → configure (polar/logging.py:197) — **difere** do recorte em classe, certainty, resolution, basis, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.logging import configure as configure_logging` (`polar/worker/aws_lambda.py:13`); `def configure` em `polar/logging.py:197`, no nível do módulo. O arquivo está fora do recorte. [verificado]
- **A pergunta que decide:** o que o nome vale? A função importada. Das 47 (G2a): no recorte falta o arquivo do alvo, e sai lacuna; no inteiro, linha cheia pelo import. **Com essa verdade, a conta dá `sem_candidato` no recorte e `correta` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"configure (polar/logging.py:197)"}`, certeza `alta`. `from polar.logging import configure as configure_logging` (polar/worker/aws_lambda.py:13); configure em polar/logging.py:197, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **correta** no inteiro (**seria artefato do recorte**, RD-226).

### 19. PL-191 · E10 · `tests/order/test_endpoints.py:350` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   342      async def test_custom_field(
   343          self,
   344          save_fixture: SaveFixture,
   345          client: AsyncClient,
   346          user_organization: UserOrganization,
   347          product: Product,
   348          customer: Customer,
   349      ) -> None:
>  350          order = await create_order(
   351              save_fixture,
   352              product=product,
```

- **A ocorrência** `tests/order/test_endpoints.py@11304-11316` (linhas 350, `call_observed`): `create_order`. Nome simples `create_order(…)`. [verificado]
- **O dono** no grafo do recorte: `TestGetOrder.test_custom_field` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_custom_field( self, save_fixture: SaveFixture, client: AsyncClient, user_organization: UserOrganization, ` (:342) ⊂ `class TestGetOrder:` (:292).
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:tests.fixtures.random_objects.create_order (`tests.fixtures.random_objects.create_order`). O mypy dá a mesma função, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** cheia `import` → create_order (tests/fixtures/random_objects.py:1125) — **difere** do recorte em classe, certainty, resolution, basis, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **No fonte:** `from tests.fixtures.random_objects import create_order` (`tests/order/test_endpoints.py:22`); `def create_order` em `tests/fixtures/random_objects.py:1125`, no nível do módulo. O arquivo está fora do recorte. [verificado]
- **A pergunta que decide:** o que o nome vale? A função importada. Das 47 (G2a): no recorte falta o arquivo do alvo, e sai lacuna; no inteiro, linha cheia pelo import. **Com essa verdade, a conta dá `sem_candidato` no recorte e `correta` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"create_order (tests/fixtures/random_objects.py:1125)"}`, certeza `alta`. `from tests.fixtures.random_objects import create_order` (tests/order/test_endpoints.py:22); create_order em tests/fixtures/random_objects.py:1125, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **correta** no inteiro (**seria artefato do recorte**, RD-226).

### 20. PL-192 · E10 · `polar/receipt/service.py:43` · fonte obrigatório (das 47; mypy sem alvo)

```text
    35          """Allocate ``receipt_number`` for ``order``.
    36  
    37          Idempotent under concurrent calls: the row-level lock plus the
    38          post-lock null-check prevents double-allocation.
    39          """
    40          if order.receipt_number is not None:
    41              return order
    42  
>   43          payment_repository = PaymentRepository.from_session(session)
    44          succeeded_payment = await payment_repository.get_succeeded_by_order(order.id)
    45          if succeeded_payment is None:
```

- **A ocorrência** `polar/receipt/service.py@1571-1610` (linhas 43, `method_call_observed`): `PaymentRepository.from_session(session)`. `PaymentRepository.from_session(session)`: o método `from_session`, chamado pela classe. [verificado]
- **O dono** no grafo do recorte: `ReceiptService.allocate` (method) [verificado].
- **Em volta** (leitura do texto): `async def allocate(self, session: AsyncSession, order: Order) -> Order:` (:34) ⊂ `class ReceiptService:` (:33).
- **O receptor:** a classe `PaymentRepository`, por `from polar.payment.repository import PaymentRepository` (`polar/receipt/service.py:16`) [verificado].
- **A classe e as bases:** `class PaymentRepository` (`polar/payment/repository.py:28-33`), com `RepositoryBase` nas bases, sem `from_session` próprio e sem subclasses. O `from_session` é o `@classmethod` de `RepositoryBase` (`polar/kit/repository/base.py:243`, o `def` em `:244`). Os outros dois `from_session` do `server/` (`polar/authz/repository.py:119`, `polar/user_organization/repository.py:25`) são de classes que ela não herda [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → RepositoryBase.from_session (polar/kit/repository/base.py:243) [method] [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo ("variável", o `@classmethod`); decide o fonte.
- **O inteiro:** cheia `type` → RepositoryBase.from_session (polar/kit/repository/base.py:243) — **difere** do recorte em classe, certainty, resolution, basis, reason (grupo G2a) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** alguma classe na cadeia de `PaymentRepository` sobrescreve? Não: roda o de `RepositoryBase`. Das 47 (G2a): o alvo (`polar/kit/repository/base.py:243`) está no recorte; o que falta nele é a classe do receptor (`polar/payment/repository.py:28`), e por isso sai tracejada; no inteiro, linha cheia pelo tipo. **Com essa verdade, a conta dá `ambigua` no recorte e `correta` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"RepositoryBase.from_session (polar/kit/repository/base.py:243)"}`, certeza `alta`. PaymentRepository (polar/payment/repository.py:28) herda from_session de RepositoryBase (polar/kit/repository/base.py:243, @classmethod), sem sobrescrever. O mypy não dá alvo (classmethod). → categoria pelo portão: **ambigua** no recorte, **correta** no inteiro (**seria artefato do recorte**, RD-226).

### 21. PL-193 · E10 · `tests/subscription/test_service.py:3664` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
  3656          subscription_service.check_meter_cycle_lag(subscription)
  3657  
  3658      async def test_noop_without_boundary(
  3659          self,
  3660          save_fixture: SaveFixture,
  3661          product: Product,
  3662          customer: Customer,
  3663      ) -> None:
> 3664          subscription = await create_active_subscription(
  3665              save_fixture, product=product, customer=customer
  3666          )
```

- **A ocorrência** `tests/subscription/test_service.py@141715-141741` (linhas 3664, `call_observed`): `create_active_subscription`. Nome simples `create_active_subscription(…)`. [verificado]
- **O dono** no grafo do recorte: `TestCheckMeterCycleLag.test_noop_without_boundary` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_noop_without_boundary( self, save_fixture: SaveFixture, product: Product, customer: Customer, ) -> None:` (:3658) ⊂ `class TestCheckMeterCycleLag:` (:3599).
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:tests.fixtures.random_objects.create_active_subscription (`tests.fixtures.random_objects.create_active_subscription`). O mypy dá a mesma função, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** cheia `import` → create_active_subscription (tests/fixtures/random_objects.py:1454) — **difere** do recorte em classe, certainty, resolution, basis, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **No fonte:** `from tests.fixtures.random_objects import create_active_subscription` (`tests/subscription/test_service.py:135`); `def create_active_subscription` em `tests/fixtures/random_objects.py:1454`, no nível do módulo. O arquivo está fora do recorte. [verificado]
- **A pergunta que decide:** o que o nome vale? A função importada. Das 47 (G2a): no recorte falta o arquivo do alvo, e sai lacuna; no inteiro, linha cheia pelo import. **Com essa verdade, a conta dá `sem_candidato` no recorte e `correta` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"create_active_subscription (tests/fixtures/random_objects.py:1454)"}`, certeza `alta`. `from tests.fixtures.random_objects import create_active_subscription` (tests/subscription/test_service.py:135); create_active_subscription em tests/fixtures/random_objects.py:1454, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **correta** no inteiro (**seria artefato do recorte**, RD-226).

### 22. PL-194 · E10 · `tests/order/test_service.py:476` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   468              product=product,
   469              customer=await create_customer(
   470                  save_fixture,
   471                  organization=organization,
   472                  external_id=external_id,
   473                  email="external@example.com",
   474              ),
   475          )
>  476          by_customer = await create_order(
   477              save_fixture, product=product, customer=customer_second
   478          )
```

- **A ocorrência** `tests/order/test_service.py@15596-15608` (linhas 476, `call_observed`): `create_order`. Nome simples `create_order(…)`. [verificado]
- **O dono** no grafo do recorte: `TestList.test_query_filter` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_query_filter( self, auth_subject: AuthSubject[User], save_fixture: SaveFixture, session: AsyncSession, us` (:454) ⊂ `class TestList:` (:277).
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:tests.fixtures.random_objects.create_order (`tests.fixtures.random_objects.create_order`). O mypy dá a mesma função, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** cheia `import` → create_order (tests/fixtures/random_objects.py:1125) — **difere** do recorte em classe, certainty, resolution, basis, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **No fonte:** `from tests.fixtures.random_objects import create_order` (`tests/order/test_service.py:153`); `def create_order` em `tests/fixtures/random_objects.py:1125`, no nível do módulo. O arquivo está fora do recorte. [verificado]
- **A pergunta que decide:** o que o nome vale? A função importada. Das 47 (G2a): no recorte falta o arquivo do alvo, e sai lacuna; no inteiro, linha cheia pelo import. **Com essa verdade, a conta dá `sem_candidato` no recorte e `correta` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"create_order (tests/fixtures/random_objects.py:1125)"}`, certeza `alta`. `from tests.fixtures.random_objects import create_order` (tests/order/test_service.py:153); create_order em tests/fixtures/random_objects.py:1125, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **correta** no inteiro (**seria artefato do recorte**, RD-226).

### 23. PL-195 · E10 · `tests/subscription/test_endpoints.py:478` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   470      async def test_valid_with_currency(
   471          self,
   472          save_fixture: SaveFixture,
   473          client: AsyncClient,
   474          organization: Organization,
   475          user_organization: UserOrganization,
   476          customer: Customer,
   477      ) -> None:
>  478          product = await create_product(
   479              save_fixture,
   480              organization=organization,
```

- **A ocorrência** `tests/subscription/test_endpoints.py@15687-15701` (linhas 478, `call_observed`): `create_product`. Nome simples `create_product(…)`. [verificado]
- **O dono** no grafo do recorte: `TestCreateSubscription.test_valid_with_currency` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_valid_with_currency( self, save_fixture: SaveFixture, client: AsyncClient, organization: Organization, us` (:470) ⊂ `class TestCreateSubscription:` (:401).
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:tests.fixtures.random_objects.create_product (`tests.fixtures.random_objects.create_product`). O mypy dá a mesma função, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** cheia `import` → create_product (tests/fixtures/random_objects.py:562) — **difere** do recorte em classe, certainty, resolution, basis, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **No fonte:** `from tests.fixtures.random_objects import create_product` (`tests/subscription/test_endpoints.py:54`); `def create_product` em `tests/fixtures/random_objects.py:562`, no nível do módulo. O arquivo está fora do recorte. [verificado]
- **A pergunta que decide:** o que o nome vale? A função importada. Das 47 (G2a): no recorte falta o arquivo do alvo, e sai lacuna; no inteiro, linha cheia pelo import. **Com essa verdade, a conta dá `sem_candidato` no recorte e `correta` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"create_product (tests/fixtures/random_objects.py:562)"}`, certeza `alta`. `from tests.fixtures.random_objects import create_product` (tests/subscription/test_endpoints.py:54); create_product em tests/fixtures/random_objects.py:562, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **correta** no inteiro (**seria artefato do recorte**, RD-226).

### 24. PL-196 · E10 · `tests/subscription/test_endpoints.py:377` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   369              save_fixture,
   370              product=product,
   371              customer=customer,
   372          )
   373          sub2.customer_cancellation_reason = CustomerCancellationReason.too_expensive
   374          sub2.canceled_at = datetime(2024, 9, 15, tzinfo=UTC)
   375          await save_fixture(sub2)
   376  
>  377          sub3 = await create_canceled_subscription(
   378              save_fixture,
   379              product=product,
```

- **A ocorrência** `tests/subscription/test_endpoints.py@12287-12315` (linhas 377, `call_observed`): `create_canceled_subscription`. Nome simples `create_canceled_subscription(…)`. [verificado]
- **O dono** no grafo do recorte: `TestListSubscriptions.test_cancellation_reason_with_date_range` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_cancellation_reason_with_date_range( self, save_fixture: SaveFixture, client: AsyncClient, user_organizat` (:351) ⊂ `class TestListSubscriptions:` (:76).
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:tests.fixtures.random_objects.create_canceled_subscription (`tests.fixtures.random_objects.create_canceled_subscription`). O mypy dá a mesma função, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** cheia `import` → create_canceled_subscription (tests/fixtures/random_objects.py:1494) — **difere** do recorte em classe, certainty, resolution, basis, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **No fonte:** `from tests.fixtures.random_objects import create_canceled_subscription` (`tests/subscription/test_endpoints.py:48`); `def create_canceled_subscription` em `tests/fixtures/random_objects.py:1494`, no nível do módulo. O arquivo está fora do recorte. [verificado]
- **A pergunta que decide:** o que o nome vale? A função importada. Das 47 (G2a): no recorte falta o arquivo do alvo, e sai lacuna; no inteiro, linha cheia pelo import. **Com essa verdade, a conta dá `sem_candidato` no recorte e `correta` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"create_canceled_subscription (tests/fixtures/random_objects.py:1494)"}`, certeza `alta`. `from tests.fixtures.random_objects import create_canceled_subscription` (tests/subscription/test_endpoints.py:48); create_canceled_subscription em tests/fixtures/random_objects.py:1494, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **correta** no inteiro (**seria artefato do recorte**, RD-226).

### 25. PL-197 · E10 · `polar/subscription/service.py:900` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
   892          customer_repository = CustomerRepository.from_session(session)
   893          product_org_ids = {AccessibleOrganizationID(product.organization_id)}
   894          error_loc: str
   895          input_value: uuid.UUID | str
   896          customer: Customer | None
   897          if isinstance(subscription_create, SubscriptionCreateCustomer):
   898              error_loc = "customer_id"
   899              input_value = subscription_create.customer_id
>  900              customer = await customer_repository.get_readable_by_id(
|  901                  product_org_ids, input_value
|  902              )
   903          else:
   904              error_loc = "external_customer_id"
```

- **A ocorrência** `polar/subscription/service.py@33153-33253` (linhas 900–902, `method_call_observed`): `customer_repository.get_readable_by_id( product_org_ids, input_value )`. `customer_repository.get_readable_by_id(…)`: o método `get_readable_by_id`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService.create` (method) [verificado].
- **Em volta** (leitura do texto): `async def create( self, session: AsyncSession, subscription_create: SubscriptionCreate \| SubscriptionCreateExternal, aut` (:783) ⊂ `class SubscriptionService:` (:636).
- **O receptor:** `customer_repository = CustomerRepository.from_session(session)` (`polar/subscription/service.py:892`), com o import em `:36` [verificado].
- **A classe e as bases:** `class CustomerRepository` (`polar/customer/repository.py:85`), sem subclasses no `server/`; `get_readable_by_id` em `:376`. O arquivo está fora do recorte; as 2 candidatas do recorte são de outros repositórios [verificado].
- **O Librarian (recorte):** tracejada `homonym` SAME_NAME_CANDIDATES, `basis` `name`, `candidates` 2 na API (o que o portão lê) → SubscriptionRepository.get_readable_by_id (polar/subscription/repository.py:680) [method]; OrderRepository.get_readable_by_id (polar/order/repository.py:329) [method] [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.customer.repository.CustomerRepository.get_readable_by_id (`polar.customer.repository.CustomerRepository.get_readable_by_id`). O mypy dá `CustomerRepository.get_readable_by_id`, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** tracejada `homonym` SAME_NAME_CANDIDATES → SubscriptionRepository.get_readable_by_id (polar/subscription/repository.py:680); OrderRepository.get_readable_by_id (polar/order/repository.py:329); MeterRepository.get_readable_by_id (polar/meter/repository.py:117); CustomerRepository.get_readable_by_id (polar/customer/repository.py:376); ProductPriceRepository.get_readable_by_id (polar/product/repository.py:671); CatalogMigrationRepository.get_readable_by_id (polar/catalog_migration/repository.py:29) — **difere** do recorte em alvos (grupo G3) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `CustomerRepository`. Das 47 (G3): no inteiro, a tracejada tem 6 candidatas, e a verdade é uma delas. **Com essa verdade, a conta dá `candidatos_falsos` no recorte e `ambigua` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"CustomerRepository.get_readable_by_id (polar/customer/repository.py:376)"}`, certeza `alta`. customer_repository é um CustomerRepository (polar/subscription/service.py:892); get_readable_by_id em polar/customer/repository.py:376, fora do recorte. O mypy concorda. → categoria pelo portão: **candidatos_falsos** no recorte, **ambigua** no inteiro (**seria artefato do recorte**, RD-226).

### 26. PL-199 · E10 · `polar/subscription/service.py:2556` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
  2548          product, currency_prices = await self.validate_product_change(
  2549              session,
  2550              subscription,
  2551              product_id=product_id,
  2552              external_product_id=external_product_id,
  2553              allowed_visibilities=allowed_visibilities,
  2554          )
  2555  
> 2556          old_has_seat_prices = any(is_seat_price(p) for p in previous_prices)
  2557          new_has_seat_prices = any(is_seat_price(p) for p in currency_prices)
  2558  
```

- **A ocorrência** `polar/subscription/service.py@104531-104544` (linhas 2556, `call_observed`): `is_seat_price`. Nome simples `is_seat_price(…)`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService.update_product` (method) [verificado].
- **Em volta** (leitura do texto): `async def update_product( self, session: AsyncSession, ctx: SubscriptionUpdateContext, subscription: Subscription, *, pr` (:2532) ⊂ `class SubscriptionService:` (:636).
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.product.guard.is_seat_price (`polar.product.guard.is_seat_price`). O mypy dá a mesma função, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** cheia `import` → is_seat_price (polar/product/guard.py:61) — **difere** do recorte em classe, certainty, resolution, basis, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.product.guard import is_seat_price` (`polar/subscription/service.py:139`); `def is_seat_price` em `polar/product/guard.py:61`, no nível do módulo. O arquivo está fora do recorte. [verificado]
- **A pergunta que decide:** o que o nome vale? A função importada. Das 47 (G2a): no recorte falta o arquivo do alvo, e sai lacuna; no inteiro, linha cheia pelo import. **Com essa verdade, a conta dá `sem_candidato` no recorte e `correta` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"is_seat_price (polar/product/guard.py:61)"}`, certeza `alta`. `from polar.product.guard import is_seat_price` (polar/subscription/service.py:139); is_seat_price em polar/product/guard.py:61, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **correta** no inteiro (**seria artefato do recorte**, RD-226).

### 27. PL-200 · E10 · `tests/subscription/test_endpoints.py:3117` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
  3109          customer: Customer,
  3110      ) -> None:
  3111          organization.capabilities = {
  3112              **organization.capabilities,
  3113              "subscription_renewals": False,
  3114          }
  3115          await save_fixture(organization)
  3116  
> 3117          subscription = await create_subscription(
  3118              save_fixture,
  3119              product=product,
```

- **A ocorrência** `tests/subscription/test_endpoints.py@105803-105822` (linhas 3117, `call_observed`): `create_subscription`. Nome simples `create_subscription(…)`. [verificado]
- **O dono** no grafo do recorte: `TestSubscriptionUpdateResume.test_renewals_disabled_skips_resume` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_renewals_disabled_skips_resume( self, save_fixture: SaveFixture, client: AsyncClient, user_organization: ` (:3102) ⊂ `class TestSubscriptionUpdateResume:` (:3069).
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT` (`module_not_analysed`), `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:tests.fixtures.random_objects.create_subscription (`tests.fixtures.random_objects.create_subscription`). O mypy dá a mesma função, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** cheia `import` → create_subscription (tests/fixtures/random_objects.py:1308) — **difere** do recorte em classe, certainty, resolution, basis, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **No fonte:** `from tests.fixtures.random_objects import create_subscription` (`tests/subscription/test_endpoints.py:57`); `def create_subscription` em `tests/fixtures/random_objects.py:1308`, no nível do módulo. O arquivo está fora do recorte. Há outra `create_subscription` em `scripts/create_subscription.py:70`, que este import não alcança. [verificado]
- **A pergunta que decide:** o que o nome vale? A função importada. Das 47 (G2a): no recorte falta o arquivo do alvo, e sai lacuna; no inteiro, linha cheia pelo import. **Com essa verdade, a conta dá `sem_candidato` no recorte e `correta` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"create_subscription (tests/fixtures/random_objects.py:1308)"}`, certeza `alta`. `from tests.fixtures.random_objects import create_subscription` (tests/subscription/test_endpoints.py:57); create_subscription em tests/fixtures/random_objects.py:1308, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **correta** no inteiro (**seria artefato do recorte**, RD-226).

### 28. PL-201 · E11 · `polar/subscription/service.py:2678` · fonte obrigatório (das 47; Librarian e mypy discordam)

```text
  2670  
  2671                  if was_trialing and ends_trial:
  2672                      ctx.set_billing_effect("cycle")
  2673                  else:
  2674                      ctx.record_billing_state(
  2675                          effective_at=subscription_update.applies_at
  2676                      )
  2677                      if (
> 2678                          effective_proration_behavior.is_immediate()
  2679                          and not was_trialing
  2680                          and billing_entries
```

- **A ocorrência** `polar/subscription/service.py@110135-110178` (linhas 2678, `method_call_observed`): `effective_proration_behavior.is_immediate()`. `effective_proration_behavior.is_immediate()`: o método `is_immediate`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService.update_product` (method) [verificado].
- **Em volta** (leitura do texto): `async def update_product( self, session: AsyncSession, ctx: SubscriptionUpdateContext, subscription: Subscription, *, pr` (:2532) ⊂ `class SubscriptionService:` (:636).
- **O receptor:** `effective_proration_behavior = subscription_update.get_effective_proration_behavior()` (`polar/subscription/service.py:2646-2648`), que devolve `SubscriptionProrationBehavior` (`polar/models/subscription_update.py:120`) [verificado].
- **A classe e as bases:** `class SubscriptionProrationBehavior(StrEnum)` (`polar/enums.py:107`), sem subclasses; `is_immediate` em `:121`, o único do `server/`. O `polar/enums.py` está fora do recorte [verificado].
- **O Librarian (recorte):** lacuna `NO_CANDIDATE_IN_PROJECT`, `basis` `name`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** fora_do_recorte:polar.enums.SubscriptionProrationBehavior.is_immediate (`polar.enums.SubscriptionProrationBehavior.is_immediate`). O mypy dá `SubscriptionProrationBehavior.is_immediate`, fora do recorte; o fonte lhe dá razão.
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionProrationBehavior.is_immediate (polar/enums.py:121) — **difere** do recorte em classe, certainty, resolution, reason, gap, alvos (grupo G2a) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é o tipo do retorno? `SubscriptionProrationBehavior`; há um corpo só. Das 47 (G2a): o alvo não está no recorte. **Com essa verdade, a conta dá `sem_candidato` no recorte e `ambigua` no inteiro: pela RD-226, é artefato do recorte.**
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionProrationBehavior.is_immediate (polar/enums.py:121)"}`, certeza `alta`. get_effective_proration_behavior devolve SubscriptionProrationBehavior (polar/models/subscription_update.py:120); is_immediate só existe em polar/enums.py:121, fora do recorte. O mypy concorda. → categoria pelo portão: **sem_candidato** no recorte, **ambigua** no inteiro (**seria artefato do recorte**, RD-226).

### 29. PL-153 · E8 · `tests/subscription/test_service.py:2552`

```text
  2544          assert (
  2545              updated_subscription.current_period_start == previous_current_period_start
  2546          )
  2547          assert updated_subscription.current_period_end == previous_current_period_end
  2548          assert updated_subscription.scheduler_locked_at is None
  2549  
  2550          # No billing entries should be created on the revoke path.
  2551          billing_entry_repository = BillingEntryRepository.from_session(session)
> 2552          billing_entries = await billing_entry_repository.get_pending_by_subscription(
| 2553              subscription.id
| 2554          )
  2555          assert len(billing_entries) == 0
  2556  
```

- **A ocorrência** `tests/subscription/test_service.py@96228-96321` (linhas 2552–2554, `method_call_observed`): `billing_entry_repository.get_pending_by_subscription( subscription.id )`. `billing_entry_repository.get_pending_by_subscription(…)`: o método `get_pending_by_subscription`. [verificado]
- **O dono** no grafo do recorte: `TestCycle.test_trial_end_with_cancel_at_period_end_via_cancel_api` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_trial_end_with_cancel_at_period_end_via_cancel_api( self, session: AsyncSession, enqueue_job_mock: MagicM` (:2490) ⊂ `class TestCycle:` (:1860).
- **O receptor:** `billing_entry_repository = BillingEntryRepository.from_session(…)` (`tests/subscription/test_service.py:2551`), com o import em `tests/subscription/test_service.py:16`; o `from_session` (`polar/kit/repository/base.py:243-245`) devolve `cls(session)`, um `BillingEntryRepository` [verificado].
- **A classe e as bases:** `class BillingEntryRepository` (`polar/billing_entry/repository.py:29`), sem subclasses no `server/`; `get_pending_by_subscription` em `:73`, o único do `server/` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) [method] [verificado, no grafo].
- **O mypy:** BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) (`polar.billing_entry.repository.BillingEntryRepository.get_pending_by_subscription`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `BillingEntryRepository`, pelo `from_session`; há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73)"}`, certeza `alta`. billing_entry_repository é um BillingEntryRepository, pelo from_session (tests/subscription/test_service.py:2551); get_pending_by_subscription só existe em polar/billing_entry/repository.py:73. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 30. PL-154 · E8 · `tests/subscription/test_service.py:4283`

```text
  4275              customer=customer,
  4276              cancel_at_period_end=True,
  4277          )
  4278  
  4279          with pytest.raises(CannotPauseSubscription):
  4280              async with SubscriptionUpdateContext(
  4281                  session, subscription, subscription_service
  4282              ) as ctx:
> 4283                  await subscription_service.pause(session, ctx, subscription)
  4284  
  4285      async def test_resumes_at_before_period_end(
```

- **A ocorrência** `tests/subscription/test_service.py@164240-164294` (linhas 4283, `method_call_observed`): `subscription_service.pause(session, ctx, subscription)`. `subscription_service.pause(…)`: o método `pause`. [verificado]
- **O dono** no grafo do recorte: `TestPause.test_scheduled_to_cancel` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_scheduled_to_cancel( self, session: AsyncSession, save_fixture: SaveFixture, product: Product, customer: ` (:4265) ⊂ `class TestPause:` (:4244).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service.py:127`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `pause` em `:3399` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionService.pause (polar/subscription/service.py:3399) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.pause (polar/subscription/service.py:3399) (`polar.subscription.service.SubscriptionService.pause`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionService.pause (polar/subscription/service.py:3399) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. O Librarian não lê o tipo do objeto importado e responde pelo nome.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.pause (polar/subscription/service.py:3399)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; pause em polar/subscription/service.py:3399, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 31. PL-157 · E8 · `tests/subscription/test_service.py:3575`

```text
  3567          subscription.status = SubscriptionStatus.past_due
  3568          await save_fixture(subscription)
  3569  
  3570          settle_mock = mocker.patch.object(
  3571              subscription_service, "_enqueue_meter_cycle_order"
  3572          )
  3573          reset_mock = mocker.patch.object(subscription_service, "reset_meters")
  3574  
> 3575          updated = await subscription_service.cycle_meters(session, subscription)
  3576  
  3577          # The clock still advances so the scheduler re-arms and doesn't spin,
```

- **A ocorrência** `tests/subscription/test_service.py@138251-138307` (linhas 3575, `method_call_observed`): `subscription_service.cycle_meters(session, subscription)`. `subscription_service.cycle_meters(…)`: o método `cycle_meters`. [verificado]
- **O dono** no grafo do recorte: `TestCycleMeters.test_frozen_while_past_due` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_frozen_while_past_due( self, session: AsyncSession, enqueue_job_mock: MagicMock, webhook_service_send_moc` (:3545) ⊂ `class TestCycleMeters:` (:3212).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service.py:127`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `cycle_meters` em `:2031` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionService.cycle_meters (polar/subscription/service.py:2031) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.cycle_meters (polar/subscription/service.py:2031) (`polar.subscription.service.SubscriptionService.cycle_meters`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionService.cycle_meters (polar/subscription/service.py:2031) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. O Librarian não lê o tipo do objeto importado e responde pelo nome.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.cycle_meters (polar/subscription/service.py:2031)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; cycle_meters em polar/subscription/service.py:2031, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 32. PL-160 · E8 · `tests/subscription/test_repository.py:309`

```text
   301              customer=seat_holder,
   302              status=SeatStatus.claimed,
   303              claimed_at=later_claimed_at,
   304          )
   305          subscription_a_id = subscription_a.id
   306          session.expunge_all()
   307  
   308          repository = SubscriptionProductPriceRepository.from_session(session)
>  309          result = await repository.get_by_customers_and_meter([seat_holder.id], meter.id)
   310  
   311          customer_price = result[seat_holder.id]
```

- **A ocorrência** `tests/subscription/test_repository.py@11480-11545` (linhas 309, `method_call_observed`): `repository.get_by_customers_and_meter([seat_holder.id], meter.id)`. `repository.get_by_customers_and_meter(…)`: o método `get_by_customers_and_meter`. [verificado]
- **O dono** no grafo do recorte: `TestSubscriptionProductPriceRepository.test_get_by_customers_and_meter_multiple_seats_picks_oldest_claimed` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_get_by_customers_and_meter_multiple_seats_picks_oldest_claimed( self, save_fixture: SaveFixture, session:` (:237) ⊂ `class TestSubscriptionProductPriceRepository:` (:57).
- **O receptor:** `repository = SubscriptionProductPriceRepository.from_session(…)` (`tests/subscription/test_repository.py:308`), com o import em `tests/subscription/test_repository.py:20`; o `from_session` (`polar/kit/repository/base.py:243-245`) devolve `cls(session)`, um `SubscriptionProductPriceRepository` [verificado].
- **A classe e as bases:** `class SubscriptionProductPriceRepository` (`polar/subscription/repository.py:1028`), sem subclasses no `server/`; `get_by_customers_and_meter` em `:1050`, o único do `server/` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) [method] [verificado, no grafo].
- **O mypy:** SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) (`polar.subscription.repository.SubscriptionProductPriceRepository.get_by_customers_and_meter`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionProductPriceRepository`, pelo `from_session`; há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050)"}`, certeza `alta`. repository é um SubscriptionProductPriceRepository, pelo from_session (tests/subscription/test_repository.py:308); get_by_customers_and_meter só existe em polar/subscription/repository.py:1050. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 33. PL-161 · E8 · `tests/subscription/test_service.py:8956`

```text
  8948          original_trial_end = subscription.trial_end
  8949          assert original_trial_end is not None
  8950          new_trial_end = original_trial_end + timedelta(days=30)
  8951  
  8952          # When: Extend trial
  8953          async with SubscriptionUpdateContext(
  8954              session, subscription, subscription_service
  8955          ) as ctx:
> 8956              updated_subscription = await subscription_service.update_trial(
| 8957                  session, ctx, subscription, trial_end=new_trial_end
| 8958              )
  8959  
  8960          # Then: Trial extended, seats preserved
```

- **A ocorrência** `tests/subscription/test_service.py@335015-335133` (linhas 8956–8958, `method_call_observed`): `subscription_service.update_trial( session, ctx, subscription, trial_end=new_trial_end )`. `subscription_service.update_trial(…)`: o método `update_trial`. [verificado]
- **O dono** no grafo do recorte: `TestUpdateTrial.test_seat_based_trialing_subscription_extending` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_seat_based_trialing_subscription_extending( self, session: AsyncSession, save_fixture: SaveFixture, custo` (:8924) ⊂ `class TestUpdateTrial:` (:8675).
- **O receptor:** `subscription_service`, por `from polar.subscription.service import subscription as subscription_service` (`tests/subscription/test_service.py:127`); em `polar/subscription/service.py:5482`, o objeto é `subscription = SubscriptionService()` [verificado].
- **A classe e as bases:** `class SubscriptionService` (`polar/subscription/service.py:636`), sem bases e sem subclasses no `server/`; `update_trial` em `:2918` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionService.update_trial (polar/subscription/service.py:2918) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService.update_trial (polar/subscription/service.py:2918) (`polar.subscription.service.SubscriptionService.update_trial`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionService.update_trial (polar/subscription/service.py:2918) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionService`, criado no próprio módulo; há um corpo só. O Librarian não lê o tipo do objeto importado e responde pelo nome.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService.update_trial (polar/subscription/service.py:2918)"}`, certeza `alta`. subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; update_trial em polar/subscription/service.py:2918, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 34. PL-162 · E8 · `tests/subscription/test_service.py:2094`

```text
  2086          async with SubscriptionUpdateContext(
  2087              session, subscription, subscription_service
  2088          ) as ctx:
  2089              await subscription_service.cycle(session, ctx, subscription)
  2090  
  2091          price = product_recurring_free_price.prices[0]
  2092          assert price.is_free
  2093          billing_entry_repository = BillingEntryRepository.from_session(session)
> 2094          billing_entries = await billing_entry_repository.get_pending_by_subscription(
| 2095              subscription.id
| 2096          )
  2097          assert len(billing_entries) == 1
  2098          billing_entry = billing_entries[0]
```

- **A ocorrência** `tests/subscription/test_service.py@77226-77319` (linhas 2094–2096, `method_call_observed`): `billing_entry_repository.get_pending_by_subscription( subscription.id )`. `billing_entry_repository.get_pending_by_subscription(…)`: o método `get_pending_by_subscription`. [verificado]
- **O dono** no grafo do recorte: `TestCycle.test_free_price` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_free_price( self, session: AsyncSession, save_fixture: SaveFixture, product_recurring_free_price: Product` (:2072) ⊂ `class TestCycle:` (:1860).
- **O receptor:** `billing_entry_repository = BillingEntryRepository.from_session(…)` (`tests/subscription/test_service.py:2093`), com o import em `tests/subscription/test_service.py:16`; o `from_session` (`polar/kit/repository/base.py:243-245`) devolve `cls(session)`, um `BillingEntryRepository` [verificado].
- **A classe e as bases:** `class BillingEntryRepository` (`polar/billing_entry/repository.py:29`), sem subclasses no `server/`; `get_pending_by_subscription` em `:73`, o único do `server/` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) [method] [verificado, no grafo].
- **O mypy:** BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) (`polar.billing_entry.repository.BillingEntryRepository.get_pending_by_subscription`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `BillingEntryRepository`, pelo `from_session`; há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"BillingEntryRepository.get_pending_by_subscription (polar/billing_entry/repository.py:73)"}`, certeza `alta`. billing_entry_repository é um BillingEntryRepository, pelo from_session (tests/subscription/test_service.py:2093); get_pending_by_subscription só existe em polar/billing_entry/repository.py:73. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 35. PL-163 · E8 · `tests/subscription/test_repository.py:156`

```text
   148      async def test_get_by_customers_and_meter_no_subscription(
   149          self,
   150          session: AsyncSession,
   151          customer: Customer,
   152          meter: Meter,
   153      ) -> None:
   154          repository = SubscriptionProductPriceRepository.from_session(session)
   155  
>  156          result = await repository.get_by_customers_and_meter([customer.id], meter.id)
   157  
   158          assert result == {customer.id: None}
```

- **A ocorrência** `tests/subscription/test_repository.py@5636-5698` (linhas 156, `method_call_observed`): `repository.get_by_customers_and_meter([customer.id], meter.id)`. `repository.get_by_customers_and_meter(…)`: o método `get_by_customers_and_meter`. [verificado]
- **O dono** no grafo do recorte: `TestSubscriptionProductPriceRepository.test_get_by_customers_and_meter_no_subscription` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_get_by_customers_and_meter_no_subscription( self, session: AsyncSession, customer: Customer, meter: Meter` (:148) ⊂ `class TestSubscriptionProductPriceRepository:` (:57).
- **O receptor:** `repository = SubscriptionProductPriceRepository.from_session(…)` (`tests/subscription/test_repository.py:154`), com o import em `tests/subscription/test_repository.py:20`; o `from_session` (`polar/kit/repository/base.py:243-245`) devolve `cls(session)`, um `SubscriptionProductPriceRepository` [verificado].
- **A classe e as bases:** `class SubscriptionProductPriceRepository` (`polar/subscription/repository.py:1028`), sem subclasses no `server/`; `get_by_customers_and_meter` em `:1050`, o único do `server/` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) [method] [verificado, no grafo].
- **O mypy:** SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) (`polar.subscription.repository.SubscriptionProductPriceRepository.get_by_customers_and_meter`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionProductPriceRepository`, pelo `from_session`; há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionProductPriceRepository.get_by_customers_and_meter (polar/subscription/repository.py:1050)"}`, certeza `alta`. repository é um SubscriptionProductPriceRepository, pelo from_session (tests/subscription/test_repository.py:154); get_by_customers_and_meter só existe em polar/subscription/repository.py:1050. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 36. PL-166 · E8 · `tests/subscription/test_service.py:11720`

```text
 11712              await subscription_service.update_seats(
 11713                  session,
 11714                  ctx,
 11715                  subscription,
 11716                  seats=2,
 11717                  proration_behavior=SubscriptionProrationBehavior.next_period,
 11718              )
 11719          await session.flush()
>11720          pending = await subscription_update_repository.get_unapplied_by_subscription_id(
|11721              subscription.id
|11722          )
 11723          assert pending is not None
 11724          assert pending.seats == 2
```

- **A ocorrência** `tests/subscription/test_service.py@435507-435611` (linhas 11720–11722, `method_call_observed`): `subscription_update_repository.get_unapplied_by_subscription_id( subscription.id )`. `subscription_update_repository.get_unapplied_by_subscription_id(…)`: o método `get_unapplied_by_subscription_id`. [verificado]
- **O dono** no grafo do recorte: `TestUpdateSeats.test_next_period_revert_to_current_clears_pending_update` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_next_period_revert_to_current_clears_pending_update( self, session: AsyncSession, save_fixture: SaveFixtu` (:11665) ⊂ `class TestUpdateSeats:` (:10083).
- **O receptor:** `subscription_update_repository = SubscriptionUpdateRepository.from_session(…)` (`tests/subscription/test_service.py:11688`), com o import em `tests/subscription/test_service.py:99`; o `from_session` (`polar/kit/repository/base.py:243-245`) devolve `cls(session)`, um `SubscriptionUpdateRepository` [verificado].
- **A classe e as bases:** `class SubscriptionUpdateRepository` (`polar/subscription/repository.py:1207`), sem subclasses no `server/`; `get_unapplied_by_subscription_id` em `:1246`, o único do `server/` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionUpdateRepository.get_unapplied_by_subscription_id (polar/subscription/repository.py:1246) [method] [verificado, no grafo].
- **O mypy:** SubscriptionUpdateRepository.get_unapplied_by_subscription_id (polar/subscription/repository.py:1246) (`polar.subscription.repository.SubscriptionUpdateRepository.get_unapplied_by_subscription_id`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionUpdateRepository.get_unapplied_by_subscription_id (polar/subscription/repository.py:1246) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionUpdateRepository`, pelo `from_session`; há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionUpdateRepository.get_unapplied_by_subscription_id (polar/subscription/repository.py:1246)"}`, certeza `alta`. subscription_update_repository é um SubscriptionUpdateRepository, pelo from_session (tests/subscription/test_service.py:11688); get_unapplied_by_subscription_id só existe em polar/subscription/repository.py:1246. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 37. PL-169 · E8 · `tests/subscription/test_repository.py:511`

```text
   503              save_fixture,
   504              email_template="subscription_trial_conversion_reminder",
   505              deduplication_key=subscription_trial_conversion_reminder_key(
   506                  subscription.id, trial_end.date()
   507              ),
   508          )
   509  
   510          repository = SubscriptionRepository.from_session(session)
>  511          result = await repository.get_subscriptions_needing_trial_conversion_reminder(
|  512              now
|  513          )
   514  
   515          assert result == []
```

- **A ocorrência** `tests/subscription/test_repository.py@18334-18425` (linhas 511–513, `method_call_observed`): `repository.get_subscriptions_needing_trial_conversion_reminder( now )`. `repository.get_subscriptions_needing_trial_conversion_reminder(…)`: o método `get_subscriptions_needing_trial_conversion_reminder`. [verificado]
- **O dono** no grafo do recorte: `TestGetSubscriptionsNeedingTrialConversionReminder.test_excludes_subscription_already_reminded` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_excludes_subscription_already_reminded( self, save_fixture: SaveFixture, session: AsyncSession, product: ` (:486) ⊂ `class TestGetSubscriptionsNeedingTrialConversionReminder:` (:442).
- **O receptor:** `repository = SubscriptionRepository.from_session(…)` (`tests/subscription/test_repository.py:510`), com o import em `tests/subscription/test_repository.py:21`; o `from_session` (`polar/kit/repository/base.py:243-245`) devolve `cls(session)`, um `SubscriptionRepository` [verificado].
- **A classe e as bases:** `class SubscriptionRepository` (`polar/subscription/repository.py:104`), sem subclasses no `server/`; `get_subscriptions_needing_trial_conversion_reminder` em `:845`, o único do `server/` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → SubscriptionRepository.get_subscriptions_needing_trial_conversion_reminder (polar/subscription/repository.py:845) [method] [verificado, no grafo].
- **O mypy:** SubscriptionRepository.get_subscriptions_needing_trial_conversion_reminder (polar/subscription/repository.py:845) (`polar.subscription.repository.SubscriptionRepository.get_subscriptions_needing_trial_conversion_reminder`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → SubscriptionRepository.get_subscriptions_needing_trial_conversion_reminder (polar/subscription/repository.py:845) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `SubscriptionRepository`, pelo `from_session`; há um corpo só.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionRepository.get_subscriptions_needing_trial_conversion_reminder (polar/subscription/repository.py:845)"}`, certeza `alta`. repository é um SubscriptionRepository, pelo from_session (tests/subscription/test_repository.py:510); get_subscriptions_needing_trial_conversion_reminder só existe em polar/subscription/repository.py:845. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 38. PL-173 · E8 · `tests/invoice/test_service.py:94`

```text
    86      ) -> None:
    87          before = invoice_service.compute_order_checksum(order_with_billing)
    88  
    89          order_with_billing.customer.locale = "fr"
    90  
    91          assert invoice_service.compute_order_checksum(order_with_billing) != before
    92  
    93      async def test_sensitive_to_tax_id(self, order_with_billing: Order) -> None:
>   94          before = invoice_service.compute_order_checksum(order_with_billing)
    95  
    96          order_with_billing.tax_id = ("FR61954506077", TaxIDFormat.eu_vat)
```

- **A ocorrência** `tests/invoice/test_service.py@3118-3176` (linhas 94, `method_call_observed`): `invoice_service.compute_order_checksum(order_with_billing)`. `invoice_service.compute_order_checksum(…)`: o método `compute_order_checksum`. [verificado]
- **O dono** no grafo do recorte: `TestComputeOrderChecksum.test_sensitive_to_tax_id` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_sensitive_to_tax_id(self, order_with_billing: Order) -> None:` (:93) ⊂ `class TestComputeOrderChecksum:` (:62).
- **O receptor:** `invoice_service`, por `from polar.invoice.service import invoice as invoice_service` (`tests/invoice/test_service.py:5`); em `polar/invoice/service.py:217`, o objeto é `invoice = InvoiceService()` [verificado].
- **A classe e as bases:** `class InvoiceService` (`polar/invoice/service.py:41`), sem bases e sem subclasses no `server/`; `compute_order_checksum` em `:42` [verificado].
- **O Librarian (recorte):** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE, `basis` `name`, `candidates` 1 na API (o que o portão lê) → InvoiceService.compute_order_checksum (polar/invoice/service.py:42) [method] [verificado, no grafo].
- **O mypy:** InvoiceService.compute_order_checksum (polar/invoice/service.py:42) (`polar.invoice.service.InvoiceService.compute_order_checksum`). 
- **O inteiro:** tracejada `unique` SINGLE_SAME_NAME_CANDIDATE → InvoiceService.compute_order_checksum (polar/invoice/service.py:42) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** qual é a classe do objeto? `InvoiceService`, criado no próprio módulo; há um corpo só. O Librarian não lê o tipo do objeto importado e responde pelo nome.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"InvoiceService.compute_order_checksum (polar/invoice/service.py:42)"}`, certeza `alta`. invoice_service é InvoiceService() (polar/invoice/service.py:217), importado em tests/invoice/test_service.py:5; compute_order_checksum em polar/invoice/service.py:42, sem subclasses. O mypy concorda. → categoria pelo portão: **ambigua** no recorte, **ambigua** no inteiro.

### 39. PL-188 · E10 · `polar/models/pledge.py:150`

```text
   142      )
   143      disputed_by_user_id: Mapped[UUID | None] = mapped_column(
   144          Uuid,
   145          ForeignKey("users.id"),
   146          nullable=True,
   147          default=None,
   148      )
   149      disputed_at: Mapped[datetime | None] = mapped_column(
>  150          TIMESTAMP(timezone=True), nullable=True, default=None
   151      )
   152      refunded_at: Mapped[datetime | None] = mapped_column(
```

- **A ocorrência** `polar/models/pledge.py@4969-4978` (linhas 150, `call_observed`): `TIMESTAMP`. Nome simples `TIMESTAMP(…)`, em `Pledge.disputed_at`. [verificado]
- **O dono** no grafo do recorte: `Pledge.disputed_at` (field) [verificado].
- **Em volta** (leitura do texto): `class Pledge(RecordModel):` (:77).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.sql.sqltypes.TIMESTAMP (`sqlalchemy.sql.sqltypes.TIMESTAMP`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from sqlalchemy import TIMESTAMP` (`polar/models/pledge.py:6`, a linha do nome num import de várias linhas). O import é absoluto e vai à biblioteca: o pacote do projeto com esse nome, `polar/kit/extensions/sqlalchemy`, só se alcança pelo caminho inteiro ou por import relativo, como em `polar/kit/db/postgres.py:16`. O arquivo não redefine o nome [verificado].
- **A pergunta que decide:** o nome vem de fora do projeto? Sim, do SQLAlchemy.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: TIMESTAMP"}`, certeza `alta`. `from sqlalchemy import TIMESTAMP` (polar/models/pledge.py:6); é do SQLAlchemy. O mypy concorda. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 40. PL-190 · E10 · `polar/models/support_case.py:148`

```text
   140  
   141      @declared_attr
   142      def organization(cls) -> Mapped["Organization"]:
   143          return relationship("Organization", lazy="raise")
   144  
   145      # Staff member currently handling the case (advisory; no exclusivity).
   146      backoffice_assigned_user_id: Mapped[UUID | None] = mapped_column(
   147          Uuid,
>  148          ForeignKey("backoffice_users.id", ondelete="set null"),
   149          nullable=True,
   150          default=None,
```

- **A ocorrência** `polar/models/support_case.py@4988-4998` (linhas 148, `call_observed`): `ForeignKey`. Nome simples `ForeignKey(…)`, em `SupportCase.backoffice_assigned_user_id`. [verificado]
- **O dono** no grafo do recorte: `SupportCase.backoffice_assigned_user_id` (field) [verificado].
- **Em volta** (leitura do texto): `class SupportCase(RecordModel):` (:106).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.sql.schema.ForeignKey (`sqlalchemy.sql.schema.ForeignKey`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from sqlalchemy import ForeignKey` (`polar/models/support_case.py:9`, a linha do nome num import de várias linhas). O import é absoluto e vai à biblioteca: o pacote do projeto com esse nome, `polar/kit/extensions/sqlalchemy`, só se alcança pelo caminho inteiro ou por import relativo, como em `polar/kit/db/postgres.py:16`. O arquivo não redefine o nome [verificado].
- **A pergunta que decide:** o nome vem de fora do projeto? Sim, do SQLAlchemy.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ForeignKey"}`, certeza `alta`. `from sqlalchemy import ForeignKey` (polar/models/support_case.py:9); é do SQLAlchemy. O mypy concorda. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 41. PL-198 · E10 · `polar/models/discount.py:81`

```text
    73      duration_in_months: Mapped[int | None] = mapped_column(Integer, nullable=True)
    74  
    75      redemptions_count: Mapped[int] = mapped_column(
    76          "redemptions_count", Integer, nullable=False, default=0
    77      )
    78  
    79      organization_id: Mapped[UUID] = mapped_column(
    80          Uuid,
>   81          ForeignKey("organizations.id", ondelete="cascade"),
    82          nullable=False,
    83          index=True,
```

- **A ocorrência** `polar/models/discount.py@2438-2448` (linhas 81, `call_observed`): `ForeignKey`. Nome simples `ForeignKey(…)`, em `Discount.organization_id`. [verificado]
- **O dono** no grafo do recorte: `Discount.organization_id` (field) [verificado].
- **Em volta** (leitura do texto): `class Discount(MetadataMixin, RecordModel):` (:54).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` 0 na API (o que o portão lê) [verificado, no grafo].
- **O mypy:** externo: sqlalchemy.sql.schema.ForeignKey (`sqlalchemy.sql.schema.ForeignKey`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from sqlalchemy import ForeignKey` (`polar/models/discount.py:13`, a linha do nome num import de várias linhas). O import é absoluto e vai à biblioteca: o pacote do projeto com esse nome, `polar/kit/extensions/sqlalchemy`, só se alcança pelo caminho inteiro ou por import relativo, como em `polar/kit/db/postgres.py:16`. O arquivo não redefine o nome [verificado].
- **A pergunta que decide:** o nome vem de fora do projeto? Sim, do SQLAlchemy.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"sqlalchemy: ForeignKey"}`, certeza `alta`. `from sqlalchemy import ForeignKey` (polar/models/discount.py:13); é do SQLAlchemy. O mypy concorda. → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.
