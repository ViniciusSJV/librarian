# librarian-ingest — acervo estrutural de fontes

`librarian-ingest` lê fontes locais e produz uma **edition** verificável em arquivos,
sem banco nem LLM. Sobre a edition verificada, oferece o grafo sintático, a busca
lexical e a ponte `prepare` até um `PreparedQuery`; veja [SEARCH](SEARCH.md).
Nada disso gera afirmações semânticas.

| Comando | Resultado |
| --- | --- |
| `generate`, `verify`, `show` | Edition, conferência histórica ou contra o projeto atual, consulta de símbolo |
| `graph` (formato `v1` ou `v2`), `verify-graph` | Grafo derivado dos snapshots; `v2` é o contrato neutro |
| `search` | Ranking lexical e vizinhança do primeiro resultado |
| `prepare`, `verify-prepared` | Fichas estruturais, dossiê e `PreparedQuery` conferidos, refeitos byte a byte |
| `investigate inventory` | Inventário de operações derivado da edition e do grafo, por regras declaradas |

## Extractors e perfis

A linguagem entra somente por `src/extractors/`. Cada extractor declara as
declarações (`extract`), as ocorrências sintáticas (`observe`), os tipos alvo de
candidatos por nome e os tipos de navegação que a busca não ranqueia. Um **perfil**
versionado do registry reúne a identidade gravada no manifest, as extensões
descobertas, os extractors, os limites, a versão do grafo e os limites da busca.
`generate` usa o perfil atual. A verificação usa o perfil da identidade gravada
na edition e recusa as desconhecidas; editions antigas nunca são reinterpretadas.
Há doze perfis. `generate` usa o v12 (`Registry::current`), e os anteriores continuam lidos e reproduzíveis com `generate_with_profile`. A identidade completa de cada um está nas constantes `EXTRACTOR*`, em `src/lib.rs`.

| Perfil | Linguagens | O que acrescenta |
| --- | --- | --- |
| v1 | Rust | Congelado por fixtures e goldens em `tests/fixtures/v1` |
| v2 | Rust e Python | Python, com o mesmo adaptador Rust do v1 |
| v3 | Rust e Python | Campos como símbolos, acessos a atributos, e chamadas e bases como candidatos por nome |
| v4 | Rust e Python | Em Rust, literais de struct, escritas de campo e o tipo escrito no `impl` |
| v5 | Rust e Python | Nomes usados como valor, variáveis de módulo, variantes, padrões e laços |
| v6 | Rust e Python | Em Python, parâmetros, testes de pertença e nomes ligados a uma lista |
| v7 | Rust e Python | Em Rust, closures de cadeias de iteradores como laços e o tipo escrito do receptor de uma chamada de método |
| v8 | Rust e Python | Em Rust, o tipo escrito da base de um acesso ou de uma escrita de campo |
| v9 | Rust e Python | A regra que deu cada tipo do receptor (`type_rule`), nas duas linguagens; no Python, o tipo do receptor e a classe como candidata de uma chamada de método (passo 2.3a) |
| v10 | Rust e Python | A identidade de cada símbolo e de cada ocorrência (passo 3, RD-106 a RD-114); edition no formato 2 |
| v11 | Rust e Python | A marca de teste pelo lugar, com o critério, e no Python o símbolo de módulo dono do que nenhuma declaração contém (passo 4, RD-16, RD-126, RD-131); edition no formato 3 |
| v12 | Rust e Python | **Atual.** O Python lido pelo `ruff_python_parser` 0.0.24, por um tradutor que escreve a árvore de antes; a anotação escrita como texto ainda é lida pelo `rustpython-parser`; o arquivo com t-string ou com default num parâmetro de tipo é recusado com diagnóstico; o Rust como no v11 (passo 5f2, RD-238 a RD-240, RD-245); edition no formato 3 e a versão do grafo do v11 (RD-244) |

Na descoberta, do v8 ao v12, o perfil ignora as pastas `.git`, `.hg`, `.svn`, `.venv`, `venv`, `.tox`, `.nox`, `__pycache__`, `.mypy_cache`, `.pytest_cache`, `.ruff_cache`, `site-packages`, `node_modules`, `target` e `.studio`.

