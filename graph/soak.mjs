// Sustained synthetic source churn through the same SSE endpoint as Studio.
import {mkdtemp,writeFile,rename,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {strict as assert} from 'node:assert';
import {workspaceServer} from './serve.mjs';
import {admit} from './dist/index.js';

const seconds=Number(process.argv[2]??180);
if(!Number.isInteger(seconds)||seconds<5||seconds>86400)throw Error('Duration must be 5–86400 seconds');
const dir=await mkdtemp(join(tmpdir(),'studio-fleet-'));
const paths=Array.from({length:8},(_,i)=>join(dir,`${i}.json`));
const app=await workspaceServer({livePath:paths,intervalMs:100});
const started=performance.now();
let rounds=0,frames=0,clears=0,recovery=false,previous=0,peak=0;
let faults=0,recoveries=0,missing=false,awaitingRecovery=false,restoreRevision=0;
let lastFrameAt=0,maxGapMs=0,longestRecoveryMs=0,removedAt=0;
const samples=[];
const controller=new AbortController();
async function publish(index,revision){
  const file=paths[index];
  const nodes=Array.from({length:32},(_,i)=>{
    const running=Number((revision+i)%3!==0);
    return {id:`w${i}`,label:`Synthetic worker ${i}`,kind:'worker',state:running?'running':'queued',seq:revision,
      metrics:{running,queued:1-running,attempts:1}};
  });
  const edges=nodes.slice(1).map((n,i)=>({source:nodes[i].id,target:n.id,kind:'fixture'}));
  await writeFile(file+'.next',JSON.stringify({source:'synthetic',revision,graph:{nodes,edges},
    aperture:{id:`project-${index}`,generation:1,scope:'disposable',stale:false,omittedNodes:0,omittedEdges:0}}));
  await rename(file+'.next',file);
}
async function observe(){
  const url=new URL(app.workspaceUrl());
  const response=await fetch(url.origin+'/events/'+url.hash.slice(6),{signal:controller.signal});
  assert.equal(response.status,200);
  let pending='';
  for await(const chunk of response.body.pipeThrough(new TextDecoderStream())){
    pending+=chunk;
    while(pending.includes('\n\n')){
      const end=pending.indexOf('\n\n'),message=pending.slice(0,end);pending=pending.slice(end+2);
      if(message.includes('event: clear')){clears++;if(missing)awaitingRecovery=true;continue;}
      if(!message.includes('event: snapshot'))continue;
      const snapshot=admit(JSON.parse(message.split('data: ')[1]));
      assert.equal(snapshot.graph.nodes.length,256);assert.equal(snapshot.graph.edges.length,248);
      assert.ok(snapshot.revision>=previous);previous=snapshot.revision;
      if(clears)recovery=true;
      const now=performance.now();
      if(awaitingRecovery&&!missing && snapshot.graph.nodes.every(n=>n.seq>=restoreRevision)){
        recoveries++;awaitingRecovery=false;
        longestRecoveryMs=Math.max(longestRecoveryMs,Math.round(now-removedAt));
      }
      if(lastFrameAt)maxGapMs=Math.max(maxGapMs,Math.round(now-lastFrameAt));
      lastFrameAt=now;
      frames++;peak=Math.max(peak,process.memoryUsage().rss);
      if(!samples.length||performance.now()-started-samples.at(-1).elapsed>=60000){
        const {rss,heapUsed}=process.memoryUsage();peak=Math.max(peak,rss);
        samples.push({elapsed:Math.round(now-started),rss,heapUsed,frames,clears});
      }
    }
  }
}
try{
  await Promise.all(paths.map((_,i)=>publish(i,1)));
  await new Promise(resolve=>app.listen(0,'127.0.0.1',resolve));
  let failure;
  const stream=observe().catch(e=>{if(!controller.signal.aborted)failure=e;});
  while(performance.now()-started<seconds*1000){
    if(failure)throw failure;
    if(rounds%1200===4 && performance.now()-started<seconds*1000-1800){
      assert.ok(!awaitingRecovery,'previous source did not recover');
      restoreRevision=rounds+2;removedAt=performance.now();
      missing=true;await rm(paths[faults%paths.length]);faults++;await delay(600);
      assert.ok(awaitingRecovery,'source loss was not observed');missing=false;
    }
    await Promise.all(paths.map((_,i)=>publish(i,rounds+2)));rounds++;await delay(250);
  }
  controller.abort();await stream;if(failure)throw failure;
  assert.ok(frames>=rounds*.8 && recovery && clears,'insufficient observation or recovery');
  assert.equal(recoveries,faults);
  console.log(JSON.stringify({synthetic:true,seconds,projects:8,workers:256,rounds,frames,clears,recovery,faults,recoveries,maxGapMs,longestRecoveryMs,peakRssBytes:peak,samples}));
}finally{controller.abort();app.stopFeed();app.close();await rm(dir,{recursive:true,force:true});}
