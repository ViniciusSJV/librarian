# Mapeamento do repositório — parte 8: percurso, fixtures, envelope, Medir, Escada e Régua

**Estado:** Parada 1 a validar.

**Data:** 30/11/2026. **Base:** `main` em `09c950d` (worktree limpa no início). **Só leitura**: nenhum código, teste, fixture, `.studio`, Healthchecks ou ray tracer foi alterado. Nenhum LLM foi chamado. O studio rodou só sobre uma **cópia** da `.studio`, no scratchpad da sessão. No fim, o original foi conferido e a cópia, apagada (seção "Execução").

**Escopo.** As rotas do percurso (`/api/calls` e `/api/used-by`), o casamento das fixtures com o grafo, as rotas da página e, na Parada 2, o envelope, o Medir, a Escada, a Régua, o portão de mudanças e o `attribute_access`. A regra de ligação e os estados de uma ligação já estão na [parte 3](03-ligacoes.md) (seções C e G); o gabarito, na [parte 4](04-gabarito-2.4e.md); o envio e a conferência, na [parte 7](07-envio.md). Daqui, só se cita o que eles já mapearam. Ids novos continuam a numeração: `MAP-O100` em diante e `MAP-Q27` em diante.

**Regras de evidência:** as das partes 1 a 7. **Verificado** = lido no código ou executado por mim. **Leitura minha** = interpretação. Todo "sem uso" por `grep` diz o que o método não pega.

**Caminhos abreviados:** `main.rs`, `store.rs`, `instrument.rs` são de `crates/librarian-studio/src/`; `index.html` é `crates/librarian-studio/web/index.html`; `v2.rs` e `uses.rs` são de `crates/librarian-ingest/src/graph/`; `graph.rs`, `lib.rs`, `envelope.rs`, `inventory.rs` são de `crates/librarian-ingest/src/`; `lib.js`, `portao.js`, `amostra.js`, `estrato-unique.js` são de `tools/precisao/`; as fixtures são de `tools/precisao/fixtures/`.

---

## Parada 0

`07-envio.md`: a linha 3 trocada por "**Estado:** Validado pelo usuário em 30/11/2026 (Paradas 1 e 2)."; `git diff` mostrou só essa linha. Commit `09c950d` ("docs: mapeamento, relatorio 07 validado"), push.

---

## Parada 1

### A. O percurso

**Da rota à função que calcula** (verificado):

| Rota | Despacho | Função que calcula | O que lê a cada pedido |
|---|---|---|---|
| `POST /api/calls` | `main.rs:137-146` | `Graph::calls_from` (`v2.rs:449-604`), com a decisão por chamada em `answer` (`v2.rs:520`) | a edition, relida e reextraída (`Catalog::load(..).call_syntax()`, `main.rs:143`); o grafo do cache de um par (key, run) (`main.rs:283-294`); um `Resolver` novo (`v2.rs:454`) |
| `GET /api/used-by` | `main.rs:130-136` | `UseIndex::used_by` (`uses.rs:310-385`) | o grafo do mesmo cache; o `UseIndex`, montado na primeira pergunta do run e guardado em memória, um run por vez (`main.rs:297-308`) |

- **Ligações guardadas ou recalculadas:** recalculadas, como MAP-O16 (parte 3) e MAP-O58 (parte 6) já registram. Nada nesta parte muda isso: o `graph-v2.json` só traz `name_candidate` entre as arestas de chamada, e as duas rotas decidem com a regra.
- **Há um segundo "quem usa"**, o antigo, por aresta de nome e sem a regra: `Graph::used_by` (`v2.rs:186-261`). A rota não o usa; quem o usa são o envelope (`envelope.rs:283`) e o Medir tudo (`instrument.rs:292`). Ver MAP-O100.

