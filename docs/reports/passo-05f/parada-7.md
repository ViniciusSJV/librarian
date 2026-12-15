# Passo 5f, Parada 7: a sessão de código

**Sessão de código, 15/12/2026** ([spec-05f](../../plano/spec-05f-verdade-do-polar.md), itens 6 a 8; RD-230, RD-233). Em duas partes: a **7a**, as correções da validação da Parada 6, sem tocar no portão; a **7b**, o Polar no portão. O fechamento entra numa seção própria.

# Parada 7a: as correções da validação

## 1. O que foi feito

| Item | O quê | Onde |
|---|---|---|
| A1 | A **RD-233**, com o texto do usuário; a contagem passou a RD-1 a RD-233 (hoje RD-234; seção 6) | `docs/plano/decisoes.md` (a seção "RD-233", antes de "Notas para as specs"; título e "Estado"), `docs/plano/PLANO.md:5` e `:33`, `docs/plano/00-estado.md:8`, `CLAUDE.md:3`, `docs/plano/spec-05f-verdade-do-polar.md:3` e `:18` |
| A2 | Os rótulos de fora das PL-103, 106 e 108 | `dados/notas-lote-5.json`, `lote-5.md` (seção 2 daqui) |
| A3 | A PL-192 no grupo G2a | `dados/notas-lote-4.json`, `lote-4.md:34`, `:635`, `:636`, `parada-6.md` (seção 3), e os dois geradores |
| A4 | O motivo das PL-110 e PL-112 no singular | `dados/monta-fixture.js:53`, `parada-6.md` (seção 3) |
| A5 | A fixture montada de novo | `tools/precisao/fixtures/amostra-polar.json` (seção 3 daqui) |
| A6 | O estado | `docs/plano/00-estado.md`; a nota em `parada-6.md`, seção 5 |

- **A RD-233:** as palavras são as do usuário; só acrescentei a formatação (o título, a lista e as crases nos nomes de código; sem elas, o `__call__` viraria negrito). **Depois da validação da 7a (15/12/2026):** no item 6, o "(A2)" deu lugar aos rótulos por extenso, a pedido do usuário.
- **As referências da RD-233 ao fonte do Polar e ao SQLAlchemy** foram abertas e batem: `polar/kit/address.py:47-55`, `polar/kit/repository/base.py:88`, `:123` e `:343`, `polar/organization/repository.py:141`, `tests/fixtures/database.py:198` e o `_AbstractLoad.options` em `sqlalchemy/orm/strategy_options.py:876-883` [verificado].

## 2. As correções na fonte da fixture

- **A2, como na PL-181:** a proposta do agente fica como estava; a correção vai na coluna "verdade" da tabela (`lote-5.md:22`, `:25`, `:27`), numa linha "CORREÇÃO DO USUÁRIO" na ficha (`lote-5.md:298`, `:380`, `:437`) e no campo `correcao` da nota. As três continuam `fonte`.
  - PL-103 e PL-108: `sqlalchemy: sql.base.Executable.options`. PL-106: `sqlalchemy: sql.dml.DMLWhereBase.where`.
  - Conferido também em execução no `venv-polar`: na ordem das classes do `Select`, só `sqlalchemy.sql.base.Executable` define `options`; na do `Update`, só `sqlalchemy.sql.dml.DMLWhereBase` define `where` [verificado].
  - As justificativas novas são redação do agente, a conferir: dizem qual classe define o corpo, com a linha (`sql/base.py:1553`, `sql/dml.py:1541`).
