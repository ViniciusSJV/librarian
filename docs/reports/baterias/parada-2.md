# Baterias de tela: Parada 2, correção (RD-73)

01/12/2026, sobre `19d84b5`. Feito o que você validou na Parada 1 ([parada-1.md](parada-1.md)), RD-73.

**Resumo.**
- As duas correções entraram **só nas baterias de `docs/reports/` e no `telas.js`**. `crates/` não mudou: as fontes seguem em `3aeb2fa7…` (`sourceHash()`: 250 arquivos, `3aeb2fa77adc…`).
- **O critério de pronto foi cumprido:**
  - 2.4c: **10 rodadas isoladas seguidas sem falha** (193 de 193 em cada);
  - 2.4d-0: **10 de 10** (240 de 240 em cada);
  - as outras 7 baterias de `docs/reports/`: uma rodada isolada cada, todas inteiras.
- **A nova tentativa por CDN aconteceu 7 vezes** em 27 rodadas, todas por `net::ERR_NAME_NOT_RESOLVED` e todas resolvidas na segunda abertura (seção 3). Antes da correção, cada uma seria uma rodada travada por 180 s.

---

## 1. O que mudou

| Arquivo | Mudança |
|---|---|
| `docs/reports/fase-2/dados/{2.1,2.2,2.3,2.3b,2.4a,2.4d}/tela-*.js` | A abertura (RD-73): `opened()`, `page()` e `pageOnce()`. O diff é o mesmo nas seis; a 2.4d só difere na assinatura do `page()` (`lang` antes das opções) |
| `docs/reports/fase-2/dados/2.4c/tela-24c.js` e `2.4d0/tela-24d0.js` | A abertura, como acima. Também: o "limpar" (`reset()`, `boxBack()`) e o `edge()` filtrado pela semente. O diff é o mesmo nas duas |
| `docs/reports/piloto-1b/dados/g3/tela-g3.js` | A abertura. Ela estava escrita direto no laço e passou para `pageOnce()`, igual às outras; o que a bateria confere não muda |
| `tools/precisao/telas.js` | Conta as linhas `NOVA TENTATIVA` de cada bateria, mostra no resumo ("N nova(s) tentativa(s) por CDN") e lista cada uma abaixo. Uma nova tentativa não é falha |
| `docs/reports/baterias/dados/` | `rodadas.sh` (N rodadas isoladas, como o `baterias.sh` do passo 0); o teste da abertura (`testa-abertura.js`, `testa-abertura.log` e `testa-abertura-com-dns-real.log`); os resumos das rodadas (`resumo-rodadas-10.txt`, `resumo-rodadas-1.txt` e `resumo-ajuste.txt`) |

**O número de verificações não mudou em nenhuma bateria** (`tools/precisao/telas.js:15-29`, sem mudança).

### O diff (a 2.4c; a 2.4d-0 é igual)

