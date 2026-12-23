# Passo 5h, Parada 2: a regra do `TYPE_CHECKING` e das `@overload`

**Data:** 22/12/2026. **Estado:** validada pelo usuário em 23/12/2026.

**Escopo:** só a P2 da [spec-05h](../../plano/spec-05h-type-checking-overload.md) ("O que muda", itens 1 a 3). Partida: `3df119d`, árvore limpa. Nada foi instalado.

Legenda: **[verificado]** foi lido no código ou executado nesta sessão; **[leitura]** é interpretação minha; **[previsão]** ainda não foi medido. "Fonte" é só onde o usuário abriu o código (RD-155); o que eu abri está como "conferido pela sessão". As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-05h\p2\` (com `LEIAME.txt` e `hashes.txt`).

## 1. Resumo

- **A regra:** uma chamada não é mais ligada a uma declaração que nunca roda (a que está sob `TYPE_CHECKING` e a assinatura `@overload`) [verificado].
- **O portão:** saída 0, **APROVADO**. Só as 3 previstas mudaram de categoria, com **0 `link_falso`** nos três projetos [verificado].
- **O recorte e o inteiro:** todos os números da documentação se repetiram, chamada a chamada. As 139.062 respostas do inteiro são iguais às do protótipo [verificado].
- **As 122 linhas cheias novas:** 119 confirmadas pelo mypy; as outras 3 são as que você já conferiu no fonte [verificado].
- **O Healthchecks (16.287) e o ray tracer (2.545):** nenhuma resposta mudou [verificado].
- **Os testes:** 641 passam, 0 falham, 1 ignorado, com 28 novos e **uma asserção antiga mudada**, com a sua aprovação (seção 8.2) [verificado].
- **Duas diferenças contra o esperado, sem efeito nas respostas:** a regra não marca as 2 assinaturas do Healthchecks (seção 5.2), e 392 chamadas do inteiro mudaram só num campo auxiliar (seção 5.3) [verificado].
- **Um erro antigo achado, não corrigido:** uma linha cheia falsa que vem do passo 5e. Há 0 casos reais nos três projetos e no inteiro (seção 9) [verificado].
- **Quatro decisões suas** na seção 11.

### O que mudou em cada crate (RD-91) [verificado]

| Crate | O que mudou |
|---|---|
| `librarian-ingest` | `src/extractors/python.rs` (o fato novo), `src/resolve.rs` (a regra), `src/graph/v2.rs` (o detalhe da lacuna), `tests/type_checking_overload_5h.rs` (novo, 28 testes), `tests/singletons_5g.rs` (uma asserção) |
| os outros | nada |

Fora de `crates/`: a previsão (`tools/precisao/previsao-passo-05h-p2.json`), este relatório e o fim do [parada-1.md](parada-1.md) (o CI e o "Estado").

**As fontes:** `62e9ad29…` (250 arquivos) → **`4cd3843c…`** (251; entrou o arquivo de testes).

## 2. A regra [verificado]

| O quê | Onde |
|---|---|
| O fato novo: as `def` com o `overload` do `typing` ou do `typing_extensions` | `crates/librarian-ingest/src/resolve.rs:116` (`CallFacts.overloads`) |
| De onde vem o `overload`, pelo escopo e não pelo nome | `crates/librarian-ingest/src/extractors/python.rs:299` (`typing_overloads`) |
| A declaração que nunca roda, e por quê | `resolve.rs:516` (`LeftOut`) e `:801` (`left_out`) |
| As candidatas por nome, sem ela | `resolve.rs:796` (`running`) |
| As listas por nome que a cadeia usa, sem ela | `resolve.rs:1437` (`classes_named`) e `:2222` (`own_methods`) |
| Quando ela para a busca, em vez de deixar seguir para o ancestral | `resolve.rs:2235` (`stopped_at`) e `:2255` (`search`) |
| As declarações que o detalhe da lacuna mostra | `resolve.rs:840` (`left_out_of`) |
| Acima do limite, só com declarações que não rodam: `NO_CANDIDATE_IN_PROJECT` | `crates/librarian-ingest/src/graph/v2.rs:506` |
| O detalhe da lacuna | `graph/v2.rs:679-696` |

**O detalhe**, no `details` do aviso, como listas de `caminho:linha`:

- `type_checking_only`: a declaração que saiu;
- `runtime_bindings`: onde o nome é ligado quando o código roda. **Este nome é proposta minha** (decisão 1);
- `overload_only`: as linhas das assinaturas.

Não mudaram o grafo, o perfil v12, as edições, o catálogo, o contrato, as fixtures, a linha de base e o `from_session` (RD-285).

## 3. A previsão e o portão [verificado]

- **A previsão** foi gravada em 22/12/2026, às 20:36:14 (-03:00), antes de qualquer mudança em `crates/`. Sha256 `bfb31eb8ef31105f567569df860ab0bfbc113457a03f99fbe0694a937a4f4c32`, igual no fim. A cópia está em `p2\previsao\`.
- **O portão rodou duas vezes**, as duas **APROVADO**, saída 0. A segunda, com as fontes finais `4cd3843c…`, foi por causa de um teste de guarda acrescentado depois (seção 5.2). Os dois resultados só diferem em ids de run, hashes dos binários, data e fontes.
- **Mudaram só** a PL-057, a PL-064 e a PL-067, de `candidatos_falsos` a `sem_candidato`.
- **As 21 marcas** de artefato: "igual à marca". **0 `link_falso`.**

| No Polar | Antes | Depois |
|---|---:|---:|
| `candidatos_falsos` | 17 | 14 |
| `sem_candidato` | 29 | 32 |
| `correta` / `fora_certa` / `ambigua` / `lacuna_acima_do_limite_fora` | 64 / 43 / 13 / 14 | iguais |

**As respostas contra a linha de base:** Healthchecks 171 de 171 iguais, ray tracer 70 de 70, Polar 177 de 180 (as 3 previstas). Entre os artefatos, só a PL-174 e a PL-187, como esperado.

Outros números do relatório do portão que mudaram, com a causa:

- **`links` da invariante do Polar, de 3.154 a 2.928:** são as pontas tracejadas que saíram. Refiz a conta com o medidor nos mesmos símbolos, e deu os mesmos −226.
- **O caso `N0-py-overload` dos níveis, de 3 a 1 candidata:** as duas assinaturas saíram da contagem. O alvo é o mesmo, "no alvo".
- **As estimativas da população** acompanham as 3: `candidatos_falsos` de 438 a 356 e `sem_candidato` de 3.054 a 3.137.

## 4. A tabela de transição [verificado]

Uma linha por chamada da amostra que muda. Nenhuma marca de artefato muda.

| Chamada | Recorte | Inteiro | Motivo | Verdade | Artefato |
|---|---|---|---|---|---|
| PL-057 `tests/invoice/test_render.py:32` | `candidatos_falsos` → `sem_candidato` | igual ao recorte | a classe `CountryAlpha2` (`polar/kit/address.py:49`) só existe sob `TYPE_CHECKING` | externo | não |
| PL-064 `tests/order/test_service.py:2141` | `candidatos_falsos` → `sem_candidato` | igual ao recorte | o mesmo | externo | não |
| PL-067 `tests/order/test_service.py:1836` | `candidatos_falsos` → `sem_candidato` | igual ao recorte | o mesmo | externo | não |
| PL-174 `polar/order/tasks.py:412` | `ambigua`, de 3 candidatas a 1 | acima do limite, sem mudança | as 2 assinaturas saíram | método do projeto (`base.py:343`) | sim, fica |
| PL-187 `polar/subscription/service.py:3720` | `candidatos_falsos`, de 6 a 2 | acima do limite, sem mudança | as 4 assinaturas saíram | método do projeto (`organization/repository.py:141`) | sim, fica |

## 5. O previsto contra o medido

### 5.1 Os números [verificado]

| | Recorte, previsto | medido | Inteiro, previsto | medido |
|---|---:|---:|---:|---:|
| Assinaturas `@overload` marcadas | 16 | 16 | 590 | 590 |
| Lacunas novas | 76 | 76 | 157 | 157 |
| Linhas cheias novas | 11 | 11 | 122 | 122 |
| Tracejadas com menos candidatas | 78 | 78 | 9 | 9 |
| Por singleton a método com `@overload`, agora cheias | 10 | 10 | 56 | 56 |

A comparação foi por chamada: a resposta de cada uma é igual à do protótipo da documentação, em 18.203 de 18.203 no recorte e em 139.062 de 139.062 no inteiro. **Nenhuma cheia deixou de ser cheia e nenhuma trocou de alvo.**

As 9 tracejadas do inteiro: 7 `get_by_client_secret` (de 4 a 2) e 2 `revert` em `polar/tax/calculation/__init__.py:355` e `:357` (de 8 a 6).

### 5.2 A diferença: as 2 assinaturas do Healthchecks não são marcadas [verificado]

A documentação previa 2 marcadas (`envsecret`, `hc/settings.py:41` e `:45`). A regra marca **0**.

- **A causa:** o arquivo tem `from .local_settings import *` na linha 452, e a regra não reconhece o `overload` quando há um `import *` depois do import dele. A RD-263 trata assim o `import *` nos singletons.
- **O efeito:** nenhum. As 16 chamadas a `envsecret` já eram cheias pelo escopo e continuam iguais. É o único arquivo com `@overload` e `import *` nos três projetos e no inteiro.
- **O que tentei:** aceitar o `import *` que vem depois das assinaturas. Desfiz, porque criava uma linha cheia falsa: se o módulo do `*` religa o nome (`f = print`), `m.f()` saía cheia para a `def f` do arquivo. Hoje sai tracejada.
- **O que ficou:** o teste `guard_an_import_star_after_the_signatures_keeps_the_call_dashed`. É a decisão 3.

### 5.3 As que mudaram fora da tabela [verificado]

No inteiro, 392 chamadas têm a mesma resposta, com o mesmo alvo e a mesma certeza, mas um campo auxiliar mudou:

| Campo | Quantas | O que mudou |
|---|---:|---|
| `count` (quantas declarações têm o nome) | 254 | as assinaturas saíram da conta, por exemplo de 3 a 1 em `create_discount` |
| `runs` (o `__init__` que a construção executa) | 138 | agora aponta para o corpo |

As 138 são um acerto que a documentação não previu: antes, 99 apontavam para uma assinatura, que não roda, e 39 não apontavam para nada. Conferi no fonte os três corpos:

- `polar/backoffice/components/_datatable.py:159`: 119 chamadas. As 39 que não apontavam para nada são de `DatatableDateTimeColumn` (38) e `DatatableBooleanColumn` (1), que herdam esse `__init__` (`:247`, `:328`);
- `polar/backoffice/components/_navigation.py:46`: 17 chamadas;
- `polar/checkout/service.py:267`: 2 chamadas.

No recorte, no Healthchecks e no ray tracer, nenhuma chamada mudou fora da tabela.

## 6. As lacunas novas, pela declaração que saiu [verificado]

| Declaração que saiu | O que roda | Recorte | Inteiro |
|---|---|---:|---:|
| `CountryAlpha2` (`polar/kit/address.py:49`) | `:55` | 74 | 146 |
| `CountryAlpha2Input` (`polar/kit/address.py:52`) | `:65` | 2 | 11 |

**Cinco exemplos de cada**, com o detalhe lido no `/api/calls` do inteiro:

- `CountryAlpha2`: `tests/invoice/test_generator.py:108`, `:392`, `:476`, `:509` e `:568`. Nas cinco: `"type_checking_only": ["polar/kit/address.py:49"], "runtime_bindings": ["polar/kit/address.py:55"]`
- `CountryAlpha2Input`: `tests/order/test_service.py:702` e `:746`; `tests/customer_portal/service/test_customer.py:360`, `:406` e `:543`. Nas cinco: `"type_checking_only": ["polar/kit/address.py:52"], "runtime_bindings": ["polar/kit/address.py:65"]`

O aviso inteiro da segunda (linha 392), sem os ids longos:

```json
{"id": "NO_CANDIDATE_IN_PROJECT", "kind": "gap", "message": "No declaration of the project matches the call.",
 "details": {"path": "tests/invoice/test_generator.py", "line": 392, "text": "CountryAlpha2", "count": 0,
             "type_checking_only": ["polar/kit/address.py:49"], "runtime_bindings": ["polar/kit/address.py:55"]}}
