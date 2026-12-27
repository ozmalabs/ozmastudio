import {admit, compareViews, compose, cues, newLinks, paint, parsePreset, readDocument, renderSvg, serializePreset, transitions} from '../dist/index.js';
import {applyMaterials, parseMaterials, paintGpu, releaseGpu, focusEvent, targetCamera, easeCamera} from '../dist/index.js';

const el = id => document.getElementById(id);
const canvas = el('canvas');
const gpu = el('gpu');
let overrides=new Map(),paintVersion=0;
const secondary = el('secondary');
import {SecondCamera} from '../dist/index.js';
const secondWorld=el('secondWorld'),cameraB=new SecondCamera();
let secondFrame,secondDrag,ignoreClick=false;
import {share} from './share.mjs';
import {bindWorkload,workload,composeSources,FrameBudget,probeGpu,significantEvent,dragAnchor,paintBoundaries,Timeline,parseAuthoredWorld,worldRequirements} from '../dist/index.js';
const keys=new URLSearchParams(location.hash.slice(1));
const key=name=>/^[a-f0-9]{64}$/.test(keys.get(name))?keys.get(name):null;
const liveKey=key('live');
if(location.hash)history.replaceState(null,'',location.pathname);
let events, comparison, secondPositions=[], secondStyle;
const controls = ['layout','style','grouping'];
const defaults = {schema:'ozma.graph-preset/v1', name:'Observatory',experience:{
  schema:'ozma.experience/v1',layout:'orbit',style:'stars',grouping:'group',
  palette:{ready:'#65ecdf',active:'#80ffad',blocked:'#ff817d',closed:'#cda1ff',running:'#65ecdf',queued:'#ffbf64',failed:'#ff817d'}
}};
let preset = structuredClone(defaults);
let frames=[], index=0, timer, animation, scene, positions=[], selected='', matches, drag;
let camera={zoom:1,x:0,y:0}, orientation={yaw:0,pitch:0};
export {camera};
import {parseUniqueJson,parseWorkspace,serializeWorkspace,pickIndex} from '../dist/index.js';
import {paintWorld,releaseWorld,observedFlows,parseShots,shotAt} from '../dist/index.js';
import {presentation} from './display.mjs';
import {bindTraversal} from '../dist/index.js';
let primaryPick,secondaryPick;
let loadId=0, presetId=0, countsId=0, activeCues, audio;
// A pending restore belongs to the view that was current at file selection.
let pendingRestore='';
function restoreNotice(text){el('restoreNotice').textContent=text;}
function editedView(){
  presetId++;
  if(!pendingRestore)return;
  restoreNotice(`${pendingRestore} import cancelled to protect newer work. Finish editing or pause playback, then select the file again.`);
  pendingRestore='';
}
for(const id of ['name','stateColors','background','light','haze','pulseDuration','pulseColor'])
  el(id).addEventListener('input',editedView);
for(const id of [...controls,'compare','secondDepth','secondOrbit','pulseEnabled','detailLevel','depth'])
  el(id).addEventListener('change',editedView);
for(const id of ['fit','zoomIn','zoomOut','locate','secondFit','secondIn','secondOut','playTour',
  'captureShot','clearTour','addRule','rules','addCondition','conditions','saveScene','clearScenes',
  'scenes','pin','landmarks','enterRegion','leaveRegion'])
  el(id).addEventListener('click',editedView,true);
const sound=document.createElement('button');
sound.type='button'; sound.textContent='Sound off'; sound.setAttribute('aria-pressed','false');
el('play').after(sound);
const status = text => {el('status').textContent=text;};
const world=el('world');
import {regions,projectWorld,paintParticles,releaseParticles} from '../dist/index.js';
import {Trends,applyBehaviors,parseBehaviors,parseWorldView} from '../dist/index.js';
const trends=new Trends(),caps=new Set(['camera/v1','environment/v1']);
const timeline=new Timeline();
let pulseFrame,fadeNext=false;
function observe(snapshot){trends.accept(snapshot);timeline.observe(snapshot,performance.now());}
function overlay(id){
  const layer=el(id),box=canvas.getBoundingClientRect();
  layer.width=Math.max(1,Math.round(box.width));layer.height=Math.max(1,Math.round(box.height));
  return layer;
}
function pulse(){
  cancelAnimationFrame(pulseFrame);
  const layer=el('pulses'),now=performance.now();
  layer.hidden=!scene||!el('pulseEnabled').checked||quality==='economy'||document.hidden||matchMedia('(prefers-reduced-motion: reduce)').matches||!timeline.active(now);
  if(layer.hidden)return;
  overlay('pulses');timeline.paint(layer,positions,now,el('pulseDuration').valueAsNumber,el('pulseColor').value);
  pulseFrame=requestAnimationFrame(pulse);
}
for(const id of ['showBounds','pulseEnabled','pulseColor','pulseDuration'])el(id).onchange=()=>draw();
document.addEventListener('visibilitychange',pulse);
function resources(){
  const chart=el('resourceChart'),ctx=chart.getContext('2d'),select=el('resourceMetric');
  const values=trends.resources(selected).map(r=>r[select.value]);
  ctx.clearRect(0,0,chart.width,chart.height);
  chart.hidden=!values.some(v=>v!==null);
  el('resourceText').textContent=values.length?`${select.selectedOptions[0].textContent}: ${values.at(-1)??'unavailable'} · ${values.length} observations`:'';
  if(chart.hidden)return;
  const scale=(chart.height-3)/Math.max(1,...values),step=chart.width/values.length;
  ctx.fillStyle='#9eb9ff';values.forEach((v,i)=>{if(v!==null)ctx.fillRect(i*step,chart.height,step-1,-Math.max(1,v*scale));});
}
el('resourceMetric').onchange=resources;
let landmarks=[],cuts=[],conditions=[],anchors=new Map();
function binding(){
  const s=frames[index]?.snapshot;
  return s?JSON.stringify([s.source,s.aperture.id,s.aperture.scope,s.aperture.generation]):'';
}
function historyChart(node){
  const chart=el('trend'),ctx=chart.getContext('2d');
  ctx.clearRect(0,0,chart.width,chart.height);
  const series=node?.kind==='worker'?trends.series(node.id):[];
  chart.hidden=!series.length;
  el('trendText').textContent=series.length?`${series.length} observations · running (mint) / queued (amber) · revisions ${series[0].revision}–${series.at(-1).revision}`:'';
  if(!series.length)return;
  const max=Math.max(1,...series.map(s=>s.running+s.queued)),step=chart.width/series.length;
  for(const [i,s] of series.entries()){
    const unit=(chart.height-4)/max;
    ctx.fillStyle='#65ecdf';ctx.fillRect(i*step,chart.height-s.running*unit,step-1,s.running*unit);
    ctx.fillStyle='#ffbf64';ctx.fillRect(i*step,chart.height-(s.running+s.queued)*unit,step-1,s.queued*unit);
  }
}
const emitter=el('particles');
let particleFrame,regionView;
const environment=()=>({background:el('background').value,light:el('light').valueAsNumber,haze:el('haze').valueAsNumber});
for(const id of ['background','light','haze'])el(id).oninput=()=>draw();
function animateParticles(){
  cancelAnimationFrame(particleFrame);
  const enabled=scene && !document.hidden && el('animateParticles').checked && quality!=='economy' &&
    !matchMedia('(prefers-reduced-motion: reduce)').matches && positions.some(m=>m.node.metrics?.running);
  emitter.hidden=!enabled;
  if(!enabled)return;
  const count=paintParticles(emitter,positions,performance.now()/1000);
  emitter.hidden=!count;
  if(count)particleFrame=requestAnimationFrame(animateParticles);
}
el('animateParticles').onchange=()=>draw();
emitter.addEventListener('webglcontextrestored',()=>draw());
document.addEventListener('visibilitychange',()=>animateParticles());
const mirror=presentation(el('present'),()=>{if(scene)draw();else mirror([],'No source');},status);
const secondMirror=presentation(el('secondReceiver'),()=>draw(),status);
const sharing=share(key('display'),el('receiver'),el('receiverUrl'),()=>draw(),status);
const governor=new FrameBudget();
let quality='full',particles,capability='',qualityTime=-Infinity;
el('adaptive').onchange=()=>{
  governor.reset();quality='full';qualityTime=-Infinity;el('frameStats').textContent='';
  if(el('adaptive').checked){
    const limits=probeGpu(gpu);
    capability=limits.available?`WebGL2 · texture ${limits.maxTextureSize}px · point ${limits.maxPointSize}px`:'Canvas only';
  }else el('quality').textContent='';
  draw();
};
el('workload').onchange=()=>render();
el('priority').onchange=()=>{if(el('priority').checked)el('follow').checked=true;};
let shots=[],tourFrame,liveGap=false;

