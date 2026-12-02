# Spec do passo 3: ids

**Estado:** Parada 3 da sessão de documentação, validada pelo usuário em 30/11/2026.

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md). Desenho: [desenho.md](desenho.md), seções 1 a 4 e 9c (a fonte principal). Relatórios citados: [06](../reports/mapeamento/06-extrator.md) seção E, [08](../reports/mapeamento/08-percurso-envelope.md) seção B. As respostas das conferências do passo 0: [parada-1.md](../reports/passo-00/parada-1.md) (a régua do Rust pelo índice SCIP, RD-67; o Python sem índice, RD-66) e [parada-2.md](../reports/passo-00/parada-2.md), seção 1 (descritores, lambda e closure, trait do `impl`, unidade de coluna; RD-69).

## Objetivo

Dar a cada símbolo um **id de identidade** estável, na gramática de símbolo do SCIP, com a chave do projeto escolhida pela pessoa, e a cada ocorrência uma **identidade relativa ao dono**, com a prova em bytes; o id de hoje continua como **id de prova**.

## RD que cumpre

RD-17 (ids próprios por projeto), RD-18 (identidade separada da prova), RD-29 (gramática do SCIP, sem a versão), RD-47 (a forma), RD-48 (a chave do projeto), RD-49 (nomes repetidos; símbolos sem nome), RD-50 (a ocorrência), RD-57 (a conferência das `occKey`; o sorteio do `amostra.js`), RD-58 (a chamada fora de função tem o módulo como dono), RD-66, RD-67 e RD-69 (as respostas do passo 0).

## Como os ids são hoje (relatório 06, E; verificado lá)

| Id | Forma | Onde |
|---|---|---|
| fonte | `src:{sha256 do caminho}:{sha256 do conteúdo}` | `crates/librarian-ingest/src/lib.rs:271` |
| símbolo e trecho | `{id da fonte}:{kind}:{byte inicial}:{byte final}` | `extractors/rust.rs:235`, `extractors/python.rs:790` |
| ocorrência (só no grafo) | `{id da fonte}:occurrence:{kind}:{início}:{fim}` | `graph.rs:321` |
| aresta (grafo v2) | `edge:{hash dos campos}` | `graph/v2.rs:126-130` |

Um byte mudado num arquivo muda o id de todo símbolo dele (MAP-O76); o projeto não entra no id (RD-17, RD-18).

## O que muda

1. **O id de identidade do símbolo** (RD-47): `librarian <linguagem> <projeto> . <descritores>`, ex.: `` librarian python healthchecks . `hc.api.models`/Check#ping(). `` (o módulo entre crases, pela gramática do SCIP; RD-109 corrige o exemplo da RD-47).
   - Descritores por linguagem, como o passo 0 conferiu:
     - **Rust** (a régua é o índice SCIP do rust-analyzer 1.98.1, RD-67): na biblioteca, o caminho de módulo, como o desenho supunha. Nos binários (`src/bin/`), nas cenas (`caps/`) e nos testes de integração (`tests/`), o índice não distingue os alvos de compilação (`main().` é o mesmo símbolo em 18 arquivos): ali entra o caminho do arquivo ou o nome do alvo de compilação; a escolha e o detalhe na Parada 1 deste passo, com a conferência de colisão (RD-69).
     - **Python** (sem índice SCIP: o scip-python 0.6.8 não carrega no Windows, RD-66): a convenção suposta no desenho, sem indexador para conferir; a reserva é o caminho do arquivo (RD-47). Uma tentativa com o scip-python num contêiner Docker, antes deste passo, fica a critério do usuário (RD-66).
   - O que muda a identidade: renomear, mover de arquivo ou de módulo. Mudar o corpo ou as linhas acima só muda o id de prova.
   - Se o tamanho incomodar, um hash da forma legível só como chave interna (RD-47).
