import {test} from 'node:test';
import assert from 'node:assert/strict';
import {workspaceServer} from '../serve.mjs';
import {readDocument, compose, renderSvg, cues} from '../dist/index.js';

test('local workspace exposes only static code, example and renderer modules',async t=>{
  const server=await workspaceServer();
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  t.after(()=>server.close());
  const get=(path,opts)=>fetch(`http://127.0.0.1:${server.address().port}${path}`,opts);
  const page=await get('/');
  assert.match(page.headers.get('content-security-policy'),/connect-src 'self'/);
  const html=await page.text();
  for(const id of ['canvas','open','exportSvg','play','clear','importPreset','records','world','present','flows','playTour']) assert.ok(html.includes(`id="${id}"`));
  for(const path of ['/studio/studio.mjs','/studio/studio.css','/studio/display.mjs','/studio/display.css','/dist/index.js']) assert.equal((await get(path)).status,200);
  for(const path of ['/serve.mjs','/package.json','/.git/config','/dist/../README.md']) assert.equal((await get(path)).status,404);
  assert.equal((await get('/studio/index.html',{method:'POST'})).status,405);
  const [frame]=readDocument(await (await get('/examples/observatory.json')).text());
  const exp={schema:'ozma.experience/v1',layout:'spatial',style:'stars'};
  assert.match(renderSvg(compose(frame.snapshot.graph,exp,{width:800,height:480}),exp),/Wind/);
  assert.deepEqual(cues(undefined,frame.snapshot),[]);
});
