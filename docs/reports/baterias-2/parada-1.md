# Baterias de tela 2: Parada 1, diagnóstico da "linha não desenhada" (RD-170)

03/12/2026, sobre `0e3265e`. Passo pequeno entre o 5b e o 5c. Só leitura e execução: nenhuma bateria, nenhum arquivo de `crates/` e nenhuma ferramenta mudou. As fontes do portão seguem em `031f5d0d…` (242 arquivos), conferidas pela sonda ao compilar.

**Resumo.**
- **A causa é o suspeito 1: o ELK não chega do CDN.** O DNS de `cdn.jsdelivr.net` falha (`net::ERR_NAME_NOT_RESOLVED`) no pedido do `elk.bundled.js`; a página mostra "Não foi possível carregar o ELK" e não desenha nada.
- **As três falhas registradas têm essa assinatura** (as capturas guardadas na seção 3.1), e **a sonda reproduziu 6 em 500 rodadas**, todas com o pedido do ELK falhando por DNS. Nas outras 494, a linha estava no SVG na hora da conferência.
- **Os suspeitos 2 e 3 ficam descartados nesta medição:** a linha nunca chegou depois da conferência, e nenhuma rodada perdeu a linha com o ELK carregado.
- **A correção proposta** fica só nas 9 baterias de `docs/reports/`, e o número de verificações não muda. Há uma decisão sua (seção 5).

---

## 1. Como a vista Caminho desenha hoje, e o que as baterias esperam

### 1.1 A página [verificado, lido]

| O quê | Onde |
|---|---|
| O ELK é um `<script>` criado na hora, de `https://cdn.jsdelivr.net/npm/elkjs@0.9.3/lib/elk.bundled.js` | `crates/librarian-studio/web/index.html:6889-6895` |
| Ele é pedido **uma vez por página**: a promessa fica guardada em `elkLoading` (`??=`). Se o pedido falha, o `onerror` zera `elkLoading` e rejeita com o texto `path.elkFailed`; o próximo desenho pede de novo | `index.html:6888-6893` |
| O texto `path.elkFailed`: "Não foi possível carregar o ELK, que desenha a vista Caminho. Confira a conexão e tente de novo." | `index.html:1032` |
| `openPath` guarda a semente e chama `drawPath`; com a mesma semente e o mesmo modo, e `fresh` verdadeiro, só mostra a vista, sem desenhar de novo | `index.html:6920-6937` |
| `drawPath` escreve "Seguindo as chamadas…" na nota e esvazia o desenho | `index.html:7004-7005`; o texto em `:1162` |
| O pedido a `/api/calls` e o `loadElk()` correm juntos (`Promise.all`) | `index.html:7007-7011` |
| O layout do ELK (`elk.layout`) e, logo depois, o desenho | `index.html:7046-7049` |
| O desenho troca o SVG inteiro (`replaceChildren`) e, **no mesmo trecho síncrono**, escreve o resumo na nota | `index.html:7314` e `:7324` |
| Qualquer erro (inclusive o do ELK) vai para a nota, e o desenho fica vazio | `index.html:7051-7054` |

A primeira página é um `<script type="module">` (`index.html:2492`); o gancho que as baterias injetam troca a linha `if (location.hash === '#debug')` (`index.html:7662`), no fim desse módulo.

*Leitura minha:* como a nota só sai de "Seguindo" no mesmo trecho que põe o SVG, uma bateria que espera a nota sair de "Seguindo" não confere antes do layout terminar. A sonda conferiu isso (seção 2).

**Uma falha do script não é erro de página.** O `onerror` de um `<script>` não dispara o `pageerror` do Playwright; o erro é capturado em `drawPath` e vira texto na nota. Por isso "nenhum erro de página" passou nas três falhas, no mesmo caso [verificado: as saídas da seção 3.1 e a coluna `erros` da sonda].

### 1.2 O que as três baterias esperam antes de conferir a linha [verificado, lido]

As três usam o mesmo `edge()`:

