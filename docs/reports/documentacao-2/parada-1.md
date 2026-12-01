# Documentação 2, Parada 1: o que muda, arquivo por arquivo

**Data:** 01/12/2026. **Sessão:** parada curta de documentação, antes do passo 1. **Sobre:** `245e7ef`, árvore limpa.

**O que esta parada fez:** só leitura. Nenhum arquivo do plano, do código, das fixtures, de `crates/` ou dos originais (`.studio`, Healthchecks, ray tracer) mudou. O único arquivo novo é este relatório.

**Leu:** `CLAUDE.md`; `docs/plano/00-estado.md` inteiro; o anexo `rd-74-76.md`; o PLANO; as specs 01, 02, 03, 04, 06, 07 e 08; as RD-19, 31, 33, 45, 58 e 66 a 73 do `decisoes.md`; o contrato; a seção 10 do `desenho.md`; a classificação na linha da EFa8; os relatórios só onde uma RD os cita (`docs/reports/passo-00/parada-2.md`, os títulos; `dados/tracejadas.md`, o cabeçalho).

Legenda: **[verificado]** = lido no arquivo ou rodado nesta sessão; **[leitura]** = interpretação minha, a validar.

---

## 1. O grep da RD-74

```
git grep -n -i -e "dependência de controle" -e "classes de relação" -e "cinco classes" docs/plano/
```

**Resultado [verificado]:** nenhuma linha; saída 1. As cinco classes de relação não estão em `docs/plano/`.

**O que o grep não pega**, e uma busca mais larga para cobrir isso [verificado]: a grafia sem acento, o inglês e os nomes de cada classe. Rodei também `dependencia de controle`, `control.dependence`, `fluxo de dados`, `tipo(s) de relação` e `execução observada`. Só aparece **"fluxo de dados"**, sempre como assunto do recorte ou do CodeQL, nunca como classe de relação: `PLANO.md:45`, `decisoes.md:214`, `:466`, `:476`, `:1046`. A dependência de controle não aparece em lugar nenhum. Confirma a RD-74: só a decisão espalhada (RD-19, RD-31, RD-45, EFa8), sem lugar no PLANO nem no contrato.

---

## 2. Os pontos "a fechar" (para você validar, um por vez)

### 2.1 (RD-74) Os valores do tipo de relação

**Em linguagem fácil:** cada ligação passa a dizer *que tipo de ligação* ela é. Hoje o Librarian só calcula um tipo, "A chama B". Os outros tipos ficam na lista desde já, para o agente saber que existem e que ainda não foram calculados.

**Proposta do Claude:**

| Valor | O que quer dizer | Hoje |
|---|---|---|
| `call` | A chama B. Com um detalhe, `call_kind`: `calls` (chama), `instantiates` (cria um objeto da classe B), `decorates` (B decora A) | calculado; os três detalhes já existem no código, `crates/librarian-ingest/src/graph/v2.rs:393-402` [verificado] |
| `field_read` | A lê o campo B | **não calculado** (ver o achado 4.1) |
| `field_write` | A escreve no campo B | **não calculado** |
| `control_dependence` | B só roda se uma condição em A deixar | **não calculado**; sem data, depois do passo 8 |

A **resolução semântica** ("o tipo escrito diz que é B") e a **execução observada** ("vimos B rodar") **não** entram na lista: são a *origem* da ligação, e a origem já tem o seu campo, o `basis` do veredito (RD-19, A-muda 3).

**Um ajuste à proposta do anexo [leitura]:** escrever os valores em minúsculas (`call`, `field_read`…), e não `CALL`, `FIELD_READ`. Motivo: no contrato, as listas de valores de campo são em minúsculas (`full`, `dashed`, `followed`, `callees`), e as maiúsculas ficam para os identificadores do catálogo e para os selos (`DEPTH_LIMIT`, `REVIEWED_BY_PERSON`). Assim o agente não confunde "tipo de relação" com "aviso".

**Onde fica no contrato [leitura]:** `relation` na ligação (é da chamada, não depende do alvo); `call_kind` no veredito e em cada candidata, porque o detalhe depende do alvo (o mesmo código, `v2.rs:396-399`, só dá `instantiates` quando o alvo é uma classe).

**Para validar:** os quatro valores, em minúsculas, e o detalhe `call_kind` com `calls`, `instantiates`, `decorates`.

### 2.2 (RD-74) Como a entrega diz "esse tipo não foi calculado"

**Em linguagem fácil:** se a entrega só trouxer chamadas e ficar calada sobre o resto, o agente pode achar que "ninguém escreve nesse campo". Ela precisa dizer "não olhei".

**Proposta do Claude:** um **aviso de lacuna** (`gap`), um por tipo não calculado, em toda entrega:

```json
{ "id": "RELATION_KIND_NOT_COMPUTED", "kind": "gap",
  "message": "Relation kind not computed",
  "details": { "relation": "field_read" } }
```

Hoje sairiam três: `field_read`, `field_write`, `control_dependence`. Quando um tipo passar a ser calculado, o aviso dele some.

**Por que aviso e não selo [leitura]:** o aviso já existe no contrato (`Notice`, com `details` livre), então não cria campo novo; diz *qual* tipo falta; e é uma lacuna de verdade ("o Librarian não sabe"). Um selo é um rótulo sem detalhe e teria de mudar de sentido a cada tipo novo calculado.

**Junto:** o identificador entra na lista do catálogo do passo 2 (spec-02). A lacuna `FIELD_WRITE_NOT_DISTINGUISHED` do Python continua a da spec-05, no envelope (`spec-05:20`): é outra coisa (o leitor de Python não separa escrita de leitura), e as duas convivem.

