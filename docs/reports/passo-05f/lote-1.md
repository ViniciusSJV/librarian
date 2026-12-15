# Passo 5f, lote 1: E1 e E6 (45 chamadas)

**Sessão de validação do passo 5f, Parada 1** (10/12/2026; spec-05f, itens 1 a 3; RD-226, RD-231). O fonte é o clone do Polar inteiro em `C:\Users\beatl\librarian-gabaritos\polar\server\` (`d15f7e7`, limpo; conferido no começo da sessão). As respostas: o recorte (run `20261210-054244`, grafo e medidor `passo-05e\final3\pd2.jsonl`), o inteiro (run `20261210-060311`, medidor `final3\pt.jsonl`, o local do alvo pelo id, RD-226) e o mypy 2.4.1 (o registro do 5e, `amostra-5f.json`). Gerado por `dados/monta-lote.js` a partir de `dados/extrai.js` e `dados/notas-lote-1.json`.

**E1** (30): linha cheia para o projeto, onde mora o `link_falso`; pesam as perguntas 3 (o tipo do receptor no ponto da chamada) e 5 (alguma subclasse sobrescreve, no Polar inteiro). **E6** (15): o `Depends` do FastAPI, "para fora"; pesa a pergunta 4 (o nome não é do projeto).

**Como li o "para fora" do E6:** o medidor grava `certainty: dashed` com `out: import`, mas o portão lê a certeza da lista `out_of_project` da API (`tools/precisao/lib.js:155-156`), linha cheia para fora (RD-123); no Healthchecks, a mesma forma do medidor sai `fora_certa` na linha de base (HC-05) [verificado]. **A relação (DEC-39, DEC-40)** não está no medidor: vem do `/api/calls` do studio das fontes `184761be…`, pedido para as 201 numa cópia da `.studio` do recorte (adendo da Parada 1, `parada-1.md`, seção 7): as 9 construções de classe deste lote saem `instantiates`, as outras 21 do E1 `calls`, e as 15 do E6 na lista `out_of_project` [verificado].

**A linha do alvo** é a que o portão mostra (`show`, `tools/precisao/portao.js:28`; `start_line` da declaração, `tools/precisao/lib.js:87`): num método decorado ou numa dataclass, é a linha do decorador (ex.: `RepositoryBase.from_session (polar/kit/repository/base.py:243)`, o `@classmethod`; o `def` está em `:244`).

**Fonte obrigatório** (RD-231): 30 de 45, marcadas com **F** e listadas primeiro (o porquê na coluna "obrig."). As outras 15 podem ser conferidas sobre a tabela. **N** marca as que tocam um arquivo que o leitor de Python não entende (RD-227).

As duas últimas colunas são suas: **verdade** (`ok`, ou a correção: o alvo como `Rótulo (caminho:linha)`, `externo: …` ou `ambígua: …`) e **como conferiu** (`fonte` ou `tabela`). A coluna "proposta" é do agente: **PROPOSTA**, não verdade (DEC-22).

| # | id | obrig. | ARQUIVO:linha | texto | Librarian (recorte) | mypy | inteiro | proposta | verdade | como conferiu |
|---:|---|---|---|---|---|---|---|---|---|---|
| 1 | PL-001 | **F** (E1) | `tests/subscription/test_service.py:3147` | `utc_now` | cheia `import` → utc_now (polar/kit/utils.py:5) | utc_now (polar/kit/utils.py:5) | igual | PROPOSTA: alvo: utc_now (polar/kit/utils.py:5) (alta) | ok | fonte |
| 2 | PL-002 | **F** (E1) | `tests/subscription/test_service.py:3693` | `SubscriptionUpdateContext` | cheia `import` → SubscriptionUpdateContext (polar/subscription/service.py:516) | SubscriptionUpdateContext (polar/subscription/service.py:516) | igual | PROPOSTA: alvo: SubscriptionUpdateContext (polar/subscription/service.py:516) (instancia) (alta) | ok | fonte |
| 3 | PL-003 | **F** (E1) | `polar/kit/jwt.py:95` | `decode_unsafe` | cheia `scope` → decode_unsafe (polar/kit/jwt.py:69) | decode_unsafe (polar/kit/jwt.py:69) | igual | PROPOSTA: alvo: decode_unsafe (polar/kit/jwt.py:69) (alta) | ok | fonte |
| 4 | PL-004 | **F** (E1) | `polar/receipt/generator.py:69` | `InvoiceHeadingItem` | cheia `import` → InvoiceHeadingItem (polar/invoice/generator.py:70) | InvoiceHeadingItem (polar/invoice/generator.py:70) | igual | PROPOSTA: alvo: InvoiceHeadingItem (polar/invoice/generator.py:70) (instancia) (alta) | ok | fonte |
| 5 | PL-005 | **F** (E1; mypy sem alvo) | `polar/subscription/service.py:935` | `SubscriptionRepository.from_session(session)` | cheia `type` → RepositoryBase.from_session (polar/kit/repository/base.py:243) | sem alvo (variavel) | igual | PROPOSTA: alvo: RepositoryBase.from_session (polar/kit/repository/base.py:243) (alta) | ok | fonte |
| 6 | PL-006 | **F** (E1) | `polar/subscription/service.py:3735` | `self._update_meters_from_reducers(session, redis, subscription)` | cheia `type` → SubscriptionService._update_meters_from_reducers (polar/subscription/service.py:4275) | SubscriptionService._update_meters_from_reducers (polar/subscription/service.py:4275) | igual | PROPOSTA: alvo: SubscriptionService._update_meters_from_reducers (polar/subscription/service.py:4275) (alta) | ok | fonte |
| 7 | PL-007 | **F** (E1) | `tests/billing_interval/test_service.py:155` | `derive_meter_billing_states` | cheia `import` → derive_meter_billing_states (polar/billing_interval/service.py:736) | derive_meter_billing_states (polar/billing_interval/service.py:736) | igual | PROPOSTA: alvo: derive_meter_billing_states (polar/billing_interval/service.py:736) (alta) | ok | fonte |
| 8 | PL-008 | **F** (E1) | `tests/invoice/test_generator.py:369` | `_standard_rated_item` | cheia `scope` → _standard_rated_item (tests/invoice/test_generator.py:333) | _standard_rated_item (tests/invoice/test_generator.py:333) | igual | PROPOSTA: alvo: _standard_rated_item (tests/invoice/test_generator.py:333) (alta) | ok | fonte |
| 9 | PL-009 | **F** (E1; mypy sem alvo) | `polar/models/order_item.py:110` | `cls.format_price_label(price.product, price, seats=seats, units=units)` | cheia `type` → OrderItem.format_price_label (polar/models/order_item.py:66) | sem alvo (sem_no) | igual | PROPOSTA: alvo: OrderItem.format_price_label (polar/models/order_item.py:66) (alta) | ok | fonte |
| 10 | PL-010 | **F** (E1) | `tests/subscription/test_service.py:1166` | `assert_hooks_called_once` | cheia `scope` → assert_hooks_called_once (tests/subscription/test_service.py:169) | assert_hooks_called_once (tests/subscription/test_service.py:169) | igual | PROPOSTA: alvo: assert_hooks_called_once (tests/subscription/test_service.py:169) (alta) | ok | fonte |
| 11 | PL-011 | **F** (E1) | `tests/subscription/test_service.py:949` | `SubscriptionCreateCustomer` | cheia `import` → SubscriptionCreateCustomer (polar/subscription/schemas.py:367) | SubscriptionCreateCustomer (polar/subscription/schemas.py:367) | igual | PROPOSTA: alvo: SubscriptionCreateCustomer (polar/subscription/schemas.py:367) (instancia) (alta) | ok | fonte |
| 12 | PL-012 | **F** (E1) | `tests/order/test_tasks.py:828` | `utc_now` | cheia `import` → utc_now (polar/kit/utils.py:5) | utc_now (polar/kit/utils.py:5) | igual | PROPOSTA: alvo: utc_now (polar/kit/utils.py:5) (alta) | ok | fonte |
| 13 | PL-013 | **F** (E1) | `polar/models/product_price.py:319` | `self._apply_cap(self.unit_amount * billable_units, label)` | cheia `type` → MeteredPrice._apply_cap (polar/models/product_price.py:288) | MeteredPrice._apply_cap (polar/models/product_price.py:288) | igual | PROPOSTA: alvo: MeteredPrice._apply_cap (polar/models/product_price.py:288) (alta) | ok | fonte |
| 14 | PL-014 | **F** (E1) | `tests/billing_entry/test_service.py:994` | `create_system_billing_entry` | cheia `scope` → create_system_billing_entry (tests/billing_entry/test_service.py:261) | create_system_billing_entry (tests/billing_entry/test_service.py:261) | igual | PROPOSTA: alvo: create_system_billing_entry (tests/billing_entry/test_service.py:261) (alta) | ok | fonte |
| 15 | PL-015 | **F** (E1) | `tests/invoice/test_generator.py:415` | `generator._shape_text("John Doe")` | cheia `type` → InvoiceGenerator._shape_text (polar/invoice/generator.py:571) | InvoiceGenerator._shape_text (polar/invoice/generator.py:571) | igual | PROPOSTA: alvo: InvoiceGenerator._shape_text (polar/invoice/generator.py:571) (alta) | ok | fonte |
| 16 | PL-016 | **F** (E1; mypy sem alvo) | `tests/subscription/test_service.py:2984` | `BillingEntryRepository.from_session(session)` | cheia `type` → RepositoryBase.from_session (polar/kit/repository/base.py:243) | sem alvo (variavel) | igual | PROPOSTA: alvo: RepositoryBase.from_session (polar/kit/repository/base.py:243) (alta) | ok | fonte |
| 17 | PL-017 | **F** (E1) | `polar/subscription/service.py:4170` | `BelowMinimumSeats` | cheia `scope` → BelowMinimumSeats (polar/subscription/service.py:334) | BelowMinimumSeats (polar/subscription/service.py:334) | igual | PROPOSTA: alvo: BelowMinimumSeats (polar/subscription/service.py:334) (instancia) (alta) | ok | fonte |
| 18 | PL-018 | **F** (E1) | `polar/models/organization_sso_connection.py:59` | `EncryptedStringType` | cheia `import` → EncryptedStringType (polar/kit/encryption.py:227) | EncryptedStringType (polar/kit/encryption.py:227) | igual | PROPOSTA: alvo: EncryptedStringType (polar/kit/encryption.py:227) (instancia) (alta) | ok | fonte |
| 19 | PL-019 | **F** (E1) | `tests/billing_interval/test_service_usage_windows.py:543` | `MeterChargeLine` | cheia `import` → MeterChargeLine (polar/billing_interval/types.py:20) | MeterChargeLine (polar/billing_interval/types.py:20) | igual | PROPOSTA: alvo: MeterChargeLine (polar/billing_interval/types.py:20) (instancia) (alta) | ok | fonte |
| 20 | PL-020 | **F** (E1) | `polar/billing_interval/service.py:688` | `get_amount` | cheia `scope` → get_amount (polar/billing_interval/service.py:663) | get_amount (polar/billing_interval/service.py:663) | igual | PROPOSTA: alvo: get_amount (polar/billing_interval/service.py:663) (alta) | ok | fonte |
| 21 | PL-021 | **F** (E1) | `tests/billing_entry/test_comparison.py:42` | `Adjustment` | cheia `import` → Adjustment (polar/billing_entry/comparison.py:50) | Adjustment (polar/billing_entry/comparison.py:50) | igual | PROPOSTA: alvo: Adjustment (polar/billing_entry/comparison.py:50) (instancia) (alta) | ok | fonte |
| 22 | PL-022 | **F** (E1) | `tests/billing_entry/test_service.py:133` | `create_graduated_metered_product` | cheia `scope` → create_graduated_metered_product (tests/billing_entry/test_service.py:95) | create_graduated_metered_product (tests/billing_entry/test_service.py:95) | igual | PROPOSTA: alvo: create_graduated_metered_product (tests/billing_entry/test_service.py:95) (alta) | ok | fonte |
| 23 | PL-023 | **F** (E1; mypy sem alvo) | `polar/receipt/service.py:75` | `Receipt.from_order(order, payments, refunds)` | cheia `type` → Receipt.from_order (polar/receipt/generator.py:98) | sem alvo (variavel) | igual | PROPOSTA: alvo: Receipt.from_order (polar/receipt/generator.py:98) (alta) | ok | fonte |
| 24 | PL-024 | **F** (E1; das 47) | `tests/order/test_schemas.py:90` | `self._create("a" * 501)` | cheia `type` → TestOrderCreateDescription._create (tests/order/test_schemas.py:69) | TestOrderCreateDescription._create (tests/order/test_schemas.py:69) | **difere** (G4): cheia `receiver` → TestOrderCreateDescription._create (tests/order/test_schemas.py:69) | PROPOSTA: alvo: TestOrderCreateDescription._create (tests/order/test_schemas.py:69) (alta) | ok | fonte |
| 25 | PL-025 | **F** (E1) | `polar/subscription/service.py:4102` | `self._resolve_trial_end(subscription, product)` | cheia `type` → SubscriptionService._resolve_trial_end (polar/subscription/service.py:4244) | SubscriptionService._resolve_trial_end (polar/subscription/service.py:4244) | igual | PROPOSTA: alvo: SubscriptionService._resolve_trial_end (polar/subscription/service.py:4244) (alta) | ok | fonte |
| 26 | PL-026 | **F** (E1) | `tests/billing_interval/test_service.py:544` | `day` | cheia `scope` → day (tests/billing_interval/test_service.py:482) | day (tests/billing_interval/test_service.py:482) | igual | PROPOSTA: alvo: day (tests/billing_interval/test_service.py:482) (alta) | ok | fonte |
| 27 | PL-027 | **F** (E1) | `polar/credit_note/generator.py:79` | `escape_markdown` | cheia `import` → escape_markdown (polar/invoice/generator.py:59) | escape_markdown (polar/invoice/generator.py:59) | igual | PROPOSTA: alvo: escape_markdown (polar/invoice/generator.py:59) (alta) | ok | fonte |
| 28 | PL-028 | **F** (E1) | `polar/models/payment.py:131` | `StringEnum` | cheia `import` → StringEnum (polar/kit/extensions/sqlalchemy/types.py:34) | StringEnum (polar/kit/extensions/sqlalchemy/types.py:34) | igual | PROPOSTA: alvo: StringEnum (polar/kit/extensions/sqlalchemy/types.py:34) (instancia) (alta) | ok | fonte |
| 29 | PL-029 | **F** (E1) | `tests/subscription/test_service.py:6535` | `SubscriptionUpdateBase` | cheia `import` → SubscriptionUpdateBase (polar/subscription/schemas.py:462) | SubscriptionUpdateBase (polar/subscription/schemas.py:462) | igual | PROPOSTA: alvo: SubscriptionUpdateBase (polar/subscription/schemas.py:462) (instancia) (alta) | ok | fonte |
| 30 | PL-030 | **F** (E1) | `tests/billing_entry/test_service.py:2685` | `enable_reducer_billing` | cheia `scope` → enable_reducer_billing (tests/billing_entry/test_service.py:1681) | enable_reducer_billing (tests/billing_entry/test_service.py:1681) | igual | PROPOSTA: alvo: enable_reducer_billing (tests/billing_entry/test_service.py:1681) (alta) | ok | fonte |
| 31 | PL-121 | — | `polar/subscription/endpoints.py:267` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 32 | PL-122 | — | `polar/order/endpoints.py:361` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 33 | PL-123 | — | `polar/subscription/endpoints.py:237` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 34 | PL-124 | — | `polar/order/endpoints.py:189` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 35 | PL-125 | — | `polar/order/endpoints.py:335` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 36 | PL-126 | — | `polar/order/auth.py:23` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 37 | PL-127 | — | `polar/order/auth.py:60` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 38 | PL-128 | — | `polar/kit/metadata.py:160` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 39 | PL-129 | — | `polar/subscription/endpoints.py:317` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 40 | PL-130 | — | `polar/subscription/sorting.py:23` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 41 | PL-131 | — | `polar/subscription/endpoints.py:523` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 42 | PL-132 | — | `polar/order/endpoints.py:291` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 43 | PL-133 | — | `polar/order/endpoints.py:103` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 44 | PL-134 | — | `polar/subscription/auth.py:17` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |
| 45 | PL-135 | — | `polar/order/endpoints.py:385` | `Depends` | para fora (`import`) | externo: fastapi.param_functions.Depends | igual | PROPOSTA: externo: fastapi: Depends (alta) | ok | fonte |

## As fichas

Em cada ficha: o trecho do fonte (`>` marca a linha da chamada; `|`, as outras linhas da ocorrência), a ocorrência inteira pelos bytes da `occKey`, o dono no grafo do recorte, o que há em volta, o receptor, a classe e as bases, as respostas, a pergunta que decide e a PROPOSTA. A categoria ao lado da proposta é a conta do portão (`classify`, `tools/precisao/portao.js:72-80`, copiada em `dados/categoria.js`) se a proposta for aceita.

### 1. PL-001 · E1 · `tests/subscription/test_service.py:3147` · fonte obrigatório (E1)

```text
  3139          save_fixture: SaveFixture,
  3140          product: Product,
  3141          customer: Customer,
  3142      ) -> None:
  3143          subscription = await create_active_subscription(
  3144              save_fixture,
  3145              product=product,
  3146              customer=customer,
> 3147              scheduler_locked_at=utc_now(),
  3148          )
  3149          subscription.meter_interval = SubscriptionRecurringInterval.month
