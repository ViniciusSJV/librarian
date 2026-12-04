# Baterias de tela 2: Parada 2, a correção (RD-170)

03/12/2026, sobre `0e3265e`. Feito o que você validou na Parada 1 ([parada-1.md](parada-1.md)):
- **D1 = A:** o ELK entra na abertura da página e cai na nova tentativa da RD-73;
- **o pedido junto:** a bateria para, com uma mensagem clara, se a nota "Não foi possível carregar o ELK" aparecer.

**Resumo.**
- **A mudança é só nas 9 baterias de `docs/reports/`**, a mesma em cada uma: 20 linhas a mais e 5 trocadas. `crates/`, a página e o `tools/precisao/` (inclusive o `telas.js`) não mudaram [verificado: `git diff HEAD -- crates tools` vazio]. As fontes do portão seguem em `031f5d0d…`, 242 arquivos [verificado: `sourceHash()` e a linha do binário em cada rodada].
- **O teste da nova tentativa passou em todos os casos** (seção 2).
- **O critério de pronto foi cumprido** (seção 3):
  - 2.4a, 2.4c e 2.4d-0: 10 rodadas isoladas seguidas sem falha cada;
  - as outras 7: uma rodada isolada cada;
  - **945 verificações**, 945 passam.
- **8 novas tentativas por CDN**, todas do ELK por `net::ERR_NAME_NOT_RESOLVED`, todas resolvidas na 2ª abertura. Antes da correção, cada uma seria uma falha "linha não desenhada".

---

## 1. O que mudou

### 1.1 Por crate (RD-91)

Nenhum crate mudou. A página `crates/librarian-studio/web/index.html` está igual ao HEAD (`d3cbdc9f…` no disco e no `HEAD`) [verificado].

### 1.2 Os arquivos

| Arquivo | Mudança |
|---|---|
| `docs/reports/fase-2/dados/{2.1,2.2,2.3,2.3b,2.4a,2.4c,2.4d0,2.4d}/tela-*.js` e `docs/reports/piloto-1b/dados/g3/tela-g3.js` | As 5 mudanças abaixo, iguais nas 9 (25 linhas cada, `git diff --stat`) |
| `docs/reports/baterias-2/dados/aplica-elk.js` | O script que aplicou as 5 mudanças, com a conferência de que cada texto antigo aparece uma vez só |
| `docs/reports/baterias-2/dados/testa-elk.js` e `testa-elk.log` | O teste da seção 2 e a saída |
| `docs/reports/baterias-2/dados/resumo-rodadas-*.txt` | Os resumos das rodadas da seção 3 |

### 1.3 As 5 mudanças (o diff da 2.4c; as outras 8 são iguais)

```diff
-const HOOK = "window.__t = { state, studio, t, STRINGS, selectNode, openPath }; if (location.hash === '#debug')";
+const HOOK = "window.__t = { state, studio, t, STRINGS, selectNode, openPath, loadElk }; if (location.hash === '#debug')";
+// RD-170: set when the Path view shows path.elkFailed; the battery stops with it.
+let elkStop = null;
 ...
 async function opened(p, url) {
   ...
-  if (await Promise.race([ready, failed]) === 'ready') return null;
+  let elk = null;
+  if (await Promise.race([ready, failed]) === 'ready') {
+    // RD-170: the ELK is part of the opening. The page asks the CDN for it on the first Path view drawing
+    // (index.html:6889-6895); asked here, a failure of it falls under the rule above.
+    elk = await p.evaluate(() => __t.loadElk().then(() => null, e => e.message));
+    if (elk === null) return null;
+  }
   await p.waitForLoadState('networkidle', { timeout: 10000 }).catch(() => { });
-  const all = [...failures], list = all.map(f => f.why).join(' | ');
+  const all = [...failures];
+  // The ELK refused with no failed request (a 404 is an answer, not the network): it is not the CDN failing.
+  if (elk !== null && !all.length) all.push({ cdn: false, why: `o ELK não carregou, sem pedido falho: ${elk}` });
+  const list = all.map(f => f.why).join(' | ');
   return all.every(f => f.cdn) ? { cdn: list } : { other: list };
 }
 async function page(...args) {
   ...
-    if (i === 4) throw new Error(`a página não abriu em 4 tentativas: o CDN falhou (${r.cdn})`);
+    if (i === 4) throw new Error(/elkjs/.test(r.cdn) ? `o ELK não carregou: a página abriu 4 vezes e o CDN falhou em todas (${r.cdn})` : `a página não abriu em 4 tentativas: o CDN falhou (${r.cdn})`);
 ...
 async function pageOnce(...) {
   ...
+  // RD-170: if the Path view ever says the ELK did not load, the battery stops, saying so, instead of failing a drawing check.
+  await p.exposeFunction('__elkStop', text => { if (elkStop) return; elkStop = `PARA  o ELK não carregou: a vista Caminho mostrou "${text}" (RD-170)`; console.log(elkStop); process.exitCode = 1; context.close().catch(() => { }); });
   const why = await opened(p, `${base}/`);
   if (why) { await context.close(); if (why.cdn) return why; throw new Error(`a página não abriu: ${why.other}`); }
+  await p.evaluate(() => { const note = document.querySelector('#pathNote'), said = __t.STRINGS['path.elkFailed'];
+    new MutationObserver(() => { if (said.includes(note.textContent)) window.__elkStop(note.textContent); }).observe(note, { childList: true, characterData: true, subtree: true }); });
   return { p, errors, writes, context };
 }
 ...
-})().catch(e => { console.error(e); process.exit(1); });
+})().catch(e => { console.error(elkStop ?? e); process.exit(1); });
```

