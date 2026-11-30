# Mapeamento do repositório — parte 8: percurso, fixtures, envelope, Medir, Escada e Régua

**Estado:** Parada 1 avaliada pelo usuário em 30/11/2026 (com os ajustes pedidos, já feitos); Parada 2 a validar.

**Data:** 30/11/2026. **Base:** `main` em `09c950d` (worktree limpa no início); a Parada 2, em `f940539`. **Só leitura**: nenhum código, teste, fixture, `.studio`, Healthchecks ou ray tracer foi alterado. Nenhum LLM foi chamado. O studio rodou só sobre uma **cópia** da `.studio`, no scratchpad da sessão. No fim, o original foi conferido e a cópia, apagada (seção "Execução").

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
- **Contrato** = fica no back-end do Librarian, sai da página e passa a ser chamado pelos agentes (ajuste pedido na avaliação da Parada 1, 30/11/2026).
- **Agente** = sai do Librarian e vai para um agente.
- **Sai** = sai.

**Revisão com o destino "Contrato"** (proposta). Mudaram de destino:
- `/api/ask`, `/api/gathered-question`, `/api/evidence`, `/api/paste` e `/api/lexicon/check`: de **Agente** para **Contrato**.
- `/api/envelope/suggest`: de "a decidir" para **Contrato**, só a parte mecânica (seção E).

Leitura minha, o motivo de cada um:
- `/api/ask` e `/api/gathered-question` montam e gravam o pacote. É a entrega por contrato a partir de nós.
- `/api/evidence` e `/api/paste` são as conferências H1 a H4 e a das claims (parte 7). O agente as chama; elas não chamam modelo.
- `/api/lexicon/check` é o portão do léxico, que fica no Librarian (decisão 12). Já o `/api/lexicon/suggest` chama um modelo e continua **Agente**.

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
| `POST /api/ask` | prepara uma pergunta pelo léxico | `main.rs:184-188` | `:4279` | **Contrato** (era Agente) |
| `POST /api/gathered-question` | pergunta sobre declarações juntadas à mão | `main.rs:155-163` | `:4275`, `:4277`, `:6641` | **Contrato** (era Agente): é a entrega por contrato a partir de nós informados |
| `POST /api/continue` | continua uma pergunta anterior | `main.rs:196-200` | `:4330` | **Agente** |
| `POST /api/send` | envia o pacote a um modelo | `main.rs:189` | `:5153` | **Agente** |
| `POST /api/paste` | cola uma resposta e confere | `main.rs:191-195` | `:5192` | **Contrato** (era Agente): a conferência fica |
| `POST /api/review` | revisão humana de uma claim, promove fato | `main.rs:201-211` | `:5881`, `:6822` | **Agente** (valida claim, não ligação) |
| `GET /api/facts` | o acervo de fatos | `main.rs:212` | `:5934`, `:6466` | **Agente** |
| `GET /api/turns` | as perguntas gravadas | `main.rs:181` | `:3502`, `:5177`, `:6796`, `:6827`, `:6907` | **Agente** |
| `DELETE /api/turn` | apaga uma pergunta | `main.rs:251-254` | `:5551` | **Agente** |
| `GET /api/evidence` | pacote gravado e H1 a H4 de agora | `main.rs:183` | `:6457`, `:6663` | **Contrato** (era Agente) |
| `POST /api/envelope/suggest` | sugere o envelope de uma mudança | `main.rs:164-169` | `:4969`, `:6846`, `:6874` | **Contrato**, sem a parte medida (seção E) |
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
| `POST /api/lexicon/check` | confere uma proposta de léxico | `main.rs:264-268` | `:8055` | **Contrato** (era Agente): portão do léxico, decisão 12 |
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
  - **Conferida na Parada 2 (E): a leitura estava errada.** As 4 chamadas **não** entram no envelope: cada uma tem 2 arestas de nome (`views.ping` e `Check.ping`), e o filtro `candidates == 1` as tira. Ver MAP-O110.
- **MAP-O101.** O caminho principal de um ping, `views.ping` → `Check.ping` (`views.py:255`), validado pelo usuário como ligação certa (HC-76, F6, UB-8), sai como `homonym` com 1 candidata:
  - na vista das chamadas é tracejada e **não é seguida** (`v2.rs:567`), então a profundidade 2 a partir de `views.ping` não passa de `Check.ping`;
  - na vista dos usos de `Check.ping`, os 4 usos validados ficam em `possible_homonym` e **nenhum é desenhado** (`index.html:7683`).
  - O percurso para logo no primeiro passo do fluxo principal. A anotação `check: Check | None` está em `views.py:201` (justificativa do HC-76).
  - **Conferido pelo usuário (30/11/2026)** no código: `views.py:198-209` e `:255`, `models.py:192` e `:493`, `v2.rs:564-567`, `amostra-hc.json:1709-1727` e `envelope.rs:283-284`. Os seis pontos bateram.
  - **Resposta do usuário (30/11/2026): decisão 36.**
    - A tracejada sem visto não é seguida. Ela é entregue como ponta "não seguida", com as candidatas e o motivo.
    - O agente pede para continuar, como pedido de mais evidência no ciclo da lacuna, até 3 vezes.
    - Variante a confirmar no desenho: o agente pode pedir "seguir todas as tracejadas" como opção do pedido. O padrão é parar.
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
- **MAP-Q29.** O homônimo de 1 candidata com verdade validada (HC-76, UB-8): ao guardar as ligações, a verdade entra direto como validação humana, e a ligação passa a cheia? Ou a ligação fica como a regra a deu e a validação fica ao lado?
  - **Correção (30/11/2026).** A versão anterior dizia "como a regra a deu (lacuna, pela parte 3)". As duas coisas são verdade, em camadas diferentes:
    - **hoje o código a desenha tracejada**: `dashed = l => callsMode() ? l.resolution === 'homonym' : …` (`index.html:7527`); a resposta real traz `resolution: "homonym"` (seção A, `views.py:255`); a página tem até o texto próprio `homonymOne` (`index.html:1259`);
    - **"lacuna" era a proposta da parte 3 para o modelo**, não o estado de hoje: na tabela da seção C do 03 (`03-ligacoes.md:162`), a linha "`homonym` com uma só candidata" diz "Hoje: tracejada" e "No modelo: lacuna".
    - A pergunta é sobre o que o código dá hoje: tracejada.
  - **Resposta do usuário (30/11/2026): decisão 35.**
    - O homônimo de 1 candidata com verdade validada **fica tracejado**.
    - A validação humana fica ao lado, num campo próprio da ligação guardada: quem validou, quando, o commit e a origem (como HC-76 ou UB-8).
    - O visto não promove a linha a cheia. O percurso segue a tracejada com visto, com um selo.
    - O visto fica "a revisar" se surgir outro candidato ou se o trecho mudar.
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