```diff
-async function page(browser, base, { locale = 'pt-BR', width = 1440, height = 900, lang } = {}) {
+// RD-73: opening the page. A failed request, a script error or a /api/status that is not 2xx fails the opening.
+// On the first one, the page is left to settle (no request for 500 ms, at most 10 s) and every failure of this
+// opening is taken. Only when ALL of them are requests to the CDN (cdn.jsdelivr.net: the page imports three.js and
+// the ELK from there) is it the network, not the page: it comes back as { cdn } and the page is opened again, at most
+// 3 more times, each one written out. Any other failure among them fails the opening at once.
+async function opened(p, url) {
+  const failures = [];
+  let fail;
+  const failed = new Promise(r => { fail = r; });
+  const add = (cdn, why) => { failures.push({ cdn, why }); fail(); };
+  p.on('requestfailed', r => add(new URL(r.url()).hostname === 'cdn.jsdelivr.net', `${r.url()} ${r.failure()?.errorText ?? ''}`));
+  p.on('response', x => { if (new URL(x.url()).pathname === '/api/status' && !x.ok()) add(false, `/api/status ${x.status()}`); });
+  p.on('pageerror', e => add(false, `erro de script: ${e.message}`));
+  await p.goto(url);
+  const ready = p.waitForFunction(() => window.__t && __t.studio.status, null, { timeout: 180000 }).then(() => 'ready');
+  ready.catch(() => { });
+  if (await Promise.race([ready, failed]) === 'ready') return null;
+  await p.waitForLoadState('networkidle', { timeout: 10000 }).catch(() => { });
+  const all = [...failures], list = all.map(f => f.why).join(' | ');
+  return all.every(f => f.cdn) ? { cdn: list } : { other: list };
+}
+async function page(...args) {
+  for (let i = 1; ; i++) {
+    const r = await pageOnce(...args);
+    if (!r.cdn) return r;
+    if (i === 4) throw new Error(`a página não abriu em 4 tentativas: o CDN falhou (${r.cdn})`);
+    console.log(`NOVA TENTATIVA  a abertura ${i} de 4 falhou no CDN (${r.cdn}); abre de novo`);
+  }
+}
+async function pageOnce(browser, base, { locale = 'pt-BR', width = 1440, height = 900, lang } = {}) {
   ...
-  await p.goto(`${base}/`);
-  await p.waitForFunction(() => window.__t && __t.studio.status, null, { timeout: 180000 });
+  const why = await opened(p, `${base}/`);
+  if (why) { await context.close(); if (why.cdn) return why; throw new Error(`a página não abriu: ${why.other}`); }
   return { p, errors, writes, context };
 }
+// RD-73: "limpar as escolhas" redraws from a new /api/calls answer. Waits for that answer, not a fixed time.
+async function reset(p) {
+  const answer = p.waitForResponse(r => new URL(r.url()).pathname === '/api/calls' && r.request().method() === 'POST', { timeout: 60000 });
+  await p.click('#pathResetChoices');
+  await answer;
+}
+// And for the box back on the canvas (up to 30 s); the check after it says whether it came.
+const boxBack = (p, n) => p.waitForFunction(n => [...document.querySelectorAll('#pathCanvas g.node[data-id^="many:"]')].some(x => x.textContent.includes(n + ' ')), n, { timeout: 30000 }).catch(() => { });
 ...
 async function edge(p, seed, text, where) {
-  const answer = p.waitForResponse(r => new URL(r.url()).pathname === '/api/calls' && r.request().method() === 'POST', { timeout: 60000 });
+  // RD-73: only the answer for this seed (an older one still on its way, as a reset's, is not this one).
+  const answer = p.waitForResponse(r => new URL(r.url()).pathname === '/api/calls' && r.request().method() === 'POST' && JSON.parse(r.request().postData() ?? '{}').node === seed, { timeout: 60000 });
 ...
         ok(tag + ': a caixa some e a linha fica cheia', …);
-        await p.click('#pathResetChoices');
-        await p.waitForTimeout(900);
+        await reset(p);
+        await boxBack(p, m.n);
         ok(tag + ': limpar as escolhas volta à caixa', …);   // the check itself, unchanged
 ...
         await p.waitForTimeout(900);
-        await p.click('#pathResetChoices');
+        await reset(p);
         await p.waitForTimeout(600);
```

O diff completo de cada arquivo está no commit: `git show <commit> -- docs/reports tools/precisao/telas.js`.

### A regra da nova tentativa (ajustada por você antes do "validado")

- **Nova tentativa só se TODAS as falhas da abertura forem do CDN.** Na primeira falha, a bateria espera a página assentar (nenhum pedido por 500 ms, no máximo 10 s) e junta todas as falhas daquela abertura. Se todas forem pedidos a `cdn.jsdelivr.net`, ela abre de novo. Se houver qualquer outra (um pedido a outro endereço, um erro de script, um `/api/status` que não dá 2xx), ela para na hora, com todas as falhas na mensagem.
- **A primeira versão desta parada decidia pela primeira falha.** Isso deixava passar o caso em que a primeira falha é do CDN e outra, na mesma abertura, não é. Você pediu a regra acima, e o caso entrou no teste da seção 2.
- **A linha `NOVA TENTATIVA` lista todas as falhas da abertura**, separadas por ` | `, e não só a primeira.

### Escolhas validadas por você

- **"Até 3 vezes" quer dizer até 3 aberturas a mais**, 4 no total. Na quarta falha do CDN, a bateria para com "a página não abriu em 4 tentativas", e a saída mostra cada falha.
- **Uma falha do CDN depois da abertura não tem nova tentativa.** O `opened()` só decide durante a abertura. O ELK é baixado no primeiro desenho, depois da abertura; uma falha dele aparece como verificação que falha, sem nova tentativa (não aconteceu nas rodadas).

### Escolhas de implementação (minhas)

- **A falha deixou de esperar 180 s.** Antes, uma falha na abertura só aparecia quando a espera estourava. Agora a bateria desiste assim que a abertura assenta com uma falha. A espera de 180 s (RD-71) continua para o caso em que nada falha e a página demora.
- **O `boxBack()` não falha sozinho.** Ele espera a caixa voltar por até 30 s e, se ela não voltar, deixa a verificação da linha seguinte dizer FALHA, como antes. A bateria não quebra no meio.
- **O "limpar" do fix_asterisks** (`tela-24c.js:219`; `tela-24d0.js:207`) não tem caixa para esperar. Ele passou a esperar a resposta, e os 600 ms depois ficaram como estavam.

---

## 2. O teste da abertura, antes das rodadas

