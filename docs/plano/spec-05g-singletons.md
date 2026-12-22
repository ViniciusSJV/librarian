# Spec do passo 5g: os singletons de serviço

**Estado:** validada pelo usuário em 21/12/2026 (documentação do 5g, Parada 2; RD-252 a RD-261). **Passo fechado em 22/12/2026**, no commit `8f04fd1`, com o CI verde em Ubuntu e Windows (run 128; RD-120): P1, P2 e P3 num commit só; relatórios em `docs/reports/passo-05g/` ([parada-1.md](../reports/passo-05g/parada-1.md), [parada-2.md](../reports/passo-05g/parada-2.md), [parada-3.md](../reports/passo-05g/parada-3.md)); o que o passo decidiu: RD-262 a RD-279.

**Lê junto:**
- `CLAUDE.md` e [00-estado.md](00-estado.md);
- as RD-252 a RD-261 em [decisoes.md](decisoes.md); também as RD-204, 226, 227, 229, 232, 233, 241 e 243;
- a medição: [documentacao-5g/parada-1.md](../reports/documentacao-5g/parada-1.md), seções 2 a 9, e [parada-2.md](../reports/documentacao-5g/parada-2.md), seção 2 (as atribuições de fora).

O material da medição está em `C:\Users\beatl\librarian-gabaritos\documentacao-5g\` (com `LEIAME.txt`): o medidor (uma cópia de `crates/` com funções só de leitura), os scripts da árvore do CPython, os runs v12 e as saídas. **A pasta fica até o passo fechar.**

## Objetivo

Ler o tipo de um singleton de módulo do projeto (`subscription = SubscriptionService()` em `polar/subscription/service.py:5482`), importado ou não, e com ele dar a linha cheia `type` ao método da classe (`subscription_service.update(…)`). Mais o detalhe da lacuna do arquivo não lido. Nenhuma outra regra.

## RD que cumpre

- **RD-252** (o que conta como singleton e por onde chega), **RD-253** (a certeza, o "final" conferido, a segunda ordem), **RD-254** (o `patch` dos testes), **RD-255** (a proposta (f) coberta), **RD-257** (o detalhe do arquivo não lido), **RD-258** (os nomes), **RD-259** (as marcas de artefato).
- Também: RD-229 (o passo; decide a RD-204), RD-227, item 3 (cumprido pela RD-257), RD-221 (medir o inteiro), RD-226 (a marca de artefato), RD-232 (a linha cheia falsa para), RD-241 (o ganho sobre as categorias). Os limites: RD-256, RD-260, RD-261.

## Dependências

Depende do 5f2. Depois vêm o passo do `TYPE_CHECKING` e das `@overload` (RD-256; proposta 5h), o segundo projeto Rust (RD-210) e o 6, que depende deste passo e do da RD-256.

## O que muda

### 1. Os fatos do módulo (lidos na carga)

- **Um campo novo nos `CallFacts`** (`crates/librarian-ingest/src/resolve.rs:45-103`), montado pelo extrator de Python (`crates/librarian-ingest/src/extractors/python.rs:186-215`) e servido pelo `FileFacts` (`crates/librarian-ingest/src/lib.rs:590-593`): para cada nome que o módulo liga **uma única vez**, por `Classe(...)`, fora de `if`/`try` e de `if TYPE_CHECKING:`, o texto escrito da classe.
  - Qualquer outra ligação do mesmo nome no módulo tira o nome: atribuição, import, `def`, `class`, `for`, `with`, `del`, `global` numa função (RD-252).
  - Com ou sem argumentos no construtor.
- **Sem perfil novo e sem mudar o grafo:** como no 4b e no 5b, só os fatos lidos na carga mudam (`00-estado.md:72`, `:99`). A edição, o grafo e os nós dos três projetos saem idênticos byte a byte. Como as regras do 5d e do 5e, a regra vale também ao abrir uma edição antiga.

### 2. A regra (RD-252, RD-253)

- **Onde:** um passo novo no `python_class` (`resolve.rs:1251-1265`), antes do nome de classe (`receiver_class`), para o receptor que é um nome.
  - **Nota do fechamento (RD-264):** o passo mora no `python_receiver` (`resolve.rs:1789-1794`, depois da P3), quando o `python_class` não acha tipo escrito, e continua antes do `receiver_class`. Dentro do `python_class`, o singleton também alimentaria o `type_rules_out` da 2.3a (`resolve.rs:1167`) e mudaria a resposta da base de fora, que a RD-261 manda deixar como hoje.
- **Por onde chega** (as formas que o escopo já lê):
  - o próprio nome no arquivo do singleton;
  - `from m import nome` e `from m import nome as h`, no módulo ou dentro de uma função (o `module`, `resolve.rs:1188-1230`, cai hoje em `:1216-1218` sem saber o que o nome é);
  - a reexportação por `__init__.py`, até 3 saltos, como o `class_in_module` (`resolve.rs:1496-1521`);
  - `mod.nome.m()`, com `mod` um módulo do projeto.
  - Uma variável local de mesmo nome esconde o singleton, como hoje (`bound`, `resolve.rs:1234-1244`).
- **A classe** é achada pelo escopo do módulo do singleton (o mesmo caminho do tipo escrito), e tem de ser do projeto.
- **A certeza:** o receptor é exatamente da classe, como o `exact` do construtor no mesmo arquivo (`resolve.rs:1742-1743`). Linha cheia, base `type`, para o método achado na classe ou num ancestral do projeto, pela linearização C3 que a regra já usa (`mro`, `resolve.rs:1817-1820`), **sem despacho para subclasses** (`resolve.rs:2002`).
- **A exceção da construção:** quando a construção pode mudar (`__new__`, metaclasse, decorador de classe; `construction_changed`, `resolve.rs:1786-1792`), vale o despacho de hoje.
- **A condição do "final" (RD-253), conferida sempre, como guarda:** o nome não conta como singleton se algum arquivo de produção do projeto atribuir a ele de fora do módulo:
  - `mod.nome = …`, `mod.nome += …`, `mod.nome: T = …`, `del mod.nome`, `setattr(mod, "nome", …)` com o texto literal;
  - com `mod` ligado por qualquer forma de import, inclusive com `as` e `import a.b.c`.
  - "Produção" pela marca de teste da RD-16: pastas `tests/`, `test_*.py`, `*_test.py`, `*_tests.py`, `conftest.py`.
  - **Medido na documentação** (`parada-2.md`, seção 2): 0 casos no Polar inteiro, no recorte e no Healthchecks. A guarda não muda nenhuma previsão.
- **Acima do limite de candidatas,** a regra já decide pela classe quando a sabe (`left_by_chain`, `resolve.rs:2113-2131`; `Chain::Methods`, `:2650-2652`). Com a classe do singleton, as 12 lacunas do recorte voltam a linha cheia sem regra própria (RD-255).

### 3. A segunda ordem (RD-253)

Com a linha cheia, o tipo pelo retorno de `x = singleton.m(…)` passa a valer para `x.n()` (RD-190; `resolve.rs:1346-1391`), também fora dos singletons. A documentação contou 40 chamadas assim no Polar inteiro e 2 no recorte, nenhuma da amostra (`parada-1.md`, seção 3.3). **O passo as confere uma a uma** contra o mypy e, quando o mypy não dá alvo, no fonte.

### 4. O detalhe do arquivo não lido (RD-257)

- A lacuna `NO_CANDIDATE_IN_PROJECT` ganha o detalhe `module_not_read` (nome proposto; irmão do `module_not_analysed`, `graph/v2.rs:671-672`) quando o módulo tem arquivo nas pastas analisadas mas o arquivo não foi lido: recusa do tradutor (`python_construct_not_supported`, `crates/librarian-ingest/src/extractors/tradutor.rs:139`, `:263`) ou erro de sintaxe.
- Hoje o `module_not_analysed` só sai quando o módulo não tem arquivo (`resolve.rs:1599-1612`, em `:1611`).
- O detalhe vai no `details` do aviso, objeto livre: o contrato e o catálogo não mudam.
- Medido: 0 arquivos não lidos no v12 nos três projetos; nenhuma contagem muda.

### 5. As marcas de artefato (RD-259)

- O passo mede o Polar inteiro com a regra nova, pelo medidor fora do repositório, e propõe as marcas que mudam; o usuário valida antes de gravar, como na P4 do 5f2 (RD-248).
- **A previsão:** saem as marcas das PL-152, 155, 156, 159 e 171; muda o campo "inteiro" da PL-186 (de `ambigua` a `correta`; no recorte continua `sem_candidato`, e continua artefato). Os artefatos passam de 26 a 21.
- A verdade, as `occKey` e o resto da `amostra-polar.json` não mudam. A escrita das marcas é por script, conferida, como o `docs/reports/passo-05f2/dados/marca-fixture.js`.

### 6. Os testes

Cada caso perigoso com uma asserção. **"Falha com a regra desligada"** quer dizer: o teste falha se o passo novo do `python_class` for tirado; os de guarda conferem que a regra não se aplica.

| Caso | O que o teste confere | Falha com a regra desligada? |
|---|---|---|
| Import com `as` | `from m import s as x; x.f()` dá linha cheia `type` para `C.f` | sim |
| Import direto, import dentro de função, `mod.s.f()`, reexportação por `__init__.py` | idem, em cada forma | sim |
| O uso no próprio arquivo | linha cheia, como hoje | não (guarda) |
| Nome religado num `if`/`try`, ou duas vezes, ou anotado e atribuído nos dois ramos (o `email_sender`, `polar/email/sender.py:246-251`) | sai como hoje: não vira linha cheia | não (guarda) |
| Atribuição de fora do módulo em produção (`mod.s = …`, `setattr(mod, "s", …)`) | o nome deixa de ser singleton | sim |
| A mesma atribuição num arquivo de teste | o nome continua singleton (RD-254) | sim |
| A classe com o mesmo nome em dois arquivos | o alvo é a classe do import, não a homônima | sim |
| A subclasse que sobrescreve o método | o método da classe construída, sem despacho | sim |
| A construção que pode mudar (`__new__` ou decorador de classe) | o despacho de hoje | sim |
| A herança múltipla | o método pela C3, não pela primeira base | sim |
| Variável local com o nome do singleton | como hoje (a local esconde o import) | não (guarda) |
| O `patch` do singleton num teste | a resposta não muda com o `patch` (RD-254) | sim |
| O método com `@overload` | tracejada, como hoje (RD-256) | não (guarda) |
| Uma base de fora antes do método | como hoje (RD-261) | não (guarda) |
| A classe de fora (`router = APIRouter()`) | não é singleton do projeto | não (guarda) |
| A segunda ordem | `x = s.f(); x.g()` pelo retorno escrito de `C.f` | sim |
| O arquivo não lido (um arquivo com t-string) | a lacuna sai com o detalhe `module_not_read` | sim (com o detalhe desligado) |

## O que não muda

- **O resto da regra** (`resolve.rs`) e o leitor de Python (o parser do Ruff e o tradutor do 5f2).
- **A verdade e as `occKey` das fixtures** (RD-57). Só as marcas de artefato mudam, com a aprovação do usuário (RD-259).
- **A `.studio` original:** Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d7f89…`. Nenhum run de referência novo.
- **O grafo e a edição dos três projetos;** os nós e as ligações do Healthchecks e do ray tracer.
- O catálogo e o contrato v0 (`delivery-v0.schema.json`).
- O congelado (RD-27): o léxico, a busca, o acervo, os agentes, o perfil do Django.

