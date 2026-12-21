# Documentação do passo 5g, Parada 1: a medição e a proposta

**Data:** 19/12/2026, sobre `a356b2a`. **Estado:** avaliada pelo usuário em 21/12/2026; as decisões D-250 a D-259 viraram as RD-252 a RD-261 (`parada-2.md`).

Só leitura, medição e proposta. Nada mudou em `crates/`, `tools/`, nas fixtures, na linha de base, em `docs/plano/` nem na `.studio` original. Nada foi instalado ou baixado: o Python é o do `venv-polar` e o Rust compilou com `--offline --locked`. O portão não rodou. No repositório, o único arquivo novo é este. Os scripts e as saídas estão em `C:\Users\beatl\librarian-gabaritos\documentacao-5g\`, com `LEIAME.txt` e `hashes.txt`.

Marcas: **[verificado]** foi lido no arquivo ou executado por mim; **[leitura]** é conclusão minha; **[previsão]** é o que a regra daria pela minha leitura, sem a regra existir.

## Resumo

- **Os números da RD-229 crescem com o v12.** Eram uns 564 no recorte e uns 4.762 no inteiro, estimados por expressão regular no código do 5e. Agora, pela árvore do CPython e com a resposta da regra de hoje, a regra daria **854 linhas cheias novas no recorte** e **5.809 no Polar inteiro** [previsão]. O mypy concorda com o alvo previsto em 853 e em 5.810; nas outras (1 e 9), ele não dá alvo. **Não discorda em nenhuma.**
- **Na amostra mudam 19 chamadas, e nenhuma vira `link_falso`** [previsão]. São 18 de `ambigua` a `correta` no recorte: as 12 do E8 e as 6 do `order_service`. A outra é a PL-186, só no inteiro.
  - Das 18, 13 contam hoje no portão.
  - **Os 5 artefatos do E8 (PL-152, 155, 156, 159 e 171) voltam a contar:** com a regra, saem `correta` no recorte e no inteiro.
- **A regra não alcança os outros 3 artefatos (PL-174, 056, 059) nem as PL-109 e 187.** Nenhuma delas é chamada por singleton.
- **A proposta (f) do ensaio já está no código.** Acima do limite, a regra decide pela classe quando a cadeia a conhece. O que falta é saber a classe do singleton. As 14 lacunas "do projeto" do recorte são todas chamadas por singleton. A regra traz 12 de volta; as outras 2 têm o singleton fora das pastas do recorte.
- **Três achados que a spec precisa saber:**
  1. **Uma chamada a um método com `@overload` não vira linha cheia só com o singleton.** A cadeia acha várias `def`, e a resposta fica tracejada (ou lacuna acima do limite): 10 chamadas no recorte e 56 no inteiro. Isso cruza com o item 3 da RD-233.
  2. **Os testes trocam o singleton por um dublê** em 901 `patch` (147 arquivos). Num caso, o dublê é uma subclasse que sobrescreve o método (o `TinybirdClient`).
  3. **Uma variável local com o nome do singleton** o esconde em 22 chamadas do recorte (63 no inteiro), como `order.update_amounts()` em `polar/order/service.py:692`.
- **O item 3 da RD-227 ficou quase sem objeto:** o v12 lê todos os arquivos dos três projetos.
- **Dez decisões para você**, de D-250 a D-259 (seção 11).
- **Para a Parada 2:** os números de linha citados na RD-249 mudaram (seção 13).

## 1. O ponto de partida [verificado]

| O quê | Esperado | Conferido |
|---|---|---|
| `main` e a árvore | `a356b2a`, limpa | `a356b2a`; `git status` vazio |
| CI do `fec9063` | verde | run 125, `completed`/`success` (API pública) |
| CI do `a356b2a` | verde | run 126, `completed`/`success` |
| As RD | RD-1 a RD-248; nenhuma spec do 5g | o título de `decisoes.md` diz RD-1 a RD-248; a última seção é a `## RD-248` (`docs/plano/decisoes.md:2918`); nenhum `docs/plano/spec-05g*` |
| Os quatro hashes da `.studio` original | `cbf718d9…`, `44c30cc5…`, `77d5301b…`, `57a5546d…` | `healthchecks` `cbf718d99cc6…` (933 arquivos), `raytracer` `44c30cc5b50d…` (43), `polar-d2` `77d5301bfc83…` (266), pelo `hashProject` de `tools/precisao/lib.js:23`; `facts.jsonl` `57a5546d7f89…`, pelo `sha256sum` |
| As pastas guardadas para o 5g | `…\p3\studio-inteiro\` e `…\p3\secao20\` | as duas existem; o run do inteiro é o `20261219-002234` |

Uma diferença sem efeito: o cabeçalho do `PLANO.md` diz "RD-1 a RD-242" (`docs/plano/PLANO.md:5`). A Parada 2 o atualiza, como você pediu.

## 2. O método

### 2.1 As respostas de hoje: o medidor [verificado]

- **Os runs v12.** Gerei runs novos do Healthchecks, do ray tracer e do recorte numa cópia da `.studio`, com o `gerar.js` da P3 do 5f2 (`…\documentacao-5g\scripts\gerar.js`; só a pasta muda). As raízes são os clones, com o `.git` (RD-243, item 4).
  - **Os três grafos saem com o mesmo hash dos da P3:** `a4311211…`, `04edabdd…` e `a442199d…`. Por isso as respostas guardadas na `secao20\` valem para este run.
  - O Polar inteiro é o run `20261219-002234` da `…\p3\studio-inteiro\`, só lido. Ao fim, nenhum arquivo dela era mais novo que o começo da medição.
- **O medidor** é o do 5e, refeito sobre o código de hoje. São funções só de leitura, acrescentadas a uma **cópia** de `crates/` fora do repositório (`…\documentacao-5g\medidor\`): `medir5d_answer`, `medir5d` e a cadeia.
  - Ele responde cada chamada como o `/api/calls`: `answer` (`crates/librarian-ingest/src/graph/v2.rs:500-563`), com o mesmo `Resolver`.
  - Leva 13 s no recorte e 582 s no inteiro (139.062 chamadas).
- **A conferência:** no recorte, as 18.203 respostas do medidor têm a mesma classe que as da API guardadas na `secao20\respostas-novo.jsonl`. São 18.203 iguais e 0 diferentes (`…\med\confere-medidor.json`).

### 2.2 Os singletons e as chamadas: a árvore do CPython [verificado]

O `singletons.py` lê cada `.py` do `git ls-files` da raiz com o `ast` do CPython 3.14.10. Não usa expressão regular.

- **Singleton,** pela definição do pedido: `nome = Classe(...)` no corpo do módulo, com `nome` ligado uma vez só no módulo, e `Classe` uma classe do projeto.
  - Conta como ligação qualquer uma: atribuição, import, `def`, `class`, `for`, `with`, `del`, `global` numa função.
  - A classe é achada pelo escopo do arquivo: a do próprio arquivo, ou a de um import do projeto, seguindo até 3 reexportações, como o `class_in_module` (`resolve.rs:1496-1521`).
  - As variantes (religado, condicional, em `TYPE_CHECKING`, anotado) são contadas à parte, com a marca de cada uma.
- **A chamada:** `h.m(...)` com `h` ligado ao singleton no escopo da chamada. Vale o próprio nome no arquivo dele, `from M import nome [as h]` (no módulo ou dentro de uma função) e `mod.nome.m(...)`. Uma variável local de mesmo nome esconde o singleton.
- **O método:** é buscado na classe e nos ancestrais do projeto, até a primeira base de fora. Aqui a busca é em profundidade, da esquerda para a direita, e não a linearização C3 da regra.
- **O alvo previsto** é a `def` achada, com a linha do grafo: a do primeiro decorador, quando há. Confiro pelo `fullname` do mypy.
- **O casamento com o medidor** é pelo caminho, pelo byte de início e pelo texto `h.m(`. Das 5.882 chamadas que a árvore acha no inteiro, **o medidor tem as 5.882**.
- **O mypy** é a régua do 5e (`…\passo-05e\tipos\tipos-polar-hoje.jsonl`), casada pela linha, pela coluna e pelo nome chamado. O nome conta porque, em `a.f().g()`, as duas chamadas começam no mesmo lugar (`scripts/db.py:19`).

### 2.3 A categoria do portão na amostra [verificado]

- O `previsao-amostra.js` classifica cada PL com o `classify` do `tools/precisao/portao.js`, carregado sem mudar o arquivo (o `portao-funcs.js` da P3 do 5f2). Faz isso para a resposta de hoje e para a resposta prevista.
- **A conferência:** no recorte, a categoria de hoje das 201 é igual à da linha de base `f520fce7…` nas 201. Na primeira rodada, 8 diferiam: eram as `actor` em decorador (PL-137 a 150), e o medidor não levava o `decorates`. Acrescentei o campo, e as 201 batem.
- **As 26 marcas de artefato** da fixture coincidem com a regra da RD-226 aplicada às respostas de hoje: recorte diferente do inteiro em 26 de 26.

### 2.4 O que o método não pega

- **Nomes criados em execução:** `exec`, `getattr`/`setattr` no módulo, `globals()`, `importlib`.
- **A ordem de busca exata** quando a herança é múltipla: aproximada, não é a C3.
- **Os métodos postos por decorador de classe, metaclasse ou `__getattr__`.** Nenhuma classe de singleton tem `__getattr__`.
- **Arquivos que não são `.py`** e arquivos fora do `git ls-files`.
- **A segunda ordem só pela forma `x = [await] singleton.m(...)` e `x.n()` na mesma função.** Não pega `x.a.n()`, nem `x` devolvido e usado noutra função.
- **O `patch`** só nas formas `mocker.patch`, `patch`, `patch.object` e `monkeypatch.setattr`, com o alvo em texto ou o objeto passado. Não pega o `patch.dict`, o alvo montado em execução nem o `side_effect`.
- **O mypy** não tem registro nos arquivos que não checou (`migrations/`, `services/event-mover/`).

## 3. Item 1: os singletons medidos no código do 5f2

### 3.1 Quantos são [verificado]

| Projeto | Arquivos `.py` | Singletons | Limpos (uma ligação, sem `if`/`try`, fora de `TYPE_CHECKING`) | De uma `…Service` |
|---|---:|---:|---:|---:|
| Polar inteiro | 2.444 | 161 | 160 | 110 |
| Recorte (definidos nas pastas dele) | | 10 | 10 | |
| Healthchecks | 657 | 5 | 5 | 0 |

- **O singleton que não é limpo** é o `email_sender`: anotado em `polar/email/sender.py:246` e atribuído nos dois ramos de um `if` (`:247-251`).
- **O Healthchecks** tem só `SECOND`, `MINUTE`, `HOUR`, `DAY` e `WEEK = Unit(...)` (`hc/lib/date.py:17-21`), e **nenhuma chamada de método por eles**. Nada muda lá.
- **O ray tracer fica fora.** A regra é do Python (RD-229), e no Rust um `static` ou `const` leva sempre o tipo escrito (`src/count.rs:24`, `src/lib.rs:1`), que a regra de hoje já lê. Não há `lazy_static`, `OnceLock` nem `LazyLock` no projeto; há um `thread_local!` numa macro de contagem (`src/count.rs:75`).

### 3.2 As chamadas por singleton, hoje e com a regra

| | Recorte | Polar inteiro |
|---|---:|---:|
| Chamadas por singleton | 1.003 | 5.882 |
| delas, em testes | 783 | 4.144 |
| **Hoje [verificado]** | | |
| linha cheia | 0 | 10 |
| tracejada | 857 | 4.390 |
| lacuna `NO_CANDIDATE_IN_PROJECT` | 132 (todas com `module_not_analysed`) | 1 |
| lacuna acima do limite | 14 | 1.481 |
| **Com a regra [previsão]** | | |
| **linha cheia nova (`type`)** | **854** (842 tracejadas e 12 acima do limite) | **5.809** (4.370 e 1.439) |
| linha cheia que já era | 0 | 10 (o mesmo alvo) |
| ficam: singleton ou classe fora das pastas analisadas | 139 | 0 |
| ficam: o método tem `@overload` | 10 | 56 |
| ficam: o singleton não é limpo (`email_sender`) | 0 | 3 |
| ficam: uma base de fora vem antes do método | 0 | 4 |
| **O mypy, nas cheias previstas** | | |
| concorda com o alvo | 853 | 5.810 |
| não dá alvo | 1 | 5 |
| não tem registro do arquivo | 0 | 4 |
| **discorda** | **0** | **0** |

- **As 10 que já são linha cheia** são usos no próprio arquivo. A regra de hoje lê o tipo de `x = C()` no mesmo módulo (`crates/librarian-ingest/src/extractors/python_types.rs:273`, `:456-471`). Exemplo: `polar/merchant_migration/precheck.py:1068`, `precheck_engine._check_subscription()`.
- **A lacuna acima do limite, dividida pelo mypy** (proposta, não a verdade validada): no recorte, as 14 são `_projeto`. No inteiro, das 1.481, 1.479 têm o alvo no projeto pelo mypy, 1 é do `email_sender` (alvo no projeto, outra classe) e 1 não tem alvo.
- **As 132 lacunas do recorte** são de singletons de módulos fora das pastas do recorte. Exemplos: `event_service`, 25; `settings`, 21; `wallet_service`, 19. Elas já levam o detalhe `module_not_analysed` (`graph/v2.rs:671-672`) e ficam como estão.
- **A chamada sem alvo no mypy do recorte** é `subscription_service.cycle(…)`, em `tests/subscription/test_service.py:9051`. O receptor é o singleton importado, e o alvo previsto, `SubscriptionService.cycle` (`polar/subscription/service.py:1359`), é o do fonte [verificado no fonte].
- **As 9 do inteiro sem alvo ou sem registro** estão em `…\cruza\inteiro.jsonl`. Exemplos: `polar/meter/tasks.py:66`, `migrations/env.py:72`. A spec manda conferi-las no fonte (seção 10).
- **Por que cresceu desde a RD-229** [leitura]:
  - O v12 lê o `polar/order/service.py`: só o `order_service` dá 284 chamadas no recorte.
  - A árvore acha formas que a expressão regular perdia: o import dentro de função, `mod.nome.m()` e o singleton definido fora das pastas `polar/…`.

**Por singleton, no recorte** [verificado]:

| Singleton | Chamadas | Hoje | Com a regra |
|---|---:|---|---|
| `subscription` (`polar/subscription/service.py:5482`) | 485 | 477 tracejadas, 8 acima do limite | 485 cheias |
| `order` (`polar/order/service.py:4028`) | 284 | 280 tracejadas, 4 acima do limite | 274 cheias, 10 ficam (`@overload`) |
| `billing_entry` | 47 | tracejadas | cheias |
| `billing_interval` | 24 | tracejadas | cheias |
| `invoice` | 21 | tracejadas | cheias |
| `receipt` (`polar/receipt/service.py`) | 3 | tracejadas | cheias |
| outros 21, de módulos fora do recorte | 139 | 132 lacunas, 5 tracejadas, 2 acima do limite | ficam |

### 3.3 A segunda ordem [verificado na conta; previsão no efeito]

- **O mecanismo:** com a chamada ao singleton em linha cheia, `x = await subscription_service.get(...)` passa a dar o tipo de `x` pelo retorno escrito de `get`. É a RD-190: o tipo pelo retorno só de uma linha cheia (`resolve.rs:1260`, `:1346-1391`). Então `x.n()` também pode mudar, **fora dos singletons**.
- **No inteiro:** 2.490 atribuições assim, mas só **40 chamadas `x.n()`** depois delas. Hoje são 14 tracejadas, 15 lacunas acima do limite e 11 `NO_CANDIDATE_IN_PROJECT`.
  - Os retornos são, na maioria, modelos (`Checkout`, `Subscription`, `Order`), usados por atributo, ou `dict` (`fetched.items()`, `polar/backoffice/merchant_migrations/service.py:52`).
- **No recorte:** 2 chamadas.
- **Nenhuma é da amostra.**
- **O efeito exato não previ:** depende de como o retorno nomeia a classe. A spec manda listá-las uma a uma no passo (seção 10).

## 4. Item 2: os casos perigosos

| Caso | Recorte | Polar inteiro | Healthchecks | Exemplo |
|---|---:|---:|---:|---|
| **Import com `as`** (o nome muda) | 975 chamadas | 5.186 | 0 | `tests/subscription/test_service.py:6044` (PL-152), com o import em `:127` |
| **Nome religado num `if`/`try` ou duas vezes** | 0 | 1 singleton, 3 chamadas | 0 | `email_sender`, `polar/email/sender.py:246-251` |
| **A classe com o mesmo nome em dois arquivos** | 10 chamadas | 9 singletons, 262 chamadas | 0 | `CustomerService` em `polar/customer/service.py:1121` e em `polar/customer_portal/service/customer.py:508` |
| **A subclasse que sobrescreve** | 0 | 2 classes; 2 chamadas a método sobrescrito | 0 | `client = TinybirdClient(...)` (`polar/integrations/tinybird/client.py:358`); `SynchronousIngestTinybirdClient.ingest` (`tests/fixtures/tinybird.py:30`, `:33`) sobrescreve; a chamada em `polar/integrations/tinybird/service.py:369` |
| **O `patch` do singleton nos testes** | 205, em 14 arquivos | 901, em 147 arquivos (796 de um método, 105 do objeto inteiro; 490 pelo texto, 411 pelo objeto) | 0 | `tests/billing_entry/test_service.py:1551`, `mocker.patch("polar.billing_entry.service.billing_interval_service.bill_usage")`; o objeto inteiro trocado por subclasse em `tests/fixtures/tinybird.py:121` |
| **Variável local com o nome do singleton** | 22 | 63 | 0 | `order.update_amounts()` em `polar/order/service.py:692` (um pedido, não o `order = OrderService()` da `:4028`) |
| `x: Tipo = Classe()` | 0 | 0 | 0 | |
| Construtor com argumentos | 8 | 65 singletons, 469 chamadas | 5 singletons, 0 chamadas | `polar/account_credit/service.py:138` |
| Reexportação por `__init__.py` | 0 | 0 | 0 | |
| Import dentro de função | 2 | 14 | 0 | `polar/member/service.py:291` |
| `from m import *` | 0 | 0 | 0 | |
| `mod.nome.m()` | 0 | 2 | 0 | `oauth.bot_client.get_authorization_url()`, `polar/integrations/discord/endpoints.py:83` |
| Uso no próprio arquivo | 0 | 11 (10 já linha cheia) | 0 | `polar/merchant_migration/precheck.py:1068` |
| A construção pode mudar (decorador de classe, metaclasse, `__new__`) | 0 | 25 singletons, 6 chamadas | 0 | `load_tests/config.py:61` |
| Uma base de fora antes do método | 0 | 4 chamadas | 0 | `github_oauth_client.refresh_token()`, `polar/integrations/github_repository_benefit/service.py:165` (`httpx_oauth`) |
| **O método tem `@overload`** | 10 | 56 | 0 | `OrderService.handle_on_session_payment`, 4 `def` (`polar/order/service.py:2439-2470`); `WebhookService.send`, 45 `def` (`polar/webhook/service.py:535-936`) |

**Sobre o `patch`** [verificado na conta; leitura no efeito]:
- **Nenhuma chamada de teste** chama o mesmo método (ou o objeto inteiro) que a mesma função de teste trocou. O `patch` troca o que o código de produção chama durante o teste.
- **O caso que existe é o do Tinybird:** a fixture troca o `client` inteiro por uma subclasse que sobrescreve `ingest` (`tests/fixtures/tinybird.py:108-124`). Durante esses testes roda o `ingest` da subclasse; em produção, o do `TinybirdClient`.
- **A verdade de hoje não cobre isso.** A RD-233 diz "o corpo que roda". O item 4 dela trata só o valor de uma fixture chamado pelo teste.

## 5. Item 3: onde a regra mora, as versões e o que está congelado

### 5.1 Onde mora [verificado no código; leitura no desenho]

- **O tipo do receptor no Python** sai do `python_receiver` (`crates/librarian-ingest/src/resolve.rs:1728-1745`). Ele pergunta, nesta ordem:
  1. o `super()`;
  2. o `cls`;
  3. o `python_class` (`:1251-1265`): o tipo escrito ou lido pelo extrator (`written_class`, `:1268-1304`), o retorno de uma chamada (`by_return`) e o campo de outra classe;
  4. por último, o nome de uma classe (`receiver_class`).
- **O singleton de outro arquivo não entra em nenhum desses.** O extrator só lê o tipo de `x = C()` quando `x` é do mesmo arquivo (`python_types.rs:456-471`; o `"constructor"` em `:273` e `:502`). O `from m import s as x` chega ao `module` (`resolve.rs:1188-1230`) e, como `s` não é módulo, cai na forma `Receiver` sem tipo (`:1216-1218`).
- **Onde entraria** [leitura]:
  - **No `python_class`** (`:1251`), um passo novo: o receptor ligado por import a um nome que o módulo de origem liga uma vez, por `Classe(...)`, a uma classe do projeto, seguindo as reexportações como o `class_in_module` (`:1496-1521`).
  - **O objeto é exatamente da classe**, como o `exact` de hoje para o construtor (`:1742-1743`). Com isso a regra não abre o despacho para subclasses (`:2002`), salvo quando a construção pode mudar (`construction_changed`, `:1786-1792`).
  - **O escopo já sabe dizer** que uma variável local esconde o import (`bound`, `:1234-1244`).
  - **O que o módulo de origem diz** ("este nome é ligado uma vez por `Classe(...)`") ainda não está nos fatos. Os fatos de cada arquivo são lidos na carga (`CallFacts`, `resolve.rs:45-103`; montados em `crates/librarian-ingest/src/extractors/python.rs:186-215`; servidos pelo `FileFacts` de `crates/librarian-ingest/src/lib.rs:590-593`). O `Bound::Local` não guarda o valor (`resolve.rs:333-341`). Faltaria um campo novo nos fatos, lido do fonte.
- **Acima do limite, a regra já decide pela classe** quando a sabe: `left_by_chain` usa as declarações pelo nome quando o grafo só guardou a contagem (`resolve.rs:2113-2131`, em `:2115-2117`), e `Chain::Methods` dá linha cheia `type` (`:2650-2652`). **No recorte, das 437 chamadas acima do limite, 40 já saem assim, e as 374 lacunas têm a cadeia `Unknown` e nenhum tipo de receptor** [verificado, pelo medidor].
- **Várias `def` do mesmo nome não dão linha cheia.** O `answer` só aceita um `Linked` de um alvo só (`graph/v2.rs:513-514`); com mais, cai em `homonym`, tracejada (`:522`, `:544-552`). Acima do limite, sem arestas, vira lacuna (`:525-527`). É o caso das `@overload`.

### 5.2 As versões (RD-54) [leitura, com os precedentes verificados]

- **Perfil e grafo:** nenhuma versão nova.
  - O campo novo seria dos fatos lidos na carga, como no 4b ("Só os fatos lidos na carga mudam: o grafo e a edition saem idênticos, sem perfil novo", `docs/plano/00-estado.md:72`) e no 5b (`:99`).
  - O limite de candidatas fica no grafo (`crates/librarian-ingest/src/graph.rs:431-433`) e não muda.
  - **Efeito colateral:** como as regras do 5d e do 5e, a regra vale também ao abrir uma edição antiga.
- **Contrato:** nenhuma versão nova. A resposta usa o `basis` `type`, que já está na lista fechada (RD-97), e a certeza `full`. Um detalhe irmão do `module_not_analysed` vai no `details` do aviso, que é objeto livre (`graph/v2.rs:671-672`; `delivery-v0.schema.json`, o `details` do `Notice`).
- **Catálogo:** nada novo. Só um aviso novo (a opção (c) da D-252) pediria entrada nova e versão nova do contrato.

### 5.3 O que está congelado (RD-27) [leitura]

- **Não toca no léxico, na busca, no acervo, nos agentes nem no perfil do Django.** A regra é do `resolve.rs`, para o Python em geral.
- **Não toca no parser do Ruff:** o campo novo é lido da árvore que o tradutor já entrega (`python.rs:188`).

## 6. Item 4: a entrada "Do 5f2"

### (a) O `order_service` lido [verificado; previsão no efeito]

No recorte há 284 chamadas por `order_service` (`order = OrderService()`, `polar/order/service.py:4028`): 280 tracejadas e 4 acima do limite.
- **Com a regra, 274 viram linha cheia** [previsão]. Entre elas estão as 4 `order_service.get` acima do limite (`polar/order/endpoints.py:172`, `:338`, `:364`, `:388`).
- **10 ficam tracejadas:** `handle_on_session_payment` tem 4 `def` com `@overload` (`polar/order/service.py:2439-2470`).
- **Na amostra, as 6 do `order_service`** (PL-151, 158, 167, 170, 172, 175) vão de `ambigua` a `correta`.

### (b) e (c) Os 8 artefatos e as PL-109 e 187 [verificado hoje; previsão com a regra]

| Chamada | O que é | Hoje: recorte / inteiro | Com a regra: recorte / inteiro | Volta a contar? |
|---|---|---|---|---|
| PL-152 | `subscription_service.update` | `ambigua` / `lacuna_acima_do_limite_projeto` | `correta` / `correta` | **sim** |
| PL-155 | `subscription_service.list` | `ambigua` / `…_projeto` | `correta` / `correta` | **sim** |
| PL-156 | `subscription_service.create` | `ambigua` / `…_projeto` | `correta` / `correta` | **sim** |
| PL-159 | `subscription_service.list` | `ambigua` / `…_projeto` | `correta` / `correta` | **sim** |
| PL-171 | `subscription_service.cycle` | `ambigua` / `…_projeto` | `correta` / `correta` | **sim** |
| PL-174 | `repository.get_by_id` (`polar/order/tasks.py:412`) | `ambigua` / `…_projeto` | igual | não |
| PL-056 | `session.flush()` (`tests/subscription/test_service.py:7385`) | `candidatos_falsos` / `lacuna_acima_do_limite_fora` | igual | não |
| PL-059 | `session.flush()` (`:10298`) | `candidatos_falsos` / `…_fora` | igual | não |
| PL-109 | `server.run()` (`polar/worker/_health.py:225`) | `candidatos_falsos` / `…_fora` | igual | não |
| PL-187 | `organization_repository.get_by_id(` (`polar/subscription/service.py:3720`) | `candidatos_falsos` / `…_projeto` | igual | não |

**Por que a regra não alcança as cinco de baixo** [verificado no fonte]:
- **PL-174 e PL-187:** o receptor é uma variável local, `repository = OrderRepository.from_session(session)` (`polar/order/tasks.py:411`) e `organization_repository = OrganizationRepository.from_session(session)` (`polar/subscription/service.py:3719`). O `from_session` é um `classmethod` que devolve `Self` (`polar/kit/repository/base.py:244`).
  - O padrão é grande: 1.842 ligações `x = X.from_session(...)` no Polar, 305 no recorte [verificado, por texto: não pega quebra de linha nem outro nome de método].
  - A PL-174 também tem as `@overload` (RD-233, item 3).
  - Fica fora do 5g: é a D-258.
- **PL-056 e PL-059:** `session` é o parâmetro de uma fixture, com a verdade de fora.
- **PL-109:** `server = uvicorn.Server(config)` (`polar/worker/_health.py:223`), uma variável local de classe de fora.

### (d) A régua: a tabela de transição e o total real [previsão]

**A tabela de transição da amostra:** são as 19 da seção 7, todas com a verdade no projeto.

**O total real das lacunas acima do limite:**

| | Hoje | Com a regra | Quais saem |
|---|---:|---:|---|
| Recorte, todas as chamadas | 374 | **362** | as 12 `subscription_service.get` e `order_service.get` dos endpoints |
| Recorte, na população do portão | 203 | **191** | as mesmas 12 (todas de produção, receptor de nome simples) |
| Polar inteiro | 6.727 | **5.288** | 1.439 chamadas por singleton |

- **As 2 que ficam no recorte** são `product_service.get` (`polar/subscription/service.py:813`) e `payment_transaction_service.get` (`tests/order/test_service.py:3450`). Os singletons delas estão fora das pastas do recorte; no inteiro, as duas viram linha cheia.
- **A população do portão** (as `obj.metodo()` de produção, `tools/precisao/lib.js:131-139`) tem 217 chamadas por singleton. **Mudam 99:** 87 tracejadas e as 12 lacunas viram linha cheia.
  - Usei o critério do `pool`, com o dono lido pelo id do observador. O dono com "test" no nome não foi conferido.
- **A segunda ordem** (seção 3.3) pode mexer em mais umas poucas lacunas: 1 no recorte e 15 no inteiro.

**Como o relatório do passo mede** [proposta]:
1. **A tabela de transição** da amostra, uma linha por chamada que muda: antes e depois, no recorte e no inteiro, o motivo, o tipo da verdade e a marca de artefato.
2. **O total real das lacunas acima do limite.** No recorte, pelas respostas de todas as chamadas, como o `respostas-novo.js` da `secao20\`. Na população, pela coluna `above_candidate_limit` do portão. No inteiro, pelo medidor fora do repositório. A divisão pelo mypy entra só como pista.
3. **As linhas cheias novas, conferidas uma a uma** contra o mypy (854 no recorte, 5.809 no inteiro). As que o mypy não confirma vão ao fonte: hoje são 1 e 9 (RD-232).
4. **As chamadas de segunda ordem que mudarem**, uma a uma (2 no recorte, até 40 no inteiro).
5. **O Healthchecks e o ray tracer:** as respostas de todas as chamadas iguais às de hoje. O grafo não muda, porque a regra é lida na carga.

### (e) A divisão pelo mypy (14 / 272 / 88), só para escolher o que medir [verificado]

- **As 14 `_projeto`** são todas chamadas por singleton. A regra traz 12; as 2 que ficam são as do item (d).
- **As 272 `_fora` e as 88 sem alvo** não têm nenhuma chamada por singleton.
- **O 5g mede o total real e as 14.** O resto fica como está, e o relatório do passo diz isso.

### (f) Decidir pela classe antes do limite [verificado no código e na medição]

- **O efeito:** as 9 perdas de alcance (8 `subscription_service.get` e 1 `payment_transaction_service.get`) e as 5 com o alvo fora da lista (`product_service.get` e 4 `order_service.get`) são as mesmas 14 do item (e).
  - **No recorte, a regra do singleton traz 12:** as 8 `subscription_service.get` e as 4 `order_service.get`.
  - **Ficam 2:** `product_service.get` e `payment_transaction_service.get`, com o singleton fora das pastas do recorte. No inteiro, as duas voltam.
- **O risco fora dos singletons:** nenhum. A decisão pela classe antes do limite **já existe** (seção 5.1), e nenhuma das 374 lacunas tem classe conhecida hoje. Não há regra nova a fazer: a proposta (f) fica coberta pela regra do singleton (D-253).

## 7. Item 5: o esboço da previsão do portão [previsão]

**Contra a linha de base `f520fce7…`, com as marcas de hoje** (o que o portão compara):

| Chamadas | Estrato | De | Para | O que é |
|---|---|---|---|---|
| PL-154, 157, 161, 164, 165, 168, 173 | E8, entre as 12 | `ambigua` | `correta` | `subscription_service.…` e `invoice_service.compute_order_checksum` |
| PL-151, 158, 167, 170, 172, 175 | E8, fora das 12 | `ambigua` | `correta` | `order_service.…` |

- **São 13 mudanças, todas `ambigua` → `correta`.** No Polar: `correta` de 46 para 59, `ambigua` de 26 para 13, as cheias certas de 89 para 102, e `link_falso` 0.
- **Nenhuma mudança no Healthchecks nem no ray tracer.**
- **Os artefatos, que não contam:**
  - PL-152, 155, 156, 159 e 171: no recorte, de `ambigua` a `correta` (o portão mostra **MUDOU**, `tools/precisao/portao.js:500`). No inteiro, de `lacuna_acima_do_limite_projeto` a `correta`. **Deixam de ser artefato:** a marca sai, com a sua aprovação (RD-226, condição 1).
  - PL-186 (E10, `tax_calculation_service.calculate`, `polar/order/amounts.py:70`): no recorte, continua `sem_candidato` (o módulo está fora do recorte). No inteiro, de `ambigua` a `correta`. **Continua artefato;** muda o campo "inteiro" da marca.
- **Das 12 do E8,** 7 contam hoje e mudam; as outras 5 são os artefatos que voltam.
- **Com as marcas atualizadas:** o Polar passa de 175 a 180 chamadas que contam. `correta` 64, `ambigua` 13, artefatos de 26 para 21.
- **O desenho é o da P4 do 5f2** (`docs/reports/passo-05f2/parada-4.md`, seção 4.1). O portão compara só as chamadas comuns às duas contagens. As 5 que deixam de ser artefato não aparecem como mudança; entram na linha de base regravada.

## 8. Item 6: o `module_not_analysed` para arquivo não lido (RD-227, item 3) [verificado]

| | Arquivos não lidos no v12 | Chamadas que apontam para eles |
|---|---:|---:|
| Recorte (run novo) | 0 (`diagnostics.json` vazio) | 0 |
| Polar inteiro (run `20261219-002234`) | 0 | 0 |
| Healthchecks (run novo) | 0 | 0 |
| Recorte, a edição guardada (v11) | 7 (os da RD-227) | não medido: o portão lê o run novo |

- **Hoje, um arquivo do projeto só fica sem ler** de dois jeitos:
  1. pela recusa da t-string ou do default de parâmetro de tipo (`python_construct_not_supported`, `crates/librarian-ingest/src/extractors/tradutor.rs:139` e `:263`), com 0 casos nos três projetos;
  2. por um erro de sintaxe.
- **Quando acontece, a lacuna diz algo falso:** `NO_CANDIDATE_IN_PROJECT`, sem detalhe. O `module_not_analysed` só sai quando o módulo não tem arquivo nas pastas analisadas (`resolve.rs:1599-1612`, em `:1611`); aqui o arquivo existe, só não foi lido.
- **O item tem objeto só como guarda.** Nenhuma contagem muda (D-255).

## 9. Item 7: o `TYPE_CHECKING` e as `@overload` (RD-233, itens 1 e 3) [verificado]

| | Recorte | Polar inteiro |
|---|---:|---:|
| Declarações em `if TYPE_CHECKING:` | | 12 |
| Chamadas cuja resposta aponta para uma delas | 76, todas tracejadas (`CountryAlpha2`, `polar/kit/address.py:49`) | 157, tracejadas |
| delas, chamadas por singleton | 0 | 0 |
| Declarações com `@overload` | | 590 |
| Chamadas cuja resposta lista uma `@overload` | 89, todas tracejadas e com a `def` de corpo também | 63, idem |
| delas, chamadas por singleton | 10 | 44 |
| Chamadas por singleton a método com `@overload` (seção 3.2) | 10 | 56 (41 hoje acima do limite) |

- **O Healthchecks** tem 0 declarações em `TYPE_CHECKING` e 2 `@overload`.
- **O inteiro tem menos chamadas com `@overload` que o recorte** porque muitas passam do limite e viram lacuna, sem lista.
- **O `TYPE_CHECKING` não cruza com os singletons.** A `@overload` cruza: sem o item 3, 56 chamadas por singleton no inteiro (10 no recorte) não viram linha cheia.
- **Nenhuma dá linha cheia falsa hoje:** são tracejadas, e o portão as conta como `ambigua` ou `candidatos_falsos`.
- **A proposta** está na D-254: um passo próprio para os dois itens, e no 5g as 56 ficam como limite escrito.

## 10. Itens 8 e 9: os nomes e o esboço da spec

**Os nomes** (D-256): o passo **5g, os singletons de serviço**; a spec `docs/plano/spec-05g-singletons.md`; os relatórios em `docs/reports/passo-05g/`.

**O esboço da spec, no formato da spec-05f2** [proposta; depende das D-250 a D-259]:

- **Estado:** aguarda a validação do usuário.
- **Lê junto:** `CLAUDE.md`, `00-estado.md`; as RD-204, 221, 226, 227, 229, 232, 233, 241, 243 e as RD-250 em diante; este relatório, seções 3 a 9.
- **Objetivo:** o tipo do receptor que é um singleton de módulo do projeto, importado ou não, e com ele a linha cheia `type` para o método da classe. Nenhuma outra regra.
- **RD que cumpre:** RD-229 (decide a RD-204), RD-227 (item 3), RD-241 (o ganho medido sobre as categorias), RD-226 (as marcas medidas no inteiro), e as que a Parada 2 escrever.
- **Dependências:** depende do 5f2. Depois vêm o passo das RD-233 (se a D-254 for a), o segundo projeto Rust e o 6.

**O que muda:**
1. **Os fatos do módulo:** um campo novo nos `CallFacts`, lido na carga. Para cada nome que o módulo liga uma vez só, sem `if`/`try`, fora de `TYPE_CHECKING`, por `Classe(...)`, guarda o texto da classe. Sem perfil novo e sem mudar o grafo.
2. **A regra:** um passo no `python_class` (`resolve.rs:1251`). O receptor ligado (import, import com `as`, import em função, reexportação até 3 saltos, `mod.nome`) a um singleton dá a classe, com `exact` como o construtor, pelas D-250 e D-251.
3. **O detalhe do arquivo não lido** (se a D-255 for a): na lacuna `NO_CANDIDATE_IN_PROJECT`, quando o módulo tem arquivo no projeto mas o arquivo não foi lido.
4. **As marcas de artefato:** medidas no inteiro. Saem as das PL-152, 155, 156, 159 e 171; muda o campo "inteiro" da PL-186. A verdade e as `occKey` não mudam.

**Os testes dos casos perigosos.** Cada um com uma asserção que falha com a regra desligada, ou que confere que ela não se aplica:

| Caso | O que o teste confere | Falha com a regra desligada? |
|---|---|---|
| Import com `as` | `from m import s as x; x.f()` dá linha cheia `type` para `C.f` | sim |
| Import direto, import em função, `mod.s.f()`, reexportação por `__init__.py` | idem, em cada forma (D-250) | sim |
| Religado num `if`/`try`, ou duas vezes | sai como hoje: não vira linha cheia | não (guarda) |
| Anotado e atribuído nos dois ramos (o `email_sender`) | como hoje | não (guarda) |
| A classe com o mesmo nome em dois arquivos | o alvo é a classe do import, não a homônima | sim |
| A subclasse que sobrescreve | o método da classe construída, sem despacho; com `__new__` ou decorador de classe, o despacho de hoje (D-251) | sim |
| Variável local com o nome do singleton | como hoje (a local esconde o import) | não (guarda) |
| O `patch` do singleton nos testes | a resposta não muda com o `patch` (D-252) | sim |
| O método com `@overload` | tracejada, como hoje (limite escrito; D-254) | não (guarda) |
| Uma base de fora antes do método | como hoje | não (guarda) |
| A classe de fora (`router = APIRouter()`) | não é singleton do projeto | não (guarda) |
| A segunda ordem | `x = s.f(); x.g()` pelo retorno de `C.f` (RD-190) | sim |
| O arquivo não lido (se a D-255 for a) | o detalhe novo, com um arquivo de t-string | sim |

**Os limites que ficam:** as `@overload` (56 no inteiro); o `email_sender`; a base de fora antes do método (4); o singleton de módulo fora das pastas analisadas (139 no recorte, com `module_not_analysed`); o `from_session` (D-258); o `patch` (D-252).

**As paradas:**
- **P1, a previsão e a regra.**
  - A previsão é escrita antes de rodar a regra (`tools/precisao/previsao-passo-05g-p1.json`, com o sha256 no relatório e a cópia fora do repositório): as 13 da seção 7.
  - Depois, a regra, os testes e `cargo test --workspace --locked`. **Pare.**
- **P2, o ensaio numa cópia.**
  - O portão com `--previsao` contra a `f520fce7…`: APROVADO, só as 13.
  - O inteiro, medido pelo medidor fora do repositório.
  - O relatório traz: a tabela de transição, o total real (374 → 362; 203 → 191; 6.727 → 5.288), as cheias novas conferidas uma a uma (as sem mypy, no fonte), a segunda ordem uma a uma, o Healthchecks e o ray tracer sem mudança, as marcas propostas. **Pare** para validar.
- **P3, o fechamento.**
  - As marcas gravadas, com a sua aprovação.
  - A previsão da P3, escrita antes; o portão de novo, contra a `f520fce7…`. **Pare antes do `--gravar-base`.**
  - Com a sua aprovação: gravar, e o portão sem previsão, contra a base nova.
  - As 10 baterias; os READMEs (perguntando antes), o `CLAUDE.md` e o `00-estado.md`; o commit depois do "validado"; o push quando você pedir; o CI verde em Ubuntu e em Windows (RD-120).
- **Uma linha cheia falsa é parada obrigatória** em qualquer parada (RD-232).

**O critério de pronto:**
- `link_falso` em 0 nos três projetos.
- Nenhuma cheia certa a menos fora da previsão.
- Mudam só as 13 previstas, e as marcas mudam só com a sua aprovação.
- As cheias novas conferidas, com 0 falsas.
- O Healthchecks e o ray tracer sem nenhuma resposta diferente.
- Os grafos dos três projetos iguais aos de hoje.
- O catálogo e o `delivery-v0.schema.json` sem mudança.
- Os quatro hashes da `.studio` original iguais.
- `cargo test`, as 10 baterias e o CI sem falha.

**As conferências:**
- **RD-232:** a linha cheia falsa para.
- **RD-155:** nenhum selo de revisão muda; os 26 fatos continuam "aprovados por agente".
- **RD-243, item 4:** a raiz de cada run num clone com o `.git`.
- **Os quatro hashes** a cada rodada: Healthchecks `cbf718d9…`, ray tracer `44c30cc5…`, `polar-d2` `77d5301b…` e `facts.jsonl` `57a5546d…`.

## 11. Item 10: as decisões que dependem de você

Cada decisão vale para o 5g, e a Parada 2 a escreve como RD com o número dela.

### D-250. O que conta como singleton, e por onde ele chega

**A analogia:** um balcão único de atendimento no prédio. A regra precisa saber quando "o balcão" que alguém cita é aquele balcão, mesmo com outro apelido.

- **(a)** A definição do pedido: uma ligação no módulo, sem `if`/`try`, fora de `TYPE_CHECKING`, classe do projeto, com ou sem argumentos no construtor. Chega por qualquer forma que o escopo já lê: import, import com `as`, import dentro de função, reexportação até 3 saltos, `mod.nome.m()`, o próprio arquivo. São 5.809 cheias novas no inteiro.
- **(b)** Só o import direto e o com `as`. Perdem-se 16 chamadas (14 de import em função e 2 de `mod.nome`), e o comportamento fica diferente do resto da regra, que segue essas formas.
- **(c)** Como (a), e também o nome atribuído em todos os ramos de um `if` pela mesma classe. Hoje não há nenhum caso assim; o `email_sender` usa duas classes.

**Recomendo (a).**

### D-251. A certeza da resposta e o despacho

**A analogia:** se a peça foi fabricada por um molde conhecido, você sabe o que ela faz. Não precisa perguntar se é de um molde derivado.

- **(a)** Linha cheia `type` para o método achado na classe ou num ancestral do projeto, sem despacho, porque o objeto é exatamente da classe (como o `exact` de hoje, `resolve.rs:1743`, `:2002`). Quando a construção pode mudar (decorador de classe, metaclasse, `__new__`), vale o despacho de hoje. A segunda ordem (RD-190) vem junto, medida. São 2 chamadas a método sobrescrito e 6 com a construção que pode mudar.
- **(b)** Sempre tracejada, com a classe como candidata. Não muda a categoria de nenhuma PL e não serve ao percurso do passo 7.
- **(c)** Linha cheia, mas com despacho sempre que uma subclasse sobrescreve. No Tinybird, a subclasse é de teste e só entra por `patch`; o despacho a listaria em produção.

**Recomendo (a).**

### D-252. O dublê dos testes (o `patch` do singleton)

**A analogia:** no ensaio, um dublê faz a cena; no filme que vai ao ar, é o ator. O roteiro (o código) diz quem é o personagem.

- **(a)** A regra ignora o `patch`: a linha cheia aponta o método da classe, que é o código como está escrito. O caso do Tinybird fica como limite escrito na spec.
- **(b)** Tracejada quando algum teste faz `patch` do singleton: 901 `patch` em 147 arquivos tornariam tracejada boa parte das 5.809.
- **(c)** Linha cheia com um aviso novo ("pode ser trocado em teste"). Pede entrada no catálogo e versão nova do contrato.

**Recomendo (a).** Nenhum teste chama o mesmo método que trocou na mesma função (seção 4).

### D-253. A proposta (f): decidir pela classe antes do limite

**A analogia:** a fila já tem um atalho para quem mostra o crachá. O problema era o singleton não ter crachá.

- **(a)** Fecha como coberta pela regra do singleton, sem regra própria. O `00-estado.md` tira o item de "propostas".
- **(b)** Uma regra própria para qualquer receptor acima do limite. Sem objeto: nenhuma das 374 lacunas tem classe conhecida.

**Recomendo (a).**

### D-254. O `TYPE_CHECKING` e as `@overload` (RD-233, itens 1 e 3)

**A analogia:** o folheto do produto e o produto. O folheto (a assinatura) não é o que roda.

- **(a)** Um passo próprio, pequeno, depois do 5g e antes do segundo projeto Rust (o 6 passa a depender dele). No 5g, as 56 chamadas por singleton a método com `@overload` ficam tracejadas ou acima do limite, como limite escrito.
- **(b)** Os dois itens dentro do 5g. As 56 viram linha cheia, mas a previsão cresce: as 89 tracejadas do recorte, a PL-174 e outras.
- **(c)** Só o item 3 dentro do 5g, e o item 1 num passo próprio.
- **(d)** Depois do passo 8. Os vereditos do 6 seriam refeitos (o mesmo motivo que recusou a opção (c) da RD-229).

**Recomendo (a):** mantém a previsão do 5g nas 13, e cada passo mede uma coisa.

### D-255. O detalhe do arquivo não lido (RD-227, item 3)

**A analogia:** dizer "não temos esse livro" quando ele está na caixa, ainda fechada.

- **(a)** No 5g: a lacuna `NO_CANDIDATE_IN_PROJECT` ganha um detalhe irmão do `module_not_analysed` (proposta: `module_not_read`) quando o módulo tem arquivo no projeto mas o arquivo não foi lido. Um teste com um arquivo de t-string. Nenhuma contagem muda; o contrato não muda (`details` livre).
- **(b)** Passa ao passo 7, junto do aviso de "projeto analisado em parte" (RD-209), com o limite escrito.
- **(c)** Fecha como resolvido pelo 5f2.

**Recomendo (a):** é pequeno, a RD-229 o pôs na spec do 5g, e tira uma frase falsa.

### D-256. Os nomes

- **(a)** O passo **5g, os singletons de serviço**; a spec `docs/plano/spec-05g-singletons.md`; os relatórios em `docs/reports/passo-05g/`.
- **(b)** Outros nomes, que você escolher.

**Recomendo (a).**

### D-257. As marcas de artefato que mudam

**A analogia:** riscar da lista de exceções quem passou a se comportar igual nos dois lugares.

- **(a)** A P2 do passo mede o inteiro e propõe: saem as marcas das PL-152, 155, 156, 159 e 171, e muda o campo "inteiro" da PL-186. Você valida antes de gravar, como na P4 do 5f2.
- **(b)** As marcas ficam, e o portão mostra **MUDOU** até um passo próprio.

**Recomendo (a)** (RD-226, condição 1).

### D-258. O `from_session` (o retorno `Self`; PL-174, PL-187)

**A analogia:** pedir "um carimbo do mesmo tipo do carimbador": o tipo está no nome de quem pediu.

- **(a)** Fica fora do 5g. Entra no PLANO como limite e ideia para um passo depois, com os números: 1.842 ligações no Polar, 305 no recorte.
- **(b)** Entra no 5g. É outra regra (`Self` num `classmethod`), e a previsão cresce.

**Recomendo (a).**

### D-259. A base de fora antes do método

**A analogia:** o método vem de um fornecedor de fora; a regra só sabe que não é do projeto.

- **(a)** Fica como hoje: as 4 chamadas tracejadas e a 1 lacuna. Limite escrito.
- **(b)** Linha cheia para fora (`out_of_project`, basis `type`), já que o objeto é exatamente da classe e o método vem de uma base de fora (o `httpx_oauth`, que o mypy confirma).

**Recomendo (a):** são 4 chamadas, e "para fora" com uma base de fora pede o cuidado da RD-221.

## 12. O que mudou (RD-91) [verificado]

- **Em cada crate:** nada.
- **Em `tools/`, nas fixtures, na linha de base e em `docs/plano/`:** nada.
- **No repositório,** só este arquivo.
- **Os quatro hashes da `.studio` original no fim:** `healthchecks` `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3`, `raytracer` `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca`, `polar-d2` `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` e `facts.jsonl` `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa`.
- **Fora do repositório:** a pasta `…\documentacao-5g\` (1,4 GB: a cópia da `.studio`, 861 MB; a compilação do medidor, 348 MB; as saídas). A cópia e a compilação podem sair quando o 5g fechar.

## 13. Para a Parada 2: as linhas citadas na RD-249 [verificado]

O texto da RD-249 cita `facts.rs:165-166` e `package.rs:125`, como estavam no mapeamento (`docs/reports/mapeamento/07-envio.md`, MAP-Q10). Hoje:
- **"Each promotion in the acervo…"** está em `crates/librarian-studio/src/facts.rs:143-144`. A `:165-166` é o fim do `active_fact`.
- **"Each reviewed fact's line in the acervo…"** está em `crates/librarian-evidence/src/package.rs:98` (e `:154`). Não há `package.rs` em `crates/librarian-studio/src/`.

Na transcrição, ponho `facts.rs:143-144` e `crates/librarian-evidence/src/package.rs:98`, e digo isso no relatório da Parada 2.

## 14. O que você valida

1. Os números das seções 3 e 4, e o que o método não pega (2.4).
2. Onde a regra mora e as versões (seção 5).
3. A previsão da seção 7: as 13, os 5 artefatos que voltam, a PL-186.
4. O esboço da spec (seção 10).
5. As decisões D-250 a D-259 (seção 11).
6. A correção das linhas da RD-249 (seção 13).
