const { chromium } = require('playwright'); const path=require('path'); const fs=require('fs');
(async()=>{ const out={errors:[]}; const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']}); out.browser=b.version(); fs.mkdirSync('out',{recursive:true});
 for(const n of ['index.html','test.html']){ const p=await b.newPage({viewport:{width:960,height:540}}); p.on('console',m=>{if(m.type()==='error'||m.type()==='warning') out.errors.push(n+' '+m.text());}); p.on('pageerror',e=>out.errors.push(n+' pageerror '+e.message));
  await p.goto('file://'+path.resolve('seven-map-horror/'+n)); await p.waitForTimeout(3000);
  out[n]={fps:await p.evaluate(()=>document.getElementById('fps')&&document.getElementById('fps').textContent), state:await p.evaluate(()=>(window.__sevenMapState||window.__collisionState)()) }; await p.screenshot({path:'out/'+n+'.png'}); await p.close(); }
 fs.writeFileSync('out/result.json',JSON.stringify(out,null,2)); console.log(JSON.stringify(out)); await b.close(); })();