## Parada 2

**Decisões que valem para esta parada** (o texto foi confirmado pelo usuário; o Project não foi lido):
- **35:** o homônimo de 1 candidata com verdade validada fica tracejado, com o visto ao lado (resposta à MAP-Q29);
- **36:** a tracejada sem visto não é seguida (ao lado da MAP-O101);
- **12:** o portão do léxico fica no Librarian;
- **23:** na dúvida, o código fica sem uso;
- **31:** medir o buraco do recorte por campo.

**Fora desta parada:** por que a regra não usa a anotação `check: Check | None`, e a contagem das tracejadas por causa. Os dois vão numa sessão própria.

### E. O envelope

**Da rota ao cálculo** (verificado):
1. `POST /api/envelope/suggest` (`main.rs:164-169`) recebe `key`, `run` e `nodes`.
2. `Store::suggest_envelope` (`store.rs:596-600`) lê a medição mais recente do run, se houver, e chama `suggest_with` (`store.rs:606-639`). Esse lê:
   - a edition (`Catalog::load`, `:607`);
   - os pontos quentes da medição (`:608-611`);
   - o inventário com as regras do projeto (`:612`);
   - os fatos do acervo, presos a cada item pelo caminho, nome e linha da declaração (`:614-628`).
3. O cálculo é `suggestion::answer` (`crates/librarian-evidence/src/suggestion.rs:72-82`), nesta ordem:
   - `envelope::candidates` (`envelope.rs:172-335`);
   - `trait_impls` (`:382-410`);
   - `select` (`:442-484`);
   - `behavior` (`:486-520`);
   - `notes` (`:528-558`).
4. **"Sugerir" grava:** cada chamada publica um registro imutável em `runs/<run>/suggestions/<sha256>.json` (`store.rs:631-636`). Ver MAP-O119.

**O que entra:** só os ids das declarações escolhidas. Precisa de pelo menos uma, todas desta edition (`envelope.rs:173-175`). O teto é `BUDGET_BYTES = 6 * 1024` (`envelope.rs:21`) e `MAX_GATHERED = 16` itens (`store.rs:179`).

**O que sai** (`Selection`, `envelope.rs:110-124`):
- `items` e `left_out`, cada um com o papel, os bytes, as chamadas na medição e o motivo de ficar de fora;
- `gaps`;
- `behavior`;
- `notes` (o texto para o modelo);
- `budget_bytes`, `used_bytes`, `measured` e `limits`.

**Cada arquivo** (verificado):

| Arquivo | O que faz | O que lê | O que devolve |
|---|---|---|---|
| `envelope.rs` | Junta as candidatas por regras fixas sobre nomes escritos, dá a cada uma um papel, enche o orçamento e escreve as notas | o catálogo, o grafo de nomes e o grafo `v2`, refeitos do catálogo (`:189`, `:217`, e de novo em `behavior`, `:487`), o `Resolver` via `calls_from` (`:225`), o `used_by` antigo (`:283`), o inventário e a medição | `Candidates` e depois `Selection` |
| `owner.rs` | Contexto de dono de um método (G6d): o tipo dono, os campos que o método lê (`self.<campo>`) e quem escreve esses campos (`owner_context_up_to`, `:136-258`). Também serve ao `prepare` (`prepare.rs:137`, `:149`) | o grafo de nomes, a sintaxe de dono do perfil (`OwnerSyntax`, `extractors/mod.rs:73-91`) | `OwnerContext`: `added` (`owner_type`, `field_writer`), `not_followed` (escritas por receptor de tipo desconhecido) |
| `inventory.rs` | Operações achadas por regras sobre nomes escritos (banco, leitura preguiçosa, matemática, arquivo, rede, trava, escrita de módulo) e os laços que as contêm, direto ou por cadeia de até `MAX_CHAIN = 6` chamadas (`:1-6`, `:18`) | o grafo, as regras embutidas e as do projeto, o `Resolver` (`:506`) | `Inventory` (`:97-119`): `operations`, `symbols`, `loops`, contagens, `declarations`, `limits` |

