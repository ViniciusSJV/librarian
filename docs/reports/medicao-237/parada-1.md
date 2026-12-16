# Medição da troca do leitor de Python (RD-237), Parada 1: a leitura

15/12/2026, sobre `8890fb0`. Só leitura: nenhuma crate foi baixada, e nada mudou em `crates/`, `tools/`, nas fixtures, na linha de base nem na `.studio`. O único arquivo criado no repositório é este.

**Resumo**

- **Há uma fonte melhor que a citada na RD-237:** a `ruff_python_parser` **oficial**, publicada no crates.io pelo próprio repositório do Ruff desde 23/06/2026. A última é a 0.0.24, de 10/12/2026. Ela não garante API estável.
- **Pela leitura do código dela, as quatro construções que hoje falham são aceitas** (`except A, B:`, t-string, aspas iguais na f-string, default de parâmetro de tipo). Falta executar.
- **As posições não mudam de unidade:** o leitor de hoje já usa bytes, e o do Ruff também. A diferença de intervalo que achei está na declaração com decorador, que não entra na `occKey`. **Minha previsão é que nenhuma `occKey` das fixtures muda;** a Parada 2 mede.
- **O leitor de hoje teria de ficar ao lado do novo.** O run de referência do Healthchecks é do perfil v8, e o `load` o extrai de novo com o leitor daquele perfil.
- **O custo maior não é o endereço, são as respostas:** com os 7 arquivos lidos, surgem declarações novas no Polar, e as ligações da amostra podem mudar de categoria.
- **Para a Parada 2 preciso da sua autorização** para baixar até 105 crates, 7,80 MB (seção 6).

Marcas: **[verificado]** é o que li no código ou executei; **[leitura]** é conclusão minha, ainda sem execução.

## 1. As candidatas