`tests/agnostic.rs` impede nomes de linguagem em grafo, busca e `prepare`.
`tests/python.rs` cobre o G5: um projeto misto Rust + Python passa por edition, grafo,
busca e `prepare` sem mudar esses módulos.
`suggested_inputs(root)` lista as pastas e os arquivos do topo que o perfil atual
percorreria. O studio usa isso para projetos sem `Cargo.toml`.

## Executar

Crie `sources-config.json` com a seleção do seu projeto:

```json
{"project":"meu-projeto","inputs":["src","tests","Cargo.toml","Cargo.lock"]}
```

Diretórios incluem `.rs` e `.py` recursivamente; arquivos explicitamente indicados entram
mesmo sem essa extensão, como fontes auxiliares. Todos os caminhos são relativos
à raiz informada, usam `/` e precisam existir. Entradas sobrepostas são deduplicadas.
Symlinks, escapes da raiz, arquivos especiais e caminhos não UTF-8 são recusados.
Erros de leitura interrompem a geração; erros de análise preservam o snapshot e
produzem diagnósticos. Dentro dos diretórios indicados, só ficam de fora as pastas que o perfil ignora.

Na raiz do Librarian, usando um destino novo cujo diretório pai já exista:

```sh
cargo run --locked -p librarian-ingest --bin librarian_ingest -- generate /caminho/projeto sources-config.json /caminho/edicao-nova
cargo run --locked -p librarian-ingest --bin librarian_ingest -- verify /caminho/edicao-nova
cargo run --locked -p librarian-ingest --bin librarian_ingest -- verify /caminho/edicao-nova /caminho/projeto
cargo run --locked -p librarian-ingest --bin librarian_ingest -- show /caminho/edicao-nova nome_da_funcao
```

`generate` e `verify` retornam 0 quando não há diagnósticos; 2 indica diagnósticos
de extração ou divergência na comparação atual. Erros de uso, leitura ou integridade
retornam 1. Uma edição com erro de sintaxe pode ser íntegra e incompleta; inspecione
`diagnostics.json`. `show` procura o nome exato e exibe todos os homônimos.

## Artefatos e contratos

| Arquivo | Conteúdo |
| --- | --- |
| `manifest.json` | Formato/extrator, seleção, metadados Git opcionais, contagens, hashes dos registros e limites. Publicado por último. |
| `sources.jsonl` | Caminho relativo, ID, hash, tamanho em bytes e linguagem de cada fonte. |
| `symbols.jsonl` | Declarações, escopo sintático local, referência ao trecho e presença literal de `#[test]`. |
| `chunks.jsonl` | Fonte, intervalo de bytes e linhas e hash do trecho. |
| `diagnostics.json` | Erros de parsing e de UTF-8 por fonte. |
| `snapshots/<sha256>` | Bytes originais, deduplicados por conteúdo, sem normalizar CRLF/BOM. |

Bytes começam em zero e o fim é exclusivo. Linhas começam em um e o fim é
inclusivo. IDs de fontes combinam hash do caminho e hash do conteúdo; IDs de
símbolos/trechos acrescentam tipo e intervalo. Mudança de arquivo cria nova
identidade: IDs não representam continuidade histórica automática de um símbolo.

O extrator usa `syn` 3.0.5 e spans de `proc-macro2`. Declarações incluem módulos,
structs/enums/unions, traits, aliases, funções, métodos, impls, constantes,
estáticos, campos nomeados e variantes de enum. Trechos podem se sobrepor (módulo, impl e método). Documentação associada
por atributos entra no span; comentários comuns permanecem no snapshot. O flag
`is_test` observa `#[test]`, sem reconhecer automaticamente frameworks externos.
Não há expansão de macros, avaliação de `cfg`, resolução entre arquivos, imports
catalogados, grafo de chamadas ou inferência de comportamento. Ambas as alternativas
de compilação condicional podem aparecer. Rust inválido não recebe extração parcial.

O extrator Python usa, no perfil atual (v12), o `ruff_python_parser` 0.0.24, por um tradutor (`src/extractors/tradutor.rs`) que escreve a árvore do `rustpython-parser` 0.4.0; o `rustpython-parser` continua lendo as anotações escritas como texto e todo o Python dos perfis v2 a v11.
- **Declarações:** classes (`class`), funções (`function`, inclusive aninhadas), métodos
  (`method`), campos (`field`) e variáveis de módulo (`variable`). O trecho começa no primeiro decorator. Os nomes qualificados usam ponto
  (`Classe.metodo`).