function silence() {
  activeCues?.disconnect(); activeCues=undefined;
}
sound.onclick=async()=>{
  if(audio) {
    silence(); void audio.close(); audio=undefined;
  } else {
    try {audio=new AudioContext(); await audio.resume();}
    catch {audio=undefined; status('Audio unavailable in this browser.');}
  }
  sound.textContent=audio?'Sound on':'Sound off'; sound.setAttribute('aria-pressed',String(!!audio));
};
function playCues(before,after) {
  if(!audio || audio.state!=='running') return;
  silence();
  const visible=new Set(scene.marks.map(m=>m.node.id));
  activeCues=audio.createGain(); activeCues.connect(audio.destination);
  const now=audio.currentTime;
  for(const cue of cues(before,after)) {
    if(!visible.has(cue.id)) continue;
    const osc=audio.createOscillator(), gain=audio.createGain(), pan=audio.createStereoPanner();
    osc.frequency.value=cue.frequency; pan.pan.value=cue.pan;
    gain.gain.setValueAtTime(0,now); gain.gain.linearRampToValueAtTime(.035,now+.012);
    gain.gain.linearRampToValueAtTime(0,now+cue.duration);
    osc.connect(gain).connect(pan).connect(activeCues); osc.start(now); osc.stop(now+cue.duration);
  }
}
function stop() {
  cancelAnimationFrame(animation);
  clearInterval(timer); timer=undefined; el('play').textContent='Play'; silence();
}
function endCameraDrag(){if(!drag?.pin)drag=undefined;}
function fit() {endCameraDrag();camera={zoom:1,x:0,y:0};orientation={yaw:0,pitch:0};}
function color(node) {
  if(overrides.has(node.id))return overrides.get(node.id);
  const palette=preset.experience.palette;
  return palette && Object.hasOwn(palette,node.state) ? palette[node.state] : '#77d9ff';
}
function drawSecond(extra={},fade=false){
  cancelAnimationFrame(secondFrame);
  secondaryPick=undefined;
  const depth=!!comparison&&el('secondDepth').checked;
  const moving=depth&&el('secondOrbit').checked&&!document.hidden&&!secondDrag&&!matchMedia('(prefers-reduced-motion: reduce)').matches;
  cameraB.tick(performance.now(),moving);
  secondWorld.hidden=!depth;
  if(!comparison){secondMirror([],'No comparison');return;}
  const options={color,camera:cameraB.camera,selected,highlight:matches,style:secondStyle,quality,particles,...extra};
  const projected=depth&&paintWorld(secondWorld,comparison.secondary,{...options,style:'stars'},cameraB.angle,environment(),anchors);
  secondWorld.hidden=!projected;
  if(projected){
    secondPositions=projected;
    if(secondary.width!==1)secondary.width=1;
    if(moving)secondFrame=requestAnimationFrame(()=>drawSecond());
  }else secondPositions=paint(secondary,comparison.secondary,{...options,camera:{x:0,y:0,zoom:1}});
  const label=projected?'3D · Camera B':el('compare').value+(depth?' · Canvas fallback':'');
  el('secondaryLabel').textContent=label;
  secondMirror([projected?secondWorld:secondary],`${el('source').textContent} · ${label}`,fade);
}
function syncSecondControls(){
  const enabled=el('secondDepth').checked;
  for(const id of ['secondIn','secondOut','secondFit','secondOrbit'])el(id).disabled=!enabled;
  if(!enabled)el('secondOrbit').checked=false;
}
function endSecondDrag(){
  if(secondDrag){secondDrag=undefined;ignoreClick=true;}
}
function setSecondMode(){
  endSecondDrag();
  syncSecondControls();
  if(!el('secondDepth').checked){releaseWorld(secondWorld);secondWorld.width=1;}
  drawSecond();
}
el('secondDepth').onchange=setSecondMode;
el('secondOrbit').onchange=()=>drawSecond();
el('secondFit').onclick=()=>{endSecondDrag();cameraB.reset();drawSecond();};
for(const [id,k] of [['secondIn',1.4],['secondOut',1/1.4]])el(id).onclick=()=>{cameraB.zoom(k);drawSecond();};
document.addEventListener('visibilitychange',()=>drawSecond());
secondWorld.addEventListener('webglcontextlost',e=>{e.preventDefault();drawSecond();});
secondWorld.addEventListener('webglcontextrestored',()=>drawSecond());
function draw(extra={}) {
  if(!scene) return;
  const started=performance.now();
  const options={color,camera,selected,highlight:matches,style:preset.experience.style,quality,particles,...extra};
  world.hidden=!el('depth').checked;
  const depthMarks=world.hidden?null:paintWorld(world,scene,options,orientation,environment(),anchors);
  world.hidden=!depthMarks;
  gpu.hidden=!!depthMarks || !el('gpuEnabled').checked;
  const accelerated=!gpu.hidden && paintGpu(gpu,scene,options,true,paintVersion)!==null;
  gpu.hidden=!accelerated;
  const engine=depthMarks?'WebGL2 3D':accelerated?'WebGL2 graph':el('gpuEnabled').checked || el('depth').checked?'Canvas fallback':'Canvas';
  if(el('renderer').textContent!==engine)el('renderer').textContent=engine;
  primaryPick=secondaryPick=undefined;
  if(depthMarks){
    positions=depthMarks;
    const ctx=canvas.getContext('2d');ctx.setTransform(1,0,0,1,0,0);ctx.clearRect(0,0,canvas.width,canvas.height);
  }else positions=paint(canvas,scene,{...options,overlayOnly:accelerated,linksPainted:accelerated});
  drawSecond(extra,fadeNext);
  const layers=depthMarks?[world]:accelerated?[gpu,canvas]:[canvas];
  el('bounds').hidden=!el('showBounds').checked||!anchors.size;
  if(!el('bounds').hidden){
    paintBoundaries(overlay('bounds'),positions,new Map([...anchors].map(([id,l])=>[id,l.region])));layers.push(el('bounds'));
  }
  pulse();if(!el('pulses').hidden)layers.push(el('pulses'));
  animateParticles();if(!emitter.hidden)layers.push(emitter);
  drawVisit(); // Local inspection only; keep traversal pixels out of both display feeds.
  sharing.send(layers);
  mirror(layers,
    `${el('source').textContent} · ${depthMarks?'3D':preset.experience.layout} · ${el('stats').textContent}`,fadeNext);
  fadeNext=false;
  if(el('adaptive').checked){
    const ms=performance.now()-started;
    governor.sample(ms);const report=governor.report();quality=report.quality;
    el('frameStats').textContent=`${report.samples} draws · median ${report.medianMs.toFixed(1)} ms · p95 ${report.p95Ms.toFixed(1)} ms`;
    if(started-qualityTime>500){qualityTime=started;el('quality').textContent=`${capability} · ${quality} overlay · ${ms.toFixed(1)} ms draw`;}
  }
}
function visitSummary(id){
  if(!visits.length || regionView?.members)return '';
  const {count=0,gaps=0}=visitCounts.get(id)??{};
  return ` · ${partial?'Partial traversal · ':''}${count} supplied visit${count===1?'':'s'}`+
    (gaps?` · ${gaps} with missing predecessors`:'');
}
function inspect() {
  const node=scene?.marks.find(m=>m.node.id===selected)?.node;
  if(!node) selected='';
  historyChart(node);resources();el('pin').disabled=!node;
  el('locate').disabled=!node;
  el('enterRegion').disabled=!regionView?.members?.has(selected);
  el('inspector').textContent=node ? [node.label,node.kind,node.state,node.group,
    `${scene.links.filter(l=>l.edge.source===selected||l.edge.target===selected).length} links`].filter(Boolean).join(' · ') : 'Select a record to inspect it.';
  const query=el('search').value.trim().toLowerCase();
  if(node?.metrics)el('inspector').textContent+=` · ${node.metrics.running} running / ${node.metrics.queued} queued / ${node.metrics.attempts} attempts`;
  if(node)el('inspector').textContent+=visitSummary(node.id);
  const list=(scene?.marks??[]).filter(({node:n})=>[n.label,n.kind,n.group,n.state,n.id].join(' ').toLowerCase().includes(query));
  matches=query?new Set(list.map(m=>m.node.id)):undefined;
  const records=el('records');
  // Tab focus can be on a different record from the inspector selection.
  const focused=document.activeElement?.parentElement===records?document.activeElement.value:undefined;
  records.replaceChildren();
  const shown=list.slice(0,100), summary=el('recordSummary');
  const omitted=list.length-shown.length, filtered=(scene?.marks.length??0)-list.length;
  const text=scene?`${shown.length} of ${list.length} shown · ${filtered} filtered out`+
    (omitted?` · ${omitted} omitted by list limit. Narrow the search.`:'')+
    (node && !shown.some(m=>m.node.id===selected)?' · Selection outside list':''):'';
  summary.hidden=!scene;
  if(summary.textContent!==text)summary.textContent=text;
  for(const {node:n} of shown) {
    const button=document.createElement('button'); button.type='button'; button.value=n.id;
    button.textContent=[n.label,n.state].filter(Boolean).join(' · ')+visitSummary(n.id); button.setAttribute('aria-pressed',String(n.id===selected));
    button.onclick=()=>{selected=n.id;inspect();draw();records.querySelector('[aria-pressed=true]')?.focus({preventScroll:true});};
    records.append(button);
  }
  if(focused!==undefined){
    const target=Array.from(records.children).find(button=>button.value===focused)??el('search');
    target.focus({preventScroll:true});
    target.scrollIntoView({block:'nearest',inline:'nearest'});
  }
}
function render() {
  primaryPick=secondaryPick=undefined;
  cancelAnimationFrame(animation);
  const original=frames[index]?.snapshot;
  if(original!==visitSnapshot){
    if(visits.length)status('Frame changed. Traversal cleared.');
    resetVisits(original);
  }
  el('bindTraversal').disabled=!original || original.aperture.stale;
  anchors=new Map(landmarks.filter(l=>l.binding===binding()).map(l=>[l.id,l]));
  const graph=original && anchors.size?{...original.graph,nodes:original.graph.nodes.map(n=>{
    const region=anchors.get(n.id)?.region;return region?{...n,group:region}:n;
  })}:original?.graph;
  regionView=original?regions(graph,preset.experience.nodeKinds,el('detailLevel').value,camera.zoom,regionView?.level,regionView?.entered):undefined;
  const snapshot=original?{...original,graph:regionView.graph}:undefined;
  const view={...preset.experience,nodeKinds:undefined};
  el('leaveRegion').disabled=!regionView?.entered;
  el('regionStatus').textContent=regionView?.entered?'Inside region':regionView?.members?`${regionView.members.size} regions` : '';
  const other=el('compare').value;
  const options={width:other?760:1100,height:720};
  secondStyle=other==='matrix'?'tiles':['layers','dependencies'].includes(other)?'paths':'stars';
  comparison=snapshot && other ? compareViews(snapshot,view,{...view,layout:other,style:secondStyle},options,orientation):undefined;
  scene=comparison?.primary ?? (snapshot?compose(snapshot.graph,view,options,orientation):undefined);
  overrides=new Map();particles=undefined;
  const measured=scene?.marks.filter(m=>m.node.metrics)??[];
  const total=k=>measured.reduce((sum,m)=>sum+BigInt(m.node.metrics[k]),0n);
  el('metrics').textContent=measured.length?`${total('running')} running · ${total('queued')} queued · ${total('attempts')} attempts across ${measured.length} measured records`:'';
  if(measured.length && el('workload').checked){
    const result=workload(scene);scene=result.scene;particles=result.particles;overrides=result.colors;
    if(comparison)comparison.secondary=workload(comparison.secondary).scene;
  }
  if(scene && preset.materials?.length){
    const styled=applyMaterials(scene,preset.materials);
    scene=styled.scene;for(const [id,tint] of styled.colors)overrides.set(id,tint);
    if(comparison)comparison.secondary=applyMaterials(comparison.secondary,preset.materials).scene;
  }
  if(scene && conditions.length){
    const styled=applyBehaviors(scene,conditions);scene=styled.scene;
    for(const [id,tint] of styled.colors)overrides.set(id,tint);
    if(comparison)comparison.secondary=applyBehaviors(comparison.secondary,conditions).scene;
  }
  el('viewport').classList.toggle('comparing',!!comparison);
  el('primaryLabel').textContent=preset.experience.layout;
  el('secondaryLabel').textContent=other;
  el('shared').textContent=comparison?`${comparison.shared.size} shared records`:'';
  el('cameraB').hidden=!comparison;
  if(!comparison){
    endSecondDrag();secondPositions=[];secondary.width=1;cancelAnimationFrame(secondFrame);
    secondWorld.hidden=true;releaseWorld(secondWorld);secondWorld.width=1;
  }
  el('stats').textContent=scene?`${scene.marks.length} nodes · ${scene.links.length} links`:'No graph';
  el('source').textContent=snapshot?`${snapshot.source} · revision ${snapshot.revision}`:'No source';
  const ap=snapshot?.aperture;
  el('coverage').textContent=ap?`${ap.stale?'STALE · ':''}${ap.scope} · omitted: ${ap.omittedNodes??'?'} nodes / ${ap.omittedEdges??'?'} links`:'—';
  el('position').textContent=events?'Live source':frames.length?`${index+1} / ${frames.length}`:'0 / 0';
  el('scrub').max=String(Math.max(0,frames.length-1)); el('scrub').value=String(index);
  el('play').disabled=el('scrub').disabled=frames.length<2;
  updateTourAvailability();
  el('exportSvg').disabled=!scene;
  el('receiver').disabled=!scene;
  el('secondReceiver').disabled=!comparison && !el('secondReceiver').textContent.includes('Close');
  el('bindCounts').disabled=!!events || frames.length!==1;
  inspect();
  if(scene) draw(); else {
    cancelAnimationFrame(pulseFrame);el('bounds').width=el('pulses').width=1;secondMirror([],'No source');
    cancelAnimationFrame(particleFrame);emitter.hidden=true;releaseParticles(emitter);emitter.width=1;
    mirror([],'No source');world.hidden=true;releaseWorld(world);world.width=1;
    gpu.hidden=true;releaseGpu(gpu);gpu.width=1;el('renderer').textContent='';
    positions=[];canvas.getContext('2d').clearRect(0,0,canvas.width,canvas.height);
  }
}
function setFrame(next) {
  editedView();
  const before=frames[index]?.snapshot, forward=next===index+1;
  if(!forward){trends.clear();for(let i=Math.max(0,next-59);i<next;i++)trends.accept(frames[i].snapshot);}
  if(!forward)timeline.clear();observe(frames[next].snapshot);index=next;render();
  if(!forward || !before) return;
  const after=frames[index].snapshot;
  animate(before,after);
}
function animate(before,after) {
  if(regionView?.members)return;
  playCues(before,after);
  if(matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const changed=new Set(transitions(before,after).map(e=>e.id));
  if(!changed.size) return;
  const links=el('flows').checked?observedFlows(before,after,scene):newLinks(before,after), start=performance.now();
  const choose=el('priority').checked?significantEvent:focusEvent;
  const id=el('follow').checked && world.hidden && !tourFrame && !drag && choose(before,after,scene);
  const box=canvas.getBoundingClientRect(), origin={...camera};
  const destination=id && targetCamera(scene,id,box.width,box.height,Math.max(1.6,camera.zoom));
  function tick(now) {
    const pulse=Math.max(0,1-(now-start)/800);
    if(destination && el('follow').checked)camera=easeCamera(origin,destination,1-pulse);
    draw({changed,newLinks:links,pulse});
    if(pulse>0) animation=requestAnimationFrame(tick);
  }
  animation=requestAnimationFrame(tick);
}
function paletteControls() {
  const root=el('stateColors'); root.replaceChildren();
  const states=new Set(frames.flatMap(f=>f.snapshot.graph.nodes.map(n=>n.state).filter(Boolean)));
  for(const state of [...states].slice(0,24)) {
    const label=document.createElement('label'), input=document.createElement('input');input.type='color';
    const fill=color({state});input.value=/^#[\da-f]{6}$/i.test(fill)?fill:'#77d9ff';
    input.oninput=()=>{preset.experience.palette={...preset.experience.palette,[state]:input.value};paintVersion++;draw();};
    label.append(input,document.createTextNode(state)); root.append(label);
  }
  if(states.size>24) root.append('First 24 states shown.');
}
function ruleControls(){
  const root=el('rules');root.replaceChildren();
  for(const [index,rule] of (preset.materials??[]).entries()){
    const remove=document.createElement('button');remove.type='button';
    remove.textContent=`Remove · ${rule.kind??'any kind'} / ${rule.state??'any state'} · ${rule.scale}× · ${rule.color}`;
    remove.onclick=()=>{
      preset.materials.splice(index,1);
      if(!preset.materials.length)delete preset.materials;
      ruleControls();render();el('addRule').focus();status('Rule removed.');
    };
    root.append(remove);
  }
}
el('addRule').onclick=()=>{
  const kind=el('ruleKind').value.trim(), state=el('ruleState').value.trim();
  const rule={...(kind && {kind}),...(state && {state}),color:el('ruleColor').value,scale:el('ruleScale').valueAsNumber};
  try{preset.materials=parseMaterials([...(preset.materials??[]),rule]);}
  catch{status('Enter a kind or state and a scale from 0.5 to 2. Maximum 32 rules.');return;}
  ruleControls();render();status('Rule added. First matching rule wins.');
};
el('gpuEnabled').onchange=()=>{if(!el('gpuEnabled').checked)releaseGpu(gpu);draw();};
gpu.addEventListener('webglcontextlost',event=>{event.preventDefault();draw();});
gpu.addEventListener('webglcontextrestored',()=>draw());
el('depth').onchange=()=>{interrupt();endCameraDrag();if(!el('depth').checked)releaseWorld(world);draw();};
world.addEventListener('webglcontextlost',event=>{event.preventDefault();draw();});
world.addEventListener('webglcontextrestored',()=>draw());
function interrupt(){stopTour();cancelAnimationFrame(animation);el('follow').checked=false;}
function setPreset(next) {
  stopTour();
  preset=next; el('name').value=next.name;
  for(const key of controls) el(key).value=next.experience[key]??'group';
  ruleControls();paletteControls();fit();render();
}
function dropData() {
  editedView();
  cameraB.reset();el('secondDepth').checked=false;syncSecondControls();
  timeline.clear();fadeNext=false;
  trends.clear();landmarks=[];el('landmarkName').value='';el('landmarkRegion').value='';el('landmarks').replaceChildren();
  sharing.end();
  stopTour();
  loadId++;stop();frames=[];index=0;selected='';drag=undefined;el('search').value='';fit();paletteControls();render();
}
function clear() {
  liveGap=false;
  events?.close();events=undefined;dropData();status('Graph cleared.');
  el('connect').textContent='Connect live';el('connection').textContent=liveKey?'Disconnected':'';
}
el('connect').hidden=!liveKey;
el('connect').onclick=()=>{
  if(events){clear();return;}
  if(!liveKey)return;
  clear();
  const stream=new EventSource(`/events/${liveKey}`);events=stream;
  el('connect').textContent='Disconnect';el('connection').textContent='Connecting…';
  status('Waiting for a local snapshot.');
  stream.addEventListener('snapshot',event=>{
    if(events!==stream)return;
    try {
      const next=admit(JSON.parse(event.data));
      const before=frames[0]?.snapshot;
      if(next.aperture.stale)throw Error();
      const same=before && before.source===next.source && before.aperture.id===next.aperture.id &&
        before.aperture.scope===next.aperture.scope && before.aperture.generation===next.aperture.generation;
      if(same && next.revision<=before.revision)throw Error();
      if(!same) dropData();
      frames=[{at:Date.now(),snapshot:next}];observe(next);paletteControls();render();
      if(same)animate(before,next);
      el('connection').textContent='Connected';status(`${liveGap?'History gap · ':''}Local observation · ${new Date().toLocaleTimeString()}`);
    }catch{clear();status('Invalid observation. Reconnect to refresh.');}
  });
  stream.addEventListener('gap',()=>{
    if(events!==stream)return;
    liveGap=true;dropData();status('History gap. Waiting for the current snapshot.');
  });
  stream.addEventListener('clear',()=>{
    if(events!==stream)return;
    dropData();el('connection').textContent='Waiting';status('Source unavailable. Previous data cleared.');
  });
  stream.onerror=()=>{
    if(events!==stream)return;
    if(stream.readyState===EventSource.CLOSED)clear();
    else {dropData();el('connection').textContent='Reconnecting…';}
    status('Connection lost. Previous data cleared.');
  };
};
el('compare').onchange=()=>{stopTour();fit();render();};
el('detailLevel').onchange=()=>{regionView=undefined;selected='';interrupt();fit();render();};
el('enterRegion').onclick=()=>{
  if(!regionView?.members?.has(selected))return;
  regionView.entered=selected;selected='';interrupt();el('search').value='';render();
};
el('leaveRegion').onclick=()=>{regionView=undefined;selected='';interrupt();fit();render();};
el('locate').onclick=()=>{
  if(!selected || !scene)return;
  interrupt();const {width,height}=canvas.getBoundingClientRect();
  if(world.hidden)camera=targetCamera(scene,selected,width,height,camera.zoom)??camera;
  else{
    const m=projectWorld(scene,width,height,{x:0,y:0,zoom:1},orientation,environment(),anchors).find(m=>m.node.id===selected);
    if(m){camera.x=(width/2-m.x)*camera.zoom;camera.y=(height/2-m.y)*camera.zoom;}
  }
  draw();
};
secondary.onpointerdown=e=>{
  ignoreClick=false;if(secondWorld.hidden)return;
  secondary.setPointerCapture(e.pointerId);secondDrag={id:e.pointerId,x:e.clientX,y:e.clientY};
};
secondary.onpointermove=e=>{
  if(secondDrag?.id!==e.pointerId)return;
  editedView();
  const dx=e.clientX-secondDrag.x,dy=e.clientY-secondDrag.y;
  if(!ignoreClick&&Math.hypot(dx,dy)<4)return;
  ignoreClick=true;secondDrag.x=e.clientX;secondDrag.y=e.clientY;
  cameraB.move(dx,dy,e.shiftKey);drawSecond();
};
secondary.onpointerup=secondary.onpointercancel=e=>{if(secondDrag?.id===e.pointerId){secondDrag=undefined;drawSecond();}};
secondary.onclick=e=>{
  if(ignoreClick){ignoreClick=false;return;}
  const box=secondary.getBoundingClientRect();
  secondaryPick??=pickIndex(secondPositions,secondWorld.hidden&&secondStyle==='tiles');
  selected=secondaryPick(e.clientX-box.left,e.clientY-box.top)?.node.id??'';
  inspect();draw();
};
async function open(read,label) {
  clear();const id=loadId;
  try {
    const text=await read(); if(loadId!==id) return;
    const next=readDocument(text); if(!next.length) throw Error();
    frames=next;observe(frames[0].snapshot);paletteControls();render();status(label);
  }catch{if(loadId===id){clear();status('Could not load graph. Check format, revisions, scope and 10 MiB limit.');}}
}
function fileHandler(id,action) {
  el(id).onchange=e=>{const file=e.target.files[0];e.target.value='';if(file) action(file);};
}
fileHandler('open',file=>open(()=>{if(file.size>10*1024*1024)throw Error();return file.text();},`Local · ${file.name}`));
let visitSnapshot, visitRequest=0, visits=[], partial=false;
const visitCounts=new Map();
const visitSelect=el('visit'), visitLayer=el('visitEdge');
function resetVisits(snapshot){
  visitRequest++;visitSnapshot=snapshot;visits=[];partial=false;
  visitCounts.clear();
  visitSelect.replaceChildren();el('visitInfo').textContent='';
  el('visitPanel').hidden=visitLayer.hidden=true;visitLayer.width=1;
}
function drawVisit(){
  const i=visitSelect.selectedIndex, v=visits[i];
  if(!v)return;
  const a=positions.find(m=>m.node.id===v.source), b=positions.find(m=>m.node.id===v.target);
  visitLayer.hidden=!!regionView?.members || !a || !b;
  const parents=v.missingPredecessors
    ? `Unknown gap: some predecessors are missing. Known predecessors: ${v.predecessors.join(', ') || 'none listed'}.`
    : `Predecessors: ${v.predecessors.join(', ') || 'none'}.`;
  const info=(partial?'Partial traversal · evidence incomplete. ':'')+
    `${i+1} of ${visits.length} · ${v.id} · ${v.source} → ${v.target} · ${v.kind} · `+
    (v.edgeIndex===undefined?'':`edge index ${v.edgeIndex} · `)+`${v.basis} · ${v.phase}. `+
    parents+(visitLayer.hidden?' Edge outside current detail view.':'');
  if(el('visitInfo').textContent!==info)el('visitInfo').textContent=info;
  if(visitLayer.hidden)return;
  const c=overlay('visitEdge').getContext('2d');
  const dx=b.x-a.x,dy=b.y-a.y,x=(a.x+b.x)/2,y=(a.y+b.y)/2;
  c.beginPath();c.moveTo(a.x,a.y);
  if(v.source===v.target)c.bezierCurveTo(a.x-38,a.y-46,a.x+38,a.y-46,a.x,a.y);
  else if(!world.hidden || preset.experience.style==='tiles')c.lineTo(b.x,b.y);
  else if(preset.experience.style==='stars')c.quadraticCurveTo(x+dy*.16,y-dx*.16,b.x,b.y);
  else c.bezierCurveTo(x,a.y,x,b.y,b.x,b.y);
  c.moveTo(b.x+b.r+5,b.y);c.arc(b.x,b.y,b.r+5,0,Math.PI*2);
  c.strokeStyle='#10131c';c.lineWidth=7;c.stroke();
  c.strokeStyle='#ffda61';c.lineWidth=3;c.stroke();
}
function chooseVisit(i){
  visitSelect.selectedIndex=i;
  el('prevVisit').disabled=i<=0;el('nextVisit').disabled=i>=visits.length-1;
  drawVisit();
}
visitSelect.onchange=()=>chooseVisit(visitSelect.selectedIndex);
el('prevVisit').onclick=()=>chooseVisit(visitSelect.selectedIndex-1);
el('nextVisit').onclick=()=>chooseVisit(visitSelect.selectedIndex+1);
el('clearVisits').onclick=()=>{resetVisits(visitSnapshot);inspect();el('bindTraversal').focus();status('Traversal cleared.');};
fileHandler('bindTraversal',async file=>{
  stop();resetVisits(frames[index]?.snapshot);inspect();
  const request=visitRequest;
  try{
    if(!visitSnapshot || file.size>10*1024*1024)throw Error();
    const text=await file.text();
    if(request!==visitRequest)return;
    const bound=bindTraversal(visitSnapshot,parseUniqueJson(text));
    visits=bound.visits;partial=!bound.complete;
    if(!visits.length){status(partial?'Partial traversal: no visits supplied. Evidence incomplete.':'Traversal contains no visits.');return;}
    for(const v of visits){
      visitSelect.add(new Option(`${v.id} · ${v.basis} · ${v.phase}`+(v.missingPredecessors?' · unknown gap':'')));
      for(const id of new Set([v.source,v.target])){
        const row=visitCounts.get(id)??{count:0,gaps:0};
        row.count++;
        if(v.missingPredecessors)row.gaps++;
        visitCounts.set(id,row);
      }
    }
    inspect();
    el('visitPanel').hidden=false;chooseVisit(0);visitSelect.focus();
    status('Traversal bound to this frame. File order does not imply causality.');
  }catch{
    if(request===visitRequest){resetVisits(visitSnapshot);inspect();status('Traversal rejected. Check format, snapshot identity, edges and visit references.');}
  }
});
fileHandler('bindCounts',async file=>{
  const base=frames[0];if(events || frames.length!==1)return;
  const id=++countsId;
  const current=()=>id===countsId && !events && frames[0]===base;
  try{
    if(file.size>1024*1024)throw Error();
    const text=await file.text();
    if(!current())return;
    const value=parseUniqueJson(text);
    const snapshot=bindWorkload(base.snapshot,value,new Set(['workload-counts/v1']));
    frames=[{...base,snapshot}];trends.clear();trends.accept(snapshot);render();status('Workload bound to the current snapshot.');
  }catch{if(current())status('Workload rejected. Check revision, visible IDs and counts.');}
});
el('sources').onchange=async event=>{
  const files=[...event.target.files];event.target.value='';if(!files.length)return;
  clear();const id=loadId;
  try{
    if(files.length<2 || files.length>8 || files.reduce((n,f)=>n+f.size,0)>10*1024*1024)throw Error();
    const inputs=await Promise.all(files.map(async f=>parseUniqueJson(await f.text())));
    if(id!==loadId)return;
    frames=[{at:0,snapshot:composeSources(inputs)}];trends.accept(frames[0].snapshot);paletteControls();render();status(`Composed ${files.length} local snapshots.`);
  }catch{if(id===loadId){clear();status('Choose 2–8 distinct fresh snapshots totalling at most 10 MiB and 10,000 nodes plus links.');}}
};
// Only the latest selection may report a result. Local edits cancel it immediately.
function restoreFile(input,label,maxKiB,parse,apply){
  fileHandler(input,async file=>{
    const id=++presetId,source=input==='importWorld'?binding():undefined;
    pendingRestore=label;
    restoreNotice('');
    function reject(reason){
      if(id!==presetId)return;
      pendingRestore='';
      restoreNotice(`${label} import skipped. ${reason}`);
    }
    const needGraph='Open a graph, then select the file again.';
    if(file.size>maxKiB*1024)return reject(`Choose a file of ${maxKiB} KiB or less.`);
    if((input==='importWorld' && !source) || (input==='importWorkspace' && !scene))return reject(needGraph);
    let text,next;
    try{text=await file.text();}
    catch{return reject('Could not read the file. Check file access and select it again.');}
    if(id!==presetId)return;
    if(input==='importWorld' && source!==binding())return reject('Graph changed. Open the original graph and select the file again.');
    if((input==='importView'||input==='importWorkspace') && !scene)return reject(needGraph);
    try{next=parse(text);}
    catch{return reject(`Choose a valid ${label.toLowerCase()} JSON export from Studio.`);}
    pendingRestore='';
    try{apply(next,source);}
    catch{if(id===presetId)restoreNotice(`${label} restore failed. Check the current view before retrying.`);}
  });
}
restoreFile('importPreset','Preset',1024,parsePreset,next=>{
  setPreset(next);status('Preset imported.');
});
function download(name,type,text) {
  let url;
  try{
    const a=document.createElement('a');a.download=name;
    url=URL.createObjectURL(new Blob([text],{type}));
    a.href=url;a.click();
  }catch{
    status(`Could not request ${name}. Check browser download settings and retry.`);
    return;
  }finally{
    if(url)setTimeout(()=>URL.revokeObjectURL(url),1000);
  }
  status(`Download requested: ${name}. Check your browser’s downloads to confirm.`);
}
function fittedSize(){
  const {width,height}=canvas.getBoundingClientRect();
  const scale=Math.min(width/scene.width,height/scene.height);
  return {w:scene.width*scale,h:scene.height*scale};
}
function frameCamera(){
  const {w,h}=scene?fittedSize():{w:1,h:1};
  return {zoom:camera.zoom,panX:camera.x/w,panY:camera.y/h,yaw:orientation.yaw%(2*Math.PI),pitch:orientation.pitch};
}
function currentView(){
  return parseWorldView({schema:'org.ozma.world-view/1',revision:1,required:[...caps],camera:frameCamera(),environment:environment()},caps);
}
function recall(view){
  interrupt();drag=undefined;
  for(const [key,value] of Object.entries(view.environment))el(key).value=String(value);
  orientation={yaw:view.camera.yaw,pitch:view.camera.pitch};camera={zoom:view.camera.zoom,x:0,y:0};render();
  const {w,h}=fittedSize();camera.x=view.camera.panX*w;camera.y=view.camera.panY*h;draw();
}
function button(parent,text,action){
  const b=document.createElement('button');b.type='button';b.textContent=text;b.onclick=action;el(parent).append(b);
}
function worldEdited(message){status(`${message} Export a workspace or world to keep this change.`);}
function finishRemoval(event,field,message){
  const restore=event.detail===0 && document.activeElement===event.currentTarget;
  authoring();render();worldEdited(message);
  if(restore && document.activeElement===document.body){
    el(field).focus({preventScroll:true});
    el(field).scrollIntoView({block:'center',inline:'nearest'});
  }
}
function authoring(){
  // Re-pinning can replace the dragged placement without changing its node ID.
  if(drag?.pin && !landmarks.includes(drag.pin))drag=undefined;
  for(const id of ['scenes','landmarks','conditions'])el(id).replaceChildren();
  for(const cut of cuts)button('scenes',cut.name,()=>{
    if(!scene)return;
    preset.experience.layout=cut.layout;el('layout').value=cut.layout;el('compare').value=cut.comparison??'';
    fadeNext=el('transition').value==='fade'&&!matchMedia('(prefers-reduced-motion: reduce)').matches;
    if(fadeNext)el('viewport').animate([{opacity:0},{opacity:1}],{duration:350});
    el('depth').checked=cut.depth;recall(cut.view);status(`Scene: ${cut.name}`);
  });
  for(const l of landmarks){
    button('landmarks',l.name,()=>{
      if(l.binding!==binding() || !scene?.marks.some(m=>m.node.id===l.id)){status('Landmark is outside this view.');return;}
      selected=l.id;el('depth').checked=true;render();el('locate').click();
    });
    button('landmarks',`Remove ${l.name}`,event=>{
      landmarks=landmarks.filter(x=>x!==l);finishRemoval(event,'landmarkName','Landmark removed.');
    });
  }
  for(const rule of conditions)button('conditions',`Remove · ${rule.metric} ≥ ${rule.threshold} · ${rule.color} · ${rule.scale}×`,event=>{
    conditions=conditions.filter(x=>x!==rule);finishRemoval(event,'threshold','Condition removed.');
  });
}
el('addCondition').onclick=()=>{
  try{conditions=parseBehaviors([...conditions,{metric:el('metric').value,threshold:el('threshold').valueAsNumber,
    color:el('conditionColor').value,scale:el('conditionScale').valueAsNumber}]);}
  catch{status('Check the threshold and scale. Maximum 16 conditions.');return;}
  authoring();render();status('Condition added. First matching condition wins.');
};
el('saveScene').onclick=()=>{
  const name=el('sceneName').value.trim();
  if(!scene || !name || name.length>80 || cuts.length>=12 || cuts.some(c=>c.name===name)){status('Use a unique name of 1–80 characters. Maximum 12 scenes.');return;}
  try{cuts.push({name,view:currentView(),layout:el('layout').value,comparison:el('compare').value||null,depth:el('depth').checked});}
  catch{status('Fit the camera before adding a scene.');return;}
  authoring();el('sceneName').value='';
  status('Scene added. Export a workspace or world to keep it before reloading.');
};
el('clearScenes').onclick=()=>{
  const changed=cuts.length;
  cuts=[];authoring();
  if(changed)worldEdited('Scenes cleared.');
};
el('pin').onclick=()=>{
  const name=el('landmarkName').value.trim();
  const [x,y,z]=['anchorX','anchorY','anchorZ'].map(id=>el(id).valueAsNumber);
  if(!selected || !name || name.length>80 || landmarks.length>=64 || landmarks.some(l=>l.name===name) ||
    selected.length>4096 || binding().length>4096 || ![x,y,z].every(v=>Number.isFinite(v)&&Math.abs(v)<=1)){
    status('Choose a unique name and coordinates from −1 to 1. Maximum 64 landmarks.');return;
  }
  landmarks=landmarks.filter(l=>l.id!==selected);landmarks.push({name,region:el('landmarkRegion').value.trim(),id:selected,binding:binding(),x,y,z});
  el('landmarkName').value='';el('depth').checked=true;authoring();render();el('locate').click();
  worldEdited('Landmark pinned.');
};
const worldCaps=new Set(worldRequirements);
el('exportWorld').onclick=()=>{
  if(landmarks.length&&!confirm('Export landmark names, region names, record IDs and source scope?'))return status('World export cancelled.');
  try{
    const doc=parseAuthoredWorld({schema:'org.ozma.authored-world/1',revision:1,required:[...worldCaps],landmarks,materials:conditions,scenes:cuts},worldCaps);
    download('authored-world.json','application/json',JSON.stringify(doc));
  }catch{status('Could not prepare the world. Check the world limits.');}
};
restoreFile('importWorld','World',1200,text=>parseAuthoredWorld(parseUniqueJson(text),worldCaps),(doc,source)=>{
    const matching=doc.landmarks.filter(l=>l.binding===source);
    const skipped=doc.landmarks.length-matching.length;
    const summary=`${skipped} of ${doc.landmarks.length}`;
    if(skipped && !confirm(`Landmarks outside this graph: ${summary}. Continuing replaces your landmarks, materials and scenes. Skipped landmarks will be absent from this restore and the next export. Continue anyway? Cancel to keep your current world.`)){
      status('World import cancelled.');
      restoreNotice('Open the original graph with the same scope and generation, then select the file again.');
      return;
    }
    interrupt();drag=undefined;landmarks=matching;conditions=doc.materials;cuts=doc.scenes;
    authoring();render();
    if(skipped){
      status('World partially restored.');
      restoreNotice(`Landmarks skipped: ${summary}. Keep the original file to restore them on the matching graph.`);
    }else status(`World restored · ${landmarks.length} matching landmarks.`);
});
el('exportView').onclick=()=>{
  try{download('world-view.json','application/json',JSON.stringify(currentView()));}
  catch{status('Could not prepare the view. Fit the camera and retry.');}
};
restoreFile('importView','World view',16,text=>parseWorldView(parseUniqueJson(text),caps),next=>{
    recall(next);status('World view restored.');
});
function updateTourAvailability(){el('playTour').disabled=!scene || shots.length<2;}
function stopTour(){
  cancelAnimationFrame(tourFrame);tourFrame=undefined;
  el('playTour').textContent='Play sequence';el('shotCount').textContent=`${shots.length} / 24`;
  updateTourAvailability();
}
el('captureShot').onclick=()=>{
  if(!scene){status('Open a graph first.');return;}
  try{shots=parseShots([...shots,{...frameCamera(),seconds:el('seconds').valueAsNumber}]);stopTour();}
  catch{status('Use 0.5–30 seconds and at most 24 camera positions.');return;}
  status('Position captured. Export a workspace to keep the sequence.');
};
el('clearTour').onclick=()=>{
  const changed=shots.length;
  shots=[];stopTour();
  if(changed)status('Sequence cleared. Export a workspace to keep this change.');
};
const reducedMotion=matchMedia('(prefers-reduced-motion: reduce)');
const motionNotice='Camera motion is disabled by reduced motion preferences.';
reducedMotion.addEventListener('change',()=>{
  if(reducedMotion.matches && tourFrame){stopTour();status(motionNotice);}
});
el('playTour').onclick=()=>{
  if(tourFrame){stopTour();return;}
  if(!scene || shots.length<2)return;
  if(reducedMotion.matches){status(motionNotice);return;}
  interrupt();
  const start=performance.now(), duration=shots.slice(0,-1).reduce((n,s)=>n+s.seconds,0);
  el('playTour').textContent='Stop sequence';
  function move(now){
    const t=(now-start)/1000,c=shotAt(shots,t),{w,h}=fittedSize();
    camera={zoom:c.zoom,x:c.panX*w,y:c.panY*h};orientation={yaw:c.yaw,pitch:c.pitch};
    if((preset.experience.layout==='spatial' && world.hidden) || el('detailLevel').value==='auto')render();else draw();
    if(t<duration)tourFrame=requestAnimationFrame(move);else stopTour();
  }
  tourFrame=requestAnimationFrame(move);
};
el('exportWorkspace').onclick=()=>{
  if(landmarks.length && !confirm('Include landmark names, region names, record IDs and source scope in the workspace?'))return status('Workspace export cancelled.');
  try{
    const text=serializeWorkspace({schema:'ozma.workspace/v1',preset,comparison:el('compare').value||null,
      ...(comparison&&el('secondDepth').checked?{comparisonCamera:{...cameraB.angle,zoom:cameraB.camera.zoom,panX:cameraB.camera.x/Math.max(1,secondary.clientWidth),panY:cameraB.camera.y/Math.max(1,secondary.clientHeight)}}:{}),
      timeline:{enabled:el('pulseEnabled').checked,duration:el('pulseDuration').valueAsNumber,color:el('pulseColor').value},
      camera:frameCamera(),environment:environment(),...(shots.length?{shots}:{}),...(landmarks.length?{landmarks}:{}),
      ...(cuts.length?{scenes:cuts}:{}),...(conditions.length?{behaviors:conditions}:{})});
    download('workspace.json','application/json',text);
  }catch{status('Could not prepare the workspace. Check the preset name and fit the camera.');}
};
restoreFile('importWorkspace','Workspace',1200,parseWorkspace,next=>{
    const source=binding(),pins=next.landmarks??[];
    const matching=pins.filter(l=>l.binding===source);
    const skipped=pins.length-matching.length;
    const summary=`${skipped} of ${pins.length}`;
    if(skipped && !confirm(`Landmarks outside this graph: ${summary}. Continuing replaces your workspace, including landmarks, scenes, conditions and sequence. Any of these missing from the file will be cleared. Skipped landmarks will be absent from this restore and the next export. Continue anyway? Cancel to keep your current workspace.`)){
      status('Workspace import cancelled.');
      restoreNotice('Open the original graph with the same scope and generation, then select the file again.');
      return;
    }
    interrupt();drag=undefined;el('compare').value=next.comparison??'';
    el('pulseEnabled').checked=next.timeline?.enabled??false;el('pulseDuration').value=next.timeline?.duration??900;el('pulseColor').value=next.timeline?.color??'#81efcf';
    for(const [key,value] of Object.entries(next.environment??{background:'#050c17',light:1,haze:0}))el(key).value=String(value);
    landmarks=matching;cuts=next.scenes??[];conditions=next.behaviors??[];authoring();
    shots=next.shots??[];setPreset(next.preset);
    cameraB.reset();el('secondOrbit').checked=false;el('secondDepth').checked=!!next.comparisonCamera;
    if(next.comparisonCamera){
      const b=next.comparisonCamera;Object.assign(cameraB.angle,{yaw:b.yaw,pitch:b.pitch});
      Object.assign(cameraB.camera,{zoom:b.zoom,x:b.panX*secondary.clientWidth,y:b.panY*secondary.clientHeight});
    }
    setSecondMode();
    const {w,h}=fittedSize(),c=next.camera;
    camera={zoom:c.zoom,x:c.panX*w,y:c.panY*h};orientation={yaw:c.yaw,pitch:c.pitch};
    render();
    if(skipped){
      status('Workspace partially restored.');
      restoreNotice(`Landmarks skipped: ${summary}. Keep the original file to restore them on the matching graph.`);
    }else status('Workspace restored.');
});
el('exportPreset').onclick=()=>{
  try{download('experience.json','application/json',serializePreset(preset));}
  catch{status('Could not prepare the preset. Check its name and colors.');}
};
el('exportSvg').onclick=()=>{
  if(!scene)return;
  try{download('scene.svg','image/svg+xml',renderSvg(scene,preset.experience,overrides));}
  catch{status('Could not prepare the SVG. Check the current scene and retry.');}
};
el('example').onclick=()=>open(async()=> (await fetch('../examples/observatory.json')).text(),'Example · Observatory');
el('clear').onclick=clear;
el('reset').onclick=()=>{editedView();setPreset(structuredClone(defaults));status('Preset reset.');};
el('name').oninput=e=>{preset.name=e.target.value;};
for(const key of controls) el(key).onchange=e=>{stopTour();preset.experience[key]=e.target.value;fit();render();};
el('search').oninput=()=>{inspect();draw();};
el('play').onclick=()=>{
  if(timer){stop();return;}
  if(index===frames.length-1)setFrame(0);
  el('play').textContent='Pause';
  timer=setInterval(()=>{if(index===frames.length-1)stop();else setFrame(index+1);},1000);
};
el('scrub').oninput=e=>{stop();setFrame(e.target.valueAsNumber);};
document.addEventListener('visibilitychange',()=>{if(document.hidden){stopTour();if(events)clear();else stop();}});
window.addEventListener('pagehide',()=>{if(events)clear();});
el('fit').onclick=()=>{interrupt();fit();render();};
for(const [key,factor] of [['zoomIn',1.4],['zoomOut',1/1.4]]) el(key).onclick=()=>{
  interrupt();camera.zoom=Math.min(100,Math.max(1,camera.zoom*factor));
  if(el('detailLevel').value==='auto')render();else draw();
};
canvas.onpointerdown=e=>{
  if(drag)return;
  interrupt();canvas.setPointerCapture(e.pointerId);drag={id:e.pointerId,x:e.clientX,y:e.clientY,origin:{...camera},angle:{...orientation}};
  const box=canvas.getBoundingClientRect();
  if(!world.hidden&&el('dragPin').checked&&anchors.has(selected)&&pickIndex(positions)(e.clientX-box.left,e.clientY-box.top)?.node.id===selected){
    drag.pin=anchors.get(selected);drag.start={...drag.pin};
  }
};
canvas.onpointermove=e=>{
  if(drag?.id!==e.pointerId)return;
  editedView();
  const dx=e.clientX-drag.x,dy=e.clientY-drag.y;
  if(drag.pin){
    const {width,height}=canvas.getBoundingClientRect();if(!width||!height)return;
    const p=dragAnchor(drag.start,dx,dy,width,height,drag.origin.zoom,drag.angle);
    drag.fields??=['X','Y','Z'].map(axis=>el('anchor'+axis).value);
    Object.assign(drag.pin,p);for(const axis of ['x','y','z'])el('anchor'+axis.toUpperCase()).value=p[axis].toFixed(4);
    draw();return;
  }
  if((!world.hidden || preset.experience.layout==='spatial')&&!e.shiftKey){orientation={yaw:drag.angle.yaw+dx*.01,pitch:Math.min(1.56,Math.max(-1.56,drag.angle.pitch-dy*.01))};if(world.hidden)render();else draw();}
  else{camera.x=drag.origin.x+dx;camera.y=drag.origin.y+dy;draw();}
};
canvas.onpointercancel=canvas.onlostpointercapture=e=>{
  if(drag?.id!==e.pointerId)return;
  if(drag.fields){
    // Roll back the preview without overwriting later edits to the coordinate fields.
    for(const [i,axis] of ['x','y','z'].entries()){
      const field=el('anchor'+axis.toUpperCase());
      if(field.value===drag.pin[axis].toFixed(4))field.value=drag.fields[i];
    }
    Object.assign(drag.pin,drag.start);draw();
  }
  drag=undefined;
};
canvas.onpointerup=e=>{
  if(drag?.id!==e.pointerId)return;
  if(drag.pin && ['x','y','z'].some(axis=>drag.pin[axis]!==drag.start[axis]))worldEdited('Landmark moved.');
  if(Math.hypot(drag.x-e.clientX,drag.y-e.clientY)<5){
    const box=canvas.getBoundingClientRect();
    primaryPick??=pickIndex(positions,world.hidden && preset.experience.style==='tiles');
    selected=primaryPick(e.clientX-box.left,e.clientY-box.top)?.node.id??'';
    inspect();draw();
  }
  drag=undefined;
};
new ResizeObserver(()=>draw()).observe(canvas);
new ResizeObserver(()=>{if(comparison)drawSecond();}).observe(secondary);
setSecondMode();
setPreset(preset);
if(liveKey)clear();else el('example').click();
