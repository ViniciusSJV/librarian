# Passo 5f2, Parada 1: as categorias do portão

**Sessão de código, 17/12/2026** ([spec-05f2](../../plano/spec-05f2-leitor-python.md), item 1; RD-241, RD-234). Em duas partes: a **1a**, a conferência e o plano, sem mudar nada; a **1b**, as mudanças e o portão, depois do ok do usuário.

# Parada 1a: a conferência e o plano

**Estado:** validada pelo usuário em 17/12/2026, com sim nas três decisões da seção 4 e cinco pedidos para a 1b (seção 7). O texto abaixo é o da 1a, antes das mudanças. Nada mudou em `tools/`, `crates/`, nas fixtures nem na `.studio`; o único arquivo novo é este relatório. **O portão não foi rodado.**

**Resultado:** a RT-25 é a única chamada que muda de categoria nos três projetos, e nenhuma verdade `ambigua`, mista ou não, está acima do limite.

## 1. A conferência [verificado]

Método: um script leu, para cada chamada das três fixtures, a resposta gravada na linha de base do 5f e a verdade. São 442 chamadas (171 + 70 + 201), com os 21 artefatos do Polar, e todas estão na linha de base.

| Projeto | Chamadas | Acima do limite na amostra | Acima do limite entre os artefatos | Total real na população `obj.metodo()` |
|---|---:|---|---|---:|
| Healthchecks | 171 | nenhuma | não tem | 23 de 1.956 |
| ray tracer | 70 | **RT-25** | não tem | 3 de 515 |
| Polar (recorte) | 180 + 21 | nenhuma | nenhuma | 0 de 2.501 |

**A RT-25:**
- A chamada é `child.set_transform(self.transform * child.transform())`, em `src/groups.rs:68` do ray tracer (`tools/precisao/fixtures/amostra-rt.json:557-575`).
- A resposta de hoje é `above_candidate_limit (9)`, categoria `ambigua` (`tools/precisao/linha-de-base.json:2531-2539`).
- A verdade é um `alvo` do projeto: `impl Intersectable for Object::set_transform (src/object.rs:146)`. Vai para `lacuna_acima_do_limite_projeto`.

**As verdades `ambigua`:**
- São as 7 da spec, e nenhuma é lacuna: HC-79, 140, 141, 142 e 144, PL-082 e a F23 (linha 1173) saem `homonym`.
- A única mista é a HC-79 (`tools/precisao/fixtures/amostra-hc.json:1774`). Dos 93 corpos listados nas 7, só o `Django: OutputWrapper.write` dela não tem a forma `Nome (caminho:linha)`. Essa forma separa, então, o corpo do projeto do corpo de fora. **(Corrigido na 1b, seção 7.1: a forma separa os corpos de hoje, mas não basta como regra.)**
- Toda verdade das fixtures e dos fatos tem exatamente um entre `alvo`, `externo` e `ambigua`, e todo `alvo` tem a mesma forma. Nenhuma fica sem categoria.

**A linha de base ainda vale para o código de hoje:**
- As fontes são `184761be…` (245 arquivos), as mesmas do 5f.
- Os quatro hashes da `.studio` original são os esperados: Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `polar-d2` `77d5301bfc83…` (266) e `facts.jsonl` `57a5546d…`.

## 2. O plano das mudanças

As linhas são as de hoje. O diff está pronto, fora do repositório, e aplica sem conflito.

### `tools/precisao/portao.js`