**As razões e os papéis** (verificado):
- **Razões** (`Reason.code`, `envelope.rs:139-141`): `chosen`, `owner_type`, `field_writer`, `called`, `return_type`, `called_owner`, `decorator`, `called_measured`, `caller`, `test_caller`, `type_reference`, `trait_impl` e `header`.
- **Papéis** (`role_of`, `:412-425`):

  | Papel | De quais razões | Ordem | Texto do motivo (`NOTE_ROLES`, `:522-523`) |
  |---|---|---|---|
  | `target` | `chosen` | 0 | "alvo da mudança" |
  | `origin` | `owner_type`, `field_writer`, `trait_impl` | 1 | "origem: declara ou escreve o que um alvo lê" |
  | `support` (topo de arquivo) | `header` | 1 | "apoio: tipo ou topo de arquivo para compreender os alvos" |
  | `cost` | `called` ou `called_measured`, **só se a medição diz que rodou** | 2 | "custo: rodou na medição, é chamado por um alvo" |
  | `path` | `caller` | 3 | "caminho: chama um alvo" |
  | `support` | o resto (inclusive `called` sem medição) | 4 | o mesmo texto de apoio |
  | `constraint` | qualquer razão, se o símbolo é teste | 5 | "restrição"; fica sempre de fora ("test": o portão roda os testes) |

- As notas começam por "Os papéis abaixo vêm de regras sobre o grafo e a medição: dizem por que cada trecho está aqui, não como ele se comporta." (`:530`). Depois vêm, em português (`:536-543`), as lacunas: "Não resolvido: …", "Fora da evidência por falta de espaço: … responda com uma LACUNA".

**Como trata o homônimo** (verificado):
- **O que é chamado:** entra só o que a regra liga e está em `SETTLED` (`envelope.rs:225-226`; `SETTLED` sem `chosen` nem `trait`, `resolve.rs:30`).
  - Um `homonym` vira lacuna `homonym_call`, com as candidatas se forem até 8 (`:267-270`).
  - A exceção é a medição: se exatamente uma candidata rodou, entra como `called_measured` (`:254-263`).
  - Acima do teto do grafo, a lacuna sai só com a contagem (`:273-279`).
- **Quem chama:** pelo `used_by` antigo, por aresta de nome, e só quando a ocorrência tem **uma** aresta de nome (`l.candidates == 1`, `:283-284`). Não usa a regra. Ver MAP-O110.
- **Tipos escritos:** entram quando há uma aresta de nome; com mais de uma, lacuna `homonym_type` (`:290-306`).
- **Os limites do próprio envelope dizem isso:** "Callers and types are added only when the written name matches one declaration; homonyms are left out." (`:330`).

**A leitura da MAP-O100, por execução** (verificado na cópia; detalhe em "Execução (Parada 2)"):

| Semente | Entraram | Ficaram de fora (orçamento) | Lacunas | `caller` |
|---|---|---|---|---|
| `Check.ping` (`models.py:493`) | `Check.ping` (alvo), topo de `models.py`, `put_object` (`s3.py:103`, `called@569`), `Check.create_flip` (`called@538`); 6.004 de 6.144 bytes | `Check` (origem: `owner_type`, `called_owner`), `Ping`, `Check.going_down_after`, `Check.prune` | 10 `field_without_writer` (`alert_after`, `code`, `has_confirmation_link`, `last_duration`, `last_ping`, `last_start`, `last_start_rid`, `manual_resume`, `n_pings`, `status`); 1 `homonym_call` (`models.py:511`, os 7 `get` de teste); 1 `origin_left_out` (`Check`) | **nenhum** |
| `views.ping` (`views.py:196`) | `ping` (alvo), topo de `views.py`, `valid_ip`, `match_keywords`, `is_valid_uuid_string`; 4.468 bytes | `Check` (`type_reference@201`) | 6 `homonym_call`: `:207`, `:215`, `:225`, `:227`, `:249` (7 `get` de teste) e **`:255`, "pode ser Check.ping"** | **nenhum** (nem `ping_by_slug`, que a rota liga como `unique`) |

- **Resposta à leitura da MAP-O100: não.** As 4 chamadas `check.ping` **não** contam como "quem chama" `Check.ping`. Cada uma tem 2 arestas de nome no grafo: `ping` (`function`, `views.py:196`) e `Check.ping` (`method`). Uma chamada de método admite funções como candidatas no Python (`python.rs:101`), e o filtro `candidates == 1` (`envelope.rs:284`) tira as quatro. O mesmo tira a chamada `ping(..)` de `ping_by_slug` (`views.py:300`, também com 2 arestas), que a rota liga como `unique`.
- **Na mesma execução:** o envelope de `views.ping` traz a anotação `Check` de `views.py:201` como `type_reference`, e o deixa de fora pelo orçamento. Só registro; o porquê da regra fica para a sessão própria.

**O que é mecânico e o que depende da medição** (verificado; a medição é o último "Medir tudo" do run, `store.rs:599`):

| Ponto | Com medição | Sem medição (o caso real hoje, MAP-O114) |
|---|---|---|
| Homônimo chamado, `envelope.rs:254-263` ("settled when the measure saw one of them run") | se só uma candidata rodou, entra como `called_measured` | sempre lacuna `homonym_call` |
| Papel `cost`, `:421`, e o texto "custo: rodou na medição", `:522` | `called` que rodou vira `cost` (ordem 2) | não existe: todo `called` é `support` (ordem 4). Na execução, `put_object` e `Check.create_flip` saíram como "apoio" |
| Ordem dentro do papel, `:449` | os mais chamados primeiro | a ordem do grafo |
| Corte `did_not_run`, `:452` | o que foi contado e não rodou fica de fora | nada é cortado por isso |
| `trait_impls`, `:389` | só as cadeias saídas de funções que rodaram | todas as cadeias |
| Notas, `:532` | "; N chamadas na medição" | sem o número |
| Limites, `:477-479` | — | "No measure of this edition: the order comes from the structure alone…" |
| Registro, `store.rs:629` | o hash da execução lida | `none` |