## Os limites que ficam (escritos aqui)

- **O método com `@overload`** (RD-256): a cadeia acha várias `def`, e a resposta fica tracejada, ou lacuna acima do limite (`graph/v2.rs:513-514`, `:522`, `:525-527`). São 56 chamadas por singleton no Polar inteiro (41 hoje acima do limite) e 10 no recorte. Exemplos: `OrderService.handle_on_session_payment` (`polar/order/service.py:2439-2470`) e `WebhookService.send` (`polar/webhook/service.py:535-936`). O passo da RD-256 as resolve.
- **O `from_session`** (RD-260): `x = X.from_session(session)`, com o `Self` de um `classmethod` (`polar/kit/repository/base.py:243-245`), fica como hoje. As PL-174 (`polar/order/tasks.py:411-412`) e PL-187 (`polar/subscription/service.py:3719-3720`) continuam artefato. São 1.842 ligações no Polar inteiro e 305 no recorte, por texto.
- **A base de fora antes do método** (RD-261): `github_oauth_client.refresh_token()` (`polar/integrations/github_repository_benefit/service.py:165`, base do `httpx_oauth`) fica como hoje. São 4 chamadas no Polar inteiro, nenhuma no recorte.
- **O `email_sender`** (`polar/email/sender.py:246-251`): anotado e atribuído nos dois ramos de um `if`, por duas classes; fica fora (3 chamadas). O nome criado em todos os ramos de um `if` pela **mesma** classe também fica fora (RD-252, opção (c)): limite acompanhado, com 0 casos nos três projetos, contado de novo a cada projeto novo do portão.
- **O singleton de um módulo fora das pastas analisadas:** a chamada fica como hoje; a lacuna continua com o `module_not_analysed`. São 139 chamadas no recorte, por 21 singletons de módulos fora do recorte: 132 lacunas, 5 tracejadas e 2 acima do limite (`product_service.get`, `polar/subscription/service.py:813`, e `payment_transaction_service.get`, `tests/order/test_service.py:3450`).
  - **A conciliação com a tabela por singleton da Parada 1** (seção 3.2, que dizia "outros 22": 142 = 132 + 8 + 2): as 3 tracejadas de diferença são do `receipt_service` (`receipt = ReceiptService()`, `polar/receipt/service.py`), que é de uma pasta do recorte (`polar/receipt`) e foi posto por engano entre os de fora: `polar/order/service.py:861`, `:3520` e `polar/receipt/tasks.py:45`. As 3 viram linha cheia no recorte, com o mypy concordando, e já estão entre as 854. A tabela da Parada 1 foi corrigida (`docs/reports/documentacao-5g/parada-2.md`, seção 4).
  - **No inteiro, as mesmas 139 chamadas:** 135 viram linha cheia (130 hoje tracejadas e 5 acima do limite, entre elas as duas `get` acima), com o mypy concordando nas 135. Ficam 4, as `webhook_service.send` (`polar/order/service.py:3367`; `polar/subscription/service.py:4503`, `:4879`, `:4898`), hoje acima do limite: o `send` tem `@overload` (RD-256). Nenhuma das 139 é do `email_sender` nem tem base de fora antes do método.
