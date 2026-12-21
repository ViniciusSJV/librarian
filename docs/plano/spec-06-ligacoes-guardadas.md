# Spec do passo 6: guardar as ligações e os vistos

**Estado:** Parada 4 da sessão de documentação, validada pelo usuário em 30/11/2026.

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md). Desenho: [desenho.md](desenho.md), seções 4, 5, 6, 9a e 9c (a fonte principal). Classificação: [classificacao.md](classificacao.md), parte A (A-muda 3, 4, 6, 8) e E (EFa1, EFa3, EFa4, EFa6). Relatórios citados: [03](../reports/mapeamento/03-ligacoes.md) seções C e D, [06](../reports/mapeamento/06-extrator.md) seção E, [08](../reports/mapeamento/08-percurso-envelope.md) seções B e C; [docs/reports/passo-00/parada-2.md](../reports/passo-00/parada-2.md), seção 1, RD-55 (os 40 pares).

## Objetivo

Calcular as decisões da regra **uma vez** e guardá-las junto da edição, uma ligação por chamada, com o veredito inteiro e imutável dentro; e guardar à parte, só de acréscimo e só de pessoa, o registro dos vistos, com a carga inicial gerada das fixtures.

## RD que cumpre

RD-9 (guardar as ligações; a validação humana ao lado, sem apagar a regra), RD-27 (o passo 6), RD-35 (o visto não promove a ligação; perde a validade quando a chamada muda), RD-50 (a prova da ocorrência; o visto cai só quando a função muda), RD-51 (uma ligação por chamada, com o veredito dentro; "quem chama" pelo índice inverso), RD-52 (o registro de vistos à parte, só de acréscimo, só de pessoa; validade calculada ao ler; desfazer é novo registro), RD-55 (a "candidata descartada" e a carga dos 36 pares), RD-57 (a carga gerada por script e validada antes de gravar), RD-69 (os 40 pares são identificáveis), RD-74 (o tipo de relação no veredito guardado).

## Como é hoje

- **As ligações não são guardadas:** a regra é recalculada a cada pedido (MAP-O16), e a extração inteira é refeita a cada `/api/calls` e `prepare` (`Catalog::load`; MAP-O58). O `graph-v2.json` do run é sobrescrevível (`fs::write`, `store.rs:351`) e conferido só na geração (`:352`); depois, só lido (`store.rs:371-373`, `main.rs:283-294`; MAP-O70).
- **Origem e certeza misturadas** no mesmo campo `resolution`, sem campo de certeza (relatório 03, D; MAP-O19). A `evidence` é só o lugar da chamada, nunca o que sustenta a decisão (A-muda 6).
- **A escolha da pessoa apaga a regra:** o `chosen` de `/api/calls` (um mapa por id de ocorrência, `main.rs:142`) entra antes de tudo na regra (`resolve.rs:2044-2046`, `:2053-2055`) e não vale no run seguinte se o arquivo mudou (MAP-O103). Não há rota para gravar a validação de uma ligação: `/api/review` grava a de uma claim (`main.rs:201-211`; EFa4).
- **Uma ligação não tem id** (MAP-O109): só (`occurrence`, `to`), que mudam com os bytes. O id de identidade da ocorrência nasce no passo 3.

## O que muda

1. **As ligações guardadas** (RD-9, RD-51, RD-52): calculadas na geração do run, uma vez, e gravadas como registro imutável da edição (escrita com `create_new`, como a edition, `lib.rs:295-303`; conferida ao ler, como a edition é, `lib.rs:431-502`). Cada ligação:
   - **identidade** = a identidade da ocorrência (passo 3); o `candidate_edge` não é herdado;
   - **prova** = faixa de bytes + hash do trecho (RD-50);
   - **veredito da regra**, imutável: certeza (`full`, `dashed`, `gap`), `basis` (a origem: `type`, `import`, `scope`, `receiver`, pelo nome…), alvo (ou `OUT_OF_PROJECT`, RD-62) ou candidatas (com `out_of_project_possible`), motivo com identificador do catálogo (obrigatório na tracejada e na lacuna, RD-58), o tipo de relação (`relation_kind`) e, na chamada, o `call_kind` por alvo e por candidata (RD-74), e a **evidência que a regra leu** (ex.: a anotação de `views.py:201` no HC-76; A-muda 6).
   - A forma é a do `Link.verdict` do contrato v0 (`docs/plano/contrato/delivery-v0.schema.json`).
