# Passo 5e, Parada 0: a capa dos READMEs e o pedido de instalação do `venv-polar`

**Data:** 09/12/2026. **Sessão:** nova. **Spec:** [spec-05e-polar.md](../../plano/spec-05e-polar.md).

Nada de código mudou. Nada foi instalado. A `.studio` original não foi tocada. As saídas fora do Git estão em `C:\Users\beatl\librarian-gabaritos\passo-05e\` (com `LEIAME.txt`).

## 1. Conferência de entrada [verificado]

- HEAD `b0ddaa989c1135d4ef9b62e528436b4ec06ea32a` (`b0ddaa9`), o commit da documentação 5e.
- `git status --porcelain` antes de qualquer mudança: só `?? docs/img/cover/cover-pt-br.png` e `?? docs/img/cover/cover.png`. Não havia mais nada.

## 2. A capa dos READMEs (à parte do 5e)

### 2.1 As imagens novas [verificado]

| Arquivo | Existe | Formato |
|---|---|---|
| `docs/img/cover/cover.png` | sim, sem commit | PNG 1774×887, 1.272.639 bytes |
| `docs/img/cover/cover-pt-br.png` | sim, sem commit | PNG 1774×887, 1.273.112 bytes |

Os nomes e as extensões são os que você pediu.

### 2.2 A troca da referência [verificado]

Hoje, **os dois READMEs** usam `docs/img/librarian-cover-pt-BR.jpg`, inclusive o inglês. Essa capa fica fora de `docs/img/cover/`. Mudou só o `src`; o `alt` e o `width="100%"` ficaram como estavam:

```diff
--- a/README.md
+++ b/README.md
@@ -1,5 +1,5 @@
 <p align="center">
-  <img src="docs/img/librarian-cover-pt-BR.jpg" alt="Librarian cover: Graph Engine tests without explaining, Evidence Builder organizes and selects, agents interpret outside the core" width="100%">
+  <img src="docs/img/cover/cover.png" alt="Librarian cover: Graph Engine tests without explaining, Evidence Builder organizes and selects, agents interpret outside the core" width="100%">
 </p>
--- a/README.pt-BR.md
+++ b/README.pt-BR.md
@@ -1,5 +1,5 @@
 <p align="center">
-  <img src="docs/img/librarian-cover-pt-BR.jpg" alt="Capa do Librarian: Graph Engine testa sem explicar, Evidence Builder organiza e seleciona, os agentes interpretam fora do núcleo" width="100%">
+  <img src="docs/img/cover/cover-pt-br.png" alt="Capa do Librarian: Graph Engine testa sem explicar, Evidence Builder organiza e seleciona, os agentes interpretam fora do núcleo" width="100%">
 </p>
