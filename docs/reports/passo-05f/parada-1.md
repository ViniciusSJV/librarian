# Passo 5f, Parada 1: o lote 1 (E1 e E6)

**Sessão de validação, 10/12/2026** ([spec-05f](../../plano/spec-05f-verdade-do-polar.md), itens 1 a 3; RD-226, RD-231). Sem código em `crates/` e sem mexer em `tools/precisao/`.

## 1. O que foi entregue

- **[lote-1.md](lote-1.md):** as 45 chamadas do E1 (30) e do E6 (15), numa tabela com as colunas da spec e uma ficha por chamada. Primeiro as 30 de "fonte obrigatório" (todo o E1, RD-231), depois as 15 do E6.
- **Os scripts** em [dados/](dados/):
  - `extrai.js`: a parte mecânica das fichas das 201 (o trecho, a ocorrência pelos bytes da `occKey`, o dono no grafo do recorte, os alvos do recorte e do inteiro com o local pelo id, o bloco em volta, as marcas de "fonte obrigatório" e de arquivo não lido);
  - `vinculo.js`: onde um nome é ligado num arquivo (import, `def`, `class`, atribuição);
  - `categoria.js`: a conta do portão, copiada de `tools/precisao/portao.js:16-80` sem mudar a regra;
  - `monta-lote.js` e `notas-lote-1.json`: o lote, a partir das fichas e da minha leitura do fonte;
  - `api-201.js` e `confere-categoria.js`: a resposta da API para as 201 e a conferência do `categoria.js` contra ela (seção 7).
