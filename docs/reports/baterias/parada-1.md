# Baterias de tela: Parada 1, diagnóstico das duas instáveis

30/11/2026, sobre `19d84b5`. Passo pequeno antes do passo 1 (RD-71). Só leitura e execução: nada foi corrigido.

**Resumo.** As duas instáveis se reproduziram, e a causa de cada uma foi achada com evidência.

| Instável | Causa | Onde está |
|---|---|---|
| A abertura da página | o DNS de `cdn.jsdelivr.net` falha (`net::ERR_NAME_NOT_RESOLVED`); sem o three.js, o script da página não roda e o `__t` nunca existe | o gatilho é **fora do código** (rede); a dependência do CDN é da **página** (`crates/`); o que transforma uma falha de rede numa espera de 180 s é a **bateria** |
| "limpar as escolhas volta à caixa" (2.4c) | a bateria espera **900 ms fixos** depois do clique; às vezes a resposta passa disso; e o `edge()` seguinte aceita **qualquer** resposta de `/api/calls`, inclusive a atrasada | **na bateria** (`tela-24c.js`); a página e o servidor se comportam certo |

---

## 1. Como foi medido

Três sondas, na pasta temporária da sessão, copiadas para [dados/](dados/) com as saídas. Todas usam a mesma preparação das baterias (`tools/precisao/lib.js`: cópia da `.studio`, `target/release`, Chrome sem janela) e a **mesma rota** que troca o HTML (`tela-24d0.js:21`).

- [`sonda-abertura.js`](dados/sonda-abertura.js): abre a página 300 vezes, cada uma num contexto novo (como as baterias fazem), e registra cada pedido ao CDN (tempo, falha) e se o `__t` e o `studio.status` apareceram. Saídas: [`abertura-300.jsonl`](dados/abertura-300.jsonl) e [`abertura-300.log`](dados/abertura-300.log).
- [`sonda-simula.js`](dados/sonda-simula.js): força cada causa candidata da abertura e mostra a assinatura que cada uma deixa. Saída: [`simula.log`](dados/simula.log).
- [`sonda-limpar.js`](dados/sonda-limpar.js): repete 10 vezes, em PT e EN, a sequência "uma caixa" da 2.4c (`tela-24c.js:133-173`), com os mesmos passos. Cronometra o "limpar" e, uma vez por página, roda a **ordem exata da bateria** (limpar, 900 ms, `edge()` do fix_asterisks). Saídas: [`limpar-10.jsonl`](dados/limpar-10.jsonl) e [`limpar-10.log`](dados/limpar-10.log).

Nenhuma bateria foi alterada, e nenhum LLM foi chamado. A `.studio` original não mudou: `healthchecks-25597e41` dá `61cd25c1…` e `renderer-9b78f3a9` dá `612cdbf6…`, os mesmos do backup do passo 0 (`hashProject`). O Healthchecks segue em `6c05a7a` e o ray tracer em `e38254b`, ambos sem mudança.

---

## 2. A abertura da página

### Frequência e condição (verificado)

| Onde | Aberturas | Travadas | Falha registrada nas travadas |
|---|---:|---:|---|
| `sonda-abertura.js`, 300 seguidas | 300 | **2** (a 244 e a 272) | three.module.js e OrbitControls.js: `net::ERR_NAME_NOT_RESOLVED` em cerca de 3,8 s; `__t` ausente |
| `sonda-limpar.js`, 1ª tentativa (180 s) | 1 | 1 | não registrada (a 1ª versão da sonda não guardava os pedidos) |
| `sonda-limpar.js`, versão final | cerca de 22 | **2** | as mesmas duas `net::ERR_NAME_NOT_RESOLVED` (`limpar-10.log`, linhas `"abertura":"travou"`) |
| passo 0, rodadas isoladas | 2.4d-0: 6 rodadas × 11 aberturas | 1 | não registrada (a bateria não guarda os pedidos) |
| passo 0, lote de 30/11 (`%TEMP%\librarian-telas-R1jwTL`, 12:29) | — | 4 baterias (2.1, 2.3, 2.4d-0, 2.4d) | não registrada; a 2.1 travou já na **primeira** abertura |

- **Taxa por abertura:** cerca de 1 em 150 nas 300 seguidas. As falhas vêm em grupos: duas em cerca de 22 aberturas na `sonda-limpar.js`, e quatro baterias num só lote. Isso combina com períodos em que o DNS falha, e não com uma taxa fixa.
- **Por bateria:** a 2.4d-0 abre 11 páginas e a 2.4c, 8.
- **Com a página pronta**, o tempo fica em 1,7–4,6 s (mediana 1,8 s); o CDN, em 47 ms a 3 s quando responde.

### A causa, com evidência

1. **O script da página é um módulo que importa o three.js do CDN** (verificado, lido):
   - o mapa de imports aponta para `cdn.jsdelivr.net` (`crates/librarian-studio/web/index.html:403-407`);
   - o módulo começa com `import * as THREE from 'three'` e o OrbitControls (`index.html:2522-2524`);
   - o gancho que a bateria injeta (`window.__t = …`) fica **dentro desse módulo** (`index.html:8270`, trocado pela rota de `tela-24d0.js:21`).

   Se um import falha, o módulo inteiro não roda: o `__t` nunca existe.
