# Estado em uma página

**Atualizado em:** 09/12/2026 (documentação 5d: a spec do passo 5d e o passo 5e no PLANO; o passo 5c fechado com o CI verde).

## Onde estamos

- **Mapeamento do repositório: fechado.** Relatórios 01 a 09 em [docs/reports/mapeamento/](../reports/mapeamento/), todos validados pelo usuário; o 09 é o inventário das mensagens (`75952f8`).
- **Decisões: 193**, em [decisoes.md](decisoes.md) (RD-1 a RD-193; validadas). Classificação, visão e desenho copiados para esta pasta (RD-59).
- **Sessão de documentação: fechada em 30/11/2026.** Plano, decisões, specs dos passos 0 a 8 e o contrato v0 nesta pasta.
- **Passo 0, preparação: fechado em 30/11/2026** ([spec-00-preparacao.md](spec-00-preparacao.md)). Relatórios [parada-1.md](../reports/passo-00/parada-1.md) e [parada-2.md](../reports/passo-00/parada-2.md), validados; decisões RD-66 a RD-72. `crates/` não mudou (fontes `3aeb2fa7…`).

| Parada do passo 0 | O quê | Estado |
|---|---|---|
| 1 | Backup da `.studio` e do gabarito; o gabarito com um comando (`tools/precisao/gabarito/gabarito.js`); a régua do Rust pelo índice SCIP (RD-67); o Python na reserva (RD-66); a suíte do Healthchecks com o conjunto exato de falhas (RD-68) | feita (`a782e06`) |
| 2 | Conferências do desenho (RD-69); a linha de base do portão, não regravada (RD-70); a contagem por pares distintos à parte (RD-70); as baterias isoladas, três rodadas, espera de 180 s (RD-71); as tracejadas por causa (RD-72) | feita (`19d84b5`) |

- **Passo pequeno das baterias: fechado em 01/12/2026** (RD-71, RD-73). Relatórios [parada-1.md](../reports/baterias/parada-1.md) (o diagnóstico) e [parada-2.md](../reports/baterias/parada-2.md) (a correção). `crates/` não mudou (fontes `3aeb2fa7…`).
  - **A abertura da página** travava quando o DNS de `cdn.jsdelivr.net` falha: a página importa o three.js de lá, e sem ele o script não roda. As 9 baterias de `docs/reports/` agora abrem de novo, até 3 vezes, **só quando todas as falhas daquela abertura são do CDN**, e escrevem `NOVA TENTATIVA` na saída, com as falhas; o `telas.js` conta essas linhas no resumo. Se houver qualquer outra falha na abertura, a bateria para na hora.
  - **"Limpar as escolhas volta à caixa"** (2.4c e 2.4d-0) usava uma espera fixa de 900 ms, e o `edge()` aceitava qualquer resposta de `/api/calls`. Agora a bateria espera a resposta do "limpar" e a caixa voltar, e o `edge()` só aceita a resposta da sua semente. O número de verificações não mudou.
  - **Rodadas:** a 2.4c e a 2.4d-0 com 10 rodadas isoladas seguidas sem falha cada; as outras 7 de `docs/reports/`, uma cada, inteiras. Houve 7 novas tentativas por CDN em 27 rodadas, todas resolvidas na segunda abertura.

- **Documentação 2: fechada em 01/12/2026.** Relatórios [parada-1.md](../reports/documentacao-2/parada-1.md) e [parada-2.md](../reports/documentacao-2/parada-2.md). Nada de código, fixtures, `crates/` ou originais mudou.
  - **As RD-66 a RD-73 nas specs e no PLANO:** spec-01 (a `tela-estado` ganha no passo 1 a nova tentativa por CDN; até lá, as 3 baterias de `crates/` ficam com "roda de novo, isolada"), spec-03 (os descritores: Rust pelo índice SCIP, Python sem índice), spec-04 (as 26 (a) vão para o 4b), spec-06 (os 40 pares), spec-08 (terceiros sem CDN).
  - **RD-74, o tipo de relação no contrato:** `relation_kind` (`call`, `field_read`, `field_write`, `control_dependence`) e `call_kind`, por emenda ao v0 ([contrato](contrato/delivery-v0.schema.json) e a cópia no desenho, seção 10); os tipos não calculados declarados pelo aviso `RELATION_KIND_NOT_COMPUTED` (`cut`); exemplos refeitos em [contrato/exemplos/](contrato/exemplos/LEIAME.md). O v0 aceita correções até o fim do passo 2, e no passo 2 só as duas listas fechadas que a RD-58 deixou abertas; depois, qualquer mudança é versão nova.
  - **RD-75:** ideia sem data no PLANO ("Depois do passo 8").
  - **RD-77:** o `traversal` ganha `out_of_project` (a linha cheia para fora), por emenda ao v0; os valores da tracejada (`not_followed` e os outros três) só com a certeza `dashed`.
  - **RD-78:** o `traversal` ganha `gap` (a lacuna), exigido na lacuna e só nela; emenda ao v0.
  - **RD-79:** o `traversal` ganha `cut` (a ligação em que o percurso parou por limite entra na entrega, apontada pelo `at_link` do aviso); emenda ao v0.
  - **RD-76, o passo 4b** ([spec-04b](spec-04b-tipo-escrito.md)): o tipo escrito nas 26 tracejadas (a), entre o passo 4 e o 5; o passo 6 depende dele.

