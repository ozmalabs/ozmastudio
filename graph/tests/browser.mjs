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
const browser=await firefox.launch();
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
    await page.fill('#name','Night watch');
    const save=async selector=>{
      const download=page.waitForEvent('download');await page.click(selector);
      return readFile(await (await download).path(),'utf8');
    };
    const preset=await save('#exportPreset');
    assert.equal(parsePreset(preset).experience.layout,'spatial');
    await page.click('#reset');
    await page.setInputFiles('#importPreset',{name:'preset.json',mimeType:'application/json',buffer:Buffer.from(preset)});
    await page.getByText('Preset imported.').waitFor();
    assert.equal(await page.inputValue('#name'),'Night watch');
    await page.setInputFiles('#open',{name:'graph.jsonl',mimeType:'application/json',buffer:Buffer.from(capture)});
    await page.getByText('1 / 2',{exact:true}).waitFor();
    await page.getByText('Sound off',{exact:true}).click();
    await page.click('#play');await page.getByText('2 / 2',{exact:true}).waitFor();
    await page.fill('#search','wind');await page.locator('#records button').first().click();
    assert.match(await page.textContent('#inspector'),/Wind.*active/);
    assert.match(await save('#exportSvg'),/Wind/);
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