- **Fora do Git:** `C:\Users\beatl\librarian-gabaritos\passo-05f\` (com `LEIAME.txt`): `fichas.json` e `hashes.js`.
- **No `00-estado.md`:** o commit `28ce450` e o run `48511293750` da documentação 5f, conferidos verdes pela API pública nos dois jobs [verificado]. O `CLAUDE.md:44` fica para a sessão de código, como diz a spec.

## 2. As conferências

- **No começo e nesta parada** [verificado]:
  - o clone em `d15f7e7`, sem nenhuma mudança;
  - a `.studio` original: Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `facts.jsonl` `57a5546d…`;
  - o recorte em `%TEMP%\librarian-5e-rtpiP9`: `polar-d2` `77d5301b…` (266 arquivos).
- **A extração casa com a amostra** [verificado]:
  - as 201 caem numa ocorrência do grafo do recorte, cada uma com um dono só;
  - os alvos da amostra são os do grafo, com o mesmo `Rótulo (caminho:linha)` do `show` do portão. Em 23 tracejadas só a ordem das candidatas difere, e a ordem não conta na conta.
- **As marcas** [verificado]:
  - "fonte obrigatório" em 142 das 201 (RD-231);
  - as 9 chamadas dos arquivos não lidos, exatamente as da RD-227: PL-080, PL-084 e PL-092 (as `SQLAlchemyMiddleware.get()` do E4), PL-151, PL-158, PL-167, PL-170, PL-172 e PL-175 (as `order_service.…` do E8). Nenhuma está no lote 1.
- **No lote 1** [verificado]: os alvos do inteiro, pelo id, caem nos mesmos locais do recorte nas 30 do E1. A única das 47 no lote é a PL-024 (grupo G4: o mesmo alvo, pelo `receiver` no inteiro e pelo `type` no recorte).

## 3. As contagens do lote (se as propostas forem aceitas)

| Estrato | Chamadas | Categoria pela conta do portão |
|---|---:|---|
| E1 | 30 | `correta` 30 (21 funções e métodos, 9 construções de classe) |
| E6 | 15 | `fora_certa` 15 |

- **Nenhum `link_falso` proposto.** Nas 9 do E1 com receptor (`self`, `cls` ou a classe), o fonte não mostra outro corpo que possa rodar: nenhuma subclasse sobrescreve, no `server/` inteiro.
- **Nenhum artefato proposto:** a categoria é a mesma no recorte e no inteiro nas 45.
- **O mypy concorda** com a proposta nas 26 em que dá alvo. Não dá alvo em 4: PL-005, PL-016 e PL-023 ("variável", o `@classmethod`) e PL-009 (`sem_no`). Nessas, decidiu o fonte.

## 4. As dúvidas

1. **A relação nas 9 construções de classe** (DEC-39): **resolvida na seção 7** [verificado]. A API dá `instantiates` nas 9 (PL-002, PL-004, PL-011, PL-017, PL-018, PL-019, PL-021, PL-028 e PL-029), e a previsão do lote não muda.
2. **A linha do alvo num método decorado ou numa dataclass** [verificado]. É a linha do decorador, porque o portão mostra o `start_line` da declaração (`lib.js:87`). Exemplos: `RepositoryBase.from_session (polar/kit/repository/base.py:243)`, onde o `def` está em `:244`, e `MeterChargeLine (polar/billing_interval/types.py:20)`, onde a `class` está em `:21`. Se você corrigir um alvo, escreva a linha assim; senão, a conta sai errada.
3. **O E6 como linha cheia para fora** [verificado]. O medidor grava `certainty: dashed` com `out: import`, mas o portão lê a certeza da lista `out_of_project` da API (`lib.js:155-156`). Na seção 7, as 15 caem nessa lista, com certeza `full`.

## 5. O que você valida

- Em [lote-1.md](lote-1.md), as duas últimas colunas de cada linha: **verdade** (`ok` ou a correção) e **como conferiu** (`fonte` ou `tabela`). As 30 do E1 são de fonte obrigatório.
- Para conferir as fichas no fonte:
  - `PL-005`: `polar/subscription/repository.py:104-109` (as bases) e `polar/kit/repository/base.py:243-245`;
  - `PL-015`: `tests/invoice/test_generator.py:413` e `polar/invoice/generator.py:571`;
  - `PL-023`: `polar/receipt/generator.py:98`, que sobrescreve `polar/invoice/generator.py:247`.
- Quando terminar, avise "lote 1 preenchido".

## 6. O que mudou em cada crate (RD-91)

Nenhum crate mudou. Mudaram só `docs/plano/00-estado.md` (o commit e o run da documentação 5f) e `docs/reports/passo-05f/` (novo). O `cargo build --release` da seção 7 só recompilou o `target/`, que o Git ignora.

## 7. Adendo: a resposta da API para as 201 (10/12/2026, a pedido do usuário)

**O que foi feito.** `dados/api-201.js`, sem esperar o preenchimento do lote 1:
- **O binário:** `target/release/librarian_studio.exe`, compilado agora com `cargo build --release --locked -p librarian-studio -p librarian-ingest` sobre as fontes `184761be772fa9b2…` (245 arquivos, `sourceHash` de `tools/precisao/lib.js:224-245`), as do 5e; o SHA-256 do binário é `bbfc8bf09ade…`, só como registro. Nada foi instalado [verificado].
- **A cópia:** `copyStudio` da chave `polar-d2` de `%TEMP%\librarian-5e-rtpiP9\.studio` para `%TEMP%\librarian-precisao-2VrIa3` (266 arquivos, 235 MB). O studio subiu sobre a cópia.
- **Os pedidos:** o `/api/calls` dos 186 donos das 201, como o portão pede (`depth: 1`, `chosen: {}`), pelo próprio `L.answers` do `lib.js`, que passa pelo `readCalls`. Levou 122 s.
- **A conta:** o `classify` e o `certaintyOf` tirados do texto do `tools/precisao/portao.js`, não da cópia do `categoria.js`.
- **A saída:** `C:\Users\beatl\librarian-gabaritos\passo-05f\api-201.json`.

**As listas e as relações, por estrato** [verificado]:

| Estrato | Lista da API | Relação | Chamadas |
|---|---|---|---:|
| E1 | `links` (1) | `calls` | 21 |
| E1 | `links` (1) | `instantiates` | 9 |
| E2 | `out_of_project` | — | 25 |
| E3 | `links` (1) | `calls` 17, `instantiates` 3 | 20 |
| E4 | `links` (1 a 5) | `calls` | 20 |
| E5 | `unresolved` `no_candidate_in_project` | — | 25 |
| E6 | `out_of_project` | — | 15 |
| E7 | `links` (1) | `decorates` 8, `calls` 5 | 13 |
| E7 | `links` (5) | `decorates` | 2 |
| E8 | `unresolved` `no_candidate_in_project` 6; `links` (1 ou 3) 19 | `calls` | 25 |
| E9 | `unresolved` 9; `links` (1) 1 | `calls` | 10 |
| E10 | `unresolved` 9; `out_of_project` 3; `links` (1, 2 ou 6) 3 | `calls` | 15 |
| E11 | `unresolved` `no_candidate_in_project` | — | 1 |

Toda linha cheia "para fora" sai com certeza `full`, e nenhuma ocorrência cai em mais de uma lista. Nenhuma das 201 dá `ABOVE_CANDIDATE_LIMIT` nem `node_limit` no recorte.

**A comparação com o `categoria.js`**, nos campos que o `classify` lê (a certeza, o `out_of_project`, a resolução, os alvos mostrados, o tipo do alvo único e a relação) [verificado]:
- **193 das 201 iguais.** Nelas, a categoria é a mesma para qualquer verdade.
- **8 diferentes, só na relação:** PL-137, PL-142, PL-143, PL-145, PL-146, PL-147, PL-149 e PL-150. São as linhas cheias do `@actor(…)` do E7 (`actor (polar/worker/__init__.py:76)`): a API dá `decorates` (DEC-40), e o `categoria.js` lia `calls`, porque esperava que a nota da sessão dissesse "decorador". As outras 2 `decorates` do E7 são tracejadas (5 candidatas), e numa tracejada a relação não conta.
- **Nenhuma diferença nas 9 construções de classe nem no E6.**

**A correção do `categoria.js`:** o `answerOf` passa a receber a relação que a API dá (`api-201.json`, campo `relacoes`). Sem ela, volta à leitura de antes (`instantiates` para um alvo único de tipo class; `calls` no resto). O `monta-lote.js` lê o `api-201.json`, e as notas não dizem mais "decorador". O `api-201.js` continua comparando com a leitura do medidor sem a API, para a comparação não ser circular. Com a correção, o `confere-categoria.js` dá **0 de 201** com leitura diferente da API [verificado].

**A previsão do lote 1 não muda** [verificado]:
- com a proposta como verdade, a conta do portão sobre a resposta da API dá `correta` 30 e `fora_certa` 15, igual à do `categoria.js`, sem nenhuma categoria diferente;
- o `lote-1.md` gerado de novo com a relação da API saiu idêntico byte a byte;
- depois, troquei só a frase do cabeçalho que dizia "a categoria supõe `instantiates`; a Parada 7 confere".

**Para o lote 2:** as 8 linhas cheias do `@actor` só saem `correta` se a verdade disser `relacao: decora` (`portao.js:49`). A proposta vai dizer, com o fonte.

**A cópia apagada**, depois de listada (só `.studio/projects/polar-d2`, 266 arquivos, o run `20261210-054244`). O recorte original `77d5301b…` (266 arquivos) ficou igual antes e depois, e a `.studio` do repositório também (Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`) [verificado].

