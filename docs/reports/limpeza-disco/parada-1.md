# Limpeza de disco (RD-235), Parada 1: o inventário

15/12/2026, sobre `b62cd1f`. Só leitura: nada foi apagado, movido, renomeado nem instalado. O único arquivo criado no repositório é este.

**Resumo**

- **Livre no disco agora: 541,98 GB.**
- **A lista proposta (itens 1 a 9) libera 23,97 GB**, quase tudo do `target/` (22,59 GB). Previsto depois: **565,95 GB livres**.
- Parte volta: o `cargo build`, o `cargo test` e o portão da Parada 2 refazem pelo menos 5,3 GB do `target/` (seção 7).
- **Outros 3,83 GB esperam a sua decisão** (itens 10 a 25, com a minha sugestão de apagar), e ficam fora da lista até você incluí-los.
- **Um risco achado:** o run do Polar que o portão lê (`polar-d2`) não está em nenhum backup (seção 8, pergunta 1).

## 1. Como medi

- **Tamanhos** [verificado]: soma dos bytes dos arquivos, em GB de 2^30 bytes, a mesma unidade do espaço livre. O cargo grava alguns arquivos com dois nomes (hard links); a coluna "GB" já desconta isso, porque é o que o disco devolve.
- **Quem aponta** [verificado]: `git grep` no repositório inteiro, pelo caminho completo e pela forma curta (`passo-05e\final3`).
- **O que o grep não pega:** caminhos montados em código, variáveis de ambiente e pastas criadas com `mkdtemp`. Conferi à mão:
  - as variáveis `LIBRARIAN_COPIES`, `LIBRARIAN_ROOT`, `GABARITO_HC` e `CARGO_TARGET_DIR` estão vazias no meu terminal;
  - o `mkdtemp` aparece em `tools/precisao/lib.js:74`, `portao.js:558` e `telas.js:41`, e sempre cria uma pasta nova: nenhum lê uma pasta antiga;
  - os testes do `crates/` usam `std::env::temp_dir()` com o número do processo, também sempre pastas novas.
- Não conferi programas de fora do repositório que apontem para estas pastas.

## 2. O que o portão lê

Verificado em `tools/precisao/portao.js` e `lib.js`. Nada disto está na lista de apagar.

| O que | Onde | Prova |
|---|---|---|
| A `.studio` original (copiada para o `%TEMP%` a cada rodada) | `.studio/projects/` `healthchecks`, `raytracer`, `polar-d2` | `lib.js:8`, `:73-77`; `portao.js:564-576` |
| Os fontes do Healthchecks | `C:\Users\beatl\Documents\Projetos\pilotos\healthchecks` (`6c05a7a`, sem mudanças) | o `root` do `project.json` e do `run.json` |
| Os fontes do ray tracer | `C:\Users\beatl\Documents\Projetos\renderer` (`e38254b`, sem mudanças) | o mesmo |
| Os fontes do Polar | `C:\Users\beatl\librarian-gabaritos\polar\server` (`d15f7e7`, sem mudanças) | o mesmo |
| As fixtures, os sintéticos, a linha de base e os diagnósticos conhecidos | `tools/precisao/` (no Git) | `portao.js:15`, `:146`, `:579`, `:606` |
| Os binários | `target/release`, **compilados de novo antes de medir** | `portao.js:547`; `lib.js:195-203` |

Hashes de agora, iguais aos esperados [verificado]:

| | Arquivos | Hash |
|---|---|---|
| `healthchecks` | 933 | `cbf718d99cc6…` |
| `raytracer` | 43 | `44c30cc5b50d…` |
| `polar-d2` | 266 | `77d5301bfc83…` |
| `facts.jsonl` | | `57a5546d7f89…` |

## 3. Inventário: o repositório

O Git ignora três pastas (`git status --ignored` e `git clean -ndX` dão a mesma lista). O resto está no Git e fica.

| Caminho | GB | O que é | Quem aponta | Volta sozinha? | Recomendação |
|---|---|---|---|---|---|
| `target/` | **22,59** | A compilação do cargo. `debug/deps` (14,1) e `debug/incremental` (8,9) acumulam versões velhas (tamanhos com os links) | `portao.js:547`, `lib.js:198`, as baterias e o `gabarito.js`: todos compilam antes | Sim | **Apagar (1)** |
| `.studio/` | 0,40 | A original | o portão; `CLAUDE.md:48` | Não | Fica |
| `tools/precisao/node_modules/` | 0,01 | O `playwright-core` das baterias de tela | `lib.js:298-301`, `telas.js:37` | Sim, com `npm ci` | Fica: pequena e em uso |

