# Documentação do passo do leitor de Python, Parada 2: a escrita

**Data:** 16/12/2026, sobre `f7befc4`. **Estado:** ajustada com as duas confirmações e os quatro ajustes do usuário (seção 6); **validada pelo usuário em 16/12/2026,** com as três condições da seção 7.

Sessão só de documentação: nada de código, fixtures, linha de base ou `.studio` original mudou, nada foi instalado ou baixado, e o portão não rodou.

**Resumo**

- A [spec-05f2](../../plano/spec-05f2-leitor-python.md) está escrita, e as RD-238 a RD-242 estão no `decisoes.md`.
- **D3: nenhum aviso do catálogo serve.** Vale a reserva: o arquivo com a construção é recusado inteiro (seção 2).
- **Os 1.198 e as 8.872 têm fonte e método, e ficam na RD-242.** Mas a conta certa de chamadas é 8.419, a sua; as 8.872 são registros do mypy (seção 3).
- **As duas confirmações foram respondidas** (seção 5), e os quatro ajustes estão na spec e nas RD (seção 6).
- **A verdade que mistura corpo do projeto e de fora** entra em `lacuna_acima_do_limite_projeto` (decisão do usuário, seção 6.4). Só a HC-79 é assim, e hoje ela não é afetada.

Marcas: **[verificado]** foi lido no arquivo ou executado por mim; **[leitura]** é conclusão minha.

## 1. As decisões do usuário (16/12/2026)

| Decisão | Escolha | Onde ficou |
|---|---|---|
| D1. As categorias | (c): duas, pela verdade: `lacuna_acima_do_limite_projeto` e `lacuna_acima_do_limite_fora`. Mantive os nomes | RD-241; spec, item 1 |
| D2. As marcas de artefato | (a), medidas uma vez só, na P3, com a lista à parte para o 5g | RD-241; spec, item 6 |
| D3. A t-string e o default de parâmetro de tipo | um aviso que já exista; sem ele, a recusa do arquivo | RD-238, condição 5; spec, item 4 |
| D4. Os textos e os nomes | aprovados, com os ajustes | RD-238 a RD-242; a spec inteira |

## 2. A D3: os avisos que já existem [verificado]

Li os 22 avisos do tipo `gap` e os 8 do tipo `cut` (`crates/librarian-core/src/catalog.rs:67-98`) e procurei quem os emite em `crates/*/src`. Os que chegam mais perto:

| Aviso | A frase | O uso no código | Serve? |
|---|---|---|---|
| `BEHAVIOR_NOT_EXTRACTED` | "Conditions, alternative paths and invariants are not extracted." | sai **sempre**, em toda seleção do envelope (`envelope.rs:496`) | não: uma t-string não é condição, caminho nem invariante, e um aviso que sai sempre não aponta o arquivo |
| `MACRO_NOT_EXPANDED` | "Macro contents are not expanded; calls inside them are not seen." | nas invocações de macro do Rust (`graph/declare.rs:98`) | não: Python não tem macro |
| `DYNAMIC_ACCESS` | "The name is used dynamically (getattr, a string); it is not followed." | em `getattr` e semelhantes (`graph/declare.rs:65`; `graph/uses.rs:481`) | não: a chamada está escrita, não é dinâmica |
| `DECORATOR_NOT_EVALUATED` | "Decorators are not evaluated." | ninguém emite | não: fala só de decorators |
| `FILE_TYPE_NOT_EXTRACTED` | "Files of this type are not extracted." | ninguém emite | não: o tipo do arquivo é extraído |
| `RELATION_KIND_NOT_COMPUTED` | "This kind of relation is not computed by this version." | ninguém emite | não: a chamada é um tipo calculado |
| `FILE_NOT_READ` | "A file could not be read; its declarations are missing." | um por diagnóstico, no dossiê (`prepare.rs:336-339`) | **só com o arquivo recusado inteiro** |

**Fica a reserva.** O custo é zero nos três projetos, e o leitor de hoje já recusa esses arquivos.

- **O diagnóstico ganha um código próprio** (proposta: `python_construct_not_supported`), para não dizer que houve erro de sintaxe. O `code` do diagnóstico é um texto livre (`lib.rs:178-182`), não um identificador do catálogo, e o contrato não muda.
- **Consequência na RD-239:** o primeiro texto aceitava "a t-string tratada como f-string". Troquei pela recusa do arquivo.