**Os limites** (verificado):
- **Profundidade:** de 1 a 6, e **teto de nós** de 1 a 300, conferidos nas três funções (`v2.rs:187`, `:451`; `uses.rs:311`). Fora disso, erro "depth 1..6, nodes 1..300".
- **O teto de nós que a rota usa** é fixo: `USED_BY_NODES = 120` (`main.rs:280`), o mesmo nas duas rotas (`main.rs:135`, `:145`). A página não o muda.
- **A profundidade** vem da página: um `select` de 1 a 6, com 2 marcado (`index.html:715`), enviado nas duas rotas (`index.html:7589`, `:7592`).
- **Teto por camada:** não existe no servidor. As camadas são só o laço `for layer in 1..=depth` (`v2.rs:502`; `uses.rs:334`) e o número `layer` de cada nó (`v2.rs:160`).
- **Corte do desenho na página:** mais de 8 candidatas de uma chamada viram uma caixa só (`MANY = 8`, `index.html:7696`). Os filtros "sem testes", "só linha cheia" e "só o que rodou" tiram ligações e depois os nós que deixaram de ser alcançados (`filterPath`, `index.html:7679-7692`).
- **O que passa do teto:** em `/api/calls`, a ligação vira um `UnresolvedCall` com `reason: "node_limit"` e o alvo que teria (`v2.rs:541-557`). Em `/api/used-by`, o nó fica fora e `truncated` fica `true`. Mas os usos diretos da semente estão sempre todos em `links` (`uses.rs:117`, `:384`).
- **O que se segue para a camada seguinte:**
  - em `/api/calls`, só o que não é `homonym` nem `decorates`; um `instantiates` segue para o que ele roda, não para a classe (`v2.rs:564-567`);
  - em `/api/used-by`, só os usos `linked`, e nunca um em decorador (`uses.rs:337-349`).

**O que devolvem por ligação:** os campos de `CallLink`, `UnresolvedCall`, `Use` e `Aside` estão na parte 3, seção G; o mapa de cada valor para cheia, tracejada e lacuna, na parte 3, seção C. Em resumo, pelo código (verificado, sem refazer):
- **Cheia:** `resolution` diferente de `homonym` (`index.html:7527`). Na vista dos usos, `use: "linked"`.
- **Tracejada:** `resolution: "homonym"`. Na vista das chamadas é desenhada; na vista dos usos, o homônimo por nome (`possible_homonym`) **nunca é desenhado**, só contado e listado (`uses.rs:308-309`, `index.html:7683`). Só o `possible` pelo tipo é desenhado tracejado.
- **Lacuna:** não vira linha. Em `/api/calls`, vai para `unresolved` com `reason` (`above_candidate_limit`, `no_candidate_in_project`). Em `/api/used-by`, vai para as listas à parte (`above_limit`, `abstract_calls`, `ruled_out`).
- **Homônimos:**
  - em `/api/calls`, uma chamada com *n* alvos admitidos são *n* `CallLink` com a mesma `occurrence`, todas `homonym` (`v2.rs:538-600`); `candidates` é a contagem de arestas de nome, que pode diferir de *n* (MAP-O17);
  - em `/api/used-by`, cada uma é um `Use` com `use: "possible"` (`uses.rs:252`).

**Os ids que saem na resposta** (verificado, pela construção e pela resposta real abaixo):

| Campo | Forma | Construído em |
|---|---|---|
| nó de símbolo (`seed`, `from`, `to`, `nodes[].id`, `via`, `runs`, `abstract_method`) | `src:<sha256 do caminho>:<sha256 dos bytes do arquivo>:<tipo>:<byte inicial>:<byte final>` | `lib.rs:271` (o `src:`), `extractors/python.rs:790`, `extractors/rust.rs:235` |
| ocorrência (`occurrence`) | `src:…:…:occurrence:<tipo da ocorrência>:<byte inicial>:<byte final>` | `graph.rs:321` |
| aresta (`candidate_edge`) | `edge:<sha256 de (de, para, tipo, resolução, evidência)>` | `v2.rs:127-130` |
| `evidence.source_id` | `src:<sha256 do caminho>:<sha256 dos bytes>` | `lib.rs:271` |

Leitura minha: todos os ids carregam o hash dos bytes do arquivo inteiro. Ver MAP-O103.