Na 2.4d, a saída do `catch` é `process.exit(2)`, como já era. Na 2.3b e na 2.4d, o `HOOK` já tinha mais um nome (`reasonText`; o getter `pathSeed`), e o `loadElk` entrou depois do `openPath` [verificado: o diff de cada arquivo].

### 1.4 Como funciona [leitura, conferida pelo teste da seção 2]

1. **O ELK na abertura:**
   - Com a página pronta, a bateria chama o `loadElk` da própria página (`index.html:6889-6895`), que guarda a promessa em `elkLoading`.
   - Se der certo, o primeiro desenho da vista Caminho acha o ELK já carregado e segue pelo mesmo `drawPath` (`index.html:7011`).
   - Se falhar, as falhas daquela abertura passam pela regra da RD-73, sem mudança: todas do CDN, abre de novo, até 4 aberturas; qualquer outra, para na hora.
2. **A mensagem na 4ª:** quando o que falhou é o ELK, ela diz "o ELK não carregou: a página abriu 4 vezes e o CDN falhou em todas (…)".
3. **A parada pela nota:**
   - Um `MutationObserver` vigia `#pathNote`. Se o texto for o de `path.elkFailed`, em português ou em inglês (`index.html:1032`), a bateria escreve a linha `PARA  o ELK não carregou: …`, marca a saída 1 e fecha a página.
   - O passo seguinte da bateria falha, e o `catch` final escreve a mesma mensagem no stderr, em vez do erro do Playwright.
   - *Leitura minha, não exercida numa bateria inteira:* o `telas.js` mostra as 3 últimas linhas do stderr quando a bateria sai com erro e sem `FALHA` (`tools/precisao/telas.js:85`). A mensagem é a última linha.
   - Com o ELK carregado na abertura, a nota não deve mais aparecer: a promessa fica guardada (`index.html:6889`). O vigia é a rede de segurança.

---

## 2. O teste da nova tentativa, antes das rodadas [verificado, executado]

[`dados/testa-elk.js`](dados/testa-elk.js), saída em [`dados/testa-elk.log`](dados/testa-elk.log).
- Ele roda o código das baterias tal como está no arquivo: tira de `tela-24c.js` o trecho de `opened()`, `page()` e `pageOnce()`, e o `HOOK`.
- Injeta as falhas em cada contexto novo do Chrome, como o `testa-abertura.js` de 01/12.
- Usa o servidor das fontes `031f5d0d…`.

