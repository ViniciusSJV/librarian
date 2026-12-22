# Documentação do passo do `TYPE_CHECKING` e das `@overload` (proposta: 5h), Parada 1: medir e propor

**Data:** 22/12/2026. **Sessão:** de documentação, só leitura e medição. Nada mudou em `crates/`, `tools/`, nas fixtures, na linha de base nem na `.studio` original; nada foi instalado; nenhum commit.

**Código medido:** `5e487c5` (o 5g fechado), fontes `5b7ce18d…` (250 arquivos, pelo `sourceHash` do `tools/precisao/lib.js`) [verificado]. Material em `C:\Users\beatl\librarian-gabaritos\documentacao-5h\` (com `LEIAME.txt` e `hashes.txt`).

**Marcas:** [verificado] = lido no código ou executado nesta sessão; [leitura] = interpretação minha; [previsão] = o que o protótipo dá, não a regra escrita.

## Resumo

- **`TYPE_CHECKING`** (RD-233, item 1): 3 declarações no recorte, 12 no Polar inteiro, 0 no Healthchecks. Hoje, **76 chamadas no recorte e 157 no inteiro** apontam para uma delas, todas tracejadas pelo nome só (`SINGLE_SAME_NAME_CANDIDATE`), todas para `CountryAlpha2` ou `CountryAlpha2Input` (`polar/kit/address.py:49`, `:52`). Com a regra, **todas viram lacuna `NO_CANDIDATE_IN_PROJECT`**. Nenhuma cruza com os singletons. Nenhuma linha cheia nova.
- **`@overload`** (RD-233, item 3): 16 declarações no recorte, 590 no inteiro, 2 no Healthchecks. Com a regra, **11 linhas cheias novas no recorte e 122 no inteiro**; o mypy concorda em 11 de 11 e em 119 de 122, e as 3 restantes, conferidas no fonte, estão certas. As **56 chamadas por singleton da RD-256 viram cheias** (10 no recorte). No Healthchecks, nada muda.
- **O portão** [previsão]: só as **PL-057, PL-064 e PL-067** mudam, de `candidatos_falsos` a `sem_candidato`. As marcas de artefato não mudam (continuam 21). 0 `link_falso`.
- **O `from_session`** (RD-260): por texto, 1.847 ligações no inteiro e 305 no recorte. Com o protótipo, **mais 3.090 cheias no inteiro** (3.212 contra 122) e **mais 263 no recorte**, e mais 6 PL mudam no portão. É uma regra 26 vezes maior que a do passo. Proponho um passo próprio logo depois (D-285).
- **Os avisos do compilador** (RD-280): **79 avisos, todos `dead_code` ou `unused_imports`, todos do binário `librarian-studio`**. 73 são de código guardado de propósito (a Régua, o Medir, a Escada, a pergunta de desempenho: RD-23, spec-01). 6 são sobras, em 3 grupos: `ask_path` com `MAX_PATH_QUESTIONS`, o `Verified::criteria_sha256` (o campo e o método), e a reexportação do ciclo da lacuna com o `gap_room`. O log do CI pede login: **preciso que você cole os avisos do job do Ubuntu** (seção 10.4).
- **As decisões D-281 a D-288** estão na seção 11.

## 1. O ponto de partida [verificado]

- **Os runs desta sessão** foram gerados com o binário de release do `5e487c5` numa cópia da `.studio`, com a raiz de cada um num clone com o `.git` do projeto (RD-243, item 4): Healthchecks `6c05a7a`, ray tracer `e38254b`, Polar `d15f7e7`. Os grafos saíram **com os mesmos hashes da documentação 5g e da P3 do 5f2**: Healthchecks `a4311211…`, ray tracer `04edabdd…`, recorte `a442199d…`, Polar inteiro `fb44318c…` (891 s). O 5g não mudou o grafo: os fatos novos dele são lidos na carga.
- **O medidor** é uma cópia de `crates/` do `5e487c5` com funções só de leitura no fim de `resolve.rs` e `graph/v2.rs`. Ela vem do medidor da P3 do 5g (`passo-05g\p3\medidor\`), e a diferença para `crates/` é só esse anexo (conferido com `diff -r`). O "hoje" do medidor bate chamada a chamada com a medição do 5g: 18.203 de 18.203 no recorte, 16.287 no Healthchecks, 2.545 no ray tracer e 139.062 no inteiro. No inteiro, 42 chaves aparecem duas vezes (duas ocorrências no mesmo trecho), iguais nos dois lados.
- **Os quatro hashes da `.studio` original**, no começo e no fim da parada: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d…` (seção 14).

## 2. O método

### 2.1 O protótipo da regra [verificado; o resultado é previsão]

A regra ainda não existe. Para medir o que ela daria, escrevi um protótipo **na cópia do medidor, nunca em `crates/`** (`scripts\prototipo.py`). Uma variável de ambiente liga o protótipo: `H5=tc`, `H5=ov` ou os dois. Sem ela, o medidor é o do 5g.

1. **No leitor de fatos** (`extractors/python.rs`, na cópia), o conjunto das `def` com o decorador `overload`, escrito como nome (`@overload`) ou como atributo (`@typing.overload`).
2. **No `Resolver`**, no fim do `Resolver::new`, o protótipo marca:
   - as declarações cuja ligação no escopo tem `type_checking` (o que o leitor já grava hoje, `resolve.rs:341-342`);
   - os stubs `@overload` que têm, no mesmo contêiner, uma `def` irmã de mesmo nome e mesmo tipo sem `@overload`.
   
   Essas declarações saem das candidatas por nome, do `methods_by_name` e do `classes_by_name`.

As marcas do protótipo batem com a árvore do CPython (seção 2.2): 3 e 16 no recorte, 12 e 590 no inteiro, 0 e 2 no Healthchecks, e 0 `@overload` sem `def` de corpo.

### 2.2 A árvore do CPython 3.14 [verificado]

O `scripts\casos.py` lê o `git ls-files '*.py'` da raiz com o `ast` do CPython 3.14.10 do `venv-polar`, sem regex. Ele conta as declarações em `if TYPE_CHECKING:`, as `@overload` e os casos perigosos da seção 7. O recorte é filtrado pelas 15 pastas do `project.json` da `polar-d2`. Os três projetos foram lidos sem erro de sintaxe.

### 2.3 A régua de fora: o mypy [verificado]

É a do 5g: `passo-05e\tipos\tipos-polar-hoje.jsonl` (mypy 2.4.1 no `venv-polar`, sobre o mesmo `d15f7e7`). A comparação é pelo nome completo do alvo, na linha e no nome chamado (`scripts\compara.js`). Ajustei duas coisas no comparador do 5g:

- **O nome do método da chamada encadeada.** Em `X.from_session(s).m(…)`, o comparador do 5g pegava o primeiro método (`from_session`), e isso dava 15 "discorda" falsos. Agora ele pega o nome antes dos parênteses de fora.
- **A raiz de pacote do SDK.** `packages/sdk/src` é raiz de pacote (`polar_sdk`), e o mypy nomeia o módulo sem esse prefixo. Sem o ajuste, eram 12 "discorda" falsos.

**O limite da régua:** numa `@overload`, o mypy dá o nome da função (`OverloadedFuncDef`), e não distingue o stub da implementação. Quem confere que o alvo novo é a `def` de corpo é a construção do protótipo (o alvo nunca é uma declaração marcada; conferido: 0 alvos marcados nas cheias novas) junto com a linha do alvo. No `TYPE_CHECKING`, o mypy dá a classe da `:49`, que a RD-233 recusou como verdade. Ali o mypy não é régua, e nenhuma linha cheia nova depende dele.

### 2.4 O que o método não pega [leitura]

- **Código que o `git ls-files` não lista**, `.pyi` (o leitor não lê) e código montado em execução.
- **A chamada acima do limite** não tem lista de candidatas. Só a vejo tocar uma `@overload` quando o alvo novo é a `def` de corpo de uma (as 97 do inteiro, seção 4).
- **O caso "herdado" vem do rótulo do alvo** (a classe que escreve o método), não da classe do receptor: nas 89 do recorte, o Librarian não sabe o tipo escrito do receptor.
- **A contagem por texto do `from_session`** não pega quebra de linha nem outro nome de método.

## 3. Item A: o `TYPE_CHECKING`, medido de novo no código do 5g