**Exemplo real no Healthchecks a partir de `views.ping`** (verificado, na cópia, run `20261118-061046`):
- A semente é `ping` (`hc/api/views.py:196`), id `src:627a4823…:d0121156…:function:6860:9238`; há um só símbolo `function` com esse rótulo no grafo.
- **`POST /api/calls`, profundidade 1:** 12 nós, 41 ligações, 11 sem ligação, `truncated: false`. Por chamada escrita:

  | Linha em `views.py` | Texto | Resposta | Desenho |
  |---|---|---|---|
  | 220 | `valid_ip` | `unique` → `valid_ip` | cheia |
  | 238, 240, 242 | `match_keywords` | `unique` → `hc/lib/string.py:54` | cheia |
  | 251 | `is_valid_uuid_string` | `unique` → `hc/lib/string.py:50` | cheia |
  | 207 | `Check.objects.get(code=code)` | `homonym` (7) → os 7 `get` de classes de teste (`ListChannelsTestCase.get`, …) | tracejada |
  | 215, 225, 227 | `headers.get(..)` | o mesmo: `homonym` (7), os 7 `get` de teste | tracejada |
  | 249 | `request.GET.get("rid")` | o mesmo | tracejada |
  | **255** | **`check.ping(…)`** | **`homonym` (1)** → `Check.ping` (`hc/api/models.py:493`) | **tracejada, não seguida** |
  | 209, 212, 222, 252, 253, 257, 259, 216, 221, 223, 237 | `HttpResponseNotFound`, `len`, `UUID`, `remote_addr.split`, `body.decode`, … | `no_candidate_in_project` | lacuna (lista) |

  - **Profundidade 2:** os mesmos 12 nós e 41 ligações; só sobem para 16 as sem ligação (as de `valid_ip`, `match_keywords` e `is_valid_uuid_string`).
  - `Check.ping` **não é seguido**, porque é `homonym` (`v2.rs:567`). Os 7 `get` de teste também não.
  - Uma ligação `unique` sai com `basis: "graph_edge"`, `relation: "calls"`, `candidate_edge: "edge:387be4da…"` e a `evidence` do lugar da chamada (`views.py:220`, bytes 7660-7668).
- **`GET /api/used-by` de `ping`, profundidade 1 e 2** (resposta igual):
  - 1 uso `linked` (`unique`), de `ping_by_slug` (`views.py:300`);
  - `ruled_out: 4`: as chamadas `check.ping(..)` de `views.py:255`, `smtpd.py:91` e `test_ping_details.py:130` e `:133`, descartadas para esta função (são de `Check.ping`).
- **`GET /api/used-by` de `Check.ping`, profundidade 1:** `linked: 0`, `possible_homonym: 4`, `ruled_out: 1`.
  - Os 4 possíveis são as 4 chamadas acima, todas `homonym` com 1 candidata. Pela regra da página, nenhuma é desenhada.
- **A verdade validada diz outra coisa:**
  - HC-76 (`amostra-hc.json:1709-1727`, `views.py:255`) e HC-108 (`smtpd.py:91`) têm `alvo: Check.ping`; F6 (`fatos.json:12`) também;
  - UB-8 (`amostra-usos.json:122-134`) dá os 4 usos de `Check.ping` como `usos`, ligados.
  - Ver MAP-O101.

### B. Como as fixtures casam com o grafo

**A chave `ocorrencia` (`occKey`)** (verificado):
- `occKey = ev => "${ev.path}@${ev.start_byte}-${ev.end_byte}"` (`lib.js:92`): **caminho e faixa de bytes** da evidência da aresta `observes`, a mesma do nó de ocorrência. O comentário diz "the same in any run of the same source" (`lib.js:91`, diz ser).
- **Como o portão acha cada chamada:**
  1. monta a população por essa chave (`pool`, `lib.js:95-106`; `byKey`, `portao.js:233`);
  2. para as entradas fora da população, procura em todas as arestas `observes` cuja chave coincida (`portao.js:237-245`);
  3. a pergunta à rota é por id: `POST /api/calls` com o dono, profundidade 1, e casa por `occurrence === id` (`lib.js:109-125`). O id vem do grafo do run, nunca da fixture.
- **Como compara com a verdade:** pelo rótulo do alvo, `show = t => "${t.label} (${t.at})"` (`portao.js:28`), com `at` = caminho e **linha** da aresta `declares` do alvo (`lib.js:87`). A verdade é escrita no mesmo formato (ex.: `"Check.ping (hc/api/models.py:493)"`).

**O que cada fixture usa para casar** (verificado; contagens por script sobre os JSON):

