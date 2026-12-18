// Passo 5f2, Parada 2 (RD-234, RD-240): a estimativa do Polar com o leitor novo, sem a rodada inteira do portao.
// Usa o estimateOf e o report do proprio portao.js, com a amostra classificada de uma rodada aprovada (o resultado.json:
// a categoria de cada chamada nao muda aqui; so o grafo sobre o qual se contam as chamadas do sorteio):
//   1. o grafo guardado do recorte (perfil v11): nenhuma chamada nos 7 arquivos, as 17.136 do sorteio; estima;
//   2. o grafo de um run novo (perfil v12, o target/release em teste): as chamadas dos 7 entram no grafo e ficam fora
//      da estimativa, que sai igual a da rodada aprovada; o relatorio diz quantas ficaram fora.
// Nao chama o projectFiles (RD-243, item 4). Precisa do target/release compilado com o codigo em teste.
// Uso: node testa-estimativa.js <resultado.json aprovado>
'use strict';
const fs = require('fs'), path = require('path');
const T = path.join(__dirname, '../../../../tools/precisao');
const L = require(path.join(T, 'lib')), { estimateOf, report } = require(path.join(T, 'portao'));
const json = f => JSON.parse(fs.readFileSync(f, 'utf8'));
const [RES] = process.argv.slice(2);
if (!RES) { console.error('uso: node testa-estimativa.js <resultado.json aprovado>'); process.exit(2); }
const [KEY, RUN] = L.DEFAULTS.polar.split('/'), bin = path.join(L.REPO, 'target/release');
let erros = 0;
const confere = (nome, ok, detalhe) => { if (!ok) erros++; console.log(`- ${ok ? 'ok' : 'FALHOU'}: ${nome}${detalhe ? ` (${detalhe})` : ''}`); };
L.withStudio({ studio: path.join(L.REPO, '.studio'), bin, keys: [KEY] }, async ({ api, root }) => {
  const res = json(RES), p = res.projetos.polar, aprovada = p.estimativa_populacao;
  const fresh = (await api('POST', '/api/generate', { key: KEY })).id;
  for (const [nome, run, novos] of [['o grafo guardado (v11)', RUN, false], [`o run novo ${fresh} (v12)`, fresh, true]]) {
    const G = L.loadGraph(root, KEY, run), e = estimateOf('polar', p.amostra, null, G), x = e.estimativa_estratos;
    console.log(`\n== ${nome}: ${x.chamadas_do_grafo} chamadas no grafo, ${x.chamadas_fora_dos_nao_lidos} fora dos ${x.nao_lidos_no_sorteio.length} arquivos, ${x.chamadas_nos_nao_lidos} neles`);
    confere('as chamadas fora dos 7 são as do sorteio', x.chamadas_fora_dos_nao_lidos === x.chamadas_do_sorteio, `${x.chamadas_fora_dos_nao_lidos} e ${x.chamadas_do_sorteio}`);
    confere(novos ? 'os 7 arquivos trazem chamadas' : 'nenhuma chamada nos 7 arquivos', novos ? x.chamadas_nos_nao_lidos > 0 : x.chamadas_nos_nao_lidos === 0, String(x.chamadas_nos_nao_lidos));
    confere('a estimativa sai, igual à da rodada aprovada', JSON.stringify(e.estimativa_populacao) === JSON.stringify(aprovada), JSON.stringify(e.estimativa_populacao));
    confere('o N das fatias igual ao da rodada aprovada', JSON.stringify(e.estimativa_n_lacunas) === JSON.stringify(p.estimativa_n_lacunas));
    if (novos) {
      Object.assign(p, e);
      const linha = report(res, null, []).split('\n').find(l => l.includes('ficam fora da estimativa'));
      confere('o relatório diz quantas ficam fora', !!linha && linha.includes(`as ${x.chamadas_nos_nao_lidos} chamadas dos 7 arquivos`));
      console.log(`\n${linha}`);
    }
  }
}).then(() => { console.log(`\n${erros ? erros + ' conferência(s) falharam' : 'todas as conferências como esperado'}; a .studio original inalterada (withStudio confere)`); process.exit(erros ? 1 : 0); }, e => { console.error(e); process.exit(2); });
