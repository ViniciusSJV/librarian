# Passo 3, Parada 3: a migração da `.studio` real

**Data:** 02/12/2026 (UTC). **Spec:** [spec-03-ids.md](../../plano/spec-03-ids.md), item 6. **Decisões:** RD-48, RD-116, RD-117. A Parada 2 foi validada pelo usuário e está no commit local `e4f3814` (sem push), o ponto de volta pedido.

**Marcas:** [verificado] = lido ou executado; [leitura] = conclusão minha.

**O que mudou, por crate (RD-91):** nada em `crates/`. Mudaram as chaves no portão e nas baterias (seção 3) e, fora do Git, a `.studio` (seção 2).

---

## 1. O backup do passo 0, conferido pelo manifesto [verificado]

| Conferência | Comando | Resultado |
|---|---|---|
| o backup está como foi gravado | `node docs/reports/passo-00/dados/manifesto.js C:/Users/beatl/librarian-backups/2026-11-30/studio <saída>`, comparado (`cmp`) com `studio.manifesto.txt` do backup | igual: 974 arquivos, lista `bc17afdd…`, o valor do `LEIAME.txt` do backup |
| a `.studio` de antes da migração é a do backup | o mesmo comando sobre `.studio`, comparado com o mesmo manifesto | igual: 974 arquivos, `bc17afdd…` |

As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-03\parada-3\` (`backup-studio.manifesto.txt`, `studio-antes.manifesto.txt`).

---

## 2. A migração [verificado]

**Comando** (o mesmo script do ensaio da Parada 2):
```
node docs/reports/passo-03/dados/migrar-chaves.js --studio .studio \
  --backup C:/Users/beatl/librarian-backups/2026-11-30/studio --bin target/release
```
Saída 0, "conferência: OK". **Registro:** `.studio/migracoes/2026-12-02T02-42-45-705Z-chaves.json`, fora de `projects/`: nenhum agregado de projeto muda por ele. O registro traz, por par:
- de onde, para onde e quando;
- o agregado antes e depois;
- cada arquivo, com o SHA-256 antes e depois;
- o `origin.json`;
- os arquivos que guardam a chave antiga;
- a conferência dos runs.

| De → para | Antes | Depois | Faltando | Bytes diferentes | Novos | Com a chave antiga no conteúdo | Backup igual |
|---|---|---|---|---|---|---|---|
| `healthchecks-25597e41` → `healthchecks` | 932 arquivos, `61cd25c1…` | 933, `d9959019…` | 0 | 0 | `origin.json` | 48 | sim |
| `renderer-9b78f3a9` → `raytracer` | 42, `612cdbf6…` | 43, `44c30cc5…` | 0 | 0 | `origin.json` | 0 | sim |

- **O `origin.json`** (RD-48, RD-116):
  - `healthchecks`: `opened` `C:\Users\beatl\Documents\Projetos\pilotos\healthchecks`, `git_url` `https://github.com/healthchecks/healthchecks.git`;
  - `raytracer`: `opened` `C:\Users\beatl\Documents\Projetos\renderer`, `git_url` `https://github.com/ViniciusSJV/renderer.git`;
  - os dois com `migrated_from` (a chave antiga) e `recorded_at`.
  - O agregado de depois difere do ensaio só por esse arquivo, que leva a hora.
- **Os 48 arquivos com a chave antiga** são os envios do Healthchecks (16 × `send.json`, `attempt/prepared.json`, `attempt/result.json`). Guardam o caminho absoluto de quando foram gravados. Ficam como estão (RD-117), listados no registro.
- **Os runs antigos abrem do mesmo jeito** (RD-21):

| Run | `verify-graph` antes e depois | `/api/project` (fora a chave) | `/api/turns` |
|---|---|---|---|
| `healthchecks/20261118-061046` | igual: "Graph matches verified snapshots" | igual | igual, 14 perguntas |
| `raytracer/20261118-020654` | igual: "Graph matches verified snapshots" | igual | igual, 0 perguntas |

- **As pastas antigas continuam** e não mudaram: `healthchecks-25597e41` 932, `61cd25c1…`; `renderer-9b78f3a9` 42, `612cdbf6…` (`hashProject`, depois do portão). Elas só saem com o seu "validado".
- **Enquanto as duas existem,** abrir pela pasta acha a chave nova: a busca percorre as chaves em ordem (`store.rs:319-335`), e `healthchecks` vem antes de `healthchecks-25597e41`, como `raytracer` vem antes de `renderer-9b78f3a9` [leitura, pela ordem do código].

