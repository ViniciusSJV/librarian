# Desenho: ids, ligação guardada e contrato de entrega
 
**Item 3 da pauta de 30/11/2026** (`claude/passagem-de-sessao-30-11.md`). Montado decisão a decisão com o usuário; cada decisão vai também para `claude/decisoes-a-registrar.md`. Vai ao repositório na sessão de documentação (specs dos passos 3, 5, 6, 7 e 8).
 
**Estado:** fechado em 30/11/2026 (decisões 47 a 58; ajustado pelas decisões 60, 62 e 63).
 
## Ordem das decisões
 
1. Forma do id de identidade — **decidido (decisão 47)**
2. A chave do projeto dentro do id — **decidido (decisão 48)**
3. Nomes repetidos no mesmo arquivo e símbolos sem nome (lambda, função aninhada) — **decidido (decisão 49)**
4. A ocorrência: bytes ou linha e coluna (MAP-Q28) — **decidido (decisão 50)**
5. A identidade da ligação (MAP-Q27) — **decidido (decisão 51)**
6. O registro da ligação guardada: origem, certeza, evidência, motivo, visto, "a revisar" (decisões 9, 27, 35) — **decidido (decisão 52)**
7. A ponta "não seguida", o pedido de continuar e o "seguir todas" (decisão 36) — **decidido (decisão 53)**
8. A lista de lacunas e recusas com identificador fixo em inglês (decisões 20, 38, 45) — **decidido (decisão 54)**
9. MAP-Q30 (os 40 `pares`), Q31 (grafo inteiro no front), Q32 (quando remapear as fixtures) — **decidido (decisões 55, 56, 57)**
10. O contrato de entrega em JSON Schema — **v0 validado (decisão 58)**
## 1. O id de identidade (decisão 47)
 
- **Forma:** gramática de símbolo do SCIP, legível: `librarian <linguagem> <projeto> . <descritores>`.
  - Ex.: `` librarian python healthchecks . `hc.api.models`/Check#ping(). `` (o módulo entre crases pela gramática do SCIP; o exemplo sem crases da decisão 47 foi corrigido pela RD-109)
  - O `.` ocupa o lugar da versão (valor vazio no SCIP): a versão não entra (decisão 29).
- **Descritores:** na convenção de cada indexador (scip-python, rust-analyzer), para a régua casar com o Librarian pelos descritores, sem tradução. O casamento é pelos descritores, não pela linha inteira (o primeiro pedaço é `librarian`).
  - **A conferir no passo 0** (decisão 30): se a convenção dos indexadores é a suposta (módulo com pontos no Python; caminho de módulo no Rust). Se não bater, os descritores caem para o caminho do arquivo.
- **Id de prova:** o id de hoje (fonte + conteúdo + tipo + bytes) continua, guardado junto (decisão 18).
- **O que muda a identidade:** renomear o símbolo, movê-lo de arquivo ou de módulo → identidade nova; os fatos e os vistos da antiga ficam "a revisar", não somem. Mudar o corpo ou as linhas acima → só o id de prova muda.
- **Tamanho:** se incomodar, um hash da forma legível só como chave interna; a identidade é a forma legível.
## 2. A chave do projeto (decisão 48)
 
- Nome curto escolhido pela pessoa ao abrir o projeto (ex.: `healthchecks`, `raytracer`): minúsculas, números e hífen; único na instalação (nome repetido é recusado).
- Origem (URL do Git, se houver, e commit) gravada à parte, fora do id, para a auditoria.
- Mudar o nome é migração explícita, com registro.
- A `.studio` passa a usar o mesmo nome como chave (spec do passo 3).
## 3. Nomes repetidos e símbolos sem nome (decisão 49)
 
- **Papel primeiro:** getter, setter ou deleter da property (Python); o trait do `impl` (Rust).
- **Ordem só sem papel** (`x().`, `x(+1).`), com marca; mudou a ordem → fatos e vistos "a revisar".
- **Lambda e closure:** sem identidade própria; dentro da função que as contém, só com o id de prova; a chamada de dentro aparece como da função de fora, com a marca "dentro de lambda".
- **A conferir no passo 0:** como o extrator de hoje trata lambda e closure; como o rust-analyzer escreve o trait do `impl`.
## 4. A ocorrência (decisão 50; MAP-Q28)
 