```

- **A ocorrência** `tests/subscription/test_service.py@120550-120557` (linhas 3147, `call_observed`): `utc_now`. Nome simples `utc_now()`, sem receptor. [verificado]
- **O dono** no grafo do recorte: `TestCycle.test_cycle_rearms_meter_clock` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_cycle_rearms_meter_clock( self, session: AsyncSession, enqueue_job_mock: MagicMock, enqueue_email_mock: M` (:3133) ⊂ `class TestCycle:` (:1860).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → utc_now (polar/kit/utils.py:5) [function] [verificado, no grafo].
- **O mypy:** utc_now (polar/kit/utils.py:5) (`polar.kit.utils.utc_now`). 
- **O inteiro:** cheia `import` → utc_now (polar/kit/utils.py:5) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.kit.utils import utc_now` (`tests/subscription/test_service.py:43`), o único vínculo do nome no arquivo; `def utc_now() -> datetime:` no nível do módulo (`polar/kit/utils.py:5`); nenhum parâmetro `utc_now` no `def` em volta [verificado].
- **A pergunta que decide:** o nome vem do import? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"utc_now (polar/kit/utils.py:5)"}`, certeza `alta`. `from polar.kit.utils import utc_now` (tests/subscription/test_service.py:43); função do módulo em polar/kit/utils.py:5. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 2. PL-002 · E1 · `tests/subscription/test_service.py:3693` · fonte obrigatório (E1)

```text
  3685          subscription = await create_subscription(
  3686              save_fixture,
  3687              product=product,
  3688              customer=customer,
  3689              status=SubscriptionStatus.canceled,
  3690          )
  3691  
  3692          with pytest.raises(AlreadyCanceledSubscription):
> 3693              async with SubscriptionUpdateContext(
  3694                  session, subscription, subscription_service
  3695              ) as ctx:
```

- **A ocorrência** `tests/subscription/test_service.py@142649-142674` (linhas 3693, `call_observed`): `SubscriptionUpdateContext`. Nome simples `SubscriptionUpdateContext(…)`, a construção de uma classe (o `async with` usa o objeto construído). [verificado]
- **O dono** no grafo do recorte: `TestRevoke.test_already_canceled` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_already_canceled( self, session: AsyncSession, save_fixture: SaveFixture, product: Product, customer: Cus` (:3678) ⊂ `class TestRevoke:` (:3677).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → SubscriptionUpdateContext (polar/subscription/service.py:516) [class] [verificado, no grafo].
- **O mypy:** SubscriptionUpdateContext (polar/subscription/service.py:516) (`polar.subscription.service.SubscriptionUpdateContext`). 
- **O inteiro:** cheia `import` → SubscriptionUpdateContext (polar/subscription/service.py:516) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.subscription.service import SubscriptionUpdateContext` (`tests/subscription/test_service.py:124`, no import entre parênteses); `class SubscriptionUpdateContext:` (`polar/subscription/service.py:516`) [verificado].
- **A pergunta que decide:** o nome vem do import e é uma classe? Sim: a relação é construção (DEC-39).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionUpdateContext (polar/subscription/service.py:516)","relacao":"instancia"}`, certeza `alta`. Import de polar.subscription.service (tests/subscription/test_service.py:124); a classe em polar/subscription/service.py:516, construída no `async with`. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 3. PL-003 · E1 · `polar/kit/jwt.py:95` · fonte obrigatório (E1)

```text
    87  def decode_sync(
    88      *,
    89      token: str,
    90      type: TYPE,
    91      audience: str | None = None,
    92      issuer: str | None = None,
    93      require: Sequence[str] = (),
    94  ) -> dict[str, Any]:
>   95      res = decode_unsafe(token=token, audience=audience, issuer=issuer, require=require)
    96  
    97      token_type = res.get("type", "")
```

- **A ocorrência** `polar/kit/jwt.py@2394-2407` (linhas 95, `call_observed`): `decode_unsafe`. Nome simples `decode_unsafe(…)`. [verificado]
- **O dono** no grafo do recorte: `decode_sync` (function) [verificado].
- **Em volta** (leitura do texto): `def decode_sync( *, token: str, type: TYPE, audience: str \| None = None, issuer: str \| None = None, require: Sequence[st` (:87).
- **O Librarian (recorte):** cheia `scope`, `basis` `scope`, `candidates` do medidor: 1 → decode_unsafe (polar/kit/jwt.py:69) [function] [verificado, no grafo].
- **O mypy:** decode_unsafe (polar/kit/jwt.py:69) (`polar.kit.jwt.decode_unsafe`). 
- **O inteiro:** cheia `scope` → decode_unsafe (polar/kit/jwt.py:69) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `def decode_unsafe(` no nível do módulo (`polar/kit/jwt.py:69`), no mesmo arquivo da chamada, que está em `decode_sync` (`:87`); nenhum outro vínculo do nome no arquivo [verificado].
- **A pergunta que decide:** o nome é a função do próprio módulo? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"decode_unsafe (polar/kit/jwt.py:69)"}`, certeza `alta`. Função do próprio módulo (polar/kit/jwt.py:69). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 4. PL-004 · E1 · `polar/receipt/generator.py:69` · fonte obrigatório (E1)

```text
    61          if self.invoice_number is not None:
    62              items.append(
    63                  InvoiceHeadingItem(label="Invoice number", value=self.invoice_number)
    64              )
    65          items.append(InvoiceHeadingItem(label="Receipt number", value=self.number))
    66          if self.paid_at is not None:
    67              items.append(InvoiceHeadingItem(label="Date paid", value=self.paid_at))
    68          else:
>   69              items.append(InvoiceHeadingItem(label="Date of issue", value=self.date))
    70          items.extend(self.extra_heading_items or [])
    71          return items