| | Recorte | Polar inteiro | Healthchecks | Ray tracer |
|---|---:|---:|---:|---:|
| Declarações em `if TYPE_CHECKING:` (CPython = protótipo) | 3 | 12 | 0 | sem Python |
| Chamadas que apontam para uma delas, hoje | **76**, todas tracejadas | **157**, todas tracejadas | 0 | 0 |
| delas, pela forma | 74 `CountryAlpha2`, 2 `CountryAlpha2Input`, todas em `tests/` | 143 `CountryAlpha2` e 11 `CountryAlpha2Input` em `tests/`; 3 `CountryAlpha2` em produção (ex.: `polar/config.py:593`) | | |
| A resposta de hoje | `unique`, `SINGLE_SAME_NAME_CANDIDATE`, 1 alvo | idem | | |
| **Com a regra** [previsão] | **76 lacunas `NO_CANDIDATE_IN_PROJECT`** | **157 lacunas `NO_CANDIDATE_IN_PROJECT`** | sem mudança | sem mudança |
| Chamadas por singleton entre elas | 0 | 0 | | |
| Linhas cheias novas | 0 | 0 | | |

[verificado: `cmp\recorte-tc.json`, `cmp\inteiro-tc-ov.json`]

- **As 12 declarações do inteiro:** `CountryAlpha2` e `CountryAlpha2Input` (`polar/kit/address.py:49`, `:52`); `BenefitGrantScopeArgs` (`polar/models/benefit_grant.py:54`); `Metrics`, `MetricsPeriod` e `MetricsTotals` (`polar/metrics/schemas.py:34`, `:57`, `:80`), cada uma com o seu `__getattr__` (`:35`, `:58`, `:81`); `ProductCheckout` (`polar/checkout/guard.py:8`); `RecurringProduct` (`polar/product/guard.py:103`); e `AuthorizationServer.create_endpoint_response` (`polar/oauth2/authorization_server.py:377`, um método sob `if typing.TYPE_CHECKING:` dentro da classe).
- **Uma chamada toca uma declaração do `TYPE_CHECKING` e não muda:** `RecurringProduct(checkout, product)` em `polar/order/service.py:874`. Ela já é linha cheia pelo escopo, para a classe do próprio módulo (`polar/order/service.py:172`). A do `polar/product/guard.py:103` é um homônimo de outro arquivo.
- **Por que hoje dá tracejada** [verificado no código]:
  1. A regra de escopo já ignora o que está sob `TYPE_CHECKING` (`resolve.rs:2435`, `:2508`). No `polar/kit/address.py`, sobra o `else:` (`:55`, `CountryAlpha2 = Annotated[…]`), uma atribuição. Vista de outro módulo, ela não decide (`Bound::Local => Scoped::Undecided`, `resolve.rs:2478`).
  2. A regra então cai nas candidatas por nome. Essas candidatas vêm do grafo (`graph.rs:429-446`) e não sabem do `TYPE_CHECKING`. A única é a classe da `:49`.
  3. A chamada sai `unique`, tracejada. Ela é seguida no percurso até o passo 7 (`graph/v2.rs`, `Answer::followed`).
- **A RD-256 dizia 76 e 157**: os números não mudaram com o 5g.

## 4. Item A: as `@overload`, medidas de novo no código do 5g

| | Recorte | Polar inteiro | Healthchecks |
|---|---:|---:|---:|
| Declarações com `@overload` (CPython = protótipo) | 16 | 590 (475 `@typing.overload`, 115 `@overload`; 454 em `packages/sdk`) | 2 (`envsecret`, `hc/settings.py:41`, `:45`) |
| `@overload` sem `def` de corpo no mesmo contêiner | 0 | 0 | 0 |
| Chamadas cuja lista de candidatas tem um stub, hoje | 92: 89 tracejadas, 3 cheias | 344: 39 tracejadas, 303 cheias, 2 cheias para fora | 16, todas cheias (pelo escopo) |
| mais as acima do limite cujo alvo novo é a `def` de corpo | 0 | 97 | 0 |
| **Com a regra** [previsão]: tracejada → cheia | **11** | **25** | 0 |
| acima do limite → cheia | 0 | **97** | 0 |
| tracejada que continua tracejada, com menos candidatas | 78 (3→1 ou 6→2) | 9 (4→2, 8→6) | 0 |
| **Cheias novas: o mypy concorda** | **11 de 11** | **119 de 122**; 3 conferidas no fonte, certas | |
| Chamadas por singleton a método com `@overload` (RD-256) | **10, todas → cheia** | **56, todas → cheia** (41 de acima do limite, 15 de tracejadas) | |

[verificado: `cmp\recorte-tc-ov.json(l)`, `cmp\inteiro-tc-ov.json(l)`, `cmp\hc-tc-ov.json`]

- **As 122 cheias novas do inteiro, pelo alvo:** `WebhookService.send` 41; `OrganizationRepository.get_by_id` 29; `RepositorySoftDeletionIDMixin.get_by_id` 14; `OrderService.handle_on_session_payment` 13; `CheckoutService._get_validated_discount` 5; os métodos do SDK (`SubscriptionsAsync.update` 5 e mais 8, um de cada); `LicenseKeyCreate.build` 2; `StripeService.revert_tax_transaction` 2; `PolarAsyncBase.track` 2; `DatatableAttrColumn.__init__` 1; `APIVersion.from_scope` 1. São 24 em `tests/` e 98 fora.
- **As 3 sem o mypy, conferidas no fonte** [verificado; e conferidas pelo usuário no clone, RD-155: **fonte**, seção 15.4]:
  - `polar/backoffice/components/_datatable.py:295`, `super().__init__(*args, **kwargs)` em `DatatableCurrencyColumn(DatatableAttrColumn)` (`:277`): o alvo novo é a implementação de `DatatableAttrColumn.__init__` (`:159`), depois de três `@typing.overload` (`:105`, `:124`, `:143`). O mypy não registra alvo para esse `super()`.
  - `packages/sdk/src/polar_sdk/actor.py:60` e `:65`, `self.polar.track(…)`, com `polar: "PolarAsyncBase"` (`:16`, `:32`): o alvo novo é `PolarAsyncBase.track` (`packages/sdk/src/polar_sdk/base.py:431`), depois das `@typing.overload` das `:423` e `:426`. As três subclasses `PolarAsync` (`v2026_04/client.py:122`, `v2026_10/client.py:122`, `v2027_01/client.py:148`) não sobrescrevem `track`. O mypy não tem registro dessas chamadas.
- **As 11 do recorte:** as 10 `order_service.handle_on_session_payment(…)` de `tests/order/test_service.py:7040` a `:7413`, e `APIVersion.from_scope(…)` em `polar/kit/versioning.py:492`, cuja implementação é `@classmethod` (`:77`).
- **As 78 do recorte que continuam tracejadas** são todas `get_by_id` dos mixins `RepositoryIDMixin` e `RepositorySoftDeletionIDMixin` (`polar/kit/repository/base.py:283-340`). O receptor vem de `X.from_session(session)`, sem tipo escrito, e a lista cai de 3 para 1 ou de 6 para 2. **39 delas ficam com um alvo só e o motivo `SAME_NAME_CANDIDATES`.** Essa forma já existe hoje: 30 no recorte, 717 no Healthchecks (`homonym` com um alvo, quando a cadeia deixa um e o nome tem mais de uma declaração; `resolve.rs:2850-2858`, `:2958`) [verificado]. Não é desta regra. Ela entra em "Para acompanhar"?
- **No Healthchecks**, as 16 chamadas a `envsecret` já são cheias hoje. A regra de escopo pega a última ligação, que é a implementação depois das `@overload` (`resolve.rs:2410-2414`, `:2463`) [verificado].
- **Por que hoje não dá cheia** [verificado no código]: o leitor declara cada `@overload` como um símbolo (`extractors/python.rs:1006-1060`). O `methods_by_name` guarda todos (`resolve.rs:730`), e o `own_methods` devolve todos (`resolve.rs:2137-2139`). A cadeia devolve `Linked(Type, found)` com várias `def` (`resolve.rs:2903-2905`), e o `answer` só aceita um alvo (`graph/v2.rs:513`). Com mais de um, a resposta cai nos homônimos (`:522`) ou, sem candidatas, na lacuna acima do limite (`:526`).

## 5. Item A: a régua de fora, chamada a chamada