| Passo | 2.4a | 2.4c | 2.4d-0 |
|---|---|---|---|
| Abre "o que chama?" | `tela-24a.js:74` | `tela-24c.js:79` | `tela-24d0.js:79` |
| Espera a resposta de `/api/calls` (na 2.4c e na 2.4d-0, só a da semente, RD-73) | `:73`, `:75` | `:78`, `:80` | `:78`, `:80` |
| Espera a nota sair de "Seguindo" (até 60 s) | `:76` | `:81` | `:81` |
| Espera fixa de 600 ms | `:77` | `:82` | `:82` |
| Procura a linha no SVG pelo `<title>`; se não acha, "linha não desenhada" | `:79-89` | `:85-95` | `:85-94` |

As baterias estão em `docs/reports/fase-2/dados/{2.4a,2.4c,2.4d0}/`. **As três falhas estão no laço das variantes** (tema escuro, tema claro, tela estreita), que abre **uma página nova por variante** e faz nela um único `edge()` (`tela-24a.js:161-176`, `tela-24c.js:235-250`, `tela-24d0.js:224-241`). Logo, cada variante baixa o ELK de novo.

*Correção de uma leitura anterior:* o adendo do 5a diz que a mesma verificação "passou no tema escuro, na mesma abertura" (`docs/reports/passo-05a/parada-2.md:335`). Cada variante abre a sua página (`tela-24a.js:162`); o tema escuro passou **noutra** abertura.

### 1.3 Quantas vezes as baterias pedem o ELK [verificado, lido]

Cada página nova (`page()`) pede o ELK no primeiro desenho. As 9 baterias de `docs/reports/` abrem a vista Caminho; a `tela-estado` não a abre (0 ocorrências de `openPath` ou `#pathCanvas`).

| Bateria | Páginas novas por rodada | Onde |
|---|---:|---|
| 2.1, 2.2, 2.3, 2.3b, 2.4a | 5 cada (2 línguas e 3 variantes) | o laço `lang` e o laço `v` de cada uma (ex.: `tela-24a.js:128`, `:161`) |
| 2.4c | 8 (2 e 6) | `tela-24c.js:144`, `:235` |
| 2.4d-0 | 11 (2 e 9) | `tela-24d0.js:142`, `:224` |
| 2.4d | 4 (2 e 2) | `tela-24d.js:101`, `:183` |
| g3 | 2 | `tela-g3.js:68` |
| **As 9 juntas** | **50** | |

*Leitura minha:* o RD-73 tratou a falha do CDN **na abertura**. A Parada 2 daquele passo deixou escrito que uma falha do ELK, depois da abertura, apareceria "como verificação que falha, sem nova tentativa" (`docs/reports/baterias/parada-2.md:106`). É o que aconteceu nas três vezes.

---

## 2. A sonda

[`dados/sonda-caminho.js`](dados/sonda-caminho.js) repete a sequência das variantes que falharam, com as esperas do `edge()`:
1. Abre um contexto novo do Chrome, com a mesma rota que troca o HTML (`tela-24c.js:44-53`).
2. Abre o Healthchecks como o `open()` (`tela-24c.js:63-67`).
3. Abre "o que chama?" de `Channel.notify`, a semente do caso "abstrato", `hc/api/models.py:1173`, que falhou na 2.4c.
4. Espera a resposta de `/api/calls` da semente, a nota sair de "Seguindo" e 600 ms, e procura a linha como a bateria procura.

A cada rodada ela registra:
- o pedido do ELK ao CDN (tempo e falha);
- o tempo da resposta de `/api/calls`;
- o tempo até a linha entrar no SVG, por um `MutationObserver` posto antes do `openPath`;
- se a linha estava lá na hora da conferência e a nota;
- os erros de página.

Quando a linha não está na hora da conferência, a sonda espera mais 10 s para ver se ela chega atrasada.

Ela roda sobre uma cópia da `.studio` (`L.copyStudio`), com o `target/release` das fontes `031f5d0d…`.

**Quantas rodadas, e por quê: 500.**
- Antes, houve 3 falhas em cerca de 230 páginas (os lotes do 5a e do 5b, seção 1.3), cerca de 1 em 75 [leitura: conta aproximada].
- A sonda de 01/12 viu o DNS do mesmo CDN falhar 2 vezes em 300 aberturas (`docs/reports/baterias/parada-1.md:32`).
- Com uma taxa de 1 em 100, 500 rodadas dão perto de 5 falhas esperadas. A chance de não ver nenhuma seria menor que 1 %.
- Cada rodada leva cerca de 3 s; as 500 levaram 25 min (16:29 a 16:54 UTC).

