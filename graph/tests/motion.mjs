// Measure real pointer dispatch through Studio's draw handler to the next frame callback.
import {createRequire} from 'node:module';
import assert from 'node:assert/strict';
import {workspaceServer} from '../serve.mjs';
const {firefox}=createRequire(import.meta.url)('playwright');
const app=await workspaceServer();await new Promise(resolve=>app.listen(0,'127.0.0.1',resolve));
const browser=await firefox.launch({headless:false,firefoxUserPrefs:{'webgl.force-enabled':true}});
try{
  const page=await browser.newPage({viewport:{width:1440,height:900}});
  await page.goto(app.workspaceUrl());await page.getByText('Example · Observatory').waitFor();
  const nodes=Array.from({length:1000},(_,i)=>({id:`w${i}`,label:`Synthetic ${i}`,kind:'worker'}));
  const edges=nodes.slice(1).map((n,i)=>({source:nodes[i].id,target:n.id,kind:'link'}));
  const snapshot={source:'synthetic',revision:1,aperture:{id:'demo',scope:'local',generation:1,stale:false,omittedNodes:0,omittedEdges:0},graph:{nodes,edges}};
  await page.setInputFiles('#open',{name:'fixture.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(snapshot))});
  await page.getByText('1000 nodes · 999 links').waitFor();
  await page.check('#adaptive');await page.check('#depth');await page.getByText('WebGL2 3D',{exact:true}).waitFor();
  const renderer=await page.evaluate(()=>{
    const c=document.querySelector('#world'),gl=c.getContext('webgl2'),debug=gl.getExtension('WEBGL_debug_renderer_info');
    window.samples=[];
    document.querySelector('#canvas').addEventListener('pointermove',e=>{
      if(!e.buttons)return;
      const start=performance.now();
      requestAnimationFrame(()=>window.samples.push(performance.now()-start));
    },true);
    return gl.getParameter(debug?.UNMASKED_RENDERER_WEBGL??gl.RENDERER);
  });
  const box=await page.locator('#canvas').boundingBox();
  await page.mouse.move(box.x+box.width*.3,box.y+box.height*.4);await page.mouse.down();
  for(let i=1;i<=60;i++){
    await page.mouse.move(box.x+box.width*(.3+i/180),box.y+box.height*(.4+Math.sin(i/10)*.1));
    await page.evaluate(()=>new Promise(requestAnimationFrame));
  }
  await page.mouse.up();assert.equal(await page.textContent('#renderer'),'WebGL2 3D');
  const xs=await page.evaluate(()=>window.samples.sort((a,b)=>a-b));assert.ok(xs.length>=50);
  console.log(JSON.stringify({renderer,nodes:1000,edges:999,frames:xs.length,medianMs:xs[Math.floor(xs.length/2)],p95Ms:xs[Math.ceil(xs.length*.95)-1],draw:await page.textContent('#frameStats')}));
}finally{await browser.close();app.close();}