2. **O índice "quem chama X"** (RD-51): montado das ligações guardadas, lido ao contrário (cada alvo e cada candidata aponta para a chamada). Não é um segundo registro.
3. **O registro de vistos** (RD-52), à parte, só de acréscimo (como o `facts.jsonl`, `facts.rs:296-301`):
   - **visto:** a identidade da ligação, **sem a chave do projeto** (a linguagem, os descritores do dono e a ocorrência relativa a ele: `callee_text` e `order`), para a troca de nome do projeto não invalidar vistos (RD-111); quem, quando, o commit do projeto analisado, de onde veio (ex.: `HC-76`, `UB-8`), a candidata confirmada (ou `OUT_OF_PROJECT`) e a prova do momento (hash do trecho do dono e lista de candidatas);
   - **candidata descartada** (RD-55): o mesmo registro, para uma candidata que a pessoa diz que não pode rodar;
   - **visto retirado:** novo registro, com quem e por quê. Nada é apagado.
   - **Só de pessoa:** o portão de claims recusa visto vindo de agente (`REVIEW_BY_AGENT`; DEC-22). A observação em execução é origem "observada", nunca visto (RD-19, RD-41).
   - **Para a revisão desta spec (RD-225):** conferir que a prova do momento do visto (o id de identidade e o hash do trecho, `excerpt_sha256`) fica gravada numa forma que o acervo possa reusar na RD-145 (o fato vence quando muda algo de que ele depende): o mesmo carimbo, não um segundo formato inventado depois. Só papel; não muda o escopo do 6 nem descongela o acervo (RD-27).
4. **A validade calculada ao ler** (RD-35, RD-50, RD-52): o Librarian junta o veredito da edição atual com os vistos. Prova e candidatas iguais → `valid`; diferentes → `to_review`. O visto cai só quando a própria função muda (outro candidato, ou o trecho do dono com outro hash), não por edição em outro lugar do arquivo; uma chamada igual nova acima, na mesma função, muda a ordem e deixa o visto `to_review` (marca da RD-49).
5. **A rota para gravar o visto** (EFa4): nova, separada de `/api/review`. Recebe a identidade da ligação, a candidata e quem; recusa o que não é de pessoa.
6. **A carga inicial** (RD-35, RD-55, RD-57), gerada por script, **validada pelo usuário antes de gravar**:
   - as verdades das fixtures de `tools/precisao/fixtures/` viram vistos, com a origem (`HC-76`…) e o `verdade_validada_por` que já trazem. As fixtures casam pela `occKey` (caminho + bytes, `tools/precisao/lib.js:92`) direto no commit congelado (Healthchecks `6c05a7a`); a conferência das colisões é do passo 3;
   - os 36 `pares` "não pode rodar" de `amostra-usos.json` entram como "candidata descartada", identificáveis, como o passo 0 conferiu (RD-69; `docs/reports/passo-00/dados/pares.json`): PH-28 e PH-33 (`src/patterns.rs:230`, `:256`) pelo começo do texto, porque a fixture o guarda cortado em 70 caracteres; os 4 "pode rodar" ficam só na régua;
   - a saída do script mostra o que entra e o que não casou, entrada por entrada.
7. **O `chosen`** de `/api/calls` (a escolha que apaga a regra): sai; o visto o substitui sem apagar o veredito (A-muda 4). As páginas e baterias que o usam mudam junto (`index.html:7590`, `:7604`; relatório 03, C).

## O que não muda

- **A regra** (`resolve.rs`): o que ela decide é o que se guarda. O passo não muda nenhum veredito.
- **O percurso** (`calls_from`, `UseIndex`): continua como está até o passo 7, que passa a ler as ligações guardadas. Aqui as ligações guardadas já servem às rotas que só leem uma chamada.
- **As fixtures** (RD-57): a carga lê delas; nada é escrito nelas.
- **O acervo** (`facts.jsonl`): o registro de vistos é outro.

## Paradas da sessão de implementação

