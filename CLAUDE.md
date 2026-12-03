# Librarian

**Comece por [docs/plano/00-estado.md](docs/plano/00-estado.md)**: onde estamos, o próximo passo e o que está congelado. O plano é [docs/plano/PLANO.md](docs/plano/PLANO.md); as decisões, [docs/plano/decisoes.md](docs/plano/decisoes.md) (RD-1 a RD-144).

## O que o Librarian é

Um hub de evidências sobre código (RD-3). Ele liga cada chamada como um compilador: **linha cheia** quando o tipo permite afirmar; **tracejada** ("pode ser A ou B") quando há candidatas e o código não decide; **lacuna** quando não sabe, e diz que não sabe. A partir de um ou mais nós de entrada, percorre "quem chama" e "o que é chamado" e entrega ao agente, pelo contrato, as fichas, as ligações, os selos, as lacunas e o que ficou de fora.

Ele **não interpreta, não mede, não executa, não propõe e não fala com LLM**. Isso é dos agentes (léxico, acervo, impacto, experimentos, documentação). Visão completa: [docs/plano/visao-e-metodo.md](docs/plano/visao-e-metodo.md).

## Regras fixas

- **O agente propõe; o usuário valida (DEC-22).** A verdade das amostras, a aprovação de fatos e o visto de uma ligação são do usuário. O que o agente acha vai marcado como proposta até a validação.
- **O portão de precisão decide se um passo passa (DEC-34).** Ele mede as ligações contra a verdade validada (`tools/precisao/`), fora do Librarian. Reprovou, o passo não passa; exceção só com justificativa caso a caso e aprovação do usuário.
- **O núcleo não gera texto (RD-38).** Ele produz dados estruturados: fichas, ligações, selos, lacunas, cortes, recusas e claims conferidos. Avisos e recusas são frases fixas com identificador; todo texto para pessoas e todo prompt para modelos é do agente.
- **O back-end é todo em inglês (RD-20):** identificadores, enums, campos, avisos, limites, recusas e logs. Cada aviso tem um identificador fixo `UPPER_SNAKE` do catálogo único (RD-54, RD-60). O português fica nos docs, nos relatórios, nos commits, no front e nos agentes.
- **O passado é laboratório; a verdade validada fica (RD-21).** As fixtures de `tools/precisao/fixtures/` e o gabarito do 2.4e são a régua das ligações. As fixtures não mudam (RD-57); qualquer ajuste na verdade validada só em passo próprio, validado pelo usuário (RD-21).
- **Fonte é o código** (RD-6), mais `docs/reports/mapeamento/` e `docs/plano/` (RD-28, RD-59). Os outros `.md` do repositório (inclusive `ESTADO-ATUAL.md`, `DECISOES.md`, o PLANO antigo e o CTX) são histórico: não são fonte.
- **Toda afirmação sobre o código leva `ARQUIVO:linha`**, separando o que foi verificado (lido ou executado) do que é leitura do agente. Todo "sem uso" achado por grep diz o que o método não pega.
- **Até o fim do passo 8, nenhum `.md` novo fora de `docs/plano/` e `docs/reports/`** (os READMEs da raiz são exceção), e cada relatório de passo diz o que mudou em cada crate (RD-91). A limpeza dos `.md` antigos e a documentação nova ficam para depois do passo 8.
- **Commits em português, sem acentos e sem coautoria.** Documentação e código validados pelo usuário antes do commit. **Push só quando o usuário pedir.**

## Vocabulário

- **Linha cheia, tracejada, lacuna** (as três certezas). **Homônimos** (o mesmo nome em mais de uma declaração).
- **Visto:** a validação de uma ligação por uma pessoa, ao lado do veredito da regra; só de pessoa (RD-35, RD-52). **Ponta "não seguida":** a tracejada sem visto onde o percurso para (RD-36, RD-53).
- **Id de identidade** (não muda com o corpo nem com as linhas acima) e **id de prova** (o trecho exato) (RD-18, RD-47).
- **Portão** só para o **portão de precisão** e o **portão de claims** (RD-39). O resto é **conferência** (ex.: a conferência do léxico, a conferência do pacote).
- **Conferir**, nunca "provar". **Acervo** é o `facts.jsonl` do projeto (os fatos aprovados).
- **Gap, cut, refusal, error, adjustment** são os cinco tipos do catálogo (RD-60).

## Como trabalha uma sessão de implementação