| Onde | O que muda |
|---|---|
| `:17` | `CATS` ganha as duas categorias. Os nomes das colunas passam a ficar num lugar só, usado pelas três tabelas. Entra o mínimo de 5 por fatia |
| `:71-74` | Uma função nova, `aboveLimit`, dá a fatia e a marca "mista"; o `classify` a usa na lacuna acima do limite |
| `:288`, `:294` | A marca `mista` vai para o `resultado.json`, também nos artefatos |
| `:347-356`, `:369`, `:373` | A estimativa conta quantas chamadas da amostra pesam em cada fatia. Com menos de 5, grava `null` em vez de um número |
| `:428`, `:434`, `:437-438` | As tabelas da amostra ganham as duas colunas. A segunda, a dos estratos novos, ganha também a "Fora certa", que lhe faltava desde o passo 4 |
| antes de `:447` | Uma linha nova lista as lacunas acima do limite, uma a uma, com a marca "mista" |
| `:449-453` | A tabela da estimativa ganha as duas colunas, com o N ao lado. Abaixo dela, o total real por projeto, dizendo quais chamadas cobre |
| `:482`, `:493` | Só texto: "pela do passo 4" e "pela DEC-40" viram "pela de agora" (decisão 1) |
| `:538` | Só texto: as lacunas acima do limite entram na lista do que é registrado e não reprova |
| `:544` | O teste passa a poder chamar `classify`, `aboveLimit` e `estimate` (decisão 2) |

**Não mudam:** `classifyBefore4` (`:34-57`), `classifyBefore40` (`:88-107`) e o `gate` (`:384-421`).

### Os outros arquivos

- **`tools/precisao/README.md`:** `:71-72` (a tabela das categorias, com duas linhas novas), `:78` (a verdade `ambigua` acima do limite) e `:112` (o que é registrado e não reprova). Fora da lista da spec, por coerência: a linha do `--previsao`, a regra da estimativa e, depois do `--gravar-base`, a linha da `linha-de-base.json`.
- **`tools/precisao/previsao-passo-05f2-p1.json`**, novo: só `"rt": {"RT-25": "lacuna_acima_do_limite_projeto"}`.
- **`tools/precisao/linha-de-base.json`:** só com a aprovação do usuário, no fim da 1b.

## 3. O que o plano dá, numa simulação

Não é uma rodada do portão. O `portao.js` mudado, numa cópia fora do repositório, releu o `resultado.json` da última rodada do 5f (fontes `184761be…`) e reclassificou as lacunas acima do limite.

| Caso | Resultado |
|---|---|
| Com a previsão da RT-25 | nenhum motivo de reprovação |
| Com a previsão vazia | reprova: a RT-25 mudou fora da previsão |
| Com a HC-79 a mais na previsão | reprova: prevista e não mudou |
| A regra, com verdades montadas: `alvo`; `externo`; `ambigua` só do projeto, mista e só de fora | as cinco como na RD-241, e só a mista com a marca |
| O mínimo: 4 e 5 chamadas numa fatia | 4 não projeta; 5 projeta |

**O que muda no relatório do portão:**
- **Amostra do ray tracer:** ambíguas de 2 para 1; `lacuna_acima_do_limite_projeto` de 0 para 1. Os outros dois projetos ficam iguais.
- **Estimativa do ray tracer:** ambíguas de ~3 para ~2; a fatia do projeto sai "poucas (1 na amostra)". Todas as outras projeções ficam iguais.
- **RT-25** aparece nas duas listas de diferenças contra as regras anteriores, como a spec previa.

**O diff esperado da linha de base:** a categoria da RT-25; as contagens e a estimativa do ray tracer; nos três projetos, os campos novos das duas fatias; e os ids dos runs novos.

**Por que o total real faz falta no Healthchecks** [verificado]: as 6 chamadas sorteadas do estrato acima do limite (HC-51 a HC-56) hoje saem `correta`. A estimativa projeta, por isso, as 23 lacunas reais como corretas. É o limite já escrito no README (os estratos do sorteio de 18/11/2026), e a P1 não o corrige: o total ao lado o deixa visível.

## 4. Decisões para o usuário

1. **O texto "pela do passo 4" e "pela DEC-40"** (`portao.js:482`, `:493`). Com a RT-25 na lista, a frase diria que a categoria nova veio do passo 4, o que é falso. **Recomendo** "pela de agora".
2. **Um teste da regra no repositório**, `docs/reports/passo-05f2/dados/testa-categorias.js`. Nenhum caso real exercita hoje a fatia de fora nem a mista, e a P3 depende das duas. **Recomendo** incluí-lo no commit; ele pede a mudança da linha `:544`.
3. **O N das fatias** conta só as chamadas que pesam na estimativa; uma de estrato fora da conta (por exemplo, o E10 do Polar) não entra. **Recomendo** assim, porque é o N que sustenta o número. Hoje as duas contagens dão o mesmo.