- **A3:** o grupo vem do `as47.json`, que não muda. A nota da PL-192 ganhou o campo `grupo_47: "G2a"`, e os dois geradores (`dados/monta-lote.js:27`, `dados/monta-fixture.js:73`) usam o grupo da nota quando há um. Sem isso, montar de novo traria o G2b de volta.
- **A4:** o texto do G2b depende do número de candidatas no inteiro: uma nas PL-110 e PL-112 ("há um homônimo errado"), duas na PL-176 ("há homônimos errados"). As PL-187 (6 no recorte) e PL-197 (2) também têm mais de uma: o plural delas está certo [verificado].
- **Os lotes 4 e 5 foram gerados de novo** pelo `monta-lote.js` e preenchidos pelo `preenche.js`. Antes de mexer, conferi que os geradores reproduzem os dois lotes do `a2a5a39` linha a linha, fora as colunas do usuário. O diff só tem as linhas citadas aqui [verificado].

## 3. A fixture contra a do `a2a5a39`

O `monta-fixture.js` deu 0 falhas e gravou. O diff tem 9 linhas, todas esperadas [verificado]:

| Chamada | Campo | Antes | Depois |
|---|---|---|---|
| PL-103 | `verdade.externo` | `sqlalchemy: Select.options` | `sqlalchemy: sql.base.Executable.options` |
| PL-103 | `justificativa` | "…; options é do SQLAlchemy. …" | "…; o options é definido em Executable (sqlalchemy/sql/base.py:1553, no venv-polar), e o Select o herda. …" |
| PL-106 | `verdade.externo` | `sqlalchemy: Update.where` | `sqlalchemy: sql.dml.DMLWhereBase.where` |
| PL-106 | `justificativa` | "…; where é do Update do SQLAlchemy. …" | "…, e devolve um Update; o where é definido em DMLWhereBase (sqlalchemy/sql/dml.py:1541, no venv-polar), e o Update o herda. …" |
| PL-108 | `verdade.externo` e `justificativa` | como a PL-103 | como a PL-103 |
| PL-110, PL-112 | `artefato_do_recorte.motivo` | "há homônimos errados" | "há um homônimo errado" |
| PL-192 | `artefato_do_recorte.grupo` | `G2b` | `G2a` |

**As contagens não mudaram** [verificado]: 183 `fonte` e 18 `tabela`; 21 artefatos; nas 180, `correta` 43, `fora_certa` 43, `ambigua` 26, `candidatos_falsos` 33, `sem_candidato` 35, `link_falso` 0. As 201 `occKey` são distintas, sem colisão. As corrigidas pelo usuário passaram de 2 a 5.

## 4. As conferências