- **Identidade:** identidade do dono (símbolo que contém a chamada) + texto chamado + ordem dentro do dono. Ex.: "em `views/ping().`, a 1ª chamada `check.ping`".
- **Prova:** faixa de bytes + hash do trecho; linha e coluna derivadas dos bytes.
- **Fixtures:** casam pela prova em bytes direto no commit congelado (HC `6c05a7a`); sem conversão.
- **Visto (decisão 35):** cai só quando a própria função muda; nova chamada igual acima, na mesma função → "a revisar" (marca da decisão 49).
- **Chamada fora de função** (decisão 58): o dono é o módulo (descritor de módulo do SCIP, ex.: `` `hc.api.urls`/ ``; RD-109). O módulo é dono só do que não tem símbolo em volta: a chamada dentro de uma variável do módulo tem a variável como dono (RD-113).
- **A conferir no passo 0:** unidade de coluna do SCIP (UTF-8, UTF-16 ou UTF-32).
## 5. A identidade da ligação (decisão 51; MAP-Q27)
 
- **Uma ligação por chamada:** identidade = identidade da ocorrência (decisão 50); o `candidate_edge` não é herdado.
- **Veredito dentro:** cheia (1 alvo); tracejada (candidatas + "fora do projeto"); lacuna (sem alvo, com motivo).
- **Visto:** qual candidata a pessoa confirmou, ou "fora do projeto".
- **"Quem chama X":** índice montado das ligações guardadas, lido ao contrário (decisão 40); não é segundo registro.
## 6. O registro da ligação guardada (decisão 52)
 
- **Veredito da regra** (na edição, imutável): certeza, origem, candidatas, motivo (identificador fixo), evidência lida pela regra.
- **Visto** (registro à parte, só de acréscimo): identidade da ligação; quem, quando, commit, origem (`HC-76`…), candidata confirmada ou "fora do projeto"; prova do momento (hash do trecho do dono, lista de candidatas).
- **Validade calculada ao ler:** prova e candidatas iguais → válido; diferentes → "a revisar". Nada é apagado.
- **Desfazer:** novo registro "visto retirado", com quem e por quê.
- **Só de pessoa:** o portão recusa visto vindo de agente; a observação em execução é a origem "observada" (decisões 19 e 41), nunca visto.
## 7. A ponta "não seguida", continuar e "seguir todas" (decisão 53)
 
- **Ponta "não seguida":** tracejada sem visto → identidade da ligação, candidatas, motivo.
- **Continuar:** o agente manda uma ou mais escolhas (ligação, candidata); o percurso segue só dali; selo "veio por tracejada sem visto, escolhida pelo agente". Um pedido = uma das 3 tentativas do ciclo da lacuna.
- **"Seguir todas":** opção do pedido, desligada por padrão; selo "por tracejada sem visto" em cada nó alcançado assim; limites valem; cortes declarados com o ponto de onde continuar.
## 8. Lacunas, cortes e recusas (decisão 54)
 
- **Tipos:** `gap` (não sabe), `cut` (limite), `refusal` (portão de claims); ampliados pela decisão 60 com `error` (pedido malformado, registro ilegível) e `adjustment` (correção da conferência). Selos à parte (ponto 10).
- **Entrada:** identificador `UPPER_SNAKE` em inglês, tipo, frase curta em inglês, detalhes estruturados.
- **Catálogo único e versionado;** enum fechado por versão do contrato; identificador desconhecido → "lacuna desconhecida".
- **Lista inicial (proposta):** `NO_CANDIDATE_IN_PROJECT`, `OUT_OF_PROJECT_DISCARDED`, `ABOVE_CANDIDATE_LIMIT`, `FILE_NOT_READ`, `FIELD_WRITE_NOT_DISTINGUISHED`, `DYNAMIC_ACCESS`, `DASHED_NOT_FOLLOWED`, `DEPTH_LIMIT`, `NODE_LIMIT`, `QUERY_MISMATCH`, `REVIEWER_MISSING`, `REVIEW_BY_AGENT`, `PERMISSION_NOT_GRANTED`. Inventário completo: sessão de documentação; nomes finais: passo 2.
## 9. MAP-Q30, Q31 e Q32
 
### 9a. Os 40 `pares` (decisão 55; MAP-Q30)
 
- **Régua:** o portão ganha leitor; mede candidatas "não pode rodar" que a regra ainda mostra.
- **Carga inicial:** novo tipo de entrada no registro de vistos, "candidata descartada" (só de pessoa, mesma prova, mesmo "a revisar"); entram os 36 "não pode rodar".
- **Percurso:** ligação continua tracejada; candidata marcada "descartada por pessoa"; o "seguir todas" não a segue e declara.
- Os 4 "pode rodar" ficam só na régua.
- **Ressalva:** conferir na fixture se a chamada e a candidata são identificáveis; senão, só régua.
### 9b. O front sem o grafo inteiro (decisão 56; MAP-Q31)
 
