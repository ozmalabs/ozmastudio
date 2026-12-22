// Optional browser acceptance check. Supply a Playwright installation and Firefox binary.
import {createRequire} from 'node:module';
import {readFile,writeFile,rm,mkdtemp} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import assert from 'node:assert/strict';
import {workspaceServer} from '../serve.mjs';
import {encodeCapture,parsePreset} from '../dist/index.js';

const {firefox}=createRequire(import.meta.url)('playwright');
const app=await workspaceServer();
await new Promise(resolve=>app.listen(0,'127.0.0.1',resolve));
const origin=`http://127.0.0.1:${app.address().port}`;
const requireGL=process.env.STUDIO_TEST_GL==='1';
const browser=await firefox.launch(requireGL?{headless:false,firefoxUserPrefs:{'webgl.force-enabled':true}}:{});
try {
  const snapshot=JSON.parse(await readFile('examples/observatory.json','utf8'));
  const next=structuredClone(snapshot); next.revision++; next.graph.nodes[0].state='active';
  const capture=encodeCapture([{at:0,snapshot},{at:1,snapshot:next}]);
  for(const width of [1440,390]) {
    const page=await browser.newPage({viewport:{width,height:900}});
    const errors=[],requests=[];
    page.setDefaultTimeout(5000);
    page.on('pageerror',e=>errors.push(e.message));
    page.on('request',req=>requests.push(req.url()));
    await page.goto(origin);
    await page.getByText('Example · Observatory',{exact:true}).waitFor();
    assert.equal(await page.locator('#records button').count(),5);
    assert.equal(await page.locator('#connect').isVisible(),false);
    await page.selectOption('#compare','layers');
    await page.locator('#secondary').waitFor();
    assert.equal(await page.textContent('#shared'),'5 shared records');
    await page.locator('#records button').first().click();
    assert.ok((await page.textContent('#inspector')).includes('links'));
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
    assert.ok(requests.every(r=>r.startsWith(origin+'/')));
    requests.length=0;
    await page.selectOption('#layout','spatial');
    await page.check('#gpuEnabled');
    assert.match(await page.textContent('#renderer'),/WebGL2 graph|Canvas fallback/);
    if(requireGL){
      assert.equal(await page.textContent('#renderer'),'WebGL2 graph');
      assert.ok(await page.evaluate(async()=>{
        const element=document.querySelector('#gpu');
        const gl=element.getContext('webgl2');
        const {paintGpu,compose,readDocument}=await import('/dist/index.js');
        const snapshot=readDocument(await (await fetch('/examples/observatory.json')).text())[0].snapshot;
        const scene=compose(snapshot.graph,{schema:'ozma.experience/v1',layout:'orbit',style:'stars'},{width:500,height:500});
        const [mark]=paintGpu(element,scene,{camera:{zoom:1,x:0,y:0},style:'stars',color:()=> '#ff0077'},true);
        const pixel=new Uint8Array(4);
        gl.readPixels(Math.floor(mark.x),element.height-1-Math.floor(mark.y),1,1,gl.RGBA,gl.UNSIGNED_BYTE,pixel);
        const link=new Uint8Array(4*4*4);
        const a={x:100,y:250,r:4,node:snapshot.graph.nodes[0]},b={...a,x:400,node:snapshot.graph.nodes[1]};
        paintGpu(element,{width:500,height:500,marks:[a,b],links:[{from:a,to:b,edge:snapshot.graph.edges[0]}]},
          {camera:{zoom:1,x:0,y:0},style:'paths',color:()=> '#00ff00'},true);
        gl.readPixels(element.width/2-2,element.height/2-2,4,4,gl.RGBA,gl.UNSIGNED_BYTE,link);
        gl.getExtension('WEBGL_lose_context').loseContext();
        return pixel[0]>200 && pixel[1]<10 && pixel[3]>200 && link.some((n,i)=>i%4===1 && n>80);
      }));
      await page.getByText('Canvas fallback',{exact:true}).waitFor();
      requests.length=0;
    }
    await page.click('summary');
    await page.fill('#ruleKind','sensor');
    await page.fill('#ruleScale','1.5');
    await page.click('#addRule');
    await page.locator('#rules button').waitFor();
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
    await page.fill('#name','Night watch');
    const save=async selector=>{
      const download=page.waitForEvent('download');await page.click(selector);
      return readFile(await (await download).path(),'utf8');
    };
    const preset=await save('#exportPreset');
    await page.selectOption('#compare','dependencies');await page.click('#zoomIn');
    const workspace=await save('#exportWorkspace');
    assert.equal(JSON.parse(workspace).camera.zoom,1.4);
    assert.ok(!workspace.includes('observatory-example'));
    await page.selectOption('#compare','');await page.click('#fit');
    await page.setInputFiles('#importWorkspace',{name:'workspace.json',mimeType:'application/json',buffer:Buffer.from(workspace)});
    await page.getByText('Workspace restored.').waitFor();
    assert.equal(await page.inputValue('#compare'),'dependencies');
    assert.equal(await page.evaluate(async()=>(await import('/studio/studio.mjs')).camera.zoom),1.4);
    assert.equal(parsePreset(preset).experience.layout,'spatial');
    assert.equal(parsePreset(preset).materials[0].scale,1.5);
    await page.click('#reset');
    await page.setInputFiles('#importPreset',{name:'preset.json',mimeType:'application/json',buffer:Buffer.from(preset)});
    await page.getByText('Preset imported.').waitFor();
    assert.equal(await page.inputValue('#name'),'Night watch');
    await page.setInputFiles('#open',{name:'graph.jsonl',mimeType:'application/json',buffer:Buffer.from(capture)});
    await page.getByText('1 / 2',{exact:true}).waitFor();
    await page.getByText('Sound off',{exact:true}).click();
    await page.check('#follow');
    await page.click('#play');await page.getByText('2 / 2',{exact:true}).waitFor();
    await page.waitForFunction(async()=>{
      const {camera}=await import('/studio/studio.mjs');
      return camera.zoom>=1.59;
    });
    await page.click('#fit');assert.equal(await page.isChecked('#follow'),false);
    await page.fill('#search','wind');await page.locator('#records button').first().click();
    assert.match(await page.textContent('#inspector'),/Wind.*active/);
    const svg=await save('#exportSvg');assert.match(svg,/Wind/);assert.match(svg,/#81efcf/);
    await page.click('#clear');
    assert.equal(await page.locator('#secondary').isVisible(),false);
    assert.equal(await page.locator('#records button').count(),0);
    assert.ok(await page.isDisabled('#exportSvg'));
    assert.deepEqual(errors,[]);assert.deepEqual(requests,[]);
    await page.close();console.log(`Studio browser workflow passed at ${width}px`);
  }
  const dir=await mkdtemp(join(tmpdir(),'studio-web-'));
  const livePath=join(dir,'live.json');
  const live=await workspaceServer({livePath,intervalMs:100});
  try {
    await writeFile(livePath,JSON.stringify(snapshot));
    await new Promise(resolve=>live.listen(0,'127.0.0.1',resolve));
    const page=await browser.newPage();page.setDefaultTimeout(5000);
    await page.goto(live.workspaceUrl());
    assert.equal(new URL(page.url()).hash,'');
    await page.click('#connect');await page.getByText('Connected',{exact:true}).waitFor();
    await page.selectOption('#compare','matrix');await page.locator('#secondary').waitFor();
    await writeFile(livePath,JSON.stringify(next));
    await page.getByText(`observatory-example · revision ${next.revision}`,{exact:true}).waitFor();
    await rm(livePath);await page.getByText('Waiting',{exact:true}).waitFor();
    assert.equal(await page.locator('#records button').count(),0);
    assert.ok(await page.isDisabled('#exportSvg'));
    await page.click('#connect');await page.close();
    console.log('Live subscription, comparison and source loss passed');
  } finally {live.stopFeed();live.close();await rm(dir,{recursive:true,force:true});}
} finally {await browser.close();app.close();}