```

- **A ocorrência** `polar/receipt/generator.py@2206-2224` (linhas 69, `call_observed`): `InvoiceHeadingItem`. Nome simples `InvoiceHeadingItem(…)`, a construção de uma classe. [verificado]
- **O dono** no grafo do recorte: `Receipt.heading_items` (method) [verificado].
- **Em volta** (leitura do texto): `def heading_items(self) -> list[InvoiceHeadingItem]:` (:59) ⊂ `class Receipt(Invoice):` (:51).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → InvoiceHeadingItem (polar/invoice/generator.py:70) [class] [verificado, no grafo].
- **O mypy:** InvoiceHeadingItem (polar/invoice/generator.py:70) (`polar.invoice.generator.InvoiceHeadingItem`). 
- **O inteiro:** cheia `import` → InvoiceHeadingItem (polar/invoice/generator.py:70) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.invoice.generator import InvoiceHeadingItem` (`polar/receipt/generator.py:12`); `class InvoiceHeadingItem(BaseModel):` (`polar/invoice/generator.py:70`), um modelo do pydantic [verificado].
- **A pergunta que decide:** o nome vem do import e é uma classe? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"InvoiceHeadingItem (polar/invoice/generator.py:70)","relacao":"instancia"}`, certeza `alta`. Import de polar.invoice.generator (polar/receipt/generator.py:12); a classe em polar/invoice/generator.py:70, construída. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 5. PL-005 · E1 · `polar/subscription/service.py:935` · fonte obrigatório (E1; mypy sem alvo)

```text
   927                  product.organization,
   928                  customer_email=customer.email,
   929                  customer_id=customer.id,
   930              )
   931          ):
   932              raise TrialAlreadyRedeemed()
   933  
   934          if is_trial and not product.organization.allow_multiple_subscriptions:
>  935              repository = SubscriptionRepository.from_session(session)
   936              if await repository.list_billable_by_customer(customer.id):
   937                  raise AlreadyActiveSubscription()
```

- **A ocorrência** `polar/subscription/service.py@34418-34462` (linhas 935, `method_call_observed`): `SubscriptionRepository.from_session(session)`. `SubscriptionRepository.from_session(session)`: o método `from_session`, chamado pela classe. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService.create` (method) [verificado].
- **Em volta** (leitura do texto): `async def create( self, session: AsyncSession, subscription_create: SubscriptionCreate \| SubscriptionCreateExternal, aut` (:783) ⊂ `class SubscriptionService:` (:636).
- **O receptor:** a classe `SubscriptionRepository`, por `from .repository import SubscriptionRepository` (`polar/subscription/service.py:151`) [verificado].
- **A classe e as bases:** `class SubscriptionRepository(RepositorySortingMixin[…], RepositorySoftDeletionIDMixin[…], RepositorySoftDeletionMixin[…], RepositoryBase[Subscription])` (`polar/subscription/repository.py:104-109`). `grep 'def from_session'` no `server/` inteiro: 3, em `RepositoryBase` (`polar/kit/repository/base.py:244`, o `@classmethod` em `:243`), `AuthzRepository` (`polar/authz/repository.py:119`) e `UserOrganizationRepository` (`polar/user_organization/repository.py:25`); os dois últimos não estão nas bases. Nem a classe nem os mixins o definem: roda o de `RepositoryBase` [verificado].
- **O Librarian (recorte):** cheia `type`, `basis` `type`, `candidates` do medidor: 1 → RepositoryBase.from_session (polar/kit/repository/base.py:243) [method] [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo: o mypy dá "variável" para um método decorado (o `@classmethod`); decide o fonte.
- **O inteiro:** cheia `type` → RepositoryBase.from_session (polar/kit/repository/base.py:243) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** pela ordem das bases, quem define `from_session`? Só `RepositoryBase`.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"RepositoryBase.from_session (polar/kit/repository/base.py:243)"}`, certeza `alta`. SubscriptionRepository (polar/subscription/repository.py:104) herda de três mixins e de RepositoryBase; só RepositoryBase define from_session (polar/kit/repository/base.py:243-245, `return cls(session)`). O mypy não dá alvo (classmethod). → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 6. PL-006 · E1 · `polar/subscription/service.py:3735` · fonte obrigatório (E1)

```text
  3727      async def update_meters(
  3728          self, session: AsyncSession, redis: Redis, subscription: Subscription
  3729      ) -> Subscription:
  3730          # First reset all meters, since we're computing from every entry
  3731          for subscription_meter in subscription.meters:
  3732              subscription_meter.reset()
  3733  
  3734          if subscription.organization.is_reducer_billing_enabled:
> 3735              await self._update_meters_from_reducers(session, redis, subscription)
  3736          else:
  3737              await self._update_meters_from_billing_entries(session, subscription)
```

- **A ocorrência** `polar/subscription/service.py@151890-151953` (linhas 3735, `method_call_observed`): `self._update_meters_from_reducers(session, redis, subscription)`. `self._update_meters_from_reducers(session, redis, subscription)`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService.update_meters` (method) [verificado].
- **Em volta** (leitura do texto): `async def update_meters( self, session: AsyncSession, redis: Redis, subscription: Subscription ) -> Subscription:` (:3727) ⊂ `class SubscriptionService:` (:636).
- **O receptor:** `self`, em `SubscriptionService.update_meters` (`polar/subscription/service.py:3727`) [verificado].
- **A classe e as bases:** `class SubscriptionService:` sem bases (`polar/subscription/service.py:636`); o método em `:4275`, o único `def _update_meters_from_reducers` do `server/`; nenhuma subclasse de `SubscriptionService` no `server/` (`grep 'class \w+(.*SubscriptionService'`: 0) [verificado].
- **O Librarian (recorte):** cheia `type`, `basis` `type`, `candidates` do medidor: 1 → SubscriptionService._update_meters_from_reducers (polar/subscription/service.py:4275) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService._update_meters_from_reducers (polar/subscription/service.py:4275) (`polar.subscription.service.SubscriptionService._update_meters_from_reducers`). 
- **O inteiro:** cheia `type` → SubscriptionService._update_meters_from_reducers (polar/subscription/service.py:4275) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** alguma subclasse sobrescreve? Não há subclasse.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService._update_meters_from_reducers (polar/subscription/service.py:4275)"}`, certeza `alta`. `self` em SubscriptionService (polar/subscription/service.py:636), sem subclasses no server/; o método só existe em :4275. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 7. PL-007 · E1 · `tests/billing_interval/test_service.py:155` · fonte obrigatório (E1)

```text
   147              SubscriptionMeterBillingState(
   148                  second_meter.id, tiered_price.id, UsagePolicy.charge
   149              ),
   150          )
   151  
   152      def test_renewal_discount_and_scheduled_changes_do_not_change_states(
   153          self, subscription: Subscription, meter: Meter
   154      ) -> None:
>  155          original = derive_meter_billing_states(subscription)
   156          subscription.current_period_start = CHANGE
   157          subscription.current_period_end = END
```

