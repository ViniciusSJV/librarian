# Portão de precisão da Fase 2

Um comando mede a precisão das relações de "o que chama?" e decide se um passo da Fase 2 pode ser aceito. Ele não altera o código de produção nem o acervo. O Studio roda sobre uma cópia do `.studio` em uma pasta temporária, e o comando confere, no fim, que o original não mudou.

## Como rodar

Na raiz do repositório (o comando compila o binário do passo em teste antes de medir; ver o passo 0 abaixo):

```
node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json
```

| Parâmetro | Padrão | O que é |
|---|---|---|
| `--studio` | (obrigatório) | Pasta `.studio` com `healthchecks`, `raytracer` e, desde o passo 5f, `polar-d2`. Só é lida |
| `--bin` | `target/release` | Pasta com `librarian_studio` e `librarian_ingest` |
| `--base` | nenhum | Linha de base para aplicar a regra. Sem ela, o comando só mede |
| `--saida` | pasta temporária | Onde gravar `relatorio.md` e `resultado.json` |
| `--refs` | os de `lib.js` (`DEFAULTS`) | Outros runs de referência, `hc=<chave>/<run>,rt=<chave>/<run>,polar=<chave>/<run>` (passo 3: o ensaio da migração numa cópia) |
| `--gravar-base` | nenhum | Grava o resultado como nova linha de base. Só com aprovação do usuário |
| `--so-sinteticos` | — | Mede só os níveis N0–N8, sem dados reais. É a parte que pode entrar no CI |
| `--previsao` | nenhum | Passo 4 (RD-130): o arquivo da previsão aprovada (`previsao-passo-04.json`; no passo 4b, `previsao-passo-04b.json`, RD-140; no 5f2, `previsao-passo-05f2-p1.json`, RD-241, e `previsao-passo-05f2-p3.json` e `previsao-passo-05f2-p4.json`, as mesmas 20 do Polar, no ensaio e no fechamento; no 5h, `previsao-passo-05h-p2.json` e `previsao-passo-05h-p3.json`, as mesmas 3 do Polar; no 5i, `previsao-passo-05i-p2.json` e `previsao-passo-05i-p3.json`, as mesmas 6 do Polar). Toda mudança de categoria contra a linha de base tem de estar nele, com a categoria nova, e uma prevista que não mudar reprova; as cheias certas só caem pelas previstas. A exceção de um passo (DEC-34): sai de uso quando a linha de base for regravada |
| `--fontes` | nenhum | O hash das fontes compiladas que a medição precisa ter (o da Parada 2). Com outro, o comando recusa (código 2). Desde o passo 2.4 (Q1) |

Código de saída: 0 aprovado (ou só medição), 1 reprovado, 2 não conseguiu medir.

**Baterias de tela (DEC-47):** toda Parada 2 roda também todas as baterias de tela vivas, com `node tools/precisao/telas.js` (antes, uma vez, `npm ci --prefix tools/precisao`), e uma falha conta como falha. Lista, requisitos e código de saída no [README das telas](../../crates/librarian-studio/tests/tela/README.md); as aposentadas em [APOSENTADAS.md](../../crates/librarian-studio/tests/tela/APOSENTADAS.md).

Requisitos: Node 18 ou mais novo. Os projetos-fonte precisam estar no commit dos runs de referência: Healthchecks em `6c05a7a`, o ray tracer em `e38254b` e o Polar em `d15f7e7`. Se não estiverem, o comando recusa.

Uma rodada leva cerca de 15 minutos (passo 5f: 898 s e 943 s): o Healthchecks, cerca de 5; o ray tracer, menos de 1; o Polar, cerca de 10.

## Os três projetos

| Nome interno | Projeto | Chave e run de referência | Amostra |
|---|---|---|---|
| `hc` | Healthchecks (Python) | `healthchecks/20261118-061046` | `amostra-hc.json`, 171 |
| `rt` | ray tracer (Rust) | `raytracer/20261118-020654` | `amostra-rt.json`, 70 |
| `polar` | um recorte do servidor do Polar (Python), desde o passo 5f (RD-230) | `polar-d2/20261210-054244` | `amostra-polar.json`, 201, das quais 175 contam (desde o passo 5f2; 180 no 5f) |

O que é próprio do Polar:

- **Os artefatos do recorte (RD-226).** Nas 20 chamadas com `artefato_do_recorte` (21 no passo 5f, 26 no 5f2, 21 no 5g e no 5h; desde o 5f2, as marcas são as do perfil v12 e das categorias da RD-241), a categoria no recorte difere da categoria no Polar inteiro, com a mesma verdade. Elas não entram nas contagens nem na regra; o relatório as lista à parte, com a categoria de agora ao lado da marca. Uma que sair da marca aparece como **MUDOU**: pede medir o inteiro (RD-221) e atualizar a marca, com a aprovação do usuário.
- **A estimativa da população (RD-234).** Os estratos são os do sorteio do passo 5e, E1 a E9, com os tamanhos daquele sorteio (`docs/reports/passo-05e/dados/amostra-5f.json`), escritos no `portao.js`. Eles contam todas as chamadas do recorte (17.136), inclusive as dos testes e as de nome simples, e não a população `obj.metodo()`. O E10 e o E11 ficam fora, e o relatório diz por quê. **Desde o passo 5f2** (RD-240), o leitor novo lê os 7 arquivos que o sorteio não viu, e as chamadas deles (cerca de 1.067) ficam fora da estimativa: ela conta só as chamadas fora desses 7 (`STRATA.polar.unread`, no `portao.js`), e o relatório diz quantas ficaram fora. Se o grafo não tiver as 17.136 chamadas fora deles, não há estimativa.
- **Os diagnósticos conhecidos (RD-236, RD-240).** `diagnosticos-conhecidos.json` tem duas listas, por projeto e por tipo e caminho; um a mais, um a menos ou outro tipo reprova, e um projeto fora de uma lista não pode ter nenhum diagnóstico nela.
  - **`edicao_guardada`:** a edição de referência na `.studio`, conferida pelo `verify-graph`. Ele sai com o código 2 quando o grafo confere e a edição tem diagnósticos, e isso passa só no Polar, com exatamente os 7 arquivos que o leitor de Python do perfil v11 não lê (RD-227). O Healthchecks e o ray tracer exigem o código 0. A edição guardada nunca muda: o `load` a confere com o leitor do perfil dela.
  - **`run_novo`:** o run gerado a cada rodada pelo código em teste; um arquivo que o código deixar de ler só aparece nele. Desde o passo 5f2, o perfil v12 lê os 7, e o Polar não pode ter nenhum. Um arquivo recusado por uma construção que a árvore antiga não guarda (a t-string; o default de parâmetro de tipo) sai `python_construct_not_supported` e também reprova.
  - Quando um passo mudar o que o leitor lê, as listas mudam junto, com previsão. O teste: `docs/reports/passo-05f2/dados/testa-run-novo.js` (o do passo 5f, `docs/reports/passo-05f/dados/testa-run-novo.js`, é da lista única e não roda mais contra o arquivo de hoje).
- **Não há amostra de usos** ("quem usa B"); a invariante do `used_by` vale como nos outros.
- **O limite de tamanho (RD-230).** O portão lê o grafo inteiro numa string do Node, que para em cerca de 512 MB; o do recorte tem 224 MB na edição guardada e 243 MB no run do perfil v12 (passo 5f2).

## O que o comando faz