- **Passo 1, remoção: fechado em 01/12/2026** ([spec-01](spec-01-remocao.md), com a seção "Fechamento"). Relatórios [parada-1.md](../reports/passo-01/parada-1.md) (o mapa e as decisões 1 a 9) e [parada-2.md](../reports/passo-01/parada-2.md) (a remoção); decisões RD-80 a RD-91. Fontes do portão `1d715027…` (239 arquivos).
  - **Saiu da superfície:** o envio a um modelo (o transporte, o Ollama, a biblioteca de modelos, o SYSTEM, as skills, `modelfiles/` e `skills/`), a prosa, a Escada, a Régua, o Medir tudo, a pergunta de desempenho, o Portão 3 (o fato de mudança é recusado até o passo 8), 12 rotas, a cidade 3D e o three.js (RD-80, RD-86). A página não pede nada ao CDN na abertura (RD-87); o ELK ainda vem de lá na vista Caminho.
  - **Ficou compilado e sem rota** o que vai para um agente (RD-81; a lista em `parada-2.md`, seção 1.5). **Ficam até o passo 5** as instruções ao modelo, o `language` (RD-82) e o campo da medição no formato do pacote (RD-88: perguntas novas gravam "sem medida").
  - **O ciclo da lacuna** saiu do `ladder` para `crates/librarian-studio/src/lacuna.rs` (RD-42).
  - **Conferido:** `cargo test --workspace --locked` saída 0 (524 passam, 1 ignorado); as 10 baterias com uma rodada isolada sem falha; o portão **APROVADO**, igual à linha de base; a `.studio` original inalterada.
  - **READMEs novos** (pt-BR e inglês) e a capa ajustada (RD-90). A limpeza dos `.md` antigos e a documentação nova ficam para depois do passo 8 (RD-91).

- **Passo 2, inglês e catálogo: fechado em 01/12/2026** ([spec-02](spec-02-ingles-e-catalogo.md), com a seção "Fechamento"). Relatórios [parada-1.md](../reports/passo-02/parada-1.md) (o catálogo proposto e as decisões 1 a 13) e [parada-2.md](../reports/passo-02/parada-2.md) (o código); decisões RD-92 a RD-105. Fontes do portão `5ac2085f…` (241 arquivos).
  - **O catálogo** mora em `crates/librarian-core/src/catalog.rs`: 135 identificadores (22 `gap`, 8 `cut`, 66 `refusal`, 4 `adjustment`, 35 `error`), cada um com tipo e frase fixa em inglês; os 13 selos, o `basis`, o `call_kind` e o `relation_kind` também. Um teste confere que ele é o do schema.
  - **O contrato v0 está fechado:** o `CatalogId` (30 `gap` e `cut`) e o `basis` (`name`, `receiver`, `type`, `import`, `scope`) viraram listas fechadas (RD-95, RD-97). Daqui em diante, mudança no contrato é versão nova (RD-74).
  - **Toda rota que falha** devolve `{"error": {id, kind, message, details}}` (RD-93, RD-94); a página traduz pelo identificador, de um lugar só.
  - **O que está gravado ficou como estava** (RD-92): os textos e códigos do query, do bundle, do pacote, da sugestão e do `facts.jsonl` passam ao catálogo no passo 5 (spec-05, item 10). Os scripts do `grep` de português estão em `docs/reports/passo-02/dados/`.
  - **Conferido:** `cargo test --workspace --locked` saída 0 (530 passam, 1 ignorado); as 10 baterias com uma rodada isolada sem falha (945 verificações); o portão **APROVADO**, igual à linha de base, também com o leitor novo sobre o binário do passo 1; a `.studio` original inalterada.

