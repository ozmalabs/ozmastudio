import test from 'node:test';
import assert from 'node:assert/strict';
import {workspaceServer} from '../serve.mjs';
test('display relay separates publisher and viewer, expires on revoke and rejects foreign origin',async t=>{
  const app=await workspaceServer({display:true});
  await new Promise(r=>app.listen(0,'127.0.0.1',r));t.after(()=>app.close());
  const url=new URL(app.workspaceUrl()),owner=new URLSearchParams(url.hash.slice(1)).get('display');
  const request=(token,method='GET',extra={})=>fetch(url.origin+'/display',{method,
    headers:{authorization:`Bearer ${token}`,origin:url.origin,...extra},body:method==='PUT'?Buffer.from([255,216,255,217]):undefined});
  assert.equal((await request(owner,'POST',{origin:'https://elsewhere.example'})).status,403);
  const viewer=await (await request(owner,'POST')).text();
  assert.equal((await request(viewer)).status,204);
  assert.equal((await request(viewer,'POST')).status,403);
  assert.equal((await request(owner,'PUT',{'x-display':viewer,'content-type':'image/jpeg'})).status,204);
  assert.equal((await request(viewer)).status,200);
  await request(owner,'DELETE');assert.equal((await request(viewer)).status,403);
});