| | Recorte | Inteiro |
|---|---:|---:|
| Respostas que mudam | 165 (76 lacunas, 11 cheias, 78 tracejadas com menos candidatas) | 288 (157 lacunas, 122 cheias, 9 tracejadas) |
| Cheias novas | 11 | 122 |
| o mypy concorda | 11 | 119 |
| sem o mypy, conferidas no fonte | 0 | 3, certas (seção 4); conferidas pelo usuário: fonte (RD-155) |
| **Cheia nova sem régua** | **0** | **0** |

As lacunas novas não afirmam alvo nenhum, e o mypy (que dá a classe do `TYPE_CHECKING`) não é régua para elas. Pela RD-233, item 1, a verdade é `externo`. As tracejadas que perdem candidatas perdem só stubs (conferido: 0 alvos marcados depois da regra).

## 6. Item B: o que a regra faz, com o código citado

### 6.1 Onde ela mora [verificado no código; a proposta é leitura]

Pela mesma escolha do 5g, a regra moraria no `Resolver`, com o que ele já lê na carga: os fatos do arquivo (`CallFacts`, lidos pelo `file_facts`, `resolve.rs:796-801`).

- **O `TYPE_CHECKING` já está nos fatos:** o leitor marca as ligações sob `if TYPE_CHECKING:` e sob `if <algo>.TYPE_CHECKING:` (`extractors/python.rs:608-620`; `Binding.type_checking`, `resolve.rs:341-342`).
- **As `@overload` não estão:** o `MethodFacts` tem `property`, `is_static`, `is_abstract` e `is_empty` (`resolve.rs:290-297`), e nada diz `@overload`. É um fato novo, lido na carga, como os `singletons` do 5g.
- **O que não muda:** o grafo (as arestas `name_candidate` continuam lá) e o perfil v12. As edições guardadas não precisam ser geradas de novo. Por isso o hash do grafo dos runs do portão não muda.
- **O efeito nas outras leituras:**
  - o "quem usa" (`graph/uses.rs`) inverte a mesma resposta, então muda junto, e a candidata que a regra tira vira "descartada" (`uses.rs:271-280`);
  - o envelope lê as candidatas só das **referências de tipo** (anotações; `envelope.rs:312-321`, `:360`), não das chamadas. Ali a classe do `TYPE_CHECKING` continua certa, porque a anotação é para o verificador. **A regra vale só para chamadas.**

### 6.2 O nome que só existe em `TYPE_CHECKING`

- **A regra:** a declaração cuja ligação está sob `TYPE_CHECKING` sai das candidatas por nome de uma chamada, e das listas por nome que a cadeia usa.
- **Sem candidata nenhuma**, a resposta vem do caminho de hoje: sem candidatas e abaixo do limite, `Resolution::NoCandidate` (`resolve.rs:2950-2953`) e lacuna `NO_CANDIDATE_IN_PROJECT` (`graph/v2.rs:524-527`). É o caso das 76 e das 157.
- **O motivo diz a verdade?** "No declaration of the project matches the call" (`librarian-core/src/catalog.rs:67`). Pela RD-233, a classe da `:49` não é alvo, e o que roda é o `__call__` de um alias do `typing`, de fora. **Corrigido na seção 15.1:** a frase não é verdadeira, porque a ligação do `else` (`:55`) é um símbolo `variable CountryAlpha2` na edição.
  - **A proposta (D-283):** o mesmo caminho da RD-257, um detalhe no aviso, `type_checking_only`, com a declaração que saiu (`polar/kit/address.py:49`), ao lado de `module_not_analysed` e `module_not_read` (`graph/v2.rs:668-677`).
  - O `details` é objeto livre no contrato (RD-257), então **o catálogo não ganha código novo** (RD-54) e o contrato não muda.
- **Uma linha cheia para fora** ("roda o `typing`") seria afirmada por inferência: o Librarian não lê o valor do `else` (`Annotated[…]`, uma expressão). Fica lacuna, como a RD-261 decidiu para a base de fora.

### 6.3 Com `@overload`: o alvo é a `def` de corpo

- **A regra:** o stub `@overload` com uma `def` irmã (mesmo contêiner, mesmo nome, mesmo tipo, sem `@overload`) sai das candidatas por nome e das listas por nome. Fica a irmã.
  - Com isso, a cadeia acha uma `def` só (`resolve.rs:2903-2905`), e a resposta sai `type`, cheia, inclusive acima do limite, porque a cadeia decide antes do limite. É o caso das 97 do inteiro e das 41 por singleton.
  - No `m.f()` de um módulo do projeto, sobra uma candidata, e a resposta sai `import`.
- **A implementação com outro decorador** (`@classmethod`, `polar/kit/versioning.py:77`): a irmã é a `def` sem `@overload`, com qualquer outro decorador. O `@classmethod` vem dela (`method_facts`, `resolve.rs:1724-1727`).
- **Sem `def` de corpo** (Protocol, `.pyi`, `def` em outro arquivo, `def` sob `if`): hoje, **0 casos nos três projetos** [verificado: `ov_no_impl` e `ov_impl_under_if` vazios no `casos\*.json`].
  - O `.pyi` o leitor não lê.
  - Em Python, a `def` de corpo fica no mesmo escopo, logo depois das `@overload`; "em outro arquivo" só existe num stub.
  - O Protocol do Polar (`TaxServiceProtocol.revert`, `polar/tax/calculation/base.py:199`, `:219`, `:228`, `:230`) tem a irmã com `...`. A regra tira os dois stubs, e o Protocol continua pela regra dele: não dá linha (`resolve.rs:2144`; RD-233, item 2). As 2 chamadas (`polar/tax/calculation/__init__.py:355`, `:357`) continuam tracejadas, de 8 para 6 candidatas.
  - **A proposta (D-284):** sem irmã, fica como hoje, com o limite escrito e um teste de guarda.

## 7. Item B: os casos perigosos

| Caso | Recorte | Inteiro | Healthchecks | O que o leitor faz hoje | O teste proposto (falha com a regra desligada, RD-224) |
|---|---:|---:|---:|---|---|
| `if typing.TYPE_CHECKING:` | 0 | 13 `if`, 2 declarações (`polar/product/guard.py:103`, `polar/oauth2/authorization_server.py:377`) | 0 | reconhece o atributo (`python.rs:610`) | `class C` sob `if typing.TYPE_CHECKING:` e `C()` em outro módulo: lacuna `NO_CANDIDATE_IN_PROJECT` com o detalhe (hoje: tracejada `unique`) |
| `from typing import TYPE_CHECKING as TC` e `if TC:` | 0 | 0 | 0 | **não reconhece** o apelido: a ligação fica `conditional`, não `type_checking` | limite: `C()` continua como hoje. Teste de guarda, como os `limit_…` do 5g; ele não falha com a regra desligada, e a RD-224 vale para os testes da regra, não para os do limite [leitura] |
| `if not TYPE_CHECKING:` | 0 | 0 | 0 | o corpo roda e o `else` não é marcado (`python.rs:609-610` só lê nome e atributo) | limite: a declaração do `else` (só para o verificador) continua candidata. Teste de guarda |
| o `else` de um `if TYPE_CHECKING:` | 3 `if` com `else`; 1 declaração no `else` | 9 `if` com `else`; 1 declaração no `else` (`polar/models/benefit_grant.py:60`) | 1 `if` com `else` (`hc/test.py:13`, só imports) | o `else` roda: visitado depois do contador voltar (`python.rs:617-619`) | `class C` no `if TYPE_CHECKING:` e outra `class C` no `else:`, e `C()` em outro módulo: linha cheia para a do `else` (hoje: tracejada com duas) |
| o mesmo nome em `TYPE_CHECKING` e fora | 3 | 8 (7 com atribuição no `else`, 1 com classe no `else`, a `BenefitGrantScopeArgs`) | 0 | | o de cima, e um com atribuição no `else` (a forma do `CountryAlpha2`): lacuna com o detalhe |
| `@overload` num Protocol | 0 | 1 (`TaxServiceProtocol.revert`, `polar/tax/calculation/base.py:218`) | 0 | o Protocol não dá linha (`resolve.rs:2144`) | Protocol com 2 `@overload` e a irmã `...`, e uma classe que o implementa: continua sem linha; a lista perde os stubs |
| `@overload` com a implementação decorada de outro jeito | 1 (`APIVersion.from_scope`) | 2 (mais `LicenseKeyCreate.build`, `polar/license_key/schemas.py:373`, `:403`; os dois `@classmethod`) | 0 | | `@overload @classmethod def f` duas vezes e `@classmethod def f` com corpo; `C.f()`: linha cheia para a de corpo (hoje: tracejada com 3) |
| `@overload` de um método herdado | 78 (`get_by_id` dos mixins) | 9 que continuam tracejadas e 43 cheias novas (`RepositorySoftDeletionIDMixin.get_by_id` 14, `OrganizationRepository.get_by_id` 29) | 0 | | `class Base` com 2 `@overload` e a de corpo, `class Sub(Base)`, `Sub().m()`: linha cheia para a de corpo da `Base` (hoje: tracejada com 3) |
| apelido do decorador (`overload as ov`) e `typing_extensions.overload` | 0 | 0 (só `typing.overload` e `overload`) | 0 | o protótipo lê o nome `overload`, como nome ou atributo | limite: `@ov` continua como hoje. Teste de guarda |
| um decorador do projeto chamado `overload` | 0 | 0 | 0 | seria lido como o do `typing` | limite escrito; recontar a cada projeto novo do portão |