**Achado, sem ação:** das três `.studio` que a RD-230 manda a sessão de código apagar, a `%TEMP%\librarian-5e-vjBMmq` (a geração cortada, não usada) já não estava no `%TEMP%` no começo desta sessão: só a `librarian-5e-rtpiP9` e a `librarian-5e-08BJds` [verificado, a listagem do `%TEMP%`]. A sessão de código deve listar as que existem.

## 8. O lote 1 preenchido (14/12/2026)

**Como foi preenchido.** A pedido do usuário, a sessão escreveu `ok` e `fonte` nas duas colunas das 45 linhas da tabela de `lote-1.md`, sem mudar mais nada. Desfazendo só as duas colunas, o arquivo fica idêntico byte a byte à cópia de antes do preenchimento (`C:\Users\beatl\librarian-gabaritos\passo-05f\lote-1-confere.md`) [verificado]. Pela RD-155, `fonte` vai para a fixture como `usuário (14/12/2026, lote 1 do 5f; conferido no fonte)`: é a declaração do usuário de que conferiu no fonte.

**A conferência** [verificado]:
- **As duas colunas:** as 45 linhas têm as duas preenchidas.
- **O fonte obrigatório:** as 30 do E1 estão como `fonte`, nenhuma como `tabela`.
- **As correções:** nenhuma. As 45 estão `ok`, então nenhuma verdade ficou ambígua; vale a proposta de cada ficha.
- **A categoria pela conta do portão** (o `classify` do `portao.js` sobre a resposta da API, seção 7): `correta` 30 (E1) e `fora_certa` 15 (E6).
- **Os casos de atenção:** nenhum `link_falso` (RD-232) e nenhum artefato do recorte (a mesma categoria no recorte e no inteiro nas 45).
