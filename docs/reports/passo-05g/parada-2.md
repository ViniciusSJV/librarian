# Passo 5g, Parada 2: o ensaio numa cópia

**Data:** 21/12/2026. **Estado:** a Parada 2a foi validada pelo usuário em 21/12/2026; o tempo da guarda ficou na opção (a), que é a **decisão 271**. A Parada 2b (o medidor, o recorte e o Polar inteiro) está para validação; ela começa na seção 9. **Spec:** [spec-05g-singletons.md](../../plano/spec-05g-singletons.md). **RD:** 252 a 261 e 268; também 226, 232 e 243. A P1 ([parada-1.md](parada-1.md)) está validada, sem commit: o código está só na árvore de trabalho.

**Escopo desta sessão:** só mede e propõe. Não mudei `crates/`, `tools/`, as fixtures, as marcas, a linha de base, a previsão, a `.studio` original nem `docs/plano/`. No repositório, o único arquivo novo é este. Sem commit, sem push, sem `--gravar-base`; nada instalado nem baixado; compilei com `--locked --offline`.

Legenda: **[verificado]** foi lido no código ou executado; **[leitura]** é interpretação minha.

# Parada 2a: o tempo da guarda e o portão

## Resumo da 2a

- **O portão: APROVADO** (saída 0), com a previsão, contra a `f520fce7…`, com `--fontes 557fb6bb…`, em **691 s** (a P4 do 5f2: 720 s). **Mudaram só as 13 previstas**, todas de `ambigua` a `correta`. No Polar: `correta` 46 → 59, `ambigua` 26 → 13, cheias certas 89 → 102. **0 `link_falso`** nos três projetos. O Healthchecks e o ray tracer sem nenhuma mudança. As PL-152, 155, 156, 159 e 171 aparecem como **MUDOU**, fora da conta. Tudo como previsto; nenhuma diferença a explicar.

- **O tempo da guarda (RD-268)** [verificado]: no recorte, o `/api/calls` de uma função com chamada por singleton leva **551 ms** com o código novo contra **547 ms** com o `c9cc009` (mediana de 9; +4 ms, menos de 1%). A função sem singleton: 549 contra 548 ms. A causa da diferença pequena: o pedido já lê os fatos de quase todos os arquivos para a hierarquia de classes (2.4c), e a guarda reaproveita essa leitura.
- **No inteiro**, montar o conjunto da guarda num `Resolver` novo leva **501 ms** sozinho, ou **94 ms** depois da hierarquia de classes (que leva 2.614 ms no mesmo `Resolver`). O conjunto saiu **vazio** no recorte e no inteiro: nenhum singleton tirado pela guarda.
- **A guarda lê** 238 arquivos `.py` de produção no recorte e 1.713 no inteiro.
- **Os três grafos** saíram com os hashes da documentação (`a4311211…`, `04edabdd…`, `a442199d…`): a regra não mexe no grafo.

## 1. O ponto de partida [verificado]

| O quê | Esperado | Achado |
|---|---|---|
| HEAD | `c9cc009` | `c9cc009` |
| `git status` | o da seção 15.4 do `parada-1.md` | igual: os 5 `M` de `crates/librarian-ingest`, o `M` do `docs/reports/documentacao-5g/parada-2.md`, e os 3 `??` (`tests/singletons_5g.rs`, `docs/reports/passo-05g/`, a previsão) |
| Fontes (`sourceHash`, `tools/precisao/lib.js:224`) | `557fb6bb…`, 250 arquivos | `557fb6bb12f13bd72a5fd74780af86f8e68c9b2db69efba813485dc637946b7b`, 250 |
| Previsão, no repositório e na cópia | `367db4c1…` | `367db4c146be50c704c0fdbad93a24c9753e321d82c800d37f969a3665a5010e` nas duas; a hora da cópia, `2026-12-21 14:46:19 -0300` |
| Linha de base | `f520fce7…` | `f520fce74e8122aaf7be60e89d43bce6b4479461b82c39cabb9291606e4e4d8d` |
| `.studio` original, Healthchecks | `cbf718d99cc6…` | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` (933 arquivos) |
| ray tracer | `44c30cc5b50d…` | `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` (43) |
| `polar-d2` | `77d5301bfc83…` | `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` (266) |
| `facts.jsonl` | `57a5546d7f89…` | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` |
| Espaço livre em `C:` | — | 544 GB |