## 4. Inventário: `librarian-backups`

| Caminho | GB | O que é | Quem aponta | Volta sozinha? | Recomendação |
|---|---|---|---|---|---|
| `2026-12-15\studio` | 0,18 | **O backup mais recente.** Healthchecks, ray tracer e `facts.jsonl` com hashes iguais aos da original. Não tem o `polar-d2` | `00-estado.md:211` | Não | Fica |
| `2026-12-03\studio-antes-marcas` | 0,18 | A `.studio` de antes das marcas do 5a | `00-estado.md:202`; relatório do 5a | Não | Você decide (10) |
| `2026-12-02\studio-chaves-antigas` | 0,18 | As chaves antigas. **Hashes iguais aos de `2026-11-30\studio`** | `00-estado.md:200`, `:203`; relatórios | Não | Você decide (25) |
| `2026-11-30\studio` | 0,18 | O backup do passo 0 | `00-estado.md:203`, `:213`; relatórios | Não | Você decide (26) |
| `2026-11-30\librarian-gabaritos` | 0,86 | Cópia do gabarito do 2.4e. **As 8 pastas são idênticas às vivas** (`diff -rq`) | `00-estado.md:213`; `passo-00/parada-1.md:182` | Em parte | Fica, menos as 3 de compilação (24) |

## 5. Inventário: `librarian-gabaritos`

**Serve a um passo futuro ou é regra fixa: fica**

| Caminho | GB | O que é | Por que fica |
|---|---|---|---|
| `polar` | 0,09 | O clone `d15f7e7` | O portão e o 5g |
| `venv-polar` | 0,42 | O ambiente do mypy do Polar | O 5g (RD-235) |
| `venv-hc` | 0,14 | O ambiente do Healthchecks | O comando do gabarito pede `--venv` (`gabarito.js:39-40`; `CLAUDE.md:49`). Volta com `uv`, com versões a conferir |
| `passo-05e\final3` | 0,19 | O medidor sobre o código de hoje, no recorte e no Polar inteiro | O "antes" do 5g, que mede também no inteiro (RD-221, RD-229) [leitura minha] |
| `passo-05e\tipos`, menos o cache | 0,09 | O mypy sobre o Polar inteiro | A régua do 5g [leitura minha] |
| `passo-05e\scripts`, `cmp`, `librarian-ws`, `orig-copia` e os logs | 0,03 | O medidor, as comparações e a edição do workspace do Librarian | O 5g; as 48 "para fora" do segundo projeto Rust (RD-214) [leitura minha] |
| `documentacao-5f` | 0,00 | A estimativa dos singletons e os arquivos não lidos | O 5g e a medição do leitor (RD-229, RD-237) |
| `documentacao-5e`, menos `med` | 0,00 | Scripts, protótipo e análises | Tem `LEIAME.txt`; pequena |
| `passo-05f` | 0,01 | Os lotes, as fichas e as linhas de base | A verdade validada |
| `saida` | 0,06 | O gabarito do 2.4e | A verdade validada |
| `passo-00\saida` | 0,03 | A rodada completa do gabarito com um comando, com o índice SCIP | A régua do Rust (RD-67) |
| `rt-copia`, `sondas`, `diag` | 0,20 | A cópia instrumentada e as sondas do 2.4e | Parte do gabarito do 2.4e (`visao-e-metodo.md:55`) |

**Só compilação ou cópia de trabalho: proponho apagar**