---

## 3. As chaves no portão e nas baterias [verificado]

| Arquivo | Mudança |
|---|---|
| `tools/precisao/lib.js:8` | `DEFAULTS` = `healthchecks/20261118-061046` e `raytracer/20261118-020654` |
| `tools/precisao/README.md:15` | "Pasta `.studio` com `healthchecks` e `raytracer`" |
| `docs/reports/fase-2/dados/2.1/tela-21.js`, `2.2/tela-22.js`, `2.3/tela-23.js`, `2.3b/tela-23b.js`, `2.4a/tela-24a.js`, `2.4c/tela-24c.js`, `2.4d0/tela-24d0.js` | as três linhas que copiam e conferem a `.studio` pelas chaves |
| `docs/reports/fase-2/dados/2.4d/tela-24d.js:92` | a lista das chaves |

**O que ficou com a chave antiga, de propósito** (`git grep` depois da troca):
- `tools/precisao/fixtures/amostra-hc.json:2`, `amostra-rt.json:2`, `fatos.json:2`: as fixtures não mudam (RD-57). O portão não lê esse campo (`parada-1.md`, seção 5);
- `tools/precisao/linha-de-base.json:2989`, `:2996`, `:7675-7690`: a linha de base não foi regravada. A comparação é pelas contagens, e o portão sai APROVADO (seção 4);
- `docs/reports/fase-2/dados/2.4b/tela-24b.js:77-78`, `:173`: a 2.4b não é bateria viva (não está em `tools/precisao/telas.js:16-26`); fica como registro, com os outros scripts antigos de `docs/reports/`;
- os relatórios e dados dos passos anteriores (histórico).

**As baterias não rodaram depois da troca:** a parada pedia o portão e parar. Elas copiam só as chaves novas (que existem e têm os mesmos bytes das antigas, mais o `origin.json`). Proponho rodá-las uma vez, isoladas, no fechamento do passo (cerca de 13 min).

---

## 4. O portão sobre a `.studio` migrada [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --saida C:/Users/beatl/librarian-gabaritos/passo-03/parada-3/portao-migrada`: **saída 0, APROVADO.**
- **Fontes:** `cd9908f0…` (243 arquivos), as mesmas da Parada 2.
- **Contra a rodada da Parada 2 sobre a original,** o `resultado.json` só difere em:
  - as chaves (`editions[].projeto`, `studio_original`);
  - os ids dos runs novos e a data;
  - a identidade do binário (agora compilado sobre o commit `e4f3814`).
  - As contagens são as mesmas da linha de base.
- **As editions antigas** `healthchecks/20261118-061046` e `raytracer/20261118-020654`: `verify-graph` ok, arquivos iguais.
- **A `.studio`** (as chaves novas) ficou inalterada durante a medição.
- **A conferência das `occKey`:** 0 colisões, 0 fora de uma chamada só, 0 sem identidade. RT-24/RT-52 aparecem como a mesma `occKey` repetida na fixture.

---

## 5. O que validar

| Onde | O que deve aparecer |
|---|---|
| `.studio/migracoes/2026-12-02T02-42-45-705Z-chaves.json` | `conferencia_ok: true`; por par, `faltando` e `diferentes` vazios, `novos` só `origin.json`, os 48 arquivos em `com_a_chave_antiga`, os runs com `mesmo_verify`, `mesmo_project` e `mesmo_turns` verdadeiros |
| `.studio/projects/healthchecks/origin.json`, `.studio/projects/raytracer/origin.json` | a pasta, a URL do Git e a chave antiga |
| `C:\Users\beatl\librarian-gabaritos\passo-03\parada-3\portao-migrada\relatorio.md` | APROVADO; as tabelas iguais às da Parada 2; a seção das `occKey` |
| `tools/precisao/lib.js:8` | as chaves novas |

