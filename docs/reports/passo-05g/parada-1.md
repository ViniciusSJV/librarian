# Passo 5g, Parada 1: a previsão e a regra

**Data:** 21/12/2026. **Estado:** validada pelo usuário em 21/12/2026, com o ajuste da seção 16. **Spec:** [spec-05g-singletons.md](../../plano/spec-05g-singletons.md) (validada em 21/12/2026). **RD:** 252 a 261; também 232 e 243.

**Escopo desta parada:** a previsão escrita antes de mexer em `crates/`, os fatos do módulo, a regra do singleton, o detalhe `module_not_read` e os testes da tabela do item 6 da spec. **Não** rodei o portão de precisão, não gerei run dos três projetos e não medi o Polar: isso é da P2. Nada de linha de base, fixtures, marcas, `.studio` original, catálogo, `delivery-v0.schema.json` ou congelado. Sem commit.

Legenda: **[verificado]** foi lido no código ou executado; **[leitura]** é interpretação minha.

## Resumo

- **A previsão** está em [tools/precisao/previsao-passo-05g-p1.json](../../../tools/precisao/previsao-passo-05g-p1.json): sha256 `367db4c146be50c704c0fdbad93a24c9753e321d82c800d37f969a3665a5010e`, gravada em 21/12/2026 às 14:46:19 (-03:00), antes da primeira edição em `crates/`. As 13 do Polar, de `ambigua` a `correta`; nada no Healthchecks nem no ray tracer.
- **Os fatos** ficam nos `CallFacts`, lidos na carga, fora do grafo: três campos novos (`singletons`, `attribute_writes`, `unread`). Sem perfil novo; o grafo e a edição não mudam.
- **A regra** é um passo novo no `python_receiver`, entre o `python_class` e o `receiver_class`: linha cheia `type`, exata (sem despacho), pela C3; com a construção que muda, o despacho de hoje.
- **O `module_not_read`** sai na lacuna `NO_CANDIDATE_IN_PROJECT` quando o arquivo do módulo existe nas pastas analisadas mas não foi lido.
- **Os testes:** 30 em `crates/librarian-ingest/tests/singletons_5g.rs` (23, mais 6 da revisão e 1 da seção 16). Com a regra desligada, falham 26 dos 30 (os 4 que passam são os esperados). Cada guarda desligada derruba o seu teste, também o A e o B da revisão.
- **Um teste antigo mudou**, pela RD-257: `src/extractors/tradutor/tests.rs:179-180`.
- **`cargo test --workspace --locked`:** saída 0; 612 passam (582 + 30), 0 falham, 1 ignorado (seção 16).
- **Nenhuma linha cheia falsa** fica nos testes. Os casos (a) e (b) do pedido, que dariam uma cheia falsa, a regra recusa. **A revisão achou duas, ambas corrigidas no passo:** o nome da classe ligado mais de uma vez ou sob condição (o ajuste A, RD-270) e a escrita em `consumidor.s` com três reexportações (o ajuste B). Seção 15.
- **8 perguntas** no fim, todas decididas na revisão: (a), RD-262 a RD-269; e o ajuste A, RD-270.

## 1. O ponto de partida [verificado]

| O quê | Esperado | Achado |
|---|---|---|
| HEAD | `c9cc009` | `c9cc009` |
| `git status` | só `docs/reports/documentacao-5g/parada-2.md` (a seção 12, o CI run 127) | só ele (`+8` linhas); deixado como estava |
| Fontes (`sourceHash`, `tools/precisao/lib.js:224`) | `4c04ae7b…`, 249 arquivos | `4c04ae7b36d6005c492c8d9c6d04408e8f8796cec1bab87fc39794e60e3494ca`, 249 |
| Linha de base | `f520fce7…` | `f520fce74e8122aaf7be60e89d43bce6b4479461b82c39cabb9291606e4e4d8d` |
| `.studio` original, Healthchecks | `cbf718d99cc6…` | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` (933 arquivos) |
| ray tracer | `44c30cc5b50d…` | `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` (43) |
| `polar-d2` | `77d5301bfc83…` | `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` (266) |
| `facts.jsonl` | `57a5546d7f89…` | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` |

Os três hashes de projeto saem do `hashProject` do `lib.js`; o do `facts.jsonl`, por `sha256sum .studio/projects/healthchecks/facts.jsonl`.

**As linhas citadas pela spec,** conferidas no HEAD (`git show HEAD:…`), antes de qualquer edição: todas batem.
- `resolve.rs`: `CallFacts` em `:45-103`; `module` em `:1188`, com o `return None` em `:1216-1218`; `bound` em `:1234`; `python_class` em `:1251`; `by_return` em `:1346`; `class_in_module` em `:1496`; `module_not_analysed` em `:1599`, com a condição em `:1611`; o `exact` em `:1742-1743`; `construction_changed` em `:1786`; `mro` em `:1817-1820`; o despacho em `:2002`; `left_by_chain` em `:2113`; `Chain::Methods` em `:2650-2652`.
- `graph/v2.rs`: `:513-514`, `:522`, `:525-527` e o detalhe em `:671-672`.
- `extractors/python.rs`: o `call_facts` em `:186-215`. `lib.rs`: o `FileFacts` em `:590-593`.
- `extractors/tradutor.rs`: as recusas em `:139` (o default de parâmetro de tipo) e `:263` (a t-string). `python_types.rs`: `:273` e `:456`.


## 2. A previsão [verificado]

- **Conferido antes** na linha de base (`projetos.polar.amostra`): as 13 estão como `ambigua`, todas do estrato E8. As 6 de `fora_do_portao` estão em `projetos.polar.artefatos`: PL-152, 155, 156, 159 e 171 com `recorte: ambigua`, `inteiro: lacuna_acima_do_limite_projeto`; PL-186 com `recorte: sem_candidato`, `inteiro: ambigua`.
- **O arquivo:** [tools/precisao/previsao-passo-05g-p1.json](../../../tools/precisao/previsao-passo-05g-p1.json), no formato do `previsao-passo-05f2-p3.json` (`hc`, `rt`, `polar`, `fora_do_portao`).
  - `polar`: as 13, todas para `correta`. É o novo valor de cada uma, como o portão lê (`tools/precisao/portao.js:415-418`).
  - `fora_do_portao`: os 5 artefatos que deixam de ser, a PL-186, as que não mudam (PL-174, 187, 056, 059, 109) e a frase do Healthchecks e do ray tracer.
- **sha256:** `367db4c146be50c704c0fdbad93a24c9753e321d82c800d37f969a3665a5010e`.
- **Gravado em:** 21/12/2026, 14:46:19 -0300. A primeira edição em `crates/` veio depois (o ajudante `test_place` em `extractors/mod.rs`).
- **A cópia:** `C:\Users\beatl\librarian-gabaritos\passo-05g\previsao\previsao-passo-05g-p1.json`, com o hash e a hora em `previsao-passo-05g-p1.json.sha256`. Os dois sha256 são iguais.
- **Não mexi mais no arquivo.** O hash conferido de novo no fim está na seção 12.

## 3. Os fatos do módulo e onde ficam [verificado]

Três campos novos nos `CallFacts` (`crates/librarian-ingest/src/resolve.rs:103-116`), lidos na carga pelo `FileFacts` (`lib.rs:590-593`), como os fatos do 4b e do 5b. Não entram no grafo nem na edição, e não há perfil novo.

### 3.1 `singletons` (RD-252)

- **O que é:** o nome → (a classe como está escrita, onde começa a ligação). `resolve.rs:108`.
- **Onde é montado:** no `call_facts` do extrator de Python (`extractors/python.rs:209-237`).
  - Lê só as instruções do corpo do módulo, sem descer em `if`, `try` ou outro bloco: `nome = Chamada(...)`, com um alvo só e um `Name`. A chamada é `C(...)` ou `m.C(...)` (`Scopes::dotted`), com ou sem argumentos.
  - Fica só o nome cuja **única** ligação no escopo do módulo é essa (`python.rs:225-237`). O escopo do módulo já junta todas as ligações: atribuição, import, `def`, `class`, `for`, `with`, `del`, `except`, o `:=`, e o `global` de uma função (o `leave`, `python.rs:360`, move a ligação para o módulo). E essa ligação não pode ser condicional nem estar sob `TYPE_CHECKING`.
  - Fica de fora o nome com um `from x import *` do módulo entre a ligação do nome da classe (a cabeça, em `m.C`) e o singleton (`python.rs:232-235`; RD-263 e RD-270, seção 16).
  - Fica de fora o nome com um `from x import *` do módulo **depois** da ligação (`python.rs:229`; a posição vem do `visit_stmt_import_from`, `python.rs:566-571`).
  - O fato não diz se a classe é do projeto: isso é da regra.