- **O CI do `a2a5a39`** (run `49598419290`): os jobs `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`, pela API pública [verificado].
- **A `.studio` original** não foi tocada: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…` [verificado].
- **O portão não mudou nem rodou** nesta parte. Nada em `crates/` mudou (RD-91: nenhum crate).
- **Nada em `%TEMP%` foi apagado.** O resumo do `monta-fixture.js` está em `C:\Users\beatl\librarian-gabaritos\passo-05f\parada-7a-resumo.json` (anotado no `LEIAME.txt`).

## 5. O que você valida

- **`docs/plano/decisoes.md`, seção "RD-233":** o texto é o seu.
- **`lote-5.md:298`, `:380`, `:437`:** as três linhas "CORREÇÃO DO USUÁRIO", com a redação das justificativas.
- **`lote-4.md:34`, `:635`, `:636`** e **`parada-6.md`, seção 3:** PL-192 em G2a; PL-110 e PL-112 com "um homônimo errado".
- **A fixture:** o diff da seção 3.
- **`docs/plano/00-estado.md`:** a linha "Passo 5f (15/12/2026)" e o "Próximo trabalho".

## 6. A validação da 7a e as mudanças pedidas (15/12/2026)

**A Parada 7a foi validada pelo usuário**, com estas mudanças, feitas antes da 7b:

1. **RD-233, item 6:** os rótulos das PL-103, 106 e 108 por extenso.
2. **PL-106:** a "pergunta que decide" (`lote-5.md:378`, `dados/notas-lote-5.json`) dizia que o `where` é do `Update`, contra a correção; agora diz que é definido em `DMLWhereBase`. A proposta antiga fica como estava. A fixture foi montada de novo e saiu idêntica byte a byte [verificado].
3. **RD-234:** a estimativa da população do Polar sem o E10 e o E11, no `decisoes.md`, na spec-05f (item 6), no `00-estado.md` e numa nota no `parada-6.md`, seção 7. A contagem passou a RD-1 a RD-234.

# Parada 7b: o Polar no portão

**As seções 7 a 12 são da primeira rodada, parada por um achado que a spec não previu (seção 8); as seções 13 a 17, da segunda, depois da decisão do usuário (RD-236): APROVADO; a seção 18, da conferência do run novo; a 19 em diante, o fechamento.** Na primeira, a medição do Polar bateu inteira com a previsão, mas o portão saiu **REPROVADO** (código 1) por um motivo só: o `verify-graph` do run de referência do Polar sai com o código 2. A linha de base ainda não foi gravada.

## 7. O que foi feito

- **B1, o backup** [verificado]: a `.studio` original inteira em `C:\Users\beatl\librarian-backups\2026-12-15\studio\` (978 arquivos, com `LEIAME.txt`), feito antes de qualquer mudança. Os três hashes, antes e no backup: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`.
- **B2, a chave `polar-d2`** [verificado]: copiada para `.studio/projects/polar-d2/`, com o `project.json`, o `origin.json` e o run `20261210-054244`. São 266 arquivos, hash `77d5301b…`, iguais aos da origem. O `HEAD` do clone é `d15f7e7`, sem mudança. Os outros hashes não mudaram. O `verify-graph` confere o grafo, com o código 2 (seção 8).
- **B3, o terceiro projeto** (`tools/precisao/lib.js:8`, `tools/precisao/portao.js`):
  - o nome interno é `polar`, que casa com a fixture `amostra-polar.json`;
  - a população inteira é medida, e o quarto hash é conferido a cada rodada, como os outros;
  - os 21 artefatos saem das contagens e da regra, e vão para uma tabela própria, com a categoria de agora ao lado da marca. Se a regra mudar e uma categoria sair da marca, a tabela diz **MUDOU**;
  - o relatório avisa quando a linha de base não tem um projeto, e a regra do portão diz "em qualquer dos projetos".
- **B4, a estimativa** (RD-234): os estratos E1 a E9; o E10 e o E11 fora, com o porquê no relatório.
  - Os tamanhos são os do sorteio (`docs/reports/passo-05e/dados/amostra-5f.json`, campo `populacao`), fixos no `portao.js`. Eles contam **todas** as chamadas do recorte (17.136, com testes e nomes simples), e não a população `obj.metodo()` do portão (2.501). O relatório diz isso.
  - Se o grafo deixar de ter as 17.136 chamadas, o portão não estima e diz por quê.
  - A tabela da estimativa ganhou a coluna "Fora certa", para os três projetos: sem ela, sumia o maior grupo do Polar.
- **B8** [verificado]: `cargo test --workspace --locked` com saída 0: 570 passam, 0 falham, 1 ignorado.
- **`CLAUDE.md:44`** passou a `184761be…` (245 arquivos). O resto da B7 (a linha do portão e o `README.md`) espera a rodada final.

## 8. O achado: o `verify-graph` sai 2 no Polar

