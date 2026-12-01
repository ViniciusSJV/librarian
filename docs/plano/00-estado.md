# Estado em uma página

**Atualizado em:** 01/12/2026 (fim do passo pequeno das baterias).

## Onde estamos

- **Mapeamento do repositório: fechado.** Relatórios 01 a 09 em [docs/reports/mapeamento/](../reports/mapeamento/), todos validados pelo usuário; o 09 é o inventário das mensagens (`75952f8`).
- **Decisões: 73**, em [decisoes.md](decisoes.md) (RD-1 a RD-73; validadas). Classificação, visão e desenho copiados para esta pasta (RD-59).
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

## Próximo trabalho

1. **A decisão das 26 tracejadas (a)** (RD-72): em que passo entram. São as tracejadas em que o tipo está disponível e a regra não o lê; hoje nenhum passo do plano trata delas.
2. **Uma parada curta de documentação**, antes do passo 1: levar às specs e ao PLANO o que ficou registrado abaixo.
3. **Passo 1** ([spec-01](spec-01-remocao.md)): só depois desses dois, e com autorização do usuário.

## Registrado para as specs (sem mudança nelas)

As RD-66, RD-67, RD-69, RD-72 e RD-73 citam onde entram, mas as specs e o PLANO não foram mudados:
- spec-01 (RD-73), as 3 baterias vivas de `crates/librarian-studio/tests/tela/`:
  - a `tela-passo6` e a `tela-simplificacao` saem no passo 1 (RD-44);
  - a `tela-estado`, que fica, ganha no próprio passo 1 a mesma nova tentativa das baterias de `docs/reports/` (só para falha do CDN).
  
  Até lá, as três ficam como estão (mexer nelas muda o hash das fontes do portão), com a regra "roda de novo, isolada";
- spec-03: os descritores do Python sem índice SCIP (RD-66) e os do Rust (RD-67, RD-69: o caminho do arquivo ou o alvo de compilação nos binários, nas cenas e nos testes de integração; o detalhe na Parada 1 do passo 3);
- spec-04 e PLANO: as 26 tracejadas (a) ("o tipo está disponível") não têm passo no plano; a decidir em que passo entram (RD-72);
- spec-06: RD-69;
- spec-08 (RD-73), terceiros sem CDN no front:
  - o three.js sai com a cidade 3D, então não precisa de cópia local;
  - o que o front simples precisar de terceiros, como o ELK do fluxograma, vem de cópia local, sem CDN.
  
  A página de hoje importa os dois de `cdn.jsdelivr.net` (`crates/librarian-studio/web/index.html:403-407`, e o ELK em `:7474`).

Quando entram nas specs é decisão do usuário.

## Congelado até o passo 8 (RD-27)

O léxico, a busca, o acervo, os agentes, o perfil do Django e o parser do Ruff: o código fica e funciona, sem melhora. O passo 2 traduz os textos deles (RD-61).

## Dados fora do Git

- `.studio/` (os runs; `healthchecks-25597e41` e `renderer-9b78f3a9`): toda sessão trabalha sobre cópia.
- Backup do passo 0 em `C:\Users\beatl\librarian-backups\2026-11-30\` (a `.studio` e o gabarito do 2.4e; manifestos e `LEIAME.txt` ao lado).
- O gabarito do 2.4e em `C:\Users\beatl\librarian-gabaritos\saida`; a rodada do passo 0 em `C:\Users\beatl\librarian-gabaritos\passo-00\` (a saída, as cópias e as rodadas das baterias); as rodadas do passo pequeno das baterias em `C:\Users\beatl\librarian-gabaritos\passo-baterias\`.
- Projetos analisados: Healthchecks em `6c05a7a`, ray tracer em `e38254b`, congelados.

## Notas

- `ESTADO-ATUAL.md` deixou de ser a entrada: é histórico desde 30/11/2026, com uma linha no topo apontando para este arquivo.