| Fixture | Entradas | Quem lê | Casa a chamada por | Casa a verdade por |
|---|---|---|---|---|
| `amostra-hc.json` | 171 (hc) | `portao.js:236` | `ocorrencia` (caminho + bytes) | rótulo (caminho:linha) em 107; `externo` nas outras |
| `amostra-rt.json` | 70 (rt) | `portao.js:236` | idem | rótulo em 54 |
| `estrato-unique.json` | 30 (15 hc, 15 rt) | `gabarito/medir.js:452-465` (calibração); o portão não lê | `ocorrencia` (caminho + bytes) | rótulo em 27 |
| `amostra-usos.json`, `simbolos` | 28 (18 hc, 10 rt) | `usesSample`, `portao.js:185-212` | o símbolo por rótulo (caminho:linha) (`:189-192`); cada uso por `caminho:linha` da evidência (`:188`) | as listas `usos`, `possiveis`, `so_nome` em `caminho:linha` |
| `amostra-usos.json`, `pares` | 40 (20 hc, 20 rt) | **nenhum leitor achado** (MAP-O106) | — | — |
| `fatos.json` | 26 (hc) | `facts`, `portao.js:268-291` | o fato pelo `id` no `facts.jsonl` do projeto; o dono por `symbol_name`, `path` e `declaration_line` do fato (`:276-279`); a chamada por **linha + começo do texto** (`:282`, `matches`, `:26`) | rótulo |
| `niveis.json` | 162 (134 py, 28 rs; sintéticos) | `levels`, `portao.js:110-139` | o dono por rótulo exato (`:120`); a chamada por linha + texto (`:121`) | rótulo |

**Nenhuma fixture guarda id**: `grep -c "src:\|edge:"` dá 0 nas seis (verificado).

**Quantas quebrariam** (contagem verificada; o que é "quebrar" é leitura minha, pelo casamento acima):

1. **Os bytes de um arquivo.** Uma edição desloca os bytes, e talvez as linhas, de tudo o que vem depois dela no arquivo.
   - Quebram as chaves `ocorrencia` depois do ponto e, se a edição muda o número de linhas, os rótulos `(caminho:linha)`, os usos `caminho:linha` e os fatos (`declaration_line`, `linha`). Isso a parte 7 viu com os fatos, ao pôr uma linha no topo de `views.py`.
   - As fixtures citam **180 arquivos** em **325 entradas** (como chamada, alvo, símbolo, uso ou fato).
   - O pior caso é uma linha a mais no topo do arquivo mais citado:

     | Arquivo | Entradas que o citam |
     |---|---|
     | `hc/api/models.py` | 52 |
     | `hc/accounts/models.py` | 20 |
     | `hc/api/views.py` | 19 |
     | `src/object.rs` | 18 |
     | `hc/api/management/commands/sendalerts.py` | 14 |
     | `src/world.rs` | 14 |

   - Uma edição no fim do arquivo não quebra nenhuma: muda os ids de todos os nós do arquivo (MAP-O103), mas as fixtures não usam id.
2. **O formato dos ids.** **0 entradas** quebram (nenhuma guarda id). Há dois efeitos de lado:
   - `amostra.js` sorteia a amostra pela ordem do sha256 do id da ocorrência (`lib.js:103`, `amostra.js:30`), então um novo sorteio com outro formato daria outra amostra (MAP-O105). O `estrato-unique.js` sorteia pela `occKey` com semente (`estrato-unique.js:110`, `:120`) e não muda.
   - As saídas do gabarito guardam o id do Librarian junto (`gabarito/librarian.js:67`), mas o casamento com as réguas é por caminho e bytes (`medir.js:61`, `:88-95`).
3. **O leitor de Python.** No pior caso (um leitor novo, com outra convenção), quebram as **364 entradas** de hc e py lidas pelo portão ou pelo gabarito, mais as 20 `pares` hc sem leitor. Cada uma depende do leitor por um destes três pontos:
   - **a faixa de bytes da ocorrência:** 171 + 15 entradas (`amostra-hc`, `estrato-unique` hc). Hoje uma chamada simples tem a faixa só do nome, e uma de método, a do texto inteiro (é o que `matchSpan` acomoda, `medir.js:88-95`);
   - **o rótulo do símbolo e a linha da declaração:** a verdade de 107 + 14, os 18 símbolos de `amostra-usos`, os donos dos 134 casos `py` de `niveis`. O formato `Classe.metodo` vem do leitor;
   - **o texto da ocorrência na primeira linha:** os 26 fatos e os 134 casos `py`.
   - O leitor de Rust tem o mesmo papel para as 70 + 15 + 10 + 28 entradas de rt e rs.