- **O que acontece** [verificado]: o `verify-graph` imprime `Graph matches verified snapshots` e sai com 2. O portão trata qualquer código diferente de 0 como falha (`tools/precisao/portao.js`, o `execFileSync` do `verify-graph`).
- **A causa** [verificado]: `crates/librarian-ingest/src/cli.rs:48` devolve 2 quando o grafo confere e a edição tem diagnósticos (`cli.rs:1`: "exit code 2 reports diagnostics or current divergence"). Um grafo que não confere é erro, com o código 1 (`bin/librarian_ingest.rs:7`). O recorte tem 7 diagnósticos, todos `python_parse_error`: os 7 arquivos da RD-227. O Healthchecks e o ray tracer não têm nenhum, e por isso nunca apareceu.
- **Não é defeito da cópia nem da medição:** o grafo confere, os arquivos do run antigo não mudaram durante a rodada e o grafo novo é igual ao de referência.
- **As opções:**
  - **(a), a que recomendo:** o portão aceita o código 2 só quando a saída diz que o grafo confere, e escreve no relatório quantos arquivos não foram lidos e quais. O código 1, outro código ou outra saída continuam reprovando. É mudança só no `tools/precisao/`.
  - **(b)** o `verify-graph` sai 0: muda `crates/`, as fontes do portão e o sentido do código 2 para os outros comandos. Fora deste passo.
  - **(c)** não conferir a edição do Polar: perde a conferência da edição antiga.

## 9. A rodada (contra a linha de base de hoje)

Fontes `184761be…` (245 arquivos). Relatório em `C:\Users\beatl\librarian-gabaritos\passo-05f\portao-7b\` [tudo verificado].

| Conferência | Esperado | Saiu |
|---|---|---|
| Healthchecks e ray tracer | nenhuma mudança de categoria | nenhuma |
| `link_falso` | 0 nos três | 0 nos três |
| Ocorrência não encontrada no Polar | 0 | 0 |
| `occKey` do Polar | 201, sem colisão | 201 distintas, 0 colisões, 0 sem identidade |
| Invariante do `used_by` no Polar | 0 exceções | 0 (6.637 símbolos, 3.770 ligações nas duas direções) |
| Artefatos | 21, iguais à marca | 21, todos iguais |
| A `.studio` original | inalterada | inalterada, com o quarto hash `77d5301b…` |
| `verify-graph` do run antigo do Polar | passa | **código 2** (seção 8) |

**As contagens do Polar**, iguais às da seção 3 também estrato a estrato:

| | Contam | `correta` | `fora_certa` | `ambigua` | `candidatos_falsos` | `sem_candidato` | `link_falso` |
|---|---:|---:|---:|---:|---:|---:|---:|
| Previsto (A5) | 180 | 43 | 43 | 26 | 33 | 35 | 0 |
| O portão | 180 | 43 | 43 | 26 | 33 | 35 | 0 |

**A estimativa do Polar** (é estimativa, não contagem; E1 a E9, 13.671 das 17.136 chamadas): `correta` ~3.131, `fora_certa` ~5.452, `ambigua` ~1.027, `candidatos_falsos` ~735, `sem_candidato` ~3.326, `link_falso` ~0. Um limite: no E4, no E5 e no E9, a proporção é só das chamadas que contam (17 de 20, 21 de 25 e 9 de 10).

**B6, o tempo:** 943 s (15 min 43 s), com a compilação, perto dos 15 min previstos. O Healthchecks levou cerca de 5 min, o ray tracer, 26 s, e o Polar, 9 min 44 s.

## 10. O diff que a gravação faria na linha de base (sem gravar)

A candidata está em `C:\Users\beatl\librarian-gabaritos\passo-05f\linha-de-base-candidata.json`. Ela ainda leva o erro da seção 8, e por isso **não é a que deve ser gravada**; a final sai da rodada depois da sua decisão. Fora esse campo, o diff é:

- **Entra** `projetos.polar` (as 180 chamadas, os 21 artefatos à parte, a população, a estimativa, o `used_by` e as ocorrências), a edição `polar-d2/20261210-054244` e o hash do `polar-d2`.
- **Healthchecks e ray tracer:** nenhuma categoria, nenhum uso e nenhum fato mudam. Mudam os ids dos runs e, no Healthchecks, a população: 13 chamadas passam de `no_candidate_in_project` a `out_of_project` (1.101 para 1.088; 213 para 226), e a estimativa acompanha (`sem_candidato` ~1.022 para ~1.010; `fora_certa` ~92 para ~91).
- **Essas 13 vêm do passo 5e, não deste:** a linha de base de hoje é a do 5d, e o 5e não a regravou. Comparei com a rodada final do portão do 5e (mesmas fontes): os resultados do Healthchecks e do ray tracer, os níveis e os fatos são idênticos, menos o id do run.

## 11. As `.studio` de `%TEMP%` a apagar no fechamento (B9; nada apagado)

| Pasta | O quê | Tamanho |
|---|---|---|
| `C:\Users\beatl\AppData\Local\Temp\librarian-5e-rtpiP9` | o recorte | 266 arquivos, 0,24 GB |
| `C:\Users\beatl\AppData\Local\Temp\librarian-5e-08BJds` | o Polar inteiro | 2.176 arquivos, 2,00 GB |

A `librarian-5e-vjBMmq` já não existe. As outras `librarian-*` de `%TEMP%` (`librarian-copies`, `librarian-telas-JpjYVa`, `librarian-telas-YBiKP2`) não são do 5f e ficam.

## 12. O que falta

Com a sua decisão da seção 8: ajustar o portão, rodá-lo de novo (cerca de 16 min), completar a B7 e parar outra vez, antes de `--gravar-base`. Nenhum crate mudou (RD-91).

## 13. A decisão (RD-236) e o teste do caso perigoso

O usuário decidiu a opção (a), mais apertada: o código 2 passa só no Polar, e só com exatamente os 7 diagnósticos conhecidos. A RD-236 e a RD-235 (a limpeza de disco) entram no `decisoes.md` no fechamento, com a contagem RD-1 a RD-236.

- **A lista:** `tools/precisao/diagnosticos-conhecidos.json`, os 7 arquivos da RD-227, por tipo e caminho.
- **A conferência:** `verifyGraph` (`tools/precisao/lib.js`). O Healthchecks e o ray tracer continuam exigindo o código 0.
- **O relatório do portão** lista os 7.

**O teste** [verificado]: o comando inteiro, em duas cópias do portão iguais à do repositório menos a lista. As duas saíram com o código 1, e só por isto:

Os 7 menos um (sem o `polar/worker/_sqlalchemy.py`):

```text
**REPROVADO**