## 3. A fonte dos números da RD-227 [verificado]

| Número | Fonte e método | Refeito hoje |
|---|---|---|
| 1.198 `def`/`class` | as linhas que começam por `def`, `async def` ou `class` nos 40 arquivos do clone | 1.198. O leitor novo e o Python 3.14 também dão 1.198 declarações |
| 8.872 chamadas | os registros do mypy dentro dos 40 arquivos (`documentacao-5f\scripts\naolidos.js`, sobre o `tipos-polar-hoje.jsonl`) | 8.872 registros, em 8.869 posições |
| 8.419 chamadas | as chamadas pela sintaxe nos 40 arquivos, no leitor novo e no Python 3.14 | 8.419, igual à sua conta (139.668 − 131.249) |

A RD-242 guarda os três, com o método de cada um, e diz que para o grafo vale a de 8.419. Não fui atrás do porquê da diferença entre as duas réguas.

## 4. O que mudou em cada arquivo

| Arquivo | O que mudou |
|---|---|
| `docs/plano/decisoes.md` | RD-238 a RD-242 antes de "Notas para as specs"; o título (RD-1 a RD-242) e a linha do estado. Nenhuma RD antiga mudou |
| `docs/plano/spec-05f2-leitor-python.md` (novo) | a spec, no formato da spec-05f, com as paradas P1 a P4 |
| `docs/plano/PLANO.md` | as fontes e a nota das specs; **a linha nova do 5f2**; o 5g passa a depender do 5f2 e recebe a lista dos artefatos; o 6 também depende dele; no passo 7, a nota dos arquivos não lidos; o parágrafo dos singletons; o fluxo de dados, "com a reescrita do extrator"; o congelado, com a exceção; em "Depois do passo 8", a linha do parser vira a reescrita do extrator com a saída do leitor antigo |
| `docs/plano/00-estado.md` | a data; 242 decisões; a entrada desta sessão; "Próximo trabalho" e a ordem; em "Para acompanhar", quatro itens com a nota de que o 5f2 os resolve; o congelado; a pasta `medicao-237` fica até o 5f2 fechar |
| `CLAUDE.md` | a faixa das RD (`:3`) e o congelado, com a exceção (`:61`) |
| `docs/reports/documentacao-leitor/parada-1.md` | a linha do estado: validado, com as respostas |

**Onde os textos das RD saíram do seu**, além dos seis ajustes aprovados:
- na RD-238, a condição 4 ganhou a coluna da verdade, e a condição 5, a D3 e o resultado dela;
- na RD-239, a recusa do arquivo no lugar da t-string como f-string;
- na RD-238, o passo já aparece com o nome 5f2;
- na RD-242, os números com o método.

**Mudanças por crate:** nenhuma.

## 5. As duas confirmações, respondidas

**Resposta às duas: sim** (16/12/2026). A 1 vale para qualquer default de parâmetro de tipo. A 2 vale com duas regras: o N da amostra sempre ao lado da projeção, e o total real sempre no relatório. As perguntas, como foram feitas:

1. **O default de parâmetro de tipo sem chamada** (`class C[T = Foo]`). A sua decisão recusa o arquivo quando há uma **chamada** no default. Sem chamada, o default também some na tradução, e com ele a citação de `Foo`. O extrator anota essa citação quando ela está no limite do parâmetro (`[T: Foo]`), e aqui a perda seria em silêncio (RD-203). **Recomendo recusar o arquivo com qualquer default de parâmetro de tipo,** como o leitor de hoje já faz. A spec traz a sua regra e marca isto como "a confirmar" (item 4).
2. **O mínimo de 5 chamadas para projetar uma fatia** da estimativa da população. Abaixo disso, o relatório escreve "poucas (N na amostra)" e mostra ao lado a contagem real das lacunas acima do limite. O 5 é escolha minha, sem medição por trás (spec, item 1).

**Um aviso, sem decisão:** com a recusa do arquivo, o prefixo `t` em `identity.rs:183` fica sem efeito, porque nenhum arquivo com t-string chega a ter identidades. Mantive na spec, como você pediu, com um teste da função.