**Leitura minha: como remapear sem perder a verdade.**
- **A verdade não é sobre ids, é sobre o código-fonte de um commit:** o Healthchecks em `6c05a7a` e o ray tracer no commit do run. Primeiro passo: não editar esses fontes enquanto a verdade for usada, e registrar em cada fixture o commit de origem e o hash do trecho (`excerpt_sha256`, que a evidência já tem: `graph.rs:24-33`).
- **Remapear por âncora de conteúdo, não por id:**
  - a chamada por (caminho, começo da faixa, texto), aceitando um fim diferente, como `matchSpan` já faz;
  - o alvo por (caminho, linha da declaração, último segmento do nome).
  - O id novo (SCIP ou outro) fica ao lado da chave antiga, sem trocá-la, até a conferência fechar.
- **Toda entrada sai com um estado:** remapeada, ambígua (mais de uma ocorrência na âncora) ou não achada. Nenhuma some em silêncio. As ambíguas e as não achadas voltam para o usuário validar.
- **As validações viram dados de ligação:** cada verdade da fixture vira, depois de remapeada, uma linha no futuro campo de validação humana da ligação guardada, com a origem (`HC-76`, `UB-8`…) e quem validou (`verdade_validada_por`), que as fixtures já trazem.

### C. As rotas usadas pela página

**Método:** `grep` de `'(GET|POST|PUT|DELETE)', '/api/…'` em `index.html`, contra o `match` de `main.rs:112-275`. Pega toda chamada feita pela função `api` (`index.html:2965`). Não pega uma rota montada por concatenação, se houver; a listagem bateu com todas as rotas do servidor, menos duas.

**Destino:** proposta, para validar.
- **Front** = entra no front simples (navegar por nó, quem chama e o que é chamado, validar ligação).
- **Agente** = vai para um agente.
- **Sai** = sai.