**Depois do seu "validado":**
1. apagar `healthchecks-25597e41` e `renderer-9b78f3a9` da `.studio` (o backup do passo 0 continua em `C:\Users\beatl\librarian-backups\2026-11-30\`);
2. rodar as 10 baterias uma vez;
3. fechar o passo: `00-estado.md`, a tabela "Estado da reestruturação" dos dois READMEs com o passo 3 "feito", o `grep` de português (já refeito na Parada 2, seção 8; refaço sobre o código final) e o commit.

---

## 6. Fechamento do passo (02/12/2026; pedidos do usuário na validação da Parada 3)

### 6.1 As pastas antigas, movidas e não apagadas [verificado]

- `healthchecks-25597e41` e `renderer-9b78f3a9` foram movidas (`mv`) de `.studio/projects/` para `C:\Users\beatl\librarian-backups\2026-12-02\studio-chaves-antigas\projects\`, com um `LEIAME.txt` ao lado.
- **Agregado antes e no destino:** o mesmo, 932 arquivos `61cd25c1…` e 42 arquivos `612cdbf6…`.
- **No registro da migração:** o destino entrou no campo `pastas_antigas` (`.studio/migracoes/2026-12-02T02-42-45-705Z-chaves.json`), com a data, a ação e o agregado no destino.
- A `.studio` ficou só com `healthchecks` e `raytracer`.

### 6.2 As baterias, depois da mudança [verificado]

**As 10, uma rodada isolada cada, depois de as pastas antigas saírem da `.studio`: todas sem falha, 945 verificações (o mesmo total do passo 2).** Assim, uma referência à chave antiga que tivesse escapado apareceria como falha. Nenhuma apareceu.

Comando: `bash docs/reports/baterias/dados/rodadas.sh C:/Users/beatl/librarian-gabaritos/passo-03/baterias-fechamento 1 2.1 2.2 2.3 2.3b 2.4a 2.4c 2.4d-0 2.4d g3 tela-estado`, de 03:07 a 03:19 UTC. Resultado por bateria: 2.1 51, 2.2 56, 2.3 84, 2.3b 102, 2.4a 88, 2.4c 193, 2.4d-0 240, 2.4d 71, g3 14, tela-estado 46 (a linha "pulada" é a parte B, como sempre). Nenhuma nova tentativa por CDN. Resumo em `C:Userseatllibrarian-gabaritospasso-03aterias-fechamentoesumo.txt`.

### 6.3 As RD-111, RD-113 e RD-114

O "Onde entra no repositório" delas cita as specs pelo nome completo: `docs/plano/spec-06-ligacoes-guardadas.md` e `docs/plano/spec-04-marca-de-teste-e-unique.md`.

### 6.4 O grep de português sobre o código final [verificado]

`node docs/reports/passo-02/dados/lits.js . <saída>`, comparado com o mesmo sobre o commit `b91f4a2` (o fim do passo 2):
- **o que entrou no back-end:** 9 literais, nenhum em português nem misturado: 5 códigos; 1 frase em inglês (`PROJECT_KEY_TAKEN`, `crates/librarian-core/src/catalog.rs:201`); 3 sem marcador, também em inglês (o `expect("occurrence node")` de `crates/librarian-ingest/src/graph.rs:223`, `:228`, e o molde do id inteiro, `crates/librarian-ingest/src/identity.rs:11`);
- **o português novo está só na página** (o pedido da chave e a tradução do erro novo), que é do front.

### 6.5 O que mudou em cada crate, no passo inteiro (RD-91)

| Crate | O que mudou |
|---|---|
| `librarian-core` | `PROJECT_KEY_TAKEN` no catálogo (136 entradas); o teste da contagem |
| `librarian-ingest` | o módulo `identity.rs` (a regra dos ids); o perfil v10 e o formato 2 da edition; os descritores nos extratores Rust e Python; os trechos de lambda e closure; a identidade e as marcas da ocorrência no grafo e no grafo v2; os testes `tests/ids_3.rs` e os de `identity.rs` |
| `librarian-studio` | a chave escolhida ao abrir (`store.rs`, `main.rs`), o `origin.json`, o pedido da chave na página (`web/index.html`); o teste da chave; uma chave por teste nos testes que medem |
| `librarian-evidence`, `librarian-graph-engine`, `librarian-llm-engine` | nada |

**Fora de `crates/`:**
- `tools/precisao/`:
  - `lib.js`: a conferência das `occKey` e as chaves novas;
  - `portao.js`: a conferência no relatório e na regra, a chave dos sintéticos e a opção `--refs`;
  - `amostra.js`: o sorteio;
  - `README.md`;
- as 8 baterias vivas de `docs/reports/fase-2/dados/` (as chaves) e a `g3` (a chave do projeto sintético);
- `docs/plano/`:
  - `decisoes.md` (RD-106 a RD-119);
  - `desenho.md`, as specs 00, 03, 04 e 06 e os exemplos do contrato (RD-109, RD-111, RD-113, RD-114);
  - `PLANO.md` (a cópia do Medir);
  - `00-estado.md`;
- os dois READMEs: o passo 3 está "feito" (RD-90).