## 5. O que o usuário confere

- `tools/precisao/fixtures/amostra-rt.json:557-575`: a RT-25 e a verdade dela.
- `tools/precisao/linha-de-base.json:2531-2539`: a resposta `above_candidate_limit (9)` e a categoria `ambigua`.
- `tools/precisao/portao.js:74`: a linha que hoje dá `ambigua` ou `candidatos_falsos`.
- A seção 2, o plano, e as três decisões da seção 4.

# Parada 1b: as mudanças e o portão

**Estado:** o usuário aprovou o `--gravar-base` em 17/12/2026, com quatro pedidos para o fechamento (seção 11). As seções 6 a 10 são o texto de antes da gravação.

**Resultado:** o portão saiu **APROVADO** com a previsão da RT-25, sem nenhuma outra mudança de categoria e com 0 `link_falso` nos três projetos.

## 6. O que mudou

| Arquivo | O que mudou |
|---|---|
| `tools/precisao/portao.js` | O plano da seção 2, mais os pedidos 1 e 3 do usuário (seção 7) |
| `tools/precisao/lib.js` | Uma função nova, `projectFiles`: os arquivos do projeto. **Não estava no plano;** vem do pedido 1 |
| `tools/precisao/README.md` | As categorias novas e as mudanças fora da lista da spec (seção 7.5) |
| `tools/precisao/previsao-passo-05f2-p1.json` | Novo: só a RT-25 |
| `docs/reports/passo-05f2/dados/testa-categorias.js` | Novo: o teste da regra (seção 7.4) |

**`crates/`:** nenhuma crate mudou; as fontes continuam `184761be…` (245 arquivos). As fixtures também não mudaram.

**Conferido:** `classifyBefore4`, `classifyBefore40` e `gate` têm o mesmo texto do commit `0e035fc`, função a função.

## 7. Os cinco pedidos do usuário

### 7.1. A fatia e a marca "mista" não dependem mais só da forma

- **A regra agora:** um corpo é do projeto quando o caminho escrito nele é um arquivo que o Git rastreia na raiz do projeto (`tools/precisao/lib.js:293`, `projectFiles`; `tools/precisao/portao.js:81`, `aboveLimit`). A forma `Nome (caminho:linha)` só serve para achar o caminho.
- **Por que não a lista do grafo** [verificado]: no Polar, o grafo só tem os 269 arquivos do recorte. Das verdades `alvo` da fixture, 15 são de arquivos do projeto que estão fora dele, como a PL-187, em `polar/organization/repository.py:141`. Pelo grafo, um corpo assim contaria como "de fora" no recorte e como "do projeto" no inteiro, e a RD-241 conta com a mesma verdade nos dois.
- **Os 92 corpos com a forma apontam para arquivo do projeto** [verificado]. O método, no teste (parte 3): para cada corpo das verdades `ambigua` das fixtures e dos fatos, o caminho está no `git ls-files` da raiz do run de referência. Além disso, o corpo está declarado no grafo com o mesmo nome, caminho e linha. O 93º é o `Django: OutputWrapper.write` da HC-79, sem caminho.
- **O corpo de fora com caminho e linha** está no teste, com `sqlalchemy/sql/base.py:1553`: sozinho, dá a fatia de fora; com um corpo do projeto, dá a do projeto, com a marca "mista".

### 7.2. As PL-080, PL-084 e PL-092

**A resposta de hoje é a mesma nas três** [verificado na rodada]: `homonym (5)`, tracejada, `SAME_NAME_CANDIDATES`. As candidatas são cinco métodos `get` de outras classes: `SubscriptionService`, `ResourceServiceReader`, `JobQueueManager`, `RedisMiddleware` e `HTTPXMiddleware`. A categoria é `candidatos_falsos`, igual à marca de artefato do recorte.