0. Com o `--bin` padrão (`target/release` deste repositório), compila antes os dois binários (`cargo build --release --locked -p librarian-studio -p librarian-ingest`): o `cargo test` recompila só o `librarian_ingest`, e um `librarian_studio` velho daria uma medida errada sem aviso. Com outra pasta em `--bin` (um binário antigo guardado para uma prova), usa os binários como estão. Nos dois casos, o relatório e o `resultado.json` registram a pasta, se compilou e o SHA-256 de cada binário (`lib.js`, `prepareBinaries`).
   - **Trava (desde o passo 2.4, Q1).** O hash do binário não identifica o código: o `librarian_studio` carrega o commit e o `dirty` em que foi compilado (`LIBRARIAN_BUILDER`, do `build.rs` do `librarian-evidence`), e o linker do Windows grava data e GUID do `.pdb` a cada link, então dois builds do mesmo código dão hashes diferentes. A trava é o **hash das fontes compiladas** (`fontes`): o SHA-256 da lista `sha256  caminho`, ordenada, de todo arquivo de `crates/`, `Cargo.toml` e `Cargo.lock` que o Git rastreia ou não ignora, menos os `.md` (não são compilados), mais todo arquivo que um `.rs` de `crates/` embute (`include_str!`, `include_bytes!`) e que seja `.md` ou esteja fora de `crates/` (hoje, um só: a resposta de `experiments/claims-camera-20260928-04/`, embutida num teste do `librarian-llm-engine`), lido da pasta (`lib.js`, `sourceHash`). O fim de linha é normalizado (CRLF para LF) antes do hash, que é o mesmo antes e depois do commit e em qualquer checkout (até 24/11/2026, sem a normalização, dependia do `core.autocrlf`). O relatório registra também a identidade embutida no studio (`recorded:<commit>:<dirty>`) e, só como registro, o hash dos binários. A Parada 2 e a linha de base final precisam ter as mesmas fontes (`--fontes`). Com outra pasta em `--bin`, as fontes são desconhecidas.
   - **Limite da trava (registrado em 25/11/2026):** ela conta todo arquivo de `crates/` que não seja `.md`, compilado ou não. As baterias de tela de `crates/librarian-studio/tests/tela/` (`.js`, inclusive o `rodar.js`, aposentado) entram no hash sem serem compiladas: mudar uma delas muda a trava sem mudar o binário. Por isso a arrumação das baterias (25/11/2026) não as alterou, e as fontes continuaram `3aeb2fa7…`. Mudar uma delas pede `--fontes` novo no passo seguinte.
1. Copia os três projetos do `.studio` para uma pasta temporária e sobe o `librarian_studio` sobre a cópia, numa porta livre.
2. Gera um run novo de cada projeto com o binário em teste. É nele que tudo é medido.
3. Mede a população de chamadas `obj.metodo()` fora de testes, sem `self.m()`. Dá a contagem por `resolution` e por estrato, e os links de método para função solta.
4. Classifica a amostra das fixtures contra a verdade validada. Calcula também a estimativa ponderada para a população: a proporção de cada estrato na amostra vezes o tamanho do estrato. É **estimativa**.
   - **A estimativa não é comparável entre passos, nem quando a amostra muda.** Os estratos dela são os da população, por `resolution`, e as chamadas sorteadas da amostra guardam o estrato do sorteio de 18/11/2026. Três efeitos: (1) um passo que fecha chamadas as move de estrato (de `homonym` para `type`), e o tamanho que pesa muda; (2) um estrato sem chamada sorteada (`type`, `import`) fica fora da conta, com todas as chamadas dele, mesmo as certas; (3) os estratos acrescentados à mão nos passos têm nomes que não são da população e também não entram, e uma chamada que entrasse num estrato sorteado mudaria a proporção dele sem sorteio. No 2.4d-0 ela vai de ~361 para ~356 corretas só por (1) e (2): 18 chamadas saem de `homonym` (4 corretas em 14 da amostra) para `type`, que não pesa; com só as 157 chamadas antigas dá o mesmo ~356. Quem diz se um passo melhorou é a contagem da amostra e a lista de mudanças, não a estimativa.
   - **As lacunas acima do limite (passo 5f2, RD-241):** com menos de 5 chamadas da amostra numa das duas fatias, ela não é projetada: o relatório escreve "poucas (N na amostra)", e o `resultado.json` grava `null`. Com 5 ou mais, a projeção sai com o N ao lado. O N é o das chamadas que pesam na estimativa. O total real (contagem) sai sempre, dizendo quais chamadas cobre. No Healthchecks, a estimativa projeta as 23 lacunas reais como `correta`, porque as 6 sorteadas desse estrato (HC-51 a HC-56) hoje têm resposta; o relatório diz isso ao lado do número.
   - **Pendência (25/11/2026):** os estratos da estimativa ponderada são os do sorteio de 18/11/2026 e não têm o estrato `type`, que só cresce (73 → 91 no 2.4d-0). Um erro numa resolução `type` não aparece na estimativa. Decidido em 25/11/2026: a população do estrato `unique` com receptor (UQ-1 a UQ-30) entra junto, refazendo os estratos de uma vez. **Passo próprio desde o lote de 25/11/2026** (CTX seção 36): "estratos", entre o 2.5 e a Fase 2B, no PLANO; sem passo aberto.