- Busca de nó no servidor (nome ou arquivo, em páginas); vizinhança sob demanda pelas ligações guardadas.
- Índice navegável pelo servidor: pastas → arquivos → símbolos, em páginas.
- `/api/graph` inteiro sai da página; grafo completo só como exportação pedida de propósito.
### 9c. As fixtures não mudam (decisão 57; MAP-Q32)
 
- Não há o que remapear: as fixtures não guardam id (MAP-O104) e casam pela `occKey`, que é a prova da ocorrência (decisão 50). São verdade validada, usadas pelo portão e pelo gabarito.
- Ficam intocadas.
- **Passo 3:** o portão confere que cada `occKey` vira uma identidade de ocorrência sem colisão; `amostra.js` sorteia pela `occKey`.
- **Passo 6:** a carga dos vistos é gerada por script e validada pelo usuário antes de gravar.
## 10. O contrato de entrega (v0, decisão 58)
 
Só a **entrega** (Librarian → agente) e o **pedido** que a provoca. A resposta do agente em claims continua no formato de hoje (decisões 20 e 26); as mudanças dela vão na spec do passo 5. Conferido localmente: o schema é válido (JSON Schema 2020-12) e um exemplo com a HC-76 (tracejada com visto, seguida) passa.
 
**Resumo do pedido:** projeto; nós de entrada (identidades); entrega (`cards_without_facts`, `cards_with_person_facts`, `whole_path`; o recorte por relevância fica para depois do passo 8); direção (`callees`, `callers`, `both`); limites (profundidade 1 a 6, até 120 nós); `follow_all_dashed` (padrão falso); `continue_from` (pares ligação, candidata); ciclo (pergunta, tentativa 1 a 3); permissões da resposta (`inference`, `hypothesis`, `edits`).
 
**Resumo da entrega:** o pedido de volta com o hash; projeto (chave e origem); edição; nós (identidade, prova, trecho, marca de teste com o critério, fatos quando pedidos, selos); ligações (identidade, prova, veredito imutável, visto, como o percurso a tratou, selos); avisos do catálogo (lacuna e corte; decisão 60), com o ponto de onde continuar nos cortes; selos da entrega inteira; o estado do ciclo; a referência ao schema da resposta.
 
**Validado com dois ajustes (decisão 58):** a chamada fora de função tem o módulo como dono; o `reason` é obrigatório só na tracejada e na lacuna (na cheia, o `basis` basta).
 
**Ajuste da decisão 60 (MAP-Q39):** o catálogo tem cinco tipos (`gap`, `cut`, `refusal`, `error`, `adjustment`); a entrega leva só `gap` e `cut`; `refusal` e `adjustment` vão no resultado do portão de claims; `error`, na resposta de erro das rotas.
 
**Ajuste da decisão 62 (MAP-Q41):** a linha cheia aceita o alvo `OUT_OF_PROJECT` quando a regra sabe que a chamada vai para fora (ex.: receptor de tipo de fora); o `basis` e a evidência dizem por quê; o percurso não segue e a ligação aparece como ponta "fora do projeto". O portão compara com a verdade `externo` das fixtures.
 
**Ajuste da decisão 63 (MAP-Q42):** cinco selos novos, que valem para a evidência inteira, entram no próprio v0: `NOT_ATOMIC_SNAPSHOT` (fontes não lidas num instante único), `NOT_SIGNED` (hashes conferem consistência, não autenticidade), `MECHANICAL_CHECK_ONLY` (conferência mecânica, não de sentido), `WRITTEN_NAMES_ONLY` (só nomes escritos), `WRITTEN_TYPES_ONLY` (só tipos escritos, sem inferência). Os outros textos de escopo de hoje saem ou viram lacuna local (relatório 09).

**Ajuste da decisão 74 (documentação 2, 01/12/2026):** cada ligação diz o tipo de relação (`relation_kind`: `call`, `field_read`, `field_write`, `control_dependence`); o nome não é `relation` porque o código já usa `relation` para `calls`, `instantiates` e `decorates` (`graph/v2.rs:356`, `:393-402`), que viram o `call_kind`. O `call_kind` é obrigatório no `call` (no alvo do projeto e em cada candidata) e proibido nos outros tipos; no alvo `OUT_OF_PROJECT` pode faltar, e ali a falta quer dizer "não determinado", nunca `calls`. Só `call` é calculado; a entrega declara cada tipo não calculado com o aviso `RELATION_KIND_NOT_COMPUTED`, de tipo `cut` (o dos limites), com o tipo em `details.relation_kind`, sem `continue_from` e fora do ciclo da lacuna. A resolução semântica e a execução observada são origens (`basis`), não tipos de relação. **Emenda ao v0, com prazo:** o v0 aceita correções até o fim do passo 2; no passo 2, só as que a decisão 58 deixou abertas ("Para depois", acima: o catálogo e o `basis` como listas fechadas); qualquer outra mudança no contrato, no passo 2 ou depois, é versão nova. Os exemplos conferidos na época (o da HC-76, acima; o `Vec::len` da decisão 62) não foram gravados; os refeitos estão em `contrato/exemplos/`.