- **A troca em teste** (RD-254): o `patch`, o `monkeypatch.setattr` e a fixture que troca o objeto não mudam a resposta. O caso real: a fixture troca o `client` do Tinybird (`polar/integrations/tinybird/client.py:358`) por uma subclasse que sobrescreve `ingest` (`tests/fixtures/tinybird.py:30-33`, `:108-124`); a chamada em `polar/integrations/tinybird/service.py:369` roda, nesses testes, o `ingest` da subclasse, e a linha cheia aponta o de produção.
- **O singleton anotado** (`s: Base = C()`; RD-262): fica fora da regra, como hoje (no próprio arquivo, o tipo vem da anotação, com despacho). 0 casos nos três projetos; limite acompanhado, contado de novo a cada projeto novo do portão.
- **A troca de um método no objeto** (`s.m = …`; RD-266): fica fora da guarda do "final"; **pode dar linha cheia falsa**. 0 casos em produção no Polar e no Healthchecks; contado de novo a cada projeto novo do portão.
- **O que a guarda do "final" não vê** (RD-267): um arquivo de produção fora das pastas analisadas; um arquivo não lido (o fato dele vem vazio); o `mod` que chega por reexportação (`from app.pkg import svc`, com o `__init__` reexportando `app.svc`). Ligados ao aviso de "projeto analisado em parte" do passo 7. Medido: 0 escritas de produção chegam a um módulo do projeto no recorte, no Healthchecks e no Polar inteiro (`docs/reports/passo-05g/parada-2.md`, seção 12.2).
- **A classe do singleton ligada mais de uma vez ou sob condição** (RD-270): o nome da classe (ou a cabeça, em `m.C`) precisa de uma ligação só no módulo do singleton, sem condição, fora de `TYPE_CHECKING` e sem `import *` entre ela e o singleton, em cada salto de reexportação, até 3; senão, a chamada fica como hoje. A regra antiga do tipo escrito lê o último import e fica como está (11 cheias no Polar inteiro dependem disso, todas certas; "Para acompanhar").
- **O import do singleton dentro da função, sob condição** (RD-273): a guarda de uma ligação só onde a chamada vê o nome o tira. São as 2 previstas que não viraram no Polar inteiro (`polar/backoffice/organizations_v2/endpoints.py:4323`, sob `try:`; `polar/payout_account/service.py:163`, sob `if`): o inteiro fica com 5.807 cheias novas e 5.289 lacunas acima do limite.
- **O `__init__.py` lido que reexporta de um arquivo não lido** (`docs/reports/passo-05g/parada-1.md`, seção 10a): a lacuna sai sem o detalhe `module_not_read`. No v12, 0 arquivos não lidos nos três projetos.
- **A troca que o código não mostra:** `setattr` com o nome montado em execução, `globals()`, `vars()`, `exec`, `importlib`, `sys.modules`, ou o módulo passado como valor (`m = mod; m.nome = …`). Nenhum compilador a vê. Na documentação, nenhum desses casos tocava um módulo do projeto em produção (`parada-2.md`, seção 2).