5. Refaz a auditoria dos fatos F1–F26 da Parte E.
6. Gera os projetos sintéticos N0–N8 e compara a resposta com o resultado registrado e com o alvo da Fase 2.
7. Roda `librarian_ingest verify-graph` em cada run antigo (no Polar, com os diagnósticos conhecidos; acima) e confere que os arquivos dele não mudaram durante a medição.
8. Confere o hash agregado de cada um dos três projetos do `.studio` original, antes e depois.

## Categorias da amostra

| Categoria | Quando |
|---|---|
| `correta` | Link `unique`, `receiver`, `type` ou outro de alvo único, apontando para o alvo certo |
| `link_falso` | Link `unique`, `receiver`, `type` ou outro de alvo único, apontando para o alvo errado |
| `candidatos_falsos` | `homonym` sem o alvo certo entre os candidatos |
| `ambigua` | `homonym` com o alvo certo entre os candidatos |
| `sem_candidato` | Sem link (`no_candidate_in_project`) |
| `fora_certa` | Linha cheia para fora do projeto (`out_of_project`; RD-62, RD-123) contra uma verdade `externo`. Contra outra verdade, é `link_falso` |
| `lacuna_acima_do_limite_projeto` | Lacuna acima do teto (`above_candidate_limit`) com a verdade no projeto: um `alvo`, ou uma `ambigua` com pelo menos um corpo do projeto. Não respondeu, mas a resposta estava ao alcance de uma regra (passo 5f2, RD-241) |
| `lacuna_acima_do_limite_fora` | Lacuna acima do teto com a verdade de fora: `externo`, ou `ambigua` só com corpos de fora. Não respondeu, e a resposta era de biblioteca (passo 5f2, RD-241) |

Desde o passo 2.3a (DEC-39):
- um link único para uma classe, uma struct de tupla ou uma variante precisa sair com `relation: instantiates`. Com `relation: calls`, é `link_falso`, mesmo com o alvo certo;
- uma verdade `ambigua` (a regra do `dyn` no 2.1, aplicada ao `Protocol` na Q6 do 2.3) lista os corpos que podem rodar. Nenhum link único é certo (`link_falso`); um `homonym` com um deles entre os candidatos é `ambigua`, e sem nenhum é `candidatos_falsos`; acima do teto é `lacuna_acima_do_limite_projeto` com pelo menos um corpo do projeto, com a marca "mista" no relatório se houver também corpo de fora, e `lacuna_acima_do_limite_fora` só com corpos de fora (passo 5f2, RD-241; até o 5f, `ambigua`). Um corpo é do projeto quando o caminho dele é um arquivo que o Git rastreia na raiz do projeto (`lib.js`, `projectFiles`), e não só pela forma `Nome (caminho:linha)`.
  - **Condição (P2 e P3 do 5f2): a raiz de cada run tem de ficar dentro do clone do próprio projeto, com o `.git` dele** (no Polar, a raiz é `server/`, e o `.git` fica uma pasta acima). Numa cópia sem `.git` dentro de outro repositório, o `git ls-files` responde pelo repositório de fora: a lista vem vazia, ou com arquivos dele, e um corpo do projeto conta como "de fora", sem aviso. O `portao.js` recusa esse caso antes, porque confere o commit da raiz (código 2); quem chamar o `projectFiles` ou o `classify` por fora dele não tem essa conferência. Vale também para o `docs/reports/passo-05f2/dados/testa-categorias.js`.
  - **Limite:** um arquivo do projeto que o Git ainda não rastreia conta como "de fora".
  - **Limite:** um caminho com parênteses não casa com a forma, e o corpo conta como "de fora". Hoje, nenhum arquivo dos três projetos tem parênteses no caminho.
- nos níveis, um alvo de relação `instancia` fica "no alvo" quando o link sai com `relation: instantiates`.

Desde o passo 2.3b (DEC-40):
- uma verdade com `relacao: decora` (chamada escrita num decorador) é `correta` só com o link para o alvo certo e `relation: decorates`; com `relation: calls`, é `link_falso`. Um link `decorates` para uma verdade sem `relacao: decora` é `link_falso`. As outras categorias não mudam;
- uma verdade pode ter `executor`, a declaração que roda a chamada (o `__init__` de um campo). O portão registra se o `/api/calls` dela mostra a chamada, sem reprovar;
- cada chamada da amostra é classificada também pela regra anterior (a do 2.3a, congelada em `classifyBefore40`), e o relatório lista as que dão veredito diferente. Nas 152 chamadas da linha de base do 2.3a, nenhuma.

