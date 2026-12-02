# Spec do passo 0: preparação

**Estado:** Parada 3 da sessão de documentação, validada pelo usuário em 30/11/2026.

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md). Relatórios citados: [04](../reports/mapeamento/04-gabarito-2.4e.md) (o gabarito), [08](../reports/mapeamento/08-percurso-envelope.md) seção B (as fixtures). Desenho: [desenho.md](desenho.md), seções 1, 3, 4 e 9a.

## Objetivo

Deixar a régua repetível e conferir as hipóteses do desenho **antes** de mexer no código de produção: backup do que não está no Git, o gabarito com um comando só e as versões gravadas (tentando os indexadores SCIP), as conferências que o desenho deixou para o passo 0, a medição das tracejadas por causa e a linha de base do portão.

## RD que cumpre

RD-21 (backup da verdade validada), RD-30 (indexadores SCIP como régua, com condição), RD-36 (medir as tracejadas por causa), RD-47 (descritores), RD-49 (lambda, closure, trait do `impl`), RD-50 (unidade de coluna do SCIP), RD-55 (os 40 pares identificáveis).

## O que muda

**Nada no código de produção.** O hash das fontes do portão fica `3aeb2fa7…`, salvo o ajuste da espera das baterias (item 7) (ele cobre `crates/`, `Cargo.toml`, `Cargo.lock` e o que um `.rs` embute; relatório 01, MAP-O8).