2. **As travadas da sonda são exatamente isso** (verificado, executado): nas duas, os dois pedidos ao CDN falharam com `net::ERR_NAME_NOT_RESOLVED`, e o `__t` ficou ausente (`abertura-300.jsonl`, registros 244 e 272: `"hasT":false`). Nas outras 298, nenhum pedido falhou.
3. **A assinatura bate com a do registro do passo 0** (verificado, executado; `simula.log`):

| Causa simulada | Onde para | `__t` |
|---|---|---|
| CDN falha (three.js ou OrbitControls) | **a espera, linha 23** | ausente |
| `/api/status` falha ou dá 500 | **a espera, linha 23** | presente, sem `status` |
| CDN lento (40 s) | o `goto`, linha 22, em 30 s | ausente |
| nada | pronta em 1,9 s | presente |

   O registro do passo 0 para na linha 23 (`baterias/2.4d-0/rodada-2/2.4d-0/saida.txt`: `at page (…tela-24d0.js:23:11)`). Isso descarta a lentidão e deixa duas candidatas: o CDN e o `/api/status`. Nas 304 aberturas cronometradas, **o `/api/status` nunca falhou**, e a página pede o status uma vez só (`index.html:3042`, `catch { return; }`).

   *Leitura minha:* a travada do passo 0 é a mesma falha de DNS. Não dá para afirmar isso, porque a bateria não registra os pedidos.
4. **Por que nenhuma espera resolve** (verificado, lido): uma vez que o import falha, a página não tenta de novo. A bateria espera 180 s por algo que nunca vai chegar (`tela-24d0.js:23`). **A leitura do passo 0 se confirma:** aumentar a espera não ajuda.

### O que não pega

- A sonda mediu numa noite só, nesta máquina e nesta rede. A taxa de outro dia pode ser outra.
- *Leitura minha, não conferida:* o ELK, o desenho do percurso, também vem do CDN (`index.html:7474`), uma vez por página. Uma falha de DNS ali deixaria outra assinatura: "linha não desenhada" ou o aviso `path.elkFailed`. Não apareceu em nenhum registro.

---

## 3. "Limpar as escolhas volta à caixa" (2.4c)

### Frequência e condição (verificado, `limpar-10.jsonl`)

| Caso | Limpezas | Resposta do `/api/calls` (mín / mediana / máx) | Caixa de volta (mín / mediana / máx) | Sem a caixa aos 900 ms |
|---|---:|---|---|---:|
| notify (abstrato) | 20 | 514 / 526 / **1.173 ms** | 572 / 573 / **1.236 ms** | **1** |
| raise_for_response | 20 | 502 / 520 / 628 ms | 557 / 573 / 682 ms | 0 |
| is_noop | 20 | 510 / 525 / 632 ms | 572 / 573 / 697 ms | 0 |

- **Ordem exata da bateria** (limpar, 900 ms, `edge()` do fix_asterisks): **1 em 20** pegou a resposta errada, com o link vazio. É a falha da linha 173 seguida do `TypeError` da `:180` (registro 32: `"pegou":"a resposta do reset (outra semente)"`).
- **Taxa:** cerca de 1 em 60 por limpeza. A 2.4c faz 6 limpezas por rodada (3 casos × PT e EN), o que dá **algo perto de 1 rodada em 10**. Bate com 1 em 6 no passo 0, mais a falha do lote.
- **A condição:** a resposta do "limpar" passa de cerca de 850 ms. Normalmente leva cerca de 520 ms; a folga até os 900 ms é de cerca de 330 ms.

### A causa, com evidência

1. **A bateria espera um tempo fixo, não a resposta** (verificado, lido):
   - `tela-24c.js:171-173`: `click('#pathResetChoices')`, `waitForTimeout(900)` e confere a caixa;
   - o clique só zera as escolhas e redesenha (`index.html:7977`);
   - o redesenho pede `POST /api/calls` e só desenha quando a resposta e o layout chegam (`index.html:7589-7630`).

   Se a resposta passa de cerca de 850 ms, a caixa ainda não voltou aos 900 ms, e a verificação falha. No caso que falhou, a resposta veio em 1.173 ms e a caixa voltou em 1.236 ms: a página estava **certa, só mais lenta** que a espera.
2. **A resposta atrasada é capturada pelo passo seguinte** (verificado, lido e executado):
   - o `edge()` se inscreve em `waitForResponse` para **qualquer** `POST /api/calls` (`tela-24c.js:40`), sem conferir a semente;
   - a resposta do "limpar", que ainda não chegou, é a primeira a chegar, e o `edge()` a toma como sua;
   - o `link` que ele procura não está nela (`tela-24c.js:46`) e fica `undefined`;
   - a `:180` faz `JSON.stringify(r.link).slice(…)`: a coluna 250 é o `.slice` de `undefined`, o `TypeError`.

   O registro do passo 0 mostra a mesma sequência: "EN fix_asterisks: duas linhas tracejadas" **passa**, porque o desenho novo existe, e logo depois vem o `TypeError … tela-24c.js:180:250` (`baterias/2.4c/rodada-1/2.4c/saida.txt`, linhas 378-383).

   **A leitura do passo 0 se confirma:** o `TypeError` é efeito da mesma falha, não um defeito à parte.