| Rota | O que faz | Rota em | Chamada em | Destino proposto |
|---|---|---|---|---|
| `GET /api/status` | studio de pé, pasta de dados, LLM, modelos, skills | `main.rs:114-120` | `index.html:3042` | **Front**, só `studio` e `data`; LLM, modelos e skills → **Agente** |
| `GET /api/browse` | lista pastas para escolher o projeto | `main.rs:121` | `:8150` | **Front** |
| `POST /api/project` | abre (registra) um projeto pela raiz | `main.rs:122` | `:3085` | **Front** |
| `GET /api/project` | o projeto e os runs | `main.rs:123` | `:3290`, `:3343` | **Front** |
| `PUT /api/project` | grava as configurações (política, critérios, comandos) | `main.rs:124-128` | `:3313`, `:3660` | **Agente** (são do envio e dos comandos) |
| `POST /api/generate` | gera a edition e o grafo de um run | `main.rs:129` | `:3341` | **Front** |
| `GET /api/graph` | o `graph-v2.json` inteiro | `main.rs:176-180` | `:3489` (cidade e busca, `showGraph`, `:2654`) | **Front**, com ressalva: hoje são 153 MB no Healthchecks (MAP-O107); para navegar por nó bastaria uma busca no servidor (leitura minha) |
| `POST /api/calls` | o que um símbolo chama (percurso) | `main.rs:137-146` | `:7589` | **Front** (é o percurso) |
| `GET /api/used-by` | quem usa um símbolo (percurso inverso) | `main.rs:130-136` | `:7592` | **Front** |
| `POST /api/ask` | prepara uma pergunta pelo léxico | `main.rs:184-188` | `:4279` | **Agente** |
| `POST /api/gathered-question` | pergunta sobre declarações juntadas à mão | `main.rs:155-163` | `:4275`, `:4277`, `:6641` | **Agente** (é a entrega por contrato a partir de nós informados; o contrato novo substitui) |
| `POST /api/continue` | continua uma pergunta anterior | `main.rs:196-200` | `:4330` | **Agente** |
| `POST /api/send` | envia o pacote a um modelo | `main.rs:189` | `:5153` | **Agente** |
| `POST /api/paste` | cola uma resposta e confere | `main.rs:191-195` | `:5192` | **Agente** |
| `POST /api/review` | revisão humana de uma claim, promove fato | `main.rs:201-211` | `:5881`, `:6822` | **Agente** (valida claim, não ligação) |
| `GET /api/facts` | o acervo de fatos | `main.rs:212` | `:5934`, `:6466` | **Agente** |
| `GET /api/turns` | as perguntas gravadas | `main.rs:181` | `:3502`, `:5177`, `:6796`, `:6827`, `:6907` | **Agente** |
| `DELETE /api/turn` | apaga uma pergunta | `main.rs:251-254` | `:5551` | **Agente** |
| `GET /api/evidence` | pacote gravado e H1 a H4 de agora | `main.rs:183` | `:6457`, `:6663` | **Agente** |
| `POST /api/envelope/suggest` | sugere o envelope de uma mudança | `main.rs:164-169` | `:4969`, `:6846`, `:6874` | a decidir na Parada 2 (E) |
| `GET /api/inventory` | operações (banco, rede, arquivo…) dentro de laços (`inventory.rs:1-6`) | `main.rs:170` | `:6121` | **Agente** (investigação de desempenho) |
| `POST /api/inventory/investigate` | evidência proposta para um achado do inventário | `main.rs:171-175` | `:4767` | **Agente** |
| `GET /api/commands` | comandos do perfil, mais o Medir tudo e as contagens manuais | `main.rs:214-220` | `:7322` | **Agente** (Parada 2, F e G) |
| `POST /api/commands/approve` | aprova um comando exato | `main.rs:221-224` | `:7346` | **Agente** |
| `POST /api/commands/run` | roda um comando, opcionalmente com o diff de uma resposta | `main.rs:225-233` | `:5813`, `:7351` | **Agente** (Parada 2, G) |
| `GET /api/executions` | execuções gravadas | `main.rs:234` | `:6122`, `:7323` | **Agente** |
| `POST /api/instrument/run` | o Medir tudo | `main.rs:235-238` | `:6229` | **Agente** (Parada 2, F) |
| `GET /api/hotspots` | pontos quentes da última medição | `main.rs:239-245` | `:6215` | **Agente** |
| `GET /api/measure-detail` | detalhe da medição | `main.rs:246` | `:6310` | **Agente** |
| `POST /api/performance-question` | pergunta de desempenho | `main.rs:247-250` | `:6356`, `:6396` | **Agente** |
| `POST /api/ladder` | a Escada | `main.rs:190` | `:6911` | **Agente** ou **Sai** (Parada 2, G) |
| `POST /api/lexicon/suggest` | propõe palavras do léxico (com LLM ou manual) | `main.rs:255-263` | `:8040` | **Agente** |
| `POST /api/lexicon/check` | confere uma proposta de léxico | `main.rs:264-268` | `:8055` | **Agente** |
| `POST /api/project/export` | exporta o perfil do projeto para arquivos | `main.rs:269-272` | `:8103`, `:8106` | **Sai** |
| `POST /api/path-questions` | uma pergunta por ponto do percurso | `main.rs:147-154` | **nenhuma** (só testes: `store.rs:2511`, `:6483-6484`) | **Sai** (MAP-O108) |
| `GET /api/modelfiles` | a biblioteca de modelos | `main.rs:274` | **nenhuma** (a página lê os modelos em `/api/status`) | **Sai** |

**O que o front simples precisaria e a página não tem** (leitura minha):
- uma rota para **gravar** a validação de uma ligação. `/api/review` grava a de uma claim (`main.rs:201-211`), não a de uma ligação;
- um id de ligação estável para receber essa validação (MAP-O109).

### D. Observações e perguntas

## Observações novas (Parada 1)

- **MAP-O100.** Há dois "quem usa":
  - a rota responde pelo inverso da regra (`UseIndex::used_by`, `uses.rs:310`; `main.rs:134-135`);
  - o envelope e o Medir tudo usam o antigo `Graph::used_by`, só por aresta de nome (`v2.rs:186-261`): o envelope filtra `candidates == 1` (`envelope.rs:283-284`), e o `instrument.rs:292` monta o grafo de novo do catálogo (`instrument.rs:287`).
  - *Leitura minha, a conferir por execução na Parada 2 (E):* as 4 chamadas `check.ping` com 1 candidata contam como "quem chama" `Check.ping` no envelope, enquanto a página não as desenha.