**Para validar:** o aviso `RELATION_KIND_NOT_COMPUTED`, um por tipo, com o tipo nos detalhes.

### 2.3 (RD-74) Emenda ao contrato v0 ou um contrato v1

**Em linguagem fácil:** mudar o v0 que já foi validado, ou abrir uma versão nova.

**Recomendação: emenda ao v0.** Motivos:
- nada lê nem produz o contrato ainda [leitura, do anexo; o contrato só existe em `docs/plano/contrato/`];
- já houve emendas ao v0 depois da validação, pelo mesmo caminho: as RD-60, 62 e 63, registradas como "Ajuste da decisão N" na seção 10 do desenho (`desenho.md:103-107`) [verificado];
- um v1 agora daria a entender que houve um v0 em uso.

A emenda fica registrada como "Ajuste da decisão 74" no desenho, como as outras.

**Para validar:** emenda ao v0.

### 2.4 (RD-76) Onde fica o passo das 26 tracejadas (a)

**Em linguagem fácil:** o passo novo vem logo depois do passo 4 (que muda a régua do portão) e antes do 5.

**Recomendação: entre o 4 e o 5.** Cumpre "antes do 6" (a carga de vistos já encontra a ligação certa); o 5 não depende dele (o 5 depende de 2 e 4, `PLANO.md:26` [verificado]); e usa a classificação nova do portão que o passo 4 traz. Muda uma dependência: o passo 6 passa a depender de "3, 4, 4b e 5" (hoje "3, 4 e 5", `PLANO.md:27`).

**Para validar:** entre o passo 4 e o passo 5; o passo 6 depende dele.

### 2.5 (RD-76) O nome do passo

**Recomendação:** **passo 4b, "O tipo escrito nas tracejadas (a)"**, com a spec `docs/plano/spec-04b-tipo-escrito.md`.

**Por que "4b" e não renumerar [leitura]:** renumerar (o 5 vira 6 etc.) muda os nomes das specs 05 a 08 e deixa errado todo "passo 5", "passo 6"… já escrito nas RD, que não se editam. "4b" segue o costume do projeto (2.4b, 2.4c).

**Para validar:** o número "4b", o nome e o nome do arquivo.

---

## 3. As mudanças, arquivo por arquivo

Cada linha citada é de hoje [verificado]. O texto novo é a proposta, a escrever na Parada 2 depois da sua validação. Onde depende dos pontos da seção 2, está escrito com a recomendação.

### 3.1 `docs/plano/decisoes.md`

- `:1` título: `(RD-1 a RD-73)` → `(RD-1 a RD-76)`.
- `:3` estado: acrescentar ao fim da lista "; RD-74 a RD-76 na documentação 2 (01/12/2026)".
- **Depois de `:999`** (fim da RD-73, antes do `---`): as RD-74, 75 e 76, com o texto do anexo **sem mudança** (só o título "Decisão N" vira "## RD-N", como nas outras). Em cada uma:
  - no lugar de cada lista "A fechar", o texto do anexo fica, e entra logo depois **"Fechado na documentação 2, Parada 1 (usuário, 01/12/2026):"** com o que você validar;
  - ao fim, a linha **"Onde entra no repositório:"**. Propostas:
    - RD-74: `docs/plano/contrato/delivery-v0.schema.json` e a cópia em `docs/plano/desenho.md` (seção 10, "Ajuste da decisão 74"); `docs/plano/PLANO.md` (as cinco classes); as specs dos passos 2 e 7; `docs/reports/documentacao-2/` (commit da documentação 2).
    - RD-75: `docs/plano/PLANO.md` ("Depois do passo 8") (commit da documentação 2).
    - RD-76: `docs/plano/PLANO.md` (o passo 4b); `docs/plano/spec-04b-tipo-escrito.md` (nova); `docs/plano/spec-04-marca-de-teste-e-unique.md`; `docs/plano/00-estado.md` (commit da documentação 2).

### 3.2 `docs/plano/contrato/delivery-v0.schema.json` e a cópia em `docs/plano/desenho.md` (RD-74)

As duas cópias são idênticas hoje (`diff` do bloco JSON do desenho contra o arquivo: sem diferença) [verificado]; mudam juntas, para continuarem idênticas.

- `Link` (`:120-156`): `relation` entra em `required` (`:122`) e nas propriedades:
  ```json
  "relation": {
    "description": "Relation kind (decision 74). Only 'call' is computed; the delivery declares each kind not computed with a RELATION_KIND_NOT_COMPUTED gap. Semantic resolution and observed execution are origins (verdict.basis), not relation kinds",
    "enum": ["call", "field_read", "field_write", "control_dependence"]
  },
  ```
- `verdict` (`:126-148`) e `Candidate` (`:101-119`): uma propriedade opcional
  ```json
  "call_kind": {
    "description": "For relation 'call', per target (decision 74): today's call graph relation",
    "enum": ["calls", "instantiates", "decorates"]
  }
  ```
- `Notice.details` (`:73`): ganha a descrição `"For RELATION_KIND_NOT_COMPUTED: { relation } (decision 74)"`.
- `desenho.md`, depois de `:107` (o ajuste da decisão 63): um parágrafo novo:
  > **Ajuste da decisão 74:** cada ligação diz o tipo de relação (`relation`: `call`, `field_read`, `field_write`, `control_dependence`), com o detalhe `call_kind` (`calls`, `instantiates`, `decorates`) por alvo. Só `call` é calculado; a entrega declara cada tipo não calculado com uma lacuna `RELATION_KIND_NOT_COMPUTED`, o tipo nos detalhes. A resolução semântica e a execução observada são origens (`basis`), não tipos de relação. Emenda ao v0 (nada o consome ainda).

