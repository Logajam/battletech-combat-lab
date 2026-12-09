// Drives the real play page through a game and records every engine call it makes (tools/record_play_game.py runs this; see there).
// A plain driver, not a bot: deploy on the first hex, move to the reachable hex nearest the enemy, fire weapons with to-hit 9 or less, no
// physical attacks. Stops at turn 4 once a physical phase was seen (or turn 7).
const { chromium } = require('playwright');
const PORT=+process.argv[2], GAME=process.argv[3], COLOURS=process.argv[4], OUT=process.argv[5];
(async()=>{
 const b=await chromium.launch(); const ctx=await b.newContext({viewport:{width:844,height:390}}); const page=await ctx.newPage();
 await page.addInitScript(()=>{window.__rec=[];const f=window.fetch;window.fetch=async(u,o)=>{const r=await f(u,o);if(String(u).startsWith('api/')){const c=r.clone();const j=await c.json();window.__rec.push({name:String(u).slice(4),body:JSON.parse(o.body),resp:j});}return r;};});
 page.on('pageerror',e=>console.log('ERR',String(e)));
 await page.goto(`http://127.0.0.1:${PORT}/play.html?game=${GAME}&colours=${encodeURIComponent(COLOURS)}`);
 const hold=async()=>{const bb=await page.locator('[data-act="commit"]').first().boundingBox();await page.mouse.move(bb.x+bb.width/2,bb.y+bb.height/2);await page.mouse.down();await page.waitForTimeout(900);await page.mouse.up();};
 let last='',prevk='',stuckN=0,sawPhys=false;
 for(let i=0;i<200;i++){
  await page.waitForFunction(()=>window.__bm&&(window.__bm.req||window.__bm.over),null,{timeout:60000});
  const info=await page.evaluate(()=>({k:window.__bm.req&&window.__bm.req.kind,over:window.__bm.over,turn:(S.units.find(u=>u.team===S.myTeam)||{}).turn,seq:S.seq}));
  if(info.over){console.log('over');break;}
  const k=info.k; const key=k+':'+info.seq; const again=key===last; last=key; if(again){console.log('again',key);if(i>3&&k===prevk&&++stuckN>4)break;} prevk=k;
  const turn=await page.evaluate(()=>{const m=document.body.innerText.match(/Turn (\d+)/);return m?+m[1]:0});console.log(i,'turn',turn,k,info.seq);
  if(k==='physical')sawPhys=true; if((turn>=4&&sawPhys||turn>=7)&&(k==='move_order'||k==='movement')){console.log('stop at turn',turn);break;}
  await page.evaluate(()=>{if(typeof repOpen==='function'&&repOpen()){$('report').style.display='none';chrome();}});
  try{
  if(k==='deploy'){await page.locator('[data-deploy]').first().dispatchEvent('click');await page.waitForSelector('[data-act="commit"]:not([disabled])');await hold();}
  else if(k==='movement'||k==='move_order'){await page.waitForSelector('[data-reach]',{timeout:20000});
    const idx=await page.evaluate(()=>{const en=S.units.find(u=>u.team!==S.myTeam&&!u.destroyed);const els=[...document.querySelectorAll('[data-reach]')];let bi=0,bd=1e9;els.forEach((e,i)=>{const h=e.getAttribute('data-reach');const d=dist(h,en.hex);if(d>=1&&d<bd){bd=d;bi=i}});return bi;});
    await page.locator('[data-reach]').nth(idx).dispatchEvent('click');await page.waitForTimeout(300);
    await page.evaluate(()=>{clearPlan&&0});await page.waitForSelector('[data-act="commit"]:not([disabled])',{timeout:10000});await hold();}
  else if(k==='target'){await page.evaluate(()=>{const e=window.__bm.req.enemies[0];send({target:e?e.id:null})});}
  else if(k==='declaration'){await page.waitForFunction(()=>S.decl&&S.decl.rows,null,{timeout:10000});await page.evaluate(()=>{const ids=S.decl.rows.filter(w=>w.in_range&&w.tn!=null&&w.tn<=9).map(w=>w.id);send({weapons:ids,charge:[]})});}
  else if(k==='physical'){await page.evaluate(()=>send({kind:null}));}
  else if(k==='end_phase'){await page.evaluate(()=>send({}));}
  else if(k==='spot'||k==='tag'||k==='homing'){await page.evaluate(()=>send({target:null}));}
  else {console.log('other',k,JSON.stringify(await page.evaluate(()=>window.__bm.req)).slice(0,300));await page.evaluate(()=>send({}));}
  }catch(e){console.log('step fail',k,String(e).slice(0,200));}
  await page.waitForFunction((q)=>!window.__bm.req||window.__bm.over||S.seq!==q,info.seq,{timeout:8000}).catch(()=>{});
 }
 const rec=await page.evaluate(()=>window.__rec);
 require('fs').writeFileSync(OUT,JSON.stringify(rec));
 console.log('calls',rec.length, [...new Set(rec.map(r=>r.name))]);
 await b.close();
})();