- **A cópia de segurança da árvore:** os 9 arquivos mudados e novos (os 5 de `crates/`, o teste novo, a previsão, o `parada-1.md` e o `documentacao-5g/parada-2.md`) em `C:\Users\beatl\librarian-gabaritos\passo-05g\p2\copia-da-arvore\`, com a lista, o `HEAD.txt` e o `hashes.txt` (sha256 de cada um; conferidos com `sha256sum -c`, 9 de 9).

## 2. Os runs e os grafos [verificado]

- **Os runs:** com o `gerar.js` da documentação (`…\p2\scripts\gerar.js`; só a pasta muda), numa cópia da `.studio` em `…\p2\studio-recorte\` (861 MB). O binário é o `target/release` da árvore de trabalho, compilado com `cargo build --release --locked --offline` (29 s).
- **As raízes** são os clones, com o `.git` (RD-243, item 4): o Healthchecks em `6c05a7a`, limpo; o ray tracer em `e38254b` (com mudanças, como nos runs da documentação); o Polar em `d15f7e7`, limpo.

| Projeto | Run | Grafo | Documentação |
|---|---|---|---|
| Healthchecks | `20261221-200546` (9 s) | `a4311211ec4e6723…` | `a4311211…` |
| ray tracer | `20261221-200554` (1 s) | `04edabdd1e33341c…` | `04edabdd…` |
| `polar-d2` | `20261221-200555` (18 s) | `a442199dfb12996f…` | `a442199d…` |

Os três iguais: a regra é lida na carga e não muda o grafo. O Polar inteiro fica com o run guardado `20261219-002234` (`passo-05f2\p3\studio-inteiro\`), só lido: depois da medição, nenhum arquivo dela era mais novo que a marca de início (`find -newer`).

## 3. O tempo da guarda (RD-268) [verificado]

### 3.1 Como medi

- **Os dois binários,** em release, na mesma máquina e sobre o mesmo run (`…\p2\studio-recorte\`, `polar-d2` `20261221-200555`):
  - o **antigo**, do `c9cc009`, compilado num `git worktree` fora do repositório (`…\p2\wt-c9cc009\`, alvo em `…\p2\wt-target\`), com `--locked --offline`;
  - o **novo**, o `target/release` da árvore.
- **As duas funções,** do mesmo arquivo, `polar/order/tasks.py`, escolhidas por script (`…\p2\scripts\tempo.js`):
  - **(a)** `order_admin_notification` (`polar/order/tasks.py:439`, 10 chamadas observadas), com a chamada por singleton `order_service.send_admin_notification(…)` em `:455` (o `order_service` vem de `from .service import order as order_service`, `:40`);
  - **(b)** `process_dunning` (`:485`, 6 chamadas), sem nenhuma chamada por singleton.
- **Conferido que (a) passa pelo singleton:** no binário novo, a chamada de `:455` sai `type`, `full`, `type_rule: "singleton"`; no antigo, `unique`, `dashed`, `name`. Comparado por ocorrência (`…\p2\scripts\resposta-a2.js`, saída em `…\p2\tempo\resposta-a.json`): a resposta tem as 10 chamadas observadas nos dois binários (11 ligações, 1 lacuna e 2 "para fora": uma chamada tracejada lista 3 candidatas, outra lista 3 ligações). Só a chamada do singleton difere; **as outras 9 chamadas saem iguais** (10 ligações, 1 lacuna `NO_CANDIDATE_IN_PROJECT` e 2 "para fora"). *(Corrigido na validação da 2a: a primeira versão dizia "as outras 10 ligações", confundindo ligações com chamadas.)*
- **Os pedidos:** um studio novo por binário; o 1º pedido de (a) e o de (b) à parte; depois 9 rodadas alternando (a) e (b); depois 9 pedidos seguidos de (a), o item c. Cada pedido cria um `Resolver` (`graph/v2.rs:572`), e por isso a guarda é montada de novo em cada pedido. Resultado em `…\p2\tempo\tempo-recorte.json`.
- **O tempo só da montagem da guarda,** no recorte e no inteiro, por uma medição à parte: uma cópia de `crates/` da árvore (`…\p2\medidor-tempo\`) com duas funções só de leitura acrescentadas ao `Resolver` e um exemplo (`examples/tempo5g.rs`). Em cada uma de 7 repetições, num `Resolver` novo:
  - **a guarda sozinha:** o tempo do `rebound()` com o cache de fatos do `Resolver` vazio. Inclui ler o texto guardado de cada `.py` de produção das pastas analisadas, extrair os fatos dele pelo extrator do perfil (o parser do Ruff e o tradutor), resolver o `mod` de cada escrita e seguir as reexportações;
  - **a guarda depois da hierarquia:** noutro `Resolver` novo, primeiro a hierarquia de classes (`hierarchy`, `resolve.rs:2172-2185`), depois o `rebound()`. A hierarquia calcula a linearização de cada classe Python e, para isso, lê os fatos dos arquivos que têm classes.
  - **Não inclui** carregar a edição e montar o grafo (7,7 s no recorte; 265 a 278 s no inteiro, uma vez por processo) nem o `Resolver::new` (72 ms no recorte, 620 ms no inteiro, medidos à parte).
  - Resultado em `…\p2\tempo\rebound-recorte.jsonl` e `rebound-inteiro.jsonl`.

### 3.2 Os números

**O `/api/calls` no recorte** (ms; mediana de 9, entre parênteses o menor e o maior):

| Pedido | `c9cc009` | Árvore (5g) | Diferença |
|---|---:|---:|---:|
| (a) função com chamada por singleton | 547 (544–551) | 551 (546–564) | +4 |
| (b) função sem nenhuma | 548 (541–552) | 549 (543–553) | +1 |
| (c) (a) em 9 pedidos seguidos | 544 (538–550) | 549 (543–555) | +5 |
| 1º pedido de (a), no processo novo | 918 | 917 | −1 |
| 1º pedido de (b), logo depois | 549 | 555 | +6 |

- O 1º pedido de cada processo leva cerca de 370 ms a mais, nos dois binários (carga do processo); os seguintes não mudam entre si: **nenhum pedido aproveita a guarda do anterior**, e nenhum precisa (item c).

**A montagem da guarda** (ms; mediana de 7, menor e maior):

| | Arquivos `.py` de produção que a guarda lê | Guarda sozinha | Hierarquia de classes | Guarda depois da hierarquia | Conjunto |
|---|---:|---:|---:|---:|---:|
| Recorte | 238 (de 269 `.py`) | 63 (62–65) | 150 (147–156) | **3,7** (3,6–3,8) | vazio |
| Inteiro | 1.713 | 501 (498–507) | 2.614 (2.591–2.635) | **94** (92–96) | vazio |

- **Por que o `/api/calls` quase não muda** [verificado]: a hierarquia lê os fatos de 224 arquivos no recorte (1.406 no inteiro), e a guarda usa o mesmo cache do `Resolver` (`file_facts`, `resolve.rs:796-799`). Depois dela, a guarda só lê os que faltam (39 no recorte, 798 no inteiro, pela diferença do cache) e percorre as escritas. Os 3,7 ms do recorte batem com os +4 ms do `/api/calls`.
- **Quando a guarda paga o preço inteiro** [leitura]: num pedido que chega a um singleton e não monta a hierarquia em nenhuma chamada (todas as chamadas resolvidas sem despacho), a guarda lê tudo sozinha: até 63 ms no recorte e 501 ms no inteiro. Não medi um pedido assim pelo `/api/calls`; o teto é o da linha "Guarda sozinha".
- **O conjunto vazio** quer dizer que nenhum arquivo de produção lido escreve num nome de módulo do projeto de fora dele: a guarda não tira nenhum singleton, nem no recorte nem no inteiro, como a documentação contou (`documentacao-5g/parada-2.md`, seção 2). A comparação com o `atribuicoes.py` fica para a 2b (item 7).

## 4. O portão [verificado]

**O comando** (na raiz do repositório, no Git Bash):

```
node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json \
  --previsao tools/precisao/previsao-passo-05g-p1.json \
  --fontes 557fb6bb12f13bd72a5fd74780af86f8e68c9b2db69efba813485dc637946b7b \
  --saida "C:/Users/beatl/librarian-gabaritos/passo-05g/p2/portao"