[verificado: `casos\recorte.json`, `casos\inteiro.json`, `casos\hc.json`; o ray tracer não tem Python]

**Mais dois testes da regra:** (a) com `H5` desligado, as 10 `handle_on_session_payment` por singleton (a forma do 5g, com `@overload` no método) saem tracejadas; com a regra, cheias. (b) `m.f()` de um módulo com `@overload` de função: cheia `import`.

## 8. Item C: a previsão do portão [previsão]

Contra a linha de base de hoje (`4726e3e3…`), com as 21 marcas, e com o `classify` do `tools/precisao/portao.js` carregado sem mudá-lo (`scripts\previsao-amostra.js`; o `portao-funcs.js` da P3 do 5f2).

- **A conferência:** a categoria de hoje no recorte bate com a linha de base nas 201; os artefatos pela regra do portão são os 21 da fixture.
- **Mudam de categoria, no recorte e no inteiro iguais:**

| PL | Onde | Hoje | Com a regra |
|---|---|---|---|
| PL-057 | `tests/invoice/test_render.py:32`, `CountryAlpha2` | `candidatos_falsos` (`unique`, 1) | `sem_candidato` (`no_candidate_in_project`) |
| PL-064 | `tests/order/test_service.py:2141` | idem | idem |
| PL-067 | `tests/order/test_service.py:1836` | idem | idem |

- **Mudam só a resposta, não a categoria** (e continuam artefato):
  - PL-174 (`polar/order/tasks.py:412`): no recorte, `ambigua` com 3 para `ambigua` com 1, a `def` de corpo da `:343`; no inteiro, continua acima do limite;
  - PL-187 (`polar/subscription/service.py:3720`): no recorte, `candidatos_falsos` com 6 para 2; no inteiro, acima do limite.
- **As marcas de artefato:** nenhuma muda. Continuam 21, com 180 chamadas que contam.
- **As contagens que contam:** `correta` 64, `fora_certa` 43, `ambigua` 13, `lacuna_acima_do_limite_fora` 14 (sem mudança); `candidatos_falsos` de 17 para 14; `sem_candidato` de 29 para 32.
- **0 `link_falso`** (RD-232).
- **O `gate`** (`portao.js:407-445`): com `--previsao` das três para `sem_candidato`, nenhuma cheia certa cai e o `link_falso` não sobe. O Polar não tem amostra do "quem usa", e no Healthchecks e no ray tracer nenhuma resposta muda.
- **O ganho das cheias não aparece na amostra:** nenhuma das 133 cheias novas (11 + 122) está entre as 201.

## 9. Item D: o `from_session` (RD-260, candidato)

### 9.1 A medição [verificado; o efeito é previsão]

- **Por texto** (`git grep -E '^\s*\w+\s*=\s*\w+\.from_session\('`): 1.847 no inteiro, 305 no recorte. A RD-260 dizia 1.842 no inteiro. A expressão usada no 5g não ficou registrada, então a diferença de 5 fica sem explicação. Com qualquer `.from_session(`, são 2.353 no inteiro.
- **A regra que seria:** em `x = X.m(…)`, com `X` um nome que a regra de escopo leva a uma classe do projeto, e `m` devolvendo `Self`, o tipo de `x` é `X`.
  - **Hoje**, o `Self` vira a classe que escreve `m` (`resolve.rs:1438-1440`): `RepositoryBase` para todo repositório.
  - **O protótipo** (`scripts\prototipo-fs.py`, `H5=fs`) troca isso no `binding_return` (`resolve.rs:1382-1413`).

| | Recorte | Inteiro |
|---|---:|---:|
| Só o `from_session`: cheias novas | 224 (o mypy concorda em 224) | não medido sozinho |
| A regra do passo: cheias novas | 11 | 122 |
| A regra do passo com o `from_session`: cheias novas | **274** (o mypy concorda em 274) | **3.212** (o mypy concorda em 3.200; 12 sem o mypy, não conferidas uma a uma) |
| As que só saem com as duas regras juntas | 39 (`get_by_id` dos mixins) | |

### 9.2 O que mudaria no portão [previsão]

Além das 3 `CountryAlpha2`:

- **PL-153, 160, 162, 163, 166 e 169**: de `ambigua` a `correta`, no recorte e no inteiro;
- **PL-174 deixa de ser artefato**: `correta` no recorte e no inteiro;
- **PL-111, 187 e 197** continuam artefato, mas o campo "inteiro" da marca passa a `correta`.

Com isso, o Polar teria 181 chamadas que contam, `correta` 71 e `ambigua` 7. 0 `link_falso`.

### 9.3 A proposta

Fora do passo, num passo próprio logo depois (D-285):

- é outra regra (o `Self` de um `classmethod`), 26 vezes maior em cheias no inteiro;
- tem casos perigosos próprios que esta parada não mediu (um `from_session` sobrescrito numa subclasse, o `Self` de outros `classmethod`, o `cls(…)` da PL-117);
- deixa 12 cheias sem a régua do mypy;
- a previsão do passo ficaria em 3 PL, a dele em 7.

**A interação:** 39 `get_by_id` no recorte e a PL-174 só viram cheias com as duas regras. O passo seguinte mede isso com este já pronto.

## 10. Item E: o inventário dos avisos (RD-280; só leitura)

### 10.1 O comando e a versão [verificado]

- **O comando:** `cargo test --workspace --locked --offline --no-run --message-format=json`, na raiz, no `5e487c5`. A saída está em `avisos\cargo-test-no-run.json`, e a lista um por lugar em `avisos\lista-test.json` (`scripts\avisos.js`).
- **A versão:** `rustc 1.98.1 (48a229cea 2026-09-01)`, `cargo 1.98.1`.
- **O resultado:** **79 avisos**, todos do alvo `bin:librarian_studio`, nenhum nas outras crates. **Corrigido na seção 15.3:** o alvo de teste do mesmo binário também dá 3 (o `step` e os dois do `criteria_sha256`), que o cargo conta como repetidos. O build de release dá os mesmos 79.
  - 47 funções, 14 constantes, 7 `struct`, 5 métodos, 2 grupos de métodos, 1 `enum`, 1 `static`, 1 campo nunca lido e 1 import sem uso.
- **Por que só o binário:** quase tudo é usado pelos testes (`#[cfg(test)]`). No alvo de teste, sobram 3 (seção 15.3).

### 10.2 Guardados de propósito: 73 avisos

O código fica sem uso e sem melhora até ir para um agente (RD-23: "na dúvida, o código fica"; RD-81: compilado e sem rota até a fase dos agentes). Ele já estava listado no passo 1 (`docs/reports/passo-01/parada-2.md`, seção 1.5).

| Arquivo | Avisos | O que é | A RD e a linha da spec-01 |
|---|---:|---|---|
| `crates/librarian-studio/src/execution.rs` | 36 | a Régua e o Medir tudo | spec-01, "O que muda", linha 26 (Medir, ES3) e linha 34 (Régua, ES6); RD-23, RD-81 |
| `crates/librarian-studio/src/questions.rs` | 20 | a pergunta de desempenho, com o roteamento (D8) | spec-01, linha 27 (ES3); a correção da Parada 1 do passo 1 leva o `route` junto |
| `crates/librarian-studio/src/ladder.rs` | 12 | a Escada (o laço) e o portão de mudanças | spec-01, linha 31 (o laço, ES6) e linha 33 (o portão de mudanças, ES6) |
| `crates/librarian-studio/src/instrument.rs` | 5 | o Medir tudo | spec-01, linha 26 (ES3) |

