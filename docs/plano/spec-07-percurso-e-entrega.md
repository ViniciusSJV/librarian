# Spec do passo 7: percorrer e entregar por contrato

**Estado:** Parada 4 da sessão de documentação, validada pelo usuário em 30/11/2026.

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md). Desenho: [desenho.md](desenho.md), seções 7 e 10. O contrato: [contrato/delivery-v0.schema.json](contrato/delivery-v0.schema.json). Classificação: [classificacao.md](classificacao.md), parte E (E-muda 1 a 3, EF1, EF4, EFa2, ES1). Relatórios citados: [08](../reports/mapeamento/08-percurso-envelope.md) seções A e E, [09](../reports/mapeamento/09-inventario-mensagens.md) MAP-O120 e O125.

## Objetivo

Um percurso só, pelas ligações guardadas: a partir de um ou mais nós de entrada, o Librarian anda pelas linhas cheias e pelas tracejadas com visto, para na tracejada sem visto e a entrega como ponta "não seguida", declara cada corte, e entrega o pacote no formato do contrato v0. O envelope e o inventário passam a ler as mesmas ligações.

## RD que cumpre

RD-2 (corte declarado, com o ponto de onde continuar; o teto do pedido), RD-15 (o envelope, parte mecânica), RD-27 (o passo 7; nós de entrada informados à mão; entregas 1 a 3), RD-35 (a tracejada com visto é seguida, com o selo), RD-36 (a tracejada sem visto é ponta "não seguida"; o agente pede para continuar), RD-40 (um percurso só: o envelope e o inventário leem as ligações guardadas; o `used_by` antigo sai), RD-53 (o pedido de continuar e o "seguir todas"), RD-55 (a candidata descartada não é seguida, e isso é declarado), RD-58 (o contrato v0), RD-62 (a linha cheia para fora é ponta "fora do projeto"), RD-74 (o tipo de relação de cada ligação; os tipos não calculados declarados), RD-77 (o `traversal` `out_of_project`; os valores da tracejada só com a certeza `dashed`), RD-78 (o `traversal` `gap`), RD-79 (o `traversal` `cut`).

## Como é hoje (relatório 08, A e E)

- **Três respostas para "quem chama"** (RD-40): a rota segue a regra e para nas tracejadas, sem declarar onde parou (`/api/calls` não segue `homonym`, `graph/v2.rs:564-567`; `/api/used-by` só segue `linked`, `graph/uses.rs:337-349`); o envelope liga só pelo nome (`Graph::used_by`, `v2.rs:186-261`, com o filtro `candidates == 1`, `envelope.rs:283-284`) e perde toda chamada com homônimo (MAP-O110); o inventário segue todo alvo `Linked`, inclusive os de vários alvos (`inventory.rs:502-528`; MAP-O117).
- **O corte por profundidade é silencioso** (MAP-O120): o laço `for layer in 1..=depth` só termina (`graph/v2.rs:231`, `:498-603`; `graph/uses.rs:334-366`); `truncated` liga só no `max_nodes`.
- **O limite de nós do código não é o do contrato** (MAP-O125): o percurso aceita até 300 nós (`graph/v2.rs:188`, `:452`; `graph/uses.rs:312`); o contrato v0, 120.
- **No caso real,** o caminho principal de um ping para no primeiro passo: `views.ping` → `Check.ping` (`views.py:255`) é `homonym` de 1 candidata e não é seguido (MAP-O101).

## O que muda

1. **O percurso** (E-muda 1; RD-35, RD-36, RD-53, RD-55, RD-62), sobre as ligações guardadas (passo 6), para `callees`, `callers` ou `both` (o `callers` pelo índice inverso, RD-51):
   - **linha cheia** para um nó do projeto: segue (`traversal: followed`);
   - **linha cheia para fora** (`OUT_OF_PROJECT`): não segue (não há nó); aparece como ponta "fora do projeto" (`traversal: out_of_project`, exigido pelo schema quando o alvo é `OUT_OF_PROJECT`; RD-77);
   - **tracejada com visto válido**: segue a candidata confirmada, com o selo `REVIEWED_BY_PERSON` (`followed`);
   - **tracejada sem visto** (ou com visto `to_review`): para; a ligação vai com as candidatas e o motivo (`not_followed`, que é só deste caso, RD-77) e um aviso `DASHED_NOT_FOLLOWED`;
   - **pedido de continuar** (`continue_from`: pares ligação, candidata): segue só a partir dali, com o selo `VIA_DASHED_AGENT_CHOICE` (`followed_by_agent_choice`); um pedido conta como uma das 3 tentativas do ciclo da lacuna, mesmo com várias escolhas (RD-53);
   - **`follow_all_dashed`** (padrão falso): segue todas as candidatas de todas as tracejadas, com o selo `VIA_DASHED_FOLLOW_ALL` em cada nó alcançado assim (`followed_all_dashed`); nunca a candidata descartada por pessoa (`not_followed_discarded`, declarado; RD-55);
   - **lacuna**: vai com o motivo e com `traversal: gap`, exigido pelo schema na lacuna e só nela; o ciclo da lacuna vale aqui (RD-78);
   - **ligação em que o percurso parou por limite** (`DEPTH_LIMIT` ou `NODE_LIMIT`), seja linha cheia para um nó do projeto, seja tracejada que seria seguida: entra na entrega com `traversal: cut`; o aviso do corte a aponta pelo `at_link`, e o nó de destino está no `continue_from` do aviso (RD-79). O `not_followed` não cobre esse caso.