### 3.3 `docs/plano/PLANO.md`

- `:5` fontes: `(RD-1 a RD-72)` → `(RD-1 a RD-76)`.
- `:21` passo 0, coluna RD: acrescentar "RD-66 a RD-72 (o que o passo decidiu)".
- `:22` passo 1, coluna RD: acrescentar "RD-73 (a `tela-estado` ganha a nova tentativa por CDN)".
- `:23` passo 2, coluna RD: acrescentar "RD-74 (o tipo de relação no schema e o aviso dos tipos não calculados no catálogo)".
- `:24` passo 3, coluna RD: acrescentar "RD-66, RD-67, RD-69 (os descritores conferidos no passo 0)".
- **Depois de `:25`** (passo 4), linha nova:
  > | **4b. O tipo escrito nas tracejadas (a)** | Separar as 26 tracejadas da verdade validada em que a régua sabe o tipo (RD-72) em "tipo escrito no código" e "tipo só inferido"; só as de tipo escrito viram linha cheia, as outras ficam tracejadas com o motivo declarado. | RD-72, RD-76 | 4 |
- `:27` passo 6, "Depende de": `3, 4 e 5` → `3, 4, 4b e 5`; coluna RD: acrescentar "RD-69 (os 40 pares identificáveis)".
- `:28` passo 7, coluna RD: acrescentar "RD-74 (o tipo de relação na entrega)".
- `:29` passo 8, coluna RD: acrescentar "RD-73 (terceiros sem CDN)".
- `:17`: "Cada passo tem uma spec…" fica; acrescentar "(o 4b, feito na documentação 2)".
- **Depois de `:31`** (as notas para as specs), seção nova:
  > ## As cinco classes de relação (RD-74)
  >
  > Cada ligação da entrega diz o tipo de relação (`relation`, no contrato v0). A lista é fechada; o que o Librarian ainda não calcula fica na lista e a entrega o declara como lacuna (`RELATION_KIND_NOT_COMPUTED`), para a ausência não parecer "não existe".
  >
  > | Classe | No contrato | Hoje | Quando |
  > |---|---|---|---|
  > | Chamada | `call` (`calls`, `instantiates`, `decorates`) | calculada (`graph/v2.rs:393-402`) | no schema no passo 2; na entrega no passo 7 |
  > | Resolução semântica (o tipo, o import, o escopo) | não é tipo de relação: é a origem da ligação (`basis`) | a regra de hoje | o `basis` fechado no passo 2 (RD-58) |
  > | Fluxo de dados (leitura e escrita de campo) | `field_read`, `field_write` | não calculado: a regra não resolve campo (EFa8); o Python não separa escrita de leitura (RD-45) | depois do passo 8, com o parser do Ruff (RD-33, RD-45) e antes do recorte (RD-31) |
  > | Dependência de controle | `control_dependence` | não calculada | sem data, depois do passo 8 |
  > | Execução observada | não é tipo de relação: é a origem "observada" (RD-19) | não existe | com o agente de experimentos, depois do passo 8 |
- "Depois do passo 8", tabela (`:41-50`), duas linhas novas no fim:
  > | **A dependência de controle**, como tipo de relação calculado | RD-74 | Sem data. Até lá, a entrega a declara como não calculada. |
  >
  > | **Normalizar e deduplicar os fatos do acervo** com um modelo ajustado (fine-tuning), num agente | RD-75 | Ideia sem data, junto do agente do acervo (RD-15, RD-34). Só com um acervo grande; antes, medir se o modelo sem ajuste dá conta; treino só com equivalências confirmadas por pessoa. Não vale para as ligações. |

### 3.4 `docs/plano/spec-01-remocao.md` (RD-73)

- `:5` "Lê junto": acrescentar "[docs/reports/baterias/parada-2.md](../reports/baterias/parada-2.md) (a nova tentativa por CDN)".
- `:13` RD que cumpre: acrescentar "RD-73 (a `tela-estado` ganha a nova tentativa por CDN)".
- **Depois de `:45`** (a linha das duas baterias que saem), linha nova na tabela:
  > | A abertura da página na `tela-estado`, que fica: hoje sem a nova tentativa por CDN | `crates/librarian-studio/tests/tela/tela-estado.js` (`page.goto` em `:43` e `:286`; a Parada 1 confere) | muda: ganha a mesma nova tentativa das 9 baterias de `docs/reports/` (só quando todas as falhas da abertura são de `cdn.jsdelivr.net`; até 3 vezes; `NOVA TENTATIVA` na saída), aqui porque o passo já muda o hash das fontes (RD-73) |
- `:65` critério: `(na forma decidida no passo 0)` → `(na forma do CLAUDE.md, "Comandos"; RD-71, RD-73), a tela-estado já com a nova tentativa por CDN`.
- `:79` risco da `tela-estado`: acrescentar "; a nova tentativa entra junto, sem mudar o número de verificações".

### 3.5 `docs/plano/spec-02-ingles-e-catalogo.md` (RD-74)

- `:13` RD que cumpre: acrescentar "RD-74 (o tipo de relação no schema)".
- **Depois de `:20`** (o item 1 do catálogo), um subitem:
  > - **o tipo de relação** (RD-74): o `relation` da ligação (`call`, `field_read`, `field_write`, `control_dependence`) e o `call_kind` (`calls`, `instantiates`, `decorates`) já estão no schema v0 (emenda da documentação 2); este passo põe no catálogo o aviso `RELATION_KIND_NOT_COMPUTED` (tipo `gap`, o tipo nos detalhes) e confere que o código produz os três `call_kind` com esses nomes (hoje o `relation` de `graph/v2.rs:393-402`). Também entra na lista o motivo das tracejadas de tipo só inferido do passo 4b (nome na Parada 1, junto dos outros).