1. **Lê só** este arquivo, `docs/plano/00-estado.md` e a spec do seu passo (`docs/plano/spec-NN-*.md`). Abre um relatório do mapeamento, a classificação ou o desenho só nas seções que a spec cita.
2. **Trabalha em paradas**, as que a spec define. Em cada parada: para, lista os arquivos criados ou mudados e diz ao usuário o que validar (`arquivo:linha`, o que deve aparecer).
3. **Roda o portão de precisão** onde a spec manda, e os testes e as baterias de tela quando mexe em código (seção "Comandos").
4. **Trabalha sobre cópia da `.studio`**; confere ao fim que a original não mudou.
5. **Nada de commit sem o usuário escrever "validado".**
6. **Ao fechar o passo**, atualiza `docs/plano/00-estado.md` (no mesmo commit da documentação do passo). Depois do push, confere que o CI passou em Ubuntu e em Windows (pela API pública do GitHub, com `curl`; linha "CI depois do push" em "Comandos"); só então o passo está fechado (RD-120).
7. Achou algo que a spec não previu: registra e pergunta. Não decide sozinho nem reabre uma RD.

## Comandos

Na raiz do repositório, no Git Bash. Fontes `031f5d0d…` (242 arquivos), desde o passo 5b.

| Para quê | Comando | Conferido |
|---|---|---|
| Portão de precisão | `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json` | passo 5b (03/12/2026, fontes `031f5d0d…`): saída 0, **APROVADO** sobre a `.studio` original, contra a linha de base do 5a, não regravada, sem nenhuma chamada mudando de categoria; cerca de 5 a 6 min (343 s com a compilação; 307 s sem; o binário do 5a, 295 s; `docs/reports/passo-05b/parada-2.md`, seções 4 e 10.4). No passo 5a (03/12/2026, fontes `17592156…`): saída 0, **APROVADO** sobre a `.studio` original já com as marcas dos 26 fatos, contra a linha de base regravada no passo 5a, sem nenhuma chamada mudando de categoria; antes de gravar, aprovado contra a do passo 4b; o diff da linha de base só muda os ids dos runs e o registro da `.studio` (`studio_original`), nenhuma contagem (`docs/reports/passo-05a/parada-2.md`, seção 12). No passo 4b (02/12/2026, fontes `6b761a46…`): saída 0, **APROVADO** contra a linha de base regravada no passo 4b, sem nenhuma chamada mudando de categoria; antes de gravar, aprovado contra a do passo 4 com `--previsao tools/precisao/previsao-passo-04b.json`, as 8 mudanças previstas (de `ambigua` a `correta`, todas do ray tracer) e nenhuma outra; 0 `link_falso` nos dois projetos (`docs/reports/passo-04b/parada-2.md`). No passo 4 (fontes `ca8cf3dc…`): saída 0, **APROVADO** contra a linha de base regravada no passo 4 (a régua da RD-130: cheias certas e `fora_certa`; 0 `link_falso` nos dois projetos), sem nenhuma chamada mudando de categoria; antes de gravar, aprovado contra a do passo 3 com `--previsao tools/precisao/previsao-passo-04.json`, as 24 mudanças previstas e nenhuma outra (`docs/reports/passo-04/parada-2.md`). No passo 3 (fontes `cd9908f0…`, `.studio` com as chaves `healthchecks` e `raytracer`): saída 0, **APROVADO**, igual à linha de base, mais a conferência nova das `occKey` (0 colisões; RD-115), como no passo 2 (fontes `5ac2085f…`; só mudam os ids dos runs, o binário e a data; RD-70), como no passo 1 (fontes `1d715027…`) e no passo 0 (`a782e06`, fontes `3aeb2fa7…`); cerca de 4 min. Compila o `target/release` antes, roda sobre uma cópia da `.studio` e confere que a original não mudou. Relatório em `%TEMP%\librarian-precisao-relatorio` (ou `--saida <pasta>`). `--fontes <hash>` trava as fontes medidas; `--gravar-base` só com aprovação do usuário. Detalhe: `tools/precisao/README.md` |
| Gabarito, um comando (RD-30, RD-66 a RD-68) | `node tools/precisao/gabarito/gabarito.js --saida <pasta nova, fora do repositório> --venv <virtualenv do Healthchecks>`; só a comparação sobre saídas guardadas: `--de <saída> --etapas medir,tabelas` | passo 0: cerca de 20 min (19 no `librarian.js`). Grava `versoes.json`, `comandos.json` e `hashes.txt`; as réguas rodam em cópias. Python: mypy + execução (reserva, RD-66); Rust: execução + índice SCIP do rust-analyzer 1.98.1 (RD-67). A suíte do Healthchecks sai 1 no Windows: aceita só com as 29 falhas conhecidas (`gabarito/falhas_hc.js`, RD-68). O `medicao.json` sobre as saídas do 2.4e sai idêntico byte a byte; a contagem por pares distintos vai para `medicao-distintos.json` (RD-70) |
| Testes | `cargo test --workspace --locked` | passo 5b (03/12/2026): saída 0; 541 passam, 0 falham, 1 ignorado (entraram os 9 de `tests/declaracoes_5b.rs`). No passo 5a (03/12/2026): saída 0; 532 passam, 0 falham, 1 ignorado (saíram os testes do texto gravado e da medição; a conta na seção 3.3 de `docs/reports/passo-05a/parada-2.md`); também num checkout limpo com `core.autocrlf=true`. No passo 4b: saída 0; 557 passam, 0 falham, 1 ignorado (entraram os 10 de `tests/tipo_escrito_4b.rs`). No passo 4: saída 0; 547 passam, 0 falham, 1 ignorado (entraram os 6 de `tests/marca_4.rs`; no passo 3, com a correção do CI, 541). No passo 3: 540 passam, 0 falham, 1 ignorado (no passo 2, 530; entraram os 10 dos ids e da chave; `docs/reports/passo-03/parada-2.md`, seção 4) |
| Baterias de tela vivas (DEC-47) | uma por vez: `node tools/precisao/telas.js --so <nome>` (antes, uma vez: `npm ci --prefix tools/precisao`); N rodadas isoladas de cada: `bash docs/reports/baterias/dados/rodadas.sh <pasta> <N> <nomes…>` | passo 0 (RD-71): espera da página em 180 s; as 12 com três ou mais rodadas seguidas sem falha (1.028 verificações; cerca de 15 min por rodada das 12). Passo pequeno das baterias (RD-73, 01/12/2026): as duas instáveis corrigidas nas baterias; 2.4c e 2.4d-0 com 10 rodadas isoladas seguidas sem falha, as outras 7 de `docs/reports/` com uma. **Nova tentativa só por falha do CDN**, nas 9 de `docs/reports/`: se **todas** as falhas de uma abertura são pedidos a `cdn.jsdelivr.net` (a página importa o three.js de lá), a bateria abre a página de novo, até 3 vezes (4 aberturas no total), e escreve `NOVA TENTATIVA` na saída, com as falhas; o `telas.js` mostra no resumo ("N nova(s) tentativa(s) por CDN"), e isso não é falha. Havendo qualquer outra falha na mesma abertura (`/api/status`, erro de script, outro pedido), a bateria para na hora. **Desde o passo 1 são 10 baterias** (saíram a `tela-simplificacao` e a `tela-passo6`, RD-44), todas com uma rodada isolada sem falha em 01/12/2026, e **a abertura da página não pede nada ao CDN** (o three.js saiu com a cidade, RD-80; conferido, RD-87): a nova tentativa das 9 não dispara mais na abertura, e a `tela-estado` não a tem. O ELK ainda vem do CDN ao abrir a vista Caminho (até o passo 8). O lote inteiro (sem `--so`) não é a linha de base |