- **A ocorrência** `tests/billing_interval/test_service.py@4991-5018` (linhas 155, `call_observed`): `derive_meter_billing_states`. Nome simples `derive_meter_billing_states(subscription)`. [verificado]
- **O dono** no grafo do recorte: `TestDeriveMeterBillingStates.test_renewal_discount_and_scheduled_changes_do_not_change_states` (method) [verificado].
- **Em volta** (leitura do texto): `def test_renewal_discount_and_scheduled_changes_do_not_change_states( self, subscription: Subscription, meter: Meter ) -` (:152) ⊂ `class TestDeriveMeterBillingStates:` (:72).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → derive_meter_billing_states (polar/billing_interval/service.py:736) [function] [verificado, no grafo].
- **O mypy:** derive_meter_billing_states (polar/billing_interval/service.py:736) (`polar.billing_interval.service.derive_meter_billing_states`). 
- **O inteiro:** cheia `import` → derive_meter_billing_states (polar/billing_interval/service.py:736) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.billing_interval.service import derive_meter_billing_states` (`tests/billing_interval/test_service.py:6`); `def derive_meter_billing_states(` no nível do módulo (`polar/billing_interval/service.py:736`) [verificado].
- **A pergunta que decide:** o nome vem do import? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"derive_meter_billing_states (polar/billing_interval/service.py:736)"}`, certeza `alta`. Import de polar.billing_interval.service (tests/billing_interval/test_service.py:6); função em polar/billing_interval/service.py:736. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 8. PL-008 · E1 · `tests/invoice/test_generator.py:369` · fonte obrigatório (E1)

```text
   361  def test_multiple_fractional_tax_breakdown_sums_to_tax_amount(
   362      invoice: Invoice,
   363  ) -> None:
   364      invoice = invoice.model_copy(
   365          update={
   366              "tax_amount": 3_00,
   367              "tax_breakdown": [
   368                  _standard_rated_item("State Tax", 100.4),
>  369                  _standard_rated_item("County Tax", 100.3),
   370                  _standard_rated_item("City Tax", 99.3),
   371              ],
```

- **A ocorrência** `tests/invoice/test_generator.py@12975-12995` (linhas 369, `call_observed`): `_standard_rated_item`. Nome simples `_standard_rated_item("County Tax", 100.3)`, a segunda das três da lista (a da linha 369). [verificado]
- **O dono** no grafo do recorte: `test_multiple_fractional_tax_breakdown_sums_to_tax_amount` (function) [verificado].
- **Em volta** (leitura do texto): `def test_multiple_fractional_tax_breakdown_sums_to_tax_amount( invoice: Invoice, ) -> None:` (:361).
- **O Librarian (recorte):** cheia `scope`, `basis` `scope`, `candidates` do medidor: 1 → _standard_rated_item (tests/invoice/test_generator.py:333) [function] [verificado, no grafo].
- **O mypy:** _standard_rated_item (tests/invoice/test_generator.py:333) (`tests.invoice.test_generator._standard_rated_item`). 
- **O inteiro:** cheia `scope` → _standard_rated_item (tests/invoice/test_generator.py:333) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `def _standard_rated_item(` no nível do módulo (`tests/invoice/test_generator.py:333`), o único vínculo do nome no arquivo [verificado].
- **A pergunta que decide:** o nome é a função do próprio módulo? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"_standard_rated_item (tests/invoice/test_generator.py:333)"}`, certeza `alta`. Função do próprio módulo de teste (tests/invoice/test_generator.py:333). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 9. PL-009 · E1 · `polar/models/order_item.py:110` · fonte obrigatório (E1; mypy sem alvo)

```text
   102              assert seats is not None, "seats must be provided for seat-based prices"
   103              amount = price.calculate_amount(seats)
   104          elif isinstance(price, ProductPriceUnit):
   105              assert units is not None, "units must be provided for unit-based prices"
   106              amount = price.calculate_amount(units)
   107          return cls(
   108              label=label
   109              if label is not None
>  110              else cls.format_price_label(price.product, price, seats=seats, units=units),
   111              amount=amount,
   112              tax_amount=tax_amount,
```

- **A ocorrência** `polar/models/order_item.py@4290-4360` (linhas 110, `method_call_observed`): `cls.format_price_label(price.product, price, seats=seats, units=units)`. `cls.format_price_label(price.product, price, seats=seats, units=units)`. [verificado]
- **O dono** no grafo do recorte: `OrderItem.from_price` (method) [verificado].
- **Em volta** (leitura do texto): `def from_price( cls, price: ProductPrice, tax_amount: int, amount: int \| None = None, seats: int \| None = None, units: i` (:88) ⊂ `class OrderItem(RecordModel):` (:23).
- **O receptor:** `cls`, no `@classmethod` `OrderItem.from_price` (`polar/models/order_item.py:88`, que termina em `return cls(…)`) [verificado].
- **A classe e as bases:** `class OrderItem(RecordModel):` (`polar/models/order_item.py:23`); `format_price_label` é `@classmethod` da própria classe (`:66`, o `def` em `:67`), o único `def format_price_label` do `server/`; nenhuma subclasse de `OrderItem` no `server/` [verificado].
- **O Librarian (recorte):** cheia `type`, `basis` `type`, `candidates` do medidor: 1 → OrderItem.format_price_label (polar/models/order_item.py:66) [method] [verificado, no grafo].
- **O mypy:** sem alvo (sem_no). Sem alvo (`sem_no`); decide o fonte.
- **O inteiro:** cheia `type` → OrderItem.format_price_label (polar/models/order_item.py:66) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** `cls` pode ser uma subclasse que sobrescreve? Não há subclasse.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"OrderItem.format_price_label (polar/models/order_item.py:66)"}`, certeza `alta`. `cls` no classmethod OrderItem.from_price (polar/models/order_item.py:88); format_price_label só existe em OrderItem (:66-67), sem subclasses no server/. O mypy não dá alvo. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 10. PL-010 · E1 · `tests/subscription/test_service.py:1166` · fonte obrigatório (E1)

```text
  1158  
  1159          assert subscription.status == SubscriptionStatus.active
  1160          assert subscription.product_id == product.id
  1161          assert subscription.customer_id == customer.id
  1162          assert subscription.amount == 0
  1163          assert subscription.currency == "usd"
  1164          assert subscription.seats == 1
  1165  
> 1166          assert_hooks_called_once(subscription_hooks, {"activated", "updated"})
  1167          enqueue_benefits_grants_mock.assert_called_once_with(session, subscription)
  1168  
```

- **A ocorrência** `tests/subscription/test_service.py@42946-42970` (linhas 1166, `call_observed`): `assert_hooks_called_once`. Nome simples `assert_hooks_called_once(…)`. [verificado]
- **O dono** no grafo do recorte: `TestCreate.test_fully_free_product` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_fully_free_product( self, enqueue_benefits_grants_mock: MagicMock, subscription_hooks: Hooks, save_fixtur` (:1132) ⊂ `class TestCreate:` (:294).
- **O Librarian (recorte):** cheia `scope`, `basis` `scope`, `candidates` do medidor: 1 → assert_hooks_called_once (tests/subscription/test_service.py:169) [function] [verificado, no grafo].
- **O mypy:** assert_hooks_called_once (tests/subscription/test_service.py:169) (`tests.subscription.test_service.assert_hooks_called_once`). 
- **O inteiro:** cheia `scope` → assert_hooks_called_once (tests/subscription/test_service.py:169) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `def assert_hooks_called_once(` no nível do módulo (`tests/subscription/test_service.py:169`), o único vínculo do nome no arquivo [verificado].
- **A pergunta que decide:** o nome é a função do próprio módulo? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"assert_hooks_called_once (tests/subscription/test_service.py:169)"}`, certeza `alta`. Função do próprio módulo de teste (tests/subscription/test_service.py:169). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 11. PL-011 · E1 · `tests/subscription/test_service.py:949` · fonte obrigatório (E1)

```text
   941      ) -> None:
   942          product = await create_product(
   943              save_fixture,
   944              organization=organization,
   945              recurring_interval=SubscriptionRecurringInterval.month,
   946              prices=[("seat", 1000, "usd")],
   947          )
   948  
>  949          subscription_create = SubscriptionCreateCustomer(
   950              product_id=product.id,
   951              customer_id=customer.id,
```

- **A ocorrência** `tests/subscription/test_service.py@35246-35272` (linhas 949, `call_observed`): `SubscriptionCreateCustomer`. Nome simples `SubscriptionCreateCustomer(…)`, a construção de uma classe. [verificado]
- **O dono** no grafo do recorte: `TestCreate.test_paid_seat_based_rejected` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_paid_seat_based_rejected( self, save_fixture: SaveFixture, session: AsyncSession, auth_subject: AuthSubje` (:933) ⊂ `class TestCreate:` (:294).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → SubscriptionCreateCustomer (polar/subscription/schemas.py:367) [class] [verificado, no grafo].
- **O mypy:** SubscriptionCreateCustomer (polar/subscription/schemas.py:367) (`polar.subscription.schemas.SubscriptionCreateCustomer`). 
- **O inteiro:** cheia `import` → SubscriptionCreateCustomer (polar/subscription/schemas.py:367) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.subscription.schemas import (… SubscriptionCreateCustomer …)` (`tests/subscription/test_service.py:101`, o import entre parênteses); `class SubscriptionCreateCustomer(SubscriptionCreateBase):` (`polar/subscription/schemas.py:367`) [verificado].
- **A pergunta que decide:** o nome vem do import e é uma classe? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionCreateCustomer (polar/subscription/schemas.py:367)","relacao":"instancia"}`, certeza `alta`. Import de polar.subscription.schemas (tests/subscription/test_service.py:101); a classe em polar/subscription/schemas.py:367, construída. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 12. PL-012 · E1 · `tests/order/test_tasks.py:828` · fonte obrigatório (E1)

```text
   820          # Given an order that already holds a payment lock
   821          customer = await create_customer(save_fixture, organization=organization)
   822          payment_method = await create_payment_method(save_fixture, customer=customer)
   823          order = await create_order(
   824              save_fixture,
   825              product=product,
   826              customer=customer,
   827              status=OrderStatus.pending,
>  828              payment_lock_acquired_at=utc_now(),
   829          )
   830  
```

- **A ocorrência** `tests/order/test_tasks.py@28546-28553` (linhas 828, `call_observed`): `utc_now`. Nome simples `utc_now()`. [verificado]
- **O dono** no grafo do recorte: `TestTriggerPayment.test_trigger_payment_already_in_progress_no_retry` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_trigger_payment_already_in_progress_no_retry( self, save_fixture: SaveFixture, product: Product, organiza` (:813) ⊂ `class TestTriggerPayment:` (:748).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → utc_now (polar/kit/utils.py:5) [function] [verificado, no grafo].
- **O mypy:** utc_now (polar/kit/utils.py:5) (`polar.kit.utils.utc_now`). 
- **O inteiro:** cheia `import` → utc_now (polar/kit/utils.py:5) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.kit.utils import utc_now` (`tests/order/test_tasks.py:13`), o único vínculo do nome no arquivo; `def utc_now()` em `polar/kit/utils.py:5` [verificado].
- **A pergunta que decide:** o nome vem do import? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"utc_now (polar/kit/utils.py:5)"}`, certeza `alta`. `from polar.kit.utils import utc_now` (tests/order/test_tasks.py:13); função em polar/kit/utils.py:5. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 13. PL-013 · E1 · `polar/models/product_price.py:319` · fonte obrigatório (E1)

```text
   311      def get_amount_and_label(
   312          self, units: float, credited_units: int | Decimal = 0
   313      ) -> tuple[int, str]:
   314          billable_units = max(Decimal(0), Decimal(str(units)) - credited_units)
   315          label = (
   316              f"({self._format_units(units, credited_units)}) × "
   317              f"{format_currency(self.unit_amount, self.price_currency, decimal_quantization=False)}"
   318          )
>  319          return self._apply_cap(self.unit_amount * billable_units, label)
   320  
   321      __mapper_args__ = {
```

- **A ocorrência** `polar/models/product_price.py@9945-10002` (linhas 319, `method_call_observed`): `self._apply_cap(self.unit_amount * billable_units, label)`. `self._apply_cap(self.unit_amount * billable_units, label)` (o exemplo 1 da documentação 5f, seção 8.3). [verificado]
- **O dono** no grafo do recorte: `ProductPriceMeteredUnit.get_amount_and_label` (method) [verificado].
- **Em volta** (leitura do texto): `def get_amount_and_label( self, units: float, credited_units: int \| Decimal = 0 ) -> tuple[int, str]:` (:311) ⊂ `class ProductPriceMeteredUnit(MeteredPrice, ProductPrice):` (:298).
- **O receptor:** `self`, em `ProductPriceMeteredUnit.get_amount_and_label` (`polar/models/product_price.py:311`) [verificado].
- **A classe e as bases:** `class ProductPriceMeteredUnit(MeteredPrice, ProductPrice):` (`polar/models/product_price.py:298`); pela ordem das bases, `MeteredPrice` (`:249`) define `_apply_cap` (`:288`), o único `def _apply_cap` do `server/`; nenhuma subclasse de `ProductPriceMeteredUnit` no `server/` [verificado].
- **O Librarian (recorte):** cheia `type`, `basis` `type`, `candidates` do medidor: 1 → MeteredPrice._apply_cap (polar/models/product_price.py:288) [method] [verificado, no grafo].
- **O mypy:** MeteredPrice._apply_cap (polar/models/product_price.py:288) (`polar.models.product_price.MeteredPrice._apply_cap`). 
- **O inteiro:** cheia `type` → MeteredPrice._apply_cap (polar/models/product_price.py:288) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** alguma subclasse sobrescreve? Não há subclasse; o método só existe em `MeteredPrice`.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"MeteredPrice._apply_cap (polar/models/product_price.py:288)"}`, certeza `alta`. `self` em ProductPriceMeteredUnit(MeteredPrice, ProductPrice) (polar/models/product_price.py:298); _apply_cap só em MeteredPrice (:288), sem subclasses no server/. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 14. PL-014 · E1 · `tests/billing_entry/test_service.py:994` · fonte obrigatório (E1)

```text
   986          await create_system_billing_entry(
   987              save_fixture,
   988              customer=customer,
   989              price=price,
   990              subscription=subscription,
   991              meter=count_meter,
   992              name=SystemEvent.meter_reset,
   993          )
>  994          await create_system_billing_entry(
   995              save_fixture,
   996              customer=customer,
```

- **A ocorrência** `tests/billing_entry/test_service.py@33839-33866` (linhas 994, `call_observed`): `create_system_billing_entry`. Nome simples `create_system_billing_entry(…)` (com `await`). [verificado]
- **O dono** no grafo do recorte: `TestCreateOrderItemsFromPending.test_count_meter_excludes_system_entries` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_count_meter_excludes_system_entries( self, save_fixture: SaveFixture, session: AsyncSession, customer: Cu` (:942) ⊂ `class TestCreateOrderItemsFromPending:` (:403).
- **O Librarian (recorte):** cheia `scope`, `basis` `scope`, `candidates` do medidor: 1 → create_system_billing_entry (tests/billing_entry/test_service.py:261) [function] [verificado, no grafo].
- **O mypy:** create_system_billing_entry (tests/billing_entry/test_service.py:261) (`tests.billing_entry.test_service.create_system_billing_entry`). 
- **O inteiro:** cheia `scope` → create_system_billing_entry (tests/billing_entry/test_service.py:261) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `async def create_system_billing_entry(` no nível do módulo (`tests/billing_entry/test_service.py:261`), o único vínculo do nome no arquivo [verificado].
- **A pergunta que decide:** o nome é a função do próprio módulo? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"create_system_billing_entry (tests/billing_entry/test_service.py:261)"}`, certeza `alta`. Função do próprio módulo de teste (tests/billing_entry/test_service.py:261). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 15. PL-015 · E1 · `tests/invoice/test_generator.py:415` · fonte obrigatório (E1)

```text
   407      output = generator.output()
   408      assert isinstance(output, bytearray)
   409      assert len(output) > 0
   410  
   411  
   412  def test_shape_text_falls_back_on_unsupported_text(invoice: Invoice) -> None:
   413      generator = InvoiceGenerator(invoice)
   414  
>  415      assert generator._shape_text("John Doe") == "John Doe"
   416      assert generator._shape_text(UNSUPPORTED_BIDI_NAME) == UNSUPPORTED_BIDI_NAME
   417  
```

- **A ocorrência** `tests/invoice/test_generator.py@14601-14634` (linhas 415, `method_call_observed`): `generator._shape_text("John Doe")`. `generator._shape_text("John Doe")`. [verificado]
- **O dono** no grafo do recorte: `test_shape_text_falls_back_on_unsupported_text` (function) [verificado].
- **Em volta** (leitura do texto): `def test_shape_text_falls_back_on_unsupported_text(invoice: Invoice) -> None:` (:412).
- **O receptor:** `generator = InvoiceGenerator(invoice)` (`tests/invoice/test_generator.py:413`), com `from polar.invoice.generator import InvoiceGenerator` (`:10`) [verificado].
- **A classe e as bases:** O objeto é construído como `InvoiceGenerator`; `_shape_text` em `polar/invoice/generator.py:571`, o único `def _shape_text` do `server/`. As subclasses `CreditNoteGenerator` (`polar/credit_note/generator.py:136`) e `ReceiptGenerator` (`polar/receipt/generator.py:173`) não o sobrescrevem e não são o objeto daqui [verificado].
- **O Librarian (recorte):** cheia `type`, `basis` `type`, `candidates` do medidor: 1 → InvoiceGenerator._shape_text (polar/invoice/generator.py:571) [method] [verificado, no grafo].
- **O mypy:** InvoiceGenerator._shape_text (polar/invoice/generator.py:571) (`polar.invoice.generator.InvoiceGenerator._shape_text`). 
- **O inteiro:** cheia `type` → InvoiceGenerator._shape_text (polar/invoice/generator.py:571) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** o tipo no ponto da chamada é exatamente `InvoiceGenerator`? Sim, construído duas linhas acima.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"InvoiceGenerator._shape_text (polar/invoice/generator.py:571)"}`, certeza `alta`. generator = InvoiceGenerator(invoice) (tests/invoice/test_generator.py:413); _shape_text só existe em polar/invoice/generator.py:571. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 16. PL-016 · E1 · `tests/subscription/test_service.py:2984` · fonte obrigatório (E1; mypy sem alvo)

```text
  2976          assert updated_subscription.current_period_end is not None
  2977          assert previous_current_period_end is not None
  2978          assert updated_subscription.current_period_end > previous_current_period_end
  2979          assert updated_subscription.scheduler_locked_at is None
  2980          assert updated_subscription.pending_update is None
  2981  
  2982          price = product.prices[0]
  2983          assert is_fixed_price(price)
> 2984          billing_entry_repository = BillingEntryRepository.from_session(session)
  2985          billing_entries = await billing_entry_repository.get_pending_by_subscription(
  2986              subscription.id
```

- **A ocorrência** `tests/subscription/test_service.py@114084-114128` (linhas 2984, `method_call_observed`): `BillingEntryRepository.from_session(session)`. `BillingEntryRepository.from_session(session)`: o método `from_session`, chamado pela classe. [verificado]
- **O dono** no grafo do recorte: `TestCycle.test_pending_update_product_prices_archived` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_pending_update_product_prices_archived( self, session: AsyncSession, enqueue_job_mock: MagicMock, enqueue` (:2928) ⊂ `class TestCycle:` (:1860).
- **O receptor:** a classe `BillingEntryRepository`, por `from polar.billing_entry.repository import BillingEntryRepository` (`tests/subscription/test_service.py:16`) [verificado].
- **A classe e as bases:** `class BillingEntryRepository(RepositorySoftDeletionIDMixin[…], RepositorySoftDeletionMixin[…], RepositoryBase[BillingEntry])` (`polar/billing_entry/repository.py:29-33`); só `RepositoryBase` define `from_session` (`polar/kit/repository/base.py:243`; os outros dois `def from_session` do `server/` são de classes fora das bases, como no PL-005) [verificado].
- **O Librarian (recorte):** cheia `type`, `basis` `type`, `candidates` do medidor: 1 → RepositoryBase.from_session (polar/kit/repository/base.py:243) [method] [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo: "variável" (o `@classmethod`); decide o fonte.
- **O inteiro:** cheia `type` → RepositoryBase.from_session (polar/kit/repository/base.py:243) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** pela ordem das bases, quem define `from_session`? Só `RepositoryBase`.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"RepositoryBase.from_session (polar/kit/repository/base.py:243)"}`, certeza `alta`. BillingEntryRepository (polar/billing_entry/repository.py:29) herda de dois mixins e de RepositoryBase; só RepositoryBase define from_session (polar/kit/repository/base.py:243). O mypy não dá alvo (classmethod). → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 17. PL-017 · E1 · `polar/subscription/service.py:4170` · fonte obrigatório (E1)

```text
  4162              return False
  4163  
  4164          if any(is_seat_price(price) for price in subscription.prices):
  4165              seats = subscription.seats
  4166              if seats is None:
  4167                  return False
  4168              minimum_seats = seat_price.get_minimum_seats()
  4169              if seats < minimum_seats:
> 4170                  raise BelowMinimumSeats(
  4171                      subscription, minimum_seats, seats, product_id=product_id
  4172                  )
```

- **A ocorrência** `polar/subscription/service.py@169614-169631` (linhas 4170, `call_observed`): `BelowMinimumSeats`. Nome simples `BelowMinimumSeats(…)`, a construção de uma exceção no `raise`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService._promote_seats_for_seat_transition` (method) [verificado].
- **Em volta** (leitura do texto): `def _promote_seats_for_seat_transition( self, subscription: Subscription, currency_prices: PriceSet, proration_behavior:` (:4145) ⊂ `class SubscriptionService:` (:636).
- **O Librarian (recorte):** cheia `scope`, `basis` `scope`, `candidates` do medidor: 1 → BelowMinimumSeats (polar/subscription/service.py:334) [class] [verificado, no grafo].
- **O mypy:** BelowMinimumSeats (polar/subscription/service.py:334) (`polar.subscription.service.BelowMinimumSeats`). 
- **O inteiro:** cheia `scope` → BelowMinimumSeats (polar/subscription/service.py:334) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `class BelowMinimumSeats(PolarRequestValidationError):` no nível do módulo (`polar/subscription/service.py:334`), o único vínculo do nome no arquivo [verificado].
- **A pergunta que decide:** o nome é a classe do próprio módulo? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"BelowMinimumSeats (polar/subscription/service.py:334)","relacao":"instancia"}`, certeza `alta`. Classe do próprio módulo (polar/subscription/service.py:334), construída no raise. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 18. PL-018 · E1 · `polar/models/organization_sso_connection.py:59` · fonte obrigatório (E1)

```text
    51          return relationship("Organization", lazy="raise")
    52  
    53      name: Mapped[str | None] = mapped_column(String, nullable=True)
    54      type: Mapped[OrganizationSSOConnectionType] = mapped_column(
    55          StringEnum(OrganizationSSOConnectionType), nullable=False
    56      )
    57      configuration: Mapped[OIDCConfiguration] = mapped_column(JSONB, nullable=False)
    58      client_secret_encrypted: Mapped[EncryptedString | None] = mapped_column(
>   59          EncryptedStringType(ORGANIZATION_SSO_CONNECTION_CLIENT_SECRET_CONTEXT),
    60          nullable=True,
    61      )
```

- **A ocorrência** `polar/models/organization_sso_connection.py@1817-1836` (linhas 59, `call_observed`): `EncryptedStringType`. Nome simples `EncryptedStringType(…)`, a construção de uma classe dentro do `mapped_column(…)` do corpo da classe do modelo (roda ao carregar o módulo). [verificado]
- **O dono** no grafo do recorte: `OrganizationSSOConnection.client_secret_encrypted` (field) [verificado].
- **Em volta** (leitura do texto): `class OrganizationSSOConnection(RecordModel):` (:39).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → EncryptedStringType (polar/kit/encryption.py:227) [class] [verificado, no grafo].
- **O mypy:** EncryptedStringType (polar/kit/encryption.py:227) (`polar.kit.encryption.EncryptedStringType`). 
- **O inteiro:** cheia `import` → EncryptedStringType (polar/kit/encryption.py:227) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.kit.encryption import EncryptedString, EncryptedStringType` (`polar/models/organization_sso_connection.py:10`); `class EncryptedStringType(TypeDecorator):` (`polar/kit/encryption.py:227`) [verificado].
- **A pergunta que decide:** o nome vem do import e é uma classe? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"EncryptedStringType (polar/kit/encryption.py:227)","relacao":"instancia"}`, certeza `alta`. Import de polar.kit.encryption (polar/models/organization_sso_connection.py:10); a classe em polar/kit/encryption.py:227, construída. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 19. PL-019 · E1 · `tests/billing_interval/test_service_usage_windows.py:543` · fonte obrigatório (E1)

```text
   535              ),
   536              {old_interval_id: old_price_id, new_interval_id: new_price_id},
   537              period_start=PERIOD_START,
   538              cutoff=CUTOFF,
   539          )
   540  
   541          assert charge.units == Decimal(3)
   542          assert charge.lines == (
>  543              MeterChargeLine(old_price_id, Decimal(2), Decimal("0.25")),
   544              MeterChargeLine(new_price_id, Decimal(3), Decimal("0.75")),
   545          )
```

- **A ocorrência** `tests/billing_interval/test_service_usage_windows.py@19801-19816` (linhas 543, `call_observed`): `MeterChargeLine`. Nome simples `MeterChargeLine(old_price_id, …)`, a primeira das duas da tupla (a da linha 543). [verificado]
- **O dono** no grafo do recorte: `TestGetMeterCharge.test_unique_is_deduplicated_across_prices_with_its_share_of_the_period` (method) [verificado].
- **Em volta** (leitura do texto): `def test_unique_is_deduplicated_across_prices_with_its_share_of_the_period( self, ) -> None:` (:495) ⊂ `class TestGetMeterCharge:` (:238).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → MeterChargeLine (polar/billing_interval/types.py:20) [class] [verificado, no grafo].
- **O mypy:** MeterChargeLine (polar/billing_interval/types.py:20) (`polar.billing_interval.types.MeterChargeLine`). 
- **O inteiro:** cheia `import` → MeterChargeLine (polar/billing_interval/types.py:20) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.billing_interval.types import MeterCharge, MeterChargeLine` (`tests/billing_interval/test_service_usage_windows.py:19`); `@dataclass(frozen=True)` (`polar/billing_interval/types.py:20`) sobre `class MeterChargeLine:` (`:21`) [verificado].
- **A pergunta que decide:** o nome vem do import e é uma classe? Sim (uma dataclass).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"MeterChargeLine (polar/billing_interval/types.py:20)","relacao":"instancia"}`, certeza `alta`. Import de polar.billing_interval.types (tests/billing_interval/test_service_usage_windows.py:19); a dataclass em polar/billing_interval/types.py:20-21, construída. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 20. PL-020 · E1 · `polar/billing_interval/service.py:688` · fonte obrigatório (E1)

```text
   680          status = BillingIntervalGenerationStatus.not_charged
   681      elif totals.has_open:
   682          status = BillingIntervalGenerationStatus.open
   683      elif totals.has_unbilled:
   684          status = BillingIntervalGenerationStatus.unbilled
   685      else:
   686          status = BillingIntervalGenerationStatus.billed
   687      return IntervalGeneration(
>  688          generation, order_id, units, get_amount(interval, units), status
   689      )
   690  
```

- **A ocorrência** `polar/billing_interval/service.py@26531-26541` (linhas 688, `call_observed`): `get_amount`. Nome simples `get_amount(interval, units)`. [verificado]
- **O dono** no grafo do recorte: `get_interval_generation` (function) [verificado].
- **Em volta** (leitura do texto): `def get_interval_generation( interval: BillingInterval, generation: int, order_id: UUID \| None, totals: BucketTotals, fu` (:671).
- **O Librarian (recorte):** cheia `scope`, `basis` `scope`, `candidates` do medidor: 1 → get_amount (polar/billing_interval/service.py:663) [function] [verificado, no grafo].
- **O mypy:** get_amount (polar/billing_interval/service.py:663) (`polar.billing_interval.service.get_amount`). 
- **O inteiro:** cheia `scope` → get_amount (polar/billing_interval/service.py:663) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `def get_amount(interval: BillingInterval, units: Decimal) -> int:` no nível do módulo (`polar/billing_interval/service.py:663`); a chamada está em `get_interval_generation` (`:671`), que não tem parâmetro nem variável com esse nome [verificado].
- **A pergunta que decide:** o nome é a função do próprio módulo? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"get_amount (polar/billing_interval/service.py:663)"}`, certeza `alta`. Função do próprio módulo (polar/billing_interval/service.py:663). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 21. PL-021 · E1 · `tests/billing_entry/test_comparison.py:42` · fonte obrigatório (E1)

```text
    34  
    35  def test_explain() -> None:
    36      reducer = Quantities(usage=Decimal(100), credits=Decimal(30), net=Decimal(70))
    37  
    38      assert explain(reducer, {}) == reducer
    39      assert explain(
    40          reducer,
    41          {
>   42              "usage": Adjustment(usage=Decimal(-10)),
    43              "credits": Adjustment(credits=Decimal(20)),
    44              "net": Adjustment(net=Decimal(5)),
```

- **A ocorrência** `tests/billing_entry/test_comparison.py@1221-1231` (linhas 42, `call_observed`): `Adjustment`. Nome simples `Adjustment(usage=Decimal(-10))`, a construção de uma classe. [verificado]
- **O dono** no grafo do recorte: `test_explain` (function) [verificado].
- **Em volta** (leitura do texto): `def test_explain() -> None:` (:35).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → Adjustment (polar/billing_entry/comparison.py:50) [class] [verificado, no grafo].
- **O mypy:** Adjustment (polar/billing_entry/comparison.py:50) (`polar.billing_entry.comparison.Adjustment`). 
- **O inteiro:** cheia `import` → Adjustment (polar/billing_entry/comparison.py:50) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.billing_entry.comparison import Adjustment, Quantities, compare, explain` (`tests/billing_entry/test_comparison.py:8`); `@dataclasses.dataclass(frozen=True)` (`polar/billing_entry/comparison.py:50`) sobre `class Adjustment:` (`:51`) [verificado].
- **A pergunta que decide:** o nome vem do import e é uma classe? Sim (uma dataclass).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"Adjustment (polar/billing_entry/comparison.py:50)","relacao":"instancia"}`, certeza `alta`. Import de polar.billing_entry.comparison (tests/billing_entry/test_comparison.py:8); a dataclass em polar/billing_entry/comparison.py:50-51, construída. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 22. PL-022 · E1 · `tests/billing_entry/test_service.py:133` · fonte obrigatório (E1)

```text
   125      product.all_prices.append(price)
   126      return product
   127  
   128  
   129  @pytest.fixture
   130  async def product_metered_tiers(
   131      save_fixture: SaveFixture, meter: Meter, organization: Organization
   132  ) -> Product:
>  133      return await create_graduated_metered_product(
   134          save_fixture, organization=organization, meter=meter
   135      )
```

- **A ocorrência** `tests/billing_entry/test_service.py@4167-4199` (linhas 133, `call_observed`): `create_graduated_metered_product`. Nome simples `create_graduated_metered_product(…)` (com `await`), na fixture `product_metered_tiers`. [verificado]
- **O dono** no grafo do recorte: `product_metered_tiers` (function) [verificado].
- **Em volta** (leitura do texto): `async def product_metered_tiers( save_fixture: SaveFixture, meter: Meter, organization: Organization ) -> Product:` (:130).
- **O Librarian (recorte):** cheia `scope`, `basis` `scope`, `candidates` do medidor: 1 → create_graduated_metered_product (tests/billing_entry/test_service.py:95) [function] [verificado, no grafo].
- **O mypy:** create_graduated_metered_product (tests/billing_entry/test_service.py:95) (`tests.billing_entry.test_service.create_graduated_metered_product`). 
- **O inteiro:** cheia `scope` → create_graduated_metered_product (tests/billing_entry/test_service.py:95) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `async def create_graduated_metered_product(` no nível do módulo (`tests/billing_entry/test_service.py:95`), o único vínculo do nome no arquivo [verificado].
- **A pergunta que decide:** o nome é a função do próprio módulo? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"create_graduated_metered_product (tests/billing_entry/test_service.py:95)"}`, certeza `alta`. Função do próprio módulo de teste (tests/billing_entry/test_service.py:95). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 23. PL-023 · E1 · `polar/receipt/service.py:75` · fonte obrigatório (E1; mypy sem alvo)

```text
    67          """Render the receipt PDF and upload it to S3, returning the new key."""
    68          payment_repository = PaymentRepository.from_session(session)
    69          payment = await payment_repository.get_succeeded_by_order(order.id)
    70          payments = [payment] if payment is not None else []
    71  
    72          refund_repository = RefundRepository.from_session(session)
    73          refunds = list(await refund_repository.get_succeeded_by_order(order.id))
    74  
>   75          receipt = Receipt.from_order(order, payments, refunds)
    76          with logfire.span("Render receipt PDF"):
    77              pdf_bytes = await render_receipt_pdf(receipt)
```

- **A ocorrência** `polar/receipt/service.py@3048-3092` (linhas 75, `method_call_observed`): `Receipt.from_order(order, payments, refunds)`. `Receipt.from_order(order, payments, refunds)`: o método `from_order`, chamado pela classe. [verificado]
- **O dono** no grafo do recorte: `ReceiptService._create_order_receipt` (method) [verificado].
- **Em volta** (leitura do texto): `async def _create_order_receipt(self, session: AsyncSession, order: Order) -> str:` (:66) ⊂ `class ReceiptService:` (:33).
- **O receptor:** a classe `Receipt`, por `from .generator import Receipt` (`polar/receipt/service.py:20`) [verificado].
- **A classe e as bases:** `class Receipt(Invoice):` (`polar/receipt/generator.py:51`); `Receipt.from_order` é `@classmethod` (`:98`, o `def` em `:99`, `# type: ignore[override]`) e sobrescreve `Invoice.from_order` (`polar/invoice/generator.py:247`). Nenhuma subclasse de `Receipt` no `server/` [verificado].
- **O Librarian (recorte):** cheia `type`, `basis` `type`, `candidates` do medidor: 2 → Receipt.from_order (polar/receipt/generator.py:98) [method] [verificado, no grafo].
- **O mypy:** sem alvo (variavel). Sem alvo: "variável" (o `@classmethod`); decide o fonte.
- **O inteiro:** cheia `type` → Receipt.from_order (polar/receipt/generator.py:98) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** chamado pela própria classe `Receipt`, qual corpo roda? O de `Receipt`, que sobrescreve o da base.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"Receipt.from_order (polar/receipt/generator.py:98)"}`, certeza `alta`. Receipt (polar/receipt/generator.py:51) define o próprio from_order (:98-99), que sobrescreve Invoice.from_order (polar/invoice/generator.py:247); sem subclasses no server/. O mypy não dá alvo (classmethod). → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 24. PL-024 · E1 · `tests/order/test_schemas.py:90` · fonte obrigatório (E1; das 47)

```text
    82      def test_long_blank_normalized_to_none(self) -> None:
    83          # Whitespace-only input is trimmed to None *before* `max_length` is
    84          # enforced, so an over-length blank string is accepted, not rejected.
    85          assert self._create(" " * 501).description is None
    86  
    87      def test_genuine_over_length_rejected(self) -> None:
    88          # A real (non-blank) description over the limit is still rejected.
    89          with pytest.raises(ValidationError):
>   90              self._create("a" * 501)
    91  
```

- **A ocorrência** `tests/order/test_schemas.py@3640-3663` (linhas 90, `method_call_observed`): `self._create("a" * 501)`. `self._create("a" * 501)`. [verificado]
- **O dono** no grafo do recorte: `TestOrderCreateDescription.test_genuine_over_length_rejected` (method) [verificado].
- **Em volta** (leitura do texto): `def test_genuine_over_length_rejected(self) -> None:` (:87) ⊂ `class TestOrderCreateDescription:` (:66).
- **O receptor:** `self`, em `TestOrderCreateDescription.test_genuine_over_length_rejected` (`tests/order/test_schemas.py:87`) [verificado].
- **A classe e as bases:** `class TestOrderCreateDescription:` sem bases (`tests/order/test_schemas.py:66`); `_create` em `:69`; nenhuma subclasse (o outro `def _create` do `server/`, `polar/merchant_migration/benefits.py:235`, é de outra classe) [verificado].
- **O Librarian (recorte):** cheia `type`, `basis` `type`, `candidates` do medidor: 1 → TestOrderCreateDescription._create (tests/order/test_schemas.py:69) [method] [verificado, no grafo].
- **O mypy:** TestOrderCreateDescription._create (tests/order/test_schemas.py:69) (`tests.order.test_schemas.TestOrderCreateDescription._create`). 
- **O inteiro:** cheia `receiver` → TestOrderCreateDescription._create (tests/order/test_schemas.py:69) — **difere** do recorte em resolution, basis (grupo G4) [verificado, o local pelo id do alvo].
- **A pergunta que decide:** alguma subclasse sobrescreve? Não. O inteiro chega ao mesmo alvo pelo `receiver` em vez do `type` (grupo G4, só a base).
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"TestOrderCreateDescription._create (tests/order/test_schemas.py:69)"}`, certeza `alta`. `self` em TestOrderCreateDescription (tests/order/test_schemas.py:66), sem subclasses; _create em :69. O mypy concorda; o inteiro dá o mesmo alvo, só com outra base. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 25. PL-025 · E1 · `polar/subscription/service.py:4102` · fonte obrigatório (E1)

```text
  4094          items: Sequence[OrderItem] = []
  4095          prorations: Sequence[SubscriptionChargePreviewProration] = []
  4096          proration_amount = 0
  4097          if applies_now and subscription.trialing:
  4098              # Ending the trial bills a full period of the new product; keeping it
  4099              # bills nothing today. Either way, a trial has no proration to surface.
  4100              if (
  4101                  product is not None
> 4102                  and self._resolve_trial_end(subscription, product) is None
  4103              ):
  4104                  subscription_update.apply_update()
```

- **A ocorrência** `polar/subscription/service.py@166930-166976` (linhas 4102, `method_call_observed`): `self._resolve_trial_end(subscription, product)`. `self._resolve_trial_end(subscription, product)`. [verificado]
- **O dono** no grafo do recorte: `SubscriptionService._compute_change_preview` (method) [verificado].
- **Em volta** (leitura do texto): `async def _compute_change_preview( self, session: AsyncSession, subscription: Subscription, *, product_id: uuid.UUID \| N` (:3983) ⊂ `class SubscriptionService:` (:636).
- **O receptor:** `self`, em `SubscriptionService._compute_change_preview` (`polar/subscription/service.py:3983`) [verificado].
- **A classe e as bases:** `class SubscriptionService:` sem bases (`:636`), sem subclasses no `server/`; `_resolve_trial_end` em `:4244`, o único `def _resolve_trial_end` do `server/` [verificado].
- **O Librarian (recorte):** cheia `type`, `basis` `type`, `candidates` do medidor: 1 → SubscriptionService._resolve_trial_end (polar/subscription/service.py:4244) [method] [verificado, no grafo].
- **O mypy:** SubscriptionService._resolve_trial_end (polar/subscription/service.py:4244) (`polar.subscription.service.SubscriptionService._resolve_trial_end`). 
- **O inteiro:** cheia `type` → SubscriptionService._resolve_trial_end (polar/subscription/service.py:4244) — igual ao recorte [verificado, o local pelo id do alvo].
- **A pergunta que decide:** alguma subclasse sobrescreve? Não há subclasse.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionService._resolve_trial_end (polar/subscription/service.py:4244)"}`, certeza `alta`. `self` em SubscriptionService (polar/subscription/service.py:636), sem subclasses; o método só existe em :4244. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 26. PL-026 · E1 · `tests/billing_interval/test_service.py:544` · fonte obrigatório (E1)

```text
   536  
   537          windows = resolve_ownership(
   538              [
   539                  owned_interval(undated, day(1), None),
   540                  owned_interval(larger, day(1), None),
   541                  owner,
   542              ],
   543              {smallest: day(1), larger: day(1), undated: None},
>  544              cutoff=day(2),
   545          )
   546  
```

- **A ocorrência** `tests/billing_interval/test_service.py@18830-18833` (linhas 544, `call_observed`): `day`. Nome simples `day(2)` (o `cutoff=day(2)`, a única chamada da linha 544). [verificado]
- **O dono** no grafo do recorte: `TestResolveOwnership.test_equal_starts_go_to_the_smallest_id_and_missing_starts_lose` (method) [verificado].
- **Em volta** (leitura do texto): `def test_equal_starts_go_to_the_smallest_id_and_missing_starts_lose( self, ) -> None:` (:531) ⊂ `class TestResolveOwnership:` (:508).
- **O Librarian (recorte):** cheia `scope`, `basis` `scope`, `candidates` do medidor: 1 → day (tests/billing_interval/test_service.py:482) [function] [verificado, no grafo].
- **O mypy:** day (tests/billing_interval/test_service.py:482) (`tests.billing_interval.test_service.day`). 
- **O inteiro:** cheia `scope` → day (tests/billing_interval/test_service.py:482) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `def day(number: int) -> datetime:` no nível do módulo (`tests/billing_interval/test_service.py:482`), o único vínculo do nome no arquivo [verificado].
- **A pergunta que decide:** o nome é a função do próprio módulo? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"day (tests/billing_interval/test_service.py:482)"}`, certeza `alta`. Função do próprio módulo de teste (tests/billing_interval/test_service.py:482). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 27. PL-027 · E1 · `polar/credit_note/generator.py:79` · fonte obrigatório (E1)

```text
    71                  "Corrected VAT treatment: reverse charge. "
    72                  "VAT to be accounted for by the recipient.\n"
    73                  f"Customer VAT ID: {escape_markdown(credit_note.tax_id[0])}"
    74              )
    75          elif credit_note.reason == CreditNoteReason.tax_refund:
    76              notes = (
    77                  f"Tax of {format_currency(credit_note.tax_amount, credit_note.currency)} "
    78                  "originally charged on invoice "
>   79                  f"{escape_markdown(credit_note.order.invoice_number)} is credited "
    80                  "as a correction to the tax charged on that invoice."
    81              )