- **Para todos os perfis de Python.** Ao abrir uma edição antiga, a regra também vale (como as do 5d e do 5e). Conferido pelo teste `an_older_edition_says_module_not_read_and_reads_the_singletons`, com o perfil v11.

### 3.2 `attribute_writes` (RD-253): o fato da guarda do "final"

**A spec não diz onde esse fato fica. Escolhi o menor caminho:** mais um campo nos mesmos `CallFacts`, montado pelo mesmo visitante que já lia o `setattr` (`Reads`, `python.rs:756-836`), e lido na carga, fora do grafo.

- **O que é:** cada escrita num atributo de um nome pontuado, em qualquer profundidade do arquivo (função, classe, módulo): (a base como está escrita, o atributo, onde começa). `resolve.rs:113`.
- **As formas** (`python.rs:766-778`, `:797-800`, `:807-827`):
  - `a.n = …`, também dentro de tupla, lista ou alvo com `*`;
  - `a.n += …`;
  - `a.n: T = …`, só com valor;
  - `del a.n`;
  - `setattr(a, "n", …)` e `delattr(a, "n")`, com o texto literal.
- **O arquivo não diz se `a` é um módulo.** Quem decide é a regra (`rebound`, `resolve.rs:1963-1995`), e só para os arquivos de produção:
  1. o `a` pelo escopo do ponto da escrita (`bound`, `resolve.rs:1252`): um `import` com ou sem `as`, `import a.b.c`, `from p import mod`, no módulo ou na função;
  2. o arquivo do módulo pelo `module_file`. Fica de fora a escrita no próprio arquivo do singleton (a spec diz "de fora do módulo");
  3. a escrita no nome de qualquer arquivo que o importa (um módulo que usa o singleton, ou um `__init__.py` que o reexporta) marca também o nome de onde ele vem, seguindo o import até o singleton: o import, até 3 reexportações e o singleton, o mesmo alcance da regra (o laço `0..5`, ajuste B da seção 15).
- **Produção** é o que a marca de teste da RD-16 não marca pelo lugar. O critério saiu do `mark_tests` para um ajudante, `test_place` (`extractors/mod.rs:97-103`), usado nos dois lugares sem mudar o `mark_tests`.
- **O conjunto é calculado uma vez por resolvedor,** na primeira chamada que chega a um singleton (`OnceCell`, `resolve.rs:590`). O custo está na seção 11.

### 3.3 `unread` (RD-257)

- **O que é:** o arquivo não foi lido: não é UTF-8, tem erro de sintaxe, ou o tradutor o recusa. `resolve.rs:116`; `python.rs:187-190`.
- **Por que precisa:** o arquivo não lido continua sendo nó `source` do grafo (`graph.rs:105-107`), e por isso o `module_file` o acha. Antes, os fatos dele vinham vazios, iguais aos de um arquivo vazio; agora vêm com `unread: true`.

### 3.4 A definição comparada com os scripts da previsão

Os scripts são `documentacao-5g\scripts\singletons.py` e `atribuicoes.py`; usei-os só para leitura. Onde divergem da spec, vale a spec.

| # | Forma | `singletons.py` / `atribuicoes.py` | A regra | Efeito previsto |
|---|---|---|---|---|
| 1 | `s: T = C()` (anotado) | conta como singleton limpo (`'anotada'`, `singletons.py:385-391`) | **fica de fora**: o fato só lê `Assign` | 0 casos nos três projetos (`parada-1.md`, seção 4). **Pergunta 1** |
| 2 | `from x import *` no módulo do singleton, **depois** da ligação | o singleton continua limpo (o `*` vai na chave `'*'`, não no nome; `singletons.py:121-124`, `:401-402`) | **fica de fora** | só 2 `import *` no Polar inteiro, ambos em testes (`tests/e2e/conftest.py`, `tests/fixtures/__init__.py`), por `grep '^\s*from .* import \*'` (não pega o `import *` depois de `;`). **Pergunta 2** |
| 3 | A chegada por `from m import *` no arquivo que chama | segue o `*` (`how='star'`, `singletons.py:526-533`) | não segue: o escopo de hoje não lê o `*` (`python_name`, `resolve.rs:2441`, dá `Undecided`), e a spec diz "as formas que o escopo já lê" | 0 chamadas no Polar (`polar-chamadas.jsonl`: nenhuma com `how='star'`) |
| 4 | O nome no arquivo que chama (o import), ligado mais de uma vez ou sob condição | usa a **última** ligação (`bs[-1]`, `singletons.py:514-520`) | exige **uma** ligação, sem condição e fora de `TYPE_CHECKING` (`only_binding`, `resolve.rs:1856-1883`) | é o caso (a) do pedido (seção 7). Quantas das 854/5.809 caem por isso, a P2 conta |
| 5 | A reexportação | usa a última ligação do `__init__.py` | exige uma ligação, sem condição, e um módulo sem `import *` (`singleton_in_module`, `resolve.rs:1942-1956`) | é o caso (b) do pedido. 0 reexportações no Polar (`hops` 0 em todas) |
| 6 | `mod.nome.m()` | só `h.n.m()`, com `h` ligado por `import x as h` ou `from p import mod`; recusa `import a.b` sem `as` (`singletons.py:544-546`) | qualquer profundidade: `app.svc.s.g()` com `import app.svc` (teste `every_form_the_scope_reads_gives_the_full_link`) | pode dar **mais** cheias que a previsão; a P2 as lista contra o mypy |
| 7 | A busca do método | em profundidade (`mro_dfs`, `singletons.py:303-317`) | a C3 (`search`, `resolve.rs:2140`) | só com herança múltipla; a P2 lista (RD-253) |
| 8 | O método achado, mas um atributo de mesmo nome gravado por `self.f = …`, ou a classe com base desconhecida antes dele | conta (`find_method`: só `names` e `__getattr__`) | **depende de onde o método está** (corrigido na revisão): quando o método vem de um ancestral, o `search` dá `Undecided` se alguma classe da linearização grava `self.f = …` (`resolve.rs:2160-2162`), e a regra só vale com `Search::Found` (`resolve.rs:1849`). **Quando o método é da própria classe, o `search` o devolve logo** (`resolve.rs:2141-2145`), sem olhar se a classe grava `self.f = …` ou religa `f` no corpo, como o script | menos cheias que a previsão só no caso do ancestral; o caso do método próprio a P2 conta (seção 11) |
| 9 | A construção que muda | marca só pela própria classe (`keywords`, decorador, `__new__`) | o `construction_changed` olha a linearização toda (`resolve.rs:2036-2042`) | mais despachos, se uma base do projeto tiver `__new__` ou metaclasse |
| 10 | A guarda: `delattr(mod, "n")` | conta | conta (a spec cita `del mod.nome`; o `delattr` é o mesmo) | 0 casos (`parada-2.md`, seção 2.2). **Pergunta 8** |
| 11 | A guarda: a troca de um método no objeto (`s.m = …`, o tipo B) | conta, à parte | **não** entra na guarda: a spec lista só as formas do tipo A | 0 casos em produção (`parada-2.md`, seção 2.2). **Pergunta 5** |
| 12 | A guarda: quais arquivos | todo `.py` do `git ls-files` da raiz | só os arquivos das pastas analisadas e lidos (os `source` do grafo) | é o primeiro limite da seção 10 |
| 13 | A guarda: como `mod` chega | a última ligação no escopo (`resolve_head`) | o `bound` de hoje (`resolve.rs:1252`): o escopo mais interno, a variável local antes, o último import | o mesmo efeito, **inclusive no ponto cego** (conferido na revisão): o `mod` que chega por reexportação (`from pkg import mod`, com o `pkg/__init__.py` importando `mod` de outro lugar) não tem arquivo em `pkg.mod`, e nenhum dos dois vê a escrita (o `rebound` pelo `module_file`; o script pelo `mod in modfile`, `atribuicoes.py:73-78`). Seção 10, limite 6 |

## 4. A regra [verificado]

**Onde:** em `python_receiver` (`resolve.rs:1776-1798`), depois do `python_class` e antes do `receiver_class`. A spec dizia "no `python_class`, antes do `receiver_class`". Pus o passo no `python_receiver` por dois motivos [leitura]:
- O `exact` é decidido ali (`resolve.rs:1795-1796`).
- O `python_class` também alimenta o `type_rules_out` da 2.3a (`resolve.rs:1167`). Por ali, o singleton descartaria candidatas mesmo quando o método não é achado (a base de fora, RD-261), e isso mudaria o "como hoje".

A ordem que a spec pede, antes do nome de classe, continua.