- edition antiga alterada ou não verificada: polar-d2/20261210-054244 (verify-graph: o grafo confere, código 2; diagnósticos fora da lista conhecida (RD-236): a mais: python_parse_error polar/worker/_sqlalchemy.py)
```

Os 7 mais um falso (o `polar/auth/service.py`):

```text
**REPROVADO**

- edition antiga alterada ou não verificada: polar-d2/20261210-054244 (verify-graph: o grafo confere, código 2; diagnósticos fora da lista conhecida (RD-236): a menos: python_parse_error polar/auth/service.py)
```

"A mais" e "a menos" são da edição em relação à lista. As medidas das duas rodadas são iguais às da boa. Chamando só a função, também reprovam: outro tipo de diagnóstico num dos 7, o Polar sem lista, e o Healthchecks com uma lista [verificado].

**Um limite, para você decidir** (decidido depois: o run novo também reprova; seção 18): a conferência é da edição de referência, que está guardada e não muda. Um arquivo que o código novo deixasse de ler apareceria no **run novo**, não nela. Hoje o portão compara também o run novo dos três projetos com a lista, mas **só registra** no relatório, porque a RD-236 não fala dele.
- **Recomendo que o run novo também reprove:** é ele que pega o arquivo novo não lido, que é o motivo da decisão.
- **O outro lado do limite:** quando o parser do Ruff entrar, o run novo terá 0 diagnósticos, e a edição guardada continuará com os 7. A lista não serve para os dois; esse passo terá de trocar o run de referência ou separar as listas.

## 14. A segunda rodada: APROVADO

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json`, fontes `184761be…` (245 arquivos), saída 0, em 898 s. Relatório em `C:\Users\beatl\librarian-gabaritos\passo-05f\portao-7b-2\` [tudo verificado].

- **Healthchecks e ray tracer:** nenhuma mudança de categoria.
- **Polar:** `correta` 43, `fora_certa` 43, `ambigua` 26, `candidatos_falsos` 33, `sem_candidato` 35, `link_falso` 0, como na A5, também por estrato. Os 21 artefatos iguais à marca; as 201 ocorrências encontradas, sem colisão; a invariante do `used_by` com 0 exceções.
- **As edições antigas:** as três conferem, a do Polar com os 7 diagnósticos listados.
- **A `.studio` original** inalterada: `cbf718d99cc6…`, `44c30cc5b50d…`, `77d5301b…`; o `facts.jsonl`, `57a5546d…`.
- **O tempo:** 898 s nesta, 943 s na primeira.

## 15. As 13 chamadas do Healthchecks que passam de lacuna a "para fora"

**Todas vêm da RD-202**, o "pacote de fora com o nome de uma pasta do projeto". A R1 e a R2 (RD-201) não mudam nada no Healthchecks (`docs/reports/passo-05e/parada-1.md:73`).

Antes do 5e, o `import signal` da biblioteca padrão caía em `hc/integrations/signal/`, por ser a única fonte que termina assim; como o método não estava lá, saía lacuna. Desde o 5e, esse recurso só vale para uma raiz do projeto ou o layout `src/` (`crates/librarian-ingest/src/resolve.rs:1557-1573`), e a chamada sai "para fora", pelo import.

| Onde | Chamada | O import | O que o confundia |
|---|---|---|---|
| `hc/api/management/commands/sendalerts.py:180` | `signal.Signals(signum)` | `:4` | `hc/integrations/signal/` |
| `hc/api/management/commands/sendalerts.py:197` | `signal.signal(signal.SIGTERM, …)` | `:4` | idem |
| `hc/api/management/commands/sendalerts.py:198` | `signal.signal(signal.SIGINT, …)` | `:4` | idem |
| `hc/api/management/commands/sendreports.py:96` | `signal.Signals(signum)` | `:3` | idem |
| `hc/api/management/commands/sendreports.py:106` | `signal.signal(signal.SIGTERM, …)` | `:3` | idem |
| `hc/api/management/commands/sendreports.py:107` | `signal.signal(signal.SIGINT, …)` | `:3` | idem |
| `hc/api/management/commands/smtpd.py:143` | `signal.Signals(signum)` | `:6` | idem |
| `hc/api/management/commands/smtpd.py:147` | `signal.signal(signal.SIGINT, …)` | `:6` | idem |
| `hc/api/management/commands/smtpd.py:148` | `signal.signal(signal.SIGTERM, …)` | `:6` | idem |
| `hc/api/management/commands/smtpd.py:77` | `email.message_from_bytes(…)` | `:3` | `hc/integrations/email/` |
| `hc/front/views.py:786` | `email.message_from_bytes(…)` | `:3` | idem |
| `hc/integrations/email/transport.py:58` | `email.message_from_bytes(…)` | `:3` | idem |
| `hc/integrations/apprise/transport.py:21` | `apprise.Apprise()` | `:9` | `hc/integrations/apprise/` |

- **Como achei** [verificado]: comparei as duas medições do 5e sobre a edição de referência, antes e depois da mudança (`passo-05e\med\hco-hoje.jsonl` e `passo-05e\final3\hco.jsonl`), e cruzei com a população do portão (`pool`, `lib.js`).
- **São 13 das 15** que o 5e listou (`docs/reports/passo-05e/parada-1.md`, seção 3.1). As outras 2 são de nome simples e não entram na população `obj.metodo()`: `hc/lib/html.py:76` (`unescape`) e `hc/api/views.py:900` (`message_from_bytes`).
- **As 13 estão certas:** os três módulos são importados de fora, pelo nome inteiro [verificado nos imports].

## 16. O diff que `--gravar-base` faria

A candidata é `C:\Users\beatl\librarian-gabaritos\passo-05f\linha-de-base-candidata-2.json`: 2.183 linhas a mais e 8 a menos. Contra a linha de base de hoje [verificado]:

| Campo | Hoje | Depois |
|---|---|---|
| `projetos.polar` | não existe | 180 chamadas, 21 artefatos à parte, a população (2.501), a estimativa, o `used_by`, as ocorrências |
| `editions` | 2 | 3: entra `polar-d2/20261210-054244`, conferida, com os 7 diagnósticos |
| `studio_original` | 2 hashes | 3: entra o `polar-d2`, `77d5301b…` |
| `run_novo` do Healthchecks e do ray tracer | do 5d | os desta rodada |
| População do Healthchecks: `out_of_project` | 213 | 226 (as 13 da seção 15) |
| População do Healthchecks: `no_candidate_in_project` | 1.101 | 1.088 |
| Estimativa do Healthchecks: `sem_candidato` | ~1.022 | ~1.010 |
| Estimativa do Healthchecks: `fora_certa` | ~92 | ~91 |

Nada mais muda: nenhuma categoria, uso, nível ou fato.

A `fora_certa` estimada do Healthchecks cai 1, mesmo com mais 13 chamadas certas. É o efeito que o `tools/precisao/README.md` descreve: o estrato "para fora" não tem chamada sorteada e fica sem peso.

## 17. O que você valida, e o que falta

- **Para validar:** as duas saídas da seção 13; o diff da seção 16; o `tools/precisao/README.md` ("Os três projetos"); no `CLAUDE.md`, as linhas do portão e dos testes; no relatório do portão, as tabelas do Polar.
- **Para decidir:** se o run novo também reprova (seção 13).
- **No fechamento, com a sua aprovação:** `--gravar-base`; o portão de novo contra a linha de base nova; a RD-235, a RD-236 e a contagem; a linha da `linha-de-base.json` no README; o `00-estado.md`; a proposta da mensagem do commit.

Nada foi apagado em `%TEMP%`. Nenhum crate mudou (RD-91).

## 18. O run novo também reprova (RD-236 completa)

**A decisão do usuário:** a lista dos 7 vale para a edição guardada e para o run novo de cada rodada.

- **No código:** `newRunDiagnostics` (`tools/precisao/lib.js`) compara o run novo com a lista, e o `gate()` (`tools/precisao/portao.js`) reprova se houver diferença. No Healthchecks e no ray tracer, que não têm lista, qualquer diagnóstico no run novo reprova.
- **O teste, sem a rodada inteira:** [dados/testa-run-novo.js](dados/testa-run-novo.js), em menos de 2 min.

**Por que ele exercita o mesmo código do portão:**

| Parte | No portão | No teste |
|---|---|---|
| O run novo | o studio sobre uma cópia da `.studio` e o `/api/generate` | o mesmo (`L.withStudio`), só com o Polar |
| A conferência do run novo | `L.newRunDiagnostics` | a mesma função |
| A edição guardada | `L.verifyGraph`, com a lista do repositório | a mesma função e a mesma lista |
| A decisão | `gate()` do `portao.js` | a mesma função, importada do `portao.js` |
| A população, a amostra e o `used_by` | medidos | **não medidos:** vêm do `resultado.json` de uma rodada aprovada |

Para isso o `portao.js` passou a exportar o `gate()` quando é importado; como comando, ele roda igual.

**As saídas** [verificado]. Em todos os casos a edição guardada passa, e a única reprovação é a do run novo:

A lista menos um (sem o `polar/worker/_sqlalchemy.py`):

```text
**REPROVADO**