**Antes das 500, uma simulação** ([`dados/simula.log`](dados/simula.log)) força cada candidato e mostra a marca que ele deixa:

| Causa forçada (2 rodadas cada) | A linha na conferência | A nota | Erros de página |
|---|---|---|---|
| O pedido do ELK falha por DNS (`abort('namenotresolved')`) | **ausente**, e não chega em 10 s | `path.elkFailed` | 0 |
| O ELK atrasa 70 s | presente (a bateria espera a nota, até 60 s, e a nota só muda com o desenho) | o resumo | 0 |
| `/api/calls` atrasa 5 s | presente | o resumo | 0 |

Só o ELK que **falha** deixa a marca da falha. Um ELK lento acima de 60 s daria outra marca: o `waitForFunction` da nota estoura, e a bateria cai com exceção, sem "linha não desenhada" [leitura: na simulação ele chegou aos 70 s, e a sonda não tem o limite de 60 s nessa espera depois da resposta].

---

## 3. A causa, com evidência

### 3.1 As três falhas registradas [verificado: as capturas e as saídas guardadas]

Nas três, a captura feita logo depois da verificação mostra a vista Caminho vazia, com a nota "Não foi possível carregar o ELK, que desenha a vista Caminho. Confira a conexão e tente de novo." e a aba "Fluxograma: … · erro":

| Falha | A saída | A captura |
|---|---|---|
| 2.4a, 5a (adendo): "tema claro: o detalhe aparece com o texto do escopo" | `…\scratchpad\telas2\2.4a\2.4a\saida.txt:226` (a pasta temporária da sessão do 5a, ainda no disco) | `…\telas2\2.4a\2.4a\img\pt-escopo-light.png` |
| 2.4c, 5b: "tema claro, abstrato: o detalhe aparece com o texto certo" | `C:\Users\beatl\librarian-gabaritos\passo-05b\telas\2.4c\2.4c\saida.txt:455` | `…\2.4c\2.4c\img\pt-abstrato-light.png` |
| 2.4d-0, 5b: "tela estreita (390 px), classe: o detalhe aparece com o texto certo" | `C:\Users\beatl\librarian-gabaritos\passo-05b\telas\2.4d-0\2.4d-0\saida.txt:649` | `…\2.4d-0\2.4d-0\img\pt-classe-estreita.png` |