2. **Nomes repetidos** (RD-49): pelo papel quando existe (getter, setter ou deleter da property; o trait do `impl`, na escrita do rust-analyzer: o trait num segundo colchete, com os genéricos, `Mul<Self>` e `Mul<Tuple>` separados; RD-69); pela ordem (`x().`, `x(+1).`) só sem papel, com a marca `ORDER_DEPENDENT_IDENTITY`.
3. **Símbolos sem nome** (RD-49): lambda e closure não ganham identidade; ficam dentro da função que as contém, só com o id de prova; a chamada de dentro aparece como da função de fora, com a marca `INSIDE_LAMBDA`. O extrator de hoje já não dá símbolo a lambda nem a closure e põe a chamada de dentro na função de fora, como o desenho quer (RD-69); a marca `INSIDE_LAMBDA` é trabalho novo deste passo.
4. **A identidade da ocorrência** (RD-50): identidade do dono + texto chamado + ordem dentro do dono. Prova: a faixa de bytes (como hoje) + o hash do trecho; linha e coluna derivadas dos bytes, em bytes UTF-8 no Rust (`position_encoding` 1 do índice, RD-67); no Python, sem conferência (RD-66): a unidade fica declarada na Parada 1. A chamada fora de função tem o **módulo** como dono, com o descritor de módulo do SCIP (ex.: `` `hc.api.urls`/ ``; RD-58, RD-109); a chamada dentro de uma variável do módulo tem a variável como dono (RD-113).
5. **A chave do projeto** (RD-48): nome curto escolhido pela pessoa ao abrir o projeto (minúsculas, números e hífen), único na instalação (nome repetido é recusado). A origem (URL do Git, se houver, e o commit) fica gravada à parte. A `.studio` passa a usar o mesmo nome como chave: hoje as chaves são `healthchecks-25597e41` e `renderer-9b78f3a9` (nome mais um sufixo). Onde a chave nasce no studio, a Parada 1 confere (não mapeado). Mudar o nome é migração explícita, com registro, nunca efeito colateral (RD-48).
6. **A migração da `.studio` real** (item próprio, na Parada 3 deste passo, depois das Paradas 1 e 2):
   - **Quando:** só depois de três coisas: o backup da `.studio` feito e conferido no passo 0 (spec-00, item 1); o código do passo 3 aprovado pelo portão; a migração ensaiada numa cópia, com o mesmo script, e o resultado validado pelo usuário.
   - **Como:** um script, só de cópia e renomeação, que leva `healthchecks-25597e41` para `healthchecks` e `renderer-9b78f3a9` para `raytracer` e grava um registro da migração (de onde, para onde, quando, a lista de arquivos e o SHA-256 de cada um antes e depois). Nada é apagado antes da conferência.
   - **Conferência de que nada se perdeu:** a mesma lista de arquivos e os mesmos hashes de conteúdo antes e depois (hoje: 932 arquivos, `61cd25c1…`, e 42 arquivos, `612cdbf6…`), salvo os arquivos que a própria migração tem de mudar (os que guardam a chave), listados um a um com a diferença; os runs antigos abrem ou são recusados do mesmo jeito que antes (RD-21); o portão roda sobre a `.studio` migrada.
   - **Validação:** o usuário valida o registro e a conferência antes de a pasta antiga sair; até lá, as duas ficam.
   - **O portão lê as chaves antigas:** os runs de referência estão escritos em `tools/precisao/lib.js:8` (`healthchecks-25597e41/20261118-061046`, `renderer-9b78f3a9/20261118-020654`), e o README do portão as cita. Mudam junto, na mesma parada.
7. **Onde a identidade fica gravada:** ao lado do id de prova, na edition e no grafo. A edition tem `deny_unknown_fields` e `SCHEMA_VERSION = 1` (`lib.rs:24`, `:110-152`, conferido no `load`, `:433`): um campo novo pede versão nova do formato e do perfil. As editions antigas são laboratório (RD-21).
8. **No portão** (RD-57): uma conferência nova, cada `occKey` das fixtures (`ev.path@start_byte-end_byte`, `tools/precisao/lib.js:92`) vira uma identidade de ocorrência, **sem repetição**; uma colisão acusa furo na regra da RD-50 antes de existir qualquer visto. E o `amostra.js` passa a sortear pela `occKey` (hoje pela ordem do sha256 do id da ocorrência, `lib.js:103`, `amostra.js:30`; MAP-O105), como o `estrato-unique.js` já faz (`:110`, `:120`).

## O que não muda