## Paradas

- **P1, a previsão e a regra.**
  - **Antes de rodar a regra,** a previsão escrita em `tools/precisao/previsao-passo-05g-p1.json`: as 13 da tabela do "O que o portão de precisão mede", de `ambigua` a `correta`, e nenhuma outra. O sha256 vai ao relatório, e uma cópia fica fora do repositório.
  - Depois: os fatos do módulo, a regra, o detalhe `module_not_read` e os testes da tabela do item 6.
  - `cargo test --workspace --locked`. **Pare.**
- **P2, o ensaio numa cópia.** O relatório traz:
  - o portão com `--previsao` contra a linha de base `f520fce7…`: APROVADO, só as 13;
  - **a tabela de transição,** uma linha por chamada da amostra que muda, no recorte e no inteiro: antes, depois, motivo, tipo da verdade e marca de artefato;
  - **o total real das lacunas acima do limite:** no recorte (previsto 374 → 362), na população do portão (203 → 191) e no inteiro (6.727 → 5.288), pelo medidor fora do repositório;
  - **as linhas cheias novas conferidas uma a uma** contra o mypy (previstas 854 no recorte e 5.809 no inteiro); as que o mypy não confirma, no fonte (RD-232);
  - **a segunda ordem,** uma a uma (item 3);
  - **as chamadas em que a ordem da previsão (em profundidade) e a C3 da regra divergem** (RD-253; só com herança múltipla);
  - **a lista dos singletons trocados nos testes:** arquivo, linha e forma da troca (RD-254);
  - o Healthchecks e o ray tracer com todas as respostas iguais às de hoje;
  - as marcas propostas (item 5).

  **Pare** para o usuário validar a tabela, as cheias novas e as marcas.