*Leitura minha:* sem a medição, o envelope continua inteiro e determinístico. Só perde a ordem por uso e a decisão de homônimo por execução. É o que se vê nas duas execuções acima: `measured: false`.

### F. O Medir

**O que instrumenta** (verificado):
- `instrument.rs:1-5`: o perfil do projeto diz a instrução que conta uma passagem (`instrument.statement`), e o Librarian a põe no começo de **toda função Rust** da edition, numa cópia, na mesma linha da chave, para nenhuma linha mudar de número.
  - Só Rust: `LANGUAGE = "rust"` (`:53`).
  - Ficam de fora os testes (`:134-136`), os caminhos de `skip` (`:138-140`) e as `const fn` (`:149`).
- **A execução:** `execute_instrumented` (`execution.rs:313-352`).
  1. Exige o comando do `instrument` declarado e aprovado pelo hash (`:315-320`).
  2. Faz a cópia com o diff (`:325`) e roda o comando `repeat` vezes (`:329-337`).
  3. Grava `execution.json` com o plano (`:338-350`).
- **Os pontos quentes:** `hotspots` (`instrument.rs:260`), por linha `librarian-measure calls=N at=…`, presos à declaração que contém a linha (`holder`, `:197`).
- **O perfil:** o `instrument` vem do `librarian.json` do projeto (`instrument_of`, `execution.rs:92-98`).
  - O do ray tracer (em `e38254b`, sem mudanças) **não tem** `instrument`. As chaves são `project_root`, `sources_config`, `lexicon`, `instructions`, `criteria`, `search`, `prepare` e `commands` (verificado, só leitura).
  - O Medir tudo, portanto, recusa rodar ali hoje. Ver MAP-O114.

**Onde a medição é lida** (verificado; `grep` de `latest_measure` e `latest_measure_read` em `crates/librarian-studio/src/`):

| Quem lê | Onde | Para quê |
|---|---|---|
| Pacote da pergunta | `store.rs:990-997` | grava `measure_at_question` (lida, nenhuma, ilegível) |
| Conferências de uma pergunta (H4) | `store.rs:679-682` | diz qual medição era a mais recente |
| Envelope | `store.rs:599`, `:608-611`; `envelope.rs` (seção E) | papel `cost`, homônimo por execução, cortes |
| Escada | `main.rs:463` | `ran`, a ordem do que a LACUNA acrescenta (`ladder::resolve`) |
| Rotas de desempenho | `main.rs:239-246`; `questions.rs:346` | `hotspots`, `measure-detail`, `performance-question` |
| Página, o filtro "só o que rodou" e as escolhas por medição | `index.html:7545-7547`, `:7551-7564` (`measuredPicks`), `:7590` e `:7603-7605` (`chosen` → `measured`) | desenho e `chosen` mandado a `/api/calls` |
| Medir tudo, quem chama cada função | `instrument.rs:286-304` | pelo `used_by` antigo, por nome |

- **Duas regras para "a medição resolveu o homônimo":** o envelope aceita quando só uma candidata rodou (`envelope.rs:259-260`). A página exige, além disso, que todas as outras tenham sido contadas sem rodar, ou não tenham corpo (`index.html:7559-7562`). Ver MAP-O113.
- **Contagem manual:** é outra coisa. Um comando do perfil imprime as linhas `librarian-measure`, e o studio as lê à parte (`manual_counts`, `execution.rs:209`).
  - No ray tracer, é o comando `medir-contagem` com a feature `librarian-count`.
  - `src/count.rs` define `count!()`, que só gera código com a feature (`count.rs:1-5`); ele foi posto à mão em 8 lugares (`bounds.rs`, `groups.rs`, `matrix.rs`, `object.rs`, `triangle.rs` e 3 em `world.rs`; `grep -c`, só leitura).

**Quem mais usa** (verificado por `grep`):
- **O portão de precisão:** nada. O `grep` de `instrument|hotspots|measure-detail|/api/commands|/api/ladder|executions|Medir|ladder|escada|régua|performance-question` em `portao.js`, `lib.js`, `telas.js`, `amostra.js` e `estrato-unique.js` deu 0 linhas.
- **As fixtures:** não usam o Medir. Mas citam o código dos binários de medição do ray tracer:
  - 3 entradas de `amostra-rt.json` têm a `ocorrencia` em `src/bin/librarian_measure*.rs` (16 menções no arquivo);
  - `amostra-usos.json` tem 5 menções.
  - Elas dependem desses fontes, não da função Medir.
- **As baterias de tela vivas** (as 12 de `telas.js:15-29`):
  - `tela-passo6.js` (36 verificações) usa `/api/instrument/run`, `/api/commands/run`, `/api/hotspots`, `/api/ladder` e `/api/performance-question`;
  - `tela-simplificacao.js` (47) usa `/api/ladder`, `/api/hotspots` e `/api/commands`;
  - `tela-estado.js` aborta essas rotas (`:275`);
  - as 8 da fase 2 e a `g3`: nenhuma rota do Medir. A `tela-21.js:70` só usa uma chamada de `librarian_measure.rs` como caso.
  - O `grep` não pega rota montada por concatenação.
- **O gabarito do 2.4e e o ray tracer** (só registro):
  - a régua de execução Rust usa a **própria** sonda (`rs-sonda/src/main.rs:3-9`, `:35`, `:100-102`), não `count.rs`;
  - `librarian_measure` e `librarian_measure_mesh` foram **programas rodados** na cópia com sonda, como drivers. Isso "diz ser" o relatório do 2.4e, pela parte 4 (`04-gabarito-2.4e.md:336`);
  - de `count.rs`, a parte 4 só registra a `const fn` sem sonda (`count.rs:27`) e duas ocorrências em teste (`:133`, `:151`), que nenhuma régua viu (`04-gabarito-2.4e.md:249`).

