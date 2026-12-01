# Estado em uma página

**Atualizado em:** 01/12/2026 (fim do passo 2).

## Onde estamos

- **Mapeamento do repositório: fechado.** Relatórios 01 a 09 em [docs/reports/mapeamento/](../reports/mapeamento/), todos validados pelo usuário; o 09 é o inventário das mensagens (`75952f8`).
- **Decisões: 105**, em [decisoes.md](decisoes.md) (RD-1 a RD-105; validadas). Classificação, visão e desenho copiados para esta pasta (RD-59).
- **Sessão de documentação: fechada em 30/11/2026.** Plano, decisões, specs dos passos 0 a 8 e o contrato v0 nesta pasta.
- **Passo 0, preparação: fechado em 30/11/2026** ([spec-00-preparacao.md](spec-00-preparacao.md)). Relatórios [parada-1.md](../reports/passo-00/parada-1.md) e [parada-2.md](../reports/passo-00/parada-2.md), validados; decisões RD-66 a RD-72. `crates/` não mudou (fontes `3aeb2fa7…`).

| Parada do passo 0 | O quê | Estado |
|---|---|---|
| 1 | Backup da `.studio` e do gabarito; o gabarito com um comando (`tools/precisao/gabarito/gabarito.js`); a régua do Rust pelo índice SCIP (RD-67); o Python na reserva (RD-66); a suíte do Healthchecks com o conjunto exato de falhas (RD-68) | feita (`a782e06`) |
| 2 | Conferências do desenho (RD-69); a linha de base do portão, não regravada (RD-70); a contagem por pares distintos à parte (RD-70); as baterias isoladas, três rodadas, espera de 180 s (RD-71); as tracejadas por causa (RD-72) | feita (`19d84b5`) |

- **Passo pequeno das baterias: fechado em 01/12/2026** (RD-71, RD-73). Relatórios [parada-1.md](../reports/baterias/parada-1.md) (o diagnóstico) e [parada-2.md](../reports/baterias/parada-2.md) (a correção). `crates/` não mudou (fontes `3aeb2fa7…`).
  - **A abertura da página** travava quando o DNS de `cdn.jsdelivr.net` falha: a página importa o three.js de lá, e sem ele o script não roda. As 9 baterias de `docs/reports/` agora abrem de novo, até 3 vezes, **só quando todas as falhas daquela abertura são do CDN**, e escrevem `NOVA TENTATIVA` na saída, com as falhas; o `telas.js` conta essas linhas no resumo. Se houver qualquer outra falha na abertura, a bateria para na hora.
  - **"Limpar as escolhas volta à caixa"** (2.4c e 2.4d-0) usava uma espera fixa de 900 ms, e o `edge()` aceitava qualquer resposta de `/api/calls`. Agora a bateria espera a resposta do "limpar" e a caixa voltar, e o `edge()` só aceita a resposta da sua semente. O número de verificações não mudou.
  - **Rodadas:** a 2.4c e a 2.4d-0 com 10 rodadas isoladas seguidas sem falha cada; as outras 7 de `docs/reports/`, uma cada, inteiras. Houve 7 novas tentativas por CDN em 27 rodadas, todas resolvidas na segunda abertura.

- **Documentação 2: fechada em 01/12/2026.** Relatórios [parada-1.md](../reports/documentacao-2/parada-1.md) e [parada-2.md](../reports/documentacao-2/parada-2.md). Nada de código, fixtures, `crates/` ou originais mudou.
  - **As RD-66 a RD-73 nas specs e no PLANO:** spec-01 (a `tela-estado` ganha no passo 1 a nova tentativa por CDN; até lá, as 3 baterias de `crates/` ficam com "roda de novo, isolada"), spec-03 (os descritores: Rust pelo índice SCIP, Python sem índice), spec-04 (as 26 (a) vão para o 4b), spec-06 (os 40 pares), spec-08 (terceiros sem CDN).
  - **RD-74, o tipo de relação no contrato:** `relation_kind` (`call`, `field_read`, `field_write`, `control_dependence`) e `call_kind`, por emenda ao v0 ([contrato](contrato/delivery-v0.schema.json) e a cópia no desenho, seção 10); os tipos não calculados declarados pelo aviso `RELATION_KIND_NOT_COMPUTED` (`cut`); exemplos refeitos em [contrato/exemplos/](contrato/exemplos/LEIAME.md). O v0 aceita correções até o fim do passo 2, e no passo 2 só as duas listas fechadas que a RD-58 deixou abertas; depois, qualquer mudança é versão nova.
  - **RD-75:** ideia sem data no PLANO ("Depois do passo 8").
  - **RD-77:** o `traversal` ganha `out_of_project` (a linha cheia para fora), por emenda ao v0; os valores da tracejada (`not_followed` e os outros três) só com a certeza `dashed`.
  - **RD-78:** o `traversal` ganha `gap` (a lacuna), exigido na lacuna e só nela; emenda ao v0.
  - **RD-79:** o `traversal` ganha `cut` (a ligação em que o percurso parou por limite entra na entrega, apontada pelo `at_link` do aviso); emenda ao v0.
  - **RD-76, o passo 4b** ([spec-04b](spec-04b-tipo-escrito.md)): o tipo escrito nas 26 tracejadas (a), entre o passo 4 e o 5; o passo 6 depende dele.