Os lugares [verificado]:

- **`execution.rs`:**
  - constantes e estáticas: `APPROVALS` `:26`, `MEASURE` `:27`, `MAX_REPEAT` `:28`, `MAX_TIMEOUT_S` `:29`, `TAIL` `:40`, `LIMITS` `:41`, `RUNNING` `:44`;
  - o comando e a medida: `Command` `:48`, com os métodos `check` `:69` e `sha256` `:88`; `default_timeout` `:61`, `default_repeat` `:64`, `instrument_of` `:94`, `measurement_of` `:104`, `Measure` `:117`, `Better` `:125`, `measures_of` `:130`, `declared` `:142`;
  - os métodos do `Store` (um aviso só, `:157`): `commands` `:157`, `measure_all` `:176`, `manual_counts` `:211`, `approve_command` `:231`, `approvals` `:244`, `execute` `:255`, `execute_instrumented` `:315`, `latest_measure` `:356`, `latest_measure_read` `:361`, `measure_detail` `:367`, `hotspots` `:379`, `hotspots_of` `:385`, `executions` `:402`, `executions_read` `:408`, `diff` `:423`, `copy` `:439`;
  - as execuções e a comparação: `ChangeRef` `:521`, com `folder` `:528`; `diff_files` `:534`, `is_measure` `:539`, `chronology` `:549`, `latest_of` `:557`, `baseline_of` `:569`, `compare` `:577`, `copies` `:604`, `lf` `:611`, `Copy` `:621`, `once` `:633`, `measures` `:680`, `origin` `:703`, `series_key` `:710`, `tail` `:718`, `summary` `:724`, `machine` `:761`.
  - **Uma diferença com o passo 1:** lá, o `hotspots_of` "fica em uso (H4 e sugestão)". O último uso saiu no passo 5a (`aea77e7`, `git log -S"hotspots_of("`). Continua Medir (ES3), então continua guardado.
- **`questions.rs`:** `INTENTS` `:12`, `LISTED` `:14`, `READING` `:16`, `OPTIMIZE` `:18`, `WHERE` `:19`, `IMPROVE` `:20`, `HEAVY` `:21`, `expand` `:25`, `resolve` `:113`, `resolve_each` `:123`, `unresolved` `:187`, `route` `:218`, `int` `:238`, `calls` `:254`, `counted` `:260`, `time` `:275`, `coverage_note` `:280`, `rankings` `:289`, `without_calls` `:308`, `performance_question` `:334`.
- **`ladder.rs`:** `FileChange` `:18`, `file_changes` `:24`, `goes_with_function` `:57`, `counters_gone` `:64`, `measurement_issues` `:97`, `review` `:118`, `project_numbers` `:131`, `moved` `:147`, `worse` `:153`, `verdict` `:168`, `gain` `:226` e `step` `:241`.
  - O `step` (`ladder.rs:241`, o registro de um degrau da Escada) era chamado pelo laço do `main.rs`, que saiu no passo 1 (`4386792`; no diff, as linhas que chamam `ladder::step(`). É do laço (ES6).
- **`instrument.rs`:** `Instrument` `:17`, com `check` `:29`; `Plan` `:39`, `can_place` `:71`, `plan` `:118`.

### 10.3 Sobras: 6 avisos, em 3 grupos

| Aviso | O que é | Quem usava antes (`git log -S`) | Quem usa hoje | Lido do disco? | Minha recomendação |
|---|---|---|---|---|---|
| `crates/librarian-studio/src/store.rs:171` (`MAX_PATH_QUESTIONS`) e `:497` (`ask_path`) | uma pergunta por ponto do caminho (P1b, `c47b507`) | a rota `/api/path-questions` (`main.rs`), que saiu no passo 1 (`4386792`; spec-01, linha 44, ES10: "sai") | só testes: `store.rs:2527`, `:2542-2543` (o próprio `ask_path`), `:4768` (o pacote de cada pergunta do caminho) e `:6163` (a recusa das notas) | não: grava perguntas (`turn.json`, com o caminho), que outras rotas leem; o `ask_path` não lê nada gravado por ele | **sob `#[cfg(test)]`**, como o `ask` e o `ask_gathered` (`store.rs:474`, `:522`): sai do binário e fica para os 4 testes. Sair de vez pede reescrever os testes `:4768` e `:6163` |
| `store.rs:219` (o campo `criteria_sha256` do `Verified`) e `:234` (o método) | o hash dos critérios, levado ao envio | o envio ao modelo (`send(…, verified.criteria_sha256(), …)` no `main.rs`), que saiu no passo 1 (`4386792`; DS3) | ninguém: o valor continua conferido e gravado no `link` por variáveis locais (`store.rs:1110-1111`, `:1153`) | o valor vem do `turn.json` (`store.rs:1110`), mas o campo não é lido; o `Verified` não tem `serde` | **sai** (o campo, o método e a linha do `Ok(Verified {…})`, `store.rs:1161`). O teste `store.rs:5561-5575`, que lê o texto da `struct`, continua passando (confere que não há campo `pub`) |
| `crates/librarian-studio/src/gap_cycle.rs:7` (a reexportação de `gap_names` e `resolve_gap_names`) e `:11` (`gap_room`) | o ciclo da lacuna (EF6; RD-42; spec-01, linha 36: "ficam") | o laço da Escada (`ladder::lacuna_names`, `ladder::lacuna_room` no `main.rs`), que saiu no passo 1 (`4386792`); renomeados no passo 2 (`b91f4a2`) | só testes do studio: `store.rs:4147`, `:6229`, `:6265`; `gap_cycle.rs:35-38`. As funções de verdade estão em `crates/librarian-evidence/src/gap_cycle.rs:42`, usadas lá, e o `send_outcome` (`gap_cycle.rs:17`) continua em uso | não | **sob `#[cfg(test)]`**: a RD-42 guarda o ciclo, e ele está no `librarian-evidence`. No studio, a reexportação e o `gap_room` servem só aos testes |

O que é seu: decidir item a item (D-286). Para os guardados, a marca que cala o aviso, com o comentário citando a RD, também é escolha sua (D-287).

### 10.4 O CI e a versão 1.100.1 (o log pede login)

- **O run 129** (`51126007927`, `5e487c5`): `completed`/`success`. Os dois jobs (`test (windows-latest)` `157883846642`, `test (ubuntu-latest)` `157883847282`) estão `completed`/`success` [verificado pela API pública].
- **Os jobs não têm anotações** (`check-runs/<id>/annotations`: 0), e o log dá 403 sem login. Não consegui ler os avisos do CI.
- **O que pode depender da versão** [leitura]:
  1. O 1.98.1 **não lista o que só é usado por código sem uso.** Exemplo verificado: `instrument::hotspots` (`instrument.rs:282`) só é chamado por `hotspots_of` (`execution.rs:387`). Se o 1.100.1 listar também esses, a lista cresce dentro dos mesmos quatro módulos guardados.
  2. O agrupamento dos métodos (`multiple methods are never used`, `execution.rs:157`) e o aviso de `pub use` sem uso num binário (`gap_cycle.rs:7`) podem sair diferentes.
  3. Algum lint novo entre o 1.98 e o 1.100.
- **O pedido:** cole as linhas `warning:` do passo "cargo test" do job `test (ubuntu-latest)` do run 129. Eu comparo com esta lista na Parada 2, antes de escrever a spec.
- **Resolvido na seção 15.3:** o usuário colou os avisos; são os mesmos 79, lugar por lugar, e nenhum dos três pontos acima aconteceu.

## 11. Item F: os nomes, o esboço da spec e as decisões

### 11.1 Os nomes (D-281)

- O passo: **5h, o `TYPE_CHECKING` e as `@overload`**.
- A spec: `docs/plano/spec-05h-type-checking-overload.md`.
- Os relatórios do passo: `docs/reports/passo-05h/`; os desta documentação ficam em `docs/reports/documentacao-5h/`.

### 11.2 O esboço da spec (no formato da spec-05g)