**Classificação proposta** (decisão 23: na dúvida, fica sem uso):

| Pedaço | Proposta |
|---|---|
| Medir tudo: `instrument.rs` (`plan`, `hotspots`, `coverage`), `execute_instrumented`, `/api/instrument/run`, `/api/hotspots`, `/api/measure-detail` | **vai para um agente** (o de experimentos: instrumentar uma cópia e contar) |
| `performance_question` (`questions.rs:334`) | **vai para um agente** |
| Contagem manual (`manual_counts`) | **já existe em outro lugar**: são linhas que o próprio comando imprime, e o executor do agente lê a saída |
| Leituras da medição no Librarian: envelope (`cost`, `called_measured`, `did_not_run`), página (`measuredPicks`, "só o que rodou"), `ran` da Escada | **sobra** (sem uso quando o Medir sair) |
| Campo `measure_at_question` do pacote e a linha da H4 | **sobra** como dado: o campo continua nos registros antigos e passa a ser sempre `none` (leitura minha: apagar o campo mudaria o formato gravado) |

### G. A Escada, a Régua e o portão de mudanças

**O que fazem**: o caminho da Escada e da régua está na parte 7, seção G, que não refaço. Aqui, quem usa cada pedaço (verificado por `grep` de `ladder::` e `fn execute` em `crates/`):

| Pedaço | O que faz | Quem chama |
|---|---|---|
| A Escada, `ladder` (`main.rs:359-473`) | uma pergunta reunida ao modelo mais leve, e ao seguinte só quando o portão recusa (`ladder.rs:1-5`); LACUNA não sobe, junta os nomes e pergunta de novo | só `POST /api/ladder` (`main.rs:190`) |
| `ladder::outcome`, `lacuna_names`, `lacuna_room`, `resolve` | lê da resposta as hipóteses com diff e as LACUNAs; acha no catálogo o que uma LACUNA pede | a Escada (`main.rs:431`, `:462-466`) **e o Evidence Builder**: o `Keeper` do studio lê as LACUNAs de um envio com `outcome` (`store.rs:75-79`); a regra `ladder::resolve` é um valor do registro de evidência (`crates/librarian-ingest/src/evidence.rs:848`) |
| O portão de mudanças: `ladder::review`, `verdict`, `gain`, `worse`, `counters_gone`, `measurement_issues` | a mudança passa quando todo comando do portão tem sucesso, as saídas são iguais às da linha de base, uma contagem ou número medido melhora e nenhuma contagem cresce; o que é medido não pode ser mudado (`ladder.rs:1-11`, `:101`, `:122`, `:172`) | `review` pela Régua (`execution.rs:300`); `verdict` e `gain` pela Escada (`main.rs:441-443`) |
| A Régua, `execute` (`execution.rs:253`) | roda um comando aprovado numa cópia do projeto no commit da edition, com ou sem o diff de uma resposta, e compara com a linha de base | `POST /api/commands/run` (`main.rs:225-233`); a Escada |
| O Portão 3 do fato de mudança (`facts.rs:141-146`) | não aprova um fato de mudança sem uma execução da Régua com sucesso | `POST /api/review` |

- **O portão de precisão e as fixtures** não usam nenhum dos quatro (seção F, mesmo `grep`).
- **As baterias de tela:** `tela-simplificacao.js` (a Escada, respondida pela própria bateria) e `tela-passo6.js` (a Régua e a Escada, abortada).
- **Fora do studio:** o catálogo de modelos tem a ação `ladder` (`crates/librarian-llm-engine/src/models.rs:316-327`, teste).

**Classificação proposta** (decisão 23):

| Pedaço | Proposta | Por quê (leitura minha) |
|---|---|---|
| Laço da Escada (`main.rs:359-473`) | **vai para um agente** | é um laço de agente: envia, confere, tenta de novo |
| Subir de modelo em modelo (a política da Escada, ação `ladder` do catálogo) | **sobra** | escolher o modelo é do agente que chama; na dúvida, sem uso |
| Portão de mudanças (`ladder::review`, `verdict`, `gain`…) | **vai para um agente** | é o juiz do agente de experimentos |
| A Régua (`execution.rs`: `execute`, aprovação por hash, cópia no commit) | **vai para um agente** | é a base do executor do agente de experimentos |
| `ladder::outcome`, `lacuna_names`, `resolve` | **não é nenhum dos três: fica no Librarian** | o ciclo da lacuna (decisão 36) e o registro de evidência dependem deles (MAP-O116) |
| Portão 3 (`facts.rs:141-146`) | **muda** | sem a Régua no Librarian, o fato de mudança precisa ler a execução do agente ou deixar de existir (MAP-Q36) |

### H. O `attribute_access`

**O que o extrator grava** (verificado):

| | Python | Rust |
|---|---|---|
| Leitura de campo | `attribute_access` para **toda** expressão `x.attr`, sem olhar se é leitura, escrita ou `del` (`python.rs:1111-1116`). Um atributo chamado é chamada, não acesso (`:1128-1133`) | `attribute_access` para `x.campo` lido (`rust.rs:1105-1110`) |
| Escrita de campo | **nenhum tipo próprio**: "writes are not a separate occurrence kind" (`python.rs:645-646`); `write: None` (`:654`) | `field_assign` para `x.campo = …` e `+=`, "not also an access" (`rust.rs:662-670`) |
| Campo num literal | — (`literal: None`, `python.rs:655`) | `field_init` (`rust.rs:918-924`) |
| Candidatas | só campos (`python.rs:102`) | só campos (`rust.rs:173`) |

