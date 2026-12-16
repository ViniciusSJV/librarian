# Medição da troca do leitor de Python (RD-237), Parada 2: os números

15/12/2026, sobre `8890fb0`. Nada mudou em `crates/`, `tools/`, nas fixtures, na linha de base nem na `.studio` original. No repositório: os dois relatórios e o `00-estado.md`.

**Resumo: as três perguntas da RD-237**

1. **A candidata lê o Python 3.14?** Sim. A `ruff_python_parser` 0.0.24 leu todos os 2.444 arquivos do Polar inteiro, inclusive os 40 que o leitor de hoje não lê, e não falhou em nenhum que o de hoje lê.
2. **O tamanho da troca?** Pequeno com um módulo tradutor: 262 linhas novas e cerca de 5 linhas trocadas no extrator. O porte direto mexe em cerca de 540 linhas.
3. **Quantas `occKey` mudam?** **Nenhuma das 385.** A previsão da Parada 1 se confirmou, e não há nada a reencontrar.

**O que pesa é outra coisa:** com os 7 arquivos lidos, 28 das 201 chamadas da amostra do Polar ganham candidatas novas [estimativa], e a linha de base teria de ser regravada.

**Achado novo:** o leitor de hoje põe algumas chamadas no lugar errado (seção 3).

**Recomendo adiantar a troca**, num passo próprio entre o 5f e o 5g, com o tradutor e os dois leitores lado a lado (seção 8). A decisão é sua.

Marcas: **[verificado]** foi executado; **[estimativa]** não passou pela regra nem pelo portão; **[leitura]** é conclusão minha.

## 1. O que foi feito