| Caminho | GB | O que é | Quem aponta | Volta sozinha? | Item |
|---|---|---|---|---|---|
| `rt-copia-target` | 0,43 | A compilação do `rt-copia` | Só o mapeamento (`04-gabarito-2.4e.md:339`) | Sim, do `rt-copia` | 2 |
| `rt-target` | 0,02 | Uma compilação do ray tracer, só `debug` [o mapeamento supõe que serviu ao índice SCIP] | Só o mapeamento (`:341`) | Sim | 3 |
| `rs-sonda-target` | 0,02 | A compilação do `rs-sonda` (fonte no Git) | Só o mapeamento (`:340`) | Sim | 4 |
| `passo-00\trabalho` | 0,89 | As cópias e as compilações do gabarito | Só `passo-00/parada-1.md:86` | Sim, o `gabarito.js` a refaz | 5 |
| `passo-00\tentativa-1-trabalho` | 0,01 | A cópia do Healthchecks da tentativa que parou | Só `passo-00/parada-1.md:76` | Sim | 6 |

**Histórico: citado só por relatório de passo fechado e pelo registro do `00-estado.md`.** Nenhuma spec futura nem o `PLANO.md` cita. Estão nos quadros B e C da seção 7.

## 6. Inventário: `%TEMP%`

- **`librarian-5e-rtpiP9` e `librarian-5e-08BJds` já não existem**, nem a `vjBMmq` [verificado]. Só há três pastas `librarian-*`.

| Caminho | GB | O que é | Quem aponta | Volta sozinha? | Item |
|---|---|---|---|---|---|
| `librarian-copies` | 0,001 | 835 pastas `project-*` (3.638 arquivos) [leitura: deixadas pelos testes] | O código cria a pasta (`execution.rs:605`); o `PLANO.md:82` fala do caminho, não deste conteúdo | Sim | 7 |
| `librarian-telas-JpjYVa` | 0,005 | Uma rodada incompleta das baterias, 09/12 | Ninguém | Sim | 8 |
| `librarian-telas-YBiKP2` | 0,005 | Outra, de 10/12 | Ninguém | Sim | 9 |