**Não entram na lacuna acima do limite porque hoje não são lacuna.** As duas causas do registro do 5f (`docs/reports/passo-05f/parada-6.md:46-48`) agem em lugares diferentes:

| Causa | No recorte, que o portão mede | No Polar inteiro |
|---|---|---|
| O limite de 8 candidatas (`crates/librarian-ingest/src/extractors/mod.rs:587`, o perfil v11) | Não passa: o grafo tem 7 declarações com o nome `get` | Passa: sai `ABOVE_CANDIDATE_LIMIT` (o `registro_5e` da fixture) |
| O arquivo da verdade não lido, `polar/worker/_sqlalchemy.py` (RD-227) | A verdade não está entre as candidatas; por isso `candidatos_falsos` | A verdade não está no grafo |

**O que vem na P3** [estimativa da medição da RD-237, `docs/reports/medicao-237/parada-2.md:129`]: com os 7 arquivos lidos, entram mais duas `get`, em `polar/worker/_sqlalchemy.py:107` e `polar/order/service.py:533`. São 9, acima do limite. Se a regra não achar o alvo pela classe, as três vão para `lacuna_acima_do_limite_projeto`. A coluna "inteiro" da marca delas ainda diz `ambigua`, o nome antigo, e fica assim até a P3 (RD-241).

### 7.3. A estimativa do Healthchecks

O relatório do portão passa a dizer isso em dois lugares:
- **Na linha da tabela:** "~137 (~23 são lacunas acima do limite)", na coluna das corretas.
- **Abaixo dela:** "a estimativa acima conta em outras categorias ~23 destas 23 lacunas", com as seis sorteadas (HC-51 a HC-56, todas `correta`) e "Para as lacunas, vale o total".

**O ray tracer tem o mesmo efeito, em parte:** 3 das 4 sorteadas do estrato (RT-22 a RT-24) hoje saem `correta`, e ~2 das 3 lacunas reais estão nas corretas. O relatório o diz também. A conta é feita a cada rodada.

### 7.4. O teste não roda no CI

O CI roda só o `cargo test --workspace --locked` (`.github/workflows/ci.yml:12`). **O `testa-categorias.js` é prova desta parada,** e não uma proteção contínua. Para rodá-lo na P3, na raiz, com os três projetos e a `.studio` no disco:

```
node docs/reports/passo-05f2/dados/testa-categorias.js
```

Leva segundos, não sobe o studio e não escreve nada. Hoje sai com o código 0:
- as 7 verdades montadas (a fatia e a marca de cada uma), e a chamada sem candidata, que continua `sem_candidato`;
- o mínimo de 5 por fatia, e o N só das chamadas que pesam;
- os 92 corpos, e os `alvo` das três fixtures, todos arquivo do projeto.

### 7.5. O README: o que mudou fora da lista da spec

A spec pede `:71-72`, `:78` e `:112` (as linhas de antes; depois das mudanças, `:72-73`, `:81` e `:115`; com o fechamento, a última é `:118`), e as três mudaram. Fora dela:
1. **A linha do `--previsao`** (`:22`) cita o arquivo da P1.
2. **A seção da estimativa** ganhou um item (`:59`): o mínimo de 5, o N ao lado, o total real e o efeito no Healthchecks.
3. **A tabela das categorias** ganhou as duas linhas novas (`:76-77`). A spec citava só as linhas que mudam.
4. **Na regra da verdade `ambigua`** (`:81`), entrou como se sabe que um corpo é do projeto.

**A linha da `linha-de-base.json`** ainda não mudou: só depois do `--gravar-base` (feito; seção 11.4).

## 8. O portão

```
node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --previsao tools/precisao/previsao-passo-05f2-p1.json --fontes 184761be772fa9b27a968c18515e9dfbe2add82dc4760ac492559fa25ac4d968 --saida <pasta>
```