- **A regra não resolve campo** em nenhuma das duas. Uma ocorrência que não é chamada vira uso `name` na vista dos usos (`uses.rs:228-231`). A regra só junta os nomes de atributo do Python como conjunto (`resolve.rs:1577-1583`).
- **Leitura e escrita separadas:** só no Rust.
- **Em Python, quem escreve um campo nunca é achado:** sem `write` nem `literal`, o laço de escritores de `owner.rs:176-226` só pula. Ver MAP-O111.

**O caso `Check.status` no Healthchecks** (verificado na cópia e nos fontes, só leitura):
- **Há 3 campos `status` no projeto:**
  - `Check.status` (`models.py:223`);
  - `CheckDict.status` (`models.py:125`);
  - `ProjectStatus.status` (`front/views.py:363`).
- **As ocorrências:** 159 `attribute_access` terminadas em `.status`, **todas com as mesmas 3 arestas de nome**.
  - Separei leitura de escrita pelos bytes do fonte logo depois da ocorrência (`=`, `+=`, `-=`, mas não `==`). É *leitura minha*: a heurística não pega atribuição em tupla.
  - O resultado:

    | | Leitura | Escrita |
    |---|---|---|
    | Produção | 18 | 8 |
    | Teste | 24 | 109 |

- **As 8 escritas de produção** estão em:
  - `front/views.py:657` (`update_timeout`), `:844` (`pause`), `:869` (`resume`), `:893` (`clear_events`);
  - `api/views.py:576` (`pause`), `:601` (`resume`);
  - `api/models.py:539` (`self.status`, em `Check.ping`);
  - `accounts/management/commands/senddeletionscheduled.py:63`.
- **O que o grafo mostra:** `GET /api/used-by` de `Check.status` dá 252 usos `name` (159 `attribute_access` e 93 `keyword_argument`, como `filter(status=..)`), todos com 3 candidatas, `linked: 0` e `truncated: true` (120 nós). Nada distingue quem lê de quem escreve, nem de qual dos três `status` se trata.
- **O que o envelope de `Check.ping` diz:** "Check.ping lê `status`, e não foi achado quem o escreve". Mas há 8 escritas de produção. E a "leitura" inclui a própria escrita de `Check.ping` em `models.py:539`, porque o Python não as separa.

**Tamanho do buraco para um recorte por campo** (contagem verificada; o que falta é leitura minha):

| | Healthchecks (Python) | Ray tracer (Rust) |
|---|---|---|
| Campos declarados | 1.018 | 133 |
| `attribute_access` | 17.305: 5.893 sem aresta, 4.516 com uma, 5.299 com várias, 1.597 acima do teto | 885: 435 com uma, 420 com várias, 30 acima do teto |
| Escrita (`field_assign`) | não existe | 167: 58 com uma, 83 com várias, 26 acima do teto |
| Literal (`field_init`) | não existe | 151 |
| `keyword_argument` (parâmetro ou campo por nome) | 3.817 | — |

Um recorte por campo ("quem escreve `Check.status` antes que `X` o leia") precisa, nesta ordem:
1. separar escrita de leitura no Python: falta inteira, e o Rust já tem;
2. dizer de qual classe é o campo de `check.status`: falta nas duas linguagens, porque a regra não olha campos;
3. no Django, contar as escritas por argumento nomeado (`update(status=..)`, `Check(status=..)`), que não são `x.attr`.

Hoje, das 159 ocorrências de `.status`, nenhuma é ligada a um campo.

### I. Classificação E da parte 8 (proposta, para validar)

**Fica / muda / falta / sai**, já com as decisões 35 e 36:

| Pedaço | Classe | Nota |
|---|---|---|
| Percurso `calls_from` e `UseIndex::used_by` (seção A) | **muda** | passa a ler as ligações guardadas. Segue a tracejada com visto, com selo (35). Para na tracejada sem visto e a entrega como ponta "não seguida", com as candidatas e o motivo (36) |
| Limites (profundidade 1 a 6, 120 nós) | **fica** | a ponta "não seguida" entra na resposta (ver "falta") |
| Campo de validação humana na ligação guardada: quem, quando, commit, origem, estado "a revisar" | **falta** | 35 |
| Ponta "não seguida" e o pedido de continuar (até 3 vezes, no ciclo da lacuna); a opção "seguir todas" | **falta** | 36; a opção, a confirmar no desenho |
| Id estável da ligação | **falta** | MAP-O109, MAP-Q27 |
| Fixtures e `occKey` | **fica** | âncora por conteúdo (seção B) |
| Remapeação das fixtures para o id novo | **falta** | MAP-Q28, MAP-Q32 |
| Sorteio de `amostra.js` pelo id | **muda** | MAP-O105 |
| Leitor e carga dos 40 `pares` | **falta** | MAP-Q30 |
| `/api/graph` inteiro para a página | **muda** | MAP-Q31 |
| Rotas do front simples (`status`, `browse`, `project`, `generate`, `calls`, `used-by`) | **fica** | seção C |
| Rota para gravar a validação de uma ligação | **falta** | seção C |
| Rotas "Contrato" (`ask`, `gathered-question`, `evidence`, `paste`, `lexicon/check`, `envelope/suggest`) | **muda** | saem da página e ficam no back-end |
| Envelope, parte mecânica (`candidates`, `select`, `behavior`, `notes`) | **fica** | |
| Envelope, "quem chama" pelo `used_by` antigo | **muda** | ler as ligações guardadas (MAP-O110, MAP-Q33) |
| Envelope, escritores de campo em Python | **falta** | MAP-O111; depende de H |
| Envelope, tudo o que lê da medição | **sai** | seção E; MAP-Q34 |
| `Graph::used_by` antigo (`v2.rs:186-261`) | **sai** | depois que o envelope e o Medir tudo deixarem de usá-lo (decisão 23: sem uso) |
| `owner.rs` | **fica** | |
| `inventory.rs` | **fica** no back-end; as rotas `/api/inventory*` vão para um agente | o envelope usa no `behavior` e no `trait_impls` |
| Medir tudo, pontos quentes, pergunta de desempenho | **sai** (vai para um agente) | seção F |
| Leituras da medição na página e na Escada | **sai** (sobra) | seção F |
| Campo `measure_at_question` | **muda** | fica nos registros, sempre `none` |
| Escada (laço) | **sai** (vai para um agente) | seção G |
| Política de subir de modelo | **sai** (sobra) | seção G |
| Régua e portão de mudanças | **sai** (vão para um agente) | seção G |
| `ladder::outcome`, `lacuna_names`, `resolve` | **fica** | MAP-O116 |
| Portão 3 do fato de mudança | **muda** | MAP-Q36 |
| Baterias `tela-passo6` e `tela-simplificacao` | **muda** ou **sai** com o que testam | MAP-Q37 |
| `attribute_access` em Python, leitura × escrita | **falta** | H; MAP-Q38 |
| Resolução de campo (as duas linguagens) | **falta** | H |