`dados/testa-abertura.js` usa o código da abertura tirado **sem mudança** da `tela-21.js` (a versão final, com a regra de todas as falhas) e injeta cada falha no contexto do navegador. Saída em `dados/testa-abertura.log`:

| Caso | Esperado | Resultado |
|---|---|---|
| nada | abre | abriu em 1 abertura, 2,0 s |
| o CDN falha na 1ª abertura | abre na 2ª | abriu em 2 aberturas, com a linha `NOVA TENTATIVA … 1 de 4 …` |
| o CDN falha sempre | erro depois de 4 | "a página não abriu em 4 tentativas", 4 aberturas, 3 linhas `NOVA TENTATIVA` |
| `/api/status` dá 500 | erro na hora | "a página não abriu: /api/status 500", 1 abertura |
| `/api/status` abortado | erro na hora | "a página não abriu: …/api/status net::ERR_FAILED", 1 abertura |
| erro de script | erro na hora | "a página não abriu: erro de script: quebra simulada", 1 abertura |
| **o CDN e depois o `/api/status` (500), na mesma abertura** | **erro na hora, sem nova tentativa** | "a página não abriu: …three.module.js net::ERR_NAME_NOT_RESOLVED \| …OrbitControls.js net::ERR_NAME_NOT_RESOLVED \| /api/status 500", **1 abertura** |
| só o CDN, os dois pedidos, com atraso (como no DNS real) | abre na 2ª, com as duas falhas na linha | abriu em 2 aberturas; a linha lista as duas |

**Como o caso misto foi montado:** com o CDN fora do ar, o módulo da página não roda, e é ele que pede o `/api/status`. O único pedido fica em `index.html:3042`, dentro do módulo (`:2522-8315`). Por isso o teste injeta um pedido ao `/api/status` 300 ms depois do início, respondido com 500 depois de 1 s, quando o CDN já falhou.

**Uma rodada anterior do mesmo teste pegou uma falha real de DNS** (`dados/testa-abertura-com-dns-real.log`). No caso "`/api/status` dá 500", a primeira abertura perdeu o CDN de verdade (a rota daquele caso só mexia no `/api/status`), e a regra fez o certo: abriu de novo, e na segunda parou no 500. O registro limpo é o de `testa-abertura.log`.

---

## 3. As rodadas

