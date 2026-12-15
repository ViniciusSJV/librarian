# Spec do passo 5f: a verdade do Polar

**Estado:** validada pelo usuário em 10/12/2026 (documentação 5f; RD-226 a RD-232). A RD-233 entrou na validação, a RD-234, na Parada 7a, e a RD-236, na Parada 7b (15/12/2026).

**Lê junto:**
- `CLAUDE.md` e [00-estado.md](00-estado.md);
- a [spec-05e](spec-05e-polar.md), seções "A amostra para o 5f", "O que o portão de precisão mede" e "Riscos";
- o relatório [docs/reports/documentacao-5f/parada-1.md](../reports/documentacao-5f/parada-1.md): as 47 (seção 2), os arquivos não lidos (3), o `__getattr__` (4), o portão (5), os singletons (6), as fixtures (7) e o que olhar em cada chamada (8).

Os scripts e as saídas da medição estão em `C:\Users\beatl\librarian-gabaritos\documentacao-5f\` (com `LEIAME.txt`).

## Objetivo

O usuário valida a verdade da amostra do Polar sorteada no 5e (201 chamadas, semente `20261210`, `docs/reports/passo-05e/dados/amostra-5f.json`). Ela entra no portão de precisão como terceiro projeto, com a linha de base regravada com a aprovação dele (RD-208). A regra não muda neste passo.

## RD que cumpre

RD-208 (o passo); RD-207, RD-209, RD-218, RD-223. O que a documentação 5f decidiu: RD-226 (a marca de artefato pela categoria), RD-227 (os arquivos não lidos), RD-228 (o `__getattr__`), RD-229 (o 5g), RD-230 (o Polar no portão), RD-231 (a fixture, o registro e os lotes), RD-232 (a linha cheia falsa é parada obrigatória). O que a validação decidiu: RD-233 (a verdade de uma chamada é o corpo que roda, não o tipo declarado). O que a Parada 7a decidiu: RD-234 (a estimativa da população do Polar sem o E10 e o E11). A Parada 7b: RD-236 (o `verify-graph` com diagnósticos só no Polar e só os conhecidos, na edição guardada e no run novo).

## Dependências

Depende do 5e. Depois dele vem o 5g (os singletons de serviço, RD-229); depois, o segundo projeto Rust (RD-210); e só depois o 6, que depende dos três.

## O que muda

1. **A verdade das 201, validada contra o fonte inteiro** (RD-226, RD-231).
   - O fonte é o clone em `C:\Users\beatl\librarian-gabaritos\polar\server\` (`d15f7e7`), com todo o `server/`, não só o recorte. **A verdade nunca depende do recorte:** se o alvo está numa pasta fora do recorte, a verdade o escreve com o local do Polar inteiro.
   - A sessão de validação entrega, por lote, uma ficha por chamada (item 2) e uma **proposta** de verdade, marcada como proposta (DEC-22). O usuário valida.
2. **A ficha e a lista do que olhar** (parada-1.md, seção 8).
   - **A ficha de cada chamada:**
     - o trecho do fonte, com a linha marcada;
     - a ocorrência inteira, do início ao fim (`occKey`): numa cadeia, o método chamado é o **último** antes do parêntese, não o primeiro (ex.: `polar/subscription/repository.py:830`, que mostra `self.get_base_statement()` e é o `.options(…)`);
     - a declaração do receptor;
     - a classe e as bases, com `arquivo:linha`;
     - as candidatas do Librarian, com o local;
     - o alvo do mypy e a resposta do Polar inteiro;
     - a proposta.
   - **As perguntas, em ordem:**
     1. Qual é a chamada (o nome chamado e o receptor, na ocorrência inteira)?
     2. O que é o receptor (parâmetro anotado, atribuição, import, `self` ou `cls`, retorno de outra chamada)?
     3. Qual é o tipo dele no ponto da chamada, com o estreitamento por `isinstance` ou `assert`?
     4. O método está no projeto ou fora? Na classe e nas bases, na ordem do Python. Tudo de fora: `externo`.
     5. Se está no projeto, alguma subclasse sobrescreve? No Polar inteiro. Mais de um corpo pode rodar: `ambigua`, com a lista. Senão: `alvo`.
     6. É construção, decorator ou chamada (`relacao`: `instancia`, `decora`; DEC-39, DEC-40)?
     7. Quanta certeza (`alta`, ou `baixa` com o porquê)?
   - **O que pesa mais, por estrato:**
     - **E1 e E7** (linha cheia para o projeto, onde mora o `link_falso`): as perguntas 3 e 5;
     - **E2 e E6** ("para fora"): a pergunta 4, conferindo que o nome não é do projeto (o caso da RD-202);
     - **E3 e E4** (tracejadas): as perguntas 3 e 5; o `isinstance` decide muitas;
     - **E5 e E9** (lacunas): as perguntas 1 e 4; a cadeia inteira;
     - **E8** (singletons e repositórios): a pergunta 2; o singleton é `nome = Classe()` no fim do `service.py`, e o repositório vem do `from_session`, que devolve `Self`;
     - **E10 e E11:** a pergunta 4; o alvo pode estar fora do recorte.
   - **Como a resposta vira categoria:** é a conta do portão (`classify`, `tools/precisao/portao.js:72-80`). O usuário escreve a verdade, não a categoria.
     - linha cheia para o projeto com o alvo certo → `correta`; com outro alvo → `link_falso`;
     - "para fora" com a verdade `externo` → `fora_certa`; com um alvo do projeto → `link_falso`;
     - tracejada com a verdade entre as candidatas → `ambigua`; sem ela → `candidatos_falsos`;
     - lacuna sem candidata → `sem_candidato`;
     - lacuna acima do limite → `ambigua` (verdade no projeto) ou `candidatos_falsos` (verdade `externo`).
   - **O mypy é pista, não verdade:**
     - concorda com o fonte: a ficha diz isso;
     - discorda do Librarian: a ficha mostra os dois e a pergunta que decide (ex.: `polar/kit/repository/base.py:359`, o mypy no protocolo, o Librarian na classe);
     - sem alvo ("variável", para um método decorado; "any"): só o fonte decide;
     - contra o fonte: vale o fonte, e a `justificativa` diz por quê.
3. **O registro do veredito** (RD-231).
   - **Uma tabela por lote**, em `docs/reports/passo-05f/lote-N.md`. Cada linha leva:
     - o id (`PL-NNN`), o `ARQUIVO:linha`, o texto;
     - a resposta do Librarian, o mypy, a resposta do inteiro;
     - a proposta do agente, marcada como proposta;
     - duas colunas do usuário: **"verdade"** (`ok`, ou a correção) e **"como conferiu"** (`fonte` ou `tabela`).

     A sessão transcreve para a fixture; o usuário não edita o JSON.
   - **"como conferiu = fonte" é obrigatório** quando o Librarian e o mypy discordam, quando o mypy não dá alvo, em todo o E1 e o E7 e nas 47 que diferem do inteiro. "tabela" só vale onde os dois concordam, fora desses casos. **Em cada lote, essas chamadas vêm primeiro.**
   - **O `verdade_validada_por` (RD-155):**
     - `usuário (DD/12/2026, lote N do 5f; conferido no fonte)` só quando o usuário abriu o fonte;
     - `usuário (DD/12/2026, lote N do 5f; extraído pelo agente, conferido pelo usuário sobre a tabela)` quando conferiu sobre o trecho que a sessão extraiu.
   - **Os 5 lotes**, das linhas cheias para as lacunas:

     | Lote | Estratos | Chamadas |
     |---|---|---:|
     | 1 | E1, E6 | 45 |
     | 2 | E2, E7 | 40 |
     | 3 | E3, E4 | 40 |
     | 4 | E8, E10, E11 | 41 |
     | 5 | E5, E9 | 35 |
4. **A marca de artefato do recorte** (RD-226).
   - Depois da verdade, mecanicamente: é artefato a chamada em que a categoria do portão para a resposta do recorte difere da categoria para a resposta do Polar inteiro, com a mesma verdade.
   - **A resposta do inteiro** está no `amostra-5f.json` (campo `inteiro`), só com o rótulo do alvo. **O local vem do id do alvo** no medidor do inteiro (`C:\Users\beatl\librarian-gabaritos\passo-05e\final3\pt.jsonl`), não do rótulo: das 47, 20 dependem do alvo, todas com o id. O `create_subscription` tem dois homônimos de mesmo rótulo (`scripts/` e `tests/fixtures/`), e o id decide.
   - A lista dos artefatos, com o motivo, vai ao usuário antes de gravar a fixture. Previsão da documentação 5f [leitura, o mypy como pista]: cerca de 18 das 47.
   - **A marca vale para o código do 5e.** Um passo que mude a regra mede o inteiro (RD-221) e atualiza a marca com a aprovação do usuário.
5. **A fixture `tools/precisao/fixtures/amostra-polar.json`** (RD-231; parada-1.md, seção 7.2).
   - **O cabeçalho:** `projeto` (`polar-d2`), `fonte` (`polarsource/polar @ d15f7e7 (server/)`, o recorte e as raízes da RD-216), `selecao` (o `amostra-5f.js`, a semente, a validação do 5f, a RD-226).
   - **Cada chamada** no formato do Healthchecks: `id` de `PL-001` a `PL-201`, na ordem da amostra; `parte_c: false`; `estrato` (`E1` a `E11`); `ocorrencia`; `local`; `texto`; `dono` (do grafo); `linha_de_base` (`resolution`, `candidates`, `alvos`); `verdade`; `certeza`; `justificativa`; `verdade_validada_por`.
   - **Dois campos novos:**
     - `artefato_do_recorte`: `null`, ou o grupo e as duas categorias;
     - `registro_5e`: o mypy e a resposta do inteiro, só registro.
   - O alvo escrito como o portão o mostra (`show`, `portao.js:28`): `Rótulo (caminho:linha)`.
6. **O Polar no portão** (RD-230), em `tools/precisao/`.
   - **A chave `polar-d2` na `.studio` original:** o run `20261210-054244` copiado de `%TEMP%\librarian-5e-rtpiP9\.studio\projects\polar-d2\` (266 arquivos, cerca de 235 MB), com o `project.json` (as 15 pastas e as 6 `package_roots`). **Backup da `.studio` original antes.** O portão confere o `HEAD` do clone (`d15f7e7`) como faz com os outros (`portao.js:522-526`).
   - **O terceiro projeto:** `LANGS` (`portao.js:16`) e `DEFAULTS` (`lib.js:8`); o texto do relatório deixa de dizer "Python ou Rust"; a população inteira é medida, como nos outros.
   - **Os artefatos** não contam na amostra (nem nas contagens, nem na regra de reprovar); o relatório os lista à parte.
   - **A estimativa da população** (`estimate`, `portao.js:341-350`) é adaptada aos estratos E1 a E11, contados na população do recorte com a regra do `tipos5e.js` (ou o estrato escrito na fixture), ou fica fora do Polar, com o porquê no relatório. **Decidido (RD-234):** usa os estratos E1 a E9; o E10 e o E11 ficam fora, com o porquê no relatório.
   - **O quarto hash** (`polar-d2`) conferido a cada rodada, como os do Healthchecks e do ray tracer (`withStudio`, `lib.js:178-190`).
   - `CLAUDE.md` (Comandos: o portão, com o terceiro projeto, o tempo e a quarta conferência; e a linha 44, que ainda cita as fontes do 5d, `801faa6b…`, em vez das do 5e, `184761be…`) e `tools/precisao/README.md`.
7. **A linha de base regravada** (RD-208).
   1. O portão contra a linha de base de hoje, com o Polar: o Polar não conta, porque ela não o tem (`portao.js:361`), e o Healthchecks e o ray tracer saem sem nenhuma mudança de categoria.
   2. O relatório mostra as contagens do Polar, sem os artefatos.
   3. O usuário aprova.
   4. `--gravar-base` (`portao.js:566-571`).
   5. O portão de novo, contra a linha de base nova: APROVADO, sem mudança.
8. **As `.studio` de `%TEMP%`** (RD-230): `librarian-5e-rtpiP9`, `librarian-5e-08BJds` e `librarian-5e-vjBMmq` são apagadas pela sessão de código, que as lista antes, só depois de o run de referência estar copiado e conferido e de o CI estar verde.

## O que não muda

- **A regra** (`crates/`): nenhuma mudança. As fontes do portão continuam `184761be…`: o `sourceHash` só olha `crates/`, `Cargo.toml` e `Cargo.lock` (`lib.js:224-245`).
- As fixtures do Healthchecks e do ray tracer (RD-57), os níveis, os fatos e a amostra de usos.
- A amostra: as 201 do 5e, sem reposição (RD-226).

## Os limites que ficam (escritos aqui)

- **O E10 quase sai da conta do portão** (RD-226). As lacunas `module_not_analysed` da R1 são artefato do recorte por construção (no recorte, lacuna; no inteiro, o alvo). Das 15 do E10, cerca de 4 ficam na conta [leitura]. A R1 e a R2 ficam guardadas pelos testes de `crates/librarian-ingest/tests/polar_5e.rs`, não pelo portão. O E11 (a chamada da RD-190, `polar/subscription/service.py:2678`) deve sair artefato também [leitura]: é previsão, porque a marca só é calculada depois da verdade (RD-226).
- **Os arquivos que o leitor de Python não entende** (RD-227).
  - O `rustpython-parser 0.4.0`, a última versão no crates.io, não lê o `except A, B:` do Python 3.14 (PEP 758); o arquivo fica sem símbolos e sem chamadas. No recorte, 7 arquivos (`polar/order/service.py`, `polar/worker/_sqlalchemy.py`, `polar/models/checkout.py`, `polar/kit/http.py`, `polar/order/export.py`, `polar/subscription/export.py`, `polar/worker/_asyncio.py`); no inteiro, 40.
  - Nessas chamadas, o `NO_CANDIDATE_IN_PROJECT` afirma algo falso: a candidata está no projeto, num arquivo não lido. As tracejadas omitem a verdade sem aviso; o `FILE_NOT_READ` sai só no dossiê (`crates/librarian-ingest/src/prepare.rs:335-339`).
  - Nenhuma sai linha cheia. As 9 chamadas da amostra que tocam nisso (6 do E8, `order_service.…`; 3 do E4, `SQLAlchemyMiddleware.get()`) são validadas normalmente: a categoria delas é honesta (`sem_candidato`, `candidatos_falsos`) e muda quando o parser do Ruff entrar (RD-33).
  - O 5g examina o detalhe na resposta (RD-227, item 3).
- **O `__getattr__`** (RD-228). Uma chamada cujo receptor tem `__getattr__` e não tem o método sai tracejada pela candidata de mesmo nome, que nunca roda (`crates/librarian-ingest/tests/tipos_2_3a.rs:405`). É o lado seguro: o `__getattr__` segura a linha cheia falsa para fora (`:400`). No Polar, 4 classes, nenhuma chamada real; no Healthchecks e no ray tracer, nenhuma classe.
- **O limite do `loadGraph`** (RD-230). O portão lê o grafo inteiro numa string do Node, e ela para em cerca de 512 MB (`ERR_STRING_TOO_LONG`, `lib.js:81`). O recorte tem 224 MB; se crescer além disso, o portão não o lê, e ler em partes é trabalho no `tools/precisao/`.
- **A marca de artefato vale para o código do 5e** (RD-226).

## Paradas

**A sessão de validação** (sem código no repositório; os scripts que montam as fichas ficam em `docs/reports/passo-05f/dados/`):
- **Paradas 1 a 5:** um lote por parada. A sessão entrega `lote-N.md` com as fichas e as propostas: primeiro as chamadas de "fonte obrigatório", depois as outras. O usuário preenche as duas colunas. A sessão confere que toda linha tem as duas colunas e que nenhuma de "fonte obrigatório" está como "tabela", e para.
- **Uma linha cheia falsa é parada obrigatória** (RD-232). Achada em qualquer lote, a sessão registra o caso com `ARQUIVO:linha` e o porquê, e para. O usuário decide, antes de gravar a linha de base, entre corrigir num passo próprio (o 5g é o candidato) ou aceitar como erro conhecido, com o caso escrito nesta spec e no `00-estado.md`. Nenhum `link_falso` entra na linha de base do Polar sem essa decisão: a linha de base vira o normal do portão, e "o `link_falso` não sobe" congelaria o erro.
- **Parada 6:** a fixture montada, a marca dos artefatos calculada e listada com o motivo, as contagens previstas do Polar pela conta do portão. Pare para o usuário validar.

**A sessão de código** (`tools/precisao/`, `CLAUDE.md`, a `.studio` original):
- **Parada 7:**
  - o backup da `.studio` original, a chave `polar-d2` copiada e conferida (o `verify-graph`, o `HEAD`, o hash);
  - o portão com o terceiro projeto, contra a linha de base de hoje (Healthchecks e ray tracer sem mudança);
  - as contagens do Polar e o tempo de uma rodada;
  - o `CLAUDE.md` e o `tools/precisao/README.md`;
  - a lista das `.studio` de `%TEMP%` a apagar;
  - os `link_falso` do Polar, cada um com a decisão do usuário (RD-232).

  Pare antes de gravar a linha de base.
- **Fechamento:** com a aprovação, `--gravar-base`, o portão de novo, o commit, o push e o CI. Só com o CI verde, as três `.studio` de `%TEMP%` apagadas.

## Critério de pronto

- As 201 com a verdade validada pelo usuário, cada uma com o `verdade_validada_por` da RD-155. Nenhuma de "fonte obrigatório" conferida só sobre a tabela.
- Os artefatos marcados pela categoria (RD-226), com o motivo, a lista validada pelo usuário.
- `tools/precisao/fixtures/amostra-polar.json` no formato da RD-231; a primeira rodada do portão sem "ocorrência não encontrada" e sem colisão de `occKey` no Polar.
- O portão com o terceiro projeto: a população inteira, a estimativa adaptada (ou fora do Polar, com o porquê), o quarto hash conferido. O Healthchecks e o ray tracer sem mudança de categoria.
- Nenhum `link_falso` do Polar na linha de base sem a decisão do usuário (RD-232): corrigido num passo próprio ou aceito como erro conhecido, com o caso escrito nesta spec e no `00-estado.md`.
- A linha de base regravada com a aprovação do usuário, e o portão APROVADO contra ela.
- `cargo test --workspace --locked` passa (nada de `crates/` muda); as baterias de tela não mudam, porque o `tools/precisao/telas.js` não é tocado.
- `CLAUDE.md`, `tools/precisao/README.md` e `docs/plano/00-estado.md` atualizados; a `.studio` original só com a chave nova (os hashes do Healthchecks e do ray tracer iguais).
- As três `.studio` de `%TEMP%` apagadas depois do CI verde.

## O que o portão de precisão mede

- **Hoje:** Healthchecks e ray tracer. A regra não muda neste passo, e os dois têm de sair sem nenhuma mudança de categoria.
- **Depois:** o Polar como terceiro projeto. A regra de reprovar vale para ele como para os outros: `link_falso` não sobe; as cheias certas (`correta` + `fora_certa`) não caem; nenhuma chamada some; a invariante do `used_by` sem exceção; as `occKey` sem colisão; a edição antiga e a `.studio` original sem mudança.
- **Os artefatos do recorte** ficam fora das contagens.
- **O tempo:** cerca de 15 min por rodada [estimativa da documentação 5f: 17 s para gerar, 450 s para as respostas da população, cerca de 65 s para o `used_by`].
- **A previsão:** nenhuma mudança de categoria no Healthchecks e no ray tracer. O Polar entra na linha de base com as contagens da verdade validada. O 5g é o primeiro passo medido contra ela (as 12 do E8, RD-229).

## Riscos

- **O tempo do usuário:** de 4 a 7 h para as 201, em 5 lotes [estimativa]. Um lote pode se dividir em dois sem mudar o resto.
- **O alvo mal escrito na fixture:** sai como categoria errada na primeira rodada; a Parada 6 compara a conta prevista com a do portão.
- **Um artefato decidido pelo rótulo:** o local vem do id, não do rótulo (o caso do `create_subscription`).
- **A `.studio` original muda** (uma chave nova). O backup vem antes, e os hashes das outras chaves são conferidos.
- **O grafo do recorte e o limite de cerca de 512 MB:** o recorte não pode crescer sem medir.
- **Uma regra nova mexe na marca:** o 5g mede o inteiro e atualiza a marca com a aprovação do usuário (RD-226, condição 1).
- **Os arquivos não lidos:** as 9 chamadas mudam de categoria quando o parser do Ruff entrar (depois do passo 8, RD-33), com previsão.

## Conferências do usuário

- Cada lote (as duas colunas), com o fonte aberto onde é obrigatório.
- A lista dos artefatos e o motivo de cada um.
- O backup e a chave `polar-d2` na `.studio` original.
- As contagens do Polar antes de gravar a linha de base.
- A lista das `.studio` de `%TEMP%` antes de apagar.
