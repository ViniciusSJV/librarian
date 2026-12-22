# Documentação do passo 5g, Parada 2: as atribuições de fora e a escrita

**Data:** 21/12/2026, sobre `a356b2a`. **Estado:** validada pelo usuário em 21/12/2026, com dois ajustes antes do commit (seção 11) e a linha nova nos READMEs.

Só documentação e uma medição fora do repositório. Nada mudou em `crates/`, `tools/`, nas fixtures, na linha de base nem na `.studio` original; nada foi instalado; o portão não rodou. Os scripts e as saídas novas estão em `C:\Users\beatl\librarian-gabaritos\documentacao-5g\` (`scripts\atribuicoes.py`, `atrib\`), registrados no `LEIAME.txt` e no `hashes.txt`.

Marcas: **[verificado]** foi lido no arquivo ou executado por mim; **[leitura]** é conclusão minha.

## Resumo

- **A medição da RD-253 deu zero.** Nenhum arquivo de produção atribui a um singleton de fora do módulo dele, no Polar inteiro, no recorte e no Healthchecks. Nenhum caso toca as 13 da previsão nem as 854 do recorte; por isso segui para a spec, como você mandou.
- **Escritos:**
  - a [spec-05g](../../plano/spec-05g-singletons.md), marcada "aguarda a validação do usuário";
  - as RD-249 a RD-261 no `decisoes.md`;
  - o `PLANO.md`, o `00-estado.md`, o `CLAUDE.md` e a nota da RD-251 na `spec-06`.
- **Os números de linha:**
  - corrigidos os da RD-249, como você aceitou;
  - nas RD-250 a RD-261, todos conferem com o código de hoje;
  - na Parada 1, uma faixa estava errada e foi corrigida (seção 4).
- **Os READMEs não foram mexidos.** A linha proposta está na seção 7, para você aprovar.

## 1. O ponto de partida [verificado]

Igual ao do fim da Parada 1:
- `main` em `a356b2a`;
- os quatro hashes da `.studio` original iguais (seção 8);
- só o `docs/reports/documentacao-5g/` não rastreado.

Ao reler a Parada 1, corrigi uma faixa nela (seção 4).

## 2. As atribuições ao singleton de fora do módulo (RD-253)

### 2.1 O método [verificado]

O `atribuicoes.py` lê cada `.py` do `git ls-files` da raiz com o `ast` do CPython 3.14.10. Acha os singletons limpos pela mesma definição do `singletons.py`, cujas linhas 1-461 ele reaproveita sem mudar.

**Conta três tipos:**
- **A, a troca do singleton:** `mod.nome = …`, `mod.nome += …`, `mod.nome: T = …`, `del mod.nome` e `setattr(mod, "nome", …)` com o texto literal, num arquivo que não é o do singleton.
  - `mod` pode chegar por qualquer import do projeto: no módulo ou na função, com ou sem `as`, `import a.b.c` e `a.b.c.nome`, seguindo até 3 reexportações.
  - Uma variável local com o nome do módulo o esconde.
- **B, a troca de um método no objeto:** `nome.m = …` ou `setattr(nome, "m", …)`, com `m` um método da classe ou de um ancestral do projeto.
- **C, só registro:** a atribuição a um atributo que não é método (`nome.estado = …`), que não troca o objeto.

**Produção** é pela marca de teste da RD-16: pastas `tests/`, `test_*.py`, `*_test.py`, `*_tests.py`, `conftest.py`.

**O controle:** um projeto sintético (`atrib\controle\`, com `git init` local) com as 10 formas. O medidor pega as 10:
- 6 trocas em produção, uma por forma de A;
- 2 trocas de método;
- 1 de estado;
- 1 troca num teste.

Não conta a troca feita por um parâmetro que esconde o módulo (`def h(svc): svc.service = None`). Na primeira rodada, a saída foi para o `devnull`, porque o código reaproveitado sobrescrevia o nome da variável de saída; corrigi e rodei de novo.

### 2.2 O resultado [verificado]

| Projeto | Singletons limpos | A em produção | B em produção | A ou B em teste | C |
|---|---:|---:|---:|---:|---:|
| Polar inteiro (2.444 `.py`) | 160 | **0** | **0** | 0 | 2, em teste |
| Recorte (parte do inteiro) | 10 definidos nas pastas dele | **0** | **0** | 0 | 0 |
| Healthchecks (657 `.py`) | 5 | **0** | **0** | 0 | 0 |

- **Os 2 do tipo C** estão em `tests/observability/observability/test_posthog_client_context.py:26` e `:30` (`posthog.client = client`, e depois `= original`, no singleton `posthog` de `polar/posthog.py`). Mudam um atributo de estado num teste, sem trocar o objeto nem um método.
- **Nenhum caso atinge um singleton das 13 da previsão** (`subscription`, `order`, `invoice`) **nem das 854 do recorte.** A spec seguiu.

### 2.3 O que o método não pega, e o que há disso em produção

**O método não pega:**
- `setattr` com o nome montado em execução;
- `globals()`, `vars()` e `__dict__`;
- `exec` e `eval`;
- `importlib` e `sys.modules[...]`;
- a troca por um objeto que recebeu o módulo como valor (`m = mod; m.nome = …`).

Para ver se algum deles toca um singleton, procurei as formas por texto nos arquivos de produção e li cada linha [verificado no fonte]:

- **Polar:**
  - 17 `setattr(`, todas num objeto local, num modelo ou em `self` (por exemplo, `polar/benefit/service.py:364`, `polar/kit/repository/base.py:229`, `polar/kit/versioning.py:463`). A de `polar/config.py:829` muda campos de configuração do próprio `Settings` (`settings = Settings()`, `:1049`), não um método.
  - 3 `importlib`: `polar/invoice/_renderer_bootstrap.py:4` e `:14-16` importam três módulos de renderização para carregar, sem atribuir nada; `packages/sdk/src/polar_sdk/integrations/asgi/__init__.py:3` e `:99` buscam uma função de fora (`vercel.functions`).
  - `globals()`, `exec(` e `sys.modules`: 0.
- **Healthchecks:** 2 `setattr(` em modelos (`hc/api/views.py:412`, `hc/front/views.py:600`), 2 `importlib` (`hc/api/models.py:12`, `hc/front/management/commands/render_docs.py:3`), e 0 nas outras formas.

**Nenhuma dessas linhas troca um singleton** [leitura, pela linha lida]. Fica como limite escrito na spec.

## 3. O que foi escrito

| Arquivo | O quê | O que validar |
|---|---|---|
| `docs/plano/spec-05g-singletons.md` (novo) | A spec do 5g, no formato da spec-05f2: o objetivo, as RD, o que muda (os fatos do módulo, a regra, a segunda ordem, o `module_not_read`, as marcas, os testes), o que não muda, os limites, as paradas, o critério de pronto, o portão e os riscos | o estado na `:3`; a guarda do "final" na `:46-50`; a tabela dos testes na `:70-92`; os limites na `:103-111`; as paradas na `:113-137` (o hash da previsão antes de rodar; parar antes do `--gravar-base`; a RD-232 em todas); a tabela das 13 na `:152-165`; as conferências na `:175-180` |
| `docs/plano/decisoes.md` | O título "RD-1 a RD-261" (`:1`); a linha do estado com as RD-249 a RD-261 (`:3`, no fim); as RD-249 a RD-261, antes de "Notas para as specs" (`:2929-3135`) | o texto de cada RD contra o seu; na RD-249, as linhas corrigidas (`:2938`) |
| `docs/plano/PLANO.md` | O cabeçalho com as RD até a 261 (`:5`); a linha do 5g refeita (`:35`); a linha nova do passo da RD-256, proposta 5h (`:36`); o 6 dependendo do passo da RD-256 (`:38`); o parágrafo dos singletons apontando a spec (`:44`); a linha dos agentes, com o Hiro, a ordem e a nota da RD-254 (`:83`) | `:35`: o link da spec, a (f) fora das propostas em aberto e a entrada "Do 5f2" marcada como tratada; `:36`: a linha nova, entre o 5g e o segundo projeto Rust, com o `from_session` como candidato; `:83`: o Hiro, o repositório, a ordem e a nota da RD-254 |
| `docs/plano/spec-06-ligacoes-guardadas.md` | A nota da RD-251 na Parada 1 (`:54`) e em "Riscos" (`:76`) | que só essas duas linhas mudaram |
| `docs/plano/00-estado.md` | "Decisões: 261" (`:8`); a entrada da documentação do 5g em "Onde estamos" (`:186-189`); "Próximo trabalho" e a ordem dos passos (`:193-198`); em "Para acompanhar": o "acervo" (`:201`), a (c) da RD-252 (`:202`), o porte do Polar apontando a RD-251 (`:204`), o item da RD-227 com a RD-257 (`:206`) e a nota das `@overload` (`:217`) | a ordem 5g → o passo da RD-256 → o segundo projeto Rust → 6 → 7 → 8; os quatro itens que você pediu |
| `CLAUDE.md` | O intervalo das RD (`:3`); a regra do "acervo" no vocabulário (`:29`) | o texto da `:29` |
| `README.md`, `README.pt-BR.md` | A linha do passo 5h na tabela dos passos, depois da do 5g (`README.md:168`, `README.pt-BR.md:171`), com o texto da segunda coluna que você deu | as duas linhas |
| `docs/reports/documentacao-5g/parada-1.md` | A faixa do `by_return` e a tabela por singleton da seção 3.2 corrigidas (seção 4) | só essas duas |
| `docs/reports/documentacao-5g/parada-2.md` (este) | | |

**O que escrevi além da lista do seu pedido** (diga se algo deve sair):
- **No `00-estado.md`:**
  - "Decisões: 261" (`:8`), para o número bater com o `decisoes.md`;
  - a entrada "Documentação do 5g" em "Onde estamos" (`:186-189`), como as documentações anteriores têm;
  - uma frase no item das `@overload` em "Para acompanhar" (`:217`), apontando o passo da RD-256.
- **No `PLANO.md`:** uma frase no parágrafo "Os singletons de serviço" (`:44`), apontando a spec.
- **A linha do segundo projeto Rust no `PLANO.md`** continua dependendo de "5f". A ordem nova (5g → o passo da RD-256 → o segundo projeto Rust) está no `00-estado.md`. Não mudei a dependência porque o segundo projeto Rust não precisa do 5g nem do passo da RD-256 [leitura].
- **Na spec:**
  - um teste para a herança múltipla (o método pela C3). A regra de hoje já usa a C3 (`crates/librarian-ingest/src/resolve.rs:1817-1820`), e a RD-253 pede que a ordem seja a do Python;
  - um teste de que a atribuição num arquivo de teste não tira o nome da regra (RD-254);
  - o tempo da carga entre os riscos.

## 4. As correções de números de linha [verificado]

| Onde | Estava | Ficou | Por quê |
|---|---|---|---|
| RD-249 (`decisoes.md:2938`) | `facts.rs:165-166`; `package.rs:125` | `crates/librarian-studio/src/facts.rs:143-144`; `crates/librarian-evidence/src/package.rs:98` | as frases do acervo mudaram de lugar desde o mapeamento; a correção você aceitou |
| Parada 1, seção 3.3 | `resolve.rs:1346-1389` | `resolve.rs:1346-1391` | o `by_return` termina na `:1391`; a 1389 é uma chave de dentro dele |
| Parada 1, seção 3.2, a tabela por singleton | "outros 22, de módulos fora do recorte: 142 (132 lacunas, 8 tracejadas, 2 acima do limite)" | uma linha do `receipt` (3 tracejadas → cheias) e "outros 21: 139 (132, 5, 2)" | o `receipt_service` é de uma pasta do recorte (`polar/receipt`); ver a seção 11 |

**Conferidas e sem mudança,** nas RD-250 a RD-261 e na spec:
- `resolve.rs:1188-1230`, `:1216-1218`, `:1234-1244`, `:1251-1265`, `:1496-1521`, `:1599-1612` (`:1611`), `:1742-1743`, `:1786-1792`, `:1817-1820`, `:2002`, `:2113-2131`, `:2650-2652`;
- `graph/v2.rs:513-514`, `:522`, `:525-527`, `:671-672`;
- `tradutor.rs:139`, `:263`;
- no Polar: `tests/fixtures/tinybird.py:30-33`, `:108-124`; `polar/integrations/tinybird/service.py:369`; `polar/subscription/service.py:813`, `:3719-3720`; `tests/order/test_service.py:3450`; `polar/kit/address.py:49`; `polar/order/service.py:2439-2470`; `polar/webhook/service.py:535-936`; `polar/order/amounts.py:70`; `polar/kit/repository/base.py:243-245`; `polar/order/tasks.py:411-412`; `polar/integrations/github_repository_benefit/service.py:165`; `polar/email/sender.py:246-251`.

**O `tools/precisao/lib.js:80-81` da RD-251** é o `loadGraph`. O limite de cerca de 512 MB não está escrito no arquivo: é o tamanho máximo de uma string do Node, e a `:81` lê o grafo inteiro como string (`readFileSync(…, 'utf8')`). A citação está certa e ficou como está.

## 5. A conferência do "acervo" (RD-249) [verificado]

Procurei "acervo" em tudo o que esta sessão escreveu: as linhas novas dos arquivos versionados, a spec e os dois relatórios.

- **No sentido da RD-249:** o `CLAUDE.md:29` e o `00-estado.md:201` (a regra e a diferença do código), e o texto das RD-249 e RD-250, que é o seu.
- **Nomeando o item congelado da RD-27** ("o léxico, a busca, o acervo, os agentes"): `spec-05g-singletons.md:101` e `parada-1.md`, seção 5.3; também a RD-250, no seu texto. É o nome da parte do código que cuida dos fatos, como no `CLAUDE.md` ("Congelado até o passo 8").
- **Citando o código entre aspas:** `parada-1.md`, seção 13 ("Each promotion in the acervo…"), o sentido do código, que a RD-249 escreve como limite.
- **Nenhum uso** chama de acervo os 26 fatos aprovados por agente, o visto ou a verdade das fixtures.

## 6. As conferências da spec

A spec diz, em todas as paradas:
- **RD-232:** `link_falso` é parada obrigatória;
- **RD-155:** nenhum selo de revisão muda;
- **RD-243, item 4:** a raiz de cada run num clone com o `.git` do projeto;
- **os quatro hashes** da `.studio` original.

## 7. Os READMEs

Com a sua aprovação, a linha do passo 5h entrou nos dois, entre a do 5g e a do segundo projeto Rust, com o texto da segunda coluna que você deu e a analogia proposta:

- `README.md:168`: `| 5h (proposed) | `TYPE_CHECKING` names and `@overload`: the target is what runs, never a name that only exists for the type checker or a stub without a body | Read the book, not the blurb on the back cover | planned |`
- `README.pt-BR.md:171`: `| 5h (proposta) | Os nomes de `TYPE_CHECKING` e as `@overload`: o alvo é o que roda, nunca um nome que só existe para o verificador de tipos nem uma assinatura sem corpo | Ler o livro, não a sinopse da contracapa | planejado |`

## 8. O que mudou e o que não mudou (RD-91) [verificado]

- **Em cada crate:** nada. Também nada em `tools/`, nas fixtures e na linha de base.
- **Os quatro hashes da `.studio` original no fim:**
  - `healthchecks` `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` (933 arquivos);
  - `raytracer` `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` (43);
  - `polar-d2` `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` (266);
  - `facts.jsonl` `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa`.
- **`git status`:**

  ```
   M CLAUDE.md
   M docs/plano/00-estado.md
   M docs/plano/PLANO.md
   M docs/plano/decisoes.md
   M docs/plano/spec-06-ligacoes-guardadas.md
  ?? docs/plano/spec-05g-singletons.md
  ?? docs/reports/documentacao-5g/
  ```

## 9. A mensagem de commit

```
docs: documentacao do passo 5g, os singletons de servico; RD-249 a RD-261

A spec do 5g, as RD-249 a RD-261, o PLANO com o passo do TYPE_CHECKING
e das overload (RD-256), o estado, o CLAUDE.md com a regra do acervo
(RD-249), a nota da RD-251 na spec-06 e a linha do passo 5h nos dois
READMEs. Relatorios em docs/reports/documentacao-5g/. Nada em crates/,
tools/, fixtures ou linha de base.
```

## 10. O que você valida

1. A medição da seção 2 (zero em produção) e o que ela não pega.
2. A spec, sobretudo a guarda do "final", a tabela dos testes, os limites e as paradas.
3. O texto das RD-249 a RD-261 contra o seu, e as correções da seção 4.
4. O que escrevi além da lista do pedido (seção 3, fim).
5. A linha nova dos READMEs (seção 7): entra ou não.
6. A mensagem de commit.

## 11. Os ajustes depois da validação (21/12/2026) [verificado]

**1. O singleton de um módulo fora das pastas analisadas** (spec, "Os limites que ficam"):
- **A conciliação:** a tabela por singleton da Parada 1 (seção 3.2) dizia "outros 22, de módulos fora do recorte", com 142 chamadas (132 + 8 + 2). As 3 tracejadas de diferença são do `receipt_service` (`receipt = ReceiptService()`, `polar/receipt/service.py`), que é de uma pasta do recorte (`polar/receipt`): `polar/order/service.py:861`, `:3520` e `polar/receipt/tasks.py:45`. As 3 viram linha cheia no recorte, com o mypy concordando, e já estavam entre as 854. Os singletons de fora do recorte são 21, com 139 chamadas (132 + 5 + 2). Os seis do recorte somam 864 chamadas: 854 viram linha cheia, e 10 ficam pela `@overload`. As contas: 864 + 139 = 1.003 e 1.003 − 854 = 149 = 139 + 10.
- **No inteiro, as mesmas 139 chamadas** (casadas pelo caminho e pelo byte de início em `cruza\inteiro.jsonl`): 135 viram linha cheia (130 hoje tracejadas e 5 acima do limite), com o mypy concordando nas 135. Ficam 4, as `webhook_service.send` (`polar/order/service.py:3367`; `polar/subscription/service.py:4503`, `:4879`, `:4898`), hoje acima do limite, porque o `send` tem `@overload` (RD-256). Nenhuma das 139 é do `email_sender` nem tem base de fora antes do método.
- A spec agora diz isso no lugar de "No inteiro, todas viram linha cheia", e a tabela da Parada 1 foi corrigida (seção 4).

**2. As aspas com barra:** no `decisoes.md`, nenhuma ocorrência de `\"` (`grep -c` deu 0). O mesmo nos outros arquivos desta sessão: o `PLANO.md`, o `00-estado.md`, as duas specs, o `CLAUDE.md` e os dois relatórios.

**3. Com o "validado":**
- a spec passou a "validada pelo usuário em 21/12/2026" (`spec-05g-singletons.md:3`), e o mesmo no `PLANO.md` (a linha do 5g) e no `00-estado.md` (`:187`, `:193`);
- a data do `00-estado.md` passou a 21/12/2026 (`:3`);
- o estado da Parada 1 passou a "avaliada" (`parada-1.md:3`).

**Os quatro hashes da `.studio` original, antes do commit:** `healthchecks` `cbf718d99cc6…` (933 arquivos), `raytracer` `44c30cc5b50d…` (43), `polar-d2` `77d5301bfc83…` (266), `facts.jsonl` `57a5546d7f89…`, iguais.

## 12. O push e o CI (21/12/2026) [verificado]

- **O push:** `c9cc009` em `main` (`a356b2a..c9cc009`), com a autorização do usuário.
- **O CI,** conferido pela API pública do GitHub em 21/12/2026: o workflow "Rust", run 127 (id `50859347092`), `completed`/`success`:
  - `test (ubuntu-latest)` (job `156976739320`): `completed`/`success`, às 17:36:35Z;
  - `test (windows-latest)` (job `156976739875`): `completed`/`success`, às 17:39:28Z.
- Esta seção fica para o próximo commit de documentação.