- **P3, o fechamento.**
  - As marcas gravadas com a aprovação do usuário.
  - A previsão da P3 escrita antes, com o hash; o portão de novo, contra a `f520fce7…`. **Pare antes do `--gravar-base`.**
  - Com a aprovação do usuário: a linha de base gravada, e o portão sem previsão contra ela, APROVADO.
  - As 10 baterias de tela; o `CLAUDE.md` e o `00-estado.md`; os READMEs, se a linha do passo mudar (perguntando antes); o commit depois do "validado"; o push quando o usuário pedir; o CI verde em Ubuntu e Windows (RD-120).

**Uma linha cheia falsa (`link_falso`) é parada obrigatória** em qualquer parada, como na RD-232.

## Critério de pronto

- `link_falso` em 0 nos três projetos, e nenhuma cheia certa a menos fora da previsão aprovada.
- **Mudam só as 13 previstas;** as marcas mudam só com a aprovação do usuário.
- **As linhas cheias novas conferidas,** com 0 falsas; as sem alvo no mypy, conferidas no fonte.
- A segunda ordem, as divergências da C3 e a lista dos singletons trocados nos testes no relatório.
- O Healthchecks e o ray tracer sem nenhuma resposta diferente.
- O grafo e a edição dos três projetos iguais aos de hoje.
- O catálogo e o `delivery-v0.schema.json` sem mudança.
- Os quatro hashes da `.studio` original iguais.
- A linha de base gravada com a aprovação do usuário, e o portão APROVADO contra ela.
- `cargo test --workspace --locked`, as 10 baterias e o CI sem falha.