```

Nenhuma chamada real dos projetos sai com `overload_only`; esse detalhe só está coberto pelos testes.

## 7. As linhas cheias novas, pelo alvo (inteiro) [verificado]

| Alvo | Quantas | Antes | Conferida por | Exemplo |
|---|---:|---|---|---|
| `WebhookService.send` (`polar/webhook/service.py:936`) | 41 | acima do limite | mypy | `polar/license_key/service.py:259` |
| `OrganizationRepository.get_by_id` (`polar/organization/repository.py:141`) | 29 | acima do limite | mypy | `polar/backoffice/organizations_v2/endpoints.py:2792` |
| `RepositorySoftDeletionIDMixin.get_by_id` (`polar/kit/repository/base.py:343`) | 14 | acima do limite | mypy | `polar/payout/tasks.py:57` |
| `OrderService.handle_on_session_payment` (`polar/order/service.py:2470`) | 13 | tracejada | mypy | `polar/customer_portal/service/order.py:258` |
| `CheckoutService._get_validated_discount` (`polar/checkout/service.py:2376`) | 5 | tracejada | mypy | `polar/checkout/service.py:2745` |
| `SubscriptionsAsync.update` (`packages/sdk/src/polar_sdk/v2026_04/services/subscriptions.py:937`) | 5 | acima do limite | mypy | `tests/test_sdk.py:138` |
| `LicenseKeyCreate.build` (`polar/license_key/schemas.py:403`) | 2 | tracejada | mypy | `polar/license_key/service.py:521` |
| `StripeService.revert_tax_transaction` (`polar/integrations/stripe/service.py:528`) | 2 | tracejada | mypy | `polar/tax/calculation/stripe.py:246` |
| `PolarAsyncBase.track` (`packages/sdk/src/polar_sdk/base.py:431`) | 2 | tracejada | fonte | `packages/sdk/src/polar_sdk/actor.py:60` e `:65` |
| `DatatableAttrColumn.__init__` (`polar/backoffice/components/_datatable.py:159`) | 1 | acima do limite | fonte | `polar/backoffice/components/_datatable.py:295` |
| `APIVersion.from_scope` (`polar/kit/versioning.py:77`) | 1 | tracejada | mypy | `polar/kit/versioning.py:492` |
| `CheckoutLinksAsync.create` (`…/v2026_04/services/checkout_links.py:462`) | 1 | acima do limite | mypy | `tests/test_sdk.py:173` |
| `BenefitsAsync.create` (`…/services/benefits.py:917`) | 1 | acima do limite | mypy | `scripts/seed_polar_for_polar.py:258` |
| `BenefitsAsync.update` (`…/services/benefits.py:1126`) | 1 | acima do limite | mypy | `scripts/seed_polar_for_polar.py:281` |
| `ProductsAsync.create` (`…/services/products.py:576`) | 1 | acima do limite | mypy | `scripts/seed_polar_for_polar.py:358` |
| `DiscountsAsync.create` (`…/services/discounts.py:443`) | 1 | acima do limite | mypy | `polar/integrations/polar/client.py:656` |
| `CustomerSessionsAsync.create` (`…/services/customer_sessions.py:107`) | 1 | acima do limite | mypy | `polar/integrations/polar/client.py:913` |
| `CustomersAsync.create` (`…/services/customers/__init__.py:939`) | 1 | acima do limite | mypy | `polar/integrations/polar/client.py:190` |
| **Total** | **122** | | 119 mypy, 3 fonte | |

As 122, uma a uma: `p2\cmp\cheias-novas-inteiro.txt`. No recorte, as 11 (10 `handle_on_session_payment` e a `from_scope`) concordam com o mypy.

## 8. Os testes [verificado]

### 8.1 O resultado

- **`cargo test --workspace --locked --offline`:** saída 0, **641 passam, 0 falham, 1 ignorado**: os 613 de antes e os 28 de `tests/type_checking_overload_5h.rs`.
- **Os avisos:** 0 do compilador, no `cargo test` e no build de release, e 0 `unfulfilled_lint_expectations`.
- **Com a regra desligada** (cópia em `p2\regra-desligada\`), 21 falham: os 20 da regra e o teste antigo da seção 8.2. Os 8 `guard_` passam dos dois jeitos.
- **Com o `overload` reconhecido só pelo nome** (`p2\overload-pelo-nome\`), falham 2: o do caso (f) e o do decorador do projeto chamado `overload`. Essa rodada é de antes do 28º teste.

### 8.2 A asserção antiga que mudou, com a sua aprovação

`crates/librarian-ingest/tests/singletons_5g.rs:373`, de `guard_a_method_with_overload_stays_dashed` a `a_method_with_overload_reaches_the_body`:

- **Antes:** `assert!(answer(&s, "u", "s.h(1)").starts_with("dashed"));`
- **Depois:** `assert_eq!(answer(&s, "u", "s.h(1)"), "full:type:type app.svc:C.h");`, mais a conferência do alvo exato, `("app/svc.py", 11)`.

O motivo está na RD-256 e na spec-05h, linha 112: o método com `@overload` por um singleton passa a dar linha cheia. O controle `s.g()` ficou como estava. Com a regra desligada, o teste falha.

### 8.3 Os casos (a) a (f)

| Caso | O que sai | Chamadas reais | Teste (`type_checking_overload_5h.rs`) |
|---|---|---:|---|
| (a) `Sub` só com assinaturas, `Base` com corpo | lacuna com `overload_only`, nunca a `Base` | 0 | `:290`, `:310` |
| (b) import sob `TYPE_CHECKING` e outro dentro da função | cheia para a classe, como hoje | não contei | `:151` |
| (c) `C` sob `TYPE_CHECKING` em `a.py`, outra `C` em `b.py` | **tracejada** para a de `b.py`, nunca cheia | 0 | `:159` |
| (d) `def m` sob `TYPE_CHECKING` no corpo da classe | cheia para a da `Base`; se o `else` liga `m` a outra coisa, lacuna | 0 | `:171`, `:179`, `:209` |
| (e) classe inteira sob `TYPE_CHECKING` | o `m` dela **não** é candidato; sem outro, lacuna | 0 | `:217` |
| (f) o arquivo define o próprio `overload` | a regra não ativa | não contei | `:361` |

**A contagem de (c), (d) e (e)**, nos três projetos e no inteiro:

- **(c):** a única classe sob `TYPE_CHECKING` com homônima é a `RecurringProduct` (`polar/product/guard.py:103` e `polar/order/service.py:172`). A única chamada, `polar/order/service.py:874`, vai certa para a do próprio arquivo, pelo escopo.
- **(d):** há 1 declaração, `AuthorizationServer.create_endpoint_response` (`polar/oauth2/authorization_server.py:377`). O código só a passa como valor, 6 vezes, e nunca a chama.
- **(e):** há 3, os `__getattr__` de `polar/metrics/schemas.py:35`, `:58` e `:81`, sem nenhuma chamada escrita.

## 9. O erro antigo: a linha cheia falsa do passo 5e

**O exemplo mínimo** [verificado]:

```python
class Base:
    def m(self): return 1