Desde o passo 2.4a (DEC-42): `scope` é resolução de alvo único, como `import` (`LINKED`). Na linha de base do 2.3c nenhuma chamada tem `scope`, e o veredito sobre ela não muda (prova na Parada 2 do 2.4a).

Desde o passo 2.4b (DEC-43): na auditoria dos fatos, uma verdade `ambigua` lista os corpos que podem rodar. Um `homonym` com um deles entre os candidatos é `suspeito` (o par de "ambígua" na amostra); um link único, ou um `homonym` sem nenhum, é `errado`. Nenhum fato tinha `ambigua` até o 2.4a, e o veredito sobre a linha de base não muda (prova na Parada 2 do 2.4b). A verdade do F23 passou a `ambigua` (V2, 24/11/2026).

Desde o passo 2.4d-0 (DEC-45): o alvo do nível `DP-py-classe` passou de `homonym` a `type` → `Veiculo.andar`, aprovado pelo usuário na Q5 da Parada 1. A resposta mudou porque a chamada pelo nome da classe passou a usar a classe; até o 2.4c, o nome não dava tipo.

Desde o passo 2.4d (DEC-46):
- o portão pede o `/api/used-by` de todos os símbolos dos runs novos e o compara, nas duas direções, com as respostas de `/api/calls` que já pede;
- a amostra "quem usa B" (`fixtures/amostra-usos.json`) tem, por símbolo, a lista dos usos: `usos` (rodam B), `possiveis` (podem rodar B) e `so_nome`, como `arquivo:linha`. Cada uso da resposta é ligado certo ou falso, possível certo ou falso, e cada uso da verdade pode aparecer só como possível, só na lacuna, só por nome ou não aparecer.

Desde o passo 4 (RD-130): a classificação lê a certeza da resposta (`certainty`; a lista `out_of_project` do `/api/calls`) e, sem ela (antes do passo 4), a deduz da `resolution`. A tracejada (o `homonym` e, desde o passo 4, o `unique` pelo nome e a `TEST_ONLY_CANDIDATE`) é julgada como o `homonym`: `ambigua` com a verdade entre as candidatas, `candidatos_falsos` sem ela, inclusive com a verdade `externo` (RD-124). A linha cheia para o projeto, como antes; a regra anterior fica congelada em `classifyBefore4`, e o relatório lista as chamadas em que as duas diferem. Na auditoria dos fatos, a tracejada é lida como o `homonym`; na invariante do `used_by`, como um uso possível. Sobre o código do passo 3, as duas classificações deram as mesmas 241 categorias (`docs/reports/passo-04/parada-1.md`, seção 3).

## Regra do portão

Um passo reprova se, em qualquer dos três projetos (no Polar, sem contar os artefatos do recorte):

- `link_falso` aumentar;
- as cheias certas (`correta` + `fora_certa`, desde o passo 4) diminuírem; com `--previsao`, só pelas chamadas previstas;
- com `--previsao`, uma chamada mudar de categoria fora da previsão, ou uma prevista não mudar;
- uma chamada da amostra não for encontrada no run novo;
- houver qualquer exceção na invariante do `used_by` (passo 2.4d, DEC-46);
- na amostra "quem usa B" que a linha de base tem, um uso ligado falso aumentar ou um uso da verdade sumir;
- uma edition antiga falhar no `verify-graph` ou mudar (no Polar, o código 2 só passa com exatamente os diagnósticos conhecidos; RD-236);
- o run novo tiver um diagnóstico a mais, a menos ou de outro tipo que os conhecidos (RD-236);
- o `.studio` original mudar.

`candidatos_falsos`, ambíguas, as lacunas acima do limite (RD-241), a população, os níveis e a auditoria dos fatos são registrados com a variação, mas não reprovam sozinhos.