O caminho inteiro da pasta do 5a é `C:\Users\beatl\AppData\Local\Temp\claude\09139e964f85837f\987fbfbc-e626-4321-9259-4ec15f193cfe\scratchpad\telas2\2.4a\2.4a\`. As baterias não registram os pedidos, então o erro de rede dessas três não está escrito. A marca (nota `path.elkFailed`, nenhum erro de página, linha ausente) é a mesma da simulação do DNS.

### 3.2 A sonda [verificado, executado: `dados/caminho-500.jsonl` e `dados/caminho-500.log`]

| | Rodadas |
|---|---:|
| Linha no SVG na hora da conferência | **494** |
| Linha ausente | **6** (as rodadas 29, 35, 111, 112, 136 e 240) |
| Ausentes com o pedido do ELK falhando por `net::ERR_NAME_NOT_RESOLVED` e a nota `path.elkFailed` | **6 de 6** |
| Ausentes em que a linha chegou depois (esperando 10 s a mais) | 0 |
| Presentes com o pedido do ELK falhando | 0 |
| Erros de página, exceções, falhas na abertura | 0 |

Os tempos nas 494 rodadas com a linha, em ms, contados do `openPath`:

| | mín. | mediana | p95 | máx. |
|---|---:|---:|---:|---:|
| O ELK do CDN (desde o pedido) | 85 | 165 | 226 | 3.019 |
| A resposta de `/api/calls` | 660 | 702 | 760 | 3.067 |
| A linha entra no SVG | 660 | 702 | 760 | 3.067 |
| A conferência da bateria | 1.267 | 1.312 | 1.376 | 3.676 |

- **A linha entra no SVG junto com a resposta de `/api/calls`**: o ELK chega antes, e o layout leva poucos ms. A nota sai de "Seguindo" no mesmo instante (de −1 a 5 ms de diferença entre o relógio da página e o do Node). A conferência vem cerca de 600 ms depois da linha, a espera fixa.
- **Nas 6 falhas, o pedido do ELK falhou depois de 1,3 a 3,9 s**, o tempo de o DNS desistir. A resposta de `/api/calls` chegou 2 a 3 ms depois, nas seis [verificado]. *Leitura minha:* a página só registra a resposta quando o `Promise.all` termina, e a falha do DNS segura a rede do navegador nesse intervalo. Isso não muda a conclusão.

**A taxa:** 6 em 500 pedidos do ELK, 1,2 %, e em grupos: a 111 e a 112 seguidas; 5 das 6 nas primeiras 140 rodadas. *Leitura minha:* combina com períodos de falha do DNS, como em 01/12, e não com uma taxa fixa.

*Leitura minha, a conta:* com 1,2 % por página, uma rodada da 2.4d-0 (11 páginas) teria cerca de 12 % de chance de uma falha; a 2.4c (8), cerca de 9 %; a 2.4a (5), cerca de 6 %; as 9 juntas (50), cerca de 45 %. O observado nos lotes do 5a e do 5b foi menor (3 em cerca de 230 páginas). O DNS varia de um dia para o outro, e as 10 rodadas seguidas do critério de pronto dependem de a correção funcionar, não de sorte.

### 3.3 O que os suspeitos ficam

| Suspeito | Conclusão |
|---|---|
| 1. O ELK não chega do CDN | **É a causa** das três falhas registradas e das 6 da sonda |
| 2. A bateria confere antes do layout | **Descartado nesta medição.** Em 494 rodadas a linha já estava 600 ms antes da conferência; em nenhuma chegou depois. E, pela leitura, a nota que a bateria espera só muda no mesmo trecho do desenho (`index.html:7314`, `:7324`) |
| 3. Um defeito de verdade no desenho | **Não apareceu.** Nenhuma rodada perdeu a linha com o ELK carregado |

### 3.4 O que não pega

- Uma noite, nesta máquina e nesta rede. Uma semente, de uma bateria (a 2.4c). As outras baterias fazem o mesmo `edge()` ou um igual, mas outras sementes não foram sondadas.
- A sonda não mede um ELK que chega e quebra no layout (`elk.layout` rejeitado). Isso daria outra nota, com o erro do ELK, e não apareceu.

---

## 4. A correção proposta

O que a correção faz: **estender a nova tentativa por CDN da RD-73 ao ELK**, só nas 9 baterias de `docs/reports/`. A página e `crates/` não mudam, e o hash das fontes fica `031f5d0d…`. Há duas formas de fazer, e a escolha é sua (seção 5).

**Forma A, recomendada: o ELK entra na abertura.**
- O gancho de cada bateria passa a expor também o `loadElk` da página (a constante `HOOK`, ex.: `tela-24c.js:11`; é um texto da bateria, não da página).
- No `pageOnce()`, depois de a abertura dar certo, a bateria pede `__t.loadElk()` e espera.
- Se o pedido falhar, as falhas entram na mesma regra do `opened()`: todas do CDN, a bateria abre a página de novo, até 3 vezes a mais, com a linha `NOVA TENTATIVA`; qualquer outra falha para na hora.
- O resto da bateria não muda: o primeiro desenho acha o ELK já carregado (`elkLoading` guardado, `index.html:6889`) e passa pelo mesmo `drawPath`.
- O que muda nos arquivos: o `HOOK` e umas 10 linhas no `pageOnce()` (ou no `opened()`), em cada uma das 9. O `telas.js` já conta as linhas `NOVA TENTATIVA` e não muda.

**Forma B: nova tentativa no desenho, na mesma página.**
- Depois de cada espera da nota, se a nota for `path.elkFailed` e todas as falhas desde o `openPath` forem o pedido do ELK ao CDN, a bateria escreve `NOVA TENTATIVA` e desenha de novo (`openPath(id, modo, false)`), até 3 vezes a mais.
- Fica onde a vista Caminho é aberta: 13 lugares nas 9 baterias (ex.: `tela-21.js:67-69`, `tela-22.js:68` e `:110`, `tela-24d.js:65` e `:177`, `tela-g3.js:75-77`).
- O `telas.js` também não muda.

**Nas duas:**
- **O número de verificações não muda:** 945 no total, por bateria como em `tools/precisao/telas.js:16-27`. A nova tentativa não é verificação.
- **Antes das rodadas, um teste da nova tentativa**, como o `testa-abertura.js` de 01/12:
  - forçar a falha do ELK por DNS na 1ª abertura e ver a 2ª passar;
  - forçar nas 4 e ver a bateria parar;
  - forçar o ELK e outra falha juntos e ver a bateria parar na hora.
- **O critério de pronto, como pediu:** 10 rodadas isoladas seguidas sem falha na 2.4a, na 2.4c e na 2.4d-0; uma rodada isolada nas outras 7; 945 verificações; o hash das fontes conferido.

---

## 5. A decisão para você

### D1. Onde a bateria tenta de novo quando o ELK não chega

**O que é:** o ELK é a peça que desenha o fluxograma. A página só o baixa da internet quando a vista Caminho abre pela primeira vez. Às vezes (1 em 80 a 1 em 100) o endereço da internet não responde, e o fluxograma fica vazio. A bateria precisa tentar de novo nesse caso, e só nesse caso.

**Analogia:** um ensaio de orquestra em que, de vez em quando, a partitura do maestro não chega do correio. Dá para (A) conferir na porta, antes do ensaio começar, se a partitura chegou e, se não, remarcar a entrada; ou (B) começar o ensaio e, quando o maestro abrir a pasta e ela estiver vazia, pedir de novo ali, no meio da música.

| Opção | Como fica | A favor | Contra |
|---|---|---|---|
| **A (recomendada)** | O ELK entra na abertura da página: a bateria pede o ELK logo depois de abrir e usa a nova tentativa da RD-73, já validada e contada pelo `telas.js` | Uma mudança só, no mesmo lugar e com a mesma regra da RD-73, em cada bateria; não mexe nos 13 lugares onde a vista abre; a decisão de 01/12 ("a nova tentativa só na abertura") continua verdadeira | As baterias deixam de passar pelo momento em que a própria vista pede o ELK; o desenho continua passando pelo mesmo `drawPath`, com o ELK já na memória |
| B | A nova tentativa no desenho: quando a nota diz `path.elkFailed`, a bateria desenha de novo na mesma página | Mantém o caminho real da página: o ELK pedido pela vista, na hora | 13 lugares nas 9 baterias, cada um com a sua forma de abrir a vista; muda a regra de 01/12 (passa a haver nova tentativa depois da abertura) |

**Recomendo A:** é a menor mudança, reaproveita a regra que você já validou, e o que ela deixa de testar (o download da hora) é justamente a parte que vem da internet e sai no passo 8, quando o ELK fica local (RD-73).

---

## 6. O que validar

- **`docs/plano/00-estado.md:3` e a linha do passo 5b** (`:92`): o 5b fechado com o CI verde (`0e3265e`, run `47147814917`, os dois jobs `success`).
- **Este relatório**:
  - seção 1.1: as linhas da página, `index.html:6889-6895`, `:7011`, `:7314` e `:7324`;
  - seção 3.1: as três capturas, todas com a nota "Não foi possível carregar o ELK";
  - seção 3.2: 6 de 500, todas `net::ERR_NAME_NOT_RESOLVED` no pedido do ELK.
- **Os dados em [dados/](dados/):**
  - `sonda-caminho.js`;
  - `caminho-500.jsonl`, uma linha por rodada; a falha tem `"lineAtCheck":false` e `"elkFailedNote":true`;
  - `caminho-500.log`;
  - `simula.jsonl` e `simula.log`.
- **D1**: a forma A ou a B.
- **Nada mudou fora daqui:**
  - `git status` mostra só `docs/plano/00-estado.md` e `docs/reports/baterias-2/`;
  - `crates/` igual ao HEAD;
  - a `.studio` original: o Healthchecks em `cbf718d99cc6…`, conferido pela sonda antes e depois de cada corrida.

  Conferidos também ao fim desta parada: o ray tracer em `44c30cc5b50d…` e o `facts.jsonl` em `57a5546d…`.