Metadados das APIs públicas do crates.io e do GitHub, em 15/12/2026 [verificado]; as respostas estão em `medicao-237\consultas\`.

| | A: `ruff_python_parser` | B: `rustpython-ruff_python_parser` | C: o Git do Ruff, preso a uma tag |
|---|---|---|---|
| Origem | crates.io, publicada pelo CI do `astral-sh/ruff` (commit `68ee7e86…`) | crates.io, "Unofficial fork for RustPython" | `astral-sh/ruff`, tag 0.17.7 |
| Quem mantém | a equipe do Ruff (donos: `charliermarsh` e `astral-crates-bot`) | uma pessoa, `youknowone` (Jeong, YunWon), o mesmo que publica o leitor de hoje | a equipe do Ruff |
| Licença | MIT | MIT | MIT |
| Última versão | 0.0.24, 10/12/2026 | 0.16.10, 07/10/2026 | 0.17.7, 10/12/2026 |
| Versões publicadas | 24, desde 23/06/2026 | 3, desde 29/03/2026 | — |
| Rust mínimo | 1.98 | 1.97 | 1.98 |
| Crates que traz, com ela | 57 (5,19 MB) | 102 (10,34 MB) | o repositório inteiro (cerca de 260 MB no GitHub) |

- **A e C são o mesmo código:** a 0.0.24 foi publicada do mesmo commit da tag 0.17.7. A crate tem conferência por hash no `Cargo.lock`, então a C não traz vantagem.
- **O Rust daqui serve:** 1.98.1. O CI usa o `stable` (`.github/workflows/ci.yml:11`).
- **O limite da A:** o README dela diz que a API é interna, instável e com quebras frequentes. A versão sobe a cada lançamento do Ruff. Fixar com `=0.0.24`, como já se faz com o leitor de hoje (`crates/librarian-ingest/Cargo.toml:13-14`), resolve; cada atualização vira trabalho.
- **A RD-33 fica desatualizada num ponto:** ela diz que o leitor do Ruff "não é publicado como biblioteca estável (git fixado num commit ou fork)". Continua sem ser estável, mas agora é publicado.
- **O leitor de hoje:** `rustpython-parser` 0.4.0 é de 06/08/2024 e continua sendo a última.
- **Outras que vi e descarto** [leitura]: `littrs-ruff-python-parser` e `sightline-ruff-python-parser`, cópias do Ruff feitas para outros projetos; `tree-sitter-python` e `libcst`, que têm outro formato de árvore.

**Recomendo medir a A.** A B é mais antiga, depende de uma pessoa e traz quase o dobro de crates.

### A candidata lê o 3.14?

Pela leitura do código na tag 0.17.7 [leitura; falta executar]:

- O `parse_module` só falha com erro de sintaxe. Sintaxe "nova demais para a versão-alvo" vai para uma lista à parte e não falha (`ruff_python_parser/src/lib.rs`, os comentários de `as_result` e `into_result`).
- O `except A, B:` entra nessa lista (`parser/statement.rs:1767`). Só `except A, B as e:` é erro, como no Python.
- Entram na mesma lista o default de parâmetro de tipo (`statement.rs:3840`), a t-string (`expression.rs:1432`) e as aspas iguais na f-string (`expression.rs:2087`).

O Python 3.14.10 do `venv-polar` aceita as quatro [verificado]. Ele serve de juiz na Parada 2.

## 2. O tamanho da troca

### O que o extrator usa da AST de hoje

Contagem por texto, com `medicao-237\uso-da-ast.js` [verificado]. Ela conta linhas que citam a AST; não pega o uso por variável já extraída de um nó.

| | `python.rs` | `python_types.rs` |
|---|---|---|
| Linhas com algum uso | 352 de 1.435 | 191 de 724 |
| `impl Visitor` | 4 (`:420`, `:715`, `:1089`, `:1378`) | 4 (`:238`, `:430`, `:564`, `:694`) |
| Métodos de visita redefinidos | 75, dos quais 56 por tipo de nó | 19, dos quais 15 por tipo de nó |
| Chamadas a `generic_visit_*` | 29 | 6 |
| Onde lê o texto | `:767-769`, chamado em `:52`, `:86`, `:114`, `:183` | `:86-87` (a anotação escrita como texto, `"T"`) |
| Onde o intervalo vira byte | `:268`, `:304`, `:310`, `:717`, `:730`, `:883` | `:61`, `:593` |

Fora desses dois arquivos, nada em `crates/*/src` usa a AST: só o nome `rustpython-parser/0.4.0` nos textos dos perfis (`lib.rs:32-66`). As regras (`resolve.rs`) recebem os fatos prontos, em bytes (`CallFacts`, `extractors/mod.rs:56`), e não mudam de forma.

### O que muda na AST

Comparação entre a `rustpython-ast` 0.4.0 local e a `ruff_python_ast` na tag 0.17.7 [verificado, nos dois códigos]:

| Assunto | Hoje | No Ruff | Onde toca |
|---|---|---|---|
| **Posições** | `TextRange`, em bytes | `TextRange`, em bytes | troca de tipo, não de conta |
| **Início de `def` e `class` com decorador** | no `def`/`class` | **no `@`** | `python.rs:386-394`, `:431-444`; `python_types.rs:304`. O início do símbolo já é levado ao `@` (`python.rs:895-899`) e não muda |
| Decorador | a expressão | um nó próprio, cujo intervalo inclui o `@` | `python.rs:303-305`, `:347-354`, `:896-911`; `python_types.rs:518-523`, `:663`, `:687`. Em `:897-898`, usar o intervalo do nó acharia o `@` do decorador anterior |
| Visitante | um método por tipo de nó, recebe o nó por valor | um `visit_stmt` e um `visit_expr`, recebem referência | os 71 métodos por tipo de nó viram braços de `match` |
| O que o visitante percorre sozinho | para em argumentos, `with`, `case` e compreensões (`python.rs:633`, `:736`, `:1320`) | desce em todos | `Binder` (`python.rs:1378`), `Stores` e `Returns` (`python_types.rs:430`, `:694`) passariam a ver mais |
| `async def`, `async for`, `async with`, `except*` | nós separados | um campo `is_async` ou `is_star` | 12 linhas em `python.rs`, 10 em `python_types.rs` |
| `elif` | um `if` dentro do `orelse` | uma lista de cláusulas | `python.rs:561-573`; `python_types.rs:180-183`, `:410` |
| Constantes | um nó `Constant` | um nó por tipo (texto, número, `None`, `...`) | `python.rs:724-726`, `:1040-1041`; `python_types.rs:66`, `:84-85`, `:666-683` |
| Argumentos de chamada e de classe | `args`, `keywords`, `bases` no nó | dentro de `arguments`, opcional na classe | 17 linhas em `python.rs`, 10 em `python_types.rs` |
| Parâmetros | `Arguments`, sempre presente | `Parameters`, opcional na `lambda` | 11 e 9 linhas |
| Comparação | `comparators` | `operands`, com o lado esquerdo dentro | `python.rs:1273-1274` |

Um ponto fora do extrator: o `string_len` não conhece o prefixo `t` (`identity.rs:183`). O texto chamado de uma expressão com t-string sairia com os espaços tratados errado.

### Dois jeitos de trocar [leitura]

1. **Porte direto:** reescrever os dois arquivos para a AST do Ruff. Mexe em cerca de 540 linhas e nos 94 métodos de visita. Como o leitor antigo tem de ficar (seção 4), o código de hoje continua ao lado.
2. **Tradutor:** um módulo novo transforma a árvore do Ruff na de hoje, e o extrator não muda. Toca `python.rs:767-769`, os 4 lugares que o chamam e o perfil novo. Perde o que a AST de hoje não representa: a t-string viraria f-string, e o default de parâmetro de tipo sumiria.

O tradutor também serve para medir: com ele, o extrator de hoje roda sem mudança sobre os dois leitores. A escolha para o passo, se houver, é da spec.

**O perfil novo (v12), nos dois jeitos:** `lib.rs:65`; `extractors/mod.rs:579-616` (o registro, `current`, `identities`, `marks_tests`, `schema_version`, `for_identity`).

## 3. Como a `occKey` é formada

[verificado]

1. O extrator registra cada chamada com um intervalo em bytes: `objeto.metodo(…)` guarda a **chamada inteira**; `f(…)` guarda só **o nome chamado** (`python.rs:1299-1309`).
2. O grafo põe o intervalo no id da ocorrência e na prova (`graph.rs:415`).
3. A `occKey` é `caminho@inicio-fim`, montada da prova (`tools/precisao/lib.js:92`).
4. O portão exige que cada `occKey` da fixture caia em exatamente uma chamada do run novo (`lib.js:99-117`). Se não achar, reprova (`portao.js:399`).

**São 385 `occKey` distintas do Python:** 184 do Healthchecks (171 da `amostra-hc` e 15 do `estrato-unique`, com 2 em comum) e 201 do Polar. Em todas, o texto no intervalo confere com o texto da fixture. Nenhuma chamada da amostra do Polar está dentro dos 7 arquivos não lidos.

**Por que prevejo zero mudanças** [leitura]: a chamada começa e termina no mesmo lugar nos dois leitores, e a diferença do decorador não a alcança. O que ainda pode surpreender: chamada dentro de f-string, textos colados um no outro e parênteses em volta do receptor.

**Se alguma mudar**, dá para reencontrá-la sem tocar na verdade, por dois caminhos independentes:
- a **identidade** da ocorrência (dono, texto chamado, ordem), que não usa bytes (RD-50, RD-114);
- o **fim da chamada** no mesmo arquivo, mais o texto.

Os dois concordando é reencontro certo. Um só, ou mais de uma opção, é caso duvidoso e vai para a lista. O de-para ficaria num arquivo à parte, e a fixture não muda (RD-57).

## 4. O que cada lugar sofreria

| Onde | Que posição guarda | Com um leitor novo |
|---|---|---|
| `amostra-hc`, `amostra-polar`, `estrato-unique` | a `occKey` (bytes) e `arquivo:linha` | nada, se a previsão da seção 3 valer |
| `amostra-usos`, `niveis`, `fatos` (fixtures) | só linha e texto | nada [leitura] |
| `linha-de-base.json` | nenhuma `occKey` do Python (a única é do ray tracer, `:3246`); guarda categorias, contagens e os 7 diagnósticos (`:5436-5442`) | **muda:** categorias e população do Polar |
| O gabarito | bytes em cada ocorrência (`gabarito/librarian.js:59-68`), comparados com o mypy e a execução por byte (`gabarito/medir.js:61-106`) | as saídas guardadas não mudam; uma rodada nova as refaz |
| `facts.jsonl` | linhas, trechos e o id da edition; nenhum byte | nada, se a edition antiga continuar abrindo |
| As editions da `.studio` | bytes nos ids dos símbolos e nos trechos; o grafo, em todo nó | nada, se o leitor antigo ficar |
| `.studio` de teste em `crates/librarian-studio/tests/evidence-v1/` | o mesmo, perfil v11 | nada, se o leitor antigo ficar |

**O leitor antigo tem de ficar.** O `load` extrai de novo com o perfil gravado na edition e recusa qualquer diferença (`lib.rs:456`, `:462`, `:517`, `:527-531`; no mapeamento eram as linhas 486-502). Os perfis na `.studio` original: Healthchecks e ray tracer, v8; Polar, v11. Todos citam o `rustpython-parser/0.4.0`, e os testes geram editions de vários perfis antigos, do v2 ao v10. Tirar o leitor antigo obrigaria a refazer os runs de referência, e os fatos apontam para a edition do Healthchecks.

**Os quatro hashes** não mudam com o perfil novo ao lado dos antigos. Só mudariam se entrasse um run de referência novo na `.studio` (a opção aberta pela RD-236).

**A lista dos 7 diagnósticos (RD-236):** a edition guardada continua com os 7, e o run novo passaria a ter 0. Hoje o portão usa a mesma lista nos dois lugares (`portao.js:587`, `:592`). Seria preciso separar em duas.

**As respostas do Polar mudam** [leitura; o tamanho fica para a Parada 2]. Com os 7 arquivos lidos:
- 9 chamadas da amostra têm a verdade num deles: PL-080, PL-084 e PL-092 (hoje `candidatos_falsos`, e artefatos do recorte), PL-151, PL-158, PL-167, PL-170, PL-172 e PL-175 (hoje `sem_candidato`);
- as outras podem mudar, porque entram declarações com nomes que já existem. Um nome que passe de 8 declarações vira lacuna;
- a população cresce: o mypy vê 1.185 chamadas dentro dos 7 (`docs/reports/documentacao-5f/parada-1.md`, seção 3).

## 5. O plano da Parada 2

Tudo em `medicao-237\`, com as crates num `CARGO_HOME` próprio dentro dela.

1. **As construções.** Um arquivo pequeno por caso, nos dois leitores e no Python 3.14: `except A, B:`, `except* A, B:`, `except A, B as e:` (tem de falhar), t-string, aspas iguais na f-string, default de parâmetro de tipo. Junto, os casos de intervalo: decorador, receptor entre parênteses, chamada dentro de f-string, textos colados, BOM, CRLF e acentos.
2. **Os arquivos reais.** Cada `.py`, nos dois leitores e no Python 3.14:
   - o Healthchecks e o recorte do Polar, pelas fontes guardadas nas editions;
   - o Polar inteiro, pelo clone `d15f7e7`, com os 40 não lidos à parte (37 pelo `except`, 3 por outros erros, que ainda não sei quais são).

   Sai a contagem: quantos só o novo lê, quantos só o de hoje lê, quantos nenhum.
3. **As chamadas, direto da árvore.** Para cada arquivo lido pelos dois, o conjunto das `occKey` de um e do outro, sem passar pelo extrator. Mede a pergunta 3 sem depender do tradutor.
4. **O extrator inteiro.** Uma cópia do `librarian-ingest` em `medicao-237\`, com o tradutor. Gera o grafo do Healthchecks e do recorte do Polar nos dois leitores e compara símbolos, ocorrências, identidades e fatos das chamadas. Nos arquivos que os dois leem, o esperado é igual; cada diferença é listada.
5. **As 385 `occKey`** procuradas no grafo novo, com o reencontro da seção 3 para as que faltarem.
6. **As respostas da amostra do Polar** com os 7 arquivos dentro: quantas das 201 mudam de categoria. É o dado que falta para o custo da linha de base.

## 6. O que precisa ser baixado

Lista resolvida pelo `cargo generate-lockfile`, que só consulta o índice. Conferi que nenhum `.crate` desceu. Tudo vem do crates.io e ficaria em `C:\Users\beatl\librarian-gabaritos\medicao-237\cargo-home\`. A lista inteira, com versão, tamanho, licença e data, está em `medicao-237\tamanhos.txt`.

| Pacote | O que é | Tamanho |
|---|---|---|
| **1 (recomendado)** | a candidata A com as suas dependências, o leitor de hoje para comparar, `serde_json` e `sha2` | **105 crates, 7,80 MB**; 35 delas (3,22 MB) ainda não estão nesta máquina |
| 2 (opcional) | a candidata B | mais 47 crates, 5,30 MB |

As principais do pacote 1: `ruff_python_parser` (582 KB), `ruff_unicode_names2` (331 KB), `ruff_python_ast` (148 KB), `ruff_python_trivia` (19 KB), `ruff_source_file` (16 KB), `ruff_unicode_names2_generator` (15 KB) e `ruff_text_size` (12 KB), todas 0.0.24. A cópia do `librarian-ingest` (item 4 do plano) usa as dependências do `Cargo.lock` do repositório, que copio do cache local.

Compilar executa os scripts de build dessas crates, como em qualquer `cargo build`. O `%USERPROFILE%\.cargo` não é tocado.

## 7. Conferências

- `git status` limpo antes deste relatório; `git diff` de `crates/` e `tools/` vazio.
- Os quatro hashes da `.studio` original, iguais aos de sempre: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d7f89…`.
- Para comparar as ASTs, li 13 arquivos de texto do Ruff na tag 0.17.7, pelo GitHub (guardados em `consultas\ruff-0.17.7\`). Não são a crate, e nada foi compilado.
- **O que não conferi:** nada da candidata foi executado. Tudo que a seção 1 diz sobre o 3.14 é leitura.

## 8. Para você decidir

1. **Autoriza baixar o pacote 1?** Sem ele a Parada 2 não começa.
2. **Quer também o pacote 2?** Recomendo que não: a resposta sobre a B só importaria se a A não servisse.

## Para validar

- `tools/precisao/lib.js:92` e `crates/librarian-ingest/src/extractors/python.rs:1299-1309`: como a `occKey` nasce.
- `crates/librarian-ingest/src/lib.rs:517-531`: por que o leitor antigo tem de ficar.
- `tools/precisao/portao.js:587` e `:592`: a mesma lista de diagnósticos nos dois lugares.
- A página da crate A: <https://crates.io/crates/ruff_python_parser>.