## 6. O que mudou depois das suas respostas

### 6.1. A anotação escrita como texto (ajuste 1)

**Hoje, quando o leitor antigo não entende o texto, o tipo some e não sai diagnóstico nenhum.** [verificado, lido e executado]

- **Onde:** `crates/librarian-ingest/src/extractors/python_types.rs:87`. O erro de leitura vira "sem tipo" (`.ok()?`).
- **O efeito:** no parâmetro, a chamada fica sem o tipo, como se não houvesse anotação. No retorno, o tipo fica "não decidido" (`:653`).
- **O teste:** um projeto pequeno, fora do repositório, com o binário de hoje. A edição saiu com 0 diagnósticos.

  | Anotação | O tipo do parâmetro |
  |---|---|
  | `"Foo"`, `"Foo \| None"`, `"Optional[Foo]"`, `"m.Foo"`, `"Foo "` (espaço depois) | lido |
  | texto de aspas triplas com parênteses e quebras de linha dentro deles | lido |
  | `"Foo \|"` e uma frase qualquer | some |
  | `" Foo"` (espaço antes); aspas triplas que começam com quebra de linha | some |
  | f-string com aspas repetidas (Python 3.12); t-string | some |

- **Nos projetos do portão, nenhum caso.** O Healthchecks não tem anotação em texto. O recorte do Polar tem 370, e o inteiro, 609. Passei os textos compostos pelo leitor antigo (48 distintos no recorte, 70 no inteiro), e ele leu todos. Os outros são nomes simples.

**Um segundo silêncio, que não estava na sua pergunta.** Numa anotação em texto **composta**, o nome citado não vira citação, mesmo quando o leitor a entende:

- `"Foo"` gera a `type_reference`; `"Foo | None"` não gera, e nada avisa. O extrator só aceita o texto que é um nome simples (`python.rs:1040-1045`).
- São 104 das 370 no recorte do Polar e 159 das 609 no inteiro, por exemplo `"Campaign | None"` em `polar/models/account_credit.py:55`.
- O tipo do parâmetro é lido, e as chamadas não perdem nada. O que falta é a citação da classe.

Os dois estão em "Os limites que ficam", como comportamento de hoje que o passo não muda. A RD-240 foi corrigida nos dois pontos que você pediu.

### 6.2. O motivo no `FILE_NOT_READ` (ajuste 2)

**O contrato aceita, e o `prepare` não precisa mudar.** [verificado]

- O `details` do `Notice` é um objeto livre (`delivery-v0.schema.json:115-118`).
- O `prepare` monta o aviso em `prepare.rs:336-339`, e já copia o `code` e a `message` do diagnóstico (`:338`).
- **A construção e a linha vão na `message`.** Como chaves próprias, pediriam campos novos no `Diagnostic` (`lib.rs:176-182`), que é gravado na edição. Se você quiser as chaves separadas, é outra decisão.

### 6.3. O commit próprio da P1 (ajuste 3)

Está nas paradas, no critério de pronto, nos riscos e nas conferências. **O CI não roda o portão,** só o `cargo test` (`.github/workflows/ci.yml:12`). O CI verde da P1 confere que nada quebrou em `crates/`; as categorias, quem confere é a rodada local do portão.

### 6.4. A verdade `ambigua` (ajuste 4)

**Ela pode misturar corpo do projeto e corpo de fora.** [verificado]

- É a lista dos corpos que podem rodar (`portao.js:30-33`), e o `classify` não separa os dois (`:74`, `:76`).
- **São 7 nas fixtures, e uma é mista:**

  | Chamadas | Corpos |
  |---|---|
  | HC-140, 141, 142 e 144; PL-082; F23, linha 1173 | só do projeto |
  | **HC-79** (`self.stdout.write(result)`; `amostra-hc.json:1774-1796`) | `NullSink.write (hc/api/tests/test_smtpd.py:43)` e `Django: OutputWrapper.write` |

- **Hoje não muda nada:** a HC-79 é uma tracejada com 2 candidatas, e nenhuma das 7 está acima do limite.