`bash docs/reports/baterias/dados/rodadas.sh <pasta> <N> <nomes…>`, cada rodada isolada (`telas.js --so`). Saídas em `C:\Users\beatl\librarian-gabaritos\passo-baterias\` (`rodadas-10\` e `rodadas-1\`: o `resumo.txt` e uma pasta por rodada); os resumos estão copiados em `dados/`.

| Bateria | Rodadas | Resultado | Novas tentativas por CDN | Tempo por rodada |
|---|---|---|---:|---:|
| **2.4c** | 1–10 | **10 de 10 inteiras**, 193 de 193 | 2 (rodadas 8 e 10) | 271–286 s |
| **2.4d-0** | 1–10 | **10 de 10 inteiras**, 240 de 240 | 3 (rodadas 1, 7 e 9) | 289–306 s |
| 2.1 | 1 | inteira, 51 | 0 | 43 s |
| 2.2 | 1 | inteira, 56 | 1 | 45 s |
| 2.3 | 1 | inteira, 84 | 0 | 48 s |
| 2.3b | 1 | inteira, 102 | 0 | 67 s |
| 2.4a | 1 | inteira, 88 | 0 | 50 s |
| 2.4d | 1 | inteira, 71 | 1 | 68 s |
| g3 | 1 | inteira, 14 | 0 | 12 s |

### O registro das novas tentativas

Todas foram na **primeira** abertura de uma página, e todas abriram na segunda. Linhas tiradas dos resumos (01/12/2026, UTC):

| Rodada | Pedido que falhou |
|---|---|
| 2.4c, rodada 8 (02:46) | `three@0.180.0/build/three.module.js net::ERR_NAME_NOT_RESOLVED` |
| 2.4c, rodada 10 (02:56) | `three@0.180.0/build/three.module.js net::ERR_NAME_NOT_RESOLVED` |
| 2.4d-0, rodada 1 (03:01) | `three@0.180.0/examples/jsm/controls/OrbitControls.js net::ERR_NAME_NOT_RESOLVED` |
| 2.4d-0, rodada 7 (03:30) | `three@0.180.0/build/three.module.js net::ERR_NAME_NOT_RESOLVED` |
| 2.4d-0, rodada 9 (03:40) | `three@0.180.0/build/three.module.js net::ERR_NAME_NOT_RESOLVED` |
| 2.2, rodada 1 (03:47) | `three@0.180.0/build/three.module.js net::ERR_NAME_NOT_RESOLVED` |
| 2.4d, rodada 1 (03:51) | `three@0.180.0/examples/jsm/controls/OrbitControls.js net::ERR_NAME_NOT_RESOLVED` |

- **A taxa desta noite foi mais alta que a da sonda:**
  - nas 190 aberturas da 2.4c e da 2.4d-0 (8 e 11 por rodada), 5 falharam: cerca de 1 em 38;
  - na sonda de 30/11, foram 2 em 300.
- *Leitura minha:* a taxa de falha do DNS varia de hora para hora. Sem a nova tentativa, 7 das 27 rodadas teriam travado.
- **O que isso não diz:** por que o DNS da máquina falha. Está fora do repositório e não foi investigado.

### As 27 rodadas valem com a regra ajustada?

Sim; o que segue é a sua pergunta antes do "validado".

**O que o registro mostra (verificado):**
- as 7 novas tentativas foram todas por `net::ERR_NAME_NOT_RESOLVED` de `cdn.jsdelivr.net` (o three.js ou o OrbitControls);
- nenhuma nova tentativa veio de outra falha;
- nenhuma rodada terminou com "a página não abriu".

**O que o registro não mostra:** as rodadas usaram a primeira versão, que decidia pela primeira falha, fechava a página logo em seguida e só escrevia essa falha. Uma segunda falha na mesma abertura, se houvesse, não ficaria registrada.

**Por que ela não podia ter acontecido nessas aberturas:**
- **Leitura minha, conferida no código:** com o import do three.js falhando, o módulo da página não roda. Sem módulo, não há erro de script nem pedido ao `/api/status`, porque o único pedido ao `/api/status` está dentro do módulo (`index.html:3042`, no módulo de `:2522-8315`). O HTML já tinha chegado.
- **Verificado:** nas 2 falhas reais de DNS da sonda de 30/11, que registrava **todos** os pedidos que falhavam por 40 s, as únicas falhas foram os dois pedidos ao CDN (`dados/abertura-300.jsonl`, registros 244 e 272).
- **Verificado:** com a regra ajustada, a rodada real da 2.1 pegou uma falha de DNS. A linha listou todas as falhas da abertura, que eram só as duas do CDN (`dados/resumo-ajuste.txt`).

**Conclusão:** as rodadas da seção 3 valem e não foram rodadas de novo. Com o código ajustado, rodei só a g3 e a 2.1, uma vez cada, para mostrar que a abertura nova funciona nas baterias de verdade. As duas passaram inteiras, a 2.1 com uma nova tentativa por CDN (`dados/resumo-ajuste.txt`).

### Conferências

- A `.studio` original não mudou: `healthchecks-25597e41` dá `61cd25c1…` e `renderer-9b78f3a9` dá `612cdbf6…`, os mesmos do backup do passo 0 (`hashProject`). As baterias também conferem isso, em cada rodada.
- O Healthchecks (`6c05a7a`) e o ray tracer (`e38254b`) seguem sem mudança (`git status` limpo nos dois).
- As fontes do portão: `3aeb2fa7…`, sem mudança. O portão de precisão não foi rodado, porque nada que ele mede mudou.

---

## 4. O que ficou como estava

- **As 3 baterias vivas de `crates/librarian-studio/tests/tela/`** (tela-estado, tela-simplificacao e tela-passo6) não ganharam a nova tentativa e não rodaram nesta parada. Valem para elas a regra "roda de novo, isolada" (no `CLAUDE.md`) e a nota do `00-estado.md`:
  - a tela-passo6 e a tela-simplificacao saem no passo 1 (RD-44);
  - a tela-estado ganha a nova tentativa no próprio passo 1.
- **A página** (`crates/librarian-studio/web/index.html`) continua importando o three.js e o ELK do CDN. Para a spec-08 (RD-73), o three.js sai com a cidade 3D, e o ELK vem de cópia local.

## 5. O que validar

- **As baterias:** o diff da seção 1, em especial que o `opened()` só devolve `{ cdn }` quando todas as falhas da abertura são do CDN, que o `page()` só tenta de novo com `{ cdn }`, e que o texto de cada verificação não mudou.
- **O `tools/precisao/telas.js`:** a linha do resumo e a lista das novas tentativas.
- **Os documentos:**
  - `docs/reports/baterias/parada-2.md` (este arquivo) e `dados/` (os novos: `rodadas.sh`, `testa-abertura.*`, `resumo-rodadas-*.txt`);
  - `docs/plano/decisoes.md`: a RD-73, transcrita sem mudança, com a linha "Onde entra no repositório";
  - `docs/plano/00-estado.md`: o passo pequeno fechado e o próximo trabalho;
  - `CLAUDE.md`, a seção "Comandos": a linha das baterias.
