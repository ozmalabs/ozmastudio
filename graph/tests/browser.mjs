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
    // A held pointer must not reapply a pre-fit pan after a keyboard reset.
    await page.locator('#canvas').scrollIntoViewIfNeeded();
    const primaryBox=await page.locator('#canvas').boundingBox();
    const px=primaryBox.x+primaryBox.width*.4,py=primaryBox.y+primaryBox.height*.4;
    await page.mouse.move(px,py);await page.mouse.down();await page.mouse.move(px+12,py);
    const cameraX=()=>page.evaluate(async()=>(await import('/studio/studio.mjs')).camera.x);
    assert.notEqual(await cameraX(),0);
    await page.locator('#fit').press('Enter');await page.mouse.move(px+32,py);await page.mouse.up();
    assert.equal(await cameraX(),0);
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
        const {paintGpu,gpuStats,compose,readDocument}=await import('/dist/index.js');
        const snapshot=readDocument(await (await fetch('/examples/observatory.json')).text())[0].snapshot;
        const scene=compose(snapshot.graph,{schema:'ozma.experience/v1',layout:'orbit',style:'stars'},{width:500,height:500});
        const [mark]=paintGpu(element,scene,{camera:{zoom:1,x:0,y:0},style:'stars',color:()=> '#ff0077'},true);
        const pixel=new Uint8Array(4);
        gl.readPixels(Math.floor(mark.x),element.height-1-Math.floor(mark.y),1,1,gl.RGBA,gl.UNSIGNED_BYTE,pixel);
        const options={camera:{zoom:1,x:0,y:0},style:'stars',color:()=> '#ff0077'};
        paintGpu(element,scene,options,true,1);
        const initial=gpuStats(element);
        options.camera={zoom:2,x:15,y:-11};paintGpu(element,scene,options,true,1);
        if(gpuStats(element).bytes!==initial.bytes)throw Error('Camera uploaded geometry');
        scene.marks[0].r+=1;paintGpu(element,scene,options,true,2);
        const changed=gpuStats(element);
        if(changed.partial<=initial.partial || changed.uploads!==initial.uploads)throw Error('Missing partial update');
        const link=new Uint8Array(4*4*4);
        const a={x:100,y:250,r:4,node:snapshot.graph.nodes[0]},b={...a,x:400,node:snapshot.graph.nodes[1]};
        paintGpu(element,{width:500,height:500,marks:[a,b],links:[{from:a,to:b,edge:snapshot.graph.edges[0]}]},
          {camera:{zoom:1,x:0,y:0},style:'paths',color:()=> '#00ff00'},true);
        gl.readPixels(element.width/2-2,element.height/2-2,4,4,gl.RGBA,gl.UNSIGNED_BYTE,link);
        gl.getExtension('WEBGL_lose_context').loseContext();
        return pixel[0]>200 && pixel[1]<10 && pixel[3]>200 && link.some((n,i)=>i%4===1 && n>80);
      }));
      await page.getByText('Canvas fallback',{exact:true}).waitFor();
      await page.check('#depth');
      await page.getByText('WebGL2 3D',{exact:true}).waitFor();
      assert.ok(await page.evaluate(async()=>{
        const canvas=document.querySelector('#world');
        const gl=canvas.getContext('webgl2');
        const {paintWorld}=await import('/dist/index.js');
        const scene={width:100,height:100,marks:[{node:{id:'one'},r:10}],links:[]};
        const [mark]=paintWorld(canvas,scene,{camera:{zoom:1,x:0,y:0},color:()=> '#ff0000',style:'stars'},{yaw:0,pitch:0});
        const pixel=new Uint8Array(4);
        gl.readPixels(Math.floor(mark.x),canvas.height-1-Math.floor(mark.y),1,1,gl.RGBA,gl.UNSIGNED_BYTE,pixel);
        return pixel[0]>100 && pixel[1]<60;
      }));
      await page.uncheck('#depth');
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
    const feedback=()=>page.textContent('#status');
    const exported=[];
    page.on('download',d=>exported.push(d.suggestedFilename()));
    await page.fill('#name','');await page.click('#exportPreset');
    assert.match(await feedback(),/Could not prepare the preset/);
    await page.fill('#name','Night watch');
    await page.evaluate(()=>{
      const create=URL.createObjectURL,click=HTMLAnchorElement.prototype.click,revoke=URL.revokeObjectURL;
      window.released=false;
      URL.createObjectURL=()=>{URL.createObjectURL=create;throw Error('test failure')};
      HTMLAnchorElement.prototype.click=function(){
        HTMLAnchorElement.prototype.click=click;
        const url=this.href;
        URL.revokeObjectURL=value=>{
          if(value===url){window.released=true;URL.revokeObjectURL=revoke;}
          return revoke.call(URL,value);
        };
        throw Error('test failure');
      };
    });
    await page.click('#exportView');assert.match(await feedback(),/Could not request world-view.json/);
    await page.click('#exportSvg');assert.match(await feedback(),/Could not request scene.svg/);
    await page.waitForFunction(()=>window.released);
    assert.deepEqual(exported,[]);
    const preset=await save('#exportPreset');
    assert.match(await feedback(),/Download requested: experience.json.*Check/);
    await page.fill('#sceneName','Orbit desk');await page.locator('#saveScene').press('Enter');
    assert.match(await feedback(),/Scene added.*Export.*workspace.*world.*reload/i);
    assert.equal(await page.getByRole('button',{name:'Add scene'}).getAttribute('aria-describedby'),'sceneHelp');
    assert.match(await page.textContent('#sceneHelp'),/Reloading clears scenes/);
    assert.match(await page.textContent('#workspaceHelp'),/scenes.*graph is separate/i);
    assert.deepEqual(exported,['experience.json']);
    await page.fill('#sceneName','Orbit desk');await page.click('#saveScene');
    assert.match(await feedback(),/unique name/);
    assert.equal(await page.locator('#scenes button').count(),1);
    await page.fill('#sceneName','');
    await page.selectOption('#transition','fade');await page.check('#pulseEnabled');
    await page.selectOption('#layout','matrix');await page.locator('#scenes button').first().click();
    assert.equal(await page.inputValue('#layout'),'spatial');
    await page.click('#addCondition');await page.locator('#conditions button').waitFor();
    await page.locator('#conditions button').press('Space');
    assert.equal(await page.evaluate(()=>document.activeElement.id),'threshold');
    assert.match(await feedback(),/Condition removed.*workspace or world/);
    await page.keyboard.press('Enter');
    assert.equal(await page.locator('#conditions button').count(),0);
    await page.click('#addCondition');
    await page.click('#conditions button');
    assert.notEqual(await page.evaluate(()=>document.activeElement.id),'threshold');
    await page.click('#addCondition');
    await page.focus('#sceneName');
    await page.evaluate(()=>document.querySelector('#conditions button').click());
    assert.equal(await page.evaluate(()=>document.activeElement.id),'sceneName');
    await page.click('#addCondition');
    const view=await save('#exportView');assert.equal(JSON.parse(view).schema,'org.ozma.world-view/1');
    await page.setInputFiles('#importView',{name:'view.json',mimeType:'application/json',buffer:Buffer.from(view)});
    await page.getByText('World view restored.').waitFor();
    await save('#exportView');
    await page.locator('#records button').first().click();await page.fill('#landmarkName','Roof');await page.fill('#landmarkRegion','Outer deck');await page.click('#pin');
    assert.match(await feedback(),/Landmark pinned.*workspace or world/);
    await page.selectOption('#detailLevel','regions');await page.locator('#records button').filter({hasText:'Outer deck'}).first().waitFor();
    await page.selectOption('#detailLevel','records');
    await page.locator('#landmarks button').first().click();
    if(requireGL&&width===1440){
      await page.check('#dragPin');await page.locator('#canvas').scrollIntoViewIfNeeded();
      const box=await page.locator('#canvas').boundingBox();
      await page.mouse.move(box.x+box.width/2,box.y+box.height/2);await page.mouse.down();
      await page.mouse.move(box.x+box.width/2+28,box.y+box.height/2+10);await page.mouse.up();
      assert.ok(Number(await page.inputValue('#anchorX'))!==0);
      assert.match(await feedback(),/Landmark moved.*workspace or world/);
      assert.ok(await page.locator('#bounds').evaluate(c=>c.getContext('2d').getImageData(0,0,c.width,c.height).data.some(x=>x)));
    }
    const beforeCancel=exported.length;
    for(const kind of ['World','Workspace']){
      page.once('dialog',d=>d.dismiss());
      await page.click('#export'+kind);
      assert.equal(await feedback(),`${kind} export cancelled.`);
    }
    assert.equal(exported.length,beforeCancel);
    page.once('dialog',d=>d.accept());const authored=await save('#exportWorld');
    assert.equal(JSON.parse(authored).schema,'org.ozma.authored-world/1');
    await page.setInputFiles('#importWorld',{name:'authored.json',mimeType:'application/json',buffer:Buffer.from(authored)});
    await page.getByText('World restored · 1 matching landmarks.').waitFor();
    {
      const original=JSON.parse(authored),mixed=JSON.parse(authored);
      const foreign=structuredClone(mixed.landmarks[0]);
      const key=JSON.parse(foreign.binding);key[3]++;
      foreign.binding=JSON.stringify(key);foreign.name='Other generation';
      mixed.landmarks.push(foreign);mixed.materials=[];mixed.scenes=[];
      const load=doc=>page.setInputFiles('#importWorld',{name:'world.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(doc))});
      const readWorld=async()=>{
        page.once('dialog',d=>d.accept());
        return JSON.parse(await save('#exportWorld'));
      };
      const question=page.waitForEvent('dialog');
      page.once('dialog',d=>d.dismiss());await load(mixed);
      assert.match((await question).message(),/1 of 2.*next export/);
      await page.getByText('World import cancelled.').waitFor();
      assert.match(await page.textContent('#restoreNotice'),/original graph/);
      assert.deepEqual(await readWorld(),original);
      page.once('dialog',d=>d.accept());await load(mixed);
      await page.getByText('World partially restored.').waitFor();
      assert.match(await page.textContent('#restoreNotice'),/1 of 2.*original file/);
      assert.deepEqual(await readWorld(),{...mixed,landmarks:original.landmarks});
      await page.evaluate(()=>{
        const read=File.prototype.text;
        File.prototype.text=function(){
          File.prototype.text=read;
          const text=read.call(this);
          return new Promise(resolve=>{window.finishWorld=async()=>resolve(await text)});
        };
      });
      await load(original);
      await page.waitForFunction(()=>typeof window.finishWorld==='function');
      await page.fill('#threshold','17');await page.click('#addCondition');
      await page.evaluate('async()=>{await window.finishWorld();await new Promise(requestAnimationFrame)}');
      assert.match(await page.textContent('#restoreNotice'),/protect newer work/);
      assert.equal(await page.locator('#scenes button').count(),0);
      assert.match(await page.textContent('#conditions'),/≥ 17 ·/);
      await load(original);
      await page.getByText('World restored · 1 matching landmarks.').waitFor();
      assert.equal(await page.textContent('#restoreNotice'),'');
    }
    await page.uncheck('#depth');await page.click('#fit');
    await page.locator('#haze').evaluate(e=>{e.value='0.45';e.dispatchEvent(new Event('input'));});
    await page.selectOption('#compare','dependencies');
    if(requireGL){
      await page.check('#secondDepth');await page.locator('#secondWorld').waitFor();
      await page.click('#secondIn');await page.check('#secondOrbit');
      const before=await page.evaluate(async()=>({...((await import('/studio/studio.mjs')).camera)}));
      await page.locator('#secondary').scrollIntoViewIfNeeded();
      const box=await page.locator('#secondary').boundingBox();
      await page.mouse.move(box.x+box.width*.4,box.y+box.height*.4);await page.mouse.down();
      await page.mouse.move(box.x+box.width*.6,box.y+box.height*.5);await page.mouse.up();
      await page.uncheck('#secondOrbit');
      const readB=async()=>{
        page.once('dialog',d=>d.accept());return JSON.parse(await save('#exportWorkspace')).comparisonCamera;
      };
      const pose=await readB();
      await page.locator('#secondary').scrollIntoViewIfNeeded();
      const b=await page.locator('#secondary').boundingBox();
      await page.mouse.move(b.x+b.width*.4,b.y+b.height*.4);await page.mouse.down();
      await page.locator('#secondDepth').press('Space');
      await page.mouse.move(b.x+b.width*.6,b.y+b.height*.4);await page.mouse.up();
      await page.check('#secondDepth');assert.deepEqual(await readB(),pose);
      assert.deepEqual(await page.evaluate(async()=>(await import('/studio/studio.mjs')).camera),before);
      assert.equal(await page.textContent('#secondaryLabel'),'3D · Camera B');
    }
    await page.fill('#seconds','0.5');await page.click('#captureShot');await page.click('#zoomIn');await page.click('#captureShot');
    assert.match(await feedback(),/Position captured.*workspace.*sequence/);
    const exportPrompt=page.waitForEvent('dialog');
    page.once('dialog',d=>d.accept());const workspace=await save('#exportWorkspace');
    assert.match((await exportPrompt).message(),/landmark names, region names, record IDs and source scope/);
    assert.equal(JSON.parse(workspace).landmarks[0].name,'Roof');
    assert.equal(JSON.parse(workspace).landmarks[0].region,'Outer deck');
    assert.equal(JSON.parse(workspace).timeline.enabled,true);
    assert.equal(JSON.parse(workspace).scenes[0].name,'Orbit desk');
    assert.equal(JSON.parse(workspace).behaviors.length,1);
    assert.equal(JSON.parse(workspace).shots.length,2);
    assert.equal(JSON.parse(workspace).environment.haze,.45);
    // A malformed scene must be rejected before interrupting a sequence or replacing local work.
    {
      const saved=JSON.parse(workspace);
      const incoming={...JSON.parse(authored),landmarks:[],materials:[]};
      incoming.scenes[0].name='Incoming';
      incoming.scenes[0].comparison='overflow';
      const invalid=JSON.stringify(incoming).replace('"comparison":"overflow"','"comparison":1e999');
      saved.shots[0].seconds=30;
      await page.setInputFiles('#importWorkspace',{name:'playing.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(saved))});
      await page.getByText('Workspace restored.').waitFor();
      // An active sequence must respect a change to reduced motion and keep keyboard focus.
      await page.locator('#playTour').press('Enter');
      assert.equal(await page.textContent('#playTour'),'Stop sequence');
      await page.emulateMedia({reducedMotion:'reduce'});
      await page.waitForFunction(()=>matchMedia('(prefers-reduced-motion: reduce)').matches);
      await page.evaluate(()=>new Promise(requestAnimationFrame));
      assert.equal(await page.textContent('#playTour'),'Play sequence');
      assert.equal(await page.evaluate(()=>document.activeElement.id),'playTour');
      assert.match(await feedback(),/reduced motion/);
      await page.emulateMedia({reducedMotion:'no-preference'});
      assert.equal(await page.textContent('#playTour'),'Play sequence');
      await page.keyboard.press('Space');
      await page.setInputFiles('#importWorld',{name:'invalid.json',mimeType:'application/json',buffer:Buffer.from(invalid)});
      await page.locator('#restoreNotice').filter({hasText:'World import skipped'}).waitFor();
      assert.equal(await page.textContent('#playTour'),'Stop sequence');
      await page.click('#playTour');
      page.once('dialog',d=>d.accept());const kept=JSON.parse(await save('#exportWorkspace'));
      for(const field of ['scenes','landmarks','behaviors','shots'])assert.deepEqual(kept[field],saved[field]);
      await page.setInputFiles('#importWorkspace',{name:'workspace.json',mimeType:'application/json',buffer:Buffer.from(workspace)});
      await page.getByText('Workspace restored.').waitFor();
    }
    await page.click('#clearTour');
    assert.match(await feedback(),/Sequence cleared.*workspace/);
    assert.equal(JSON.parse(workspace).camera.zoom,1.4);
    if(requireGL){assert.equal(JSON.parse(workspace).comparisonCamera.zoom,1.4);assert.notEqual(JSON.parse(workspace).comparisonCamera.yaw,0);}
    const {landmarks,...presentation}=JSON.parse(workspace);
    assert.ok(landmarks[0].binding.includes('observatory-example'));
    assert.ok(!JSON.stringify(presentation).includes('observatory-example'));
    await page.selectOption('#compare','');await page.click('#fit');
    // A workspace from another generation can also omit existing authored work.
    await page.click('#captureShot');
    page.once('dialog',d=>d.accept());const local=JSON.parse(await save('#exportWorkspace'));
    assert.equal(local.shots.length,1);
    const foreign=JSON.parse(workspace);
    const binding=JSON.parse(foreign.landmarks[0].binding);
    binding[3]++;
    foreign.landmarks[0].binding=JSON.stringify(binding);
    delete foreign.shots;delete foreign.scenes;delete foreign.behaviors;
    const mismatch={name:'other.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(foreign))};
    const prompt=page.waitForEvent('dialog');
    page.once('dialog',d=>d.dismiss());
    await page.setInputFiles('#importWorkspace',mismatch);
    assert.match((await prompt).message(),/1 of 1.*replaces.*landmarks.*scenes.*conditions.*sequence.*cleared.*next export/i);
    await page.locator('#restoreNotice').filter({hasText:'original graph'}).waitFor();
    assert.equal(await page.inputValue('#compare'),'');
    page.once('dialog',d=>d.accept());
    const retained=JSON.parse(await save('#exportWorkspace'));
    for(const key of ['landmarks','shots','scenes','behaviors'])assert.deepEqual(retained[key],local[key]);
    page.once('dialog',d=>d.accept());
    await page.setInputFiles('#importWorkspace',mismatch);
    await page.getByText('Workspace partially restored.').waitFor();
    const partial=JSON.parse(await save('#exportWorkspace'));
    for(const key of ['landmarks','shots','scenes','behaviors'])assert.equal(partial[key],undefined);
    await page.setInputFiles('#importWorkspace',{name:'workspace.json',mimeType:'application/json',buffer:Buffer.from(workspace)});
    await page.getByText('Workspace restored.').waitFor();
    assert.equal(await page.textContent('#restoreNotice'),'');
    page.once('dialog',d=>d.accept());
    assert.deepEqual(JSON.parse(await save('#exportWorkspace')).landmarks,landmarks);
    assert.equal(await page.inputValue('#compare'),'dependencies');
    {
      const saved=JSON.parse(workspace);
      page.once('dialog',d=>d.accept());const world=JSON.parse(await save('#exportWorld'));
      assert.equal(world.shots,undefined);
      assert.deepEqual(world.landmarks,landmarks);
      const count=exported.length;
      await page.getByRole('button',{name:'Remove Roof',exact:true}).press('Enter');
      assert.equal(await page.evaluate(()=>document.activeElement.id),'landmarkName');
      assert.match(await feedback(),/Landmark removed.*workspace or world/);
      assert.equal(exported.length,count);
      const unpinned=JSON.parse(await save('#exportWorkspace'));
      assert.equal(unpinned.landmarks,undefined);
      assert.deepEqual(unpinned.shots,saved.shots);
      await page.click('#clearScenes');assert.match(await feedback(),/Scenes cleared.*workspace or world/);
      const cleared=JSON.parse(await save('#exportWorld'));
      assert.deepEqual(cleared.landmarks,[]);assert.deepEqual(cleared.scenes,[]);
      await page.click('#clearTour');assert.match(await feedback(),/Sequence cleared.*workspace/);
      const empty=JSON.parse(await save('#exportWorkspace'));
      assert.equal(empty.shots,undefined);assert.equal(empty.scenes,undefined);
      const prior=await feedback();
      await page.click('#clearTour');await page.click('#clearScenes');
      assert.equal(await feedback(),prior);
      await page.fill('#seconds','0');await page.click('#captureShot');
      assert.match(await feedback(),/0.5–30 seconds/);
      await page.fill('#seconds','0.5');await save('#exportView');
      await page.locator('#captureShot').press('Enter');
      assert.match(await feedback(),/Position captured.*workspace.*sequence/);
      await page.setInputFiles('#importWorkspace',{name:'workspace.json',mimeType:'application/json',buffer:Buffer.from(workspace)});
      await page.getByText('Workspace restored.').waitFor();
      page.once('dialog',d=>d.accept());const restored=JSON.parse(await save('#exportWorkspace'));
      for(const field of ['landmarks','shots','scenes'])assert.deepEqual(restored[field],saved[field]);
    }
    if(requireGL){await page.locator('#secondWorld').waitFor();await page.click('#secondFit');await page.uncheck('#secondDepth');}
    await page.click('#fit');await page.click('#playTour');
    await page.waitForFunction(()=>document.querySelector('#playTour').textContent==='Play sequence');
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
    await page.locator('#playTour').press('Enter');
    assert.equal(await page.textContent('#playTour'),'Stop sequence');
    await page.click('#clear');
    assert.equal(await page.textContent('#playTour'),'Play sequence');
    assert.ok(await page.isDisabled('#playTour'));
    assert.equal(await page.locator('#secondary').isVisible(),false);
    assert.equal(await page.locator('#records button').count(),0);
    assert.ok(await page.isDisabled('#exportSvg'));
    assert.deepEqual(errors,[]);assert.deepEqual(requests,[]);
    // A workspace selected without a graph must not attach to a later source.
    await page.evaluate(()=>{
      window.readFileText=File.prototype.text;
      window.releaseRead={};
      File.prototype.text=function(){
        const text=window.readFileText.call(this);
        return new Promise(resolve=>{window.releaseRead[this.name]=()=>resolve(text);});
      };
    });
    await page.setInputFiles('#open',{name:'next.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify({...snapshot,source:'next'}))});
    await page.setInputFiles('#importWorkspace',{name:'workspace.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(partial))});
    await page.evaluate(()=>{File.prototype.text=window.readFileText;window.releaseRead['next.json']();});
    await page.getByText('Local · next.json',{exact:true}).waitFor();
    await page.evaluate(async()=>{window.releaseRead['workspace.json']?.();await new Promise(requestAnimationFrame);});
    assert.equal(await page.textContent('#shotCount'),'2 / 24');
    assert.equal(await page.textContent('#restoreNotice'),'Workspace import skipped. Open a graph, then select the file again.');
    assert.equal(await page.textContent('#playTour'),'Play sequence');
    assert.ok(await page.isEnabled('#playTour'));
    await page.check('#secondDepth');await page.click('#secondIn');await page.check('#secondOrbit');
    await page.click('#example');await page.getByText('Example · Observatory').waitFor();
    assert.equal(await page.isChecked('#secondDepth'),false);
    assert.equal(await page.isChecked('#secondOrbit'),false);
    for(const id of ['secondIn','secondOut','secondFit','secondOrbit'])assert.ok(await page.isDisabled('#'+id),id);
    await page.check('#secondDepth');
    assert.equal(JSON.parse(await save('#exportWorkspace')).comparisonCamera.zoom,1);
    await page.uncheck('#secondDepth');
    assert.equal(await page.textContent('#shotCount'),'2 / 24');
    assert.equal(await page.textContent('#playTour'),'Play sequence');
    assert.ok(await page.isEnabled('#playTour'));
    const counts={schema:'ozma.graph-workload/v1',source:snapshot.source,apertureId:snapshot.aperture.id,scope:snapshot.aperture.scope,
      generation:snapshot.aperture.generation,revision:snapshot.revision,required:['workload-counts/v1'],records:[{id:'wind',running:1,queued:0,attempts:1}]};
    await page.setInputFiles('#bindCounts',{name:'counts.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(counts))});
    await page.getByText('Workload bound to the current snapshot.').waitFor();
    assert.match(await page.textContent('#metrics'),/1 running/);requests.length=0;
    const measured=structuredClone(snapshot);measured.source='second';
    measured.graph.nodes[0].metrics={running:2,queued:1,attempts:4};
    await page.setInputFiles('#sources',[snapshot,measured].map((s,i)=>({name:`input${i}.json`,mimeType:'application/json',buffer:Buffer.from(JSON.stringify(s))})));
    await page.getByText('Composed 2 local snapshots.').waitFor();
    await page.check('#workload');await page.check('#adaptive');await page.check('#priority');
    assert.equal(await page.isChecked('#follow'),true);
    assert.match(await page.textContent('#metrics'),/2 running · 1 queued · 4 attempts/);
    await page.check('#animateParticles');
    if(requireGL){
      await page.locator('#particles').waitFor();
      assert.ok(await page.evaluate(async()=>{
        const {paintParticles}=await import('/dist/index.js');
        const c=document.querySelector('#particles'),gl=c.getContext('webgl2');
        const count=paintParticles(c,[{node:{id:'test',metrics:{running:2}},x:40,y:40,r:5}],1);
        const data=new Uint8Array(c.width*c.height*4);
        gl.readPixels(0,0,c.width,c.height,gl.RGBA,gl.UNSIGNED_BYTE,data);
        return count===2 && data.some(v=>v>0);
      }));
    }
    await page.selectOption('#detailLevel','regions');
    await page.locator('#records button').first().click();await page.click('#locate');await page.click('#enterRegion');
    assert.equal(await page.textContent('#regionStatus'),'Inside region');
    await page.click('#leaveRegion');await page.selectOption('#detailLevel','records');
    assert.match(await page.textContent('#quality'),/ms draw/);
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
    assert.deepEqual(requests,[]);
    await page.click('#example');await page.getByText('Example · Observatory').waitFor();
    await page.selectOption('#compare','layers');
    const popup=page.waitForEvent('popup');await page.click('#present');const display=await popup;
    const popup2=page.waitForEvent('popup');await page.click('#secondReceiver');const display2=await popup2;
    const secondPixels=()=>display2.locator('canvas').evaluate(c=>c.toDataURL());const comparison=await secondPixels();
    await display.locator('canvas').waitFor({timeout:4000});
    assert.equal(await display.evaluate(()=>window.opener===null),true);
    const pixels=()=>display.locator('canvas').evaluate(c=>c.toDataURL());
    const image=await pixels();await page.click('#clear');assert.notEqual(await pixels(),image);
    assert.notEqual(comparison,image);assert.notEqual(await secondPixels(),comparison);
    await display2.close();await display.close();
    await page.close();console.log(`Studio browser workflow passed at ${width}px`);
  }
  const relay=await workspaceServer({display:true});
  try{
    await new Promise(r=>relay.listen(0,'127.0.0.1',r));
    const sender=await browser.newPage(),viewer=await browser.newPage();
    sender.setDefaultTimeout(5000);viewer.setDefaultTimeout(5000);
    await sender.goto(relay.workspaceUrl());await sender.getByText('Example · Observatory').waitFor();
    sender.once('dialog',d=>d.accept());await sender.click('#receiver');
    await sender.locator('#receiverUrl').waitFor();await viewer.goto(await sender.inputValue('#receiverUrl'));
    await viewer.waitForFunction(()=>document.querySelector('canvas').getContext('2d').getImageData(innerWidth/2,innerHeight/2,1,1).data[3]>0);
    await sender.click('#clear');
    await viewer.waitForFunction(()=>document.querySelector('canvas').getContext('2d').getImageData(innerWidth/2,innerHeight/2,1,1).data[3]===0);
    await viewer.close();await sender.close();console.log('Independent display received pixels and cleared on revoke');
  }finally{relay.close();}
  const dir=await mkdtemp(join(tmpdir(),'studio-web-'));
  const livePath=join(dir,'live.json');
  const other=join(dir,'second.json');
  const multi=await workspaceServer({livePath:[livePath,other],intervalMs:100});
  try{
    const workers=Array.from({length:256},(_,i)=>({id:`worker-${i}`,kind:'worker',label:`Fixture ${i}`,state:'running',group:`fleet-${i%8}`,metrics:{running:1,queued:0,attempts:1}}));
    workers[0].resources={thread_cpu_ns:32,process_peak_rss_bytes:345,gpu_memory_bytes:null,input_tokens:12,output_tokens:4};
    await writeFile(livePath,JSON.stringify(snapshot));
    await writeFile(other,JSON.stringify({...snapshot,source:'synthetic-fleet',graph:{nodes:workers,edges:[]}}));
    await new Promise(resolve=>multi.listen(0,'127.0.0.1',resolve));
    const page=await browser.newPage();page.setDefaultTimeout(6000);await page.goto(multi.workspaceUrl());await page.click('#connect');
    await page.getByText('Connected',{exact:true}).waitFor();assert.match(await page.textContent('#metrics'),/256 running/);
    await page.fill('#search','Fixture 0');await page.locator('#records button').first().click();
    assert.match(await page.textContent('#trendText'),/1 observations/);
    await page.selectOption('#resourceMetric','input_tokens');assert.match(await page.textContent('#resourceText'),/12 · 1 observations/);
    await page.check('#pulseEnabled');workers[0].metrics={running:2,queued:0,attempts:2};workers[0].resources.input_tokens=22;
    await writeFile(other,JSON.stringify({...next,source:'synthetic-fleet',graph:{nodes:workers,edges:[]}}));
    await page.getByText('universe · revision 2',{exact:true}).waitFor();
    assert.match(await page.textContent('#trendText'),/2 observations/);
    assert.match(await page.textContent('#resourceText'),/22 · 2 observations/);await page.locator('#pulses').waitFor();
    await page.selectOption('#detailLevel','auto');assert.equal(await page.textContent('#regionStatus'),'2 regions');
    await writeFile(livePath,JSON.stringify(next));await page.getByText('universe · revision 3',{exact:true}).waitFor();
    await rm(other);await page.getByText('Waiting',{exact:true}).waitFor();assert.equal(await page.textContent('#metrics'),'');
    await page.close();console.log('256 fixture workers, synchronized update and invalidation passed');
  }finally{multi.stopFeed();multi.close();}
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