**Saída 0, APROVADO, em 876 s.** Relatório, `resultado.json` e saída em `C:\Users\beatl\librarian-gabaritos\passo-05f2\portao-1b\`.

| Projeto | Corretas | `link_falso` | `candidatos_falsos` | Ambíguas | Sem candidato | Fora certa | Lacuna, projeto | Lacuna, fora |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Healthchecks (171) | 87 | 0 | 15 | 17 | 33 | 19 | 0 | 0 |
| ray tracer (70) | 52 | 0 | 1 | 1 (−1) | 10 | 5 | 1 (+1) | 0 |
| Polar (180) | 43 | 0 | 33 | 26 | 35 | 43 | 0 | 0 |

- **Chamadas que mudaram de categoria:** só a RT-25.
- **Invariante do `used_by`:** 0 exceções nos três projetos.
- **Artefatos do Polar:** os 21 iguais à marca.
- **Diagnósticos do Polar:** exatamente os 7 conhecidos, na edição guardada e no run novo.
- **Uma rodada anterior foi interrompida por mim,** nos primeiros minutos: a frase nova sobre a estimativa estava errada para o ray tracer. Corrigi a frase e rodei de novo, inteira. O código não mudou durante a rodada que vale (o mesmo hash de `portao.js` e `lib.js`, antes e depois).

**A `.studio` original, depois da rodada** (igual a antes):

| O quê | SHA-256 |
|---|---|
| Healthchecks (933 arquivos) | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` |
| ray tracer (43 arquivos) | `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` |
| `polar-d2` (266 arquivos) | `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` |
| `facts.jsonl` do Healthchecks | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` |

## 9. O diff proposto da linha de base

A candidata foi montada a partir do `resultado.json` desta rodada, com os mesmos campos que o `--gravar-base` grava: `C:\Users\beatl\librarian-gabaritos\passo-05f2\portao-1b\linha-de-base-candidata.json`. Comparada campo a campo com a de hoje, estas são **todas** as diferenças:

| Onde | Antes | Depois |
|---|---|---|
| ray tracer, RT-25, `categoria` | `ambigua` | `lacuna_acima_do_limite_projeto` |
| ray tracer, contagem da amostra, `ambigua` | 2 | 1 |
| ray tracer, contagem da amostra, `lacuna_acima_do_limite_projeto` | não existia | 1 |
| ray tracer, estimativa, `ambigua` | 3 | 2 |
| Os três, estimativa, as duas fatias | não existiam | `null` (menos de 5 na amostra) |
| Os três, `estimativa_n_lacunas` (novo) | não existia | 1 na fatia do projeto do ray tracer; 0 no resto |
| Os três, `run_novo` | os ids do 5f | os desta rodada; a gravação terá os seus |

## 10. O que o usuário confere

- **A RT-25:** `src/groups.rs:68` do ray tracer. É a única linha em "Chamadas da amostra que mudaram de categoria", no `relatorio.md` da rodada.
- **A regra:** `tools/precisao/portao.js:78-88` (`aboveLimit` e o uso no `classify`) e `tools/precisao/lib.js:291-295` (`projectFiles`).
- **O README:** as linhas da seção 7.5.
- **O diff da linha de base:** a seção 9.

**Falta, depois da aprovação:** gravar a linha de base (uma rodada com `--gravar-base`), atualizar a linha dela no README, rodar o portão de novo contra a base nova, sem previsão, e o fechamento neste relatório. Depois do "validado", o commit; o push, quando o usuário pedir; e o CI verde em Ubuntu e Windows.

# Fechamento da P1

**Estado:** aguarda o "validado" do usuário, antes do commit. O portão saiu **APROVADO** contra a linha de base nova, sem previsão e sem nenhuma mudança de categoria.

## 11. Os quatro pedidos do fechamento

### 11.1. As duas rodadas e a linha de base gravada

| Rodada | Contra | Previsão | Saída | Mudanças de categoria | Tempo |
|---|---|---|---|---|---:|
| A da gravação | a linha de base do 5f | a da RT-25 | 0, **APROVADO** | só a RT-25 | 892 s |
| A final | a linha de base nova | nenhuma | 0, **APROVADO** | nenhuma | 921 s |

- **A gravada bate com a candidata aprovada** (seção 9): a diferença são três linhas, os `run_novo` dos três projetos. O SHA-256 da gravada é `9db1036aadbfa15a9cb9e5fc02101d00b32bf21fe42a56b204ab6bb6e7b78f51`, o mesmo depois da rodada final.
- **A rodada final dá o mesmo conteúdo que a gravada,** campo a campo; também só mudam os três `run_novo`.
- **Na final:** 0 `link_falso` e 0 exceções na invariante do `used_by` nos três projetos.
- **O mesmo código nas duas:** fontes `184761be…`, travadas com `--fontes`, e o mesmo hash de `portao.js` e `lib.js` antes da primeira e depois da segunda.
- As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-05f2\`, nas pastas `portao-gravar` e `portao-final`.

### 11.2. A `.studio` original depois das duas rodadas

Os quatro são os mesmos de antes do passo:

| O quê | SHA-256 |
|---|---|
| Healthchecks (933 arquivos) | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` |
| ray tracer (43 arquivos) | `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` |
| `polar-d2` (266 arquivos) | `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` |
| `facts.jsonl` do Healthchecks | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` |

### 11.3. Condição da P2 e da P3: a raiz de cada run num clone com `.git`

**A raiz de cada run tem de ficar dentro do clone do próprio projeto, com o `.git` dele.** Vale para o portão, para o `testa-categorias.js` e para qualquer script que use o `projectFiles` ou o `classify`, como os que medem o Polar inteiro na P3.

**O motivo:** numa cópia sem `.git` dentro de outro repositório, o `git ls-files` responde pelo repositório de fora, e a fatia pode sair errada sem aviso. Testado numa pasta de teste [verificado]:

| A raiz | O que o `projectFiles` devolve |
|---|---|
| Uma cópia sem `.git` dentro de outro repositório | uma lista **vazia**, sem erro: todo corpo conta como "de fora" |
| Uma pasta sem `.git` e fora de qualquer repositório | um erro do Git |

- A lista só teria arquivos do repositório de fora se ele rastreasse a própria cópia.
- **O portão não chega a esse ponto:** antes de medir, ele confere que o commit da raiz é o do run de referência, e recusa com o código 2 (`portao.js`, a conferência do `gitHead`). O risco é de quem chama as funções por fora dele.
- **Hoje os três cumprem a condição.** No Polar, a raiz é `server/`, e o `.git` fica uma pasta acima.

### 11.4. O README do portão

- **A condição da 11.3** e **os dois limites da regra** entraram na regra da verdade `ambigua`, `tools/precisao/README.md:82-84`:
  - um arquivo do projeto que o Git ainda não rastreia conta como "de fora";
  - um caminho com parênteses não casa com a forma, e o corpo conta como "de fora". Hoje, nenhum arquivo rastreado dos três projetos tem parênteses no caminho [verificado].
- **A linha da `linha-de-base.json`** agora descreve a da P1.
- A condição também está no cabeçalho do `testa-categorias.js`. O teste rodou de novo depois da gravação: saída 0.

## 12. O que vai no commit

| Arquivo | |
|---|---|
| `tools/precisao/portao.js`, `lib.js`, `README.md`, `linha-de-base.json` | mudados |
| `tools/precisao/previsao-passo-05f2-p1.json` | novo |
| `docs/reports/passo-05f2/parada-1.md`, `dados/testa-categorias.js` | novos |

Nada de `crates/`, das fixtures nem da `.studio`. O `00-estado.md` e a tabela de comandos do `CLAUDE.md` também não mudaram: o pedido limita o commit a `tools/precisao/` e ao relatório.

**A P1 só fecha depois do commit e do push, com o CI verde em Ubuntu e Windows** (RD-120). Só então começa a P2, em outra sessão.
