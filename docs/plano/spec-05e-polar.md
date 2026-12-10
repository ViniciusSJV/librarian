# Spec do passo 5e: o servidor do Polar

**Estado:** validada pelo usuário em 09/12/2026 (RD-199 a RD-210); corrigida no passo 5e (RD-211 a RD-224).

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md), [spec-05d](spec-05d-endurecer-a-certeza.md) (a opção C ampla e o limite da RD-188, que este passo trata). Relatório [docs/reports/documentacao-5e/parada-1.md](../reports/documentacao-5e/parada-1.md): as medições (seções 2 a 9), as decisões (seção 10) e o recorte (seção 12). As saídas grandes e os scripts estão em `C:\Users\beatl\librarian-gabaritos\documentacao-5e\` (com `LEIAME.txt`).

## Objetivo

Pôr um terceiro projeto de teste, o servidor do Polar, diante da regra antes de o passo 6 guardar os vereditos como imutáveis (RD-187, RD-52). Ao mesmo tempo, corrigir os dois erros que o Polar mostrou na regra de "de fora":
- um módulo do próprio projeto que ficou fora das pastas analisadas sai lacuna, nunca linha cheia para fora (RD-188, RD-201);
- um pacote de fora com o nome de uma pasta do projeto não é tomado pelo arquivo do projeto (RD-202).

O Polar é medido pelo gabarito de tipos, como conferência. A verdade dele é do passo 5f (RD-208).

## RD que cumpre

RD-187 (o passo); RD-188, RD-189, RD-190 (as condições). O que a documentação 5e decidiu: RD-199 a RD-209 (as D1 a D10 da Parada 1 e o achado da seção 12).

## Dependências

Depende do 5d. Depois dele vem o 5f, a verdade do Polar (RD-208); depois do 5f, o segundo projeto Rust (RD-210); e só depois o 6, que depende dos dois.

## O projeto e o recorte (RD-199, RD-200)

- **O commit:** `d15f7e7beb7d6e825d39fc576b6a1983dde3031d` (github.com/polarsource/polar), só `server/`. É o que está em produção (tags `deployed/backend-production` e `deployed/backend-sandbox`), e o workflow "Server", que roda o mypy, passou nele (run `48366661972`). O clone esparso está em `C:\Users\beatl\librarian-gabaritos\polar\`.
- **O Python:** `requires-python = ">=3.14"` (`server/pyproject.toml`). A lista fixa dos builtins (RD-197, `PYTHON_BUILTINS`, `crates/librarian-ingest/src/resolve.rs:120-145`) é a do Python 3.13.18. Os nomes são os mesmos da documentação do 3.14.11, e a lista vale para o Polar. A comparação foi feita lendo a documentação. Com o Python 3.14 instalado (Parada 1), o inventário do módulo `builtins` é refeito como no 5d. **Feito no 5e com o Python 3.14.10**, o que já estava instalado (a divergência da 3.14.11 foi decisão do usuário): 153 nomes iguais e 7 a mais, deixados de fora de propósito (os cinco atributos de todo módulo, o `__build_class__` e o `_IncompleteInputError`), com o porquê escrito no código junto da lista (RD-197; `docs/reports/passo-05e/parada-1.md`, seção 1).
- **O recorte** (as `inputs` do projeto no studio): 15 pastas, sem os testes de `models`, `kit`, `worker`, `receipt` e `credit_note`.
  - Cobrança e assinaturas, cada uma com os testes: `polar/subscription`, `tests/subscription`, `polar/billing_entry`, `tests/billing_entry`, `polar/billing_interval`, `tests/billing_interval`, `polar/order`, `tests/order`, `polar/invoice`, `tests/invoice`.
  - O núcleo: `polar/models`, `polar/kit`, `polar/worker`.
  - As subclasses do `InvoiceGenerator`: `polar/receipt` e `polar/credit_note`.
- **O tamanho do recorte** com o código do 5d: 269 fontes, 17.136 chamadas, 17,3 s para gerar, `graph-v2.json` de 223 MB. O `loadGraph` do portão (`tools/precisao/lib.js:80`) lê em 0,7 s. Ficam fora o servidor inteiro (130.675 chamadas, 1,8 GB) e o recorte de produção (562 MB): o portão não lê grafo acima de cerca de 512 MB (`parada-1.md`, seções 3 e 12).

## Por que (as medições)

Da Parada 1 da documentação 5e [verificado, com um protótipo numa cópia e o medidor do 5d sobre runs novos]:

- **(1) O recorte faz "para fora" falso** (RD-188; `parada-1.md`, seções 4.3, 12.2 e 12.6). No recorte escolhido, 2.382 chamadas saem linha cheia para fora e, no Polar inteiro, saem linha cheia, tracejada ou lacuna. Por raiz do import: `tests.*` 1.692, `polar.*` 619, `polar_currency` 18. As outras 53 vêm do receptor: 48 `super().x(…)` de uma classe cuja base está fora do recorte, e 5 `self.x()` em mixins sem base.
- **(2) O "fim do caminho" toma pacote de fora** (`parada-1.md`, seção 4.2). Não achando o módulo, `module_file` aceita "a única fonte que termina assim" (`resolve.rs:1524-1526`) e não olha se o import é de fora.
  - No Polar inteiro: `import jwt` vira `polar/kit/jwt.py`, `import logfire` vira `polar/logfire.py`, e o `sqlalchemy` vira `polar/kit/extensions/sqlalchemy/__init__.py`.
  - Isso dá **11 linhas cheias falsas**: `jwt.decode`/`jwt.encode` ligados a `polar/kit/jwt.py:106` e `:49`, e `logfire.instrument_*` ligados a `polar/logfire.py:298` e `:316`. **Medido no 5e, são 14:** as 11 e mais 3 de `from operator import attrgetter`, que caía em `polar/kit/operator.py` (`polar/backoffice/tasks/endpoints.py:27`, `polar/backoffice/components/_datatable.py:222`, `_description_list.py:109`; `docs/reports/passo-05e/parada-1.md`, seção 6). Também dá cerca de 10,7 mil chamadas lacuna ou tracejada em vez de "para fora" (`sqlalchemy` 9.272, `fastapi` 1.001, `json` 236, `logfire` 111, `math` 44, `jwt` 25).
  - O `fastapi` cai no SDK gerado, `packages/sdk/src/polar_sdk/integrations/fastapi/__init__.py`, pelo mesmo recurso.
  - No recorte escolhido aparece também: 1.175 lacunas do `sqlalchemy` e a linha cheia falsa de `polar/kit/jwt.py:77`. O usuário conferiu no fonte (`polar/kit/jwt.py:6` `import jwt`, `:106` `async def decode`, `:77` `return jwt.decode(…)` sem `await`).
  - No Healthchecks, **15 chamadas** (medido no 5e; a documentação 5e contou só o nome importado e achou 1): todas de lacuna a "para fora", e certas. `signal` 9, `email` 4, `html` 1 (`hc/lib/html.py:76`, de `from html import unescape`) e `apprise` 1; nenhuma está nas fixtures (`docs/reports/passo-05e/parada-1.md`, seções 3 e 10). No ray tracer, nenhuma.
- **(3) O despacho numa análise parcial** (RD-209; `parada-1.md`, seções 12.3 e 12.6). A regra diz "uma implementação só" quando não vê as subclasses fora do recorte.
  - No recorte D sem `receipt` e `credit_note`, 3 linhas cheias eram falsas (`polar/invoice/generator.py:620`, `:658`, `:660`). Com os dois módulos, saem tracejadas, com as mesmas candidatas do Polar inteiro.
  - Ficam 26 linhas cheias para `RepositoryBase.update`/`create` que, no Polar inteiro, saem tracejadas, porque o `CustomerRepository` sobrescreve (`polar/customer/repository.py:85`) e está fora do recorte. Elas estão certas, mas por acaso.
- **(4) O custo das RD-189 e RD-190 no Polar** (RD-205; `parada-1.md`, seções 5 e 6):
  - RD-189: 2.544 chamadas encadeadas a partir de função de fora (3,0% da produção) ficam lacuna ou tracejada, nenhuma falsa.
  - RD-190: 1 linha cheia perdida em 130.675 (`polar/subscription/service.py:2678`), 0 homônimos que concordam no retorno.

## O que muda

1. **O módulo do projeto fora das pastas analisadas (RD-201).** A regra passa a saber que um módulo é do projeto por dois caminhos.
   - **R1:** a primeira parte do nome pontuado é a primeira parte de algum caminho analisado (`polar`, `tests`). A R1 só lê `self.paths`, que já existe.
   - **R2:** a primeira parte é uma das raízes dos pacotes do projeto que a pessoa declarou. A R2 pega `polar_currency` e `polar_sdk`, que não têm pasta analisada.

   Um módulo assim, sem o arquivo nas pastas analisadas, não é mais "de fora": a chamada sai lacuna `NO_CANDIDATE_IN_PROJECT`, com o detalhe "módulo do projeto fora das pastas analisadas" (`details.module_not_analysed`, com o nome pontuado do módulo; RD-20). Uma raiz que não se sabe do projeto continua decidida como hoje.

   **Onde, no Python** [leitura do código; `parada-1.md`, seção 12.8]. O resultado novo tem de chegar a todo lugar que hoje lê um import como "de fora":
   - o receptor módulo: `module`, `resolve.rs:1174-1187`;
   - o nome: `python_from`, `:2142-2151`; `python_alias`, `:2184-2190`;
   - o tipo escrito: `TypeAt::Outside`, `:945`;
   - o retorno: `ByReturn::Outside`, `:1338`, `:1394`;
   - **a base de classe:** `base`, `:1723-1741`, que hoje junta `Scoped::Nothing` e `Scoped::Outside` em `Base::Outside` (`:1730`). Uma base de módulo do projeto não analisado passa a `Base::Unknown`, e `chain_classes` dá `None` (`:1881`). Sem isso, as 48 `super().x(…)` continuam linha cheia para fora (`OutOfChain`, `:2475-2476`; `graph/v2.rs:506`);
   - a busca na cadeia: `Search::Outside`, `:1809`.

   As 5 dos mixins sem base (`polar/kit/repository/base.py:311`, `:315`, `:371`, `:375`, `:422`) não passam por import, e a R1 não as toca: ficam com o limite da RD-209.

   **No Rust,** a mesma pergunta vale para um `use` de outra crate do workspace que não foi analisada (`rust_module`, `resolve.rs:2380-2419`). A Parada 1 mede se há caso no ray tracer e diz se a R1 e a R2 entram no Rust neste passo ou ficam escritas como limite. A decisão leva em conta que o segundo projeto Rust (RD-210) traz um workspace com vários crates, onde um crate fora das pastas analisadas é o caso típico.

   **As raízes declaradas (R2)** ficam num campo novo, `package_roots`, das `Settings` (`crates/librarian-studio/src/store.rs:177-204`). O campo vai também para a configuração da edição (`Config`, `crates/librarian-ingest/src/lib.rs:74-80`), para a regra ler o mesmo que a edição: a regra lê a edição, não o disco.
   - O `Config` tem `deny_unknown_fields`. O campo novo é opcional e fica ausente quando vazio. Assim, as edições gravadas saem iguais byte a byte e **nenhuma fixture é regravada**: `crates/librarian-ingest/tests/fixtures/v1/` (o `v1_regression.rs` confere os bytes), `crates/librarian-studio/tests/evidence-v1/` e as fixtures do portão (`tools/precisao/fixtures/`, que não guardam configuração). A Parada 1 confere.
   - Os runs de hoje do Healthchecks e do ray tracer não têm o campo e ficam só com a R1.
   - Custo mecânico: 32 literais `Config { … }` nos testes de `librarian-ingest` ganham `package_roots: vec![]`, e o `Config` do `store.rs` leva as raízes das `Settings`; mais o literal das `Settings` no teste do `store.rs` e um `CallSyntax { … }` em `tests/calls.rs`. Nenhuma asserção muda por isso.
   - **Para o Polar,** as raízes vêm dos membros do workspace (`server/pyproject.toml:236-237`, `[tool.uv.workspace]`, `members = ["packages/*", "services/*"]`) e das pastas de `server/`. A lista fica no relatório da Parada 1.

   **O contrato não muda.** Um id próprio para o motivo (ex.: `MODULE_NOT_ANALYSED`) fica anotado para a versão nova do contrato (a lista `CatalogId` do v0 é fechada, RD-95, RD-74).

2. **O "fim do caminho" só para o que é do projeto (RD-202).** O recurso "a única fonte que termina assim" (`resolve.rs:1524-1526`) passa a valer em dois casos:
   - para uma raiz que a regra sabe ser do projeto (R1 ou R2, item 1);
   - para o layout `…/src/<módulo>/`, **com o módulo inteiro a partir do primeiro nome, logo depois do `src/`**. `src/fastapi/` vale; `packages/sdk/src/polar_sdk/integrations/fastapi/` não vale, porque `fastapi` não vem logo depois do `src/`.

   Fora disso, o import é de fora, como manda a RD-188. Os pacotes do workspace com layout `src/` continuam do projeto: `packages/currency/src/polar_currency/` e `packages/sdk/src/polar_sdk/`.

3. **Os testes:**
   - **A R1:** um import de um módulo cuja primeira parte é a de um caminho analisado, sem o arquivo, sai lacuna `NO_CANDIDATE_IN_PROJECT` com o detalhe. Três formas: nome simples, receptor módulo, e base de classe com `super().m()`.
   - **A R2:** uma raiz declarada sem pasta analisada sai lacuna. Sem a declaração, sai como hoje.
   - **O limite da RD-188 no 5d** (`crates/librarian-ingest/tests/certeza_5d.rs:341-347`, `fora/util.py` fora das `inputs`) continua `out:import`: `fora` não é a primeira parte de nenhum caminho analisado (`src`, `pkg`), e não foi declarado. O comentário do teste passa a citar a R2. Com `fora` declarado, um teste novo mostra a lacuna.
   - **A RD-202:**
     - um pacote de fora com o nome de um subpacote do projeto (`import jwt` com `pkg/kit/jwt.py`) sai para fora;
     - o layout `src/<módulo>/` continua do projeto;
     - o caso do SDK, `packages/sdk/src/polar_sdk/integrations/fastapi/__init__.py` com `import fastapi`, sai para fora.
   - **O despacho na análise parcial (RD-209):** um teste mostra o limite, sem consertá-lo. A subclasse que sobrescreve, fora das `inputs`, não aparece, e a chamada sai linha cheia.

4. **A linha cheia "type" do Python com a cadeia que não diz nada** (achado da Parada 1 do 5e, D1-2 e D2-1; `docs/reports/passo-05e/parada-1.md`, seção 5, e `parada-2.md`, seções 2 e 6.1). O `fits` do Python não confere a classe do alvo: o `owner_of` só conhece `impl` e `trait`, e um método do Python cabe em qualquer tipo. Com a cadeia de bases conhecida, quem restringe o alvo é o `left_by_chain` (o `Chain::Only` do `isinstance`, `polar/models/order_item.py:84`, fica linha cheia). Com a cadeia `Unknown`, a linha cheia "type" pelo `fits` só sai quando o alvo é:
   - da própria classe do receptor; ou
   - de um ancestral conhecido dela: uma classe do projeto que a linearização alcança antes de qualquer base de fora, numa linearização sem nenhuma base desconhecida (`Base::Unknown`: um módulo do projeto fora das pastas analisadas, pela R1 ou pela R2, ou uma base que a regra não nomeia). A base desconhecida pode herdar do mesmo ancestral e sobrescrever o método, e na ordem do Python ela vem antes dele.

   Senão, a chamada sai tracejada pela regra do nome (`unique`, `SINGLE_SAME_NAME_CANDIDATE`). Medido: o `polar/models/oauth2_token.py:84` (a base fora das pastas analisadas, o alvo de outra classe de mesmo nome) sai tracejada; os 17 `self._get_properties(…)` de `polar/benefit/strategies/*/service.py` (a classe-mãe do projeto, a avó `typing.Protocol`, de fora) ficam linha cheia; nada mais muda nos quatro conjuntos medidos. **A busca da cadeia, na mesma razão (D2-3):** com uma base desconhecida na linearização, o método que a busca acha só dá linha cheia se for da própria classe do receptor ou de uma base direta declarada antes da primeira base desconhecida; senão, a busca fica indecisa, e a chamada sai tracejada. Pela MRO do Python (C3), uma base direta declarada antes nunca fica atrás da desconhecida; um ancestral mais acima pode ficar, se a desconhecida herdar dele. Sem isso, a linearização, sem conhecer as bases da desconhecida, põe o ancestral à frente dela, e o losango saía linha cheia (como antes do 5e, com a base "de fora"). Medido: nenhuma chamada muda nos quatro conjuntos nem no Polar inteiro (`docs/reports/passo-05e/parada-2.md`, seção 14).

   Os testes: os dois casos do Polar; o losango (`C(A, U)`, `A(Y)` com `Y.m`, `U` num módulo do projeto fora das pastas analisadas: tracejada); e o controle (o mesmo `C(A, U)` com o método na própria `A`: linha cheia).

## O que não muda

- As fixtures e a verdade validada (RD-57, RD-21). O Polar não entra no portão neste passo (RD-208).
- O catálogo e o contrato: o motivo `NO_CANDIDATE_IN_PROJECT` já existe; o detalhe vai nos `details` (RD-201).
- As RD-189 e RD-190 (RD-205): o custo fica registrado (seção "O custo"). Os stubs (typeshed) continuam para depois do passo 8.
- Os perfis de framework (RD-27): nenhum perfil do FastAPI (RD-203).
- Os singletons de serviço (RD-204): a regra do nome, como hoje.
- O percurso, o visto, o guardar das ligações (passo 6).

## Os limites que ficam (escritos aqui e no código)

- **"De fora" é "não achado nas pastas analisadas" (RD-188), agora com a R1 e a R2.** Um módulo do projeto cuja raiz não é a de um caminho analisado nem foi declarada continua saindo linha cheia para fora, falsa. No recorte do Polar, com as raízes declaradas, nenhum caso conhecido.
- **O `Depends` e os decorators do framework, sem perfil (RD-203).**
  - Corrigida a RD-202, a chamada `Depends(…)` sai linha cheia para fora.
  - A injeção não aparece: o FastAPI chama `get_db_read_session` (`polar/subscription/endpoints.py:88`). Também não aparecem a função de rota sem chamador nem o ator chamado por texto (`enqueue_job("ator")`). Não há ligação nem lacuna: silêncio.
  - O grafo guarda a função citada como valor só como ocorrência ligada pelo nome. É um nó `name_reference` com arestas `name_candidate` (`crates/librarian-ingest/src/extractors/python.rs:811-816`; `crates/librarian-ingest/src/graph.rs:392-401`), mostrado no "quem usa" como uso pelo nome (`graph/uses.rs:51-52`, `:276-281`). Não há import, não se sabe quem recebe o valor, e nada é guardado quando o nome não tem declaração nas pastas analisadas (`parada-1.md`, seção 12.7).
  - O `DECORATOR_NOT_EVALUATED` está no catálogo e no contrato (`crates/librarian-core/src/catalog.rs:83`, `docs/plano/contrato/delivery-v0.schema.json:72`), mas nenhum código do núcleo o emite. O aviso e o de "função do projeto passada como valor a algo de fora" ficam para o passo 7 (PLANO).
- **Os singletons de serviço (RD-204).** `nome = XService()` no módulo, importado e usado como `x_service.m()`, cai na regra do nome: 5.137 chamadas no Polar inteiro, 16 linhas cheias, nenhuma falsa. É o maior buraco de alcance em código de empresa: o percurso do passo 7 para cedo. A leitura do tipo de uma variável de módulo atribuída uma vez por construtor de classe do projeto será decidida, antes ou depois do 6, com os números do estrato E8 validados no 5f (PLANO).
- **O despacho por herança numa análise parcial (RD-209).** Numa análise parcial, "uma implementação só" quer dizer "uma nas pastas analisadas", o limite irmão da RD-188.
  - A R1 e a R2 não resolvem, porque sabem que um módulo é do projeto, não quais classes há dentro dele.
  - No recorte do Polar: as 26 linhas cheias para `RepositoryBase.update`/`create` (seção "Por que", item 3) e as 5 dos mixins.
  - O aviso de "projeto analisado em parte" na entrega fica para o passo 7 (PLANO). No 5f, a chamada cuja resposta no recorte difere da do Polar inteiro é marcada artefato do recorte e não entra na verdade.
- **Os builtins do Python 3.14** (RD-199): a lista é a do 3.13.18, conferida contra a documentação do 3.14.11 e, na Parada 1, contra o módulo `builtins` do Python 3.14.10: 153 iguais e 7 a mais, deixados de fora de propósito. Uma chamada a um dos 7 que nenhum escopo liga fica lacuna.
- **Um `use` de outra crate do workspace, no Rust** (RD-201, RD-210): o `rust_module` só conhece a crate do caminho e, de um binário, a lib do mesmo pacote. Um `use librarian_core::…` é "de fora" mesmo com a crate analisada: no workspace do próprio Librarian, **48 chamadas saem linha cheia para fora, falsas** (`docs/reports/passo-05e/parada-1.md`, seção 8). A R1 e a R2 não entram no Rust neste passo; o limite fica escrito no código e é o primeiro item do passo do segundo projeto Rust, que liga o nome de cada crate à pasta dela.

## O custo (registrado, RD-205)

- **RD-189:** 2.544 chamadas encadeadas a partir de função de fora ficam lacuna ou tracejada, nenhuma falsa (`parada-1.md`, seção 5). A forma mais comum é `select(…).where(…)`, 735 chamadas.
- **RD-190:** 1 linha cheia perdida (`polar/subscription/service.py:2678`); 0 homônimos que concordam no retorno (`parada-1.md`, seção 6). A dependência registrada e os homônimos que concordam no retorno não reabrem.

## A régua de tipos do Polar (RD-206)

- O mypy pelo `tools/precisao/gabarito/tipos_py.py` (a régua de hoje, RD-66), com a configuração do Polar (`server/pyproject.toml:184-192`, o plugin `pydantic.mypy`), **sobre o Polar inteiro** (`server/`, com as dependências do `venv-polar`), para os tipos que vêm de fora do recorte serem os de verdade, **e comparado só nas chamadas do recorte**. O resultado é o alvo de cada chamada do recorte, não só o da amostra.
- **O ambiente:** Python 3.14, `uv` e `uv sync --locked`, em `C:\Users\beatl\librarian-gabaritos\venv-polar\`, fora do repositório. É instalado no começo da Parada 1, **com a autorização do usuário**, como o `venv-hc`.
- Se o `uv sync` falhar no Windows, a sessão para. A G2 (o scip-python no WSL) pede autorização nova.
- A execução (a suíte pede Postgres e Redis) fica de fora.
- O gabarito é uma conferência no 5e: não reprova. Ele dá dois números:
  - **as discordâncias das linhas cheias:** cada linha cheia do recorte em que o mypy dá outro alvo, com `ARQUIVO:linha`;
  - **o alcance perdido:** as tracejadas e as lacunas do recorte em que o mypy dá um alvo só, por estrato (E1 a E11) e por motivo, com exemplos em `ARQUIVO:linha`. É esse número, no E8, que decide se a leitura dos singletons de serviço vem antes ou depois do 6 (RD-204).

## A amostra para o 5f (RD-207, RD-209)

- **Os 11 estratos** da seção 9 de `parada-1.md`: E1 a E11, inclusive a injeção, o despacho, os singletons e repositórios e as encadeadas da RD-189. Cerca de 200 chamadas, sorteadas pela ocorrência (`occKey`, RD-119) com a semente **`20261210`**, registrada no relatório, sobre o recorte (RD-200).
- Cada chamada vai com a resposta do Librarian, a do gabarito de tipos e a do Polar inteiro (o mesmo arquivo, os mesmos bytes, o mesmo commit, pelo medidor da documentação 5e sobre a edição). **O Polar inteiro é gerado de novo com o código do 5e**; os runs da documentação 5e, com o código do 5d, não servem para a marca. A resposta do inteiro serve à marca de artefato do recorte da RD-209, no 5f.
- O 5e sorteia e entrega a amostra. A validação é do 5f (RD-208).
- **O sorteio vem depois das mudanças de código do 5e**, sobre o binário e o recorte finais: a amostra é sorteada da população que o código novo responde. A comparação com o Polar inteiro, que marca os artefatos do recorte (RD-209), também roda com o código novo, sobre o Polar inteiro gerado de novo com o binário final.

## Paradas da sessão de implementação

- **Parada 1 (o ambiente e a previsão):**
  - **a instalação do `venv-polar`** (RD-206), com a autorização do usuário; se o `uv sync --locked` falhar, pare. Com o Python 3.14, o inventário do módulo `builtins` contra `PYTHON_BUILTINS` (RD-199). **Se der diferente, pare:** mudar a lista mexe na RD-197 e é decisão do usuário;
  - as mudanças 1 e 2 numa cópia, medidas na população dos três projetos (Healthchecks, ray tracer, o recorte do Polar) contra o código de hoje, com a lista de cada chamada que muda, por mudança. No Polar, a conta da seção 12.6 refeita: das 2.382 "para fora" falsas, quantas viram lacuna, por raiz e por forma (as 48 `super()`);
  - a lista das raízes declaradas do Polar (R2); a conferência de que nenhuma fixture muda; a decisão do Rust (item 1);
  - a previsão do portão, `tools/precisao/previsao-passo-05e.json`, se alguma categoria mudar no Healthchecks ou no ray tracer (o caso do `html` não está nas fixtures), com a R1 até a base de classe (`resolve.rs:1730`) medida à parte;
  - o gabarito de tipos (o mypy sobre o Polar inteiro, comparado nas chamadas do recorte), com o código de hoje e com as mudanças: as discordâncias das linhas cheias e o alcance perdido, por estrato e por motivo.

  Pare para o usuário validar.
- **Parada 2 (o código):** a regra, os testes, o portão com `--previsao` (se houver), as baterias de tela, o gabarito de tipos (o mypy sobre o Polar inteiro, comparado no recorte, com o alcance perdido); **depois das mudanças, sobre o binário e o recorte finais**, a amostra sorteada para o 5f e a comparação com o Polar inteiro (RD-209); o relatório comparando o medido com o previsto e o que mudou em cada crate (RD-91). Pare antes do commit. A linha de base só é regravada no fechamento, com a aprovação do usuário.

## Critério de pronto

- No recorte do Polar, as chamadas a um módulo do projeto com raiz conhecida (R1 ou R2), as 1.692 `tests.*`, as 619 `polar.*`, as 18 `polar_currency` e as 48 `super()`: nenhuma delas sai linha cheia, nem para fora nem para o projeto; saem lacuna `NO_CANDIDATE_IN_PROJECT`, com o detalhe, ou tracejada pela regra do nome. **Das 48 `super()`, 44 saem assim; as 4 cujo pai é de fato de fora** (o `APIRoute` do `fastapi`: `polar/kit/routing.py:20`, `:59`, `:99`; `polar/kit/versioning.py:527`) **continuam "para fora", certas**, no recorte (`docs/reports/passo-05e/parada-1.md`, seção 4). No Polar inteiro, gerado de novo com o código do 5e, as 4 saem lacuna `ABOVE_CANDIDATE_LIMIT` (880 `__init__` no projeto), como já saíam antes do 5e: o limite de candidatas decide antes da cadeia (`docs/reports/passo-05e/parada-2.md`, seção 6).
- Nenhuma linha cheia pelo "fim do caminho" para um import de fora: as 14 do Polar inteiro (as 11 e as 3 do `operator`) e a de `polar/kit/jwt.py:77` somem; `sqlalchemy`, `fastapi`, `json`, `math`, `jwt` e `logfire` saem para fora; o `hc/lib/html.py:76` também.
- Os testes do item 3 de "O que muda", inclusive os dos limites.
- O `venv-polar` instalado; o inventário dos builtins feito, igual à lista (ou a decisão do usuário, se diferente); o gabarito de tipos sobre o Polar inteiro, comparado no recorte, com cada discordância das linhas cheias listada e o alcance perdido (as tracejadas e as lacunas em que o mypy dá um alvo só) contado por estrato e por motivo, com exemplos.
- A amostra sorteada, com a semente no relatório.
- O portão aprova (com a previsão, se houver); `cargo test --workspace --locked` passa; as baterias passam ou a mudança delas está explicada.
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

O portão continua com o Healthchecks e o ray tracer (RD-208). A mudança na regra passa por ele. Se alguma categoria mudar, roda com `--previsao`, e toda mudança fora da previsão reprova.

Previsão da documentação 5e [leitura]: nenhuma mudança de categoria nos dois projetos. A previsão cobre as três partes da mudança: a R1 e a R2 no import, **a R1 até a base de classe** (o `super()`, `resolve.rs:1730`) e o "fim do caminho" da RD-202.
- O `hc/lib/html.py:76` (RD-202) não está nas fixtures.
- A R1 só age onde a primeira parte do import é a de um caminho analisado e o arquivo não está nas pastas analisadas. Nos dois projetos de hoje, as pastas analisadas são as do projeto inteiro.

A Parada 1 refaz a previsão sobre o código de verdade. O Polar entra no portão no 5f (RD-208).

**O resultado do 5e:** a previsão foi confirmada. O portão aprovou contra a linha de base do 5d, sem `--previsao` e sem nenhuma chamada da amostra mudando de categoria (as 15 mudanças do Healthchecks não estão nas fixtures). A linha de base não é regravada (RD-223). Fontes finais `184761be…`, 245 arquivos (`docs/reports/passo-05e/parada-2.md`, seção 14.4).

## Riscos

- **O `uv sync` no Windows com o Python 3.14:** algum pacote sem roda para o Windows. Os marcadores do `uv.lock` já tiram o `uvloop` no `win32` (`uv.lock:4670`). Se falhar, a sessão para (RD-206).
- **O inventário dos builtins do 3.14 diferente da lista do 3.13.18:** a sessão para na Parada 1; mudar `PYTHON_BUILTINS` mexe na RD-197 e é decisão do usuário (RD-199).
- **A R1 ampla demais:** um pacote de fora com o nome de uma pasta de primeiro nível do projeto vira lacuna. É o lado seguro (RD-188).
- **O campo novo no `Config` e o `deny_unknown_fields`:** uma edição nova com o campo não é lida por um binário antigo. Os runs antigos, sem o campo, continuam lidos.
- **As baterias de tela:** a lista "para fora" e os motivos `NO_CANDIDATE_IN_PROJECT` podem mudar no Healthchecks (o caso do `html`). As baterias que contam esses motivos podem mudar.
- **O porte do Polar inteiro** fica para os passos 6 e 7 (00-estado, "Para acompanhar").

## Conferências do usuário

- A instalação do `venv-polar` (a autorização, antes) e a lista das raízes declaradas.
- A previsão e a lista das mudanças (Parada 1), inclusive as 48 `super()` e o caso do SDK.
- As discordâncias entre as linhas cheias do recorte e o mypy.
- O alcance perdido por estrato e por motivo, em especial o E8, para a decisão dos singletons de serviço antes ou depois do 6 (RD-204).
- A amostra sorteada para o 5f.