- **MAP-O101.** O caminho principal de um ping, `views.ping` → `Check.ping` (`views.py:255`), validado pelo usuário como ligação certa (HC-76, F6, UB-8), sai como `homonym` com 1 candidata:
  - na vista das chamadas é tracejada e **não é seguida** (`v2.rs:567`), então a profundidade 2 a partir de `views.ping` não passa de `Check.ping`;
  - na vista dos usos de `Check.ping`, os 4 usos validados ficam em `possible_homonym` e **nenhum é desenhado** (`index.html:7683`).
  - O percurso para logo no primeiro passo do fluxo principal. A anotação `check: Check | None` está em `views.py:201` (justificativa do HC-76).
- **MAP-O102.** Na mesma resposta, `Check.objects.get(..)`, `headers.get(..)` e `request.GET.get(..)` (5 chamadas) saem como `homonym` com os mesmos 7 alvos, todos métodos `get` de classes de teste. Os `pares` PH de `amostra-usos.json` registram o mesmo caso como "não pode rodar" (ex.: PH-1, "Manager.get do Django").
- **MAP-O103.** Todo id de nó carrega o sha256 do arquivo inteiro (`lib.rs:271`) e a faixa de bytes (`python.rs:790`, `rust.rs:235`, `graph.rs:321`). Toda aresta carrega o hash da evidência (`v2.rs:127-130`). Um byte a mais no fim de um arquivo renomeia todos os nós dele e todas as arestas com evidência ali. O `chosen` de `/api/calls` é um mapa por id de ocorrência (`main.rs:142`): uma escolha feita num run não vale no run seguinte se o arquivo mudou (leitura minha, pela chave).
- **MAP-O104.** As fixtures não guardam id (`grep` de `src:`/`edge:` = 0 nas seis). A verdade está ancorada em caminho + bytes (`lib.js:92`) e em rótulo (caminho:linha) (`portao.js:28`). Sobrevivem a uma troca do formato do id; não sobrevivem a uma edição do fonte nem a outra convenção do leitor (seção B).
- **MAP-O105.** O sorteio de `amostra.js` ordena pelo sha256 do id da ocorrência (`lib.js:103`, `amostra.js:30`): com outro formato de id, o mesmo comando sorteia outra amostra. O de `estrato-unique.js` usa a `occKey` com semente (`:110`) e se repete.
- **MAP-O106.** Os 40 `pares` de `amostra-usos.json` (validados em 25/11) não têm leitor:
  - o `grep` de `pares` nos `.js` de `tools/precisao/` (fora `node_modules`) só acha `pares_em_outra_thread` (`medir.js:635`), outra coisa;
  - o `grep` de `amostra-usos` em `crates/` e `tools/` só acha `portao.js`, que lê `simbolos`.
  - O método não pega uso manual nem leitor fora do repositório.
- **MAP-O107.** `/api/graph` devolve o `graph-v2.json` inteiro (`main.rs:176-180`): 153.198.416 bytes no Healthchecks (61.506 nós, 116.928 arestas) e 20.821.823 no ray tracer. A página o carrega ao abrir um run (`index.html:3489`).
- **MAP-O108.** Duas rotas do servidor sem chamada na página: `/api/path-questions` (`main.rs:147-154`; só nos testes de `store.rs`) e `/api/modelfiles` (`main.rs:274`). Mesmo método e mesmo limite da seção C.
- **MAP-O109.** Uma ligação não tem id próprio na resposta. O que mais se aproxima é `candidate_edge`, o id da aresta de nome:
  - ele é `null` quando o alvo vem do tipo, sem aresta (parte 3, seção C);
  - ele muda com qualquer byte do arquivo (MAP-O103).
  - Hoje só (`occurrence`, `to`) identifica uma ligação, e os dois também mudam com os bytes.

## Perguntas (Parada 1)