**Ajuste da decisão 77 (documentação 2, 01/12/2026):** o `traversal` ganha `out_of_project`, exigido quando o alvo é `OUT_OF_PROJECT` e só aí; o `not_followed` fica só para a tracejada sem visto. `not_followed`, `followed_by_agent_choice`, `followed_all_dashed` e `not_followed_discarded` só valem com a certeza `dashed`, por condição no schema; o visto válido não é conferido pelo schema. Cada valor do `traversal` tem a sua descrição no schema. Emenda ao v0, dentro do prazo da decisão 74.

**Ajuste da decisão 78 (documentação 2, 01/12/2026):** o `traversal` ganha `gap`, a lacuna ("gap: no target to follow; the gap cycle applies"), exigido quando a certeza é `gap` e proibido nos outros casos. O nome segue a certeza da lacuna. Emenda ao v0, dentro do prazo da decisão 74.

**Ajuste da decisão 79 (documentação 2, 01/12/2026):** o `traversal` ganha `cut`: a ligação existe, mas o percurso parou nela por `DEPTH_LIMIT` ou `NODE_LIMIT`. Permitido na linha cheia para um nó do projeto e na tracejada que seria seguida; proibido na lacuna e no alvo `OUT_OF_PROJECT`. A ligação entra na entrega; o aviso do corte a aponta pelo `at_link`; o nó de destino está no `continue_from` do aviso. O `not_followed` não cobre o corte. O schema não confere essa ligação cruzada: é critério do passo 7. Emenda ao v0, dentro do prazo da decisão 74.
 
**Para depois:** fechar no schema o catálogo (decisão 54) e o `basis` como listas fechadas, no passo 2, depois do inventário; identificar a pessoa do visto (`by`) quando o Librarian for a uma empresa.
 