2. **Os cortes** (RD-2; E-muda 1): `DEPTH_LIMIT` (novo; MAP-O120) e `NODE_LIMIT`, sempre declarados, com o ponto de onde continuar (`continue_from` do aviso); cada ligação em que o percurso parou entra na entrega com `traversal: cut` e é apontada pelo `at_link` de um aviso de corte (RD-79). O limite do pedido é o do contrato: profundidade 1 a 6, até 120 nós; o código passa a recusar acima disso (MAP-O125; nota em `decisoes.md`).
3. **A entrega por contrato** (RD-58): uma rota nova recebe o `Request` do v0 e devolve a entrega, validada contra `docs/plano/contrato/delivery-v0.schema.json`:
   - os nós de entrada por identidade, informados à mão (o caminho `manual`; a busca fica congelada, RD-27);
   - as três entregas: `cards_without_facts`, `cards_with_person_facts` (só fatos com `reviewer.type: person`; os 26 de laboratório não entram, RD-24), `whole_path`; o recorte por relevância é depois do passo 8;
   - os nós (identidade, prova, trecho, marca de teste com o critério, fatos quando pedidos, com o estado `current` ou `stale`, selos);
   - o arquivo pedido que o perfil não extrai (templates, `.js`, `.css`, outras extensões; relatório 06, MAP-O59) vira `FILE_TYPE_NOT_EXTRACTED`, com o caminho nos detalhes; o aviso nasce com o pedido da entrega, porque até aqui nenhuma rota recebe um arquivo (passo 5b, D4; RD-165);
   - as ligações (identidade, tipo de relação, prova, veredito com o `call_kind`, visto, `traversal`, selos; RD-74);
   - os avisos (`gap` e `cut`, RD-60), os selos da entrega, o estado do ciclo, a referência ao `answer_schema` (passo 5); em toda entrega, um `RELATION_KIND_NOT_COMPUTED` por tipo de relação não calculado (hoje `field_read`, `field_write`, `control_dependence`; RD-74): é `cut`, mas não é corte do percurso (não tem `continue_from`) e não entra no ciclo da lacuna; os avisos que `/api/calls` e `/api/used-by` já dão desde o passo 5b (a lista `notices` no topo, com os ids do grafo nos detalhes) ganham aqui o `at_link`, o `at_node` e o `continue_from` do contrato (passo 5b, D1; RD-162);
   - o pedido volta inteiro, com o `request_sha256` (registro imutável da pergunta, RD-20).
4. **O envelope e o inventário** (RD-40; E-muda 2 e 3): o "quem chama" do envelope (`envelope.rs:283-284`) e o "o que é chamado" (`envelope.rs:225-226`, pelo `SETTLED`) passam a ler as ligações guardadas, com as mesmas paradas do percurso; o inventário deixa de seguir todo `Linked` (`inventory.rs:502-528`) e segue o mesmo percurso. A parte do envelope que dependia da medição já saiu no passo 1. Ao ler as ligações guardadas, o envelope passa a levar também o que as rotas declaram desde o passo 5b: o `MACRO_NOT_EXPANDED`, o `DYNAMIC_ACCESS` e os selos de nó e de ligação. O formato da sugestão gravada muda aqui, uma vez (passo 5b, D5; RD-40, RD-166).
5. **O `Graph::used_by` antigo** (`graph/v2.rs:186-261`; ES1) sai quando ninguém mais o usar (o Medir tudo saiu no passo 1; o envelope deixa de usar aqui).
6. **O fim da exceção da RD-129:** desde o passo 4, o percurso de hoje segue a tracejada pelo nome (`SINGLE_SAME_NAME_CANDIDATE`), e o envelope, o dono, o inventário e o `used_by` também; a exceção acaba neste passo, quando a ponta "não seguida" existir. A `TEST_ONLY_CANDIDATE` já não é seguida desde o passo 4.
7. **As rotas de hoje** `/api/calls` e `/api/used-by` (`main.rs:130-146`) passam a responder pelo mesmo percurso (as baterias e a página dependem delas até o passo 8).