## O que o portão de precisão mede

**Contra a linha de base `f520fce7…`, com as marcas de hoje** [previsão da documentação; `parada-1.md`, seção 7]:

| Chamadas | Estrato | De | Para | O que é |
|---|---|---|---|---|
| PL-154, 157, 161, 164, 165, 168, 173 | E8, entre as 12 | `ambigua` | `correta` | `subscription_service.…` e `invoice_service.compute_order_checksum` |
| PL-151, 158, 167, 170, 172, 175 | E8, fora das 12 | `ambigua` | `correta` | `order_service.…` |

- **13 mudanças.** No Polar: `correta` de 46 para 59, `ambigua` de 26 para 13, cheias certas de 89 para 102.
- **Os artefatos, que não contam:** PL-152, 155, 156, 159 e 171 vão de `ambigua` a `correta` no recorte (o portão mostra **MUDOU**) e de `lacuna_acima_do_limite_projeto` a `correta` no inteiro; deixam de ser artefato. A PL-186 muda só no inteiro e continua artefato. Das 12 do E8, 7 contam hoje e mudam; as outras 5 são esses artefatos.
- **Com as marcas atualizadas** (P3): o Polar passa de 175 a 180 chamadas que contam, `correta` 64, `ambigua` 13; artefatos de 26 a 21.
- **No Healthchecks e no ray tracer:** nenhuma mudança (o Healthchecks tem 5 singletons e nenhuma chamada por eles; o ray tracer não tem Python).
- **As que não mudam** (RD-260 e o resto do 5f2): PL-174, 187, 056, 059 e 109.

## Riscos

- **A previsão é da árvore do CPython, não da regra.** A busca do método na previsão foi em profundidade, não a C3; a divergência só aparece com herança múltipla, e a P2 a lista.
- **A segunda ordem não foi prevista** chamada a chamada: pode mudar chamadas fora dos singletons (até 40 no inteiro, 2 no recorte). A amostra não tem nenhuma.
- **O ganho é grande** (5.809 linhas cheias novas no inteiro). Uma falsa entre elas é parada obrigatória; por isso a conferência uma a uma contra o mypy, e no fonte onde ele não diz.
- **O custo da carga:** o campo novo é lido de cada arquivo, como os fatos do 4b e do 5b. O `/api/calls` relê os fatos a cada pedido (o custo de hoje, `00-estado.md`, "Para acompanhar"); a P2 mede o tempo.
- **O Polar inteiro não passa pelo portão** (cerca de 2 GB; RD-230, RD-251): a medição do inteiro é pelo medidor fora do repositório, como no 5f2.

## Conferências do usuário

- P1: a previsão e o hash, antes de rodar; os testes da tabela do item 6.
- P2: a tabela de transição, as cheias novas, a segunda ordem, as divergências da C3, a lista dos singletons trocados nos testes e as marcas propostas.
- P3: o diff das marcas e o da linha de base, antes de gravar; os quatro hashes.
- Em todas as paradas: a RD-232 (a linha cheia falsa para); a RD-155 (nenhum selo de revisão muda; os 26 fatos continuam "fatos aprovados por agente"); a RD-243, item 4 (a raiz de cada run num clone com o `.git` do projeto); os quatro hashes da `.studio` original.