## Observações novas (Parada 2)

- **MAP-O110.** A leitura da MAP-O100 não se confirmou por execução. O "quem chama" do envelope (`envelope.rs:283-284`) exige **uma** aresta de nome, e não usa a regra:
  - as 4 chamadas `check.ping` têm 2 arestas (`views.ping` e `Check.ping`, porque a chamada de método admite funções no Python, `python.rs:101`), e o envelope de `Check.ping` sai sem nenhum `caller`;
  - pelo mesmo motivo, o envelope de `views.ping` não traz `ping_by_slug`, que a rota liga como `unique`.
  - O "quem chama" do envelope e o da rota divergem: o envelope perde o que a regra resolve sempre que o nome tem homônimo no grafo.
- **MAP-O111.** Em Python, o envelope nunca acha quem escreve um campo. A sintaxe de dono não tem `write` nem `literal` (`python.rs:647-656`), e o laço de `owner.rs:176-226` só pula. Todo campo lido vira a lacuna `field_without_writer`: 10 no envelope de `Check.ping`, inclusive `status`, que tem 8 escritas de produção.
- **MAP-O112.** Uma ocorrência `attribute_access` do Python é leitura ou escrita sem distinção (`python.rs:1111-1116`). O "lê" do contexto de dono inclui as escritas do próprio método (`models.py:539`, em `Check.ping`).
- **MAP-O113.** Há duas regras de "a medição resolveu o homônimo". O envelope aceita quando só uma candidata rodou (`envelope.rs:259-260`). A página exige também que as outras tenham sido contadas sem rodar, ou não tenham corpo (`index.html:7559-7562`). Nos dois casos, a ligação ganha uma origem por execução, que não é a regra nem a pessoa. *Leitura minha:* isso fica fora das decisões 35 e 36.
- **MAP-O114.** Hoje não há medição nenhuma nos dados:
  - nenhuma das duas `.studio` tem `executions` nos runs (verificado por `ls`);
  - o `librarian.json` do ray tracer não tem `instrument`, e o Medir tudo recusa rodar sem ele (`execution.rs:92-98`).
  - Os ramos "com medição" da seção E só rodam nos testes (`store.rs`, a partir de `:1691`) e na `tela-passo6.js`.
- **MAP-O115.** O portão de precisão e as fixtures não usam o Medir, a Escada, a Régua nem o portão de mudanças (`grep`, seção F). Duas baterias vivas usam: `tela-passo6.js` e `tela-simplificacao.js`, com 83 verificações juntas (`telas.js:27-28`). E 3 entradas de `amostra-rt.json` dependem dos fontes de `src/bin/librarian_measure*.rs` do ray tracer.
- **MAP-O116.** A Escada não sai inteira sem quebrar o Evidence Builder:
  - `ladder::outcome` lê as LACUNAs de um envio para o `Keeper` (`store.rs:75-79`);
  - a regra `ladder::resolve` é um valor do registro de evidência (`evidence.rs:848`, em `librarian-ingest`).
- **MAP-O117.** O inventário segue todo alvo que a regra dá como `Linked`, inclusive os de vários alvos (`type`, `trait`; `inventory.rs:502-528`). A rota mostra os de vários alvos como `homonym` e não os segue (`v2.rs:428`, `:567`): os dois percursos divergem. Leitura minha pelo código; não executado.
- **MAP-O118.** Para `Check.status`, o grafo só mostra 252 usos `name`, todos com 3 candidatas, sem ligado nem distinção de leitura e escrita (H).
- **MAP-O119.** "Sugerir envelope" não é só leitura: cada chamada publica um registro imutável na pasta `suggestions` do run (`store.rs:631-636`). Aqui, isso aconteceu só na cópia.

## Perguntas (Parada 2)

- **MAP-Q33.** Quando as ligações forem guardadas, o "quem chama" do envelope passa a ler as ligações guardadas, com o visto da decisão 35? Ou continua por nome, como hoje (MAP-O110)?
- **MAP-Q34.** O homônimo "resolvido pela medição" (MAP-O113): sai junto com o Medir, ou vira um tipo de visto com origem "execução" no campo de validação?
- **MAP-Q35.** `ladder::outcome`, `lacuna_names` e `resolve` ficam no Librarian como parte do ciclo da lacuna (decisão 36), mesmo saindo a Escada (MAP-O116)?
- **MAP-Q36.** Com a Régua num agente, o fato de mudança (Portão 3) passa a ler o registro de execução do agente, ou sai do acervo?
- **MAP-Q37.** As baterias `tela-passo6` e `tela-simplificacao` saem quando o Medir e a Escada saírem, ou ficam até a saída efetiva?
- **MAP-Q38.** O recorte por campo (decisão 31) começa por separar leitura de escrita no Python, como o Rust já faz, antes de qualquer resolução de campo?

