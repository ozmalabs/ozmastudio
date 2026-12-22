import {createRequire} from 'node:module';
import {pathToFileURL} from 'node:url';
import {workspaceServer} from './serve.mjs';

/** Deterministic synthetic benchmark data; unrelated to any live workspace. */
export function fixture(count) {
  if (!Number.isSafeInteger(count) || count < 0) throw new RangeError('count must be a non-negative safe integer');
  const nodes = Array.from({length:count},(_,i)=>({id:`synthetic-${i}`,label:`Synthetic ${i}`,kind:'synthetic',group:`group-${i%8}`,state:i%2?'active':'idle'}));
  const edges=[];
  // Sparse directed ring with occasional forward chords and parallel edges.
  for(let i=0;i<count;i++) {
    if(count>1) edges.push({source:nodes[i].id,target:nodes[(i+1)%count].id,kind:'synthetic'});
    if(i%7===0 && count>2) {
      const target=(i+3)%count;
      edges.push({source:nodes[i].id,target:nodes[target].id,kind:'synthetic-chord'});
      if(i%14===0) edges.push({source:nodes[i].id,target:nodes[target].id,kind:'synthetic-chord'});
    }
  }
  return {source:'synthetic-benchmark-fixture',revision:0,aperture:{id:'synthetic',generation:0,scope:'synthetic benchmark only',omittedNodes:0,omittedEdges:0,stale:false},graph:{nodes,edges}};
}

export async function runBenchmark(count,{iterations=30}={}) {
  const snapshot=fixture(count);
  const report={benchmark:'ozmastudio-graph-render',data:{label:'synthetic, deterministic; independent of live workspace',nodes:count,edges:snapshot.graph.edges.length},iterations,renderers:{canvas:{status:'unavailable'},hybrid:{status:'unavailable'}},measurement:'CPU-side JavaScript submission wall time; not GPU execution or hardware throughput'};
  let browser,app;
  try {
    const require=createRequire(import.meta.url);
    const {firefox}=require('playwright');
    app=await workspaceServer(); await new Promise(resolve=>app.listen(0,'127.0.0.1',resolve));
    const headed=process.env.STUDIO_TEST_GL==='1';
    browser=await firefox.launch(headed?{headless:false,firefoxUserPrefs:{'webgl.force-enabled':true}}:{});
    const page=await browser.newPage({viewport:{width:1200,height:800}});
    await page.goto(`http://127.0.0.1:${app.address().port}/studio/index.html`);
    const result=await page.evaluate(async({snapshot,iterations})=>{
      const {orbit,paint,paintGpu,gpuStats}=await import('/dist/index.js');
      const make=()=>{const c=document.createElement('canvas');c.style.cssText='width:1100px;height:700px;position:absolute;top:0;left:0';document.body.append(c);return c;};
      const canvas=make(),gpu=make();
      const scene=orbit(snapshot.graph,{width:1100,height:700});
      const options={camera:{zoom:1,x:0,y:0},style:'stars',color:()=> '#81efcf'};
      const measure=fn=>{const samples=[];for(let i=0;i<iterations+5;i++){const start=performance.now();fn();const elapsed=performance.now()-start;if(i>=5)samples.push(elapsed);}samples.sort((a,b)=>a-b);return {medianMs:samples[Math.floor((samples.length-1)*.5)],p95Ms:samples[Math.ceil(samples.length*.95)-1]};};
      const canvasTime=measure(()=>paint(canvas,scene,options));
      const first=paintGpu(gpu,scene,options,true,1);
      if(first===null)return {canvas:canvasTime,hybrid:null,visibleMarks:scene.marks.length,hybridReason:'WebGL2 paintGpu unavailable; Canvas fallback used'};
      const initial=gpuStats(gpu);
      const hybrid=measure(()=>{if(!paintGpu(gpu,scene,options,true,1))throw Error('WebGL context lost');paint(canvas,scene,{...options,overlayOnly:true,linksPainted:true});});
      return {canvas:canvasTime,hybrid,visibleMarks:first.length,hybridReason:null,redrawBytes:gpuStats(gpu).bytes-initial.bytes};
    },{snapshot,iterations});
    report.counts={nodes:snapshot.graph.nodes.length,edges:snapshot.graph.edges.length,visibleMarks:result.visibleMarks};
    report.renderers.canvas={status:'available',fullRedrawCpuSubmission:result.canvas};
    report.renderers.hybrid=result.hybrid?{status:'available',fullRedrawCpuSubmission:result.hybrid,redrawBytes:result.redrawBytes,composition:'retained paintGpu + Canvas overlayOnly'}:{status:'unavailable',reason:result.hybridReason};
    report.browser={name:'Firefox',mode:headed?'headed (STUDIO_TEST_GL=1)':'headless'};
  } catch(error) {
    report.reason=`Browser benchmark unavailable: ${error?.message??String(error)}`;
  } finally {await browser?.close();app?.close();}
  return report;
}

if(process.argv[1] && pathToFileURL(process.argv[1]).href===import.meta.url) {
  const args=process.argv.slice(2);let count=1000;
  if(args.length){if(args.length!==2||args[0]!=='--count'||!/^\d+$/.test(args[1]))throw Error('Usage: node bench.mjs [--count N]');count=Number(args[1]);}
  console.log(JSON.stringify(await runBenchmark(count),null,2));
}
