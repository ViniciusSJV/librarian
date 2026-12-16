# Limpeza de disco (RD-235), Parada 2: o que saiu e as conferências

15/12/2026, sobre `b62cd1f`. Os números dos itens são os do [parada-1.md](parada-1.md), seção 7.

**Resumo**

- **Saíram só os itens confirmados: 1 a 25**, com uma exceção pedida por você no item 18. Liberaram **27,88 GB**.
- **A `.studio` original está intacta**, com os quatro hashes iguais aos de antes.
- **O portão deu APROVADO** nos três projetos, sem nenhuma chamada mudando de categoria. Os 570 testes passam.
- **O `polar-d2` tem agora uma segunda cópia**, no backup de 15/12.
- **As medições do passo 5d e da documentação 5d saíram do `%TEMP%`** para `librarian-gabaritos\` (seções 3.1 e 3.2).

## 1. A cópia do `polar-d2`, antes de apagar

Copiado da `.studio` original para `C:\Users\beatl\librarian-backups\2026-12-15\studio\projects\polar-d2\`. A cópia tem 266 arquivos e o hash `77d5301bfc83…`, igual ao da original [verificado].

O `LEIAME.txt` desse backup ganhou uma linha, a seu pedido: o `polar-d2` entrou em 15/12/2026, com os 266 arquivos e o hash.

## 2. O que foi apagado

Cada item foi listado de novo logo antes de apagar. Todos tinham os mesmos arquivos e o mesmo tamanho da Parada 1, e nenhum existe mais [verificado]. O GB desconta os arquivos com dois nomes.

| Nº | O quê | Arquivos | GB |
|---|---|---|---|
| 1 | `librarian\target\` | 39.957 | 22,593 |
| 2 | `librarian-gabaritos\rt-copia-target\` | 1.996 | 0,429 |
| 3 | `librarian-gabaritos\rt-target\` | 142 | 0,015 |
| 4 | `librarian-gabaritos\rs-sonda-target\` | 73 | 0,023 |
| 5 | `librarian-gabaritos\passo-00\trabalho\` | 5.858 | 0,889 |
| 6 | `librarian-gabaritos\passo-00\tentativa-1-trabalho\` | 1.275 | 0,009 |
| 7 | `%TEMP%\librarian-copies\` | 3.638 | 0,001 |
| 8 | `%TEMP%\librarian-telas-JpjYVa\` | 38 | 0,005 |
| 9 | `%TEMP%\librarian-telas-YBiKP2\` | 38 | 0,005 |
| 10 | `librarian-backups\2026-12-03\` | 977 | 0,175 |
| 11 e 12 | `librarian-gabaritos\passo-03\` (o ensaio e o resto) | 2.244 | 0,382 |
| 13 | `librarian-gabaritos\passo-00\baterias\` e `baterias-extra\` | 1.516 | 0,138 |
| 14 | `librarian-gabaritos\passo-00\tentativa-1-saida\` | 10 | 0,025 |
| 15 | `librarian-gabaritos\passo-01\` | 147 | 0,016 |
| 16 | `librarian-gabaritos\passo-baterias\` | 707 | 0,084 |
| 17 | `librarian-gabaritos\passo-05e\final2\` | 5 | 0,190 |
| 18 | `librarian-gabaritos\passo-05e\med\`, menos o `hco-hoje.jsonl` | 44 | 0,831 |
| 19 | `librarian-gabaritos\documentacao-5e\med\` | 17 | 0,667 |
| 20 | `librarian-gabaritos\passo-05e\final\` | 5 | 0,188 |
| 21 | `librarian-gabaritos\passo-05e\refino\` | 4 | 0,163 |
| 22 | `librarian-gabaritos\passo-05e\d12\` | 6 | 0,068 |
| 23 | `librarian-gabaritos\passo-05e\tipos\mypy-cache\` | 18 | 0,247 |
| 24 | `rt-copia-target`, `rt-target` e `rs-sonda-target` em `librarian-backups\2026-11-30\librarian-gabaritos\` | 2.211 | 0,467 |
| 25 | `librarian-backups\2026-12-02\` | 975 | 0,175 |

O `hco-hoje.jsonl` ficou onde estava, com o mesmo sha256 antes e depois (`0c6cfc8eb4e2…`).

## 3. O que ficou e por quê

| O quê | Por quê |
|---|---|
| Tudo o que está no Git; a `.studio` original | Regra da RD-235 |
| `librarian-backups\2026-12-15\` | O backup mais recente, agora com os três projetos |
| `librarian-backups\2026-11-30\studio\` (item 26) | A única cópia de antes das migrações dos passos 3 e 5a |
| O resto de `librarian-backups\2026-11-30\` | O backup do gabarito do 2.4e. **O `librarian-gabaritos.manifesto.txt` ainda lista as três compilações do item 24**, e por isso não bate inteiro |
| `polar` e `venv-polar` | Até o fim do 5g |
| `passo-05e\final3`, `tipos`, `scripts`, `cmp`, `librarian-ws`, `orig-copia`; `documentacao-5f` | O 5g, a RD-237 e o segundo projeto Rust |
| `saida`, `rt-copia`, `venv-hc`, `sondas`, `diag`, `passo-00\saida` | O gabarito |
| `passo-05f` | A verdade validada do Polar |
| `passo-04b`, `passo-05a`, `05b`, `05c`, `baterias-2`; `passo-05e\baterias` e `baterias-b` (item 27) | Sua decisão |
| Os itens 28 a 30, em `%TEMP%\claude\s\` | Sua decisão. Do 28 e do 29, só as medições foram movidas (seções 3.1 e 3.2); o 30 não foi tocado |
| `librarian-gabaritos\passo-05d\` e `documentacao-5d\` (novas) | As medições do passo 5d e da documentação 5d |

### 3.1. As medições do passo 5d (item 29), movidas do `%TEMP%`

Elas só existiam no `%TEMP%`, onde uma limpeza do Windows as apagaria. A seu pedido, foram movidas:

- **De:** `C:\Users\beatl\AppData\Local\Temp\claude\s\671487535244\scratchpad\5d\med\`.
- **Para:** `C:\Users\beatl\librarian-gabaritos\passo-05d\med\`, com um `LEIAME.txt` e a lista dos hashes (`med.sha256.txt`).
- **Conferido** [verificado]: 18 arquivos, 168.264.254 bytes (0,16 GB). O sha256 de cada um é igual ao de antes; a origem só foi apagada depois de a cópia bater.

**Ficou no `%TEMP%`** o resto da pasta `5d\`: as cópias compiladas (`base\`, `novo\`, `final\`, `final2\`), as baterias, os relatórios do portão, os logs, os scripts e o `mudancas.json`. O `docs/reports/passo-05d/parada-1.md:222` e o `parada-2.md:64` ainda citam os caminhos antigos.

### 3.2. As medições da documentação 5d (item 28), movidas do `%TEMP%`

O mesmo caso, com o mesmo cuidado, a seu pedido:

- **De:** `C:\Users\beatl\AppData\Local\Temp\claude\s\505502695141\scratchpad\5d\*.jsonl`. **Lá não havia uma pasta `med`:** as medições estavam soltas, ao lado da cópia do código e da compilação. Movi só os `.jsonl`.
- **Para:** `C:\Users\beatl\librarian-gabaritos\documentacao-5d\med\`, com um `LEIAME.txt` e a lista dos hashes (`med.sha256.txt`).
- **Conferido** [verificado]: 16 arquivos, 167.597.802 bytes (0,16 GB), com o sha256 igual antes e depois. A origem só foi apagada depois de a cópia bater.

**Ficou no `%TEMP%`** o resto: `repo\`, `target\`, `scripts\`, `portao-todas\` e os `.json`. O `docs/reports/documentacao-5d/parada-1.md:13` ainda cita o caminho antigo.

## 4. O espaço livre

| Momento | Livre (GB) |
|---|---|
| Parada 1 | 541,98 |
| Depois da cópia do `polar-d2`, antes de apagar | 543,10 |
| Depois de apagar | **570,98** |
| Depois do build, dos testes e do portão | **564,92** |


**Por que 570,98 GB, e não 541,98 + 27,88 = 569,86 GB?** A conta parte do número errado: quando comecei a apagar, o livre já era 543,10 GB, e 543,10 + 27,88 = 570,98. Os 27,88 GB são a própria diferença medida no disco.

- **O 1,12 GB a mais apareceu antes de apagar**, entre a medição da Parada 1 e a das 20:36. Como a cópia do `polar-d2` gastou 0,23 GB nesse meio-tempo, cerca de 1,35 GB foram liberados por outra coisa.
- **Não sei o que liberou esse 1,35 GB.** O que vi: o Windows Update instalou atualizações às 20:04 (log do sistema), e você fechou o VS Code no intervalo. Os dois são possíveis, e não provei nenhum.
- **A soma dos itens dá 27,79 GB, não 27,88.** A diferença de 0,09 GB é compatível com o disco reservar espaço em blocos inteiros, um pouco mais que o tamanho de cada arquivo [leitura minha, não medida].

Sobre o que veio depois:

- O `target/` voltou com 6,0 GB, contra os 22,6 GB de antes. Ele volta a crescer com o uso.
- Os testes recriaram a `%TEMP%\librarian-copies`, quase vazia, como esperado.

## 5. As conferências

**Os hashes da `.studio` original**, depois de apagar e de novo depois do portão [verificado]:

| | Arquivos | Hash | Igual a antes |
|---|---|---|---|
| `healthchecks` | 933 | `cbf718d99cc6…` | sim |
| `raytracer` | 43 | `44c30cc5b50d…` | sim |
| `polar-d2` | 266 | `77d5301bfc83…` | sim |
| `facts.jsonl` | | `57a5546d7f89…` | sim |

Os fontes dos três projetos também não mudaram: `6c05a7a`, `e38254b` e `d15f7e7`, sem mudanças.

**O cargo, do zero:**

| Comando | Saída | Tempo | Resultado |
|---|---|---|---|
| `cargo build --workspace --locked` | 0 | 20 s | |
| `cargo test --workspace --locked` | 0 | 46 s | 570 passam, 0 falham, 1 ignorado, como no 5f |

**O portão**, contra a linha de base de hoje, não regravada: saída 0, **APROVADO**, em 906 s com a compilação, sobre as fontes `184761be…` (245 arquivos). Chamadas que mudaram de categoria: **nenhuma**.

| Projeto | `correta` | `fora_certa` | `ambigua` | `candidatos_falsos` | `sem_candidato` | `link_falso` |
|---|---|---|---|---|---|---|
| Healthchecks (171) | 87 | 19 | 17 | 15 | 33 | 0 |
| Ray tracer (70) | 52 | 5 | 2 | 1 | 10 | 0 |
| Polar (180) | 43 | 43 | 26 | 33 | 35 | 0 |

O relatório é igual ao da última rodada do 5f (`librarian-gabaritos\passo-05f\portao-final\relatorio.md`), tirados os ids dos runs e a linha do binário (`diff`).

**Não rodei** as baterias de tela nem o comando do gabarito: não estavam pedidos, e nenhum arquivo deles foi apagado, só as compilações que o gabarito refaz.

## 6. O que mudou no repositório

- `docs/reports/limpeza-disco/`: este relatório e o da Parada 1.
- `docs/plano/00-estado.md`:
  - "Próximo trabalho": sai a limpeza; a primeira passa a ser a medição do leitor de Python (RD-237);
  - "Dados fora do Git": o que saiu, o backup do `polar-d2`, o manifesto de 30/11 sem as três compilações e as medições do passo 5d e da documentação 5d no lugar novo;
  - a linha "Atualizado em".
- Nenhuma crate mudou (RD-91). Nenhuma decisão nova pede número de RD.

## 7. Proposta de mensagem de commit

```
docs: limpeza de disco (RD-235), 27,9 GB liberados, polar-d2 no backup e proximo trabalho (RD-237)
```