- **Parada 1 (só leitura e documento):** o formato do registro das ligações e do de vistos (com exemplos reais: HC-76 tracejada com visto; um `type` cheio; uma lacuna; uma linha cheia para fora); onde ficam no disco; a rota do visto; a previsão do volume (ligações por projeto; o `graph-v2.json` do Healthchecks tem 153 MB, MAP-O107). Pare para o usuário validar.
  - **Nota da RD-251 (19/12/2026):** a previsão do volume mede também o Polar inteiro, e não só o Healthchecks (hoje, um `graph-v2.json` de cerca de 2 GB e 743 mil nós, gerado em 520 s; o portão não lê acima de cerca de 512 MB, `tools/precisao/lib.js:80-81`, RD-230). Com esses números, a Parada 1 escolhe o armazenamento das ligações guardadas e dos vistos, comparando as melhores opções do mercado no momento (bancos embutidos relacionais, como o SQLite; chave-valor embutidos, como redb, LMDB e RocksDB; bancos com servidor, NoSQL ou de grafo). A escolha tem de rodar local e no CI (Ubuntu e Windows), com o núcleo em Rust; guardar as ligações imutáveis e conferidas ao ler, e os vistos só de acréscimo; responder a "o que X chama" e "quem chama X"; ser lida pelo portão (Node); e servir pedaços ao front do passo 8. Nada decidido antes dessa medição.
- **Parada 2 (o código):** o cálculo e a gravação na geração; a conferência ao ler; o índice inverso; o registro de vistos e a rota; o `chosen` fora; os testes; o portão; as baterias.
- **Parada 3 (a carga inicial):** o script roda numa cópia; a saída (o que entra, o que não casou) vai ao usuário; **só depois de validada**, a carga é gravada (RD-57).

## Critério de pronto

- Um run novo grava as ligações uma vez; um `/api/calls` não refaz a extração nem a regra.
- Mudar um byte de uma ligação guardada (numa cópia) é recusado ao ler.
- O veredito guardado de cada chamada da amostra é igual ao que o `/api/calls` dava antes do passo (mesmas fontes de regra).
- O HC-76 (`views.py:255` → `Check.ping`) aparece como tracejada, com o visto `valid` ao lado, vindo da carga, sem virar linha cheia (RD-35).
- Uma edição no corpo de `views.ping` (numa cópia) deixa o visto do HC-76 `to_review`; uma linha acrescentada fora da função, não.
- A carga inicial validada pelo usuário; o que não casou listado.
- O portão de precisão: APROVADO, com as mesmas contagens.
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

**As ligações não mudam:** o portão lê as mesmas respostas, agora vindas das ligações guardadas; mesmas contagens. O visto **não** entra na classificação do portão: a régua compara o veredito da regra com a verdade (o visto é a mesma verdade, vista de outro lado). A conferência das colisões de `occKey` (passo 3) continua; a carga dos vistos usa a mesma chave, que não muda (RD-57).

## Riscos

- **O tamanho:** guardar todas as ligações do Healthchecks junto da edição (61.506 nós e 116.928 arestas no grafo de hoje, MAP-O107). A Parada 1 mede antes. **Pela RD-251, mede também o Polar inteiro** (cerca de 2 GB e 743 mil nós num `graph-v2.json` só, que o portão não lê), e escolhe ali o armazenamento.
- **A marca de ordem** (RD-49, RD-114) cobre hoje 41,5 % das chamadas do ray tracer e 23,8 % das do Healthchecks (`docs/reports/passo-03/parada-1.md`, seção 3.1). A Parada 1 mede quantos vistos cairiam em `to_review` com uma edição típica.
- **A validade calculada ao ler** depende do hash do trecho do dono: uma mudança de formatação na função derruba o visto (é o esperado pela RD-50, e deve ficar claro para o usuário).
- **O `chosen` sai:** as baterias que escolhem homônimos na página quebram; a mudança delas é explicada no relatório.
- **A carga com casamento ambíguo:** uma `occKey` que não acha a chamada ou acha mais de uma não entra; fica listada para o usuário (RD-57).

## Conferências do usuário

- O formato da ligação guardada e do visto, com os exemplos (Parada 1).
- A saída da carga inicial, antes de gravar (Parada 3).
- O que fazer com as baterias que usam o `chosen`.
