import {test} from 'node:test';
import assert from 'node:assert/strict';
import {mkdtemp, readFile, rm, writeFile, utimes} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {workspaceServer} from '../serve.mjs';

test('private endpoint sends an initial frame to every client and fences scope changes',async t=>{
  const dir=await mkdtemp(join(tmpdir(),'studio-sse-'));
  const file=join(dir,'source.json');
  const snapshot=JSON.parse(await readFile('examples/observatory.json'));
  snapshot.graph.nodes[0].label='x'.repeat(32000);
  await writeFile(file,JSON.stringify(snapshot));
  const app=await workspaceServer({livePath:file,intervalMs:40});
  await new Promise(resolve=>app.listen(0,'127.0.0.1',resolve));
  t.after(async()=>{app.stopFeed();app.close();await rm(dir,{recursive:true,force:true});});
  const url=new URL(app.workspaceUrl());
  const endpoint=`${url.origin}/events/${url.hash.slice(6)}`;
  assert.equal((await fetch(`${url.origin}/events/wrong`)).status,404);
  assert.equal((await fetch(endpoint,{headers:{Origin:'https://unrelated.example'}})).status,403);
  async function reader() {
    const response=await fetch(endpoint,{signal:AbortSignal.timeout(5000)});
    const stream=response.body.pipeThrough(new TextDecoderStream()).getReader();
    let pending='';
    return async()=>{
      while(!pending.includes('\n\n')) {
        const {done,value}=await stream.read();assert.equal(done,false);pending+=value;
      }
      const end=pending.indexOf('\n\n');const message=pending.slice(0,end);pending=pending.slice(end+2);
      return message;
    };
  }
  const first=await reader();assert.match(await first(),/^event: snapshot/m);
  const second=await reader();assert.match(await second(),/^event: snapshot/m);
  await utimes(file,1,1);
  for(const client of [first,second])assert.equal(await client(),'event: clear\ndata: {}');
  await utimes(file,new Date(),new Date());
  for(const client of [first,second])assert.match(await client(),/^event: snapshot/m);
  snapshot.aperture.scope='another';snapshot.revision++;
  await writeFile(file,JSON.stringify(snapshot));
  for(const client of [first,second])assert.equal(await client(),'event: clear\ndata: {}');
});