| Caso | Esperado | Resultado |
|---|---|---|
| Nada | abre, com o ELK | abriu, `window.ELK` presente; 1 abertura |
| O ELK falha por DNS na 1ª abertura | uma nova tentativa | abriu na 2ª; uma linha `NOVA TENTATIVA` com o `elkjs` |
| O ELK falha por DNS nas 2 primeiras | duas | abriu na 3ª; duas linhas |
| O ELK falha por DNS sempre | erro após 4, com a mensagem do ELK | "o ELK não carregou: a página abriu 4 vezes e o CDN falhou em todas (…elk.bundled.js net::ERR_NAME_NOT_RESOLVED)"; 3 linhas `NOVA TENTATIVA` |
| O ELK e outro pedido (não do CDN) falham na mesma abertura | erro na hora, as duas falhas no erro | "a página não abriu: …/falha-simulada net::ERR_FAILED \| …elk.bundled.js net::ERR_NAME_NOT_RESOLVED"; 1 abertura |
| O CDN responde 404 ao ELK | (ver abaixo) | 3 novas tentativas e, na 4ª, a mensagem do ELK (`net::ERR_ABORTED`) |
| `/api/status` 500 (o caso da RD-73) | erro na hora | "a página não abriu: /api/status 500"; 1 abertura |
| A nota `path.elkFailed` aparece depois da abertura (pt) | a bateria para com a mensagem | `PARA  o ELK não carregou: a vista Caminho mostrou "Não foi possível carregar o ELK, …" (RD-170)`; a página fechada; o passo seguinte falha; saída 1 |
| A mesma, em inglês | a mesma | o mesmo, com "Could not load ELK, …" |

- **O 404:** eu esperava "erro na hora", e o resultado foi outro. O Chrome registra a resposta 404 a um script de outra origem como pedido que falhou (`net::ERR_ABORTED`). Então ela é uma falha de pedido ao CDN e cai na regra da RD-73, que tenta de novo. Corrigi a expectativa no teste (o comentário está no caso). A regra não mudou.
- **A linha "sem pedido falho"** (o ELK recusado sem nenhum pedido falho) não foi exercida por nenhum caso: o 404, que era o caso dela, vira pedido falho. Ela fica como proteção, para não tomar uma lista vazia por "todas do CDN".
- **A nota no caso de parada é escrita pelo teste.** Com o ELK já carregado, a página não volta a pedi-lo (`index.html:6889`), então o teste não tinha como fazê-la falhar de verdade depois da abertura. O texto é o que o `drawPath` escreve quando o ELK falha (`index.html:7051-7054`).

---

## 3. As rodadas [verificado, executado]

Pelo `rodadas.sh` de 01/12 (`docs/reports/baterias/dados/rodadas.sh`): cada rodada é um `telas.js --so <nome>` próprio, com o binário das fontes `031f5d0d…` (o mesmo `sha256` do `librarian_studio` em todas, `c0a5d8ed…`).

| Bateria | Verificações | Rodadas isoladas | Resultado | Novas tentativas por CDN |
|---|---:|---|---|---|
| 2.4a | 88 | 10 seguidas | 10 de 10 sem falha, 40 s cada | 0 |
| 2.4c | 193 | 10 seguidas | 10 de 10 sem falha, 261 a 268 s | 2 (rodadas 4 e 7) |
| 2.4d-0 | 240 | 10 seguidas | 10 de 10 sem falha, 277 a 288 s | 6 (rodada 1: 1; rodada 2: 3; rodada 4: 1; rodada 6: 1) |
| 2.1 | 51 | 1 | sem falha, 24 s | 0 |
| 2.2 | 56 | 1 | sem falha, 31 s | 0 |
| 2.3 | 84 | 1 | sem falha, 40 s | 0 |
| 2.3b | 102 | 1 | sem falha, 57 s | 0 |
| 2.4d | 71 | 1 | sem falha, 56 s | 0 |
| g3 | 14 | 1 | sem falha, 5 s | 0 |
| tela-estado | 46 | 1 | sem falha, 7 s (1 linha "pulada", como antes) | 0 |
| **Total** | **945** | | **945 passam, 0 falham** | **8** |

- **As 8 novas tentativas** foram todas `NOVA TENTATIVA  a abertura 1 de 4 falhou no CDN (https://cdn.jsdelivr.net/npm/elkjs@0.9.3/lib/elk.bundled.js net::ERR_NAME_NOT_RESOLVED); abre de novo`. Todas abriram na 2ª abertura; nenhuma precisou de uma 3ª.
- **A taxa:** 8 em cerca de 190 páginas da 2.4c e da 2.4d-0, cerca de 4 %, mais que na sonda da Parada 1 (1,2 %). *Leitura minha:* o DNS variou de um período para o outro, como em 01/12. A correção não depende da taxa.
- **A 2.4d-0, rodada 2:** 3 novas tentativas na mesma rodada, em páginas diferentes. Cada uma resolveu na 2ª abertura.
- **Nenhuma linha `PARA`** em nenhuma rodada: a nota do ELK não apareceu depois da abertura.