A regra compara só as chamadas que a linha de base também tem. Um estrato acrescentado à amostra depois aparece numa tabela à parte até entrar numa nova linha de base. Foi o caso de RT-31 a RT-55, do passo 2.1, que entraram na linha de base em 19/11/2026. HC-61 a HC-75 e RT-56 a RT-62, do passo 2.2, entraram na linha de base em 19/11/2026, com a verdade validada pelo usuário. HC-76 a HC-87 e RT-63 a RT-65, do passo 2.3a, entraram na linha de base em 20/11/2026, com a verdade validada pelo usuário (HC-79 na Q6 da Parada 1 do 2.3). HC-88 a HC-97, do passo 2.3b, entraram na linha de base em 20/11/2026, com a verdade validada pelo usuário (HC-89 e HC-97 conferidos no editor). HC-98 a HC-112 e RT-66 e RT-67, do passo 2.3c, entraram na linha de base em 20/11/2026, com a verdade validada pelo usuário na Parada 2 (HC-100, HC-110 e RT-67 conferidos no editor). HC-113 a HC-123 e RT-68 a RT-70, do passo 2.4a, entraram na linha de base em 24/11/2026, com a verdade validada pelo usuário (HC-113, HC-119 e RT-69 conferidos no editor). HC-124 a HC-143, do passo 2.4b, entraram na linha de base em 25/11/2026, com a verdade validada pelo usuário (HC-137 e HC-141 conferidos no editor; a de HC-140 e HC-142 corrigida pelo usuário para ambígua, e os dois entram como `link_falso` conhecidos, até o 2.4c). HC-144 a HC-157, do passo 2.4c, entraram na linha de base em 25/11/2026, com a verdade validada pelo usuário (HC-144 e HC-156 conferidos no editor); com o 2.4c, HC-140 e HC-142 passam a ambíguas. HC-158 a HC-171, do passo 2.4d-0, entraram na linha de base em 25/11/2026, com a verdade validada pelo usuário (HC-158, HC-162, HC-163, HC-164, HC-167 e HC-169 conferidos no editor); com o 2.4d-0, a HC-156 passa a correta. Uma chamada da amostra fora da população (por caminho, como `Ray::new`, ou em testes) é procurada entre todas as chamadas do run. Com a amostra original, o veredito é o mesmo da regra anterior (DEC-37). Uma exceção só vale com justificativa caso a caso e aprovação do usuário.

## Arquivos