```

`git diff --stat`: 2 arquivos, 1 linha em cada. Os finais de linha (LF) não mudaram.

### 2.3 Os outros arquivos de `docs/img/cover/` e as referências [verificado]

O método: `git grep -n -F <nome>` nos arquivos rastreados `*.md`, `*.html`, `*.rs`, `*.ts`, `*.js`, `*.css` e `*.json`. Depois rodei o mesmo grep sem filtro de tipo, e deu os mesmos arquivos.

| Arquivo | Referências | Tipo da referência |
|---|---|---|
| `docs/img/cover/base.png` (imagem, 1735×907) | `docs/img/cover/cover.html:59` (`img.src = 'base.png';`) | **uso**: o `cover.html` desenha a capa antiga sobre ela |
| | `CONTEXTO-CONTINUIDADE.md:698`, `docs/reports/mapeamento/01-mapa-geral.md:194` | menção em texto, nos dois casos como "capa antiga" |
| `docs/img/cover/cover.html` (não é imagem: é a página que gerava a capa antiga) | `CONTEXTO-CONTINUIDADE.md:698`, `docs/reports/mapeamento/01-mapa-geral.md:194` | só menção em texto; nenhum uso |

**O que o grep não pega:**
- um caminho montado em tempo de execução, por exemplo `'cover/' + nome`;
- arquivos fora do Git (a `.studio`, `target/`, as saídas em `librarian-gabaritos`);
- outra grafia do nome (caixa diferente ou caminho codificado em URL);
- links de fora do repositório, como a imagem de prévia social configurada no GitHub, posts ou outros repositórios que apontem para o arquivo pelo `raw.githubusercontent.com`.

**Não apaguei nada.** Pela sua regra, o `base.png` é usado em outro lugar (`cover.html:59`) e o `cover.html` tem referência (as menções em texto). Isso fica como decisão sua (seção 4, D0-1).

### 2.4 O que apaguei e o que ficou

- **Apagado:** nada.
- **Ficou em `docs/img/cover/`:** `base.png` e `cover.html`, rastreados; `cover.png` e `cover-pt-br.png`, novos, sem commit.
- **Fora de `docs/img/cover/`, fora do pedido:** a `docs/img/librarian-cover-pt-BR.jpg` deixa de ser usada pelos READMEs. Ela continua citada em texto em `docs/plano/decisoes.md:1206` (RD-90, que não se edita) e em `docs/reports/passo-01/parada-2.md:198`. Não toquei nela, porque o commit da capa leva só `README.md`, `README.pt-BR.md` e `docs/img/cover/`. Em `docs/img/` ficam também as capas antigas (`capa.png`, `cover-en.png`, `cover-pt-BR.png`, `librarian-cover-en.jpg`) e o `studio.png`. A limpeza delas é para quando você pedir.

### 2.5 O commit da capa (depois do seu "validado")

Arquivos: `README.md`, `README.pt-BR.md`, `docs/img/cover/cover.png`, `docs/img/cover/cover-pt-br.png` e o que você decidir na D0-1. Separado do 5e. Este relatório vai no commit do 5e, não no da capa.

## 3. O que vou instalar para o `venv-polar` (RD-206): o pedido de autorização

### 3.1 O que já existe [verificado]

- **`uv` 0.13.6** (`329bf9448`, 26/10/2026), instalado pelo WinGet em `C:\Users\beatl\AppData\Local\Microsoft\WinGet\Packages\astral-sh.uv_…\uv`. **Não instalo outro `uv`.** O lock pede `uv_build>=0.13,<0.14` (`server/pyproject.toml`), e a versão casa.
- **Python 3.14.10** (CPython, `windows-x86_64`), já instalado pelo `uv` em `C:\Users\beatl\AppData\Roaming\uv\python\cpython-3.14.10-windows-x86_64-none\`. É o mesmo do `venv-hc` (`venv-hc\pyvenv.cfg`: `version_info = 3.14.10`). **Não instalo outro Python.**
  - O catálogo deste `uv` não tem nada mais novo no 3.14 (`uv python list`). A spec cita a documentação do 3.14.11. Ver a decisão D0-2.
- **O clone do Polar** em `C:\Users\beatl\librarian-gabaritos\polar\`, em `d15f7e7beb7d6e825d39fc576b6a1983dde3031d`, com `git status` limpo.
- `C:\Users\beatl\librarian-gabaritos\venv-polar\` não existe.

### 3.2 O que a instalação faz

O comando, na pasta `C:\Users\beatl\librarian-gabaritos\polar\server\`:

```
UV_PROJECT_ENVIRONMENT=C:\Users\beatl\librarian-gabaritos\venv-polar  uv sync --locked --python 3.14.10
```

- O `UV_PROJECT_ENVIRONMENT` põe o ambiente em `venv-polar\`, e não no `server\.venv`.
- O `--locked` recusa a instalação se o `uv.lock` não bater com o `pyproject.toml`. Nada é resolvido de novo.
- Instala o projeto `polar` (editável, dentro do clone, que não muda), o `polar-currency` do workspace e o grupo `dev`, que traz o mypy.

**O que entra** [verificado no `uv.lock`, pelo `C:\Users\beatl\librarian-gabaritos\passo-05e\scripts\lock.py`]:
- 246 pacotes no lock; 4 deles são do workspace (`polar`, `polar-currency`, `polar-internal-sdk`, `event-mover`). O `uv sync` sem `--all-packages` instala só o `polar` e o que ele usa.
- Versões que a régua usa: **mypy 2.4.1**, **pydantic 2.14.4** (o plugin `pydantic.mypy` vem dele), pydantic-core 2.50.5, SQLAlchemy 2.1.6, FastAPI 0.165.0.
- **15 pacotes do OpenTelemetry vêm do GitHub por git** (`override-dependencies`, `server/pyproject.toml:201-220`), em dois commits fixos: `open-telemetry/opentelemetry-python@caedf13e` e `opentelemetry-python-contrib@5e23f93d`. O `uv` clona esses dois repositórios no cache e constrói os pacotes. São pacotes de Python puro [leitura].
- **Sem roda para Windows com Python 3.14:** só o `uvloop` 0.22.1, que o lock já tira no `win32` (`uv.lock:4670`, citado na spec). Nenhum pacote precisa de compilador C [verificado pelas tags das rodas do lock; leitura quanto ao que o `uv` escolhe na hora].

**Tamanho estimado:**
- Download das rodas: até **154 MB** (o teto, com todos os pacotes do lock).
- Os dois clones do OpenTelemetry no cache: algumas dezenas de MB [leitura].
- O `venv-polar` instalado: **de 500 a 800 MB** [leitura; o `venv-hc`, menor, tem 166 MB].
- O cache do `uv` (`C:\Users\beatl\AppData\Local\uv\cache`, hoje 469 MB) cresce mais ou menos o tamanho do download.

**O que fica fora do repositório:** o `venv-polar\`; o que o `uv` acrescenta ao seu cache; e, depois, o cache do mypy (na Parada 1, numa pasta em `passo-05e\`, não no clone). No repositório do Librarian nada muda. No clone do Polar, o `uv sync` não deve escrever nada; confiro com `git status` depois.

**Como desfazer:**
- Apagar `C:\Users\beatl\librarian-gabaritos\venv-polar\`.
- Opcional: `uv cache prune`, que tira do cache o que nenhum ambiente usa.
- Não use `uv cache clean`: ele apaga também o que o `venv-hc` aproveita.
- O `uv` e o Python 3.14.10 já estavam aí antes e ficam.

**Se o `uv sync --locked` falhar no Windows:** paro e trago a saída. A G2 (o scip-python no WSL) pede uma autorização nova (RD-206).

## 4. Decisões que dependem de você

**D0-1. O `base.png` e o `cover.html` da capa antiga.**
- *Em palavras simples:* os dois são o "molde" da capa velha: a página `cover.html` desenha a capa sobre a foto `base.png`. Agora as capas novas chegam prontas, e o molde não é mais usado por nenhum README nem pelo código.
- *Analogia:* é o negativo de uma foto que você já trocou no porta-retratos. Ninguém mais revela a partir dele, mas dois cadernos antigos dizem "o negativo está na gaveta".
- *Opções:*
  - (a) apagar os dois com `git rm`, no commit da capa. As menções em `CONTEXTO-CONTINUIDADE.md:698` e `01-mapa-geral.md:194` descrevem um estado antigo e já os chamam de "capas antigas". O primeiro não se edita.
  - (b) manter os dois.
  - (c) apagar só o `cover.html`. Nesse caso o `base.png` fica sem uso.
- *Recomendação:* **(a)**. Os dois formam um par, e o Git guarda o histórico se você quiser o molde de volta.

**D0-2. O Python do `venv-polar`: o 3.14.10 que já está aí, ou atualizar para o 3.14.11.**
- *Em palavras simples:* o Polar pede "Python 3.14 ou mais novo". Já há um 3.14.10 instalado. A spec cita a documentação do 3.14.11, e este `uv` não conhece o 3.14.11. Para tê-lo, seria preciso atualizar o `uv` antes (uma instalação a mais).
- *Analogia:* é usar o carro que já está na garagem, com a revisão de setembro, em vez de comprar o modelo de outubro. Para o trajeto (a lista de funções embutidas e o mypy) os dois são iguais.
- *Opções:*
  - (a) o 3.14.10, sem instalar nada além do `venv-polar`;
  - (b) atualizar o `uv` e instalar o 3.14.11.
- *Recomendação:* **(a)**. Numa versão de correção, a lista de nomes embutidos não muda [leitura]. Na Parada 1, o inventário do módulo `builtins` é tirado desse Python, e o relatório diz qual foi.

## 5. Arquivos criados ou mudados

| Arquivo | O quê |
|---|---|
| `README.md:2` | o `src` da capa passa a `docs/img/cover/cover.png` |
| `README.pt-BR.md:2` | o `src` da capa passa a `docs/img/cover/cover-pt-br.png` |
| `docs/reports/passo-05e/parada-0.md` | este relatório |
| `C:\Users\beatl\librarian-gabaritos\passo-05e\LEIAME.txt`, `scripts\lock.py` | fora do Git |

**O que validar:** o diff da seção 2.2; a D0-1; a D0-2; e a autorização da seção 3.
