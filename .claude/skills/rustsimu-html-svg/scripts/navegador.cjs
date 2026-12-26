/* Teste local do pacote. Requer Playwright e Chromium. Nenhum serviço externo. */
const path = require('node:path');
const fs = require('node:fs');
const {pathToFileURL} = require('node:url');
const {chromium} = require('playwright');
const assets = path.resolve(__dirname, '../assets');
const base = path.resolve(__dirname, '../../../../Docs/Estilo-Valvulas-SVG');
const alvo = process.argv[2] || path.join(assets, 'revisao-alimentacoes.html');
const telas = process.argv[3];
const casos = [
  [alvo, 'eletrica'],
  [path.join(base, 'revisao-hidraulica-sensores.html'), 'fluidos'],
  ...['fontes-ar', 'pneumatica', 'motores'].map(n => [path.join(assets, 'estudos', 'revisao-'+n+'.html'), n])
];
async function testar() {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM || undefined});
  const problemas = [];
  if (telas) fs.mkdirSync(telas, {recursive:true});
  try {
    for (const [file,tipo] of casos) {
      const page = await browser.newPage();
      page.on('pageerror', e => problemas.push(tipo+' '+e.message));
      await page.route(/^https?:/, route => route.abort());
      await page.goto(pathToFileURL(path.resolve(file)).href);
      for (const [width,theme] of [[320,'light'],[736,'dark'],[1024,'light']]) {
        await page.setViewportSize({width,height:960});
        await page.emulateMedia({colorScheme:theme});
        const resumo=await page.evaluate(tipo => {
          const falhas=[];
          const q=s=>document.querySelector(s);
          const all=s=>Array.from(document.querySelectorAll(s));
          const trocar=(el,val)=>{el.value=val; el.dispatchEvent(new Event('change',{bubbles:true}));};
          const mostrar=el=>el && el.getClientRects().length;
          const exige=(ok,msg)=>{if(!ok)falhas.push(msg);};
          let total=0;
          function conferir(id,selector) {
            total++;
            const figs=all(selector).filter(mostrar);
            exige(figs.length>0 && figs.every(el=>el.getBoundingClientRect().width>0 && el.children.length),id+' desenho vazio');
            exige(document.documentElement.scrollWidth<=innerWidth+1,id+' transbordou');
          }
          if(tipo==='eletrica') {
            const sec=q('#rs-section');
            const inicio=sec.value;
            for (const item of sec.options) {
              trocar(sec,item.value);
              const part=all('.rs-select select').find(el=>el!==sec && mostrar(el));
              const inicial=part.value;
              for (const op of part.options) {
                trocar(part,op.value);
                const botao=all('.rs-switches input').find(el=>mostrar(el) && el.id!=='rs-power-grid');
                const anterior=botao?.checked;
                const posicoes=all('.rs-positions button').filter(mostrar);
                const inicialPos=posicoes.find(el=>el.getAttribute('aria-pressed')==='true');
                const seletora=op.value==='8020'||op.value==='8021';
                if(op.value==='10550')exige(posicoes.map(el=>el.textContent).join('-')==='Recuado-Avançando-Avançado-Recuando','10550 posições');
                if(seletora)exige(posicoes.map(el=>el.textContent).join('-')===(op.value==='8020'?'I-0-II':'0-I-II-III'),op.value+' posições');
                // Nos seletores o desenho ativo é a base de todas as posições de trabalho.
                for (const escolha of posicoes.length ? posicoes : botao ? [false,true] : [false]) {
                  if(posicoes.length)escolha.click();
                  const pos=posicoes.length ? Number(escolha.dataset.position) : Number(escolha);
                  const state=pos!==0;
                  if(botao && botao.checked!==state)botao.click();
                  const id=op.value+'-'+pos;
                  conferir(id,'.rs-scene svg');
                  const fotos=all('.rs-art>svg');
                  exige(fotos.length===2 && fotos[0].dataset.version==='atual' && fotos[1].dataset.version==='A',id+' comparação');
                  exige(fotos.every(s=>s.dataset.code===op.value && (!s.dataset.state || s.dataset.state===String(Number(state)))),id+' estado divergente');
                  exige(all('figcaption').every(e=>e.textContent.trim()),id+' legendas');
                  const campos=all('.rs-pins input');
                  if(op.value==='8023'||op.value==='2009'){
                    exige(campos.length===0 && fotos.every(s=>!s.querySelector('.qet-terminal')) && !mostrar(q('.rs-pins').parentElement),id+' sem bornes');
                    continue;
                  }
                  if(op.value==='10550'){
                    const setas=Array.from(fotos[1].querySelectorAll('polygon')).map(e=>e.getAttribute('fill')!=='none').join();
                    exige(setas===['false,false','true,false','true,false','false,true'][pos],id+' comando incorreto');
                    const curso=fotos[1].querySelector('.rs-travel');
                    exige(curso.getBBox().x+curso.transform.baseVal.consolidate().matrix.e===[28,68,108,68][pos],id+' curso incorreto');
                  }
                  const motor=Number(op.value)>=1000 && Number(op.value)<=1012 && op.value!=='1009';
                  if(motor){
                    const giro=fotos[1].querySelector('.rs-rotor');
                    exige(!!giro===(pos!==0),id+' seta com o motor parado, ou motor sem seta');
                    if(giro){
                      const [cx,cy]=[Number(giro.dataset.cx),Number(giro.dataset.cy)];
                      const ponta=giro.querySelector('polygon').getAttribute('points').split(' ')[0].split(',').map(Number);
                      const arco=giro.querySelector('path').getAttribute('d').match(/-?[\d.]+/g).map(Number);
                      const m=giro.transform.baseVal.consolidate()?.matrix ?? {a:1,b:0,c:0,d:1,e:0,f:0};
                      const roda=([x,y])=>[m.a*x+m.c*y+m.e-cx,m.b*x+m.d*y+m.f-cy];
                      const [p,q]=[roda(arco.slice(0,2)),roda(ponta)];
                      // O arco tem menos de meia volta: o produto externo cauda × ponta dá o sentido.
                      exige(Math.sign(p[0]*q[1]-p[1]*q[0])===(pos===2?-1:1),id+' sentido incorreto');
                      const raio=Math.hypot(...q);
                      const carcaca=Math.min(...Array.from(fotos[1].querySelectorAll('circle[fill="none"]')).map(c=>Number(c.getAttribute('r'))));
                      const texto=Math.max(...Array.from(fotos[1].querySelectorAll('text')).flatMap(e=>{const b=e.getBBox();const base=Number(e.getAttribute('y'));const topo=base-.73*Number(e.getAttribute('font-size'));
                        return [[b.x,topo],[b.x+b.width,topo],[b.x,base],[b.x+b.width,base]].map(([x,y])=>Math.hypot(x-cx,y-cy));}));
                      exige(raio+4<carcaca && raio-4>texto+1,id+' seta encosta no texto ou na carcaça');
                    }
                  }
                  if(seletora){
                    const laminas=Array.from(fotos[1].querySelectorAll('.rs-blade'));
                    exige(laminas.length===campos.length/2 && laminas.every((l,i)=>(Number(l.getAttribute('x2'))>Number(l.getAttribute('x1')))===(i+1===pos)),id+' polo incorreto');
                    exige(fotos.every(s=>s.dataset.position===String(pos)),id+' posição incorreta');
                  }
                  const campo=campos[0];
                  const valor=campo.value;
                  campo.value='Z99';
                  campo.dispatchEvent(new Event('input',{bubbles:true}));
                  exige(all('.rs-property[data-index="0"]').length===2 && all('.rs-property[data-index="0"]').every(e=>e.innerText==='Z99'),id+' nome fixo');
                  campo.value=valor;
                  campo.dispatchEvent(new Event('input',{bubbles:true}));
                  for(const art of all('.rs-art')){
                    const area=art.getBoundingClientRect();
                    for(const nome of art.querySelectorAll('.rs-property>span')){
                      const r=nome.getBoundingClientRect();
                      exige(r.left>=area.left-2 && r.right<=area.right+2 && r.top>=area.top-2 && r.bottom<=area.bottom+2,id+' rótulo cortado');
                    }
                  }
                }
                if(inicialPos)inicialPos.click();
                if(botao && botao.checked!==anterior)botao.click();
              }
              trocar(part,inicial);
            }
            trocar(sec,inicio);
            const grid=q('#rs-power-grid');
            grid.click(); exige(q('.rs-grid'),'malha ausente'); grid.click();
          } else if (tipo==='fluidos') {
            const part=q('#part'), inicial=part.value;
            for(const op of part.options) {
              trocar(part,op.value);
              q('#states').click(); conferir(op.value,'#stage svg');
              q('#compare').click(); conferir(op.value,'#stage svg');
              if(mostrar(q('#state'))) for(const st of q('#state').options){
                trocar(q('#state'),st.value); conferir(op.value+'-'+st.value,'#stage svg');
              }
            }
            trocar(part,inicial);q('#states').click();
          } else if (tipo==='fontes-ar') {
            for(const btn of all('.fa-picker button')){btn.click();conferir(btn.value,'figure svg');}
          } else {
            const part=q(tipo==='motores'?'#rot-part':'#ar-item');
            for(const op of part.options) {
              trocar(part,op.value);
              conferir(op.value,'figure svg');
              if(tipo==='motores') {
                const state=q('#rot-state');
                if(mostrar(state))for(const opt of state.options)if(!opt.hidden){
                  trocar(state,opt.value); conferir(op.value+'-'+opt.value,'figure svg');
                }
              } else for(const btn of all('.tools button').filter(mostrar)){
                btn.click();conferir(op.value,'figure svg');
              }
            }
          }
          return {falhas,total};
        },tipo);
        console.log(tipo, width,theme,resumo.total,'vistas');
        problemas.push(...resumo.falhas.map(f=>tipo+' '+width+' '+f));
        if(telas) await page.screenshot({path:path.join(telas,tipo+'-'+width+'.png'),fullPage:true});
      }
      await page.close();
    }
  } finally { await browser.close(); }
  if(problemas.length)throw Error(problemas.length+' problemas. '+problemas.slice(0,20).join(' | '));
}
testar().catch(e=>{console.error(e);process.exitCode=1;});