## Execução (Parada 2)

Tudo no Git Bash. `S` é o scratchpad da sessão.

1. **Original antes:** o mesmo comando da Parada 1: healthchecks `61cd25c1…5ca3d5` (932) e renderer `612cdbf6…f3ecc` (42).
2. **Cópia:** `cp -r .studio/projects $S/p8b/root/.studio/` e `cp -r modelfiles $S/p8b/root/modelfiles`.
3. **Studio sobre a cópia:** `LIBRARIAN_ROOT=$S/p8b/root target/release/librarian_studio.exe --port 8799` (o binário da Parada 1, sem recompilar). O log confirmou "Dados: …\scratchpad\p8b\root\.studio".
4. **Pedidos** (nenhum modelo):
   - `GET /api/hotspots` do Healthchecks: "Ainda não há medição de tudo nesta edition";
   - `POST /api/envelope/suggest` com `Check.ping` e, à parte, com `views.ping`. Cada pedido gravou um registro em `suggestions`, só na cópia;
   - `GET /api/used-by` de `Check.status`, na profundidade 1.
5. **Leitura do grafo da cópia e dos fontes** por `node -e` (só lê):
   - as arestas de nome das chamadas `check.ping` e `ping(..)`;
   - as ocorrências `.status` e os três campos `status`;
   - a leitura ou escrita, pelos bytes de `../pilotos/healthchecks` em `6c05a7a`;
   - as contagens de ocorrências de campo dos dois grafos.
6. **Ray tracer** (só leitura): as chaves do `librarian.json`, o cabeçalho de `src/count.rs` e de `src/bin/librarian_measure.rs`, e o `grep -c "count!()"` em `src/`. Nada foi compilado nem rodado.
7. **Fim:** o studio da cópia foi encerrado. O hash do original foi refeito, com os mesmos dois valores e contagens. `git status --porcelain` vazio no Librarian, no Healthchecks (em `6c05a7a`) e no ray tracer. A cópia foi apagada (`rm -rf $S/p8b/root`).

---

## Em palavras simples

- **O caminho de uma pergunta "o que isto chama?" não usa nada guardado.** O servidor recalcula tudo a cada pedido, a partir do código e do grafo de nomes. O limite é 6 passos e 120 caixas; não há limite por passo.
- **No Healthchecks, a partir de `views.ping`, o caminho para logo no primeiro passo.** A chamada principal, `check.ping(...)`, que o usuário já conferiu como certa, aparece tracejada e não é seguida. Na vista inversa ("quem usa `Check.ping`?") nem aparece desenhada.
- **As fixtures (a verdade conferida) não dependem dos ids do grafo.** Elas apontam para o lugar no arquivo (caminho e posição em bytes) e para o nome com a linha. Por isso:
  - trocar o formato dos ids não estraga nenhuma;
  - editar um arquivo do projeto de teste estraga as que vêm depois da edição: até 52, no arquivo mais citado;
  - trocar o leitor de Python pode estragar as 364 de Python, se ele mudar a forma de marcar as chamadas ou os nomes.
- **Para levar a verdade para os ids novos,** o caminho mais seguro é procurar cada chamada pelo mesmo lugar e texto no código. O que não for achado, ou for achado duas vezes, volta para o usuário.
- **A página chama 34 rotas.** Só umas oito servem ao front simples: abrir projeto, gerar, buscar nó, "o que chama", "quem usa". Outras ficam no servidor como contrato, chamadas pelos agentes: montar o pacote, conferir a resposta, o portão do léxico. O resto (envio, medição, escada) vai para agentes ou sai. Falta uma coisa que o front novo vai precisar: um lugar para gravar "esta ligação está certa".
- **O envelope** é a lista do que alguém precisa ter à vista para mudar um trecho: o próprio trecho, o que ele chama, quem o chama, o tipo dono, o topo do arquivo. Ele monta essa lista por regras fixas, sem modelo.
  - Mas o "quem chama" dele olha só os nomes, não a regra. Por isso, a partir de `Check.ping`, não trouxe nenhuma das 4 chamadas que o usuário conferiu como certas.
  - Em Python, ele nunca acha quem escreve um campo, porque o leitor não separa "ler" de "escrever".
- **O Medir** conta quantas vezes cada função rodou, numa cópia do projeto. Hoje não há medição nenhuma nos dados, e o ray tracer nem está configurado para ela. Sem a medição, o envelope continua inteiro; só perde a ordem por uso. Nenhuma fixture e nenhum script do portão de precisão usa o Medir; duas baterias de tela usam.
- **A Escada, a Régua e o portão de mudanças** testam a mudança que um modelo propôs: rodam os comandos do projeto numa cópia e veem se algo melhorou sem quebrar. Isso combina com o trabalho de um agente de experimentos.
  - Um pedaço precisa ficar: o que lê as LACUNAs de uma resposta e acha no código o que elas pedem. O ciclo da lacuna depende dele.
- **Para um recorte por campo,** falta quase tudo. No Healthchecks, as 159 vezes em que o código mexe em `.status` aparecem iguais: não dá para saber se leem ou escrevem, nem de qual dos três campos `status` se trata. No Rust, leitura e escrita já vêm separadas; falta só dizer de quem é o campo.