- `:57` (o portão lê o `relation`): acrescentar "Os valores do `relation` de hoje viram o `call_kind` com os mesmos nomes; o leitor do portão não muda por isso."

### 3.6 `docs/plano/spec-03-ids.md` (RD-66, RD-67, RD-69)

- `:5` "Lê junto": "As respostas das conferências do passo 0 (descritores, lambda e closure, trait do `impl`, unidade de coluna)" → "As respostas das conferências do passo 0: [parada-1.md](../reports/passo-00/parada-1.md) (a régua do Rust pelo índice SCIP, RD-67; o Python sem índice, RD-66) e [parada-2.md](../reports/passo-00/parada-2.md), seção 1 (RD-69)".
- `:13` RD que cumpre: acrescentar "RD-66, RD-67, RD-69 (as respostas do passo 0)".
- `:29` descritores, troca por:
  > - Descritores por linguagem, como o passo 0 conferiu:
  >   - **Rust** (a régua é o índice SCIP do rust-analyzer 1.98.1, RD-67): na biblioteca, o caminho de módulo, como o desenho supunha. Nos binários (`src/bin/`), nas cenas (`caps/`) e nos testes de integração (`tests/`), o índice não distingue os alvos de compilação (`main().` é o mesmo símbolo em 18 arquivos): ali entra o caminho do arquivo ou o nome do alvo de compilação; a escolha e o detalhe na Parada 1 deste passo, com a conferência de colisão (RD-69).
  >   - **Python** (sem índice SCIP: o scip-python 0.6.8 não carrega no Windows, RD-66): a convenção suposta no desenho, sem indexador para conferir; a reserva é o caminho do arquivo (RD-47). Uma tentativa com o scip-python num contêiner Docker, antes deste passo, fica a critério do usuário (RD-66).
- `:32` (o trait do `impl`): "na escrita que o passo 0 conferiu no rust-analyzer" → "na escrita do rust-analyzer: o trait num segundo colchete, com os genéricos (`Mul<Self>` e `Mul<Tuple>` separados; RD-69)".
- `:33` (símbolos sem nome): "Como o extrator trata isso hoje é a resposta do passo 0." → "O extrator de hoje já não dá símbolo a lambda nem a closure e põe a chamada de dentro na função de fora, como o desenho quer (RD-69); a marca `INSIDE_LAMBDA` é trabalho novo deste passo."
- `:34` (a ocorrência): "na unidade que o passo 0 conferiu no SCIP" → "em bytes UTF-8 no Rust (`position_encoding` 1 do índice, RD-67); no Python, sem conferência (RD-66): a unidade fica declarada na Parada 1".
- `:63` critério: "Se o SCIP virou régua no passo 0: os descritores…" → "No Rust (RD-67): os descritores do Librarian casam com os do índice nos casos da amostra; os que não casam, listados com o motivo (entre eles, o código fora de um `cfg` ativo, que o índice não tem: 33 chamadas em `renderer/src/count.rs:116`). No Python, sem índice (RD-66), essa conferência não se aplica; vale a de colisão."
- `:74` risco: "depende do passo 0; a reserva é o caminho do arquivo" → "no Rust, conferida (RD-67, RD-69); no Python, sem conferência (RD-66); a reserva é o caminho do arquivo".

### 3.7 `docs/plano/spec-04-marca-de-teste-e-unique.md` (RD-72, RD-76)

- `:5` "Lê junto": acrescentar "[docs/reports/passo-00/parada-2.md](../reports/passo-00/parada-2.md), seção 2 (as tracejadas por causa, RD-72)".
- **Depois de `:40`** ("O que não muda"), um item novo:
  > - **As 26 tracejadas (a)** (RD-72: o tipo está disponível para a régua e a regra não o lê): continuam tracejadas aqui. São do passo 4b (RD-76), que vem logo depois e usa a classificação nova do portão deste passo.
- Ver o achado 4.2 (a RD-76 manda tirar "onde entram as 26 (a)" das conferências, e a frase não está lá).

### 3.8 `docs/plano/spec-04b-tipo-escrito.md` (nova, RD-76)

Texto proposto inteiro no apêndice A.

### 3.9 `docs/plano/spec-06-ligacoes-guardadas.md` (RD-69)

- `:5` "Lê junto": acrescentar "[docs/reports/passo-00/parada-2.md](../reports/passo-00/parada-2.md), seção 1, RD-55 (os 40 pares)".
- `:13` RD que cumpre: acrescentar "RD-69 (os 40 pares são identificáveis)".
- `:39`: "se o passo 0 os achou identificáveis (RD-55)" → "identificáveis, como o passo 0 conferiu (RD-69; `docs/reports/passo-00/dados/pares.json`): PH-28 e PH-33 (`src/patterns.rs:230`, `:256`) pelo começo do texto, porque a fixture o guarda cortado em 70 caracteres".

### 3.10 `docs/plano/spec-07-percurso-e-entrega.md` (RD-74)

- `:13` RD que cumpre: acrescentar "RD-74 (o tipo de relação de cada ligação; os tipos não calculados declarados)".
- `:37` (as ligações da entrega): "(identidade, prova, veredito, visto, `traversal`, selos)" → "(identidade, prova, tipo de relação, veredito com o `call_kind`, visto, `traversal`, selos)".
- `:38` (os avisos): acrescentar "; em toda entrega, um `RELATION_KIND_NOT_COMPUTED` por tipo de relação não calculado (hoje `field_read`, `field_write`, `control_dependence`; RD-74)".
- Critério, depois de `:61`: "Toda ligação da entrega sai com `relation: call` e o `call_kind`; toda entrega traz os três avisos dos tipos não calculados."