class K(Base):
    m = print

def u(x: K):
    return x.m()      # roda o print; hoje sai cheia para Base.m
```

**De onde vem** [verificado]: `known_ancestor`, no `3df119d` em `resolve.rs:1144`, agora em `resolve.rs:1228`, usado em `:3037`. Ele confere se `Base` é ancestral de `K`, mas não se uma classe no caminho liga o nome a outra coisa. Com o `3df119d` e com a regra nova, a resposta é a mesma: este passo não o criou nem o corrigiu.

**A contagem** [verificado]: as linhas cheias para um método em que a classe do receptor, ou uma entre ela e a do alvo, liga o mesmo nome sem ser por `def`.

| | Linhas cheias de Python | Religado no corpo da classe | `self.m = …` nos métodos |
|---|---:|---:|---:|
| Healthchecks | 2.428 | 0 | 0 |
| Ray tracer | 0 (é Rust) | 0 | 0 |
| Polar, recorte | 4.361 | 0 | 0 |
| Polar, inteiro | 49.044 | 0 | 0 |

- **As 122 cheias novas:** nenhuma está nessa lista.
- **O contador funciona:** num projeto fabricado (`p2\controle-sombra\`), ele acha a atribuição, o `if/else`, o import e o `self.m`, também por uma classe do meio, e deixa passar o caso limpo.
- **As classes aninhadas** (`class m:` no corpo), que o contador não vê, contei à parte com a árvore do CPython: 0 com o nome de um alvo.
- **O que o método não pega:** `setattr`, `K.m = …` e `obj.m = …` de fora da classe, metaclasses e decoradores de classe que trocam métodos, e bases que o Librarian não lê.

**A regra nova não abre essa porta** [verificado]: `what_leaves_never_gives_the_base_s_method_over_another_binding` (`:188`) cobre o `else`, a atribuição depois, o `self.m`, o `__getattr__` e o import, com `TYPE_CHECKING` e com `@overload`. Todos dão lacuna.

A correção é a decisão 2.

## 10. As outras conferências [verificado]

| O quê | Resultado |
|---|---|
| Os grafos | `a4311211…` (Healthchecks), `04edabdd…` (ray tracer), `a442199d…` (recorte), `fb44318c…` (inteiro): os quatro esperados |
| As raízes dos runs | os clones com o `.git` do projeto (RD-243, item 4) |
| O medidor contra o `/api/calls` | 18.203 de 18.203 iguais no recorte, com o mesmo `ARQUIVO:linha` nas 5.327 que têm alvo |
| As referências de tipo, antes e depois | idênticas nos três projetos e no inteiro (139.683 no inteiro) |
| As marcas de artefato, medidas no inteiro | 21 antes e 21 depois, as mesmas |
| Os quatro hashes da `.studio` original | `cbf718d99cc6…`, `44c30cc5b50d…`, `77d5301bfc83…` e `57a5546d…`, iguais aos do começo |
| A linha de base | `4726e3e3…`, igual |

O medidor é uma cópia de `crates/` com a regra de verdade e um anexo só de leitura, sem o protótipo. Ele foi copiado antes do 28º teste; os três arquivos de `src/` são os mesmos da árvore.

## 11. As decisões que dependem de você

Uma por vez. O próximo número de RD é o 291; nada foi escrito no `decisoes.md`.

### Decisão 1. O nome do campo que mostra "o que roda"

A lacuna agora diz duas coisas: a declaração que só o verificador de tipos vê e a linha que vale quando o programa roda. É como uma placa na porta com o nome antigo e, embaixo, "agora atende aqui". O segundo campo precisa de um nome.

- **(a)** `runtime_bindings`: "as ligações do nome em tempo de execução". É uma lista, porque pode haver mais de uma.
- **(b)** outro nome, à sua escolha.

**Recomendo (a).** É o mesmo termo que o código já usa para "ligar um nome".

**Resposta do usuário (23/12/2026, RD-293):** `runtime_bindings`. A spec vai dizer que o campo mostra só onde o nome é ligado, e que a regra não lê o valor.

### Decisão 2. O erro antigo do passo 5e (seção 9)

O Librarian olha a árvore da família e diz "K herdou o `m` da mãe", sem notar que K trocou o próprio `m`. É como mandar uma carta para a casa dos pais porque o filho mora com eles, sem ver que ele avisou da mudança. Há 0 casos reais hoje.

- **(a)** Deixar como limite escrito, com um teste que registra o erro.
- **(b)** Corrigir no próximo passo, o do `from_session`, com medição própria: se alguma classe no caminho troca o nome, a linha deixa de ser cheia.
- **(c)** Corrigir na P3 deste passo.

**Recomendo (b).** É uma linha cheia falsa, então não deve ficar para sempre; mas a correção muda a regra do 5e e merece a sua medição. Com 0 casos, não há pressa.

**Resposta do usuário (23/12/2026, RD-294):** opção (c). A correção entra já, numa parada própria, a P2b, em commit separado, antes da P3.

### Decisão 3. O `import *` depois do `overload` (seção 5.2)

O `import *` é uma caixa fechada: pode trazer qualquer nome, até um que substitui a função. Quando há uma caixa dessas no fim do arquivo, a regra prefere não afirmar.

- **(a)** Ficar como está: com `import *` depois, a `@overload` não é reconhecida e a resposta é a de hoje. A spec passa a esperar 0 marcadas no Healthchecks, e não 2.
- **(b)** Reconhecer mesmo assim. As 2 seriam marcadas, mas o caso da caixa que troca a função daria linha cheia falsa.

**Recomendo (a).** Nenhuma resposta muda nos projetos, e (b) abre um erro que hoje não existe.

**Resposta do usuário (23/12/2026, RD-295):** opção (a). O esperado no Healthchecks passa a 0 assinaturas.

### Decisão 4. Os limites dos casos (c) e (e)

- **Caso (c):** a classe certa saiu, e sobrou uma de mesmo nome em outro arquivo. O Librarian responde "pode ser esta" (tracejada), e não é. É como procurar o João da firma, saber que ele saiu e apontar para outro João, com um "talvez".
- **Caso (e):** o método de uma classe que nunca roda também não é candidato.

As opções:

- **(a)** Aceitar os dois como estão, com os testes que já existem.
- **(b)** Em (c), trocar a tracejada por lacuna quando o import aponta para a classe que saiu.

**Recomendo (a).** Há 0 chamadas nos projetos, e a tracejada não afirma nada. Se aparecer um caso real, (b) entra com medição.

**Resposta do usuário (23/12/2026, RD-296):** o caso (e) fica como está. O caso (c) vai pela opção (b), também na P2b: tracejada só quando a candidata pode rodar (RD-283), e a homônima de outro arquivo não pode.

## 12. O que fica para a P3

- **A spec se contradiz:** o item 1 diz que o `from typing import overload` vale "com ou sem `as`", mas a RD-288 e a tabela dos testes dizem que o apelido (`overload as ov`) fica como hoje. Segui a RD-288. O apelido do módulo (`import typing as t`) é reconhecido.
- **A spec, linha 215:** o número de assinaturas marcadas no Healthchecks, conforme a decisão 3.
- **A linha de base:** regravar com a sua aprovação e rodar o portão contra ela, sem previsão.
- **As 10 baterias de tela** e os documentos (`CLAUDE.md`, `00-estado.md`, `PLANO.md`, spec, `decisoes.md` e READMEs).
- **O tempo do portão:** 726 s na primeira rodada, contra 746 s na P1. A segunda levou 897 s, com as medições do inteiro rodando ao lado, e não serve para comparar.
- **As pastas temporárias:** `p2\` tem cerca de 24 GB. As maiores são `avisos\` (7,5 GB), `regra-desligada\` e `overload-pelo-nome\` (6,2 GB cada), e `studio-inteiro\` (2,0 GB). Nada foi apagado.

## 13. O que você valida

Os caminhos do Polar são de `C:\Users\beatl\librarian-gabaritos\polar\server\`.

| Abra | O que deve aparecer | O que significa |
|---|---|---|
| `polar/kit/address.py:47-55` | `class CountryAlpha2` sob `if TYPE_CHECKING:` e `CountryAlpha2 = Annotated[…]` no `else:` | a classe nunca roda; as 157 lacunas novas estão certas |
| `polar/webhook/service.py:936` | a `async def send` com corpo, depois das assinaturas `@overload` | o alvo de 41 das 122 cheias novas está certo |
| `polar/backoffice/components/_datatable.py:104-159` | três `@typing.overload` e, na `:159`, o `__init__` com corpo | o `runs` agora aponta para o que roda (seção 5.3) |
| `C:\Users\beatl\Documents\Projetos\pilotos\healthchecks\hc\settings.py:41`, `:45` e `:452` | duas assinaturas e, no fim, `from .local_settings import *` | a causa da diferença da seção 5.2 |
| `crates/librarian-ingest/tests/singletons_5g.rs:373-382` | a asserção nova, com `("app/svc.py", 11)` | a única asserção antiga que mudou, nas suas condições |
| `crates/librarian-ingest/tests/type_checking_overload_5h.rs:188` e `:290` | as respostas são lacunas, e nenhuma é `Base.m` | tirar uma declaração não cria linha cheia falsa |
| `docs/reports/passo-05h/parada-1.md`, o cabeçalho e a seção 13 | "fechada", o run 131 e os dois jobs | o registro do CI da P1 |

**O que a sessão conferiu e você não precisa refazer:** os testes, os avisos, o portão, a comparação chamada a chamada, as 119 pelo mypy, as referências de tipo e os hashes.

Depois disso, faltam as quatro decisões da seção 11.