**Os resumos:**
- [`dados/resumo-rodadas-10.txt`](dados/resumo-rodadas-10.txt): a 2.4a e a 2.4c, rodadas 1 a 10; a 2.4d-0, rodadas 1 a 8.
- [`dados/resumo-rodadas-isoladas.txt`](dados/resumo-rodadas-isoladas.txt): a 2.4d-0, rodadas 9 e 10, e as outras 7.

### 3.1 Um tropeço na execução, e o que conta

- **O que aconteceu:** o comando que rodava as rodadas foi dado como parado durante a 8ª rodada da 2.4d-0, mas o laço seguiu vivo. Eu lancei um segundo laço para terminar o que faltava, e os dois correram juntos: as rodadas 9 e 10 da 2.4d-0 e uma rodada de cada uma das outras 7, duas vezes ao mesmo tempo. Nas 7, as duas gravaram na mesma pasta.
- **O resultado delas:** todas passaram, mas não eram isoladas, e **não contam para o critério**. Estão em [`dados/resumo-rodadas-sobrepostas.txt`](dados/resumo-rodadas-sobrepostas.txt), sem nova tentativa.
- **O que conta:** com nada mais rodando (conferido pela lista de processos), refiz a 2.4d-0 duas vezes e as 7 uma vez cada (18:50 a 19:03 UTC; `resumo-rodadas-isoladas.txt`).
- **As 10 seguidas da 2.4d-0** são as rodadas 1 a 8 do primeiro laço (17:59 a 18:36 UTC) e as 2 refeitas (18:54 e 18:59 UTC). Entre elas, só correram as sobrepostas, todas sem falha.

---

## 4. As conferências

| O quê | Resultado |
|---|---|
| O hash das fontes do portão | `031f5d0dbc30…`, 242 arquivos, igual ao do 5b [verificado: `sourceHash()` e a linha do binário no `testa-elk.log` e nas rodadas] |
| A página | `crates/librarian-studio/web/index.html` igual ao HEAD (`d3cbdc9f…`) [verificado] |
| `crates/` e `tools/` | iguais ao HEAD (`git diff --quiet HEAD -- crates tools`) [verificado] |
| O número de verificações | 945, igual; `telas.js` não mudou, e as contagens por bateria são as de `tools/precisao/telas.js:16-27` [verificado] |
| A `.studio` original | Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`, ao fim [verificado] |
| Processos que sobraram | nenhum `node.exe` nem `librarian_studio.exe` ao fim [verificado] |

---

## 5. A correção ao adendo do 5a

O adendo do 5a diz, sobre a falha da 2.4a: "A mesma verificação passou no tema escuro, **na mesma abertura**" (`docs/reports/passo-05a/parada-2.md:335`). **Não foi na mesma abertura:**
- cada variante (tema escuro, tema claro, tela estreita) abre a sua própria página (`tela-24a.js:161-162`, o `page()` dentro do laço das variantes);
- o tema escuro passou noutra abertura;
- e cada página nova pedia o ELK de novo, o que explica uma falha numa variante só [verificado, lido].

O relatório do 5a é de um passo fechado e não mudei o texto dele. A correção fica registrada aqui e na Parada 1, seção 1.2.

---

## 6. O que validar

- **O diff das 9 baterias** (`git diff docs/reports/fase-2 docs/reports/piloto-1b`): as 5 mudanças da seção 1.3, iguais nas 9.
- **[`dados/testa-elk.log`](dados/testa-elk.log):** os 9 casos da seção 2, inclusive o 404, que mudou de expectativa.
- **As rodadas:**
  - `dados/resumo-rodadas-10.txt` e `dados/resumo-rodadas-isoladas.txt`: 10, 10 e 10 seguidas, e uma de cada uma das outras 7, 945 verificações;
  - as 8 `NOVA TENTATIVA`, todas resolvidas na 2ª abertura;
  - o tropeço da seção 3.1.
- **Nada fora daqui mudou:**
  - `git status` mostra só `docs/plano/00-estado.md`, as 9 baterias e `docs/reports/baterias-2/`;
  - as fontes em `031f5d0d…`;
  - a `.studio` original igual.
- **Para o fechamento:**
  - o `00-estado.md` (o passo fechado; a falha sai de "Para acompanhar");
  - o `CLAUDE.md`, "Comandos": a forma de rodar as baterias não muda, mas a linha delas ganha a nota de que a nova tentativa agora inclui o ELK;
  - o PLANO;
  - as RD a partir de 171, que você cola.