### 3.11 `docs/plano/spec-08-front-simples.md` (RD-73)

- `:13` RD que cumpre: acrescentar "RD-73 (terceiros sem CDN)".
- **Depois de `:29`**, item novo em "O que muda":
  > 8. **Terceiros sem CDN** (RD-73): o front não pede nada a `cdn.jsdelivr.net`. O three.js sai com a cidade 3D e não precisa de cópia local; o que o front simples precisar de terceiros, como o ELK do fluxograma, vem de cópia local servida pelo studio. Hoje a página importa os dois de lá (`index.html:403-407`, o three.js; `:7474`, o ELK), e a abertura da página trava quando o DNS do CDN falha (RD-73).
- `:53` ("Também:"): acrescentar "a página não pede nada a um CDN".

### 3.12 Na Parada 2, depois de escrito o resto

- `docs/plano/00-estado.md`: "Atualizado em"; "Decisões: 76"; uma linha "Documentação 2: fechada em 01/12/2026" com o que entrou; "Próximo trabalho": só o passo 1 (com autorização do usuário), e a ordem dos passos com o 4b; "Registrado para as specs": sai (passa a entrar), ou vira uma linha dizendo onde cada item entrou.
- `CLAUDE.md:3`: `(RD-1 a RD-73)` → `(RD-1 a RD-76)` [verificado que é a única menção do intervalo fora do plano].

---

## 4. Achados que o pedido não previu

1. **Nem `field_read` sai hoje, nas duas linguagens.** O anexo diz que no Python não sai `field_write`. Mas a regra não resolve campo em nenhuma linguagem (classificação, EFa8, `classificacao.md:347`); no código, a regra só junta os nomes de atributo (`crates/librarian-ingest/src/resolve.rs:1577-1584`) [verificado]; para `Check.status`, o grafo dá 252 usos `name`, todos com 3 candidatas, nenhum ligado (MAP-O118, `docs/reports/mapeamento/08-percurso-envelope.md:577`) [verificado, o relatório]. Por isso a proposta 2.2 declara `field_read` e `field_write` como não calculados nas duas linguagens, e a `FIELD_WRITE_NOT_DISTINGUISHED` continua a lacuna própria do envelope do Python (spec-05). *Leitura:* não muda a decisão; só a deixa exata.
2. **A spec-04 não tem "onde entram as 26 (a)" nas conferências.** A RD-76 manda tirá-lo, mas a lista das conferências (`spec-04:71-76`) não o traz [verificado]: o 00-estado registrou o item (`00-estado.md:37`), e a spec nunca foi mudada. Proposta: não há o que tirar; entra a linha de "O que não muda" (3.7).
3. **O desenho tem uma cópia inteira do schema** (seção 10), idêntica ao arquivo do contrato [verificado, `diff`]. A emenda muda as duas, para continuarem iguais (3.2).
4. **Nenhum validador de JSON Schema está instalado** [verificado]: não há `ajv` em `tools/precisao/node_modules`, nem um pacote `jsonschema` no `Cargo.lock`; o Python não está no PATH. Na Parada 2 posso conferir, só com o Node já instalado, que o JSON é válido, que as cópias do contrato e do desenho são iguais e que todo `$ref` aponta para um `$defs` que existe. **A validação contra o meta-schema 2020-12 e o exemplo da HC-76** (como a sessão de documentação fez, `desenho.md:95`) pedem um validador: decisão sua se instalo um (ex.: `ajv` numa pasta temporária, fora do repositório) ou se fica a conferência parcial.
5. **O motivo das tracejadas "tipo só inferido" do 4b** precisa de um identificador do catálogo, e o catálogo fecha no passo 2, antes do 4b (RD-54: fechado por versão). Proposta: a spec-02 já o põe na lista (3.5), com o nome decidido na Parada 1 do passo 2.
6. **A RD-75 não toca no contrato nem nas specs:** só o PLANO (3.3).

---

## 5. O que validar nesta parada

- Os cinco pontos da seção 2, um por vez.
- O texto proposto em cada arquivo da seção 3 e a spec nova do apêndice A.
- O achado 4.4: instalar um validador temporário (fora do repositório) ou ficar com a conferência parcial.

---

## 6. As respostas do usuário

### Ponto 1 (01/12/2026): validado com três ajustes

Valores em minúsculas: ok.

**Ajuste 1, o nome do campo.** `relation` colide [verificado]. O código já tem um campo `relation`, com os valores `calls`, `instantiates` e `decorates` (`crates/librarian-ingest/src/graph/v2.rs:356`, `:393-402`, `:591`), e é esse campo que o portão e o gabarito leem (`tools/precisao/portao.js:51`, `:53`, `:76`, `:168`, `:250`; `lib.js:120`; `gabarito/librarian.js:93`; `gabarito/medir.js:394`). Proposta: **`relation_kind`** no contrato. O `relation` de hoje corresponde ao `call_kind`, com os mesmos valores, e o leitor do portão não muda.