- **Baixado do crates.io, como autorizado:** 91 crates, 6,25 MB: a `ruff_python_parser` `=0.0.24`, as dependências dela e o leitor de hoje. Tudo em `medicao-237\cargo-home\`. A cópia do RustPython não foi baixada.
- **O juiz:** o Python 3.14.10 do `venv-polar`, que dá as posições pela biblioteca oficial `ast`.
- **Uma cópia do extrator** em `medicao-237\copia\`, com o tradutor ligado por uma variável de ambiente. As outras dependências dela vieram do cache desta máquina.
- **A cópia é fiel** [verificado]: com o leitor de hoje, ela gera o grafo do recorte do Polar com o hash do run de referência (`a772c8a1…`).
- **Uma mudança no plano:** o item 6 (as respostas da amostra com o leitor novo) virou a estimativa por nome que você pediu. A regra e o portão não rodaram com o leitor novo.

## 2. Quem lê o quê

[verificado]

| Fontes | Arquivos | O de hoje lê | O novo lê | O Python 3.14 lê |
|---|---|---|---|---|
| Healthchecks | 657 | 657 | 657 | 657 |
| Polar, recorte | 269 | 262 | **269** | 269 |
| Polar inteiro | 2.444 | 2.404 | **2.444** | 2.444 |

**Dos 40 que falham hoje, 39 são pelo `except A, B:`.** O outro, `polar/backoffice/orders/endpoints.py`, tem uma f-string com quebra de linha dentro das chaves (Python 3.12). A RD-227 registra "37 pelo `except`", e o relatório da documentação 5f, 37 e 3 (`docs/reports/documentacao-5f/parada-1.md:128`); os números certos são 39 e 1.

**As construções** (30 arquivos pequenos):

| Construção | Hoje | Novo | Python 3.14 |
|---|---|---|---|
| `except A, B:` e `except* A, B:` (PEP 758) | não | lê | lê |
| t-string (PEP 750) | não | lê | lê |
| aspas iguais, `\n` e quebra de linha dentro de f-string (PEP 701) | não | lê | lê |
| default de parâmetro de tipo (PEP 696) | não | lê | lê |
| `except A, B as e:` e `print "a"`, inválidos | recusa | recusa | recusa |
| as outras 21 (decorador, `match`, `lambda`, BOM, CRLF, acentos…) | lê | lê | lê |

## 3. As posições

**As 385 `occKey`, uma a uma** [verificado]: cada uma aparece exatamente uma vez no leitor de hoje, no novo e no Python 3.14. **Diferenças: 0.** A lista inteira está em `saidas\as385.tsv`.

**Todas as chamadas, não só a amostra** [verificado], nos arquivos que os dois leem:

| Fontes | Chamadas | Hoje e novo diferem | Novo e Python 3.14 diferem |
|---|---|---|---|
| Healthchecks | 16.287 | 0 | 0 |
| Polar, recorte | 17.192 | 0 | 0 (em 18.263, com os 7 arquivos) |
| Polar inteiro | 131.249 | **7** | 0 (em 139.668, com os 40 arquivos) |

**As 7 são erro do leitor de hoje.** Ele erra a posição depois de uma quebra de linha dentro de uma f-string de aspas triplas, quando o arquivo usa CRLF: cada linha desloca a posição em 1 byte. Reproduzi o erro em `construcoes\35-fstring-linhas-crlf.py`; com LF ele não acontece.

| Arquivo | Chamadas com posição errada |
|---|---|
| `polar/organization_review/analyzer.py` | 4 |
| `polar/payout/service.py` | 2 |
| `scripts/loadtest_setup.py` | 1 |

- No recorte, o mesmo erro atinge 3 nomes, não chamadas: `polar/kit/metadata.py:55`, `:58` e `:63`. O grafo de hoje guarda, por exemplo, o texto `**{_MAXIMUM_KEY_LEN` no lugar do nome.
- No Healthchecks, nada: os dois grafos são iguais.
- Os arquivos só têm CRLF por causa do checkout no Windows. No Linux, o mesmo projeto não teria o erro.

**`def` e `class` com decorador** começam no `@` no leitor novo, como previsto: 851 no Healthchecks e 1.306 no recorte. O tradutor corrige isso.

## 4. O extrator inteiro com o leitor novo

[verificado]

| | Healthchecks | Polar, recorte | Polar inteiro |
|---|---|---|---|
| Símbolos | 4.732 → 4.732 | 6.637 → 7.067 | 58.010 → 59.930 |
| Arquivos não lidos | 0 → 0 | 7 → **0** | 40 → **0** |
| Símbolos e trechos diferentes nos arquivos que os dois leem | 0 | 0 | 0 |
| Fatos das chamadas diferentes nesses arquivos | 0 | 0 | 0 |
| Grafo | **idêntico byte a byte** | muda | não gerado |

- **No recorte, fora dos 7 arquivos,** o grafo só muda em três coisas: a contagem e a lista de candidatas por nome, 267 nomes que passam a casar com declarações novas, e os 3 nomes do `metadata.py`, que vão para o lugar certo.
- **Os testes do `librarian-ingest`, na cópia:** 316 passam e 1 é ignorado, com o leitor de hoje e com o novo em todos os perfis.
- **Tempo:** gerar e abrir a edition do Polar inteiro levou 19 s com o de hoje e 13 s com o novo (uma rodada de cada).

## 5. As edições guardadas: as duas saídas

Testei abrir as três editions da `.studio` original só com o leitor novo, pelo `verify-graph`, que só lê [verificado]:

| Edition | Perfil | Só com o leitor novo |
|---|---|---|
| Healthchecks `20261118-061046` | v8 | **confere** |
| Ray tracer `20261118-020654` | v8 | confere (não tem Python) |
| Polar `20261210-054244` | v11 | **recusada** (`extraction_records`), por causa dos 7 arquivos |

Isso corrige a Parada 1: tirar o leitor antigo **não** obriga a refazer o Healthchecks. Obriga a refazer o Polar.

| O custo | (a) Os dois leitores lado a lado | (b) Gerar de novo as edições |
|---|---|---|
| Hashes da `.studio` | nenhum muda | muda o do `polar-d2`; os do Healthchecks e do ray tracer, só se você quiser refazer também esses |
| Run de referência | o mesmo | um novo para o Polar: `lib.js:8`, o backup antes e o `CLAUDE.md` |
| Lista da RD-236 | vira duas: a edition guardada com 7, o run novo com 0 (`portao.js:587`, `:592`) | fica vazia, e o Polar passa a exigir código 0 |
| Os 26 fatos | nada | nada, se o Healthchecks ficar. Se for refeito: os 26 e mais 78 arquivos apontam para a edition antiga |
| Linha de base do Polar | regravada, com previsão | regravada, com previsão |
| Dependências a mais no `Cargo.lock` | 40 crates (de 72 para 112) | entram 40 e saem de 30 a 38 |
| Código | o leitor antigo fica, só para os perfis antigos | sai; os perfis antigos passam a usar o leitor novo e continuam dizendo `rustpython-parser/0.4.0`, o que deixa de ser verdade |
| Edições antigas fora da `.studio` | abrem todas | as que têm arquivo não lido, ou nome deslocado pelo erro do CRLF, são recusadas |
| O que fica aberto | tirar o leitor antigo um dia | nada |

**Recomendo a (a).** Ela não toca na `.studio`, e a (b) pode vir depois sem retrabalho.

## 6. O efeito na amostra do Polar [estimativa]

Feita por nome, sem rodar a regra: os símbolos que o leitor novo acha nos 7 arquivos, contra o nome chamado em cada uma das 201. Script: `scripts\risco.js`.

**Os 7 arquivos trazem 430 símbolos** [verificado]: 149 métodos, 44 classes, 35 funções, 175 campos, 26 variáveis e 1 módulo. Dos 228 que podem ser chamados saem 190 nomes distintos, e 38 deles já existem no recorte.

**Das 201, 28 ganham um alvo com o mesmo nome:**

| Grupo | Quantas | Quais | O que deve acontecer |
|---|---|---|---|
| Verdade nos 7, hoje lacuna | 6 | PL-151, 158, 167, 170, 172, 175 (`order_service.…`) | o alvo certo passa a existir; devem sair tracejadas, e o 5g pode fazê-las cheias |
| Verdade nos 7, hoje tracejada errada | 3 | PL-080, 084, 092 (`SQLAlchemyMiddleware.get()`) | `get` passa de 7 para 9 candidatas, acima do limite de 8: ou a regra acha pela classe, ou vira lacuna |
| Outros `get`, hoje tracejada errada | 14 | PL-076, 077, 079, 081, 083, 085, 087, 088, 090, 091, 093, 094, 136, 148 | o mesmo limite: devem virar lacuna |
| Tracejada com mais uma candidata | 3 | PL-152 (`update`), PL-155 e PL-159 (`list`) | continuam tracejadas |
| Lacuna que ganha candidata errada | 1 | PL-109 (`run`; artefato do recorte) | continua lacuna ou vira tracejada errada |
| Linha cheia para fora | 1 | PL-037 (`list`) | continua cheia: quem decide é o escopo, não o nome |

- **Risco de linha cheia falsa na amostra:** não achei nenhum caso. Uma linha cheia pede tipo, import ou escopo, e nenhum receptor da amostra tem como tipo escrito uma das 44 classes novas.
- **Nenhuma das corretas de hoje** (43 `correta`) aparece na lista. Das 43 `fora_certa`, só a PL-037.
- **No recorte inteiro:** 863 das 17.136 chamadas mudam de número de candidatas. Delas, 211 passam de zero para alguma, e 346 passam do limite de 8. Outras 1.067 chamadas, de dentro dos 7 arquivos, entram no grafo.
- **O que a estimativa não pega:** o que muda por herança (uma classe nova que é base de outra), por import que passa a encontrar o módulo e por tipo de retorno. Só o portão com o leitor novo mede isso.
- **As 21 marcas de artefato** valem para o código do 5e. PL-080, PL-084, PL-092 e PL-109 estão entre elas e precisariam de medição nova no Polar inteiro.

## 7. Os dois caminhos no código

| | Módulo tradutor | Porte direto |
|---|---|---|
| Linhas novas | **262** (`tradutor.rs`, escrito e medido) | com o leitor antigo ao lado, uma segunda versão dos dois arquivos, cerca de 2.160 [estimativa] |
| Linhas mexidas no extrator de hoje | 2 trocadas por 7, em `python.rs:767-769` | cerca de 540, de 2.160, e os 94 métodos de visita [estimativa, pela contagem da Parada 1] |
| Mais, nos dois | o perfil novo (`lib.rs:65`, `extractors/mod.rs:579-616`) e os testes dele | o mesmo |
| Dependências do extrator com os dois leitores | 105 (hoje são 65) | 105 |
| Dependências só com o leitor novo | 75: a `rustpython-ast` fica, pelos tipos | 67 |
| Presa a uma crate parada desde 2024? | sim, à `rustpython-ast` | não, quando o leitor antigo sair |
| O que se perde | a t-string é tratada como f-string; uma chamada dentro do default de um parâmetro de tipo não é vista | nada |
| Risco de mudar o comportamento | medido: zero diferenças | o visitante do Ruff percorre mais nós sozinho; teria de ser medido de novo |

**Recomendo o tradutor.** O porte só compensa quando o extrator for mexido por outro motivo, como separar leitura e escrita de campo (RD-45). Nesse dia, o tradutor serve de régua.

No passo, a anotação escrita como texto (`python_types.rs:86`) pode continuar no leitor de hoje. Foi assim na medição.

## 8. O que um passo próprio teria de mudar

Entre o 5f e o 5g, com a saída (a) e o tradutor:

1. **Código:** a dependência presa em `=0.0.24`, o `tradutor.rs`, o perfil v12 e os testes: as construções da seção 2, o erro do CRLF e os perfis antigos intactos. Junto, o prefixo `t` em `identity.rs:183`.
2. **O portão:** a lista da RD-236 em duas, com previsão.
3. **Fixtures:** nada. As 385 `occKey` valem como estão.
4. **Run de referência:** nada.
5. **Linha de base:** regravada com a sua aprovação e um arquivo de previsão. As 28 da seção 6 são o ponto de partida; a previsão final sai de um ensaio numa cópia, com cada mudança explicada.
6. **As 21 marcas de artefato:** medição nova no Polar inteiro, e validação sua das que mudarem.
7. **Papel:** reabrir a RD-27 e a RD-33 só para o parser, corrigir os "37 pelo `except`" da RD-227 por uma RD nova, o `PLANO.md` e a spec.

**A favor de adiantar:**
- o custo que se temia, o das `occKey`, é zero, e o Healthchecks não muda um byte;
- o 5g trata dos singletons, e o `order_service` é um deles: 6 chamadas da amostra dependem dele. Sem o leitor novo, o 5g seria previsto e medido sem esse serviço, e refeito depois;
- depois do 6 haverá ligações e vistos guardados em cima do que este leitor não vê.

**A favor de esperar:**
- são 40 crates a mais e uma API que o próprio Ruff chama de instável (presa numa versão, o risco só aparece ao atualizar);
- é mais um passo com linha de base regravada antes do 6;
- 14 tracejadas erradas devem virar lacuna, e outras no recorte também: 346 chamadas passam do limite.

**A minha recomendação é adiantar.**

## 9. Conferências

- `git diff` de `crates/` e `tools/` vazio; `git status` mostra só `docs/reports/medicao-237/` e o `00-estado.md`.
- Os quatro hashes da `.studio` original, iguais aos de sempre: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d7f89…`.
- O clone do Polar e o do Healthchecks continuam sem mudanças.
- O portão não rodou: nada que ele mede mudou.
- Apaguei `medicao-237\copia\target\debug`, que eu tinha criado ao compilar os testes. O resto fica descrito no `LEIAME.txt`.

## 10. Para você decidir

1. **Adiantar a troca** (um passo próprio entre o 5f e o 5g) **ou manter para depois do 8?** Recomendo adiantar.
2. **Se adiantar, a saída (a) e o tradutor?** Recomendo os dois.
3. **O erro de posição do leitor de hoje com CRLF:** se a troca esperar, fica como limite conhecido no `00-estado.md`?

## Para validar

- Seção 3: `saidas\as385.tsv` tem 385 linhas, todas com `1 1 1` (hoje, novo, Python 3.14).
- `polar/payout/service.py` e `polar/kit/metadata.py:55`, no clone: f-strings de aspas triplas em arquivo CRLF.
- Seção 6: a lista das 28, contra a `amostra-polar.json`.
- `docs/plano/00-estado.md`, "Para acompanhar": o item dos arquivos não lidos e o item novo do CRLF.

## Proposta de mensagem de commit

```
docs: medicao da troca do leitor de Python (RD-237)

O ruff_python_parser 0.0.24 le os 2.444 arquivos do Polar, inclusive os
40 que o leitor de hoje nao le. Nenhuma das 385 occKey das fixtures muda,
e o grafo do Healthchecks sai identico. Estimativa: 28 das 201 chamadas
da amostra do Polar ganham candidatas. Achado: o leitor de hoje erra a
posicao em f-string de varias linhas com CRLF. Codigo e .studio intactos.
```