**Decisão (usuário, 16/12/2026): a (a).** Por quê: a resposta certa do Librarian seria uma tracejada com o corpo do projeto e "fora do projeto" como opção (`out_of_project_possible`), ao alcance de uma regra. Está na RD-241 e na spec, item 1.

As opções, se uma mista ficar acima do limite:

- **(a), escolhida:** basta um corpo do projeto para ser `lacuna_acima_do_limite_projeto`, com a marca "mista" no relatório. Só vai para a `_fora` a que tiver todos os corpos de fora. É como o `classify` já lê a tracejada: basta um dos corpos. O custo é contar como recuperável uma chamada em que parte da resposta é de biblioteca.
- **(b), recusada:** o portão para com erro, e você decide o caso. Nada é contado sem você, mas a rodada fica sem resultado até lá.

### 6.5. As confirmações

- **Confirmação 1:** RD-238, condição 5; RD-239, "Aceito"; spec, item 4 e testes da P2, que incluem o default sem chamada.
- **Confirmação 2:** as duas regras estão na spec, item 1. **O portão não calcula margem de erro:** a estimativa é a proporção da amostra vezes o tamanho do estrato (`portao.js:347-356`), impressa como `~N` (`:452`). A projeção sai só com o N ao lado.
- **Uma ressalva no total real:** no Polar, ele conta as chamadas `obj.metodo()` (2.501), e a projeção cobre os estratos do sorteio, sobre todas as chamadas. A spec manda o relatório dizer isso.
- **Para o 5g:** o ganho medido pela tabela de transição e pelo total real está na spec (item 6), no `PLANO.md` e no `00-estado.md`.

### 6.6. Arquivos desta rodada

`decisoes.md` (RD-238, RD-239 e RD-240), a spec, `PLANO.md` (as linhas do 5f2, do 5g e da reescrita do extrator), `00-estado.md` ("Próximo trabalho") e este relatório. **O `CLAUDE.md` não mudou nesta rodada.** Mudanças por crate: nenhuma.

## 7. A validação e as três condições (16/12/2026)

1. **Os dois silêncios da seção 6.1** estão em "Para acompanhar" do `00-estado.md`, um item para cada. Os dois são de hoje, continuam depois do 5f2 e precisam de um passo que os trate; qual, não foi decidido.
2. **A P1 fecha nesta ordem:** o portão local APROVADO com `--previsao`, o commit próprio e o CI verde. Está na spec (paradas, critério de pronto e conferências) e no `00-estado.md`.
3. **Os quatro hashes da `.studio` original,** recalculados antes do commit, com a função do portão (`tools/precisao/lib.js:23-38`) e, no `facts.jsonl`, com o SHA-256 do arquivo. Todos iguais aos de referência:

   | O quê | Arquivos | SHA-256 |
   |---|---:|---|
   | Healthchecks | 933 | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` |
   | ray tracer | 43 | `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` |
   | `polar-d2` | 266 | `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` |
   | `facts.jsonl` | 1 | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` |

Nesta rodada mudaram a RD-241, a spec, o `00-estado.md` e este relatório.

## O que foi validado

- `docs/plano/decisoes.md`, RD-238 a RD-242.
- `docs/plano/spec-05f2-leitor-python.md`: os itens 1, 4, 6 e 7 de "O que muda", "Os limites que ficam", as paradas e o critério de pronto.
- `docs/plano/PLANO.md`: as linhas do 5f2, do 5g e do 6; "Congelado até o passo 8"; a reescrita do extrator em "Depois do passo 8".
- `docs/plano/00-estado.md`: "Próximo trabalho" e "Para acompanhar".
- `CLAUDE.md:61`.

## Mensagem de commit

```
docs: passo 5f2, o leitor de Python, com a spec e as RD-238 a RD-242

A troca pelo ruff_python_parser 0.0.24 entra entre o 5f e o 5g, por um
modulo tradutor e com os dois leitores lado a lado. Antes dela, o portao
ganha duas categorias para a lacuna acima do limite, pela verdade. O
arquivo com t-string ou com qualquer default de parametro de tipo
continua recusado inteiro. Codigo, fixtures e .studio intactos.
```

Depois do push: `/docs/reports/documentacao-leitor/` no filtro do Project.