**Ajuste 2, uma condição no schema.** Se `relation_kind` é `call`, o `call_kind` é obrigatório; nos outros tipos, é proibido. A forma proposta, dentro do `Link`:
```json
"if": { "properties": { "relation_kind": { "const": "call" } }, "required": ["relation_kind"] },
"then": { "properties": { "verdict": {
  "if": { "properties": { "target": { "$ref": "#/$defs/SymbolId" } }, "required": ["target"] },
  "then": { "required": ["call_kind"] },
  "properties": { "candidates": { "items": { "required": ["call_kind"] } } } } } },
"else": { "properties": { "verdict": {
  "not": { "required": ["call_kind"] },
  "properties": { "candidates": { "items": { "not": { "required": ["call_kind"] } } } } } } }
```
Onde o `call_kind` é exigido: no veredito, quando o alvo é um símbolo do projeto; em cada candidata. Na lacuna não há alvo nem candidatas, então não há onde pôr o `call_kind`. Quando o alvo é `OUT_OF_PROJECT`, o `call_kind` é opcional [leitura]: o código de hoje só sabe que a chamada cria um objeto (`instantiates`) olhando o nó do alvo (`v2.rs:396`), e uma chamada para fora não tem nó. Esse ponto entra para a sua validação.

**Ajuste 3, a saída da `FIELD_WRITE_NOT_DISTINGUISHED`.** Pendente de uma pergunta (seção 6.1).

### 6.1 Um caso que o ajuste 3 não previu

O que está verificado:
- **Como ligação, nenhuma relação de campo é calculada hoje**, nas duas linguagens: a regra não resolve campo (EFa8; `resolve.rs:1577-1584`).
- **O envelope faz outra conta.** Ele junta os campos que o dono lê e procura quem escreve neles (`crates/librarian-ingest/src/owner.rs:172-230`). No Rust, essa busca acha escritores de verdade: pelo receptor dentro do dono, pelo tipo escrito do receptor e pelo literal do dono (`receiver_in_owner`, `receiver_type`, `owner_literal`). No Python, não acha nenhum, porque o extrator grava a leitura e a escrita de campo do mesmo jeito.
- **É desse caso do Python que a `FIELD_WRITE_NOT_DISTINGUISHED` trata**, na spec-05 (`spec-05:20`, `:55`, `:61`), pela RD-45.

A pergunta é onde a lacuna sai. Duas leituras:
- **A (recomendada):** ela sai só do assunto da RD-74, o tipo de relação na entrega; lá, o "não calculado" do ponto 2 cobre a leitura e a escrita. No envelope do Python, continua como está na spec-05 (RD-45).
- **B:** ela sai também da spec-05. Aí o envelope do Python precisa de outro motivo. Esse motivo não pode ser "não calculado", porque o envelope do Rust calcula a escrita. Na prática, B reabre a RD-45 e pede uma RD nova.

### 6.2 Respostas de 01/12/2026: ajustes do ponto 1 e o ponto 2

- **Ajuste 1:** `relation_kind`, ok. Para não escrever a lista duas vezes, os valores ficam num `$defs`, o `RelationKind` (`call`, `field_read`, `field_write`, `control_dependence`).
- **Ajuste 2:** ok. Na ligação para fora, o `call_kind` é opcional, com esta descrição no schema:
  > `"For relation_kind 'call': required on a project-symbol target and on every candidate; forbidden for other kinds. On an OUT_OF_PROJECT target it may be absent, and absence there means 'not determined', never 'calls' (decision 74)"`
- **Ajuste 3: A.** A `FIELD_WRITE_NOT_DISTINGUISHED` sai só do assunto da entrega (RD-74) e fica no envelope do Python (spec-05, RD-45). Com isso, a spec-05 não muda.
- **Ponto 2:** validado o aviso `RELATION_KIND_NOT_COMPUTED`, um por tipo, com o tipo nos detalhes, mas **não** como `gap`. Um `gap` entra no ciclo da lacuna, e "não calculado" não tem evidência a pedir. O aviso usa o `kind` que o contrato já dá aos limites.
  - **O `kind` dos limites é `cut`** [verificado]. Os dois valores do `kind` estão no contrato, `delivery-v0.schema.json:68` (a cópia no desenho, `desenho.md:186`). O `DEPTH_LIMIT` e o `NODE_LIMIT` são `cut` (`spec-07:32`; RD-60, `decisoes.md:831-832`).
  - **O que muda no schema [leitura]:** hoje, o único dado próprio de um `cut` é o `continue_from`, "por onde continuar" (`schema:74-78`). Aqui não há por onde continuar: o `continue_from` fica proibido nesse aviso, e o ciclo da lacuna fica de fora pela descrição.
  - **A forma proposta**, no `Notice`:
    ```json
    "if": { "properties": { "id": { "const": "RELATION_KIND_NOT_COMPUTED" } }, "required": ["id"] },
    "then": {
      "description": "Relation kind not computed by this Librarian version (decision 74): a scope limit, kind 'cut'. It does not enter the gap cycle (there is no evidence to ask for) and has no continue_from",
      "properties": {
        "kind": { "const": "cut" },
        "details": { "type": "object", "required": ["relation_kind"],
                     "properties": { "relation_kind": { "$ref": "#/$defs/RelationKind" } } }
      },
      "required": ["details"],
      "not": { "required": ["continue_from"] }
    }
    ```
  - **O que isso pede no código:** o percurso e o ciclo leem o `kind` e o `id`. O passo 7 (spec-07) não pode contar esse `cut` como corte do percurso, porque não há `continue_from`.

### 6.3 Ponto 3 (01/12/2026): corrigir o v0, com duas condições

Corrigir o v0, registrado como "Ajuste da decisão 74" na seção 10 do desenho.

