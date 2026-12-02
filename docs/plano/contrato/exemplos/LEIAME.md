# Exemplos do contrato v0

**Refeitos em 01/12/2026 (documentação 2, RD-74); não são os exemplos conferidos na época** ([desenho.md](../../desenho.md), seção 10: "um exemplo com a HC-76 … passa"; RD-62: "o exemplo `Vec::len` passa"), que não foram gravados.

| Arquivo | O caso | O que mostra |
|---|---|---|
| `hc-76.refeito-2026-12-01.json` | HC-76, `hc/api/views.py:255`, `check.ping(…)` → `Check.ping` (fixture `amostra-hc.json`) | tracejada com visto, seguida; `call_kind` na candidata; um `DEPTH_LIMIT` com `continue_from`; os três `RELATION_KIND_NOT_COMPUTED` |
| `vec-len.refeito-2026-12-01.json` | RT-56, `src/bin/cena_video.rs:107`, `balls.len()` → `Vec::len`, de fora (fixture `amostra-rt.json`) | linha cheia para fora (`OUT_OF_PROJECT`, RD-62), sem `call_kind` ("não determinado", RD-74); os três `RELATION_KIND_NOT_COMPUTED` |

**O que é ilustrativo** (não vem de um run): todo valor `illustrative` (hashes, ids de prova, edição, trechos); os bytes e as linhas dos nós; o `reason` `ILLUSTRATIVE_DASHED_REASON` e as frases (os nomes finais do catálogo são do passo 2). Vêm das fixtures: os locais, os bytes das chamadas, o texto, o alvo e o visto da HC-76.

**Como conferir** (validador fora do repositório; versão e comando em [docs/reports/documentacao-2/parada-2.md](../../../reports/documentacao-2/parada-2.md)):

```
ajv validate --spec=draft2020 -c ajv-formats -s docs/plano/contrato/delivery-v0.schema.json -d "docs/plano/contrato/exemplos/*.json"
```

**Ajuste do passo 3 (01/12/2026):** os ids seguem a regra do passo 3: o módulo do Python entre crases, pela gramática do SCIP (`` `hc.api.models`/Check#ping(). ``, RD-109), e o binário do Rust com o caminho do arquivo (`` `src/bin/cena_video.rs`/main(). ``, RD-106). O schema não mudou (o padrão do `SymbolId` aceita as duas formas; RD-74).