```

- **A ocorrência** `polar/credit_note/generator.py@2865-2880` (linhas 79, `call_observed`): `escape_markdown`. Nome simples `escape_markdown(…)`. [verificado]
- **O dono** no grafo do recorte: `CreditNote.from_credit_note` (method) [verificado].
- **Em volta** (leitura do texto): `def from_credit_note(cls, credit_note: "CreditNoteModel") -> Self:` (:49) ⊂ `class CreditNote(Invoice):` (:24).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → escape_markdown (polar/invoice/generator.py:59) [function] [verificado, no grafo].
- **O mypy:** escape_markdown (polar/invoice/generator.py:59) (`polar.invoice.generator.escape_markdown`). 
- **O inteiro:** cheia `import` → escape_markdown (polar/invoice/generator.py:59) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.invoice.generator import escape_markdown` (`polar/credit_note/generator.py:6`); `def escape_markdown(text: str) -> str:` no nível do módulo (`polar/invoice/generator.py:59`) [verificado].
- **A pergunta que decide:** o nome vem do import? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"escape_markdown (polar/invoice/generator.py:59)"}`, certeza `alta`. Import de polar.invoice.generator (polar/credit_note/generator.py:6); função em polar/invoice/generator.py:59. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 28. PL-028 · E1 · `polar/models/payment.py:131` · fonte obrigatório (E1)

```text
   123      processor_id: Mapped[str] = mapped_column(
   124          String, index=True, nullable=False, unique=True
   125      )
   126  
   127      decline_reason: Mapped[str | None] = mapped_column(String, nullable=True)
   128      decline_message: Mapped[str | None] = mapped_column(String, nullable=True)
   129  
   130      trigger: Mapped[PaymentTrigger | None] = mapped_column(
>  131          StringEnum(PaymentTrigger), nullable=True
   132      )
   133  