**O passo** (`singleton_class`, `resolve.rs:1808-1850`):
1. O receptor escrito é um nome ou um caminho de nomes.
2. **Um nome** (`only_binding`, `resolve.rs:1856-1883`): o escopo mais interno que liga o nome no ponto da chamada decide, como o `python_name` anda. Uma variável local esconde (`Bound::Local` fora do módulo → nada). Essa ligação tem de ser única, sem condição, fora de `TYPE_CHECKING`, e, no nível do módulo, antes da chamada.
   - `Bound::Local` no módulo: o próprio arquivo do singleton (`facts.singletons`).
   - `Bound::Import(From(p, n))`: `from p import n [as h]`, no módulo ou na função (`singleton_from`, `resolve.rs:1932-1938`). Um `p.n` que é submódulo não é singleton. Recusa se o módulo que chama tem `import *` e o import está no módulo.
3. **Um caminho** `a.b.nome`: o `a` por `only_binding`, que tem de ser um import (`import a.b`, `import a.b as m`, `from p import mod`); o módulo pelo `module_file`; o nome nele (`singleton_in_module`, `resolve.rs:1942-1956`).
4. **A reexportação:** `singleton_in_module` segue um `from .. import` que liga o nome uma vez, até 3 saltos, como o `class_in_module` (`resolve.rs:1496-1521` no HEAD).
5. **A classe:** pelo escopo do módulo do singleton, no ponto da ligação: `class_named(file, at, texto, …)` (`resolve.rs:1844`), o mesmo caminho do tipo escrito. Tem de ser uma `class` do grafo, isto é, do projeto. **Antes dele, pela revisão (RD-270):** o nome da classe, ou a cabeça em `m.C`, tem de ter uma ligação só no módulo do singleton, e o mesmo em cada salto de reexportação (`class_bound_once`, `resolve.rs:1840-1843` e `:1885-1929`), porque o `class_named` fica com o último import (seção 15).
6. **A guarda do "final"** (`resolve.rs:1845-1847`): o nome não pode estar no `rebound()`.
7. **O método achado:** só com `Search::Found` (`resolve.rs:1849`). Sem ele (uma base de fora antes, RD-261; um nome ligado a outra coisa; nenhum), o passo devolve `None`, e vale o de hoje.

**A certeza:** `PyReceiver { exact: !construction_changed(class), .. }` (`resolve.rs:1789-1790`). Com o `exact`, o `chain` dá `Chain::Methods(found)` sem despacho (`resolve.rs:2257`), e daí `Resolution::Linked(How::Type, …)` (`resolve.rs:2853-2855`): linha cheia, base `type`, quando há uma `def` só (`graph/v2.rs:513-514`). Com várias `def` (as `@overload`), é tracejada, ou lacuna acima do limite (`graph/v2.rs:522`, `:525-527`), como a spec escreve nos limites.

**Acima do limite:** o `Chain::Methods` vem antes do limite (`resolve.rs:2853`). Por isso a classe do singleton decide também ali, sem regra própria (RD-255).

**O `type_rule`:** a resposta pelo singleton leva `type_rule: "singleton"` no `/api/calls` (`resolve.rs:1504-1507`). É texto livre, fora do contrato. **Quem o lê hoje** (por `grep -rn type_rule` em `tools/` e `docs/`, nos `.js` e `.html`; não pega leitura por nome montado em execução; conferido na revisão):
- `tools/precisao/estrato-unique.js:61` lê o `type_rule` do **nó `receiver_type` do grafo** (`G.g.nodes[id].type_rule`), não o da resposta do `/api/calls`. O grafo não muda neste passo, e o valor `"singleton"` nunca chega a ele.
- `tools/precisao/gabarito/librarian.js:93` copia o `type_rule` da resposta para o `resposta` de cada chamada.
- `tools/precisao/gabarito/medir.js:169` põe em `provavel_pelo_tipo` toda resposta `type`, seja qual for o `type_rule`, e a `receiver` só quando tem `type_rule`. A resposta pelo singleton é sempre `type`: cai no mesmo grupo com ou sem o valor novo.
- `tools/precisao/gabarito/medir.js:413` (a spec-02 cita `:402`; a linha andou): `!o.resposta.type_rule` só no teste da FM-2, que exige `resolution === 'unique'`. A resposta pelo singleton não é `unique`.
- Scripts e telas antigos em `docs/reports/fase-2/dados/` (inclusive `tela-24b.js`, `tela-24c.js`, `tela-24d0.js`) comparam valores antigos (`"class"`, `"property"`, `"super"`…), em projetos que não têm singleton.

**O valor `"singleton"` não muda nada neles** [leitura, pelas linhas acima]. **Pergunta 4, decidida: (a), RD-265.**

**Nenhuma outra regra:** a `@overload` (RD-256), o `from_session` (RD-260) e a base de fora (RD-261) ficam como hoje. A segunda ordem (RD-190) vem como consequência: o `binding_targets` (`resolve.rs:1419`) aceita a nova linha cheia como qualquer outra.

## 5. O `module_not_read` (RD-257) [verificado]

- **Onde:** `module_not_read` (`resolve.rs:1640-1660`); o detalhe em `graph/v2.rs:673-676`, num `else if` depois do `module_not_analysed`. O módulo sem arquivo continua com o `module_not_analysed`, igual.
- **Como:** o módulo pelo import da cabeça do receptor (ou do nome chamado):
  - `from p import n`: o submódulo `p.n` se tiver arquivo, senão `p`;
  - `import a.b`, chamado como `a.b.f()`: `a.b` se tiver arquivo, senão `a`.
  - Se esse arquivo tem `unread: true`, sai o detalhe, com o nome pontuado (como o irmão).
- **Os dois motivos testados** em `a_gap_to_a_module_whose_file_was_not_read_says_so`: a t-string (recusa do tradutor) e `def z(:` (erro de sintaxe). O teste também confere o `module_not_analysed` de um módulo sem arquivo e a lacuna sem detalhe de um módulo lido.
- **O contrato e o catálogo não mudam:** o detalhe vai no `details`, objeto livre.

**Ao abrir uma edição antiga com arquivos não lidos, como a `polar-d2` guardada (perfil v11, 7 arquivos):**
- Os fatos de cada arquivo são lidos na carga pelo extrator do perfil da própria edição (`lib.rs:584-593`). Os 7 arquivos que o `rustpython-parser` não lê voltam com `unread: true`.
- A chamada a um deles cuja lacuna é `NO_CANDIDATE_IN_PROJECT` passa a levar `module_not_read` no `details`. A categoria, a certeza e o motivo não mudam; o grafo e a edição também não.
- **Conferido por teste sintético, sem tocar na `.studio`:** `an_older_edition_says_module_not_read_and_reads_the_singletons` gera uma edição com o perfil v11 e um arquivo com `except ValueError, KeyError:`, que o v11 não lê. A chamada a ele sai `gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.pedido]`, e o singleton dá a linha cheia na edição antiga também. No v12 o mesmo arquivo é lido, e a chamada é `full:import`.
- **O portão** não lê o `details` nem o `type_rule`: por `grep` em `tools/precisao/lib.js` e `portao.js`, nenhum `details`, `notices` ou `type_rule` (o método não pega uso por nome montado). A P2 confirma.

## 6. Os testes, ligados e desligados [verificado]

`crates/librarian-ingest/tests/singletons_5g.rs`: **30 testes** (23 da primeira entrega, 6 da revisão e 1 do ajuste da seção 16), em projetos sintéticos gerados com o perfil atual (um, com o v11). Cada guarda leva um controle no mesmo teste: o mesmo projeto sem a condição que bloqueia dá a linha cheia. Os 3 testes `limit_…` da revisão registram limites, sem mudar código: cada um afirma o comportamento de hoje e traz um controle.