- **Passo 3, ids: fechado em 02/12/2026** ([spec-03](spec-03-ids.md)). Relatórios [parada-1.md](../reports/passo-03/parada-1.md) (a regra e as decisões D1 a D14), [parada-2.md](../reports/passo-03/parada-2.md) (o código) e [parada-3.md](../reports/passo-03/parada-3.md) (a migração e o fechamento); decisões RD-106 a RD-119. Fontes do portão `cd9908f0…` (243 arquivos).
  - **Identidade de cada símbolo**, na gramática do SCIP: `librarian <linguagem> <projeto> . <descritores>`. A edition e o grafo guardam só os descritores; o id inteiro é montado com a chave do projeto (RD-111). O id de hoje continua como **id de prova**.
    - Rust: o caminho de módulo, como o rust-analyzer; o caminho do arquivo nos binários e nos testes de integração (RD-106); o trait do `impl` como o índice escreve (RD-107). Casa com o índice SCIP em 692 de 692.
    - Python: o módulo entre crases (`` `hc.api.models`/Check#ping(). ``, RD-109).
    - Repetidos: pelo papel (o setter da property) e, sem papel, pela ordem, com a marca `ORDER_DEPENDENT_IDENTITY` (RD-110).
  - **Identidade de cada ocorrência**, relativa ao dono: `owner`, `callee_text` (sem espaços fora de strings e comentários) e `order` (RD-114). Marcas de ordem (41,5 % das chamadas do ray tracer, 23,7 % das do Healthchecks) e de lambda ou closure.
  - **Perfil v10** e formato 2 da edition, só para ele; os perfis antigos geram os mesmos bytes (RD-112). Uma linha no topo do arquivo muda a prova e não a identidade.
  - **A chamada no nível do módulo** sem declaração em volta ainda não entra no grafo: a regra está escrita e testada, e a entrada é do passo 4 (RD-113; spec-04, item 8).
  - **A chave do projeto** é escolhida ao abrir uma pasta nova; `PROJECT_KEY_TAKEN` no catálogo (136 entradas); a origem num `origin.json` (RD-116).
  - **A `.studio` migrada:** `healthchecks` e `raytracer` (eram `healthchecks-25597e41` e `renderer-9b78f3a9`), com o registro em `.studio/migracoes/`. As pastas antigas foram movidas para fora da `.studio` (ver "Dados fora do Git").
  - **No portão:** a conferência das `occKey` das fixtures (0 colisões; RD-115); o `amostra.js` sorteia por semente e `occKey` (RD-119).
  - **Conferido:** `cargo test --workspace --locked` saída 0 (540 passam, 1 ignorado); o portão **APROVADO**, igual à linha de base, sobre a `.studio` original e sobre a migrada; as 10 baterias com uma rodada isolada sem falha (945 verificações), depois de as pastas antigas saírem da `.studio`.
  - **Achado para depois do passo 8:** a cópia de trabalho do Medir fica fora da `.studio`, pela chave do projeto (`execution.rs:444`; PLANO, "Depois do passo 8").

- **Correção do CI do passo 3: 02/12/2026** (`483ac42`, `83c9bc8`). O CI do passo 3 tinha falhado no Ubuntu (o teste da chave do projeto) e o Windows tinha sido cancelado. Corrigidos o teste, a comparação de caminhos sem caixa só no Windows (`store.rs`, `project_of`) e o caminho curto do runner do Windows; os dois jobs verdes no run `46805782299`. Daí a **RD-120**: o passo só fecha com o CI verde em Ubuntu e Windows, conferido pela API pública do GitHub (sem o `gh` nesta máquina).

- **Passo 4, marca de teste e `unique` tracejada: fechado em 02/12/2026**, com o CI verde em Ubuntu e Windows (`904ce90`, run `46896473206`: os jobs `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`; RD-120) ([spec-04](spec-04-marca-de-teste-e-unique.md)). Relatórios [parada-1.md](../reports/passo-04/parada-1.md) (a previsão e as decisões D1 a D11) e [parada-2.md](../reports/passo-04/parada-2.md) (o código e o fechamento); decisões RD-121 a RD-131. Fontes do portão `ca8cf3dc…` (244 arquivos).
  - **Só o `unique` pelo nome vira tracejada** (RD-121): o que o import, o escopo, o módulo ou o tipo do receptor confirmam sai com o rótulo de quem confirmou. Os falsos estavam todos no "só pelo nome" (4 de 4, 18 de 18, 42 de 42). Pelo nome: 213 chamadas no Healthchecks e 96 no ray tracer.
  - **Produção ligada a teste** é tracejada, `TEST_ONLY_CANDIDATE` (RD-122): as 17 do `FakeCurl`. **Os descartes por regra** viram linha cheia para fora, com o `basis` (RD-123): 199 no Healthchecks, 9 no ray tracer; a variável local fica lacuna. A opção C (o "nenhum nome igual" que a regra sabe ser de fora) e o limite do primeiro nome do receptor ficam no PLANO, a decidir antes do passo 7.
  - **O `/api/calls`** dá a certeza, o motivo e `out_of_project_possible`, e a lista `out_of_project` (RD-125). **O percurso** segue a tracejada pelo nome até o passo 7 e nunca a `TEST_ONLY_CANDIDATE` (RD-129).
  - **A marca de teste** pelo lugar, com o critério, no **perfil v11** (formato 3 da edition; RD-131): 469 símbolos novos no Healthchecks, 29 no ray tracer (23 módulos `#[cfg(test)]`). **O símbolo de módulo** do Python, dono das 99 ocorrências sem declaração em volta (14 arquivos do Healthchecks), fora dos `contains` (RD-126).
  - **No portão:** a régua da RD-130 (a categoria `fora_certa`; as cheias certas não caem; `--previsao` como a exceção do passo). As 24 mudanças da amostra foram as previstas; **`link_falso` de linha cheia 0 nos dois projetos**; os 18 usos ligados falsos viraram possíveis. A linha de base foi regravada (aprovada pelo usuário).
  - **Conferido:** `cargo test --workspace --locked` saída 0 (547 passam, 1 ignorado); o portão **APROVADO** contra a linha de base nova, sem nenhuma mudança de categoria; as 10 baterias com uma rodada isolada sem falha (945 verificações; seis com as expectativas ajustadas pela RD-121, e um defeito da página corrigido); a `.studio` original inalterada.
  - **Os 3 testes da A-muda 9** (RD-127): só o de `retorno_2_3c.rs` é corrigido; os outros dois ficam, com o limite escrito.

- **Passo 4b, o tipo escrito nas tracejadas (a): fechado em 02/12/2026**, com o CI verde em Ubuntu e Windows (`a12525f`, run `46995866176`: os jobs `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`, conferidos em 03/12/2026; RD-120) ([spec-04b](spec-04b-tipo-escrito.md)). Relatórios [parada-1.md](../reports/passo-04b/parada-1.md) (a separação, a previsão e as decisões D1 a D7) e [parada-2.md](../reports/passo-04b/parada-2.md) (o código, D8 a D11, e a medição); decisões RD-132 a RD-144. Fontes do portão `6b761a46…` (245 arquivos).
  - **A separação das 26 (a)** (RD-134): 18 com o tipo escrito, todas do ray tracer, e 8 só inferidas (as 4 do Healthchecks, pelo ORM do Django; 4 do ray tracer, por operador ou pela `std`).
  - **Seis padrões de leitura, só no Rust** (RD-135 a RD-137): P1 tipo de fora com trait do projeto (`f64`), P2 campo de struct de outro arquivo, P3 elemento de array, P4 argumento genérico literal (`Matrix<4>`), P5 `let x = r.m(..)` só por uma ligação de linha cheia, P6 retorno de método no caminho. **Cada nome de tipo pelo escopo do arquivo onde está escrito** (RD-141). Só os fatos lidos na carga mudam: o grafo e a edition saem idênticos, sem perfil novo.
  - **Medido:** Healthchecks, 0 mudanças; ray tracer, **73 tracejadas viram linha cheia**, todas conferidas contra o índice SCIP do gabarito. As 18 escritas saem `type`, linha cheia, com o alvo certo; as 8 inferidas ficam tracejadas.
  - **O motivo `RECEIVER_TYPE_NOT_WRITTEN`** só onde o código mostra que o tipo vem de fora (RD-138, RD-143): 34 no Healthchecks e 5 no ray tracer; das 8 inferidas, PH-2, PH-28, PH-33 e PH-40. A spec-04b, item 3, foi corrigida.
  - **No portão:** com `--previsao tools/precisao/previsao-passo-04b.json` (RD-140), as 8 mudanças previstas (de `ambigua` a `correta`, todas do ray tracer), 0 `link_falso`; a linha de base foi regravada (aprovada pelo usuário).
  - **Conferido:** `cargo test --workspace --locked` saída 0 (557 passam, 1 ignorado); o portão **APROVADO** contra a linha de base nova, sem nenhuma mudança de categoria; as 10 baterias com uma rodada isolada sem falha (945 verificações, sem ajuste); a `.studio` original inalterada.
  - **Dois testes mudaram de resposta, aceitos** (RD-136): o da A-muda 9 em `tests/resolve.rs` (o P4 corrige o limite; a RD-127 não muda) e `tests/resolve_forma.rs` (`x.len()` com `x: f64` sai para fora pelo tipo, RD-123).
  - **No PLANO, para decidir antes do passo 7** (desde o 5a, no passo 5d, RD-156): a linha cheia apoiada numa tracejada (RD-139; Healthchecks 5 de 16, ray tracer 0 de 201), o `receiver_types` de hoje por nome (RD-142) e o limite do P1 (RD-144), junto da opção C e do limite do receptor. **Depois do passo 8:** os modelos do CodeQL como referência para os perfis (RD-132) e a conferência de entrada num projeto novo (RD-133).

- **A divisão do passo 5** (RD-147): três passos, **5a** (os formatos gravados), **5b** (as declarações nas rotas, sem mudar formato gravado) e **5c** (o lado da resposta), cada um com sessão, commit, push e CI próprios; a seção "Divisão" da [spec-05](spec-05-lacunas-e-selos.md). **O passo 5d, "endurecer a certeza"** (RD-156), entre o 5c e o 6: as cinco perguntas que eram "decidir antes do passo 7" (a opção C, o limite do receptor, a RD-139, a RD-142 e a RD-144); o 6 passa a depender dele; spec a escrever. Duas ideias para depois do passo 8, na fase do acervo (RD-145, RD-146).

- **Passo 5a, os formatos gravados: fechado em 03/12/2026**, com o CI verde em Ubuntu e Windows (`aea77e7`, run `47092083907`: os jobs `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`; RD-120) ([spec-05](spec-05-lacunas-e-selos.md), seção "Divisão"). Relatórios [parada-1.md](../reports/passo-05a/parada-1.md) (o mapa dos formatos e as decisões D1 a D8) e [parada-2.md](../reports/passo-05a/parada-2.md) (o código, o adendo da seção 11 com D9 a D12, e o fechamento na seção 12); decisões RD-147 a RD-161. Fontes do portão `17592156…` (240 arquivos).
  - **Os formatos:** pacote 3 (só o `V3`; os formatos 1 e 2 são recusados com `PACKAGE_CHECK_FAILED`, `mark_format_unknown` ou `package_unreadable`), seleção 3, registro da sugestão 2, regras do envelope `envelope-2`, inventário `operation-inventory-v2` (RD-159).
  - **Saíram dos formatos gravados:** as instruções ao modelo e as do projeto (RD-150), o `response_schema` (a consulta cita `answer_schema` `librarian/answer/v0` e leva `answer_permissions`, RD-149), o `language` (fica só para o pedido do léxico, RD-151), a medição e a prosa. Os textos gravados viraram entradas do catálogo, selos e `search_limits` (RD-153); o arquivo não lido vira `FILE_NOT_READ` e a pergunta segue (RD-148); o `ITEM_LIMIT` leva `details.limit`.
  - **Os 26 fatos** ganharam a marca `approved_by_agent` no `facts.jsonl` (migração com carimbo `2026-12-03T12:00:00Z`, RD-154) e saem com `FACTS_APPROVED_BY_AGENT`; os outros fatos saem sem selo de revisão (RD-155).
  - **O `evidence-v1`** foi refeito com o código do 5a (RD-152, RD-159); o antigo está em `C:\Users\beatl\librarian-gabaritos\passo-05a\evidence-v1-antigo\`. As fixtures de bytes fixados ficam em LF pelo `.gitattributes` (RD-157).
  - **O `grep` de português:** 26 textos sobram, todos justificados (`parada-2.md`, seção 12); a exceção nova são os prefixos do cabeçalho de execução (RD-161).
  - **Conferido:** `cargo test --workspace --locked` saída 0 (532 passam, 1 ignorado; também num checkout limpo com `core.autocrlf=true`); o portão **APROVADO** sobre a `.studio` original marcada, antes e depois de regravar a linha de base (só os ids dos runs e o registro da `.studio` mudaram), sem nenhuma mudança de categoria; as 10 baterias com uma rodada isolada (945 verificações), com uma falha única na 2.4a (ver "Para acompanhar"); a `.studio` original só mudou pela migração.
  - **A nova referência da `.studio`:** Healthchecks `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` (933 arquivos; era `d9959019…`), ray tracer `44c30cc5b50d…` (igual), `projects/healthchecks/facts.jsonl` `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` (52 linhas; era `487d031a…`). O registro em `.studio/migracoes/2026-12-03T12-00-00Z-marcas.json`.
  - **Avisos do binário do studio:** 79, como no passo 4b (RD-158).

- **Passo 5b, as declarações nas rotas: fechado em 03/12/2026**, com o CI verde em Ubuntu e Windows (`0e3265e`, run `47147814917`: os jobs `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`; RD-120) ([spec-05](spec-05-lacunas-e-selos.md), seção "Divisão"). Relatórios [parada-1.md](../reports/passo-05b/parada-1.md) (o mapa e as decisões D1 a D8) e [parada-2.md](../reports/passo-05b/parada-2.md) (o código, as conferências da seção 10 e o fechamento); decisões RD-162 a RD-170. Fontes do portão `031f5d0d…` (242 arquivos). Só o `librarian-ingest` mudou.
  - **`/api/calls` e `/api/used-by`** ganham a lista `notices` no topo, com os ids do grafo nos detalhes, sem tirar nem mudar nenhum campo (RD-162), e o campo `seals` sempre presente em cada nó, ligação e entrada (RD-168).
  - **Os avisos:**
    - `MACRO_NOT_EXPANDED` nas invocações com uma chamada escrita nos tokens ou de macro do projeto; no `used_by`, as que escrevem o nome da semente, como "pode usar" (RD-163).
    - `DYNAMIC_ACCESS` no `getattr`, `setattr`, `hasattr` e `delattr` que a regra não liga; no `used_by`, só com o texto fixo igual ao nome da semente (RD-164).
    - Os motivos de "sem ligação" com a contagem e as candidatas.
    - Um `NODE_LIMIT` por ligação ou nó deixado de fora, com `continue_from`, inclusive o `__init__` de uma instanciação (RD-167).
  - **Nada gravado mudou:** o que é novo é lido na carga, das fontes preservadas. O `graph-v2.json` e a edition gerados pelos binários do 5a e do 5b saem iguais byte a byte nos dois projetos (`parada-2.md`, seção 10).
  - **Os arquivos não extraídos e o envelope** ficam para o passo 7 (RD-165, RD-166; spec-07, itens 3 e 4).
  - **Conferido:**
    - `cargo test --workspace --locked` saída 0 (541 passam, 1 ignorado; 9 novos em `tests/declaracoes_5b.rs`).
    - O portão **APROVADO**, sem nenhuma mudança de categoria e sem regravar a linha de base.
    - As 10 baterias com uma rodada isolada (945 verificações), com uma falha única na 2.4c e outra na 2.4d-0 (ver "Para acompanhar").
    - A `.studio` original inalterada (Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`).
    - 79 avisos no binário do studio.