- **Passo 1, remoção: fechado em 01/12/2026** ([spec-01](spec-01-remocao.md), com a seção "Fechamento"). Relatórios [parada-1.md](../reports/passo-01/parada-1.md) (o mapa e as decisões 1 a 9) e [parada-2.md](../reports/passo-01/parada-2.md) (a remoção); decisões RD-80 a RD-91. Fontes do portão `1d715027…` (239 arquivos).
  - **Saiu da superfície:** o envio a um modelo (o transporte, o Ollama, a biblioteca de modelos, o SYSTEM, as skills, `modelfiles/` e `skills/`), a prosa, a Escada, a Régua, o Medir tudo, a pergunta de desempenho, o Portão 3 (o fato de mudança é recusado até o passo 8), 12 rotas, a cidade 3D e o three.js (RD-80, RD-86). A página não pede nada ao CDN na abertura (RD-87); o ELK ainda vem de lá na vista Caminho.
  - **Ficou compilado e sem rota** o que vai para um agente (RD-81; a lista em `parada-2.md`, seção 1.5). **Ficam até o passo 5** as instruções ao modelo, o `language` (RD-82) e o campo da medição no formato do pacote (RD-88: perguntas novas gravam "sem medida").
  - **O ciclo da lacuna** saiu do `ladder` para `crates/librarian-studio/src/lacuna.rs` (RD-42).
  - **Conferido:** `cargo test --workspace --locked` saída 0 (524 passam, 1 ignorado); as 10 baterias com uma rodada isolada sem falha; o portão **APROVADO**, igual à linha de base; a `.studio` original inalterada.
  - **READMEs novos** (pt-BR e inglês) e a capa ajustada (RD-90). A limpeza dos `.md` antigos e a documentação nova ficam para depois do passo 8 (RD-91).

- **Passo 2, inglês e catálogo: fechado em 01/12/2026** ([spec-02](spec-02-ingles-e-catalogo.md), com a seção "Fechamento"). Relatórios [parada-1.md](../reports/passo-02/parada-1.md) (o catálogo proposto e as decisões 1 a 13) e [parada-2.md](../reports/passo-02/parada-2.md) (o código); decisões RD-92 a RD-105. Fontes do portão `5ac2085f…` (241 arquivos).
  - **O catálogo** mora em `crates/librarian-core/src/catalog.rs`: 135 identificadores (22 `gap`, 8 `cut`, 66 `refusal`, 4 `adjustment`, 35 `error`), cada um com tipo e frase fixa em inglês; os 13 selos, o `basis`, o `call_kind` e o `relation_kind` também. Um teste confere que ele é o do schema.
  - **O contrato v0 está fechado:** o `CatalogId` (30 `gap` e `cut`) e o `basis` (`name`, `receiver`, `type`, `import`, `scope`) viraram listas fechadas (RD-95, RD-97). Daqui em diante, mudança no contrato é versão nova (RD-74).
  - **Toda rota que falha** devolve `{"error": {id, kind, message, details}}` (RD-93, RD-94); a página traduz pelo identificador, de um lugar só.
  - **O que está gravado ficou como estava** (RD-92): os textos e códigos do query, do bundle, do pacote, da sugestão e do `facts.jsonl` passam ao catálogo no passo 5 (spec-05, item 10). Os scripts do `grep` de português estão em `docs/reports/passo-02/dados/`.
  - **Conferido:** `cargo test --workspace --locked` saída 0 (530 passam, 1 ignorado); as 10 baterias com uma rodada isolada sem falha (945 verificações); o portão **APROVADO**, igual à linha de base, também com o leitor novo sobre o binário do passo 1; a `.studio` original inalterada.

## Próximo trabalho

1. **Passo 3** ([spec-03](spec-03-ids.md)), com autorização do usuário.

Ordem dos passos: 1, 2, 3, 4, 4b, 5, 6, 7, 8 ([PLANO](PLANO.md)).

## Congelado até o passo 8 (RD-27)

O léxico, a busca, o acervo, os agentes, o perfil do Django e o parser do Ruff: o código fica e funciona, sem melhora. O passo 2 traduziu os textos deles (RD-61), menos o que está gravado (RD-92).

## Dados fora do Git

- `.studio/` (os runs; `healthchecks-25597e41` e `renderer-9b78f3a9`): toda sessão trabalha sobre cópia.
- A rodada do passo 1 (as baterias e o portão) em `C:\Users\beatl\librarian-gabaritos\passo-01\`.
- Backup do passo 0 em `C:\Users\beatl\librarian-backups\2026-11-30\` (a `.studio` e o gabarito do 2.4e; manifestos e `LEIAME.txt` ao lado).
- O gabarito do 2.4e em `C:\Users\beatl\librarian-gabaritos\saida`; a rodada do passo 0 em `C:\Users\beatl\librarian-gabaritos\passo-00\` (a saída, as cópias e as rodadas das baterias); as rodadas do passo pequeno das baterias em `C:\Users\beatl\librarian-gabaritos\passo-baterias\`.
- Projetos analisados: Healthchecks em `6c05a7a`, ray tracer em `e38254b`, congelados.

## Notas

- `ESTADO-ATUAL.md` deixou de ser a entrada: é histórico desde 30/11/2026, com uma linha no topo apontando para este arquivo.