```

- **A ocorrência** `polar/models/payment.py@4592-4602` (linhas 131, `call_observed`): `StringEnum`. Nome simples `StringEnum(PaymentTrigger)`, a construção de uma classe dentro do `mapped_column(…)` do corpo da classe do modelo. [verificado]
- **O dono** no grafo do recorte: `Payment.trigger` (field) [verificado].
- **Em volta** (leitura do texto): `class Payment(RecordModel):` (:101).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → StringEnum (polar/kit/extensions/sqlalchemy/types.py:34) [class] [verificado, no grafo].
- **O mypy:** StringEnum (polar/kit/extensions/sqlalchemy/types.py:34) (`polar.kit.extensions.sqlalchemy.types.StringEnum`). 
- **O inteiro:** cheia `import` → StringEnum (polar/kit/extensions/sqlalchemy/types.py:34) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.kit.extensions.sqlalchemy.types import StringEnum` (`polar/models/payment.py:12`); `class StringEnum(EnumType):` (`polar/kit/extensions/sqlalchemy/types.py:34`) [verificado].
- **A pergunta que decide:** o nome vem do import e é uma classe? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"StringEnum (polar/kit/extensions/sqlalchemy/types.py:34)","relacao":"instancia"}`, certeza `alta`. Import de polar.kit.extensions.sqlalchemy.types (polar/models/payment.py:12); a classe em types.py:34, construída. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 29. PL-029 · E1 · `tests/subscription/test_service.py:6535` · fonte obrigatório (E1)

```text
  6527  
  6528          async with SubscriptionUpdateContext(
  6529              session, subscription, subscription_service
  6530          ) as ctx:
  6531              updated = await subscription_service.update(
  6532                  session,
  6533                  ctx,
  6534                  subscription,
> 6535                  update=SubscriptionUpdateBase(
  6536                      product_id=new_product.id, trial_end="now"
  6537                  ),
```

- **A ocorrência** `tests/subscription/test_service.py@243198-243220` (linhas 6535, `call_observed`): `SubscriptionUpdateBase`. Nome simples `SubscriptionUpdateBase(…)`, a construção de uma classe no argumento `update=`. [verificado]
- **O dono** no grafo do recorte: `TestUpdate.test_combined_update_product_trial_end` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_combined_update_product_trial_end( self, session: AsyncSession, save_fixture: SaveFixture, mocker: Mocker` (:6499) ⊂ `class TestUpdate:` (:6019).
- **O Librarian (recorte):** cheia `import`, `basis` `import`, `candidates` do medidor: 1 → SubscriptionUpdateBase (polar/subscription/schemas.py:462) [class] [verificado, no grafo].
- **O mypy:** SubscriptionUpdateBase (polar/subscription/schemas.py:462) (`polar.subscription.schemas.SubscriptionUpdateBase`). 
- **O inteiro:** cheia `import` → SubscriptionUpdateBase (polar/subscription/schemas.py:462) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from polar.subscription.schemas import (… SubscriptionUpdateBase …)` (`tests/subscription/test_service.py:103`); `class SubscriptionUpdateBase(MetadataInputMixin, Schema):` (`polar/subscription/schemas.py:462`) [verificado].
- **A pergunta que decide:** o nome vem do import e é uma classe? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"SubscriptionUpdateBase (polar/subscription/schemas.py:462)","relacao":"instancia"}`, certeza `alta`. Import de polar.subscription.schemas (tests/subscription/test_service.py:103); a classe em polar/subscription/schemas.py:462, construída. O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 30. PL-030 · E1 · `tests/billing_entry/test_service.py:2685` · fonte obrigatório (E1)

```text
  2677              organization=organization,
  2678          )
  2679          old_price, new_price = [
  2680              await create_product_price_metered_unit(
  2681                  save_fixture, product=product_metered_unit, meter=seats_meter
  2682              )
  2683              for _ in range(2)
  2684          ]
> 2685          first_bucket = await enable_reducer_billing(
  2686              save_fixture,
  2687              session,
```

- **A ocorrência** `tests/billing_entry/test_service.py@96849-96871` (linhas 2685, `call_observed`): `enable_reducer_billing`. Nome simples `enable_reducer_billing(…)` (com `await`). [verificado]
- **O dono** no grafo do recorte: `TestCreateOrderItemsFromReducers.test_charges_a_peak_on_each_run_of_a_price_the_subscription_returns_to` (method) [verificado].
- **Em volta** (leitura do texto): `async def test_charges_a_peak_on_each_run_of_a_price_the_subscription_returns_to( self, save_fixture: SaveFixture, sessi` (:2661) ⊂ `class TestCreateOrderItemsFromReducers:` (:1781).
- **O Librarian (recorte):** cheia `scope`, `basis` `scope`, `candidates` do medidor: 1 → enable_reducer_billing (tests/billing_entry/test_service.py:1681) [function] [verificado, no grafo].
- **O mypy:** enable_reducer_billing (tests/billing_entry/test_service.py:1681) (`tests.billing_entry.test_service.enable_reducer_billing`). 
- **O inteiro:** cheia `scope` → enable_reducer_billing (tests/billing_entry/test_service.py:1681) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `async def enable_reducer_billing(` no nível do módulo (`tests/billing_entry/test_service.py:1681`), o único vínculo do nome no arquivo [verificado].
- **A pergunta que decide:** o nome é a função do próprio módulo? Sim.
- **PROPOSTA** (do agente; aguarda o usuário): `{"alvo":"enable_reducer_billing (tests/billing_entry/test_service.py:1681)"}`, certeza `alta`. Função do próprio módulo de teste (tests/billing_entry/test_service.py:1681). O mypy concorda. → categoria pelo portão: **correta** no recorte, **correta** no inteiro.

### 31. PL-121 · E6 · `polar/subscription/endpoints.py:267`

```text
   259      summary="List Subscription Billing Intervals",
   260      response_model=Sequence[SubscriptionBillingIntervalUsage],
   261      responses={404: SubscriptionNotFound},
   262      tags=[APITag.private],
   263  )
   264  async def list_billing_intervals(
   265      id: SubscriptionID,
   266      auth_subject: auth.SubscriptionsRead,
>  267      session: AsyncReadSession = Depends(get_db_read_session),
   268  ) -> Sequence[IntervalUsage]:
   269      """List the subscription's billing intervals with their usage, newest first."""
```

- **A ocorrência** `polar/subscription/endpoints.py@9068-9075` (linhas 267, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `list_billing_intervals` (function) [verificado].
- **Em volta** (leitura do texto): `async def list_billing_intervals( id: SubscriptionID, auth_subject: auth.SubscriptionsRead, session: AsyncReadSession = ` (:264).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/subscription/endpoints.py:6`), o único vínculo do nome no arquivo; nenhum `def Depends`, `class Depends` ou `Depends =` no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/subscription/endpoints.py:6); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 32. PL-122 · E6 · `polar/order/endpoints.py:361`

```text
   353      response_model=OrderInvoice,
   354      tags=[APITag.mcp, APITag.cli],
   355      responses={404: OrderNotFound},
   356      openapi_extra={"x-mint": {"content": GET_INVOICE_MINTLIFY_CONTENT}},
   357  )
   358  async def invoice(
   359      id: OrderID,
   360      auth_subject: auth.OrdersRead,
>  361      session: AsyncReadSession = Depends(get_db_read_session),
   362  ) -> OrderInvoice:
   363      """Get an order's invoice data."""
```

- **A ocorrência** `polar/order/endpoints.py@12129-12136` (linhas 361, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `invoice` (function) [verificado].
- **Em volta** (leitura do texto): `async def invoice( id: OrderID, auth_subject: auth.OrdersRead, session: AsyncReadSession = Depends(get_db_read_session),` (:358).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/order/endpoints.py:5`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/order/endpoints.py:5); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 33. PL-123 · E6 · `polar/subscription/endpoints.py:237`

```text
   229      summary="Preview Usage Charge For Subscription",
   230      response_model=SubscriptionMeterChargePreview,
   231      responses={404: SubscriptionNotFound},
   232      tags=[APITag.private],
   233  )
   234  async def get_meter_charge_preview(
   235      id: SubscriptionID,
   236      auth_subject: auth.SubscriptionsRead,
>  237      session: AsyncSession = Depends(get_db_session),
   238  ) -> SubscriptionMeterChargePreview:
   239      """
```

- **A ocorrência** `polar/subscription/endpoints.py@8046-8053` (linhas 237, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `get_meter_charge_preview` (function) [verificado].
- **Em volta** (leitura do texto): `async def get_meter_charge_preview( id: SubscriptionID, auth_subject: auth.SubscriptionsRead, session: AsyncSession = De` (:234).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/subscription/endpoints.py:6`), o único vínculo do nome no arquivo; nenhum `def Depends`, `class Depends` ou `Depends =` no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/subscription/endpoints.py:6); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 34. PL-124 · E6 · `polar/order/endpoints.py:189`

```text
   181      "/",
   182      status_code=201,
   183      summary="Create Order",
   184      response_model=OrderSchema,
   185  )
   186  async def create(
   187      order_create: OrderCreate,
   188      auth_subject: auth.OrdersWrite,
>  189      session: AsyncSession = Depends(get_db_session),
   190  ) -> Order:
   191      """
```

- **A ocorrência** `polar/order/endpoints.py@6237-6244` (linhas 189, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `create` (function) [verificado].
- **Em volta** (leitura do texto): `async def create( order_create: OrderCreate, auth_subject: auth.OrdersWrite, session: AsyncSession = Depends(get_db_sess` (:186).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/order/endpoints.py:5`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/order/endpoints.py:5); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 35. PL-125 · E6 · `polar/order/endpoints.py:335`

```text
   327              "model": MissingInvoiceBillingDetails.schema(),
   328          },
   329      },
   330      openapi_extra={"x-mint": {"content": GENERATE_INVOICE_MINTLIFY_CONTENT}},
   331  )
   332  async def generate_invoice(
   333      id: OrderID,
   334      auth_subject: auth.OrdersRead,
>  335      session: AsyncSession = Depends(get_db_session),
   336  ) -> None:
   337      """Trigger generation of an order's invoice."""
```

- **A ocorrência** `polar/order/endpoints.py@11358-11365` (linhas 335, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `generate_invoice` (function) [verificado].
- **Em volta** (leitura do texto): `async def generate_invoice( id: OrderID, auth_subject: auth.OrdersRead, session: AsyncSession = Depends(get_db_session),` (:332).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/order/endpoints.py:5`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/order/endpoints.py:5); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 36. PL-126 · E6 · `polar/order/auth.py:23`

```text
    15  
    16  from .repository import OrderRepository
    17  from .schemas import OrderID
    18  
    19  _OrdersRead = Authenticator(
    20      required_scopes={Scope.orders_read},
    21      allowed_subjects={User, Organization},
    22  )
>   23  OrdersRead = Annotated[AuthSubject[User | Organization], Depends(_OrdersRead)]
    24  
    25  _OrdersWrite = Authenticator(
```

- **A ocorrência** `polar/order/auth.py@797-804` (linhas 23, `call_observed`): `Depends`. Nome simples `Depends(…)` (no PL-126, dentro do `Annotated[…]` de uma atribuição do módulo; no PL-127, no valor padrão de um parâmetro). [verificado]
- **O dono** no grafo do recorte: `OrdersRead` (variable) [verificado].
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/order/auth.py:4`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/order/auth.py:4); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 37. PL-127 · E6 · `polar/order/auth.py:60`

```text
    52              the subject (gated before the permission check so we don't leak the
    53              existence of orders in other organizations).
    54          NotPermitted (403): The subject is a member but lacks ``permission``.
    55      """
    56  
    57      async def dependency(
    58          id: OrderID,
    59          auth_subject: OrdersWrite,
>   60          session: AsyncSession = Depends(get_db_session),
    61      ) -> AuthorizedOrder:
    62          repository = OrderRepository.from_session(session)
```

- **A ocorrência** `polar/order/auth.py@2141-2148` (linhas 60, `call_observed`): `Depends`. Nome simples `Depends(…)` (no PL-126, dentro do `Annotated[…]` de uma atribuição do módulo; no PL-127, no valor padrão de um parâmetro). [verificado]
- **O dono** no grafo do recorte: `OrderPolicyGuard.dependency` (function) [verificado].
- **Em volta** (leitura do texto): `async def dependency( id: OrderID, auth_subject: OrdersWrite, session: AsyncSession = Depends(get_db_session), ) -> Auth` (:57) ⊂ `def OrderPolicyGuard(permission: OrganizationPermission) -> Any:` (:43).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/order/auth.py:4`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/order/auth.py:4); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 38. PL-128 · E6 · `polar/kit/metadata.py:160`

```text
   152              try:
   153                  metadata[metadata_key] = [*metadata[metadata_key], value]
   154              except KeyError:
   155                  metadata[metadata_key] = [value]
   156  
   157      return metadata
   158  
   159  
>  160  MetadataQuery = Annotated[dict[str, list[str]], Depends(_get_metadata_query)]
   161  
   162  
```

- **A ocorrência** `polar/kit/metadata.py@4993-5000` (linhas 160, `call_observed`): `Depends`. Nome simples `Depends(_get_metadata_query)`, dentro do `Annotated[…]` de uma atribuição do módulo. [verificado]
- **O dono** no grafo do recorte: `MetadataQuery` (variable) [verificado].
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/kit/metadata.py:5`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/kit/metadata.py:5); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 39. PL-129 · E6 · `polar/subscription/endpoints.py:317`

```text
   309          404: SubscriptionNotFound,
   310      },
   311      tags=[APITag.private],
   312  )
   313  async def preview_change(
   314      id: SubscriptionID,
   315      change: SubscriptionChange,
   316      auth_subject: auth.SubscriptionsWrite,
>  317      session: AsyncSession = Depends(get_db_session),
   318  ) -> SubscriptionChangePreview:
   319      """
```

- **A ocorrência** `polar/subscription/endpoints.py@10799-10806` (linhas 317, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `preview_change` (function) [verificado].
- **Em volta** (leitura do texto): `async def preview_change( id: SubscriptionID, change: SubscriptionChange, auth_subject: auth.SubscriptionsWrite, session` (:313).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/subscription/endpoints.py:6`), o único vínculo do nome no arquivo; nenhum `def Depends`, `class Depends` ou `Depends =` no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/subscription/endpoints.py:6); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 40. PL-130 · E6 · `polar/subscription/sorting.py:23`