**Condição 1, os exemplos de entrega que ficam inválidos.** Procurei por `"examples"` no schema e por `"certainty"`, `"traversal"`, `"contract_version"` e `"kind": "gap"/"cut"` em `docs/plano/` e no resto do repositório; também por "exemplo" junto de entrega, contrato, schema e HC-76 [verificado]:
- **Não há nenhum exemplo de entrega gravado no repositório.** O schema não tem `examples`; fora das duas cópias do schema, nenhum arquivo tem `"certainty"` ou `"traversal"`.
- **Dois exemplos são citados, mas não estão gravados:**
  - `docs/plano/desenho.md:95`: "um exemplo com a HC-76 (tracejada com visto, seguida) passa";
  - `docs/plano/decisoes.md:859` (RD-62): "o exemplo `Vec::len` passa".
  
  Com o `relation_kind` obrigatório, os dois deixariam de passar: falta o `relation_kind: "call"` na ligação, falta o `call_kind` em cada candidata da HC-76 e, no `Vec::len` (linha cheia para fora), o `call_kind` é opcional. Como não estão no repositório, não há arquivo a corrigir.
  
  **Proposta para a Parada 2:**
  - refazer os dois como arquivos, em `docs/plano/contrato/exemplos/` (`hc-76.json` e `vec-len.json`), já com `relation_kind`, `call_kind` e os três avisos `RELATION_KIND_NOT_COMPUTED`;
  - validá-los contra o schema, se houver validador (achado 4.4).
  
  O desenho e a RD-62 não mudam: a RD não se edita, e a frase do desenho é um registro do que foi conferido. O ajuste da decisão 74 diz que os exemplos foram refeitos e onde estão.
- **Uma lista de campos que não é exemplo, mas fica incompleta:** `spec-06:27` enumera o veredito guardado (certeza, `basis`, alvo, candidatas, motivo, evidência) sem o tipo de relação e sem o `call_kind`. Proposta: acrescentar "o tipo de relação (`relation_kind`) e, na chamada, o `call_kind` por alvo e por candidata (RD-74)". O mesmo vale para `spec-07:37`, que já está na seção 3.10.

**Condição 2, a regra na RD-74.** Na transcrição, no bloco "Fechado na documentação 2, Parada 1":
> **Emenda ao v0, com prazo:** corrigir o v0 só vale enquanto nenhum código lê ou grava o contrato. A partir do primeiro que o fizer (o passo 2 ou o 7, o que vier primeiro), qualquer mudança vira versão nova (usuário, 01/12/2026).

A mesma regra vai, em uma linha, no "Ajuste da decisão 74" do desenho, onde a próxima pessoa que mudar o schema vai olhar.

### 6.4 Ponto 4 (01/12/2026): entre o 4 e o 5, com duas condições

O lugar está validado: entre o passo 4 e o 5, e o 6 passa a depender de "3, 4, 4b e 5".

**Condição 1: o passo 5 cita alguma das 26 (a)? Não.** Como procurei [verificado]:
- **A lista das 26:** tirei da tabela validada `docs/reports/passo-00/dados/tracejadas.md`, as linhas com causa `a` (`awk` na coluna "Causa"). Saíram 26 linhas, com os ids (HC-109, HC-59, HC-108, PH-2, PH-30, RT-29/PH-32, RT-26, RT-10/PH-39, RT-19, PH-40, PH-31, PH-27, PH-29, PH-38, PH-25, PH-23, PH-35, PH-26, PH-28, PH-33, RT-60/PH-37, RT-21, RT-17, RT-18, PH-36, RT-20), os arquivos com a linha e o texto chamado.
- **Na spec-05:** um `grep` pelos ids, pelos arquivos e pelos nomes chamados (`check_token`, `can_accept`, `to_dict`, `equivalent`, `material(`, `submatrix`, `.hit(`, `check.ping`/`Check.ping`) e por "tracejad". Só uma linha bate: `spec-05:61`, "O envelope de `Check.ping` sai com `FIELD_WRITE_NOT_DISTINGUISHED` para `status`…". O `Check.ping` é o alvo da HC-108 (`smtpd.py:91`), mas essa expectativa é sobre os campos que o `Check.ping` lê, não sobre quem o chama: o envelope busca quem escreve nos campos lidos pelo dono (`owner.rs:172-230`). Não depende de a HC-108 ser cheia ou tracejada.
- **Nas fixtures que não são de ligações:**
  - `fatos.json`, os 26 fatos, só do Healthchecks: o portão os classifica pelas chamadas que cada fato afirma (`portao.js:268-285`). Nenhuma chamada de fato tem a linha de uma das 4 (a) do Healthchecks (38, 626, 91, 585); a única com `check.ping` é a F6, na linha 255, que é a HC-76 e não está entre as (a).
  - `niveis.json`: só projetos sintéticos (`tools/precisao/sinteticos/`), e não aparece nenhum dos nomes chamados.
- **Em `tools/precisao/`:** nenhuma menção a "passo 5" ou "spec-05".

**O que a busca não pega:**
- **O que o passo 5 ainda vai escrever.** O `answer-v0.schema.json` e as contagens da Parada 1 dele não existem; se a sessão do passo 5 escolher como exemplo uma das 26, a dependência nasce lá.
- **Dependências indiretas.** Uma expectativa sobre o envelope de um símbolo cujos "quem chama" incluam uma das 26 não cita a chamada pelo nome. Na spec-05 só há a do `Check.ping` (acima), e "quem chama" é do passo 7, não do 5.
- **No `fatos.json`, o casamento foi pela linha e pelo texto,** porque a fixture não guarda o arquivo (ele vem do `facts.jsonl` da `.studio`, `portao.js:271`). Uma chamada na mesma linha de outro arquivo apareceria e teria de ser olhada à mão; não apareceu nenhuma.

Conclusão: o passo 5 continua dependendo de "2 e 4"; não passa a depender do 4b.

**Condição 2: duas marcas.**
- **Na spec-04b,** uma linha em "Por que":
  > As 26 tracejadas (a) da RD-72 não são os 26 fatos aprovados por agente da RD-24 e da RD-65: os números coincidem, e nada mais.