## O que não muda

- **As ligações guardadas e os vistos** (passo 6): o percurso só lê.
- **A regra**: nenhum veredito muda.
- **O teto** (6 e 120): tirar é depois do passo 8 (RD-2).
- **A busca e o léxico** (congelados): a entrega parte de nós informados.

## Paradas da sessão de implementação

- **Parada 1 (a previsão, só leitura):** para os caminhos conhecidos (o ping do Healthchecks a partir de `views.ping`; os workflows A a D e CR-1 e CR-2 do gabarito, `tools/precisao/gabarito/medir.js:33-51`), o que o percurso novo alcança, onde para (as pontas "não seguidas", com as candidatas) e o que corta; a diferença para o `/api/calls` de hoje; o que muda no envelope de `Check.ping` e de `views.ping` (relatório 08, E: hoje sem nenhum `caller`). Pare para o usuário validar.
- **Parada 2 (o código):** o percurso, os cortes, a rota da entrega com a validação pelo schema, o envelope e o inventário, a saída do `used_by` antigo; os testes; o portão; as baterias.

## Critério de pronto

- A partir de `views.ping`, com a carga de vistos do passo 6: o percurso segue `views.ping` → `Check.ping` (visto HC-76, selo `REVIEWED_BY_PERSON`) e para nas tracejadas sem visto (ex.: `Check.objects.get`, `views.py:207`, 7 candidatas) com `DASHED_NOT_FOLLOWED`.
- O envelope de `Check.ping` traz as 4 chamadas `check.ping` como "quem chama" (hoje nenhuma, MAP-O110).
- Todo corte aparece declarado: um pedido com profundidade 1 a partir de um nó com chamadas traz `DEPTH_LIMIT`; um pedido acima de 120 nós é recusado.
- A ligação cruzada do corte, que o schema não confere (RD-79): toda ligação com `traversal: cut` é apontada pelo `at_link` de um aviso `DEPTH_LIMIT` ou `NODE_LIMIT` da mesma entrega, e o nó de destino dela está no `continue_from` desse aviso; todo aviso desses aponta uma ligação com `cut`. Testado com um pedido de profundidade 1 e com um que bate em `max_nodes`.
- Toda entrega de teste passa na validação do schema v0 (os exemplos de `docs/plano/contrato/exemplos/` também).
- Toda ligação da entrega sai com `relation_kind: call` e o `call_kind` (no alvo do projeto e em cada candidata); toda entrega traz os três avisos dos tipos não calculados.
- Um pedido com `continue_from` e outro com `follow_all_dashed` trazem os selos e os `traversal` certos; uma candidata descartada nunca é seguida.
- O portão de precisão: APROVADO (as ligações não mudam).
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

**As ligações não mudam:** o veredito de cada chamada é o guardado no passo 6; mesmas contagens. O portão continua perguntando por chamada (profundidade 1, `tools/precisao/lib.js:109-125`): se a forma da resposta de `/api/calls` mudar, o leitor do portão muda junto, com a prova de veredito igual. **Novo, proposto:** o portão passa a medir também o percurso (a invariante "toda ligação seguida é cheia, ou tracejada com visto válido, ou escolha do agente"), sem mudar o veredito.

## Riscos

- **O que o percurso alcança cai** em relação ao `/api/calls` de hoje onde a tracejada sem visto era o único caminho (hoje ela já não é seguida, `v2.rs:567`; muda pouco) e sobe onde há visto (a carga). A Parada 1 mostra a diferença.
- **O envelope muda de saída** (ganha os "quem chama" que perdia, perde o que dependia do nome): o registro de sugestão é imutável por chamada (`store.rs:631-636`; MAP-O119); as sugestões antigas ficam como estão.
- **O schema v0 pode não bastar** para um caso real: um campo que falta pede versão nova do contrato, por spec (RD-54), não um campo solto. Desde o fim do passo 2, qualquer mudança no contrato é versão nova (RD-74).

## Conferências do usuário

- A previsão dos caminhos conhecidos (Parada 1).
- A invariante nova do portão sobre o percurso.
- Que `/api/calls` e `/api/used-by` passam a responder pelo percurso novo até o front do passo 8.