- **Ocorrências:** chamadas (`call_observed`, `method_call_observed`), anotações e bases
  (`type_reference`, com candidato por nome, inclusive referências em string),
  retornos declarados e atribuições (`local_binding`). Nos perfis novos, também acessos a
  atributos, bases de classe, nomes usados como valor ou escritos, argumentos nomeados,
  parâmetros, testes de pertença, nomes ligados a uma lista, laços e blocos `with`.
- **Candidatos e navegação:** chamadas, acessos a atributos, bases, nomes usados como
  valor e argumentos nomeados se ligam pelo nome a declarações da mesma linguagem. São
  candidatos, não resolução. A classe é navegação: os métodos é que são as respostas da busca.
- **Testes:** `is_test` observa nomes `test*`/`Test*` (convenção do pytest), não execução.
- **Limites:** não há resolução de imports, despacho dinâmico nem avaliação de
  decorators. Um arquivo que não faz parse vira diagnóstico, sem extração parcial. No v12,
  o leitor do Ruff lê a sintaxe nova (como o `except A, B:` do 3.14); a t-string e o default
  num parâmetro de tipo, que a árvore de antes não guarda, fazem o arquivo ser recusado
  inteiro, com o diagnóstico `python_construct_not_supported`. Nos perfis v2 a v11, o parser
  cobre a sintaxe até cerca do Python 3.12, e sintaxe mais nova vira diagnóstico.

O catálogo **não é um dossiê de fatos** e não gera afirmações semânticas. `prepare`
transforma resultados da busca em fichas **estruturais** (onde está cada declaração)
para o Graph Engine de dossiês; essas fichas não respondem à pergunta.

## Integridade, memória e limites

`Catalog::load` verifica o marcador final, hashes dos registros, bytes dos
snapshots, identidades e contagens, e reexecuta a extração para conferir os registros.
Isso exige a versão do extrator registrada; outras versões são recusadas. Carrega
snapshots e índices de fonte/ID/caminho/nome em memória, com custo proporcional ao
acervo. `source_by_path`, `symbols_named`, `chunk` e `excerpt` permitem consultas
exatas. `SearchIndex` acrescenta ranking lexical de perguntas e `Graph` acrescenta
relações sintáticas; veja [SEARCH](SEARCH.md). Não há embeddings ou interpretação por LLM.

`compare_current` informa arquivos alterados/indisponíveis e novos arquivos do
escopo selecionado; erros ao enumerar esse escopo são erros explícitos. Verificação
histórica não depende da raiz original. Não corrige hashes nem reescreve edições.

Os arquivos são lidos individualmente uma vez durante a geração. Não há snapshot
atômico do repositório. HEAD/estado Git são observações opcionais anteriores às
leituras e podem ser nulos se Git estiver indisponível; não autenticam os bytes.
Registros de conteúdo são determinísticos para a mesma entrada e versão do
extrator; metadados Git podem mudar independentemente. Não há timestamp obrigatório.

Falha de escrita pode deixar uma pasta parcial; ausência de `manifest.json` impede
carregamento. Destinos existentes nunca são sobrescritos. Hashes não autenticam
autoria e não impedem substituição coerente de todo o acervo. Preserve os artefatos
como bytes ao versioná-los: por exemplo, configure `caminho/do/acervo/** -text`
em `.gitattributes`, evitando conversão de finais de linha pelo Git.

## Testar

```sh
cargo test --locked -p librarian-ingest
cargo test --workspace --locked
```

Os testes cobrem spans Unicode/CRLF/BOM/shebang, macros/cfg, reprodutibilidade,
destinos existentes, mudanças atuais, adulteração, diagnósticos e caminhos inválidos.
Também cobrem a regressão da edition v1 congelada (`v1_regression.rs`), o contrato
`syntax-graph-v2` (`graph_v2.rs`), a ponte `prepare` (`prepare.rs`) e a fronteira
sem linguagem (`agnostic.rs`).