| Arquivo | Conteúdo |
|---|---|
| `portao.js` | O comando |
| `lib.js` | Cópia do `.studio`, Studio numa porta livre, hashes, o conjunto de chamadas e as respostas; e onde está o `playwright-core` das baterias (`playwright()`, sem efeito no portão) |
| `telas.js` | Roda todas as baterias de tela vivas (DEC-47); não mede nada do portão |
| `package.json`, `package-lock.json` | Só para o `telas.js` e as baterias: `playwright-core` 1.48.2, fixo. `node_modules` fica fora do Git. O portão não usa nenhum pacote |
| `amostra.js` | Como a amostra foi sorteada: rodado uma vez, sobre a linha de base de 18/11/2026. Não roda no portão |
| `fixtures/amostra-hc.json`, `fixtures/amostra-rt.json` | 171 chamadas do Healthchecks e 70 do ray tracer (RT-31 a RT-55 vêm do passo 2.1; HC-61 a HC-75 e RT-56 a RT-62, do passo 2.2; HC-76 a HC-87 e RT-63 a RT-65, do passo 2.3a; HC-88 a HC-97, do passo 2.3b; HC-98 a HC-112 e RT-66 e RT-67, do passo 2.3c; HC-113 a HC-123 e RT-68 a RT-70, do passo 2.4a; HC-124 a HC-143, do 2.4b; HC-144 a HC-157, do 2.4c; HC-158 a HC-171, do 2.4d-0), com verdade, certeza, justificativa e `verdade_validada_por` |
| `fixtures/amostra-polar.json` | As 201 chamadas do Polar, `PL-001` a `PL-201` (passo 5f, RD-231), no mesmo formato, mais `artefato_do_recorte` e `registro_5e` (o mypy e a resposta do Polar inteiro, só registro). Verdade validada pelo usuário em 14 e 15/12/2026, contra o fonte inteiro; a regra da verdade é a RD-233. Montada por `docs/reports/passo-05f/dados/monta-fixture.js`. Desde o passo 5f2 (19/12/2026), as marcas de artefato são as do perfil v12 e das categorias da RD-241 (26: saíram PL-080, 084 e 092; entraram PL-056, 059, 152, 155, 156, 159, 171 e 174; mudaram PL-109 e PL-187), gravadas por `docs/reports/passo-05f2/dados/marca-fixture.js` sobre a fixture do 5f, com a nota da RD-248 nas justificativas das PL-080, 084 e 092. No passo 5g, passaram a 21 (saíram PL-152, 155, 156, 159 e 171; mudou a PL-186). Desde o passo 5i (29/12/2026), são **20**: saiu a PL-174, e o inteiro das PL-111, 187 e 197 passou a `correta`; a verdade e as `occKey` não mudaram |
| `diagnosticos-conhecidos.json` | Os diagnósticos que um projeto pode ter, em duas listas (RD-236, RD-240): a da edição guardada (hoje, os 7 do Polar) e a do run novo (hoje, nenhum) |
| `estrato-unique.js` | Como o estrato `unique` com receptor (UQ-1 a UQ-30) foi sorteado: rodado em 25/11/2026, semente `estrato-unique-2026-11-25`, sobre runs novos numa cópia do `.studio`. Não roda no portão |
| `fixtures/estrato-unique.json` | UQ-1 a UQ-30: links `unique` com receptor para método, sorteados (15 Python, 15 Rust), com verdade validada pelo usuário em 25/11/2026 ([folha](../../docs/reports/fase-2/estrato-unique-revisao.md)). **O portão não lê este arquivo.** Ligá-lo (só medir, tabela à parte, com prova de veredito igual sobre a linha de base, sem contar duas vezes UQ-1 = HC-26, UQ-13 = HC-143 e UQ-17 = RT-13) fica para a Parada 1 do 2.4e ou do 2.4f. Fora da estimativa ponderada: entra quando os estratos forem refeitos com o `type` |
| `fixtures/amostra-usos.json` | UB-1 a UB-28: 16 símbolos escolhidos e 12 sorteados (6 Python, 6 Rust), com a lista dos usos; e `pares`, PH-1 a PH-40, que o portão não lê. Verdade validada pelo usuário em 25/11/2026 |
| `fixtures/fatos.json` | As chamadas que cada fato F1–F26 afirma, com a verdade |
| `fixtures/niveis.json` | N0–N8: resultado atual e alvo da Fase 2, com o passo (N4-py-dono, do 2.3b: o `Repo()` do campo, perguntado ao `__init__`; N3c-py-* e N3c-rs-*, do 2.3c: o tipo pelo retorno, o campo de outro arquivo e o que não decide; N0-py-*, N0-rs-*, N8-py-* e N8-rs-tipo, do 2.4a: o escopo da chamada simples e o alias. No 2.4a, o alvo do N3c-py-dois-alvos passou ao do N3c-rs-discordam: o `duplo` do próprio módulo. DP-py-*, do 2.4c: o despacho polimórfico; no 2.4c, o alvo de N5-py-sobrescrita, N5-py-prop e N5-py-prop-herdada passou a ambíguo, aprovado pelo usuário. CN-py-*, do 2.4d-0: a chamada pelo nome da classe) |
| `sinteticos/py`, `sinteticos/rs` | Projetos dos níveis, copiados de `docs/reports/piloto-1b/dados/tipos/`. O 2.3c acrescentou arquivos novos (`py/pkg/retorno.py`, `py/pkg/requisicao.py`, `rs/src/retorno.rs`, `rs/src/apoio.rs` e duas linhas no fim de `rs/src/lib.rs`), sem mudar nenhuma linha dos níveis anteriores. O 2.4a acrescentou `py/pkg/escopo.py`, `py/pkg/escopo_apoio.py`, `py/pkg/escopo_estrela.py`, `py/pkg/sub/`, `rs/src/escopo.rs`, `rs/src/escopo_apoio.rs` e mais duas linhas no fim de `rs/src/lib.rs`, também sem mudar nenhuma linha anterior. O 2.4b acrescentou `py/pkg/heranca.py`, `heranca_apoio.py` e `heranca_regras.py` (níveis N5-py-*, conferidos num Python de verdade), que o teste `heranca_2_4b.rs` embute. O 2.4c acrescentou `py/pkg/despacho.py` (níveis DP-py-*, conferidos num Python de verdade), que o teste `despacho_2_4c.rs` embute. O 2.4d-0 acrescentou `py/pkg/classe_nome.py`, `classe_nome_fora.py` e `classe_nome_usos.py` (níveis CN-py-*, idem), que o teste `classe_nome_2_4d0.rs` embute |
| `linha-de-base.json` | Desde a P3 do passo 5i (29/12/2026): o resultado com as fontes `866ce4bd…` (a regra do `from_session`) sobre os três projetos, 171 chamadas do Healthchecks, 70 do ray tracer e 181 do Polar (os 20 artefatos à parte); no Polar, 6 chamadas mudaram de categoria, de `ambigua` a `correta`, todas previstas (`previsao-passo-05i-p3.json`), e as cheias certas passaram de 107 a 114 (as 6 e a PL-174, que deixou de ser artefato); aprovada pelo usuário. A da P3 do passo 5h (23/12/2026): o resultado com as fontes `3c6d4bb0…` (a regra do `TYPE_CHECKING` e das `@overload`) sobre os três projetos, 171 chamadas do Healthchecks, 70 do ray tracer e 180 do Polar (os 21 artefatos à parte); no Polar, 3 chamadas mudaram de categoria, de `candidatos_falsos` a `sem_candidato`, todas previstas (`previsao-passo-05h-p3.json`), e as cheias certas continuam 107; aprovada pelo usuário. A da P3 do passo 5g (22/12/2026): o resultado com as fontes `5b7ce18d…` (a regra dos singletons de serviço) sobre os três projetos, 171 chamadas do Healthchecks, 70 do ray tracer e 180 do Polar (os 21 artefatos à parte); no Polar, 13 chamadas mudaram de categoria, todas previstas (`previsao-passo-05g-p3.json`), e as cheias certas passaram de 89 a 107 (as 13 e as 5 que deixaram de ser artefato, PL-152, 155, 156, 159 e 171); aprovada pelo usuário (RD-275, RD-279). A da P4 do passo 5f2 (19/12/2026): o resultado com as fontes `4c04ae7b…` (o perfil v12, o leitor do Ruff) sobre os três projetos, 171 chamadas do Healthchecks, 70 do ray tracer e 175 do Polar (os 26 artefatos à parte); no Polar, 20 chamadas mudaram de categoria, todas previstas (`previsao-passo-05f2-p4.json`), e as cheias certas passaram de 86 a 89 (as PL-080, 084 e 092 voltaram como `correta`); aprovada pelo usuário. A da P1 do passo 5f2 (17/12/2026): o mesmo grafo e as mesmas fontes do 5f, com as duas categorias da lacuna acima do limite (RD-241); só a RT-25 mudou de categoria; aprovada pelo usuário. A do passo 5f (15/12/2026): o resultado com as fontes `184761be…` sobre os três projetos, 171 chamadas do Healthchecks, 70 do ray tracer e 180 do Polar (os 21 artefatos à parte), com a amostra de usos; aprovada pelo usuário. Antes dela, as dos passos 5d, 5a, 4b e 4 (no histórico do git). A do passo 4: resultado com o binário do passo 4 (fontes `ca8cf3dc…`), sobre as mesmas 171 + 70 chamadas e a amostra de usos, pela régua da RD-130 (com `fora_certa`); aprovada pelo usuário em 02/12/2026, depois da rodada com `--previsao`. A anterior: resultado com o binário do passo 2.4d, sobre as 171 chamadas do Healthchecks, as 70 do ray tracer e a amostra de usos UB-1 a UB-28 (o mesmo conteúdo que `--gravar-base` grava). Aprovada pelo usuário em 25/11/2026 (as anteriores, do passo 2.4d-0, sobre 171 + 70 chamadas, do passo 2.4c, sobre 157 + 70 chamadas, do passo 2.4b, sobre 143 + 70 chamadas, do passo 2.4a, sobre 123 + 70 chamadas, do 2.3c, sobre 112 + 67 chamadas, do 2.3b, sobre 97 + 65 chamadas, do 2.3a, do 2.2 e do 2.1, estão no histórico do git) |

A amostra é identificada pelo caminho e pelo intervalo de bytes da ocorrência (`arquivo@início-fim`), que são os mesmos em qualquer run do mesmo código-fonte. A verdade é do usuário (DEC-22). Uma verdade nova ou corrigida entra na fixture com `verdade_validada_por` indicando quem validou.