> **Spec do passo 5h: o `TYPE_CHECKING` e as `@overload`**
>
> **Lê junto:** `CLAUDE.md` e `00-estado.md`; as RD-280 a RD-288 (as decisões desta documentação); também as RD-226, 227, 232, 233 (itens 1 e 3), 241, 243 (item 4), 256 e 260; a medição: `docs/reports/documentacao-5h/parada-1.md`, seções 2 a 10. O material em `C:\Users\beatl\librarian-gabaritos\documentacao-5h\` fica até o passo fechar.
>
> **Objetivo:** duas regras da verdade (RD-233) e a limpeza do código sem uso do studio (RD-280), num commit próprio antes delas. Nenhuma outra regra; o `from_session` fica de fora (D-285).
>
> **RD que cumpre:** RD-256, RD-233 (itens 1 e 3), RD-280; as decididas aqui (RD-281 a RD-288). Também: RD-221 (medir o inteiro), RD-226 (as marcas), RD-232 (a linha cheia falsa para), RD-243, item 4.
>
> **Dependências:** depende do 5g. Depois vêm o passo do `from_session` (se D-285 for (b)), o segundo projeto Rust (RD-210) e o 6, que depende deste.
>
> **O que muda:**
> 0. **A limpeza (RD-280), num commit próprio, antes da regra.** Os guardados ganham a marca que cala o aviso, com o comentário citando a RD (D-287). As sobras saem ou passam a `#[cfg(test)]`, item a item, como o usuário decidir (D-286); o relatório cita o commit em que cada uma deixou de ser usada. O portão dá "nenhuma mudança"; `cargo test` e o CI verdes em Ubuntu e Windows.
> 1. **Os fatos do arquivo:** as `def` com o decorador `overload` (nome ou atributo), lidas na carga (D-282). O perfil v12 e o grafo não mudam.
> 2. **A regra do `TYPE_CHECKING`:** a declaração sob `TYPE_CHECKING` sai das candidatas de uma chamada; sem candidata, a lacuna `NO_CANDIDATE_IN_PROJECT` ganha o detalhe `type_checking_only` com a declaração (D-283). Só nas chamadas; as referências de tipo não mudam.
> 3. **A regra das `@overload`:** o stub com uma `def` irmã de corpo sai das candidatas; sem irmã, fica como hoje (D-284).
> 4. **As marcas de artefato:** medidas de novo no inteiro; a previsão é que nenhuma mude.
> 5. **Os testes:** os da seção 7 (os da regra falham com ela desligada, RD-224) e os de guarda dos limites.
>
> **O que não muda:** o grafo, o perfil v12, as edições guardadas, o catálogo, o contrato, as referências de tipo (o envelope), o Healthchecks e o ray tracer (todas as respostas iguais).
>
> **Os limites que ficam:**
> - o apelido do `TYPE_CHECKING` (`as TC`) e o `if not TYPE_CHECKING:`: como hoje (0 casos; D-288);
> - o apelido do `overload` e um decorador do projeto chamado `overload`: como hoje (0 casos; D-288);
> - a `@overload` sem `def` de corpo: como hoje (0 casos; D-284);
> - o `from_session` (RD-260, D-285): as 78 `get_by_id` do recorte ficam tracejadas, 39 com um alvo só e o motivo `SAME_NAME_CANDIDATES` (a forma de hoje); a PL-174 continua artefato;
> - a recontagem a cada projeto novo do portão.
>
> **Paradas:**
> - **P1, a limpeza (RD-280):** o commit próprio; o portão com "nenhuma mudança"; `cargo test`; o push quando o usuário pedir e o CI verde nos dois sistemas.
> - **P2, a regra:** o código e os testes; o medidor no recorte, no Healthchecks, no ray tracer e no inteiro, contra esta medição (76 e 157 lacunas; 11 e 122 cheias; o mypy em cada cheia nova; as que ele não confirma, no fonte).
> - **P3, o portão e o fechamento:** `--previsao` com as PL-057, 064 e 067 para `sem_candidato`; a linha de base regravada com a aprovação do usuário; as baterias; o `00-estado.md`; o CI.
>
> **Critério de pronto:** as cheias novas com régua (0 sem régua); 0 `link_falso`; o portão aprovado com a previsão e depois sem ela; `cargo test` com saída 0; as 10 baterias sem falha; os quatro hashes da `.studio` original iguais; o CI verde nos dois sistemas depois de cada push (RD-120).
>
> **O que o portão mede:** as 3 PL; as marcas, que devem ficar como estão; o ganho das 133 cheias não aparece na amostra, e o relatório o mostra pelo medidor.
>
> **Riscos:**
> - um stub que o leitor não reconhece como `@overload` continua candidato (fica tracejada, não erra);
> - a classe do `else` que vira a única candidata pode dar cheia: hoje, 0 chamadas (`BenefitGrantScopeArgs` não é chamada);
> - a lista de avisos do CI pode ser maior que a do 1.98.1 (seção 10.4).
>
> **Conferências do usuário:** o inventário item a item (P1); as lacunas novas e as cheias novas por amostra (P2); a previsão e a linha de base (P3).

### 11.3 As decisões que dependem de você

Cada uma em linguagem simples, com uma analogia, as opções e a minha recomendação.

#### D-281. Os nomes

- **O que é:** como chamar o passo, a spec e as pastas.
- **Analogia:** a etiqueta da pasta no arquivo: tem de ser a que todo mundo vai procurar.
- **Opções:** (a) os da seção 11.1 (5h, `spec-05h-type-checking-overload.md`, `docs/reports/passo-05h/`, `docs/reports/documentacao-5h/`); (b) outros.
- **Recomendo (a).** Os caminhos entram no filtro do sync depois do push, como na RD-258.

#### D-282. Onde a regra mora

- **O que é:** a regra pode morar no `Resolver`, com um fato novo lido na hora de carregar (as `@overload`), ou no extrator, tirando as candidatas do grafo.
- **Analogia:** consertar o índice no momento de consultar o livro, ou mandar reimprimir o livro inteiro.
- **Opções:**
  - (a) no `Resolver`, com o fato lido na carga, como no 5g: o perfil v12 e o grafo não mudam, e as edições guardadas não precisam ser geradas de novo;
  - (b) no extrator: um perfil novo (v13), as arestas `name_candidate` saem do grafo, todos os runs são gerados de novo, e as referências de tipo perderiam a classe do `TYPE_CHECKING`, que ali é certa.
- **Recomendo (a).** É o caminho do 5g, e (b) erraria as anotações (seção 6.1).

#### D-283. A lacuna do nome que só existe em `TYPE_CHECKING`

- **O que é:** sem a classe falsa, as 76 (157 no inteiro) ficam sem candidata. Que motivo a lacuna dá?
- **Analogia:** o crachá que só vale no ensaio. No dia, a porta diz "ninguém com esse nome trabalha aqui", e o porteiro anota: "tinha um crachá de ensaio".
- **Opções:**
  - (a) `NO_CANDIDATE_IN_PROJECT` com o detalhe `type_checking_only` e a declaração que saiu, como o `module_not_read` da RD-257: sem código novo no catálogo, sem mudança no contrato;
  - (b) `NO_CANDIDATE_IN_PROJECT` sem detalhe;
  - (c) um código novo de lacuna no catálogo (RD-54).
- **Recomendo (a).** O motivo continua verdadeiro e explica a declaração de mesmo nome que quem lê o grafo vai ver. (c) mexe no catálogo por um caso que o detalhe já cobre.

#### D-284. A `@overload` sem `def` de corpo

- **O que é:** se só existirem as assinaturas (Protocol, stub), o que a chamada dá?
- **Analogia:** um cardápio com o prato descrito em três tamanhos e nenhuma cozinha. Ou se diz "não sei quem cozinha", ou se deixa o cardápio como está.
- **Opções:**
  - (a) como hoje, com o limite escrito e um teste de guarda: 0 casos nos três projetos; o Protocol continua pela regra dele (RD-233, item 2);
  - (b) os stubs saem também, e a chamada vira lacuna.
- **Recomendo (a).** Uma regra por passo, sem caso para medir, e (b) pediria decidir o motivo da lacuna.

#### D-285. O `from_session`: dentro ou fora do passo?

- **O que é:** ler o `Self` que um `classmethod` devolve como a classe chamada (`OrderRepository.from_session(s)` dá um `OrderRepository`, não um `RepositoryBase`).
- **Analogia:** consertar a porta e, de quebra, a fiação da casa inteira. As duas melhoram a casa, mas a fiação pede a sua própria vistoria.
- **Opções:**
  - (a) dentro deste passo: 3.212 cheias no inteiro, 7 PL a mais no portão, a PL-174 sai dos artefatos;
  - (b) um passo próprio logo depois deste, com a documentação que mede os casos perigosos dele;
  - (c) depois do segundo projeto Rust.