```

- **Saída 0, APROVADO** contra a linha de base (`…\p2\portao\relatorio.md:617`; `saida.log`). Das 17:21:55 às 17:33:26 (-03:00).
- **O binário:** o `target/release` da árvore, `fontes 557fb6bb…`, 250 arquivos (`relatorio.md:3`). A identidade gravada é `recorded:c9cc0090…:true`: o HEAD com a árvore suja.
- **A previsão** foi lida (o bloco `previsao` do `resultado.json` traz a descrição dela). Os quatro hashes da previsão, da linha de base e das fontes conferidos antes (seção 1).

### 4.1 Previsto e medido

| | Previsto (spec, "O que o portão de precisão mede") | Medido | |
|---|---|---|---|
| Chamadas que mudam de categoria | as 13: PL-151, 154, 157, 158, 161, 164, 165, 167, 168, 170, 172, 173, 175 | as mesmas 13 (`relatorio.md:85-99`) | igual |
| A mudança | `ambigua` → `correta` | `ambigua` → `correta` nas 13, todas `type (1)` | igual |
| Polar, `correta` | 46 → 59 | 59 (+13) (`relatorio.md:11`) | igual |
| Polar, `ambigua` | 26 → 13 | 13 (−13) | igual |
| Polar, cheias certas (`correta` + `fora_certa`) | 89 → 102 | 59 + 43 = 102 | igual |
| `link_falso` | 0 nos três | 0, 0, 0 (`relatorio.md:9-11`) | igual |
| Healthchecks | nada muda | as 171 da amostra com a mesma categoria da linha de base; a população igual por resolução | igual |
| ray tracer | nada muda | as 70 iguais; a população igual | igual |
| Artefatos | PL-152, 155, 156, 159 e 171 aparecem como **MUDOU**, fora da conta | os 5, `ambigua` → `correta`, **MUDOU** (`relatorio.md:56-60`); os outros 21 "igual à marca", inclusive a PL-186 (`sem_candidato`) e as PL-174 e 187 | igual |
| Lacunas acima do limite, população do portão | 203 → 191 | **191** (`relatorio.md:33`, `:83`) | igual |
| Tempo | contra os 720 s da P4 do 5f2 | **691 s** | 29 s a menos |

**Os alvos das 13** (`relatorio.md:87-99`), todos linha cheia `type` com uma candidata:

| PL | Alvo |
|---|---|
| PL-151 | `OrderService.void_pending_orders_for_subscription` (`polar/order/service.py:3471`) |
| PL-154 | `SubscriptionService.pause` (`polar/subscription/service.py:3399`) |
| PL-157 | `SubscriptionService.cycle_meters` (`polar/subscription/service.py:2031`) |
| PL-158 | `OrderService.handle_payment_failure` (`polar/order/service.py:3664`) |
| PL-161 | `SubscriptionService.update_trial` (`polar/subscription/service.py:2918`) |
| PL-164 | `SubscriptionService._send_webhook` (`polar/subscription/service.py:4853`) |
| PL-165, PL-168 | `SubscriptionService.update_product` (`polar/subscription/service.py:2532`) |
| PL-167, PL-172, PL-175 | `OrderService.trigger_payment` (`polar/order/service.py:2135`) |
| PL-170 | `OrderService._on_order_paid` (`polar/order/service.py:3515`) |
| PL-173 | `InvoiceService.compute_order_checksum` (`polar/invoice/service.py:42`) |

Como a categoria é `correta`, o alvo de cada uma é o da verdade validada das fixtures.

### 4.2 A população `obj.metodo()` do Polar [verificado]

Pelo `resultado.json` contra a linha de base (`projetos.polar.populacao.por_resolution`), das 2.971 chamadas:

| Resolução | Linha de base | Agora | Diferença |
|---|---:|---:|---:|
| `type` | 413 | 512 | +99 |
| `unique` | 508 | 440 | −68 |
| `homonym` | 216 | 197 | −19 |
| `above_candidate_limit` | 203 | 191 | −12 |
| as outras (`no_candidate_in_project` 1.270, `out_of_project` 355, `import` 6) | iguais | iguais | 0 |

As 99 batem com a documentação (`documentacao-5g/parada-1.md`, seção 6d: "Mudam 99: 87 tracejadas e as 12 lacunas"): 68 + 19 = 87 tracejadas, mais 12 lacunas. Quais são, uma a uma, e se o alvo de cada uma confere com o mypy, é da 2b (itens 5 e 6).

### 4.3 O resto do portão [verificado]

- **As edições antigas:** o `verify-graph` ok nas três, arquivos iguais; a `polar-d2` guardada confere com o código 2 pelos 7 diagnósticos da lista, e só por eles (`relatorio.md:592-606`). O run novo do Polar, sem diagnóstico.
- **A `.studio` original:** inalterada pelo portão (`relatorio.md:610`), e conferida de novo depois, à mão: o `facts.jsonl` `57a5546d…`.
- **As fontes depois do portão:** `557fb6bb…`, as mesmas.
- **As linhas "link_falso pela regra anterior"** (`relatorio.md:101-342`) são a comparação com as regras antigas (passo 4 e DEC-40), que o relatório traz em toda rodada; não são `link_falso` de agora.
- **O tempo:** 691 s no total. A compilação já estava feita (o `cargo build --release --locked --offline` antes do portão levou 0,2 s, sem nada a compilar), então o tempo é praticamente todo do portão. A P4 do 5f2 levou 720 s; a diferença é ruído da máquina [leitura].

## 5. A decisão do tempo, em linguagem fácil

**O que é a guarda:** antes de afirmar que `order_service` é sempre um `OrderService`, o Librarian confere que nenhum arquivo de produção troca esse nome de fora (o "final"). Para isso ele lê as escritas de todos os arquivos de produção. Hoje isso é feito de novo a cada pedido, porque cada pedido começa do zero.

**Os números, em linguagem fácil:**
- **No recorte** (o projeto do portão), um pedido "o que esta função chama?" leva cerca de meio segundo (550 ms), antes e depois do 5g. A guarda soma **4 milésimos de segundo**. Ninguém sente.
- **No Polar inteiro**, a guarda soma **cerca de 0,1 s** no caso comum, porque a maior parte da leitura já é feita por outra regra (a hierarquia de classes, que sozinha leva 2,6 s por pedido). No pior caso, um pedido que não monte a hierarquia, a guarda soma **0,5 s**.
- Para comparar: no inteiro, só criar o `Resolver` e montar a hierarquia já custam mais de 3 s por pedido, com ou sem o 5g. A guarda é uma fração pequena do que o pedido já custa.
- O portão ficou no mesmo tempo (691 s, contra 720 s).

**O que você sentiria:** no recorte, nada. No inteiro (que não passa pelo portão nem pela tela hoje), um pedido que já demorava alguns segundos demoraria um décimo de segundo a mais, meio segundo no pior caso.

**As opções:**
- **(a) Deixar como está.** A guarda é montada a cada pedido, como os fatos de hoje.
- **(b) Guardar o conjunto entre pedidos, num passo próprio.** Ganha até 0,5 s por pedido no inteiro. Faz sentido junto com o problema maior, que já está em "Para acompanhar": o `/api/calls` relê os fatos e refaz a hierarquia a cada pedido. Guardar só a guarda e deixar a hierarquia (2,6 s) resolveria a parte pequena.
- **(c) Guardar o conjunto entre pedidos, neste passo.** É uma mudança de desenho no studio (onde guardar, quando invalidar), fora da spec, e mexe no código já validado na P1.

**Recomendação: (a),** com o número anotado no item de "Para acompanhar" que já existe (o custo de reler os fatos por pedido). Se um dia o tempo do inteiro pesar, o passo próprio da (b) guarda os fatos, a hierarquia e a guarda juntos.

## 6. O que mudou em cada crate (RD-91) [verificado]

Nada. `crates/` está como a P1 deixou (as fontes `557fb6bb…` no começo e no fim da 2a). As funções de medição estão só na cópia `…\p2\medidor-tempo\`.

## 7. As pastas e os arquivos desta parada

Em `C:\Users\beatl\librarian-gabaritos\passo-05g\p2\` (com `LEIAME.txt` e `hashes.txt`):

| Pasta ou arquivo | O quê | Tamanho |
|---|---|---:|
| `copia-da-arvore\` | os 9 arquivos mudados e novos da árvore, com os hashes | < 1 MB |
| `scripts\` | `gerar.js`, `tempo.js`, `resposta-a.js` | < 1 MB |
| `studio-recorte\` | a cópia da `.studio` com os três runs novos | 861 MB |
| `runs-recorte.json` | os runs, as raízes, o git e os hashes dos grafos | < 1 MB |
| `wt-c9cc009\` | o `git worktree` do `c9cc009` (sai ao fim da P2, item 9) | — |
| `wt-target\` | a compilação do código antigo | 380 MB |
| `medidor-tempo\` | a cópia de `crates/` com a medição da guarda; `target\` | 348 MB |
| `tempo\` | as medições de tempo | < 1 MB |
| `portao\` | o relatório, o resultado e os logs do portão | < 1 MB |

Nenhuma pasta `librarian-precisao-*` nem `librarian-copies\` nova em `%TEMP%` desta sessão.

## 8. O que você valida na 2a

1. **O portão:** `…\p2\portao\relatorio.md`. A linha 11 deve mostrar o Polar com `59 (+13)` corretas e `13 (-13)` ambíguas, e 0 `link_falso` nas linhas 9 a 11. As linhas 85 a 99 devem listar só as 13. As linhas 56 a 60, os 5 artefatos como **MUDOU**. A linha 617, **APROVADO**.
2. **Os grafos:** `…\p2\runs-recorte.json`, os três `graph_sha256` iguais aos da documentação (seção 2).
3. **O tempo:** `…\p2\tempo\tempo-recorte.json` (seção 3.2) e `rebound-inteiro.jsonl` (o `rebound_alone_ms` perto de 500 e o `rebound_after_hierarchy_ms` perto de 94, com `set: 0`).
4. **A decisão do tempo** (seção 5): (a), (b) ou (c).
5. **O sim para a 2b:** o medidor, o recorte e o Polar inteiro.

Nenhum commit. A 2b só começa com o seu sim.

**Validada em 21/12/2026:** opção (a), a decisão 271. A 2b entrou com dois acréscimos: a guarda contada por etapa, com o projeto de controle (seção 12.2), e a correção da seção 3.1.

# Parada 2b: o medidor, o recorte e o Polar inteiro

## Resumo da 2b

- **Nenhuma linha cheia falsa** [verificado]. São 854 cheias novas no recorte e 5.807 no inteiro, todas pela regra do singleton (`type_rule` `"singleton"`). O mypy concorda em 853 e em 5.798. As 10 que ele não confirma, eu conferi no fonte, uma a uma, e as 10 estão certas (seção 11.2).
- **O medidor é fiel** [verificado]. As 18.203 respostas do recorte têm a mesma classe que as do `/api/calls` do binário da árvore: 18.203 iguais, 0 diferentes.
- **Previsto e medido:**
  - No recorte, as 854 previstas viraram, com o alvo previsto, e nenhuma outra.
  - No inteiro, de 5.809 previstas viraram **5.807**. As **2** que faltam têm o import dentro de uma função, sob condição. A guarda de uma ligação só (RD-270) as tira, como manda a regra, e por isso a previsão estava errada nelas. Por causa dessas duas, as lacunas acima do limite do inteiro vão a **5.289** (a previsão dizia 5.288).
  - Não previstas: 0. Divergências entre a C3 e a busca em profundidade: 0.
- **O Healthchecks e o ray tracer** saem com todas as respostas iguais: 16.287 e 2.545.
- **A amostra:** mudam **19 PL**, exatamente as previstas. Saem as marcas das PL-152, 155, 156, 159 e 171, e muda o campo "inteiro" da PL-186. As marcas vão de **26 para 21** (seção 13, só proposta).
- **A guarda enxerga** [verificado]:
  - no projeto de controle, ela pega as 6 trocas em produção, uma a uma, e ignora a do teste e a do parâmetro;
  - no Polar e no Healthchecks, nenhuma escrita de produção chega a um módulo do projeto (seção 12.2).
- **Um achado no código, que não corrigi** (seção 12.5) [verificado]. Na edição guardada `polar-d2`, 37 das 280 lacunas com o detalhe `module_not_read` trazem o nome **relativo**, como foi escrito no import (`module_not_read=.service`). O irmão `module_not_analysed` nunca sai relativo. Não é linha cheia falsa; a decisão é sua (seção 19, pergunta 1).

## 9. O medidor (item 4) [verificado]

- **Onde:** `…\p2\medidor\`, uma cópia do `crates/` de agora (as fontes `557fb6bb…`). Só acrescentei funções de leitura:
  - no fim de `resolve.rs`: o anexo da documentação (`documentacao-5g\scripts\anexo-resolve.rs`), mais um bloco `p2_*`, com `p2_trace` (o rastro passo a passo do `python_receiver` e do `singleton_class`), `p2_writes`, `p2_rebound`, `p2_singletons` e `p2_unread`;
  - no fim de `graph/v2.rs`: o `medir5d_answer` da documentação e o `medir5g_extra`, que dá o `type_rule` e o detalhe;
  - os exemplos `examples/medir5g.rs` e `examples/guarda5g.rs`.

  Nenhuma linha do código da regra mudou na cópia. Compilei com `--locked --offline`.
- **Conferência antes de usar:** o medidor contra a API, no run novo do recorte (`20261221-200555`, grafo `a442199d…`). O `/api/calls` foi chamado função por função, pelo `L.answers` do portão, com o binário da árvore, em 1.945 s.

| | Medidor | API | Mesma classe | Diferentes |
|---|---:|---:|---:|---:|
| Recorte | 18.203 | 18.203 | **18.203** | **0** |

  A classe é cheia, cheia para fora, tracejada, lacuna com o motivo, ou acima do limite (`scripts\classes.js`, o mesmo da documentação). O número de alvos também bate em todas. A resolução só difere no nome interno do medidor (`homonym`) para as respostas para fora, as lacunas e as acima do limite, que a API chama pelo nome público. Saída em `med\confere-medidor.json`.
- **As rodadas:**

| Medição | Chamadas | Tempo |
|---|---:|---:|
| Recorte | 18.203 | 15 s |
| Healthchecks | 16.287 | 13 s |
| Ray tracer | 2.545 | 0 s |
| Inteiro | 139.062 | 814 s |
| Edição guardada `polar-d2` (v11) | 17.136 | 14 s |

  No inteiro há 139.020 chaves `path@início-fim` distintas: 42 chaves se repetem. Uso as 139.020 na comparação, como a documentação.
- **O "antes":** as respostas guardadas na documentação (`documentacao-5g\med\`). A comparação está em `cmp\{hc,rt,recorte,inteiro}.jsonl`. A documentação mediu o ray tracer sem o campo `decorates`; ele foi normalizado para falso na comparação. Fora isso, nada foi ajustado.

## 10. O que mudou (item 5) [verificado]

### 10.1 Todas as chamadas que mudaram de resposta

| Projeto | Iguais | Tracejada → cheia | Acima do limite → cheia | Outra mudança |
|---|---:|---:|---:|---:|
| Healthchecks | 16.287 | 0 | 0 | 0 |
| Ray tracer | 2.545 | 0 | 0 | 0 |
| Recorte | 17.349 | **842** | **12** | 0 |
| Inteiro | 133.213 | **4.369** | **1.438** | 0 |

- **Um grupo só**, nos dois: chamadas `obj.metodo()` em que `obj` é um singleton do projeto. Todas saem com `type_rule` `"singleton"`, o rastro do `p2_trace` termina em `ok:Classe:arquivo:exact`, e o alvo é o método da classe do singleton. Nenhuma chamada foi de cheia para outra coisa, e nenhuma lacuna mudou de motivo.
- **Por classe, no recorte:** `SubscriptionService` 485, `OrderService` 274, `BillingEntryService` 47, `BillingIntervalService` 24, `InvoiceService` 21 e `ReceiptService` 3.
- **10 chamadas do recorte têm o rastro `ok` mas continuam tracejadas.** São as `@overload`: a classe é achada, e o método tem várias assinaturas. É a regra antiga da tracejada, igual antes e depois.

### 10.2 As lacunas acima do limite

| | Previsto | Medido |
|---|---|---|
| Recorte | 374 → 362 | 374 → **362** |
| População do portão | 203 → 191 | 203 → **191** (seção 4.2) |
| Inteiro | 6.727 → 5.288 | 6.727 → **5.289** |

A diferença de 1 no inteiro é a chamada de `polar/backoffice/organizations_v2/endpoints.py:4323` (seção 11.3).

### 10.3 A tabela de transição da amostra

Primeiro, conferi a medição contra a linha de base: as 201 PL do recorte saem do "antes" com a categoria da `f520fce7…`, sem nenhuma diferença. Depois, as 19 que mudam (`transicao\amostra.json`):

| PL | Recorte | Inteiro | Verdade | Tipo da verdade | Artefato (RD-226) |
|---|---|---|---|---|---|
| PL-151 | ambigua → correta | ambigua → correta | `OrderService.void_pending_orders_for_subscription` | no projeto | não → não |
| PL-152 | ambigua → correta | lacuna_acima_do_limite_projeto → correta | `SubscriptionService.update` | no projeto | **sim → não** |
| PL-154 | ambigua → correta | ambigua → correta | `SubscriptionService.pause` | no projeto | não → não |
| PL-155 | ambigua → correta | lacuna_acima_do_limite_projeto → correta | `SubscriptionService.list` | no projeto | **sim → não** |
| PL-156 | ambigua → correta | lacuna_acima_do_limite_projeto → correta | `SubscriptionService.create` | no projeto | **sim → não** |
| PL-157 | ambigua → correta | ambigua → correta | `SubscriptionService.cycle_meters` | no projeto | não → não |
| PL-158 | ambigua → correta | ambigua → correta | `OrderService.handle_payment_failure` | no projeto | não → não |
| PL-159 | ambigua → correta | lacuna_acima_do_limite_projeto → correta | `SubscriptionService.list` | no projeto | **sim → não** |
| PL-161 | ambigua → correta | ambigua → correta | `SubscriptionService.update_trial` | no projeto | não → não |
| PL-164 | ambigua → correta | ambigua → correta | `SubscriptionService._send_webhook` | no projeto | não → não |
| PL-165 | ambigua → correta | ambigua → correta | `SubscriptionService.update_product` | no projeto | não → não |
| PL-167 | ambigua → correta | ambigua → correta | `OrderService.trigger_payment` | no projeto | não → não |
| PL-168 | ambigua → correta | ambigua → correta | `SubscriptionService.update_product` | no projeto | não → não |
| PL-170 | ambigua → correta | ambigua → correta | `OrderService._on_order_paid` | no projeto | não → não |
| PL-171 | ambigua → correta | lacuna_acima_do_limite_projeto → correta | `SubscriptionService.cycle` | no projeto | **sim → não** |
| PL-172 | ambigua → correta | ambigua → correta | `OrderService.trigger_payment` | no projeto | não → não |
| PL-173 | ambigua → correta | ambigua → correta | `InvoiceService.compute_order_checksum` | no projeto | não → não |
| PL-175 | ambigua → correta | ambigua → correta | `OrderService.trigger_payment` | no projeto | não → não |
| PL-186 | sem_candidato → sem_candidato | **ambigua → correta** | `TaxCalculationService.calculate` | no projeto | sim → sim |

- **O motivo** é o mesmo nas 19: o receptor é um singleton do projeto, e a resposta é `type`, com 1 alvo e `type_rule` `"singleton"`.
- **As 13 sem marca** são as que o portão mediu (seção 4).
- **As 5 com a marca saindo** passam a ter a mesma categoria nos dois (`correta`).
- **A PL-186 continua artefato.** No recorte, o arquivo da classe não está nas pastas, e a resposta continua `sem_candidato`; no inteiro, ela vira `correta`.

## 11. As linhas cheias novas (item 6) [verificado]

### 11.1 Contra o mypy

| | Previstas | Viraram | Alvo igual ao previsto | mypy concorda | mypy sem alvo | mypy sem registro |
|---|---:|---:|---:|---:|---:|---:|
| Recorte | 854 | 854 | 854 | 853 | 1 | 0 |
| Inteiro | 5.809 | 5.807 | 5.807 | 5.798 | 5 | 4 |

A régua do mypy é a da documentação (`passo-05e\tipos\tipos-polar-hoje.jsonl`), casada por arquivo, linha, nome chamado e coluna. Saídas em `cheias\{recorte,inteiro}.json` e `cheias\*-novas.jsonl`.

### 11.2 As que o mypy não confirma, no fonte

| Onde | Chamada | Alvo do Librarian | Conferido no fonte |
|---|---|---|---|
| `tests/subscription/test_service.py:9051` (recorte e inteiro) | `subscription_service.cycle(` | `SubscriptionService.cycle` | import único em `:127`; `SubscriptionService` em `polar/subscription/service.py:636` `cycle` em `:1359`; o singleton, `subscription = SubscriptionService()`, em `:5482`: **certa** |
| `migrations/versions/2026-09-21-1622_add_production_meter_covering_index.py:24` e `:62` | `settings.is_production()` | `Settings.is_production` | `Settings` em `polar/config.py:118`, `is_production` em `:992`, `settings = Settings()` em `:1049`: **certa** |
| `migrations/env.py:72` | `settings.get_postgres_migration_dsn("asyncpg")` | `Settings.get_postgres_migration_dsn` | `:938` do mesmo `config.py`: **certa** |
| `tests/user/test_service.py:919` | `user_service.identity_verification_verified(` | `UserService.identity_verification_verified` | `polar/user/service.py:235`: **certa** |
| `tests/customer_meter/test_service.py:1815` | `customer_meter_service.update_customer(…)` | `CustomerMeterService.update_customer` | `polar/customer_meter/service.py:244`: **certa** |
| `polar/meter/tasks.py:66` | `meter_service.create_billing_entries(session, meter)` | `MeterService.create_billing_entries` | `polar/meter/service.py:799`: **certa** |
| `polar/customer_meter/service.py:478` e `services/event-mover/src/event_mover/__init__.py:104` | `event_service.create_event(session, event)` e `event_service.move_staged_events(session, limit)` | `EventService.create_event` e `move_staged_events` | `polar/event/service.py:1235` e `:1203`: **certas** |

Em todas, o nome do singleton tem uma ligação só no módulo, a classe tem uma ligação só, e não há escrita no módulo (o `rebound` vazio). **Nenhuma é falsa.** Das 10, 4 estão "sem registro" (as 3 das migrações e a do `services/event-mover`): o mypy não tem tipo nenhum nessas linhas. As outras 6 estão "sem alvo": o mypy tem a linha, mas sem o método. [leitura] As 4 sem registro estão em arquivos fora do que o mypy checou na régua; nas 6 sem alvo, não fui atrás do porquê, porque o fonte já responde se a ligação está certa.

### 11.3 As previstas que não viraram

| Onde | Antes e depois | Por quê |
|---|---|---|
| `polar/backoffice/organizations_v2/endpoints.py:4323` | acima do limite → acima do limite | o import do singleton está dentro da função, sob um `try:` (`:4318-4321`); o rastro sai `caller_binding_not_once` |
| `polar/payout_account/service.py:163` | tracejada → tracejada | o import está dentro da função, sob um `if` (`:159-161`); mesmo motivo |

[leitura] É a guarda da RD-270 (o `only_binding` onde a chamada vê o nome) agindo como foi decidida. O script da previsão via só o import, não a condição em volta dele. **Não é defeito do código**; a previsão é que errou nessas duas.

### 11.4 As que viraram sem estar previstas

Nenhuma, no recorte e no inteiro.

Das 5.819 chamadas que o script da previsão marcava, 10 **já eram cheias** antes, pelo tipo escrito no próprio arquivo, com o mesmo alvo: as 9 de `precheck_engine`, em `polar/merchant_migration/precheck.py`, e uma em `polar/posthog.py:147`. Elas continuam cheias, com o `type_rule` antigo, e não entram na conta das mudanças: 5.819 − 10 = 5.809.

### 11.5 A segunda ordem

O tipo de uma variável que vem do retorno de um método chamado por singleton (`x = svc.metodo(); x.outro()`).

| | Usos | Mudaram |
|---|---:|---:|
| Recorte | 2 | 0 |
| Inteiro | 40 | 0 |

- Das 40, **37** vêm de `x = await svc.metodo(…)`. O tipo pelo retorno (2.3c) só lê `x = Chamada(…)` direto (`crates/librarian-ingest/src/extractors/python_types.rs:154`, `if let ast::Expr::Call(c) = a.value`), e o `await` fica de fora.
- As outras **3** são de `notifications.parse_payload`, cujo retorno `NotificationPayload` sai `Undecided`.
- Por tipo de retorno: 28 são de fora do projeto ou primitivos, com `await`; 3 sem `await`; 9 são de uma classe do projeto, com `await`.
- [leitura] Só as 9 poderiam ganhar uma linha nova, se o `await` fosse lido. Não é defeito deste passo; vai para "Para acompanhar" (seção 18).

Lista em `segunda\*.json`.

### 11.6 A C3 e a busca em profundidade

Nas 5.807 (e nas 854), o alvo do Librarian é igual ao que a previsão achou pela C3. **Divergências: 0.**

## 12. As contagens que a P1 deixou (item 7) [verificado]

### 12.1 A classe do singleton que grava `self.m = …` ou religa `m`

**0 de 854** no recorte e **0 de 5.807** no inteiro (`religa\{recorte,inteiro}.json`, `scripts\religa.py`). Nenhuma chamada nova vai a um método que a própria classe troca.

O script foi conferido num controle (`religa\controle\`). Ele pega as 4 formas (`self.m = …`, `m = …` no corpo da classe, `setattr(self, "m", …)` e o import com o nome `m` no corpo) e deixa de fora o método limpo.

O que ele não pega: o nome montado em execução, `__dict__`, `exec`/`eval` e a troca feita por uma subclasse.

### 12.2 A guarda: os singletons tirados e o que ela enxerga

**Os singletons tirados pela guarda:** 0 no recorte, 0 no Healthchecks e 0 no inteiro, como previsto. O ray tracer não tem Python. No `polar-d2` guardado, também 0.

**O projeto de controle** (o da documentação, `documentacao-5g\atrib\controle\`, refeito em `p2\controle\`). Há uma variante para cada troca, mais uma com todas, cada uma num run próprio, numa raiz com `.git`:

| Variante | A troca em produção | Resposta de `uso.py` | Conjunto da guarda |
|---|---|---|---|
| v0 (sem troca) | — | `type`/cheia, `type_rule` `"singleton"`, → `Service.run` | vazio |
| v1 | `pkg/a.py`: `from pkg.sub import svc` e `svc.service = None` | `unique`/tracejada, pelo nome | `pkg/sub/svc.py`, `service` |
| v2 | `pkg/b.py`: `import pkg.sub.svc` e `pkg.sub.svc.service = None` | `unique`/tracejada | o mesmo |
| v3 | `pkg/c.py`: `import pkg.sub.svc as m` e, numa função, `m.service += 1` | `unique`/tracejada | o mesmo |
| v4 | `pkg/c.py`: `setattr(m, "service", None)` numa função | `unique`/tracejada | o mesmo |
| v5 | `pkg/c.py`: `del m.service` numa função | `unique`/tracejada | o mesmo |
| v6 | `pkg/d.py`: na função, `from pkg.sub import svc as alias` e `alias.service: int = 1` | `unique`/tracejada | o mesmo |
| tudo | as 6 | `unique`/tracejada | o mesmo |

As escritas que ela ignora, em todas as variantes:

- **A do teste** (`tests/test_x.py`: `svc.service = …`) chega ao módulo, mas fica de fora pela marca de produção.
- **A do parâmetro** (`pkg/f.py`: `svc.service = …`, com `svc` parâmetro) sai com a base `Some(None)`, sem import, e fica de fora.
- **As de `pkg/e.py`** (`s.run = …` e `r.estado = …`, os tipos B e C do `atribuicoes.py`) são escritas no objeto, não no módulo. A guarda não olha essas, como decidido na RD-266.

No mesmo controle, o `atribuicoes.py` da documentação dá 6 A em produção, 1 A em teste, 2 B e 1 C (`documentacao-5g\atrib\controle.json`). A guarda pega as mesmas 6 A, uma por variante, e deixa de fora as mesmas.

**O funil do fato `attribute_writes`** (`guarda\funil-*.json`, pelo `p2_writes`):

| | Todas | Em teste | Em produção | Base `self` | Base local ou parâmetro | Base ligada a import | Import sem arquivo no projeto | Chega a módulo do projeto |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Recorte | 1.058 | 540 | 518 | 292 | 220 | 6 | 6 | **0** |
| Healthchecks | 2.575 | 2.223 | 352 | 89 | 261 | 2 | 2 | **0** |
| Inteiro | 5.972 | 3.365 | 2.607 | 1.718 | 871 | 18 | 18 | **0** |

- **As escritas de produção com a base ligada a um import** vão todas a módulos de fora:
  - no recorte: botocore, email_validator, pydantic (2) e fastapi (2);
  - no Healthchecks: `django.conf.settings`;
  - no inteiro: asyncio 8, pydantic 2, fastapi 2, stripe 1, botocore 1 e email_validator 1, além de 3 pelo `stripe_lib` de `polar/integrations/stripe/service.py`. Esse nome é a reexportação do módulo de fora `stripe` em `polar/integrations/stripe/__init__.py:1`; o módulo do projeto não tem a escrita.
- **Em teste, no inteiro, 17 escritas chegam a módulo do projeto:** `policy._cache` (4, `tests/organization_review/test_policy.py`, em `polar/organization_review/policy.py`) e `health_module._heartbeat_checker` (13, `tests/worker/test_health.py`, em `polar/worker/_health.py`). Nenhuma é de singleton, e as 17 ficam de fora pela marca de teste.

**Comparado com o `atribuicoes.py`** (`documentacao-5g\atrib\polar.json` e `hc.json`):

| | `attribute_writes` | `atribuicoes.py` |
|---|---|---|
| O que conta | toda escrita `x.y = …` (com `+=`, `del`, anotada e `setattr` literal), por arquivo | só as escritas que tocam um singleton (A no módulo, B num método, C num atributo) |
| Trocas do singleton em produção (A) no Polar | 0 (nenhuma escrita de produção chega a módulo do projeto) | 0 |
| Polar, em teste | 3.365 escritas, das quais 17 chegam a módulo do projeto, nenhuma num singleton | 2 C: `posthog.client = …` (`tests/observability/observability/test_posthog_client_context.py:26` e `:30`) |

- **Por que os totais diferem:** os dois contam populações diferentes. O fato registra toda escrita; o script só as que tocam um singleton.
- **As 2 C do script estão no fato:** são 2 das 3.365 escritas de teste, com a base `posthog` ligada a um import de um nome (o objeto), não de um módulo. Por isso não "chegam a módulo".
- **As A batem:** 0 nos dois, no Polar e no Healthchecks. No controle, 6 e 6 (acima).
- **O ponto cego é o mesmo nos dois:** o `mod` que chega por reexportação (P1, seção 10, limite 6). No Polar, esse caso não aparece em produção: os 3 do `stripe_lib` reexportam um módulo de fora.

### 12.3 Os nomes ligados mais de uma vez, sob condição ou com `import *` depois (inteiro)

`risco\inteiro.json` e `risco\cheias-inteiro.json`, pelo `scripts\risco.py`:

- **Nomes em risco:** 326, em 138 arquivos. Por motivo, contados mais de uma vez quando há mais de um: mais de uma ligação 28, sob condição 293, `import *` depois 16.
- **Linhas cheias da regra antiga do tipo escrito que dependem de um desses nomes:** 11 de 5.557.
  - 1 com o mypy concordando.
  - **10 no `packages/sdk`**, sem registro no mypy, todas por um import único sob condição (`if TYPE_CHECKING:`). Conferidas no fonte: há uma classe `Outpost` só (`packages/sdk/src/polar_sdk/outpost/client.py:868`, com os métodos em `:1068-1313`, reexportada em `outpost/__init__.py:4`) e uma `PolarAsyncBase` só (`base.py:346`, com `_meter` em `:465` e `_benefit` em `:488`). As 10 estão **certas**.
- **Nenhuma falsa.** É o ponto da P1, seção 15.3 ("o tipo escrito lê o último import da classe"): no Polar inteiro, ele não produz nenhuma cheia errada hoje.

### 12.4 Os singletons trocados nos testes (RD-254)

`patches\lista.jsonl` e `patches\resumo.json`, no inteiro:

- **901 trocas** de 55 singletons, em 147 arquivos de teste.
- **Por forma:**

| Forma | Trocas |
|---|---:|
| `mocker.patch` (texto) | 474 |
| `mocker.patch.object` | 294 |
| `monkeypatch.setattr` | 115 |
| `patch` (texto) | 16 |
| `patch.object` | 2 |

- **Os maiores:** `settings` 274, `stripe` 140, `subscription` 124, `webhook` 28, `polar_self` 26 e `order` 25.
- **Um alvo de troca não está no fato `singletons`:** o `email_sender`. Em `polar/email/sender.py:246-251`, ele é anotado (`email_sender: EmailSender`) e ligado duas vezes, sob condição (`ResendEmailSender()` em `:248`, `LoggingEmailSender()` em `:251`). Pela regra (RD-262 e uma ligação só), não é singleton, e nenhuma chamada por ele vira cheia.
- [leitura] Isso confirma a RD-254: em teste, a linha cheia diz a classe do código, não o dublê que o teste põe no lugar.

### 12.5 A edição guardada `polar-d2` e o `module_not_read`

Numa cópia (`p2\studio-recorte\…\polar-d2\runs\20261210-054244\edition`, perfil v11, 7 arquivos não lidos: `polar/kit/http.py`, `polar/models/checkout.py`, `polar/order/export.py`, `polar/order/service.py`, `polar/subscription/export.py`, `polar/worker/_asyncio.py` e `polar/worker/_sqlalchemy.py`). Resultado em `guarda\d2-detalhes.json`, pelo `scripts\detalhe-d2.js`.

- **280 lacunas** `NO_CANDIDATE_IN_PROJECT` ganham o `module_not_read`:

| Detalhe | Lacunas |
|---|---:|
| `polar.order.service` | 242 |
| `.service` | 28 |
| `.export` | 4 |
| `._sqlalchemy` | 3 |
| `.http` | 1 |
| `._asyncio` | 1 |
| `polar.kit.http` | 1 |

  A categoria, a certeza e o motivo não mudam. O grafo também não (o portão rodou o `verify-graph` nela, na 2a).
- **Pela reexportação (o limite da P1, seção 10a):** os `__init__.py` lidos que importam de um dos 7 são `polar/models/__init__.py:22` (`from .checkout import Checkout`) e `polar/worker/__init__.py:30` (`from ._sqlalchemy import AsyncReadSessionMaker, SQLAlchemyMiddleware`).
  - **31 chamadas** usam esses nomes pelo pacote: todas são `SQLAlchemyMiddleware.get()`, com `from polar.worker import SQLAlchemyMiddleware`.
  - Na edição guardada, as 31 saem **tracejadas** (`homonym`, 5 candidatas), não lacunas. Por isso não levam o detalhe, e o limite da seção 10a não chega a dar uma lacuna calada aqui. No v12, as mesmas 31 são cheias pelo tipo.
  - **Das 280, nenhuma chega por reexportação.**
  - O que a conta não pega: o uso do nome reexportado sem o import pelo pacote na própria chamada, como uma anotação `x: Checkout` e depois `x.m()`.

**Achado (não corrigi): 37 dos 280 detalhes trazem o nome relativo.**

- **O que acontece:** em `crates/librarian-ingest/src/resolve.rs:1640-1660`, o `module_not_read` monta as tentativas com o texto do import, como foi escrito (`Import::From(p, n)` dá `{p}{n}` e `p`), e devolve a primeira que tem arquivo. Quando o import é relativo, o detalhe sai relativo.
- **Exemplo:** `polar/order/tasks.py:316`, `order_service.handle_payment_failure(session, order)`, com `from .service import order as order_service`, sai `gap:NO_CANDIDATE_IN_PROJECT[module_not_read=.service]`. O módulo é `polar.order.service`, e as outras 242 lacunas para ele levam o nome absoluto.
- **Por que importa** [leitura]: o mesmo `.export` pode ser `polar.order.export` ou `polar.subscription.export`. Quem lê o detalhe sem o arquivo da chamada não sabe qual módulo é.
- **O irmão não faz isso:** o `module_not_analysed` (`resolve.rs:1621-1634`) só dispara pelo `project_module`, que recusa o `.`. No recorte v12, ele tem 2.394 detalhes e nenhum relativo.
- **O alcance:** no v12 há 0 arquivos não lidos nos três projetos (RD-257), e o detalhe não sai em nenhum run novo. Só a edição guardada `polar-d2` o mostra. O portão não compara detalhe.
- **Não é linha cheia falsa** e não muda categoria. A spec (`spec-05g-singletons.md:59`) e a RD-257 dizem "irmão do `module_not_analysed`", sem dizer a forma do nome.

A decisão é sua (seção 19, pergunta 1).

## 13. As marcas propostas (item 8, RD-259) [verificado], sem gravar

| | Previsto | Medido |
|---|---|---|
| Saem | PL-152, 155, 156, 159 e 171 | as mesmas 5 |
| Mudam | o campo "inteiro" da PL-186 (`ambigua` → `correta`) | o mesmo |
| Entram | nenhuma | nenhuma |
| Total | 26 → 21 | 26 → **21** |

- Antes de propor, conferi que cada marca de hoje é igual à categoria medida no "antes", no recorte e no inteiro: nenhuma diferença.
- **Com as 21 marcas, contam 180 chamadas do Polar:** `correta` 64, `fora_certa` 43, `candidatos_falsos` 17, `ambigua` 13, `lacuna_acima_do_limite_fora` 14, `sem_candidato` 29. Todas com a verdade no projeto.
- [leitura] O portão, com as marcas novas e a linha de base regravada, teria 64 `correta` no Polar. Gravar é da P3, com o seu sim.

## 14. Previsto e medido, lado a lado

| Item | Previsto | Medido | Diferença explicada |
|---|---|---|---|
| Medidor contra a API (recorte) | mesma classe nas 18.203 | 18.203 de 18.203 | — |
| Healthchecks e ray tracer | todas iguais | 16.287 e 2.545 iguais | — |
| Cheias novas, recorte | 854 | 854, todas com o alvo previsto | — |
| Cheias novas, inteiro | 5.809 | 5.807 | as 2 do import sob condição (11.3) |
| Não previstas | 0 | 0 | — |
| Lacunas acima do limite, recorte | 374 → 362 | 374 → 362 | — |
| População do portão | 203 → 191 | 203 → 191 | — |
| Lacunas acima do limite, inteiro | 6.727 → 5.288 | 6.727 → 5.289 | uma das 2 de 11.3 era acima do limite |
| C3 × busca em profundidade | — | 0 divergências | — |
| Linhas cheias falsas | 0 | 0 | — |
| PL que mudam | 19 | as mesmas 19 | — |
| Marcas | 26 → 21 | 26 → 21 | — |
| Classe que religa o método | — | 0 e 0 | — |
| Tirados pela guarda | 0 nos três | 0 nos três | — |
| Cheias do tipo escrito sob nome em risco | — | 11, todas certas | — |
| `module_not_read` na edição guardada | as lacunas dos 7 ganham o detalhe | 280; 0 por reexportação | **37 com o nome relativo (achado, 12.5)** |

## 15. As conferências do fim (item 9) [verificado]

| O quê | Esperado | Achado ao fim |
|---|---|---|
| Fontes (`sourceHash`) | `557fb6bb…`, 250 | `557fb6bb12f13bd7…`, 250 |
| Previsão | `367db4c1…` | `367db4c146be50c7…` |
| Linha de base | `f520fce7…` | `f520fce74e8122aa…` |
| `.studio` original: Healthchecks, ray tracer, `polar-d2` | `cbf718d99cc6…`, `44c30cc5b50d…`, `77d5301bfc83…` | os três iguais (933, 43 e 266 arquivos) |
| `facts.jsonl` | `57a5546d7f89…` | igual |
| Os 9 arquivos da árvore contra a cópia | iguais | `sha256sum -c`: 9 de 9 OK |
| `git status` | o do começo, mais este arquivo | os mesmos 9 itens; este arquivo está dentro do `?? docs/reports/passo-05g/` (que agora tem `parada-1.md` e `parada-2.md`) |
| Worktree | removido | `git worktree remove` feito; `git worktree list` mostra só a árvore principal |

## 16. O que mudou em cada crate (RD-91) [verificado]

Nada, em nenhum crate. `crates/` está como a P1 deixou: as fontes `557fb6bb…` no começo e no fim, e os 5 arquivos mudados mais o teste novo iguais à cópia de segurança. As funções de medição existem só nas cópias `…\p2\medidor\` e `…\p2\medidor-tempo\`.

## 17. As pastas temporárias (só lista, nada apagado)

Em `C:\Users\beatl\librarian-gabaritos\passo-05g\p2\` (2,2 GB no total):

| Pasta | O quê | Tamanho |
|---|---|---:|
| `studio-recorte\` | a cópia da `.studio` com os três runs novos e o run guardado | 861 MB |
| `wt-target\` | a compilação do `c9cc009` (o worktree já saiu) | 380 MB |
| `medidor\` | o medidor da 2b, com o `target\` | 367 MB |
| `medidor-tempo\` | o medidor do tempo da 2a, com o `target\` | 353 MB |
| `med\` | as medições (recorte, Healthchecks, ray tracer, inteiro, edição guardada) | 204 MB |
| `cmp\`, `api\`, `cheias\`, `guarda\`, `controle\` | as comparações, as respostas da API, as cheias, a guarda e o controle | 7 MB, 6 MB, 3 MB, 3 MB e 1 MB |
| `copia-da-arvore\`, `portao\`, `patches\`, `transicao\`, `scripts\`, `risco\`, `tempo\`, `segunda\`, `religa\` | o resto | < 1 MB cada |

- **Em `%TEMP%`:** não há nenhuma `librarian-precisao-*`. Há uma `librarian-copies\` (4,8 MB) com 246 subpastas `project-*` e uma `conta-*`:
  - 49 subpastas em cada um destes horários: 14:58, 15:06, 15:40, 15:42-15:43 e 16:52 de 21/12, mais uma de 19/12.
  - [leitura] São cópias de testes (`cargo test`). Esta sessão não rodou `cargo test` (conferido no histórico dela), e o primeiro run da 2a é de 17:05; devem ser das rodadas de teste da P1 e da revisão.
  - Não apaguei nada.

## 18. Para a P3

- **As decisões a transcrever no `decisoes.md`:**
  - as **262 a 270**, do `parada-1.md`, seção 13 (perguntas 1 a 8 e o ajuste A) e seção 15;
  - mais a **271**, desta parada: o custo da guarda fica como está, opção (a) da seção 5. O número vai para o item de "Para acompanhar" sobre reler os fatos por pedido.
- **As marcas:** as 21 da seção 13, com a linha de base regravada, só com o seu sim.
- **Para acompanhar** (do `parada-1.md`, seção 15.3, mais os desta parada):
  - **O custo de reler os fatos por pedido:** a guarda leva 94 ms no inteiro depois da hierarquia, que leva 2.614 ms; sozinha, 501 ms (seção 3.2).
  - **O tipo escrito lê o último import da classe** (a regra antiga). No Polar inteiro, 11 cheias dependem de um nome em risco, todas certas (seção 12.3). Contar a forma a cada projeto novo do portão.
  - **Os limites escritos da guarda** (RD-266, RD-267): `s.m = …`, o arquivo fora das pastas ou não lido, e o `mod` que chega por reexportação.
  - **O singleton anotado** (RD-262) e o **`__init__` que reexporta de um arquivo não lido** (seção 10a). Na edição guardada, este último aparece como 31 tracejadas, não como lacuna (seção 12.5).
  - **Novo: o `await` no tipo pelo retorno** (`python_types.rs:154`). Na segunda ordem do Polar inteiro, 9 usos com retorno de classe do projeto ficam sem tipo por isso (seção 11.5).
  - **Novo, se você decidir assim na pergunta 1:** o nome relativo no `module_not_read`.
- **A seção 12 do `docs/reports/documentacao-5g/parada-2.md`** continua sem commit (o `M` no `git status`). Ela entra no commit da documentação do passo.

## 19. Perguntas ao usuário

### Pergunta 1. O nome relativo no detalhe `module_not_read` (seção 12.5)

37 dos 280 detalhes da edição guardada saem como `module_not_read=.service`. O detalhe não diz qual módulo é sem o arquivo da chamada.

- **(a) Corrigir na P3,** antes do commit: o detalhe passa a levar o nome absoluto (`polar.order.service`), como o `module_not_analysed`. É uma mudança pequena no `module_not_read`, com um teste com import relativo. Não muda categoria nem portão, e no v12 não aparece em nenhum run.
- **(b) Deixar como está e registrar** como limite em "Para acompanhar".
- **(c) Abrir um passo pequeno próprio** depois do 5g.

**Recomendo (a).** O detalhe existe para dizer qual módulo não foi lido, e o nome relativo deixa isso ambíguo. A correção não toca a regra do singleton nem a régua. Pela regra da sessão, não corrigi: a mudança no código é decisão sua.

### Pergunta 2. As 2 previstas que não viraram (seção 11.3)

O import dentro da função, sob `try:` ou `if`, tira o singleton pela RD-270, e a previsão contava essas duas.

- **(a) Aceitar como está:** a regra fez o que a RD-270 manda. O relatório da P3 registra a diferença de 2 e o 5.289.
- **(b) Pedir que a regra aceite o import único dentro da função mesmo sob condição.** Isso reabriria a RD-270; não recomendo.

**Recomendo (a).**

### Pergunta 3. O `await` no tipo pelo retorno (seção 11.5)

- **(a) Só registrar** em "Para acompanhar", com os 9 usos do Polar inteiro.
- **(b) Planejar um passo** para ler `x = await Chamada(…)`.

**Recomendo (a).** Está fora deste passo, e o ganho medido é pequeno (9 usos).

### Pergunta 4. As marcas e a linha de base (seção 13)

- **(a) Na P3, gravar as 21 marcas e regravar a linha de base,** com uma rodada do portão antes e outra depois, como nos passos anteriores.
- **(b) Outra ordem ou outro conjunto.**

**Recomendo (a).** As 21 saem da medição, sem nenhuma entrada nova.

### Pergunta 5. As pastas temporárias (seção 17)

- **(a) Apagar `wt-target\`, `medidor-tempo\` e `studio-recorte\` depois do fechamento da P3,** e manter as medições pequenas (`med\`, `cmp\` e o resto) como registro.
- **(b) Manter tudo até o fim do passo.**
- **(c) Apagar já** o `wt-target\` (o worktree saiu, e ele não serve para mais nada).

**Recomendo (a).** A P3 pode querer refazer uma medição sobre a mesma cópia.

## 20. O que você valida na 2b

1. **O medidor:** `…\p2\med\confere-medidor.json`, com `"iguais": 18203` e `"diferentes": 0`.
2. **As cheias contra o mypy:** `…\p2\cheias\recorte.json` (`"mypy:concorda": 853`, `"nao_previstas": []`) e `…\p2\cheias\inteiro.json` (`"mypy:concorda": 5798`, a lista `nao_confirmadas` com as 9 da seção 11.2, e `previstas_que_nao_viraram` com as 2 `caller_binding_not_once` da seção 11.3 e as 10 que já eram cheias, da seção 11.4). Neste arquivo, a seção 11.2: as 10 conferidas no fonte, com `arquivo:linha`.
3. **A amostra:** `…\p2\transicao\amostra.json`, com `"muda": 19`, `"antes_recorte_igual_a_base": 201` e `"propostas": 21`. Neste arquivo, a tabela da seção 10.3.
4. **A guarda:** `…\p2\controle\controle.json` (a v0 com `type/singleton`; da v1 à v6 e a "tudo" com `unique/dashed` e o `rebound` `[pkg/sub/svc.py, service]`) e `…\p2\guarda\funil-inteiro.json` (`"producao_chega_a_modulo_do_projeto": 0`, `"conjunto_da_guarda": []`).
5. **O achado:** `crates/librarian-ingest/src/resolve.rs:1640-1660` (o `dotted` devolvido é o texto do import) e `…\p2\guarda\d2-detalhes.json` (`"relativos": 37`, a lista com `polar/order/tasks.py:316`). A resposta à pergunta 1.
6. **As perguntas 2 a 5** (seção 19).

Nenhum commit, nenhuma marca, nenhuma linha de base, e a P3 não começou.