**Fora do padrão `librarian-*`:** três pastas de sessões antigas do Librarian somam **3,76 GB** em `%TEMP%\claude\s\`. O seu pedido não as cobre; estão no quadro D.

## 7. As listas

### A. Proposta para apagar

| Nº | Caminho | GB |
|---|---|---|
| 1 | `C:\Users\beatl\Documents\Projetos\librarian\target\` | 22,593 |
| 2 | `C:\Users\beatl\librarian-gabaritos\rt-copia-target\` | 0,429 |
| 3 | `C:\Users\beatl\librarian-gabaritos\rt-target\` | 0,015 |
| 4 | `C:\Users\beatl\librarian-gabaritos\rs-sonda-target\` | 0,023 |
| 5 | `C:\Users\beatl\librarian-gabaritos\passo-00\trabalho\` | 0,889 |
| 6 | `C:\Users\beatl\librarian-gabaritos\passo-00\tentativa-1-trabalho\` | 0,009 |
| 7 | `%TEMP%\librarian-copies\` | 0,001 |
| 8 | `%TEMP%\librarian-telas-JpjYVa\` | 0,005 |
| 9 | `%TEMP%\librarian-telas-YBiKP2\` | 0,005 |
| | **Total** | **23,97** |

### B. Histórico, você decide (sem `LEIAME.txt`)

Sugiro apagar todos: nenhum passo futuro os cita.

| Nº | Caminho | GB | O que se perde |
|---|---|---|---|
| 10 | `librarian-backups\2026-12-03\` | 0,175 | O estado de antes das marcas do 5a. O registro da migração continua em `.studio/migracoes/` |
| 11 | `librarian-gabaritos\passo-03\ensaio\` | 0,350 | O ensaio da migração das chaves |
| 12 | o resto de `librarian-gabaritos\passo-03\` | 0,032 | Baterias, logs e manifestos do passo 3 |
| 13 | `librarian-gabaritos\passo-00\baterias\` e `baterias-extra\` | 0,138 | As capturas das rodadas |
| 14 | `librarian-gabaritos\passo-00\tentativa-1-saida\` | 0,025 | A saída incompleta; a boa é a `passo-00\saida` |
| 15 | `librarian-gabaritos\passo-01\` | 0,016 | Baterias e portão do passo 1 |
| 16 | `librarian-gabaritos\passo-baterias\` | 0,084 | As rodadas do passo das baterias |
| | **Total** | **0,82** | |

### C. Verdade validada e saídas com `LEIAME.txt`, item a item

Nunca na lista por padrão. **Nenhum é fixture, amostra ou validação sua:** são medições intermediárias, compilações e cópias.

| Nº | Caminho | GB | Por que sobra | Sugestão |
|---|---|---|---|---|
| 17 | `passo-05e\final2\` | 0,190 | Os 5 arquivos são idênticos aos de `final3` (`cmp`) | Apagar |
| 18 | `passo-05e\med\` | 0,847 | Medições dos protótipos do 5e. Perde-se o `hco-hoje.jsonl`, citado em `passo-05f/parada-7.md:211` | Apagar |
| 19 | `documentacao-5e\med\` | 0,667 | Medições do código de antes do 5e, citadas em `passo-05e/parada-1.md:58` | Apagar |
| 20 | `passo-05e\final\` | 0,188 | Medição de antes do refino; `final3` a substitui | Apagar |
| 21 | `passo-05e\refino\` | 0,163 | Medição do protótipo do refino | Apagar |
| 22 | `passo-05e\d12\` | 0,068 | Medição de uma pergunta já decidida | Apagar |
| 23 | `passo-05e\tipos\mypy-cache\` | 0,247 | Cache; o mypy o refaz com o `venv-polar` | Apagar |
| 24 | em `librarian-backups\2026-11-30\librarian-gabaritos\`: `rt-copia-target`, `rt-target`, `rs-sonda-target` | 0,467 | Cópia das compilações 2 a 4. O manifesto do backup deixa de bater nessas três | Apagar |
| 25 | `librarian-backups\2026-12-02\` | 0,175 | Os mesmos hashes do item 26 | Apagar |
| 26 | `librarian-backups\2026-11-30\studio\` | 0,175 | A RD-235 só guarda o backup mais recente. Sem os itens 10, 11 e 25, é a única cópia de antes das migrações | **Ficar** |
| 27 | `passo-04b`, `05a`, `05b`, `05c`, `baterias-2` e `passo-05e\baterias` e `baterias-b` | 0,256 | Histórico de passos fechados | **Ficar**: ganho pequeno |
| | **Com sugestão de apagar (17 a 25)** | **3,01** | | |

### D. Fora do escopo pedido, se você quiser acrescentar

Em `C:\Users\beatl\AppData\Local\Temp\claude\s\`. Só relatórios fechados as citam.

| Nº | Pasta | GB | O que é |
|---|---|---|---|
| 28 | `505502695141\scratchpad\5d\` | 0,447 | A documentação 5d: protótipo, medições e compilação |
| 29 | `671487535244\scratchpad\5d\` | 2,094 | O passo 5d: três cópias compiladas, medições e logs. **Não há outra cópia em `librarian-gabaritos`** |
| 30 | `761150597044\scratchpad\5e\` | 1,223 | A documentação 5e. O `med` é idêntico ao do item 19 |
| | **Total** | **3,76** | |

### O espaço previsto

| Se apagar | Libera (GB) | Livre depois (GB) |
|---|---|---|
| A | 23,97 | 565,95 |
| A + B | 24,79 | 566,77 |
| A + B + C (17 a 25) | 27,80 | 569,78 |
| A + B + C (17 a 25) + D | 31,57 | 573,55 |

**O `target/` volta em parte.** O que foi gravado nele desde as 15:18 de hoje soma 5,3 GB. É um mínimo: as dependências compiladas antes disso não entram nessa conta. A Parada 2 mede o valor real.

## 8. Perguntas

1. **Copiar o `polar-d2` para um backup antes de apagar?** O backup de 15/12 é de antes dessa chave, e as cópias do `%TEMP%` foram apagadas. A única cópia que achei é a da `.studio` original. O grafo se gera de novo igual em cerca de 17 s (RD-230), mas o hash da pasta, que o portão confere, é deste run. **Recomendo copiar** para `librarian-backups\2026-12-15\` (cerca de 0,23 GB).
2. **Quais itens apagar?** A lista A é a proposta; B, C e D só entram pelos números que você disser.

## 9. Na Parada 2

- O editor pode recompilar dentro do `target/` enquanto ele é apagado (rust-analyzer). Se o tamanho mudar desde hoje, paro e pergunto, como você pediu.
- Os relatórios antigos continuam citando as pastas apagadas. Eles não mudam; o `00-estado.md` passa a dizer o que saiu.
- Nenhuma crate mudou (RD-91).