- **MAP-Q27.** A ligação guardada terá identidade própria? Por exemplo, ocorrência + alvo, nos ids novos. Ou herdará o `candidate_edge`, que não existe nos alvos por tipo e muda com qualquer byte (MAP-O109)?
- **MAP-Q28.** A chave da ocorrência no id novo será por bytes, como a `occKey` das fixtures, ou por linha e coluna, como as ocorrências do SCIP? A resposta decide se a remapeação das fixtures (seção B) é direta ou passa por conversão.
- **MAP-Q29.** O homônimo de 1 candidata com verdade validada (HC-76, UB-8): ao guardar as ligações, a verdade entra direto como validação humana, e a ligação passa a cheia? Ou a ligação fica como a regra a deu (lacuna, pela parte 3) e a validação fica ao lado?
- **MAP-Q30.** Os 40 `pares` sem leitor (MAP-O106): entram na carga inicial do campo de validação, como "não pode rodar", ou ficam só como registro?
- **MAP-Q31.** O front simples precisa da vista do grafo inteiro (a cidade, 153 MB no Healthchecks) ou basta uma busca de nó no servidor?
- **MAP-Q32.** A remapeação das fixtures para o id novo entra no mesmo passo que guarda as ligações, ou antes, para que o portão continue medindo durante a troca?

---

## Execução (Parada 1)

Tudo no Git Bash. `S` é o scratchpad da sessão.

1. **Original antes**, pelo comando de `docs/reports/piloto-1b/dados/p1/original-before.sha256-agregado.txt`:
   - healthchecks `61cd25c1…5ca3d5` (932 arquivos);
   - renderer `612cdbf6…f3ecc` (42), os mesmos das partes 3, 6 e 7.
2. **Cópia:** `cp -r .studio/projects $S/p8/root/.studio/` e `cp -r modelfiles $S/p8/root/modelfiles`.
3. **Binário:** `cargo build --release --locked -p librarian-studio` (recompilou); `git status --porcelain` vazio depois.
4. **Studio sobre a cópia:** `LIBRARIAN_ROOT=$S/p8/root target/release/librarian_studio.exe --port 8798`. O log confirmou "Dados: …\scratchpad\p8\root\.studio".
5. **Pedidos** (só leitura, nenhum modelo):
   - `POST /api/calls` e `GET /api/used-by` de `views.ping`, nas profundidades 1 e 2;
   - `GET /api/used-by` de `Check.ping` (id tirado da resposta de `/api/calls`), na profundidade 1.
   - As respostas ficaram em `S/p8/out`, resumidas por `node -e` (só lê).
6. **Fixtures:** contagens por `node -e` sobre os seis JSON e o `facts.jsonl` da cópia (só lê).
7. **Fim:** o studio da cópia foi encerrado. O hash do original foi refeito, com os mesmos dois valores e contagens do passo 1. `git status --porcelain` vazio. A cópia foi apagada (`rm -rf $S/p8/root`).

---

## Em palavras simples

- **O caminho de uma pergunta "o que isto chama?" não usa nada guardado.** O servidor recalcula tudo a cada pedido, a partir do código e do grafo de nomes. O limite é 6 passos e 120 caixas; não há limite por passo.
- **No Healthchecks, a partir de `views.ping`, o caminho para logo no primeiro passo.** A chamada principal, `check.ping(...)`, que o usuário já conferiu como certa, aparece tracejada e não é seguida. Na vista inversa ("quem usa `Check.ping`?") nem aparece desenhada.
- **As fixtures (a verdade conferida) não dependem dos ids do grafo.** Elas apontam para o lugar no arquivo (caminho e posição em bytes) e para o nome com a linha. Por isso:
  - trocar o formato dos ids não estraga nenhuma;
  - editar um arquivo do projeto de teste estraga as que vêm depois da edição: até 52, no arquivo mais citado;
  - trocar o leitor de Python pode estragar as 364 de Python, se ele mudar a forma de marcar as chamadas ou os nomes.
- **Para levar a verdade para os ids novos,** o caminho mais seguro é procurar cada chamada pelo mesmo lugar e texto no código. O que não for achado, ou for achado duas vezes, volta para o usuário.
- **A página chama 34 rotas.** Só umas oito servem ao front simples: abrir projeto, gerar, buscar nó, "o que chama", "quem usa". O resto é pergunta, envio, medição e escada: vai para agentes ou sai. Falta uma coisa que o front novo vai precisar: um lugar para gravar "esta ligação está certa".