1. **Backup** (fora do Git; onde, o usuário decide):
   - `.studio/` (`healthchecks-25597e41`: 932 arquivos, `61cd25c1…`; `renderer-9b78f3a9`: 42 arquivos, `612cdbf6…`; verificado pelo portão em 30/11/2026);
   - `C:\Users\beatl\librarian-gabaritos` (o `venv-hc`, as saídas em `saida\`, a cópia instrumentada do ray tracer; relatório 04, MAP-Q12 a Q15).
   - Cada backup com a lista de arquivos e o SHA-256 agregado, conferido depois de copiado.
2. **O gabarito com um comando só** (`tools/precisao/gabarito/`; hoje são 4 programas soltos, MAP-O35):
   - um script que encadeia, na ordem do relatório 04 (J1): `librarian.js` → as réguas → `medir.js` → `tabelas.js`;
   - grava as versões de cada ferramenta (Node, Python, mypy, django-stubs, rust-analyzer, cargo, os indexadores SCIP) na pasta de saída (MAP-O36);
   - confere o commit dos projetos antes de medir (Healthchecks `6c05a7a`, ray tracer `e38254b`; MAP-O38);
   - roda as réguas do Python numa **cópia** do Healthchecks, não na pasta original (MAP-O39);
   - compila o `rs-sonda` com `CARGO_TARGET_DIR` fora do repositório (MAP-O40);
   - registra os drivers e o comando que gera o índice do ray tracer, que hoje não estão no código (MAP-O35).
3. **Os indexadores SCIP** (RD-30): `scip-python` (sobre o Pyright) no Healthchecks e o índice SCIP do rust-analyzer no ray tracer, com versões fixadas, sempre sobre cópias.
   - **Condição antes de adotar:** o índice dá o símbolo que envolve cada ocorrência (sem isso, não há "quem chama"). Comparar com o gabarito atual (mypy e execução no Python; o `renderer.scip` de hoje no Rust).
   - Se bater, vira a régua oficial. Onde divergir, o usuário decide qual está certa (RD-21). Se a condição falhar, fica a reserva: as réguas de hoje, com versões gravadas e comando único.
4. **As conferências do desenho** (só leitura, cada uma com `ARQUIVO:linha` ou o comando que a respondeu):
   - **RD-47:** a convenção de descritores do `scip-python` (módulo com pontos?) e do rust-analyzer (caminho de módulo?), em casos reais: HC-76 (`hc.api.models/Check#ping().` era o que se esperava; a forma ficou `` `hc.api.models`/Check#ping(). ``, RD-109) e um método de `impl` do ray tracer. Se não bater, os descritores caem para o caminho do arquivo (RD-47).
   - **RD-49:** como o extrator de hoje trata lambda (Python) e closure (Rust): se gera símbolo, se a chamada de dentro fica com o dono de fora. O mapeamento não olhou isso (só closures como laço no inventário, `extractors/mod.rs:439`, e o tipo de parâmetro de closure, relatório 06, D2). E como o rust-analyzer escreve o trait do `impl` no descritor (ex.: o `fmt` de `Display` e o de `Debug`).
   - **RD-50:** a unidade de coluna do SCIP. O leitor já existe: `scip.js` lê o `position_encoding` de cada documento (`tools/precisao/gabarito/scip.js:7`, `:37`, `:42`; 1 UTF-8, 2 UTF-16, 3 UTF-32) e o imprime (`:60-67`). Rodar sobre o `renderer.scip` guardado e sobre os índices novos.
   - **RD-55:** se os 40 `pares` de `tools/precisao/fixtures/amostra-usos.json` (`:599` em diante) têm a chamada e a candidata identificáveis. Hoje a chamada vem por `caminho:linha` e texto (ex.: PH-1, `hc/integrations/signal/tests/test_notify.py:500`, `Notification.objects.get()`), e a candidata por rótulo (`ListChecksTestCase.get (hc/api/tests/test_list_checks.py:39)`). Conferir, para cada par, se há **uma só** ocorrência com esse texto nessa linha e uma só declaração com esse rótulo. Os que não forem identificáveis ficam só na régua (RD-55).
5. **A medição das tracejadas por causa** (RD-36), só leitura: das tracejadas da verdade validada (amostras HC e RT, `estrato-unique`, `amostra-usos`), quantas são (a) o tipo está escrito e a regra não leu; (b) o tipo é de fora, mas conhecido; (c) não há tipo nenhum. Fontes: as fixtures e as saídas guardadas das réguas (Pyright pelo `scip-python`, se o item 3 der certo; mypy; rust-analyzer). Sai uma tabela, por linguagem, com cada chamada e a causa, para o usuário validar.
6. **A linha de base do portão:** rodar o portão com as fontes de hoje e registrar o resultado (o arquivo `tools/precisao/linha-de-base.json` só muda com aprovação do usuário, `--gravar-base`). Esperado: APROVADO, igual à linha de base (como em 30/11/2026).
7. **As baterias de tela** (pendência no `00-estado.md`): no lote inteiro, quatro param por `TimeoutError` na espera da página e a 2.4c falhou uma vez; uma a uma, quatro passam e a 2.4c para pelo tempo (`docs/reports/fase-2/dados/2.4c/tela-24c.js:23`, espera de 60 s).
   - **Cada bateria roda isolada** (`node tools/precisao/telas.js --so <nome>`), com a espera ajustada (a da página, como a de `tela-24c.js:23`; o valor novo vai no relatório da parada).
   - **Três vezes seguidas sem falha** antes de o resultado virar a linha de base das baterias.
   - A verificação que oscilar (passa numa rodada e falha noutra) fica **marcada como instável**, com o nome e as rodadas; ela **não aprova o passo 1**: enquanto estiver instável, o passo 1 não pode usá-la como prova de que nada quebrou.
   - O ajuste da espera mexe em arquivos de baterias; os que estão em `crates/librarian-studio/tests/tela/` mudam o hash das fontes do portão (relatório 01, MAP-O8; limite da trava em `tools/precisao/README.md`): registrar as fontes novas.

## O que não muda

- `crates/` inteira; as fixtures (RD-57); a linha de base gravada, salvo aprovação; a `.studio` original (só cópias); o Healthchecks e o ray tracer (só cópias).
- As saídas antigas do gabarito (`librarian-gabaritos\saida`): o script novo grava em outra pasta.

## Paradas da sessão de implementação

- **Parada 1:** backup (item 1) conferido; o script do gabarito (item 2) escrito e rodado, com as versões; a tentativa dos indexadores SCIP (item 3) e a comparação com o gabarito atual. **Antes de instalar** qualquer ferramenta (o `scip-python`, um ambiente Python), parar e pedir ao usuário. Entrega: relatório da parada com o que rodou, as versões e as divergências.
- **Parada 2:** as conferências do desenho (item 4); a medição das tracejadas (item 5); a linha de base (item 6); as baterias (item 7). Entrega: relatório com as respostas e as tabelas para o usuário validar.

## Critério de pronto

- Os dois backups existem, com a lista e o hash conferidos.
- Um comando refaz o gabarito numa pasta nova e grava as versões; sobre as saídas guardadas, o `medir.js` dá o mesmo `medicao.json` byte a byte (como no relatório 04, J5).
- A decisão do SCIP registrada: régua oficial, ou reserva, com o motivo.
- As quatro conferências respondidas, cada uma com a fonte.
- A tabela das tracejadas por causa validada pelo usuário.
- O portão APROVADO com as fontes `3aeb2fa7…` (ou as novas, se o ajuste da espera tocar `crates/`, com o motivo).
- Cada uma das 12 baterias rodada isolada três vezes seguidas; a linha de base das baterias registrada; as verificações instáveis listadas.
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

Nada muda nas ligações: o portão tem de dar **APROVADO, igual à linha de base**, com as mesmas fontes. Serve de prova de que o passo 0 não tocou o código e de ponto de partida para o passo 1.

## Riscos

- **A régua de execução do Python roda a suíte do Healthchecks** (relatório 04, "O que rodar o gabarito exige"): numa cópia, com o `venv-hc`, nunca na pasta original.
- **Instalar o `scip-python`** é instalar software (Node e o Pyright embutido): pedir ao usuário antes. O índice do rust-analyzer pode compilar scripts de build do ray tracer: só numa cópia.
- **As versões do 2.4e não são conhecidas** (MAP-O36): a régua nova pode divergir da antiga por versão, não por erro. Cada divergência vai ao usuário.
- **O tempo:** a régua de execução do Healthchecks roda a suíte inteira.

## Conferências do usuário

- Onde guardar os backups.
- Autorizar cada instalação (itens 2 e 3).
- Decidir cada divergência entre o SCIP e o gabarito atual (RD-21).
- Validar a tabela das tracejadas por causa (item 5) e a lista dos pares identificáveis (item 4, RD-55).
- O valor novo da espera e a lista das verificações instáveis das baterias (item 7).