**Como desliguei:** um script fora do repositório, guardado em `C:\Users\beatl\librarian-gabaritos\passo-05g\p1\toggles.js`, com o resultado em `toggles.json` na mesma pasta (as versões da seção 16). Ele aplica, de cada vez, uma troca exata de texto nas fontes (cada troca casa uma vez só, ou o script para sem rodar), roda `cargo test -p librarian-ingest --locked --test singletons_5g` e restaura as fontes das cópias, com a data atual (para o cargo recompilar). **Dois tropeços, corrigidos:**
- Na primeira entrega, a restauração com o `copyFileSync` preservava a data antiga do arquivo, e o cargo não recompilava. Corrigi e rodei a tabela inteira de novo.
- Na revisão, a troca do G-uma-ligação (reexportação) passou a casar duas vezes (o `module_binds_once` do A tem o mesmo trecho). O script parou ali, antes de mexer, e o `sourceHash` conferido depois era o de antes. Aumentei a âncora e rodei a tabela inteira de novo. A tabela abaixo é da rodada do ajuste da seção 16, de 21/12/2026, sobre cópias novas das fontes, com o interruptor A-estrela; o script e o resultado foram copiados de novo para `passo-05g\p1\` (sha256 `07a40db2…` e `a7dbd5ad…`).

**Os interruptores** (as trocas exatas estão no `toggles.js`):

| Interruptor | O que a troca faz |
|---|---|
| regra desligada | `singleton_class` devolve `None` logo no começo (antes de `resolve.rs:1816`) |
| G-final | tira a consulta ao `rebound()` (`resolve.rs:1845-1847`) |
| G-produção | o `rebound()` lê também os arquivos de teste (`resolve.rs:1966`) |
| G-uma-ligação (módulo do singleton) | o fato aceita o nome com outras ligações (`python.rs:228`) |
| G-import-estrela depois | o fato ignora o `import *` depois da ligação (`python.rs:229`) |
| G-uma-ligação (onde a chamada vê o nome) | `only_binding` usa a última ligação e aceita condição e `TYPE_CHECKING` (`resolve.rs:1875`, `:1877`) |
| G-uma-ligação (reexportação) | `singleton_in_module` usa a última ligação e aceita condição e `import *` (`resolve.rs:1951`, `:1953`) |
| G-três-saltos | o limite de 3 vira 9 (`resolve.rs:1947`) |
| G-variável-local | `only_binding` só olha o escopo do módulo (`resolve.rs:1869`) |
| G-construção-muda | `exact: true` sempre (`resolve.rs:1790`) |
| G-método-achado | o passo vale sem `Search::Found` (`resolve.rs:1849`) |
| G-anotado | o fato aceita também `s: T = C()` (`python.rs:209-219`) |
| **A** (RD-270) | o `class_bound_once` não é consultado (`resolve.rs:1841`: `if !self.class_bound_once(…)` vira `if false`) |
| **A-estrela** (seção 16) | o filtro do `import *` entre a classe e o singleton não tira nada (`python.rs:232-235`) |
| **B** | o laço do `rebound` volta a `0..4` (`resolve.rs:1983`) |
| detalhe desligado | o `else if` do `module_not_read` nunca casa (`graph/v2.rs:673`) |

**A tabela:** "passa" ou "falha" é o resultado do teste com aquela mudança.

| Teste | Tudo ligado | Regra desligada | A guarda dele desligada (e as outras que o derrubam) |
|---|---|---|---|
| `import_with_as_gives_the_full_link_to_the_class_method` | passa | **falha** | — |
| `every_form_the_scope_reads_gives_the_full_link` | passa | **falha** | G-variável-local: **falha** (o import dentro da função) |
| `up_to_three_re_exports_and_not_four` | passa | **falha** | G-três-saltos: **falha** |
| `guard_the_use_in_its_own_file_stays_full` (guarda) | passa | passa (a cheia de hoje) | — |
| `guard_a_name_bound_in_an_if_a_try_twice_or_in_both_branches_is_not_a_singleton` | passa | **falha** (o controle) | G-uma-ligação (módulo do singleton): **falha** |
| `a_write_from_outside_the_module_in_production_takes_the_name_out` | passa | **falha** (o controle) | G-final: **falha** |
| `the_same_write_in_a_test_file_keeps_the_singleton` | passa | **falha** | G-produção: **falha** |
| `the_class_is_the_one_the_singleton_s_module_imports_not_its_homonym` | passa | **falha** | — |
| `a_subclass_that_overrides_the_method_is_not_dispatched_to` | passa | **falha** | — |
| `when_the_construction_may_change_the_dispatch_of_today` | passa | **falha** | G-construção-muda: **falha** |
| `multiple_inheritance_by_c3_not_by_the_first_base` | passa | **falha** | — |
| `guard_a_local_variable_of_the_singleton_s_name_hides_it` | passa | **falha** (o controle) | G-variável-local: **falha** |
| `a_patch_in_a_test_does_not_change_the_answer` | passa | **falha** | — |
| `guard_a_method_with_overload_stays_dashed` | passa | **falha** (o controle) | — (sai da cadeia, não de uma guarda própria) |
| `guard_a_base_from_outside_before_the_method_stays_as_before` | passa | **falha** (o controle) | G-método-achado: **falha** |
| `guard_a_class_from_outside_is_not_a_singleton_of_the_project` | passa | **falha** (o controle) | — (a classe tem de ser nó do grafo; não há o que desligar) |
| `the_second_order_by_the_written_return_of_the_method` | passa | **falha** | — |
| `a_gap_to_a_module_whose_file_was_not_read_says_so` | passa | passa (não depende da regra) | detalhe desligado: **falha** |
| `an_older_edition_says_module_not_read_and_reads_the_singletons` | passa | **falha** | detalhe desligado: **falha** |
| `extra_a_the_imported_name_bound_again_in_the_same_file` | passa | **falha** (o controle) | G-uma-ligação (onde a chamada vê o nome): **falha** |
| `extra_b_the_name_bound_again_in_the_re_exporting_init` | passa | **falha** (o controle) | G-uma-ligação (reexportação): **falha** |
| `extra_c_a_star_import_after_the_binding_takes_the_name_out` | passa | **falha** (o controle) | G-import-estrela depois: **falha** |
| `extra_d_the_annotated_singleton_is_left_as_before` | passa | **falha** (o controle) | G-anotado: **falha** |
| `a_the_class_s_name_bound_twice_or_under_a_condition_is_not_read` (revisão) | passa | **falha** (os controles) | A: **falha**; também G-uma-ligação (onde a chamada vê o nome), porque o `class_bound_once` usa o mesmo `only_binding` |
| `a_a_star_import_between_the_class_and_the_singleton_takes_the_name_out` (seção 16) | passa | **falha** (os controles) | A-estrela: **falha** |
| `limit_the_written_type_reads_the_class_s_last_import` (revisão, limite) | passa | passa (não depende da regra) | — (registra a regra antiga do tipo escrito) |
| `b_a_write_in_a_module_that_imports_the_singleton_reaches_it` (revisão) | passa | **falha** (os controles) | B: **falha**; também G-final |
| `c_above_the_candidate_limit_the_singleton_s_class_decides` (revisão) | passa | **falha** | — (não há guarda própria: é o `Chain::Methods` antes do limite) |
| `limit_a_module_re_exported_by_a_package_hides_the_write` (revisão, limite) | passa | **falha** (afirma a linha cheia de hoje) | G-final: **falha** (o controle) |
| `limit_a_read_init_re_exporting_from_a_file_not_read_gives_no_detail` (revisão, limite) | passa | passa (não depende da regra) | detalhe desligado: **falha** (o controle) |

- **Com a regra desligada:** 26 de 30 falham. Passam 4, todos esperados: o uso no próprio arquivo, que a tabela da spec marca "não (guarda)"; o arquivo não lido, que a spec marca **"sim (com o detalhe desligado)"** (`spec-05g-singletons.md:92`; corrigido na revisão: a primeira versão dizia que a spec o marcava "não"), e que falha com o detalhe desligado, como a spec pede; e os dois limites que não passam pelo singleton (o tipo escrito e o `__init__` que reexporta de um arquivo não lido).
- **Cada guarda desligada** derruba o seu teste. Derrubam mais de um, e só pelos motivos da tabela: o G-variável-local (também o import dentro da função), o G-final (também o B e o controle do limite da reexportação do `mod`), o G-uma-ligação (onde a chamada vê o nome) (também o A, que usa o mesmo `only_binding`) e o detalhe desligado (também o controle do limite do `module_not_read`).
- **Dois testes foram endurecidos na primeira entrega,** porque o primeiro desliga-e-religa os mostrou fracos:
  - `when_the_construction_may_change_…` passava com a regra desligada. A asserção "termina em `C.f | D.f`" valia também para a lista por nome ordenada. Agora confere a lista exata.
  - `extra_b_…` passava com a guarda da reexportação desligada. Faltava o caso dos dois ramos de um `if` no `__init__.py`, com o import do singleton por último.

**As fontes voltaram:** depois da rodada, o `sourceHash` é o mesmo de antes dela (`557fb6bb…`, seção 16).

## 7. Os casos a mais [verificado]

- **(a) `from m import s` e, no mesmo arquivo, `s` religado** (`s = Outra()` depois; `try: from m import s / except ImportError: s = None`; e `s = Outra()` antes do import). Uma linha cheia para `C.f` seria falsa nos dois primeiros. **Corrigido dentro da RD-252:** o nome tem de ter uma ligação só no escopo que o liga (`only_binding`), como a RD-252 pede para o módulo do singleton ("qualquer outra ligação do mesmo nome… tira o nome"). Teste `extra_a_…`. O terceiro também fica de fora: é conservador, porque a linha cheia ali seria certa para uma chamada numa função.
- **(b) O nome religado no `__init__.py` que o reexporta** (`from .svc import s` e depois `s = Outra()`; e os dois ramos de um `if`, o último vindo do singleton). **Corrigido do mesmo modo:** a reexportação exige uma ligação, sem condição (`singleton_in_module`). Teste `extra_b_…`.
- **(c) `from x import *` no módulo do singleton, depois da ligação:** a regra recusa (o fato não guarda o nome); antes da ligação, aceita. O `singletons.py` contava como singleton nos dois casos. A RD-252 não decide: **pergunta 2**. Teste `extra_c_…`.
- **(d) `s: Base = C()`:** a regra não lê como singleton (o fato só lê `Assign`), e a chamada fica como hoje. O `singletons.py` contava como singleton limpo. A RD-252 não decide: **pergunta 1**. Teste `extra_d_…`.
- **Dois casos que apareceram nos testes:**
  - **o "e um import"** da tabela das guardas: `s = C()` e depois `from app.other import Other as s`. O `s.g()` sai linha cheia para `Other.g` pela regra do nome de classe de hoje (2.4d-0), porque a última ligação é a classe. Não é o singleton, e o teste confere que não é a cheia para `C.g`;
  - **4 saltos de reexportação:** não dá linha cheia (`up_to_three_re_exports_and_not_four`).

## 8. Os testes antigos que mudaram [verificado]

| Arquivo:linha | Antes | Depois | Por quê |
|---|---|---|---|
| `crates/librarian-ingest/src/extractors/tradutor/tests.rs:179-180` (no teste `refusals_name_the_construction_and_the_line`) | `PYTHON_V12.call_facts(texto recusado) == Default::default()` | `== CallFacts { unread: true, ..Default::default() }` | RD-257: o arquivo recusado agora diz que não foi lido. O resto dos fatos continua vazio. |

Nenhum outro teste mudou. A conta: 582 de antes + 23 novos = 605; com os 6 da revisão, 611 (seção 15).

## 9. O que mudou em cada crate (RD-91) [verificado]

- **`librarian-ingest`:**
  - `src/resolve.rs`: os 3 campos dos `CallFacts`; o `rebound` no `Resolver`; o passo no `python_receiver`; `singleton_class`, `only_binding`, `singleton_from`, `singleton_in_module`, `rebound`; na revisão, `class_bound_once`, `class_reexported_once` e `module_binds_once` (o ajuste A, RD-270) e o laço do `rebound` de `0..4` a `0..5` (o ajuste B); o `type_rule` `"singleton"`; `module_not_read`.
  - `src/extractors/python.rs`: o `unread`, os `singletons` e as posições do `import *` no `call_facts`/`Scopes`; as escritas de atributo no `Reads`.
  - `src/extractors/mod.rs`: o ajudante `test_place`, tirado do `mark_tests` sem mudar o que ele faz.
  - `src/graph/v2.rs`: o detalhe `module_not_read`.
  - `src/extractors/tradutor/tests.rs`: a asserção da seção 8.
  - `tests/singletons_5g.rs`: novo.
- **`librarian-core`, `librarian-evidence`, `librarian-graph-engine`, `librarian-studio`, `librarian-llm-engine`:** nada (`git status` e `git diff --stat crates/`: só arquivos do `librarian-ingest`).
- **Fora de `crates/`:** só `tools/precisao/previsao-passo-05g-p1.json` (novo) e este relatório.

## 10. Limites da guarda do "final" (só registro; o usuário decide)

A guarda (`rebound`, `resolve.rs:1963-1995`) só vê o que está nos fatos lidos. Não vê:

1. **Um arquivo de produção fora das pastas analisadas.** O conjunto sai de `self.paths`, os `source` do grafo. No recorte do Polar, uma escrita `mod.nome = …` num arquivo de produção de uma pasta fora do recorte passa despercebida, e o nome continua singleton. No Polar inteiro a documentação contou 0 casos (`parada-2.md`, seção 2.2), mas o recorte é cego ao resto do projeto, e um projeto novo pode ter. É o mesmo tipo de limite do `module_not_analysed`: o Librarian afirma sobre o que leu.
2. **Um arquivo não lido** (erro de sintaxe, recusa do tradutor): o `attribute_writes` dele vem vazio (`python.rs:187-190`). Uma escrita ali não tira o nome. No v12, 0 arquivos não lidos nos três projetos (RD-257), mas a edição antiga `polar-d2` tem 7.
3. **A troca de um método no objeto** (`s.m = …`, o tipo B do `atribuicoes.py`): fora da guarda, porque a spec lista só as formas do tipo A. 0 casos em produção (`parada-2.md`, seção 2.2). **Pergunta 5.**
4. **O `mod` ligado por um import condicional a dois módulos** (`try: import a as m / except: import b as m`): o `bound` de hoje fica com o último. Uma escrita `m.s = …` pode ir para o outro módulo e não ser vista.
5. **As formas que nenhum compilador vê** (já escritas na spec): `setattr` com o nome montado em execução, `globals()`, `vars()`, `exec`, `importlib`, `sys.modules`, o módulo passado como valor (`m = mod; m.nome = …`). E também `for mod.nome in …` e `with … as mod.nome`, que o fato não lê.
6. **O `mod` que chega por reexportação** (registrado na revisão): `from app.pkg import svc`, com o `app/pkg/__init__.py` fazendo `from app import svc`. O `rebound` monta `app.pkg.svc` e pede o arquivo ao `module_file`; não há arquivo com esse nome, e a escrita `svc.s = …` não é vista (`resolve.rs`, o `continue` do `module_file` no `rebound`; as linhas na seção 15). **Conferido por teste,** sem mudar código: `limit_a_module_re_exported_by_a_package_hides_the_write` dá a linha cheia com a escrita por essa forma, e o controle (`from app import svc`) tira o nome. **O `atribuicoes.py` também não via:** o `module_of_expr` monta `base + '.' + a.name` e só aceita se o resultado está no `modfile` (`atribuicoes.py:73-78`); `pkg.mod` não está, e a escrita sai como `None`. A contagem 0 da documentação tem o mesmo ponto cego. **RD-267** cobre os limites escritos da guarda; este entra na mesma lista.

**Decidido na revisão:** os limites 1 e 2 ficam como limites escritos, ligados ao aviso de "projeto analisado em parte" do passo 7 (**RD-267**); o 3, como limite escrito (**RD-266**).

## 10a. Limites do `module_not_read` (só registro)

1. **Um `__init__.py` lido que reexporta de um arquivo não lido:** `from app.pac import h`, com o `app/pac/__init__.py` fazendo `from app.tstr import h` e o `app/tstr.py` não lido. O `module_not_read` olha só o módulo do import da chamada (`app.pac.h`, sem arquivo; depois `app.pac`, lido) e não segue a reexportação: a lacuna sai `NO_CANDIDATE_IN_PROJECT` sem o detalhe. **Conferido por teste,** sem mudar código: `limit_a_read_init_re_exporting_from_a_file_not_read_gives_no_detail`; o controle, o import direto do `app.tstr`, dá o detalhe. No v12 há 0 arquivos não lidos nos três projetos (RD-257); na edição guardada `polar-d2` (7 não lidos), a P2 pode contar se algum chega por reexportação.

## 11. Para a P2

- **A primeira medição é o tempo da guarda (RD-268),** antes de qualquer outra conta: o tempo de um `/api/calls` do Polar com e sem a primeira chamada por singleton, e o do portão contra os 720 s da P4 do 5f2. O usuário decide com o número.
- **A classe que grava `self.m = …` ou religa `m` no próprio corpo** (registrado na revisão): quando o método é da própria classe do singleton, o `search` o devolve sem olhar isso (`resolve.rs:2141-2145`); só um método vindo de um ancestral passa pela conferência do `stored` (`resolve.rs:2160-2162`). A P2 conta, por singleton, as chamadas em que a classe faz isso com o método chamado, e lista cada uma contra o mypy.
- **A raiz de cada run num clone com o `.git` do projeto** (RD-243, item 4). O `portao.js` recusa antes pelo commit da raiz; quem chama as funções do `lib.js` por fora, não.
- **A previsão:** conferir o sha256 `367db4c1…` antes de rodar o portão com `--previsao tools/precisao/previsao-passo-05g-p1.json` contra a `f520fce7…`.
- **A regra é mais estrita que o script em 6 pontos** (seção 3.4, linhas 1, 2, 4, 5 e 8, e a RD-270): o anotado, o `import *` depois, a ligação única no arquivo que chama e na reexportação, o `Search::Found`, e o nome da classe com uma ligação só, sem `import *` entre ela e o singleton (seções 15 e 16). A P2 conta quantas das 854 (recorte) e 5.809 (inteiro) previstas **não** viram linha cheia, e por quê.
  - Para as 13 conferi por `grep` no clone [leitura]: os receptores estão ligados por um import só, no módulo (`polar/order/tasks.py:40`; `tests/subscription/test_service.py:86`, `:127`; `tests/order/test_service.py:47`, `:117`; `tests/subscription/test_service_prorations.py:43`; `tests/invoice/test_service.py:5`). Os singletons são uma ligação só (`polar/subscription/service.py:5482`, `polar/order/service.py:4028`, `polar/invoice/service.py:217`).
- **E mais estrita, ou mais larga, em 2** (linhas 6 e 9): `mod.nome.m()` em qualquer profundidade pode dar cheias que a previsão não tem; e o `construction_changed` pela linearização pode despachar onde a previsão dava exata. A P2 lista as duas listas contra o mypy.
- **O conjunto da guarda (`rebound`)** nos três runs: a documentação contou 0 escritas em produção. A P2 confere que nenhum singleton foi tirado por ela, pelo medidor fora do repositório. Isso confere também se o fato vê as mesmas escritas que o `atribuicoes.py`.
- **O custo da guarda** (spec, "Riscos"): o `/api/calls` cria um `Resolver` por pedido (`graph/v2.rs:572`), e a primeira chamada por singleton de cada pedido lê os fatos de todos os `.py` de produção das pastas analisadas. Os fatos já eram lidos sob demanda, mas antes só dos arquivos que a chamada tocava. A P2 mede o tempo do portão e de um `/api/calls` do Polar contra o da P4 do 5f2 (720 s). **Pergunta 7, decidida: (a), RD-268;** é a primeira medição (acima).
- **O `module_not_read` na edição guardada `polar-d2`** (7 arquivos não lidos no v11): as lacunas para esses módulos ganham o detalhe ao abrir a edição. O portão roda o `verify-graph` nela (o grafo não muda); a P2 confere que nada mais dela é comparado.
- **A segunda ordem:** o teste mostra o mecanismo (`the_second_order_by_the_written_return_of_the_method`). A P2 confere as 40 do inteiro e as 2 do recorte uma a uma.
- **As 10 baterias de tela** (na P3): o `type_rule` novo só aparece em respostas por singleton, e o Healthchecks não tem nenhuma chamada por singleton. Não espero mudança [leitura].

- **As classes com o nome ligado mais de uma vez** (seção 16): contar no Polar inteiro quantas classes têm o nome ligado mais de uma vez, sob condição ou com um `import *` depois, e quantas linhas cheias da regra antiga do tipo escrito dependem disso (o limite de 15.3).

## 12. A rodada final [verificado]

**A rodada da primeira entrega.** A da revisão, que vale agora, está na seção 15.

Em 21/12/2026, às 15:06 (-03:00), depois do desliga-e-religa:

- **`cargo test --workspace --locked`:** saída 0. **605 passam, 0 falham, 1 ignorado** (59 binários de teste). A referência era 582 passam e 1 ignorado; os 23 a mais são os de `singletons_5g.rs`.
- **As fontes novas (provisórias,** porque mudam até o commit da P3): `sourceHash` `9c19cbeb74aaecc9cd08e3bf6ac3bc7acfcd09548fb44c957176c2090493a7ed`, **250 arquivos** (entrou o `tests/singletons_5g.rs`). O mesmo hash antes e depois da tabela inteira do desliga-e-religa: as fontes voltaram.
- **A `.studio` original:** Healthchecks `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3`, ray tracer `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca`, `polar-d2` `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307`, `facts.jsonl` `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa`. Iguais aos do começo.
- **Sem diff:** o catálogo (`crates/librarian-core`), o `docs/plano/contrato/` (o `delivery-v0.schema.json`), `tools/precisao/fixtures/` e `tools/precisao/linha-de-base.json`, por `git diff --stat`. A linha de base continua `f520fce7…`.
- **A previsão:** `367db4c146be50c704c0fdbad93a24c9753e321d82c800d37f969a3665a5010e`, no repositório e na cópia. O mesmo hash das 14:46.
- **O `git status`:**

```
 M crates/librarian-ingest/src/extractors/mod.rs
 M crates/librarian-ingest/src/extractors/python.rs
 M crates/librarian-ingest/src/extractors/tradutor/tests.rs
 M crates/librarian-ingest/src/graph/v2.rs
 M crates/librarian-ingest/src/resolve.rs
 M docs/reports/documentacao-5g/parada-2.md        (a seção 12, de antes; não mexi)