- **Nos exemplos refeitos:** a marca vai no nome do arquivo e num `LEIAME.md` da pasta, e não num campo de comentário. O motivo [verificado]: a entrega e as ligações têm `additionalProperties: false` (`delivery-v0.schema.json:302`, `:155`), então um campo de comentário tornaria o exemplo inválido. Os nomes:
  - `docs/plano/contrato/exemplos/hc-76.refeito-2026-12-01.json`;
  - `docs/plano/contrato/exemplos/vec-len.refeito-2026-12-01.json`;
  - `docs/plano/contrato/exemplos/LEIAME.md`, com: "Refeitos em 01/12/2026 (documentação 2, RD-74); não são os exemplos conferidos na época (`desenho.md:95`; RD-62, `decisoes.md:859`), que não foram gravados."

---

## Apêndice A: `docs/plano/spec-04b-tipo-escrito.md` (texto proposto)

```markdown
# Spec do passo 4b: o tipo escrito nas tracejadas (a)

**Estado:** documentação 2, a validar pelo usuário (01/12/2026).

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md), [spec-04](spec-04-marca-de-teste-e-unique.md) (a classificação nova do portão). Relatório [docs/reports/passo-00/parada-2.md](../reports/passo-00/parada-2.md), seção 2, e a tabela [dados/tracejadas.md](../reports/passo-00/dados/tracejadas.md) (as 68 tracejadas por causa).

## Objetivo

Das 26 tracejadas da verdade validada em que a régua sabe o tipo e a regra não o lê (causa (a), RD-72), fazer virar linha cheia só as que têm o **tipo escrito no código**; as de **tipo só inferido** continuam tracejadas, com o motivo declarado. Sem dedução: nenhum caminho falso.

## RD que cumpre

RD-72 (as 26 (a)), RD-76 (o passo próprio; só o tipo escrito; sem dedução). Também o selo `WRITTEN_TYPES_ONLY` (RD-63): o Librarian continua lendo só tipos escritos.

## Por que (as medições)

- 68 tracejadas na verdade validada; 26 de causa (a): 4 no Healthchecks, 22 no ray tracer, todas tracejadas "por nome" (`tracejadas.md`, tabela do topo).
- Limite do método (RD-72): a régua diz que o tipo existe, não onde está escrito; (a) quer dizer "o tipo está disponível", não necessariamente "escrito".
- As outras causas não são deste passo: (a') despacho, 7 (ler o tipo não acaba com a tracejada); (b) tipo de fora, 33; (c) sem tipo, 1; (–) a régua não diz, 1.

## O que muda

1. **A separação** (Parada 1): cada uma das 26 vai para "tipo escrito no código" (anotação, construtor, retorno escrito, parâmetro tipado…; com o `ARQUIVO:linha` de onde o tipo está escrito) ou "tipo só inferido" (com o motivo: onde a régua o deduziu e por que a regra não tem onde lê-lo).
2. **A regra lê o tipo escrito** nos padrões que a separação achar (só eles): a ligação vira linha cheia, com o `basis` `type` e a evidência de onde o tipo está escrito.
3. **As de tipo só inferido** ficam tracejadas, com o motivo declarado por um identificador do catálogo (o nome entra na lista do passo 2).
4. **Os testes** do extrator e da regra para cada padrão novo, com um caso do Healthchecks e um do ray tracer quando houver.

## O que não muda

- As fixtures e a verdade validada (RD-57, RD-21).
- As causas (a'), (b), (c) e (–).
- Nenhum tipo deduzido (RD-76): o que não está escrito não vira linha cheia.
- O percurso, o visto e o contrato.

## Paradas da sessão de implementação

- **Parada 1 (a separação e a previsão, só leitura):** as 26, uma a uma, em "tipo escrito" ou "tipo só inferido", com o `ARQUIVO:linha` e o motivo; os padrões de leitura que a regra precisa; **a previsão em toda a população**, não só nas 26: quantas ligações de cada projeto mudam de tracejada para cheia por padrão, e uma amostra delas fora da verdade validada para conferir que nenhuma vira linha cheia falsa. Pare para o usuário validar a separação e a previsão.
- **Parada 2 (o código):** a regra, os testes, o portão (com a classificação do passo 4), as baterias, o relatório comparando o medido com o previsto.

## Critério de pronto

- As 26 separadas e validadas pelo usuário.
- Toda (a) de tipo escrito sai linha cheia, com o alvo certo; toda (a) de tipo só inferido sai tracejada, com o motivo.
- Nenhum link falso de linha cheia novo no portão; toda mudança de categoria está na previsão da Parada 1.
- `cargo test --workspace --locked` passa; as baterias passam ou a mudança delas está explicada.
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

Segundo passo que muda ligações de propósito: com a classificação nova do passo 4, as (a) de tipo escrito passam de "tracejada com o alvo certo entre as candidatas" a "linha cheia certa"; nenhuma chamada some; `link_falso` não sobe. Toda diferença fora da previsão reprova.

## Riscos

- **Um padrão de leitura vale fora das 26:** a regra muda para todas as chamadas, não só para a amostra. Por isso a previsão em toda a população e a amostra fora da verdade validada na Parada 1.
- **A fronteira entre "escrito" e "inferido"** pode ter casos de dúvida (ex.: o tipo escrito num lugar e a variável reatribuída depois): na dúvida, fica tracejada e vai para a lista do usuário.
- **O motivo novo no catálogo**: se o nome não entrou no passo 2, pede versão nova do catálogo (RD-54).

## Conferências do usuário

- A separação das 26 e a previsão (Parada 1).
- Os casos de dúvida entre "escrito" e "inferido".
```