- **Passo pequeno das baterias, a vista Caminho: fechado em 03/12/2026**, com o CI verde em Ubuntu e Windows (`15d4a4a`, run `47241391248`: os jobs `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`; RD-120) (RD-170). Relatórios [parada-1.md](../reports/baterias-2/parada-1.md) (o diagnóstico) e [parada-2.md](../reports/baterias-2/parada-2.md) (a correção); decisão RD-171. `crates/` não mudou (fontes `031f5d0d…`, 242 arquivos).
  - **A causa da "linha não desenhada":** o ELK que não chega do CDN (`net::ERR_NAME_NOT_RESOLVED`). As três capturas das falhas mostram a nota "Não foi possível carregar o ELK"; a sonda deu 6 falhas em 500 aberturas, todas assim (1,2 % por página, em grupos). A bateria conferir antes do layout e um defeito de desenho ficaram descartados nessa medição.
  - **A correção, nas 9 baterias de `docs/reports/`:** o gancho expõe o `loadElk` da página, e o `opened()` o pede logo depois que a página abre; uma falha dele segue a regra da RD-73 sem mudança. Se a nota do ELK aparecer depois, a bateria para com `PARA  o ELK não carregou: …`. O `telas.js` e a página não mudaram.
  - **Conferido:** 9 casos forçados (`docs/reports/baterias-2/dados/testa-elk.log`); 10 rodadas isoladas seguidas sem falha na 2.4a, na 2.4c e na 2.4d-0, uma nas outras 7; 945 verificações; 8 novas tentativas, todas pelo ELK, resolvidas na 2ª abertura; a `.studio` original inalterada.
  - **A correção ao adendo do 5a** (cada variante da 2.4a abre a sua própria página) fica no relatório deste passo, seção 5.

