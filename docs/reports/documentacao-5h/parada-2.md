# Documentação do passo 5h, Parada 2: a escrita

**Data:** 22/12/2026. **Sessão:** de documentação, a mesma da Parada 1. Nada mudou em `crates/`, `tools/`, nas fixtures, na linha de base nem na `.studio` original; nada foi instalado; nenhum commit.

**Marcas:** [verificado] = lido no código ou nos documentos, ou executado nesta sessão.

## 1. O contrato v0 está fechado: a conta da seção 15.6 da Parada 1 estava incompleta [verificado]

A RD-289 pediu para conferir no texto da spec-02 que um código novo de lacuna abriria o contrato v1.

- **A spec-02, item 1** (`docs/plano/spec-02-ingles-e-catalogo.md:22`): "**o prazo das correções do v0** (RD-74): neste passo, só são correções do v0 as duas que a RD-58 deixou abertas (`decisoes.md:809`): o `CatalogId` e o `basis` como listas fechadas. Qualquer outra mudança no contrato, neste passo ou depois, é versão nova; do fim deste passo em diante, o v0 não aceita mais correções."
- **O desenho, seção 8** (`docs/plano/desenho.md:71`): "**Catálogo único e versionado;** enum fechado por versão do contrato; identificador desconhecido → 'lacuna desconhecida'." A emenda da decisão 74 (`desenho.md:109`) repete o prazo: "qualquer outra mudança no contrato, no passo 2 ou depois, é versão nova".
- **O contrato** (`docs/plano/contrato/delivery-v0.schema.json:80-97`): o `CatalogId` é um `enum` fechado, com o `NO_CANDIDATE_IN_PROJECT` (`:87`) e o `TEST_ONLY_CANDIDATE` (`:95`).
- **A RD-238, condição 5** recusou um aviso próprio num caso igual: "do fim do passo 2 em diante, qualquer mudança no contrato é versão nova (spec-02, item 1); um aviso próprio pediria o contrato v1 agora, por 0 casos nos três projetos."

**O que estava incompleto:** a seção 15.6 da Parada 1 contou o código novo como "um acréscimo" ao `enum`. Pela spec-02, qualquer acréscimo é versão nova, então as opções (b) e (c) abririam o contrato v1 só por isso. A Parada 1 continua como estava, e a RD-289 registra a correção.

## 2. O que esta parada escreveu

| Arquivo | O que mudou |
|---|---|
| `docs/plano/decisoes.md` | As RD-280 a RD-290, transcritas do texto do usuário, antes de "Notas para as specs". O "Estado" no topo ganha a linha da documentação 5h. Na RD-283 e na RD-284, a nota de que a conferência da frase foi feita e decidida na RD-289. Na RD-287, a exceção do `step`, que vem da RD-290 |
| `docs/plano/spec-05h-type-checking-overload.md` | Nova, no formato da spec-05g. Itens: o objetivo, as RD, as dependências, o que muda (0 a limpeza; 1 os fatos; 2 o `TYPE_CHECKING`; 3 as `@overload`; 4 as marcas; 5 os testes), o que não muda, os limites, as paradas (P1 a limpeza; P2 a regra e o ensaio; P3 o fechamento), o critério de pronto, o portão, os riscos e as conferências |
| `docs/plano/PLANO.md` | As "Fontes" vão até a RD-290. A linha do 5h ganha o nome, o resumo e o link da spec. Entra a linha nova do passo do `from_session`, entre o 5h e o segundo projeto Rust. O 6 passa a depender de 5h e do passo do `from_session`. Entra o parágrafo da próxima versão do catálogo e do contrato (RD-289), antes do dos singletons |
| `docs/plano/00-estado.md` | O "Atualizado em", as decisões (290), o bloco da documentação 5h, o próximo trabalho (5h, o `from_session`, o Rust) e a ordem dos passos. Em "Para acompanhar": o item das `@overload` aponta para a spec-05h, e entram o `from_session` (RD-285), a forma "tracejada com um alvo só", os casos que o leitor não reconhece (RD-288) e a frase do `NO_CANDIDATE_IN_PROJECT` (RD-289). Em "Dados fora do Git", a pasta da documentação 5h |
| `CLAUDE.md` | A faixa das decisões, de RD-1 a RD-279 para RD-1 a RD-290. O arquivo não cita o passo |
| `docs/reports/documentacao-5h/parada-1.md` | Na Parada 1, depois da validação: a seção 15 (os ajustes), as correções das seções 4, 6.2 e 10.1, a nota da 10.4 e a linha da 12 |
| `docs/reports/documentacao-5h/parada-2.md` | Este relatório |

**Os READMEs não mudaram.** A linha "5h (proposed)" de `README.md:168` e "5h (proposta)" de `README.pt-BR.md:171` esperam a sua resposta (seção 4).

**O que mudou em cada crate (RD-91):** nada; nenhuma crate mudou.

## 3. As conferências do fim da parada [verificado]

- **Os quatro hashes da `.studio` original**, iguais aos do começo da Parada 1: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d…`.
- **O `git status`** mostra só os arquivos da seção 2.

## 4. O que você valida

1. **As RD-280 a RD-290** em `docs/plano/decisoes.md`, a partir de `## RD-280`: o texto é o seu, separado em itens, com a linha "Onde entra no repositório".
2. **A spec**, em especial:
   - a P1 (a limpeza num commit próprio, com o critério "sem nenhum aviso");
   - o item 2 (o que a frase quer dizer de fato);
   - a tabela dos testes;
   - a previsão do portão (as 3 PL).
3. **O PLANO.md:** a linha do 5h, a linha nova do `from_session` e o parágrafo da próxima versão do contrato.
4. **O 00-estado.md:** o próximo trabalho, a ordem e os quatro itens novos de "Para acompanhar".
5. **Os READMEs:** a linha do 5h passa de "proposta" a nome fechado, e entra uma linha para o passo do `from_session`?