?? crates/librarian-ingest/tests/singletons_5g.rs
?? docs/reports/passo-05g/
?? tools/precisao/previsao-passo-05g-p1.json
```

- **Fora do repositório:** `C:\Users\beatl\librarian-gabaritos\passo-05g\previsao\` (a cópia da previsão e o hash). O script e o resultado do desliga-e-religa (`toggles.js`, `toggles.json`) estão em `C:\Users\beatl\librarian-gabaritos\passo-05g\p1\` (copiados na revisão; a versão da revisão, seção 6). A pasta `documentacao-5g\` só foi lida.

## 13. Perguntas ao usuário (todas decididas na revisão)

### Pergunta 1. O singleton anotado, `s: Base = C()` (caso d)

**Decidido (revisão de 21/12/2026): (a), RD-262:** `s: Base = C()` fica fora, como limite acompanhado. A P3 transcreve no `decisoes.md`.

A regra hoje o deixa de fora; o `singletons.py` o contava. Há 0 casos nos três projetos. No próprio arquivo, a regra de hoje lê o tipo pela anotação (`Base`, com despacho).
- **(a) Fica de fora, como hoje.** É conservador: a chamada pelo import e a do próprio arquivo ficam iguais.
- (b) Conta como singleton de `C`. O objeto é exatamente um `C`, então a cheia é certa, mas o import e o próprio arquivo passariam a dar respostas diferentes.

**Recomendação: (a),** com o limite escrito na spec e acompanhado como o da RD-252, (c).

### Pergunta 2. `from x import *` no módulo do singleton, depois da ligação (caso c)

**Decidido (revisão de 21/12/2026): (a), RD-263:** o `from x import *` depois da ligação tira o nome. A P3 transcreve no `decisoes.md`.

A regra tira o nome; com o `import *` antes da ligação, o nome continua. O `singletons.py` não olhava o `*`. Há 0 casos no Polar: os 2 `import *` são de testes.
- **(a) Tira, como está.** O `*` pode religar o nome, e a regra não lê o que o outro módulo exporta.
- (b) Ignora o `*`, como o script.

**Recomendação: (a).**

### Pergunta 3. Onde mora o passo: no `python_receiver`, não dentro do `python_class`

**Decidido (revisão de 21/12/2026): (a), RD-264:** o passo fica no `python_receiver`; a spec ganha uma nota no fechamento. A P3 transcreve no `decisoes.md`.

A spec diz "um passo novo no `python_class`, antes do `receiver_class`". Pus o passo no `python_receiver` (`resolve.rs:1787-1791`), entre os dois, que é onde o `exact` se decide. Dentro do `python_class`, o singleton também alimentaria o `type_rules_out` da 2.3a (`resolve.rs:1167`). Por ali, ele descartaria candidatas quando o método não é achado (a base de fora, RD-261), e isso mudaria o "como hoje". A ordem antes do `receiver_class` continua.
- **(a) Fica no `python_receiver`,** e a spec ganha uma nota no fechamento.
- (b) Mudo para dentro do `python_class` e trato o `type_rules_out` à parte.

**Recomendação: (a).**

### Pergunta 4. O `type_rule` `"singleton"` no `/api/calls`

**Decidido (revisão de 21/12/2026): (a), RD-265:** o `type_rule` `"singleton"` fica. A P3 transcreve no `decisoes.md`.

É texto livre, fora do contrato e do catálogo (`resolve.rs:1504-1507`), como `"class"`, `"property"` e `"super"`. Sem ele, a resposta `type` pelo singleton sairia sem `type_rule`.
- **(a) Fica `"singleton"`.**
- (b) Sem `type_rule`.

**Recomendação: (a).**

### Pergunta 5. A troca de um método no objeto (`s.m = …`) fora da guarda

**Decidido (revisão de 21/12/2026): (a), RD-266:** `s.m = …` fica fora da guarda, como limite escrito. A P3 transcreve no `decisoes.md`.

A spec lista só as formas do tipo A (`mod.nome = …`). O tipo B troca o método no objeto, e com ele a cheia para `C.m` seria falsa. Há 0 casos em produção no Polar e no Healthchecks.
- **(a) Fica como limite escrito** na spec e em "Para acompanhar", contado de novo a cada projeto novo (como a RD-247).
- (b) Entra na guarda neste passo: é regra a mais, fora da spec.

**Recomendação: (a).**

### Pergunta 6. Os limites da guarda: fora das pastas analisadas e no arquivo não lido (seção 10)

**Decidido (revisão de 21/12/2026): (a), RD-267:** arquivo fora das pastas analisadas ou não lido é limite escrito, ligado ao aviso de "projeto analisado em parte" do passo 7. A P3 transcreve no `decisoes.md`.

- **(a) Ficam como limites escritos** na spec e em "Para acompanhar", com a contagem do inteiro pelo medidor fora do repositório a cada projeto novo do portão.
- (b) Um passo pequeno que leia as atribuições de todo `.py` do `git ls-files` da raiz, mesmo fora das pastas analisadas.

**Recomendação: (a).** Hoje o número é 0, e a (b) mudaria o que "analisado" quer dizer.

### Pergunta 7. O custo da guarda por pedido

**Decidido (revisão de 21/12/2026): (a), RD-268:** a P2 mede o custo da guarda logo no começo; o usuário decide com o número. A P3 transcreve no `decisoes.md`.

O `rebound()` lê, uma vez por `Resolver`, os fatos de todos os `.py` de produção das pastas analisadas. O `/api/calls` cria um `Resolver` por pedido (`graph/v2.rs:572`).
- **(a) A P2 mede** (o tempo do portão contra os 720 s da P4 do 5f2 e um `/api/calls` do Polar), e o usuário decide com o número.
- (b) Guardar o conjunto entre pedidos já agora. É uma mudança de desenho no studio, e não está na spec.

**Recomendação: (a).**

### Pergunta 8. O `delattr(mod, "nome")` na guarda

**Decidido (revisão de 21/12/2026): (a), RD-269:** o `delattr` com o texto literal fica na guarda. A P3 transcreve no `decisoes.md`.

A spec cita `del mod.nome` e `setattr(mod, "nome", …)`. Pus também o `delattr` com o texto literal, que é o mesmo que o `del`; o `atribuicoes.py` também o contava. Há 0 casos.
- **(a) Fica.**
- (b) Sai, para seguir a lista da spec à letra.

**Recomendação: (a).**

### O ajuste A da revisão

**Decidido: RD-270:** o nome da classe do singleton também precisa de uma ligação só, o mesmo em cada salto de reexportação (seção 15).

## 14. O que você valida

1. **A previsão, antes de tudo:** `tools/precisao/previsao-passo-05g-p1.json`, no mapa `polar` as 13 (PL-151, 154, 157, 158, 161, 164, 165, 167, 168, 170, 172, 173, 175), todas `correta`; `hc` e `rt` vazios; o `fora_do_portao` com PL-152, 155, 156, 159, 171 e PL-186. O sha256 `367db4c1…` e a hora 14:46:19 (seção 2). Não mudou na revisão.
2. **Os fatos:** `crates/librarian-ingest/src/resolve.rs:103-116` (os 3 campos) e `extractors/python.rs:209-246` (como são montados). E a escolha do lugar do fato da guarda (seção 3.2).
3. **A regra:** `resolve.rs:1787-1791` (o passo) e `:1808-1995` (as funções novas). Confira principalmente `only_binding` (`:1856-1883`), o ajuste A (`:1840-1843` e `:1885-1929`), a guarda (`:1845-1847`, `:1963-1995`) e o laço do B (`:1980-1990`).
4. **O `module_not_read`:** `resolve.rs:1640-1660` e `graph/v2.rs:673-676`.
5. **Os testes:** `crates/librarian-ingest/tests/singletons_5g.rs`, 30. A tabela da seção 6 deve mostrar 26 falhas com a regra desligada e uma falha, pelo menos, por guarda desligada, inclusive o A e o B.
6. **O teste antigo que mudou:** `src/extractors/tradutor/tests.rs:179-180` (seção 8).
7. **As diferenças com os scripts** (seção 3.4, linhas 8 e 13 corrigidas), **os limites da guarda** (seção 10, com o limite 6 novo) e **os do `module_not_read`** (seção 10a).
8. **As 8 decisões marcadas** (seção 13) e **a seção 15**.

Nenhum commit. A P2 só começa com a sua validação.

## 15. A revisão de 21/12/2026 [verificado]

O usuário decidiu as 8 perguntas, todas (a) (RD-262 a RD-269, seção 13), e pediu quatro ajustes (A a D) e três registros. Cada achado de código foi conferido por um teste **antes** de corrigir. Os limites da P1 continuaram: sem portão, sem run dos três projetos, sem commit, sem mexer na previsão, na linha de base, nas fixtures nem na `.studio`.

### 15.1 O resultado de cada achado

| Achado | Confirmado? | O que o teste mostrou antes da correção | O que mudou |
|---|---|---|---|
| **A** (RD-270): o nome da classe também precisa de uma ligação só | **sim, nos 4 casos** | linha cheia falsa nos 4: try/except com dois imports (`app.b:C.g`); `class C` e depois `C = Outra` (`app.sv:C.g`); `m.C()` com `m` ligado duas vezes sob condição (`app.b:C.g`); `from app import C` com o `__init__` ligando `C` em try/except (`app.b:C.g`) | `class_bound_once`, `class_reexported_once` e `module_binds_once` (`resolve.rs:1885-1929`), consultados no `singleton_class` (`:1840-1843`). O nome ou a cabeça com uma ligação só, sem condição, fora de `TYPE_CHECKING`, e o mesmo em cada salto de reexportação, até 3. **`class_named`, `bound` e `class_in_module` não mudaram.** O caso 4 não pediu mudança fora do passo. Teste `a_the_class_s_name_bound_twice_or_under_a_condition_is_not_read` (`singletons_5g.rs:543`), com os 4 casos e os 4 controles |
| **A, no Polar** | — | por `grep` no clone (`C:\Users\beatl\librarian-gabaritos\polar\server`, `d15f7e7`): `class SubscriptionService` em `polar/subscription/service.py:636`, `class OrderService` em `polar/order/service.py:396`, `class InvoiceService` em `polar/invoice/service.py:41`; uma ligação cada no módulo, nenhum `if`/`try` no nível do módulo em volta, 0 `import *` nos três arquivos | nada: as 13 continuam com a classe ligada uma vez [verificado por `grep`; a P2 confere pelo run] |
| **A, registro**: a regra antiga do tipo escrito tem o mesmo comportamento | **sim** | `x = C()` com `C` vindo de try/except com dois imports dá `full:type:type app.b:C.g` (o último import) | nada no código (fora do passo). Teste `limit_the_written_type_reads_the_class_s_last_import` (`singletons_5g.rs:591`), que afirma o comportamento de hoje. Item para "Para acompanhar" (15.3) |
| **B**: o laço `0..4` do `rebound` não chega ao singleton com a escrita em `consumidor.s` e três reexportações | **sim, só com três reexportações** | com três: `full app.svc:C.g` (a cheia ficava); direto: já tirava o nome | o laço vai a `0..5` (`resolve.rs:1983`): o import do consumidor, até 3 reexportações e o singleton, o mesmo alcance da regra. O comentário (`:1980-1982`) diz isso. Teste `b_a_write_in_a_module_that_imports_the_singleton_reaches_it` (`singletons_5g.rs:599`), direto e com três, cada um com controle |
| **C** (RD-255): acima do limite de candidatas | **não era defeito**: já funcionava; faltava o teste | 9 classes `H{i}.h` e `C.h` (10 candidatas, limite 8): pelo singleton, `full:type:type app.svc:C.h`; o receptor sem tipo, `gap:ABOVE_CANDIDATE_LIMIT` | só o teste `c_above_the_candidate_limit_the_singleton_s_class_decides` (`singletons_5g.rs:619`) |
| **D**, seção 4: os leitores do `type_rule` | sim, a frase estava incompleta | `grep` em `tools/` e `docs/` | a frase reescrita (seção 4): `estrato-unique.js:61` lê o nó do grafo; `gabarito/librarian.js:93` copia; `gabarito/medir.js:169` agrupa `type` sem olhar o valor; `medir.js:413` (não `:402`) só olha `unique`. O `"singleton"` não muda nada neles |
| **D**, seção 6: o teste do arquivo não lido | sim | a spec marca "sim (com o detalhe desligado)" (`spec-05g-singletons.md:92`) | a nota corrigida |
| **D**, seção 9: os crates | sim, faltavam dois | `ls crates/` | entram o `librarian-evidence` e o `librarian-graph-engine` (nada mudou neles); o `llm-engine` com o nome certo, `librarian-llm-engine` |
| **D**, o desliga-e-religa | — | — | cópias novas das fontes (depois do A e do B); os interruptores do A e do B; a tabela inteira refeita (seção 6); `toggles.js` e `toggles.json` em `C:\Users\beatl\librarian-gabaritos\passo-05g\p1\`, e o caminho trocado no texto |

### 15.2 Os registros, sem mudar o código da regra

- **A classe que grava `self.m = …` ou religa `m` no corpo:** confirmado pela leitura. O método próprio volta do `search` logo (`resolve.rs:2141-2145`), sem a conferência do `stored`, que só vale para o método de um ancestral (`:2160-2162`). Em "Para a P2" (seção 11), e a linha 8 da seção 3.4 corrigida (falava só de um ancestral).
- **O tempo da guarda (RD-268)** é a primeira medição da P2 (seção 11).
- **O `mod` que chega por reexportação:** confirmado por teste (`limit_a_module_re_exported_by_a_package_hides_the_write`, `singletons_5g.rs:632`). O `atribuicoes.py` também não via a forma (`atribuicoes.py:73-78`): a linha 13 da seção 3.4 diz agora "o mesmo efeito, inclusive no ponto cego". Seção 10, limite 6.
- **O `__init__.py` lido que reexporta de um arquivo não lido:** confirmado por teste (`limit_a_read_init_re_exporting_from_a_file_not_read_gives_no_detail`, `singletons_5g.rs:646`): a lacuna sai sem o detalhe. Seção 10a, nova.
- Os 3 testes `limit_…` só afirmam o comportamento de hoje, com controle; não mudam o código. Entraram para que o registro tenha prova executada; se preferir, saem antes do commit.

### 15.3 Para acompanhar (a P3 transcreve)

- **O tipo escrito lê o último import da classe** (a regra antiga, 2.3a/2.4b): `x = C()`, com `C` de um try/except com dois imports, dá linha cheia para o `C` do último. É o mesmo ponto que o ajuste A fechou para o singleton. Teste `limit_the_written_type_reads_the_class_s_last_import`. Fica fora deste passo; contar a forma a cada projeto novo do portão.
- **Os limites escritos da guarda** (RD-266, RD-267): `s.m = …`; o arquivo fora das pastas analisadas ou não lido; e, pela revisão, o `mod` que chega por reexportação (seção 10, limite 6).
- **O singleton anotado** (RD-262) e o **`__init__` que reexporta de um arquivo não lido** (seção 10a).

### 15.4 A rodada final da revisão

Em 21/12/2026, às 15:43 (-03:00):

- **`cargo test --workspace --locked`:** saída 0. **611 passam, 0 falham, 1 ignorado** (59 binários de teste). A conta: 582 de antes + 29 de `singletons_5g.rs`.
- **As fontes novas (provisórias,** mudam até o commit da P3): `sourceHash` `7874a73fa402ffd72acc330210cbbb00e38db8ea9745fe21f2ba9bb93f1a6f0e`, **250 arquivos**. Antes e depois da tabela do desliga-e-religa, `aa40f18ad82347fb…`; a diferença é só o espaço em `resolve.rs:1844` (seção 6).
- **A `.studio` original:** Healthchecks `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` (933), ray tracer `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` (43), `polar-d2` `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` (266), `facts.jsonl` `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa`. Iguais aos do começo.
- **A previsão:** `367db4c146be50c704c0fdbad93a24c9753e321d82c800d37f969a3665a5010e`, no repositório e na cópia. Não mudou.
- **A linha de base:** `f520fce74e8122aaf7be60e89d43bce6b4479461b82c39cabb9291606e4e4d8d`. Sem diff no catálogo (`crates/librarian-core`), no `docs/plano/` (o `delivery-v0.schema.json`), em `tools/precisao/fixtures/` e na linha de base, por `git diff --stat`.
- **O `git status`** (igual ao da seção 12):

```
 M crates/librarian-ingest/src/extractors/mod.rs
 M crates/librarian-ingest/src/extractors/python.rs
 M crates/librarian-ingest/src/extractors/tradutor/tests.rs
 M crates/librarian-ingest/src/graph/v2.rs
 M crates/librarian-ingest/src/resolve.rs
 M docs/reports/documentacao-5g/parada-2.md        (a seção 12, de antes; não mexi)