- **Passo 5c, o lado da resposta: fechado em 04/12/2026**, com o CI verde em Ubuntu e Windows (`d1f0905`, run `47257509390`: os jobs `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`, conferidos em 09/12/2026; RD-120); com ele, o passo 5 inteiro ([spec-05](spec-05-lacunas-e-selos.md), seção "Divisão"). Relatórios [parada-1.md](../reports/passo-05c/parada-1.md) (o mapa, o schema e as decisões D1 a D10) e [parada-2.md](../reports/passo-05c/parada-2.md) (o código, as conferências e o fechamento); decisões RD-172 a RD-186. Fontes do portão `3f5d1db3…` (243 arquivos; entrou o `docs/reports/passo-05c/dados/answer-world-chain.v0.json`, que um teste embute). **Com ele, o passo 5 inteiro está concluído.**
  - **A resposta `librarian/answer/v0`** ([contrato/answer-v0.schema.json](contrato/answer-v0.schema.json), conferido pelo ajv no modo estrito, RD-181): `answer_schema` no lugar de `schema_version` (RD-174), `model` e `answer_permissions` declarados (RD-175), `GAP` no lugar de `LACUNA` (RD-173), sem `patch` (RD-182). As respostas antigas são recusadas com `INVALID_RESPONSE_SCHEMA`; as reais dos testes ficam como o modelo escreveu e são convertidas em memória (RD-179).
  - **O portão de claims** dá `report.refusals` e `adjustments` como entradas do catálogo (RD-178), e grava as permissões declaradas e as usadas, sem recusar a diferença (RD-175). O CLI `claims check` roda o `resolve` como o studio (RD-184).
  - **As permissões vêm em cada pergunta** (`answer_permissions` em `/api/ask`, `/api/gathered-question` e `/api/continue`; ausente é nenhuma), e o projeto não as guarda mais (RD-176). O modo (Localizar ou Melhorar) é da página, só em memória.
  - **A query é reconferida ao mostrar e ao copiar** por `GET /api/query`; o `/api/turns` dá só `has_query` (RD-177). As perguntas antigas em prosa ficam sem mostrar a query (RD-185).
  - **Os registros da pergunta e do envio são escritos uma vez** (outros bytes com o mesmo nome dão `WRITE_CONFLICT`); apagar a pergunta inteira continua (RD-180, com nota no PLANO). O envio grava `created` e `declared_model`.
  - **Saiu do núcleo** a frase "If you need it, answer with a LACUNA." (RD-183). "LACUNA" fica só na Escada congelada até o passo 8 (RD-186).
  - **O CI** passa a usar `actions/checkout@v6` (RD-172).
  - **Conferido:** `cargo test --workspace --locked` saída 0 (552 passam, 1 ignorado); o portão **APROVADO**, sem nenhuma mudança de categoria e sem regravar a linha de base; as 10 baterias com uma rodada isolada sem falha (945 verificações); a sonda de tela das perguntas (`docs/reports/passo-05c/dados/sonda-perguntas.js`, 17 de 17); a `.studio` original inalterada (Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`); 79 avisos no binário do studio, os mesmos do HEAD.

- **Documentação 5d: 09/12/2026** (RD-156). Relatórios [parada-1.md](../reports/documentacao-5d/parada-1.md) (as cinco perguntas medidas, com um protótipo de cada opção e o portão com as escolhas ligadas: **APROVADO**, as 10 mudanças previstas no Healthchecks e nenhuma no ray tracer) e [parada-2.md](../reports/documentacao-5d/parada-2.md) (a escrita). Nada de código, fixtures, linha de base ou `.studio` original mudou (Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`).
  - **A [spec-05d](spec-05d-endurecer-a-certeza.md)** e as decisões RD-188 a RD-193: a opção C ampla (o que o escopo liga a fora vira linha cheia para fora, haja ou não nome igual no projeto, e também o receptor importado de fora; com o limite do projeto analisado em parte escrito e testado); o receptor com chamada ou índice não é decidido pelo primeiro nome; o tipo pelo retorno só de uma linha cheia, nas duas linguagens; o tipo escrito pelo escopo; o P1 fica, com o limite escrito.
  - **O passo 5e** (RD-187): o servidor do Polar como terceiro projeto de teste, entre o 5d e o 6; o 6 passa a depender dele. A spec é de outra sessão, com as condições das RD-188 a RD-190 (o recorte; o custo de alcance das chamadas encadeadas; as linhas cheias pelo retorno de uma tracejada).