```text
    15      ends_at = "ends_at"
    16      amount = "amount"
    17      product = "product"
    18      discount = "discount"
    19  
    20  
    21  ListSorting = Annotated[
    22      list[Sorting[SubscriptionSortProperty]],
>   23      Depends(SortingGetter(SubscriptionSortProperty, ["-started_at"])),
    24  ]
    25  
```

- **A ocorrência** `polar/subscription/sorting.py@524-531` (linhas 23, `call_observed`): `Depends`. Nome simples `Depends(SortingGetter(…))`, dentro do `Annotated[…]` de uma atribuição do módulo; a ocorrência é o `Depends`, não o `SortingGetter`. [verificado]
- **O dono** no grafo do recorte: `ListSorting` (variable) [verificado].
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/subscription/sorting.py:4`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/subscription/sorting.py:4); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 41. PL-131 · E6 · `polar/subscription/endpoints.py:523`

```text
   515              "description": "Subscription is pending an update.",
   516              "model": SubscriptionLocked.schema(),
   517          },
   518      },
   519  )
   520  async def revoke(
   521      id: SubscriptionID,
   522      auth_subject: auth.SubscriptionsWrite,
>  523      session: AsyncSession = Depends(get_db_session),
   524  ) -> Subscription:
   525      """Revoke a subscription, i.e cancel immediately."""