| Marca dos fatos aprovados por agente (passo 5a, RD-154) | `node docs/reports/passo-05a/dados/marcar-fatos.js --studio <.studio> --carimbo 2026-12-03T12:00:00Z --ids F1,…,F26`; na `.studio` do repositório só com `--original`. Os casos: `node docs/reports/passo-05a/dados/testar-marcar-fatos.js` | passo 5a (03/12/2026): na `.studio` original, marcados 26 de 26 com o carimbo acima; `facts.jsonl` `57a5546d…` e Healthchecks `cbf718d99cc6…`, iguais aos previstos; registro em `.studio/migracoes/`. Acrescenta só no fim do `facts.jsonl`; recusa sem escrever (id fora do acervo, revogado, repetido, marca em parte, carimbo sem `Z`); com tudo marcado não acrescenta nada. Um backup de antes do 5a precisa dele, com o mesmo carimbo, para servir de `.studio` |
| CI depois do push (RD-120) | sem o `gh` nesta máquina, pela API pública: `curl -s "https://api.github.com/repos/ViniciusSJV/librarian/actions/runs?head_sha=<commit>"` (o estado e o resultado do run) e `curl -s "https://api.github.com/repos/ViniciusSJV/librarian/actions/runs/<id>/jobs"` (o estado e o resultado de cada job). O `.github/workflows/ci.yml` roda `cargo test --workspace --locked` em `ubuntu-latest` e `windows-latest` | o passo só fecha com os dois jobs `completed`/`success`. Um job cancelado não conta como verde: a matriz para os outros quando um falha. Os logs pedem login: quando um job falhar, o usuário cola o log |

Códigos de saída do portão: 0 aprovado (ou só medição), 1 reprovado, 2 não conseguiu medir.

## Congelado até o passo 8 (RD-27)

O código fica e funciona, **sem melhora**: o léxico, a busca, o acervo, os agentes, o perfil do Django e o parser do Ruff. A tradução do passo 2 os alcança (RD-61); nada mais. O Medir, a Escada, a Régua e o portão de mudanças saíram da superfície no passo 1 e ficam compilados e sem rota até a fase dos agentes (RD-23, RD-81). As instruções ao modelo e o campo `language` ficam até o passo 5 (RD-82).

## Não editar

[docs/historico/](docs/historico/), as seções datadas do [CONTEXTO-CONTINUIDADE.md](CONTEXTO-CONTINUIDADE.md) e as decisões já registradas em [docs/plano/decisoes.md](docs/plano/decisoes.md) (decisão nova entra como RD nova, validada pelo usuário).