3. **A página se comporta certo** (verificado, lido): cada redesenho tem um número, e uma resposta de um desenho antigo é descartada (`index.html:7568-7572` e `:7594`). A tela fica certa; quem se confunde é a bateria.

### Onde mais

- **A 2.4d-0 tem o mesmo código** (verificado, lido): `tela-24d0.js:159-161`, limpar, 900 ms e confere; `:176`, limpar e 600 ms. Pela leitura, está sujeita à mesma falha. Ela não apareceu nas 6 rodadas do passo 0.
- A 2.4b também tem esse código, mas é aposentada.
- **O que não pega:** não investiguei por que uma resposta em 60 leva 1,2 s em vez de 0,5 s. *Leitura minha:* é variação normal de carga na máquina (sem defeito no servidor), mas não está conferido.

---

## 4. Onde está cada causa, e o que a Parada 2 pode fazer

**A 2.4c (e a 2.4d-0) está na bateria.** A correção fica só ali, sem mudar o número de verificações:
- trocar os 900 ms por esperar a resposta do `/api/calls` que o "limpar" pediu e a caixa voltar, com prazo (`tela-24c.js:171-173`; `tela-24d0.js:159-161` e `:176-177`);
- e fazer o `edge()` aceitar só a resposta da sua semente, pelo `node` no corpo do pedido (`tela-24c.js:40`; `tela-24d0.js:40`). O segundo "limpar" da 2.4c (`tela-24c.js:188`, o do fix_asterisks) recebe a mesma espera.

**A abertura está em três lugares.** O gatilho é a rede. A dependência do CDN é da página (`crates/`), que **não** mexo; mudar isso é decisão do passo 1 em diante. A vulnerabilidade, porém, é da bateria: uma tentativa só, e 180 s de espera por algo que, depois de uma falha de DNS, nunca chega.

O que dá para fazer **sem tocar em `crates/`**, nas 9 baterias de `docs/reports/` (as 8 da fase 2 e a g3):

| Opção | O que é | A favor | Contra |
|---|---|---|---|
| **A (recomendo)** | No `page()` de cada bateria: registrar os pedidos que falham. Se um pedido ao CDN falhar, desistir na hora (sem esperar 180 s) e tentar abrir de novo, até 3 vezes, escrevendo cada nova tentativa na saída | pequena; a falha fica visível na saída, com o motivo; não muda o que a bateria confere | a bateria continua dependendo da rede: com o DNS fora do ar por mais tempo, ainda falha (agora com o motivo claro) |
| B | Servir o three.js 0.180.0 e o ELK 0.9.3 de uma cópia local, pela rota (como a rota do HTML já faz) | tira a rede da bateria | precisa baixar e guardar arquivos de terceiros no repositório (você autoriza?), e a bateria deixa de testar o CDN que o usuário real usa |
| C | Nada; só a regra "roda de novo, isolada" no `CLAUDE.md` | zero mudança | a instável continua |

**As 3 baterias vivas de `crates/librarian-studio/tests/tela/`** (tela-estado, tela-simplificacao e tela-passo6) também abrem a página e dependem do mesmo CDN. Elas não falharam no passo 0. Mexer nelas **muda o hash das fontes do portão**, porque o hash cobre todo arquivo de `crates/` que não é `.md` (`tools/precisao/lib.js:174-176`). Ficam como estão: valem para elas a regra "roda de novo, isolada" e o motivo registrado aqui.

*Possível também, sem tocar em `crates/`:* o `telas.js` rodar de novo, uma vez, uma bateria que parou na espera da abertura. Isso cobriria as 12, mas o `telas.js` só vê a saída. Para as 3 de `crates/`, ele não teria como saber se a causa foi o CDN. Não recomendo: esconde o motivo.

---

## 5. Decisões para você

1. **A 2.4c e a 2.4d-0:** a correção da seção 4 (esperar a resposta e filtrar o `edge()` pela semente). Valida?
2. **A abertura:** A, B ou C? Recomendo **A**.
3. **As 3 de `crates/`:** ficam como estão, com a regra "roda de novo, isolada"?
4. **Os dados:** as sondas e as saídas ficam em `docs/reports/baterias/dados/` (cerca de 140 KB)?

## 6. O que validar

- `docs/reports/baterias/parada-1.md`: este arquivo.
- `docs/reports/baterias/dados/`: as três sondas e as saídas. Os números das tabelas das seções 2 e 3 saem de `abertura-300.jsonl` e `limpar-10.jsonl`; as travadas são os registros 244 e 272 de `abertura-300.jsonl`; a resposta errada é a linha 32 de `limpar-10.jsonl`.
- **Nada mais mudou:** `git status` mostra só `docs/reports/baterias/`.