?? crates/librarian-ingest/tests/singletons_5g.rs
?? docs/reports/passo-05g/
?? tools/precisao/previsao-passo-05g-p1.json
```

### 15.5 As linhas que mudaram de lugar

As funções novas do A entraram depois do `only_binding`, e as citações do `resolve.rs` a partir da `:1808` foram atualizadas no texto: `singleton_class` `:1808-1850`; `only_binding` `:1856-1883`; `singleton_from` `:1932-1938`; `singleton_in_module` `:1942-1956`; `rebound` `:1963-1995`; `construction_changed` `:2036-2042`; `search` `:2140`; o `Chain::Methods` do `chain` `:2257`; o `Linked(How::Type, …)` `:2853-2855`; o `import *` do `python_name` `:2441`. As de antes da `:1808` (`CallFacts`, `type_rule`, `module_not_read`, `python_receiver`), as do `python.rs` e as do `graph/v2.rs` não mudaram. A seção 1 cita o HEAD e fica como está.

## 16. O ajuste da validação: o `import *` e a classe (RD-263 e RD-270) [verificado]

- **O achado se confirmou, nos 3 casos.** Antes da correção, o teste `a_a_star_import_between_the_class_and_the_singleton_takes_the_name_out` (`singletons_5g.rs:570`) dava linha cheia falsa nos três, com um `C` também em `app.b`: `from app.a import C`, `from app.b import *`, `s = C()` → `app.a:C.g`; o mesmo com `class C` no módulo → `app.sv:C.g`; `import app.a as m`, `from app.b import *`, `s = m.C()` → `app.a:C.g`. O `class_bound_once` descartava o escopo devolvido pelo `only_binding` e não olhava o `*`.
- **A correção, no fato, sem campo novo nos `CallFacts`:** `python.rs:224-235`. O singleton sai do fato `singletons` quando um `import *` do módulo vem depois de uma ligação do nome da classe (a cabeça, em `m.C`) e antes do singleton. As posições do `*` já eram lidas para a 263 (`Scopes::stars`, `python.rs:569`); o menor caminho foi filtrar ali, ao lado do filtro da 263, e não levar as posições para os `CallFacts`. O `*` depois do singleton continua pela regra da 263 (`python.rs:229`). Na reexportação da classe, o `module_binds_once` já recusava um módulo com `*` (`resolve.rs:1928`). **`class_named`, `bound` e `class_in_module` não mudaram;** o `resolve.rs` não mudou neste ajuste.
- **Os controles** passam: os três sem o `*` dão a linha cheia, e o `*` antes do import de `C` também (o import vem depois e vale).
- **O desliga-e-religa:** o interruptor novo, A-estrela, derruba só esse teste. A tabela inteira foi refeita (seção 6): 26 de 30 falham com a regra desligada; cada guarda, o A, o A-estrela e o B derrubam o seu. O `toggles.js` e o `toggles.json` foram copiados de novo para `C:\Users\beatl\librarian-gabaritos\passo-05g\p1\` (sha256 `07a40db29c35d6f4…` e `a7dbd5adb7a36cfb…`).
- **Os três textos** corrigidos: seção 6 (3 testes `limit_…`), seção 3.2, item 3 (a guarda segue o import de qualquer arquivo até o singleton), seção 11 (6 pontos). E na seção 11, a contagem das classes ligadas mais de uma vez, para a P2. Os 3 testes `limit_…` ficam.
- **A rodada final** (21/12/2026, 16:52 -03:00):
  - `cargo test --workspace --locked`: saída 0; **612 passam, 0 falham, 1 ignorado** (582 + 30).
  - **As fontes:** `sourceHash` `557fb6bb12f13bd72a5fd74780af86f8e68c9b2db69efba813485dc637946b7b`, **250 arquivos** (provisório até o commit da P3).
  - **A `.studio` original:** Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d7f89…`. Iguais aos do começo.
  - **A previsão:** `367db4c1…`. **A linha de base:** `f520fce7…`.
  - **O `git status`:** o mesmo da seção 15.4.
- **As linhas do `python.rs` depois da `:229` andaram 6** e foram atualizadas no texto; as do `singletons_5g.rs` depois da `:570`, 22.