## Próximo trabalho

1. **O passo 5d, "endurecer a certeza"** ([spec-05d](spec-05d-endurecer-a-certeza.md); RD-156, RD-188 a RD-193), com autorização do usuário.
2. **Uma sessão de documentação para a spec do passo 5e, o servidor do Polar** (RD-187; [PLANO](PLANO.md)), com autorização do usuário. O Polar não foi clonado nem instalado.

Ordem dos passos: 1, 2, 3, 4, 4b, 5a, 5b, o passo pequeno das baterias, 5c → 5d ("endurecer a certeza") → 5e (o Polar) → 6 → 7 → 8 ([PLANO](PLANO.md)).

## Para acompanhar

- **O custo de tempo das rotas no 5b:** +14% no ray tracer e +2,8% no Healthchecks, contra o binário do 5a (`docs/reports/passo-05b/parada-2.md`, seção 4.2). O `/api/calls` relê a cada pedido o mapa das declarações e os fatos da carga. O passo 6 tira esse custo ao guardar as ligações.

## Congelado até o passo 8 (RD-27)

O léxico, a busca, o acervo, os agentes, o perfil do Django e o parser do Ruff: o código fica e funciona, sem melhora. O passo 2 traduziu os textos deles (RD-61), menos o que está gravado (RD-92).