- **Recomendo (b).** É outra regra (RD-256: uma regra por passo), 26 vezes maior. Tem 12 cheias sem a régua do mypy e casos perigosos não medidos (seção 9.3). (c) deixaria o 6 dependendo dele, com os vereditos guardados refeitos depois (o motivo da RD-229).

#### D-286. As sobras do inventário (RD-280), item a item

- **O que é:** 6 avisos de código que ninguém do binário usa e que nenhuma RD guarda.
- **Analogia:** gavetas de uma oficina que fechou. Umas ainda têm ferramentas que o laboratório usa (os testes); outra está vazia.
- **Opções, por grupo:**
  1. `ask_path` e `MAX_PATH_QUESTIONS` (`store.rs:497`, `:171`): (a) sob `#[cfg(test)]`; (b) sair, reescrevendo os testes `store.rs:4768` e `:6163`; (c) guardar com a marca.
  2. `Verified::criteria_sha256` (`store.rs:219`, `:234`): (a) sair; (b) guardar.
  3. A reexportação e o `gap_room` (`gap_cycle.rs:7`, `:11`): (a) sob `#[cfg(test)]`; (b) sair, com os testes chamando o `librarian_evidence::gap_cycle`; (c) guardar com a marca, pela RD-42.
- **Recomendo:** 1(a), 2(a), 3(a). O `#[cfg(test)]` já é usado no `store.rs` (`:474`, `:522`).
- **Uma ressalva:** a RD-280 diz "a sobra sai". Se (a) não conta como "sai" para você, então 1(b), 2(a) e 3(b).

#### D-287. A marca nos guardados

- **O que é:** como calar os 73 avisos do código guardado, com o comentário que cita a RD.
- **Analogia:** a etiqueta "não mexer: vai para o laboratório (RD-23)" na caixa inteira, ou em cada ferramenta dentro dela.
- **Opções:**
  - (a) `#![expect(dead_code, reason = "RD-23, RD-81: …; spec-01, ES3/ES6")]` no topo de cada um dos quatro módulos. O `expect` (Rust 1.81 em diante) avisa quando o código volta a ser usado: a etiqueta não fica mentindo;
  - (b) `#![allow(dead_code)]` por módulo, com o comentário;
  - (c) `#[allow(dead_code)]` em cada um dos 73 itens.
- **Recomendo (a).** Quatro linhas em vez de 73, o motivo fica no próprio atributo, e o `expect` acusa quando a etiqueta deixar de valer. Uma condição: conferir no CI (1.100.1) que nenhum aviso novo fica fora dos quatro módulos (seção 10.4).

#### D-288. Os casos que o leitor não reconhece

- **O que é:** o apelido do `TYPE_CHECKING` (`as TC`), o `if not TYPE_CHECKING:`, o apelido do `overload` e um decorador do projeto chamado `overload`.
- **Analogia:** o porteiro reconhece o crachá de ensaio pelo nome impresso. Se alguém escrever outro nome no crachá, ele não reconhece.
- **Opções:**
  - (a) como hoje, com o limite escrito, um teste de guarda para cada um e a recontagem a cada projeto novo do portão, como as RD-247 e RD-262;
  - (b) reconhecer os apelidos agora.
- **Recomendo (a).** São 0 casos nos três projetos, e a forma de hoje deixa a tracejada, não erra.

## 12. O que mudou (RD-91) [verificado]

- `crates/`, `tools/`, as fixtures, a linha de base e a `.studio` original: **nada mudou** (`git status` só mostra este relatório).
- O repositório ganha só `docs/reports/documentacao-5h/parada-1.md`.
- Fora do repositório: `C:\Users\beatl\librarian-gabaritos\documentacao-5h\` (os runs, o medidor com o protótipo, as medições, os scripts, o `LEIAME.txt` e o `hashes.txt`).
- Nos ajustes (seção 15), só este relatório mudou no repositório; fora dele, entraram o `scripts\overload-origem.py`, o `scripts\nocand-variavel.js`, a pasta `origem\` e o `avisos\ci-run129-ubuntu-lugares.txt`.

## 13. O que você valida

1. **Os números da seção 3 e 4:**
   - 76 e 157 lacunas novas;
   - 11 e 122 cheias novas, com o mypy em 11 de 11 e em 119 de 122;
   - as três conferidas no fonte (seção 4): `_datatable.py:295`, `actor.py:60` e `:65`.
2. **A previsão do portão (seção 8):** só as PL-057, 064 e 067, para `sem_candidato`; as marcas sem mudança.
3. **O inventário (seção 10):** a divisão em 73 guardados e 6 sobras.
4. **O pedido da seção 10.4:** as linhas `warning:` do job `test (ubuntu-latest)` do run 129.
5. **As decisões D-281 a D-288 (seção 11.3)**, e se a forma "tracejada com um alvo só, `SAME_NAME_CANDIDATES`" (seção 4) entra em "Para acompanhar".

## 14. Os hashes da `.studio` original [verificado]

| | Começo da parada | Fim da parada |
|---|---|---|
| Healthchecks | `cbf718d99cc6…` (933 arquivos) | `cbf718d99cc6…` |
| Ray tracer | `44c30cc5b50d…` (43) | `44c30cc5b50d…` |
| `polar-d2` | `77d5301bfc83…` (266) | `77d5301bfc83…` |
| `facts.jsonl` | `57a5546d…` | `57a5546d…` |

## 15. Depois da validação: os ajustes antes da spec (22/12/2026)

Você validou a Parada 1 e decidiu D-281 a D-288 (a transcrever como RD-281 a RD-288, com a RD-280, na Parada 2). Antes da spec, você pediu cinco ajustes. O ajuste 1 parou a sessão, como você mandou (seção 15.1). O ajuste 3 trouxe um ponto da RD-287 que a decisão não previa (seção 15.3). Nada mudou em `crates/`, `tools/`, nas fixtures, na linha de base nem na `.studio` original.

### 15.1 Ajuste 1: a frase do `NO_CANDIDATE_IN_PROJECT` não é verdadeira nesses casos [verificado]

- **A ligação do `else` é um símbolo na edição.** No run do inteiro (`20261222-180108`, `edition/symbols.jsonl`), o `polar/kit/address.py` tem `variable CountryAlpha2` (identidade `` `polar.kit.address`/CountryAlpha2. ``, bytes 1144-1448, a `:55`) e `variable CountryAlpha2Input` (bytes 1454-1823, a `:65`), ao lado de `class CountryAlpha2` (bytes 1032-1075, a `:49`) e `class CountryAlpha2Input` (bytes 1083-1131, a `:52`).
- **Para as 157:** a frase "No declaration of the project matches the call." (`crates/librarian-core/src/catalog.rs:67`) **não é verdadeira**. Duas declarações do projeto têm o nome chamado. Uma não roda (a classe da `:49`), e a outra roda e não é lida (a variável da `:55`). O detalhe da RD-283 citaria justamente as declarações que a frase nega.
- **Para o `overload_only`:** também não é verdadeira. As assinaturas são declarações do projeto (o leitor declara cada `@overload` como símbolo, `extractors/python.rs:1006-1060`) e têm o nome chamado. Elas existem, só não rodam. Hoje são 0 casos.
- **Uma coisa que esta conferência achou e que não é do passo:** já hoje, **420 lacunas `NO_CANDIDATE_IN_PROJECT` do inteiro** têm o nome chamado igual ao de uma variável do projeto. Exemplos: `cli(…)` nos `scripts/` (`scripts/enable_payments.py:103`, onde `cli` é uma variável do próprio arquivo) e `APIRouter(…)` (`polar/benefit/grant/endpoints.py:23`). Com a regra, seriam 577.
  - Na prática, a frase já é lida como "nenhuma classe, função ou método do projeto é candidata".
  - Outras 2.699 lacunas desse tipo têm o nome de uma classe, função ou método que não entrou como candidata. Não as examinei.
  - Por nome, sem escopo: `scripts\nocand-variavel.js`, `origem\nocand-variavel-inteiro.json`.
- **O que um código novo custa** [verificado no código]:
  - a entrada no catálogo (`catalog.rs`, RD-54);
  - o valor no `enum` do contrato (`docs/plano/contrato/delivery-v0.schema.json:80-97`), um acréscimo;
  - **uma linha no portão**: o `certaintyOf` (`tools/precisao/portao.js:70-75`) só conhece `no_candidate_in_project` e `above_candidate_limit` como lacuna. Com outro código, ele lança "resolução desconhecida", e o portão sai com código 2.
  - Com essa linha, o `classify` (`portao.js:87`) dá `sem_candidato` para toda lacuna abaixo do limite, e a previsão da seção 8 não muda: as PL-057, 064 e 067 vão para `sem_candidato`.
  - O registro da linha de base dessas três muda de motivo, e ela é regravada na P3 de qualquer jeito.

A decisão está na seção 15.6 (D-289).

### 15.2 Ajuste 2: o `overload` pela origem não muda nenhum número [verificado]

- **O método:** o `scripts\overload-origem.py` lê, pela árvore do CPython 3.14, a origem de cada decorador `overload`:
  - o `from typing import overload` e o `from typing_extensions import overload`, com ou sem `as`;
  - o `@typing.overload` e o `@typing_extensions.overload`, com o módulo importado, com ou sem `as`.
  
  Ele compara o resultado com as marcas `ov` do protótipo, que reconhece pelo nome.

| | Pelo nome | Pela origem | De outra origem | Formas | Marcas do protótipo | Diferença |
|---|---:|---:|---:|---|---:|---|
| Polar inteiro | 590 | 590 | 0 | `@typing.overload` (`import typing`) 475, `@overload` (`from typing`) 115 | 590 | nenhuma |
| Recorte | 16 | 16 | 0 | `@overload` 14, `@typing.overload` 2 | 16 | nenhuma |
| Healthchecks | 2 | 2 | 0 | `@overload` (`from typing`) 2 | 2 | nenhuma |

- **O resultado:** com a regra pela origem, as declarações marcadas são exatamente as mesmas. A regra tem a mesma entrada, então dá a mesma saída.
- **Os números das seções 4, 5 e 8 não mudam.** Não rodei o medidor de novo: com a mesma entrada, a saída é a mesma por construção.
- Nenhum `typing_extensions.overload` nos três projetos. O teste da RD-288 (um `overload` do projeto) continua sem caso real.
- A saída está em `origem\{inteiro,recorte,hc}.json`.

### 15.3 Ajuste 3: os avisos do CI do run 129 [verificado]

- **O CI e a lista local batem.** Os 79 lugares do job `test (ubuntu-latest)` (Rust 1.100.1, colados pelo usuário; em `avisos\ci-run129-ubuntu-lugares.txt`) são os mesmos 79 da seção 10. Nenhum fica fora dos quatro módulos guardados e das 6 sobras, e o CI não tem nenhum a mais.
- **O que a seção 10.1 errou:** o alvo de teste do binário também dá avisos. O CI diz `(bin "librarian_studio" test) generated 3 warnings`, e o JSON local tem os mesmos 3 repetidos (`avisos\cargo-test-no-run.json`):
  - `ladder.rs:241` (`step`);
  - `store.rs:219` (o campo `criteria_sha256`);
  - `store.rs:234` (o método `criteria_sha256`).
  
  São os "2 duplicates" do resumo do cargo e o `step` que aparece duas vezes na lista colada.
- **O que isso muda:**
  - **No `criteria_sha256`, nada:** pela RD-286, ele sai.
  - **No `step`, a RD-287 como está escrita deixa um aviso.** O `#![cfg_attr(not(test), expect(dead_code, …))]` não vale no alvo de teste, e lá o `step` continua sem uso (nenhum teste o chama). O `cargo test` mostraria `function step is never used` no alvo de teste.