- **As fixtures** (RD-57): não guardam id (relatório 08, B: `grep -c "src:\|edge:"` deu 0 nas seis) e casam pela `occKey`, que é a prova. Ficam intocadas.
- **As ligações**: a regra, o percurso, os vereditos. O passo dá nome estável ao que já existe.
- **O acervo** (congelado, RD-27): o fato continua apontando para caminho, nome, linhas e texto (`facts.rs:59-62`); apontar para a identidade é da fase do acervo (RD-25).
- **A ligação guardada e o visto**: são do passo 6. Aqui só nasce a identidade que eles vão usar.

## Paradas da sessão de implementação

- **Parada 1 (o desenho no código, só leitura e documento):** com as respostas do passo 0, escrever a regra exata dos descritores por linguagem, com exemplos reais (HC-76, um método de `impl` de trait, uma property, um `def` repetido no `if`/`else`, uma lambda, uma chamada no nível do módulo); onde a chave do projeto nasce no studio; o formato novo da edition e do grafo; os testes afetados (os do extrator e da edition, 9 arquivos e 44 testes, relatório 06, G; o `v1_regression.rs`). Pare para o usuário validar a regra e os exemplos.
- **Parada 2 (o código):** a identidade no extrator, na edition e no grafo; a ocorrência; a chave do projeto e o ensaio da migração numa cópia da `.studio`; a conferência das `occKey` e o sorteio no portão; os testes; o portão; as baterias.
- **Parada 3 (a migração da `.studio` real, item 6):** só depois da Parada 2 validada. O script roda na `.studio` real; o relatório traz o registro e a conferência de que nada se perdeu; o portão roda sobre a `.studio` migrada. Pare para o usuário validar antes de a pasta antiga sair.

## Critério de pronto

- Todo símbolo e toda ocorrência dos dois projetos têm identidade; nenhuma identidade de símbolo se repete sem marca; nenhuma de ocorrência se repete.
- Uma linha acrescentada no topo de um arquivo (numa cópia) muda o id de prova dos símbolos dele e **não** muda a identidade (o caso que hoje quebra tudo, relatório 06, E).
- A conferência das `occKey` no portão: 0 colisões nas fixtures.
- No Rust (RD-67): os descritores do Librarian casam com os do índice nos casos da amostra; os que não casam, listados com o motivo (entre eles, o código fora de um `cfg` ativo, que o índice não tem: 33 chamadas, em `renderer/src/count.rs:116`). No Python, sem índice (RD-66), essa conferência não se aplica; vale a de colisão.
- O portão de precisão: APROVADO, com as mesmas contagens.
- A `.studio` real migrada para `healthchecks` e `raytracer`, com o registro e a conferência validados pelo usuário (item 6).
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

**As ligações não mudam:** mesmas contagens da linha de base, sobre as fontes novas. A chave do portão (a `occKey`) não muda neste passo nem nos seguintes (RD-57). Novo, a partir deste passo: a conferência das colisões. Se o portão ler o id de prova do `/api/calls` (`lib.js:109-125`, casa por `occurrence === id`, com o id vindo do run, nunca da fixture), ele continua lendo o de prova.

## Riscos

- **A convenção dos indexadores não bater** com a suposta (RD-47): no Rust, conferida (RD-67, RD-69); no Python, sem conferência (RD-66); a reserva é o caminho do arquivo.
- **A ordem como identidade** é frágil: uma nova chamada igual acima, na mesma função, muda a ordem; por isso a marca e o "a revisar" (RD-49, RD-50).
- **A edition muda de formato:** os runs antigos da `.studio` deixam de abrir pelo perfil novo (RD-21 aceita); o portão confere as editions antigas pelo `verify-graph` (relatório do portão, "Editions antigas"), o que pode pedir tratar o perfil antigo à parte.
- **A troca da chave do projeto na `.studio` real** (item 6): é o único ponto do passo que mexe na original. Por isso: backup do passo 0 antes; ensaio numa cópia; conferência arquivo a arquivo; validação do usuário antes de apagar a pasta antiga. Até a Parada 3, o portão continua conferindo que a original não mudou.

## Conferências do usuário

- A regra dos descritores e os exemplos reais (Parada 1).
- Os nomes dos projetos (`healthchecks`, `raytracer`), o ensaio da migração numa cópia (Parada 2) e a migração da `.studio` real, com o registro e a conferência (Parada 3).
- O que fazer com o `v1_regression.rs` (a edition v1 congelada é "regra que existe só para manter o passado conferível", RD-21).