## Dados fora do Git

- `.studio/` (os runs; `healthchecks` e `raytracer` desde o passo 3, com o registro da migração em `.studio/migracoes/`): toda sessão trabalha sobre cópia.
- As pastas com as chaves antigas, movidas no fechamento do passo 3, em `C:\Users\beatl\librarian-backups\2026-12-02\studio-chaves-antigas\` (com `LEIAME.txt`). As rodadas do passo 3 (o ensaio da migração, os portões e as baterias) em `C:\Users\beatl\librarian-gabaritos\passo-03\`.
- As rodadas do passo 4b (os portões, com o `resultado.json` do final, as medições com o protótipo e com o código, a linha de base candidata e as baterias) em `C:\Users\beatl\librarian-gabaritos\passo-04b\` (com `LEIAME.txt`).
- **Passo 5a:** o backup da `.studio` antes das marcas em `C:\Users\beatl\librarian-backups\2026-12-03\studio-antes-marcas\` (idêntico à original antes da migração: Healthchecks `d9959019…`, ray tracer `44c30cc5…`, `facts.jsonl` `487d031a…`); o registro da migração, os relatórios do portão, o diff da linha de base e o `evidence-v1` antigo em `C:\Users\beatl\librarian-gabaritos\passo-05a\`.
- **Os 4 backups anteriores são de antes da migração do 5a** (sem as marcas dos 26 fatos; `facts.jsonl` `487d031a…`): `C:\Users\beatl\librarian-backups\2026-11-30\studio\` (projeto `healthchecks-25597e41`), `C:\Users\beatl\librarian-backups\2026-12-02\studio-chaves-antigas\` (`healthchecks-25597e41`) e as duas cópias do ensaio do passo 3 em `C:\Users\beatl\librarian-gabaritos\passo-03\ensaio\.studio\` (`healthchecks` e `healthchecks-25597e41`). Para usar um deles como `.studio`, rodar antes o `docs/reports/passo-05a/dados/marcar-fatos.js` com o mesmo carimbo.
- **Passo pequeno das baterias, a vista Caminho:** a sonda das 500 aberturas, o teste da nova tentativa e as rodadas (inclusive as sobrepostas, que não contam) em `C:\Users\beatl\librarian-gabaritos\baterias-2\` (com `LEIAME.txt`).
- **Passo 5b:** os relatórios do portão (o do binário do 5b, o do binário do 5a e o das fontes finais), as baterias, a medição do tempo das rotas e os hashes do `graph-v2.json` e da edition dos dois binários em `C:\Users\beatl\librarian-gabaritos\passo-05b\` (com `LEIAME.txt`).
- **Passo 5c:** os relatórios do portão (das fontes `ec3aa0a8…` e das finais), as baterias das duas rodadas, a sonda das perguntas, o ajv e a lista dos `librarian-*` do `%TEMP%` em `C:\Users\beatl\librarian-gabaritos\passo-05c\` (com `LEIAME.txt`).
- A rodada do passo 1 (as baterias e o portão) em `C:\Users\beatl\librarian-gabaritos\passo-01\`.
- Backup do passo 0 em `C:\Users\beatl\librarian-backups\2026-11-30\` (a `.studio` e o gabarito do 2.4e; manifestos e `LEIAME.txt` ao lado).
- O gabarito do 2.4e em `C:\Users\beatl\librarian-gabaritos\saida`; a rodada do passo 0 em `C:\Users\beatl\librarian-gabaritos\passo-00\` (a saída, as cópias e as rodadas das baterias); as rodadas do passo pequeno das baterias em `C:\Users\beatl\librarian-gabaritos\passo-baterias\`.
- Projetos analisados: Healthchecks em `6c05a7a`, ray tracer em `e38254b`, congelados.

## Notas

- `ESTADO-ATUAL.md` deixou de ser a entrada: é histórico desde 30/11/2026, com uma linha no topo apontando para este arquivo.