- **A proposta (ajuste da RD-287, para você decidir):** no `step` (`ladder.rs:241`), também um `#[expect(dead_code, reason = "…")]` no próprio item, sem condição, citando a mesma RD e a linha da spec-01 (o laço, ES6). Ele vale nos dois alvos:
  - no binário, cala o `step`, e a marca do módulo continua cumprida pelos outros 11;
  - nos testes, cala o `step`.
  
  A outra opção é tirar o `cfg_attr` só do `ladder.rs`. Recomendo a marca no item: ela diz exatamente qual item fica sem uso nos testes.

### 15.4 Ajuste 4: as 3 cheias conferidas pelo usuário (RD-155) [fonte]

O usuário abriu no clone (`C:\Users\beatl\librarian-gabaritos\polar\`, `d15f7e7`) e confirmou as 3 cheias novas sem o mypy da seção 4. São **fonte**:
- `polar/backoffice/components/_datatable.py:295` → `:159`, depois das `@typing.overload` das `:105`, `:124` e `:143`;
- `packages/sdk/src/polar_sdk/actor.py:60` e `:65`, com `polar: "PolarAsyncBase"` (`:16`) e `self.polar = polar` (`:32`) → `packages/sdk/src/polar_sdk/base.py:431`, depois das `:423` e `:426`.

Com isso, as 122 cheias novas do inteiro têm régua: 119 pelo mypy e 3 pela fonte.

### 15.5 Ajuste 5: a citação do `actor.py` [verificado pelo usuário]

Na seção 4, a atribuição `self.polar = polar` está na `:32`, não na `:33` (a `:33` é `self.customer_id = customer_id`). Está corrigido.

### 15.6 A decisão que trava a spec: o motivo da lacuna da RD-283 e da RD-284 (D-289)

- **O que é:** a regra tira a declaração que não roda, e a chamada vira lacuna. Pela RD-283, o motivo seria `NO_CANDIDATE_IN_PROJECT`, cuja frase fixa diz "nenhuma declaração do projeto bate com a chamada". Nos dois casos, porém, há declarações do projeto com esse nome:
  - no `TYPE_CHECKING`, a classe da `:49` (não roda) e a variável da `:55` (roda, e a regra não lê o valor);
  - no `overload_only`, as assinaturas.
  
  A frase fixa diria uma coisa, e o detalhe, ao lado, mostraria o contrário.
- **Analogia:** a placa da porta diz "ninguém com esse nome trabalha aqui", e logo embaixo o porteiro anota "tem o crachá de ensaio dele e um substituto que eu não conheço". Ou se troca a placa, ou se põe uma placa que diz o que aconteceu.
- **As opções:**
  - **(a) Manter `NO_CANDIDATE_IN_PROJECT` com o detalhe da RD-283.** A spec escreve o que a frase quer dizer na prática ("nenhuma classe, função ou método do projeto pode ser ligada"), como já acontece nas 420 de hoje. A correção da frase vai para "Para acompanhar".
    - Custo: zero no código e no contrato.
    - Contra: nas 157, a frase e o detalhe se contradizem à vista de quem lê.
  - **(b) Dois códigos novos de lacuna** (frases provisórias; o texto final é seu):
    - `TYPE_CHECKING_ONLY`, "The matching class or function is written only for the type checker and does not run; the value that runs is not read.";
    - `OVERLOAD_SIGNATURES_ONLY`, "Only @overload signatures of the project match; none runs and no implementation was found.".
    
    Os detalhes da RD-283 e da RD-284 continuam. Custo: o catálogo, o `enum` do contrato (um acréscimo) e uma linha no `certaintyOf` do portão (`tools/`, no passo, com teste).
  - **(c) Um código novo para os dois**, `TYPE_CHECKER_ONLY`: "The only matching classes or functions of the project exist for the type checker alone and do not run; nothing is linked." O detalhe diz qual dos dois casos é (`type_checking_only` ou `overload_only`) e as linhas. O custo é o de (b), com um código só.
  - **(d) Reescrever a frase do `NO_CANDIDATE_IN_PROJECT`** para valer em todos os casos, por exemplo "No declaration of the project can be linked to the call."
    - Custo: muda os bytes de uma frase fixa usada em 22.638 lacunas do inteiro, e nos pacotes e respostas guardados. É uma mudança que não é deste passo.
- **Recomendo (c).** O núcleo só dá frases fixas (RD-38), e elas têm de ser verdadeiras. Um código cobre os dois casos, que têm a mesma causa: a declaração existe para o verificador e não roda. É a família do `TEST_ONLY_CANDIDATE` (`catalog.rs:73`), "a única declaração que bate é X". O detalhe já distingue os dois casos, e com um código só a mudança no catálogo, no contrato e no portão é a menor possível.
  - A frase do `NO_CANDIDATE_IN_PROJECT` nas 420 de hoje vai para "Para acompanhar", com a reescrita da frase (d) num passo próprio, se você quiser.
- **O efeito em cada opção:** a previsão do portão não muda (as PL-057, 064 e 067 em `sem_candidato`), e continuam 0 `link_falso`. Em (b) e (c), o portão ganha uma linha no `certaintyOf` e a spec diz isso. Em (a), o portão não muda.