```

- **A ocorrência** `polar/subscription/endpoints.py@17493-17500` (linhas 523, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `revoke` (function) [verificado].
- **Em volta** (leitura do texto): `async def revoke( id: SubscriptionID, auth_subject: auth.SubscriptionsWrite, session: AsyncSession = Depends(get_db_sess` (:520).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/subscription/endpoints.py:6`), o único vínculo do nome no arquivo; nenhum `def Depends`, `class Depends` ou `Depends =` no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI (pergunta 4).
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/subscription/endpoints.py:6); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 42. PL-132 · E6 · `polar/order/endpoints.py:291`

```text
   283              "description": "The order is not in `draft` status.",
   284              "model": OrderNotDraft.schema(),
   285          },
   286      },
   287  )
   288  async def finalize(
   289      authorized: auth.OrderSalesManage,
   290      finalize_payload: OrderFinalize = OrderFinalize(),
>  291      session: AsyncSession = Depends(get_db_session),
   292  ) -> Order:
   293      """
```

- **A ocorrência** `polar/order/endpoints.py@9754-9761` (linhas 291, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `finalize` (function) [verificado].
- **Em volta** (leitura do texto): `async def finalize( authorized: auth.OrderSalesManage, finalize_payload: OrderFinalize = OrderFinalize(), session: Async` (:288).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/order/endpoints.py:5`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/order/endpoints.py:5); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 43. PL-133 · E6 · `polar/order/endpoints.py:103`

```text
    95      },
    96  )
    97  async def list(
    98      filters: Annotated[OrderListParams, Query()],
    99      auth_subject: auth.OrdersRead,
   100      pagination: PaginationParamsQuery,
   101      sorting: sorting.ListSorting,
   102      metadata: MetadataQuery,
>  103      session: AsyncReadSession = Depends(get_db_read_session),
   104  ) -> ListResource[OrderSchema]:
   105      """List orders."""
```

- **A ocorrência** `polar/order/endpoints.py@3545-3552` (linhas 103, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `list` (function) [verificado].
- **Em volta** (leitura do texto): `async def list( filters: Annotated[OrderListParams, Query()], auth_subject: auth.OrdersRead, pagination: PaginationParam` (:97).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/order/endpoints.py:5`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/order/endpoints.py:5); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 44. PL-134 · E6 · `polar/subscription/auth.py:17`

```text
     9  _SubscriptionsRead = Authenticator(
    10      required_scopes={
    11          Scope.subscriptions_read,
    12          Scope.subscriptions_write,
    13      },
    14      allowed_subjects={User, Organization},
    15  )
    16  SubscriptionsRead = Annotated[
>   17      AuthSubject[User | Organization], Depends(_SubscriptionsRead)
    18  ]
    19  
```

- **A ocorrência** `polar/subscription/auth.py@471-478` (linhas 17, `call_observed`): `Depends`. Nome simples `Depends(_SubscriptionsRead)`, dentro do `Annotated[…]` de uma atribuição do módulo. [verificado]
- **O dono** no grafo do recorte: `SubscriptionsRead` (variable) [verificado].
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/subscription/auth.py:3`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/subscription/auth.py:3); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.

### 45. PL-135 · E6 · `polar/order/endpoints.py:385`

```text
   377      responses={
   378          202: {"description": "Receipt generation in progress."},
   379          404: OrderNotFound,
   380      },
   381  )
   382  async def receipt(
   383      id: OrderID,
   384      auth_subject: auth.OrdersRead,
>  385      session: AsyncReadSession = Depends(get_db_read_session),
   386  ) -> Response | OrderReceipt:
   387      """Get a presigned URL to download an order's receipt PDF."""
```

- **A ocorrência** `polar/order/endpoints.py@12775-12782` (linhas 385, `call_observed`): `Depends`. Nome simples `Depends(…)`, no valor padrão de um parâmetro (roda quando o `def` é avaliado). [verificado]
- **O dono** no grafo do recorte: `receipt` (function) [verificado].
- **Em volta** (leitura do texto): `async def receipt( id: OrderID, auth_subject: auth.OrdersRead, session: AsyncReadSession = Depends(get_db_read_session),` (:382).
- **O Librarian (recorte):** para fora (`import`), `basis` `import`, `candidates` do medidor: 0 [verificado, no grafo].
- **O mypy:** externo: fastapi.param_functions.Depends (`fastapi.param_functions.Depends`). 
- **O inteiro:** para fora (`import`) — igual ao recorte [verificado, o local pelo id do alvo].
- **No fonte:** `from fastapi import Depends` (`polar/order/endpoints.py:5`), o único vínculo do nome no arquivo; nenhum `Depends` definido no `server/` inteiro [verificado].
- **A pergunta que decide:** o nome é do projeto? Não: vem do FastAPI.
- **PROPOSTA** (do agente; aguarda o usuário): `{"externo":"fastapi: Depends"}`, certeza `alta`. `from fastapi import Depends` (polar/order/endpoints.py:5); nenhum Depends no projeto. O mypy concorda (fastapi.param_functions.Depends). → categoria pelo portão: **fora_certa** no recorte, **fora_certa** no inteiro.