- Python (Polar, recorte): diagnósticos do run novo fora da lista conhecida (RD-236): a mais: python_parse_error polar/worker/_sqlalchemy.py
```

A lista mais um falso (o `polar/auth/service.py`):

```text
**REPROVADO**

- Python (Polar, recorte): diagnósticos do run novo fora da lista conhecida (RD-236): a menos: python_parse_error polar/auth/service.py
```

**Dois casos a mais**, com a lista intacta e o fonte mudado numa cópia do clone (o clone não foi tocado):
- **um arquivo deixa de ser lido** (um `except A, B:` no fim do `polar/kit/utils.py`): reprova, "a mais: python_parse_error polar/kit/utils.py";
- **um dos 7 passa a ser lido** (o `polar/kit/http.py` com parênteses no `except`): reprova, "a menos: python_parse_error polar/kit/http.py".

Com a lista do repositório e o fonte sem mudança, aprova.

# Fechamento

## 19. A linha de base gravada, e o portão contra ela

1. **A rodada que grava** (887 s) [verificado]: APROVADO contra a linha de base do 5d. Gravei primeiro fora do repositório, com `--gravar-base`, e comparei com a candidata da seção 16: fora os ids dos três runs, **nenhuma diferença**. Só então copiei para `tools/precisao/linha-de-base.json` (sha256 `295c21d7…`).
2. **O portão de novo, contra a linha de base nova** (907 s; `--fontes 184761be…`) [verificado]: saída 0, **APROVADO**, nenhuma chamada mudou de categoria nos três projetos.

| | Contam | `correta` | `fora_certa` | `ambigua` | `candidatos_falsos` | `sem_candidato` | `link_falso` |
|---|---:|---:|---:|---:|---:|---:|---:|
| Healthchecks | 171 | 87 | 19 | 17 | 15 | 33 | 0 |
| Ray tracer | 70 | 52 | 5 | 2 | 1 | 10 | 0 |
| Polar | 180 | 43 | 43 | 26 | 33 | 35 | 0 |

3. **O teste do run novo, de novo**, com a linha de base nova: os 5 casos como esperado [verificado].
4. **A `.studio` original** depois de tudo [verificado]: Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `facts.jsonl` `57a5546d…`, iguais aos de antes; o quarto, `polar-d2`, `77d5301b…` (266).
5. **As fontes** continuam `184761be…` (245 arquivos): nada em `crates/` mudou (RD-91). O `cargo test` da seção 7 (570 passam) vale para elas; não o repeti.

A única mudança de código entre as duas rodadas foi a constante `STRATA` de lugar no `portao.js`, para o `classify` continuar na linha 74, que a RD-233 cita. A segunda rodada já mediu a versão final.

Os relatórios estão em `C:\Users\beatl\librarian-gabaritos\passo-05f\` (`portao-gravar\`, `portao-final\`, `testa-run-novo-final.txt`).

## 20. Os documentos

- **`decisoes.md`:** a RD-235 e a RD-236 completa; a contagem RD-1 a RD-236 também no `PLANO.md`, no `00-estado.md` e no `CLAUDE.md:3`.
- **`00-estado.md`:** o 5f com a linha de base gravada, faltando o commit, o push e o CI; o "Próximo trabalho" com a limpeza de disco (RD-235) entre o 5f e o 5g; os "Dados fora do Git" com o backup e as rodadas. O commit e o run do CI entram depois.
- **`tools/precisao/README.md`** e as linhas do portão e dos testes do `CLAUDE.md`.

## 21. A proposta de mensagem do commit

```text
passo 5f: o Polar como terceiro projeto do portao, linha de base regravada, correcoes da parada 6; RD-233 a RD-236
```

## 22. O que falta, só quando o usuário pedir

1. O commit (com a mensagem validada).
2. O push, e o CI verde nos dois jobs, pela API pública.
3. Só com o CI verde: listar de novo e apagar `librarian-5e-rtpiP9` (0,24 GB) e `librarian-5e-08BJds` (2,00 GB) de `%TEMP%`.
4. O `00-estado.md` com o commit e o run. Como só existem depois do push, isso pede um segundo commit, de documentação.

Nada foi commitado, enviado nem apagado.