**Propostas do Claude que não saíram de decisão (validadas junto com o v0):**
- os nomes das três entregas e das direções;
- a lista fechada de selos: `REVIEWED_BY_PERSON`, `VIA_DASHED_AGENT_CHOICE`, `VIA_DASHED_FOLLOW_ALL`, `INSIDE_LAMBDA`, `ORDER_DEPENDENT_IDENTITY`, `SOURCE_DESCRIBES_CODE_NOT_EXECUTION`, `NO_RELEVANCE_SELECTION` (os dois últimos vêm dos textos de escopo do bundle, MAP-O77) e `FACTS_APPROVED_BY_AGENT` (para os 26 fatos de laboratório, decisão 24, se algum dia forem entregues);
- o estado do fato na entrega: `current` ou `stale` (id de prova igual ou diferente do da aprovação);
- o `traversal` `not_followed_discarded` (candidata descartada por pessoa, decisão 55);
- o pedido volta inteiro na entrega, com o hash, para a auditoria (registro imutável da pergunta, decisão 20);
- os limites do pedido têm o teto de hoje (6 e 120); tirar o teto (decisão 2) fica para depois.
```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "librarian/delivery/v0",
  "title": "Librarian delivery contract v0",
  "$defs": {
    "SymbolId": {
      "description": "Identity (decision 47): 'librarian <language> <project> . <descriptors>'",
      "type": "string",
      "pattern": "^librarian (python|rust) [a-z0-9-]+ \\. .+$"
    },
    "ProjectKey": { "type": "string", "pattern": "^[a-z0-9-]+$" },
    "Proof": {
      "description": "Proof of a symbol or occurrence (decisions 18, 50); lines are derived from bytes",
      "type": "object",
      "required": ["proof_id", "path", "start_byte", "end_byte", "start_line", "end_line", "excerpt_sha256"],
      "properties": {
        "proof_id": { "type": "string" },
        "path": { "type": "string" },
        "start_byte": { "type": "integer", "minimum": 0 },
        "end_byte": { "type": "integer", "minimum": 0 },
        "start_line": { "type": "integer", "minimum": 1 },
        "end_line": { "type": "integer", "minimum": 1 },
        "excerpt_sha256": { "type": "string" }
      },
      "additionalProperties": false
    },
    "OccurrenceId": {
      "description": "Occurrence identity = link identity (decisions 50, 51)",
      "type": "object",
      "required": ["owner", "callee_text", "order"],
      "properties": {
        "owner": { "$ref": "#/$defs/SymbolId" },
        "callee_text": { "type": "string" },
        "order": { "type": "integer", "minimum": 1 }
      },
      "additionalProperties": false
    },
    "Seal": {
      "description": "Seals (closed list per contract version)",
      "enum": [
        "REVIEWED_BY_PERSON",
        "VIA_DASHED_AGENT_CHOICE",
        "VIA_DASHED_FOLLOW_ALL",
        "INSIDE_LAMBDA",
        "ORDER_DEPENDENT_IDENTITY",
        "SOURCE_DESCRIBES_CODE_NOT_EXECUTION",
        "NO_RELEVANCE_SELECTION",
        "FACTS_APPROVED_BY_AGENT",
        "NOT_ATOMIC_SNAPSHOT",
        "NOT_SIGNED",
        "MECHANICAL_CHECK_ONLY",
        "WRITTEN_NAMES_ONLY",
        "WRITTEN_TYPES_ONLY"
      ]
    },
    "RelationKind": {
      "description": "Relation kind of a link (decision 74), closed list. Only 'call' is computed; the delivery declares each kind not computed with a RELATION_KIND_NOT_COMPUTED notice. Semantic resolution and observed execution are origins (verdict.basis), not relation kinds",
      "enum": ["call", "field_read", "field_write", "control_dependence"]
    },
    "CallKind": {
      "description": "For relation_kind 'call', per target (decision 74): required on a project-symbol target and on every candidate; forbidden for other kinds. On an OUT_OF_PROJECT target it may be absent, and absence there means 'not determined', never 'calls'",
      "enum": ["calls", "instantiates", "decorates"]
    },
    "CatalogId": {
      "description": "Gap or cut identifier, closed list of contract v0 (decisions 54, 60, 97). An agent that meets an id it does not know (a later contract version) reads it as an unknown gap",
      "enum": [
        "ABOVE_CANDIDATE_LIMIT",
        "BEHAVIOR_NOT_EXTRACTED",
        "BYTE_BUDGET_LIMIT",
        "CFG_NOT_EVALUATED",
        "DASHED_NOT_FOLLOWED",
        "DECORATOR_NOT_EVALUATED",
        "DEPTH_LIMIT",
        "DISPATCH_BODIES",
        "DYNAMIC_ACCESS",
        "EXCERPT_BYTE_LIMIT",
        "FEWER_HITS_THAN_REQUESTED",
        "FIELD_WRITE_NOT_DISTINGUISHED",
        "FIELD_WRITE_RECEIVER_UNKNOWN",
        "FIELD_WRITER_NOT_FOUND",
        "FILE_NOT_READ",
        "FILE_TYPE_NOT_EXTRACTED",
        "ITEM_LIMIT",
        "LIST_NOT_RECOGNIZED",
        "MACRO_NOT_EXPANDED",
        "NODE_LIMIT",
        "NO_CANDIDATE_IN_PROJECT",
        "NO_LEXICAL_EVIDENCE",
        "OWNER_CONTEXT_LIMIT",
        "RECEIVER_TYPE_NOT_WRITTEN",
        "RELATION_KIND_NOT_COMPUTED",
        "SAME_NAME_CANDIDATES",
        "SINGLE_SAME_NAME_CANDIDATE",
        "TEST_CODE_LEFT_OUT",
        "TEST_ONLY_CANDIDATE",
        "TYPE_REFERENCE_AMBIGUOUS"
      ]
    },
    "Basis": {
      "description": "Where the rule verdict comes from (decisions 58, 62, 95): the written name, the caller receiver and container, the receiver written type, the file imports, or the definition the caller scope binds the name to. A person review is not a basis (review); observed execution is not computed (decision 19)",
      "enum": ["name", "receiver", "type", "import", "scope"]
    },
    "Notice": {
      "type": "object",
      "required": ["id", "kind", "message"],
      "properties": {
        "id": { "$ref": "#/$defs/CatalogId" },
        "kind": {
          "description": "The delivery carries gaps and cuts only; refusal and adjustment go in the claims gate result, error in route error responses (decision 60)",
          "enum": ["gap", "cut"]
        },
        "message": { "type": "string" },
        "at_node": { "$ref": "#/$defs/SymbolId" },
        "at_link": { "$ref": "#/$defs/OccurrenceId" },
        "details": {
          "description": "For RELATION_KIND_NOT_COMPUTED: { relation_kind } (decision 74)",
          "type": "object"
        },
        "continue_from": {
          "description": "For cuts: where the agent may continue (decision 2)",
          "type": "array",
          "items": { "$ref": "#/$defs/SymbolId" }
        }
      },
      "additionalProperties": false,
      "if": { "properties": { "id": { "const": "RELATION_KIND_NOT_COMPUTED" } }, "required": ["id"] },
      "then": {
        "description": "Relation kind not computed by this Librarian version (decision 74): a scope limit, kind 'cut'. It does not enter the gap cycle (there is no evidence to ask for) and has no continue_from",
        "properties": {
          "kind": { "const": "cut" },
          "details": {
            "type": "object",
            "required": ["relation_kind"],
            "properties": { "relation_kind": { "$ref": "#/$defs/RelationKind" } }
          }
        },
        "required": ["details"],
        "not": { "required": ["continue_from"] }
      }
    },
    "Review": {
      "description": "Person review joined from the append-only log (decisions 52, 55)",
      "type": "object",
      "required": ["state"],
      "properties": {
        "state": { "enum": ["none", "valid", "to_review"] },
        "confirmed": {
          "oneOf": [
            { "$ref": "#/$defs/SymbolId" },
            { "const": "OUT_OF_PROJECT" }
          ]
        },
        "by": { "type": "string" },
        "at": { "type": "string", "format": "date-time" },
        "project_commit": { "type": "string" },
        "source": { "type": "string" }
      },
      "additionalProperties": false
    },
    "Candidate": {
      "type": "object",
      "required": ["target"],
      "properties": {
        "target": { "$ref": "#/$defs/SymbolId" },
        "call_kind": { "$ref": "#/$defs/CallKind" },
        "discarded_by_person": {
          "type": "object",
          "required": ["by", "at", "source"],
          "properties": {
            "by": { "type": "string" },
            "at": { "type": "string", "format": "date-time" },
            "source": { "type": "string" },
            "state": { "enum": ["valid", "to_review"] }
          },
          "additionalProperties": false
        }
      },
      "additionalProperties": false
    },
    "Link": {
      "type": "object",
      "required": ["id", "relation_kind", "proof", "verdict", "review", "traversal", "seals"],
      "properties": {
        "id": { "$ref": "#/$defs/OccurrenceId" },
        "relation_kind": { "$ref": "#/$defs/RelationKind" },
        "proof": { "$ref": "#/$defs/Proof" },
        "verdict": {
          "description": "Rule verdict, immutable in the edition (decisions 9, 52)",
          "type": "object",
          "required": ["certainty", "basis"],
          "if": { "properties": { "certainty": { "enum": ["dashed", "gap"] } } },
          "then": { "required": ["reason"] },
          "properties": {
            "certainty": { "enum": ["full", "dashed", "gap"] },
            "basis": { "$ref": "#/$defs/Basis" },
            "target": {
              "description": "Full links only; OUT_OF_PROJECT when the rule knows the call goes outside (decision 62)",
              "oneOf": [
                { "$ref": "#/$defs/SymbolId" },
                { "const": "OUT_OF_PROJECT" }
              ]
            },
            "call_kind": { "$ref": "#/$defs/CallKind" },
            "candidates": { "type": "array", "items": { "$ref": "#/$defs/Candidate" } },
            "out_of_project_possible": { "type": "boolean" },
            "reason": { "$ref": "#/$defs/CatalogId" },
            "evidence": { "type": "array", "items": { "$ref": "#/$defs/Proof" } }
          },
          "additionalProperties": false
        },
        "review": { "$ref": "#/$defs/Review" },
        "traversal": {
          "description": "How the traversal treated the link (decisions 35, 36, 53, 55, 77, 78, 79)",
          "oneOf": [
            { "const": "followed", "description": "Full link to a project node, or dashed link with a valid person review (decision 35)" },
            { "const": "not_followed", "description": "Only a dashed link without a valid review (decision 36): the traversal stops here by rule. A stop by DEPTH_LIMIT or NODE_LIMIT is cut, not this value (decision 79)" },
            { "const": "followed_by_agent_choice", "description": "Dashed link followed from the agent continue_from request (decision 53)" },
            { "const": "followed_all_dashed", "description": "Dashed link followed because the request set follow_all_dashed (decision 53)" },
            { "const": "not_followed_discarded", "description": "Candidate discarded by a person; never followed (decision 55)" },
            { "const": "out_of_project", "description": "Only a full link whose target is OUT_OF_PROJECT (decisions 62, 77): there is no node to follow" },
            { "const": "gap", "description": "gap: no target to follow; the gap cycle applies (decision 78). Required on a gap link and only there" },
            { "const": "cut", "description": "The link exists, but the traversal stopped at it because of DEPTH_LIMIT or NODE_LIMIT (decision 79). Allowed on a full link to a project node and on a dashed link that would be followed; forbidden on a gap link and on an OUT_OF_PROJECT target. The link is in the delivery, the cut notice points to it by at_link, and the target node is in the notice continue_from" }
          ]
        },
        "seals": { "type": "array", "items": { "$ref": "#/$defs/Seal" } }
      },
      "additionalProperties": false,
      "if": { "properties": { "relation_kind": { "const": "call" } }, "required": ["relation_kind"] },
      "then": {
        "properties": {
          "verdict": {
            "type": "object",
            "if": { "type": "object", "properties": { "target": { "$ref": "#/$defs/SymbolId" } }, "required": ["target"] },
            "then": { "type": "object", "required": ["call_kind"] },
            "properties": { "candidates": { "type": "array", "items": { "type": "object", "required": ["call_kind"] } } }
          }
        }
      },
      "else": {
        "properties": {
          "verdict": {
            "type": "object",
            "not": { "type": "object", "required": ["call_kind"] },
            "properties": { "candidates": { "type": "array", "items": { "type": "object", "not": { "type": "object", "required": ["call_kind"] } } } }
          }
        }
      },
      "allOf": [
        {
          "description": "A full link to OUT_OF_PROJECT has traversal out_of_project (decision 77)",
          "if": { "properties": { "verdict": { "type": "object", "properties": { "target": { "const": "OUT_OF_PROJECT" } }, "required": ["target"] } }, "required": ["verdict"] },
          "then": { "properties": { "traversal": { "const": "out_of_project" } } }
        },
        {
          "description": "traversal out_of_project only on a full link to OUT_OF_PROJECT (decision 77)",
          "if": { "properties": { "traversal": { "const": "out_of_project" } }, "required": ["traversal"] },
          "then": { "properties": { "verdict": { "type": "object", "properties": { "certainty": { "const": "full" }, "target": { "const": "OUT_OF_PROJECT" } }, "required": ["certainty", "target"] } } }
        },
        {
          "description": "not_followed, followed_by_agent_choice, followed_all_dashed and not_followed_discarded only on a dashed link (decision 77)",
          "if": { "properties": { "traversal": { "enum": ["not_followed", "followed_by_agent_choice", "followed_all_dashed", "not_followed_discarded"] } }, "required": ["traversal"] },
          "then": { "properties": { "verdict": { "type": "object", "properties": { "certainty": { "const": "dashed" } }, "required": ["certainty"] } } }
        },
        {
          "description": "A gap link has traversal gap (decision 78)",
          "if": { "properties": { "verdict": { "type": "object", "properties": { "certainty": { "const": "gap" } }, "required": ["certainty"] } }, "required": ["verdict"] },
          "then": { "properties": { "traversal": { "const": "gap" } } }
        },
        {
          "description": "traversal gap only on a gap link (decision 78)",
          "if": { "properties": { "traversal": { "const": "gap" } }, "required": ["traversal"] },
          "then": { "properties": { "verdict": { "type": "object", "properties": { "certainty": { "const": "gap" } }, "required": ["certainty"] } } }
        },
        {
          "description": "traversal cut only on a full link to a project node or on a dashed link (decision 79)",
          "if": { "properties": { "traversal": { "const": "cut" } }, "required": ["traversal"] },
          "then": { "properties": { "verdict": { "type": "object", "properties": { "certainty": { "enum": ["full", "dashed"] }, "target": { "not": { "const": "OUT_OF_PROJECT" } } }, "required": ["certainty"] } } }
        }
      ]
    },
    "Fact": {
      "type": "object",
      "required": ["fact_id", "reviewer", "proof_id_at_approval", "state"],
      "properties": {
        "fact_id": { "type": "string" },
        "reviewer": {
          "type": "object",
          "required": ["type", "name"],
          "properties": {
            "type": { "enum": ["person", "agent"] },
            "name": { "type": "string" },
            "model": { "type": "string" },
            "model_version": { "type": "string" }
          },
          "additionalProperties": false
        },
        "proof_id_at_approval": { "type": "string" },
        "state": { "enum": ["current", "stale"] }
      },
      "additionalProperties": false
    },
    "Node": {
      "type": "object",
      "required": ["id", "kind", "label", "proof", "excerpt", "is_test", "seals"],
      "properties": {
        "id": { "$ref": "#/$defs/SymbolId" },
        "kind": { "type": "string" },
        "label": { "type": "string" },
        "proof": { "$ref": "#/$defs/Proof" },
        "excerpt": { "type": "string" },
        "is_test": {
          "type": "object",
          "required": ["value"],
          "properties": {
            "value": { "type": "boolean" },
            "criterion": { "enum": ["name", "attribute", "folder", "file"] }
          },
          "additionalProperties": false
        },
        "facts": { "type": "array", "items": { "$ref": "#/$defs/Fact" } },
        "seals": { "type": "array", "items": { "$ref": "#/$defs/Seal" } }
      },
      "additionalProperties": false
    },
    "Request": {
      "type": "object",
      "required": ["contract_version", "project", "entry_nodes", "delivery", "direction"],
      "properties": {
        "contract_version": { "const": "0" },
        "project": { "$ref": "#/$defs/ProjectKey" },
        "entry_nodes": { "type": "array", "minItems": 1, "items": { "$ref": "#/$defs/SymbolId" } },
        "delivery": {
          "description": "Deliveries 1-3 of the vision; relevance cut (4) after step 8",
          "enum": ["cards_without_facts", "cards_with_person_facts", "whole_path"]
        },
        "direction": { "enum": ["callees", "callers", "both"] },
        "limits": {
          "type": "object",
          "properties": {
            "depth": { "type": "integer", "minimum": 1, "maximum": 6 },
            "max_nodes": { "type": "integer", "minimum": 1, "maximum": 120 }
          },
          "additionalProperties": false
        },
        "follow_all_dashed": { "type": "boolean", "default": false },
        "continue_from": {
          "type": "array",
          "items": {
            "type": "object",
            "required": ["link", "candidate"],
            "properties": {
              "link": { "$ref": "#/$defs/OccurrenceId" },
              "candidate": { "$ref": "#/$defs/SymbolId" }
            },
            "additionalProperties": false
          }
        },
        "cycle": {
          "type": "object",
          "required": ["question_id", "attempt"],
          "properties": {
            "question_id": { "type": "string" },
            "attempt": { "type": "integer", "minimum": 1, "maximum": 3 }
          },
          "additionalProperties": false
        },
        "answer_permissions": {
          "description": "Decision 20: asked per question, checked by the claims gate",
          "type": "object",
          "properties": {
            "inference": { "type": "boolean", "default": false },
            "hypothesis": { "type": "boolean", "default": false },
            "edits": { "type": "boolean", "default": false }
          },
          "additionalProperties": false
        }
      },
      "additionalProperties": false
    }
  },
  "type": "object",
  "required": ["contract_version", "request", "request_sha256", "project", "edition", "nodes", "links", "notices", "seals"],
  "properties": {
    "contract_version": { "const": "0" },
    "request": { "$ref": "#/$defs/Request" },
    "request_sha256": { "type": "string" },
    "project": {
      "type": "object",
      "required": ["key"],
      "properties": {
        "key": { "$ref": "#/$defs/ProjectKey" },
        "origin": {
          "type": "object",
          "properties": {
            "git_url": { "type": "string" },
            "commit": { "type": "string" }
          },
          "additionalProperties": false
        }
      },
      "additionalProperties": false
    },
    "edition": { "type": "string" },
    "nodes": { "type": "array", "items": { "$ref": "#/$defs/Node" } },
    "links": { "type": "array", "items": { "$ref": "#/$defs/Link" } },
    "notices": { "type": "array", "items": { "$ref": "#/$defs/Notice" } },
    "seals": {
      "description": "Seals that apply to the whole delivery",
      "type": "array",
      "items": { "$ref": "#/$defs/Seal" }
    },
    "cycle": {
      "type": "object",
      "properties": {
        "question_id": { "type": "string" },
        "attempt": { "type": "integer", "minimum": 1, "maximum": 3 },
        "remaining": { "type": "integer", "minimum": 0, "maximum": 2 }
      },
      "additionalProperties": false
    },
    "answer_schema": {
      "description": "Reference to the claims answer schema (decisions 20, 26); defined in the step 5 spec",
      "type": "string"
    }
  },
  "additionalProperties": false
}
```

**O `answer_schema` está definido (passo 5c, 04/12/2026; RD-174, RD-175, RD-182):** o valor é `librarian/answer/v0`, o `$id` de [contrato/answer-v0.schema.json](contrato/answer-v0.schema.json) (draft 2020-12). A resposta leva `answer_schema`, `model` (`name`, `version`), `answer_permissions` (`inference`, `hypothesis`, `edits`) e `claims` (`kind` `FACT`, `INFERENCE`, `HYPOTHESIS` ou `GAP`, RD-173; sem `patch`). O schema de entrega acima não muda: a descrição "defined in the step 5 spec" fica como está no v0 fechado e aponta para esse arquivo.
 