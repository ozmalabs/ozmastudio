import {compose, cues, newLinks, paint, parsePreset, readDocument, renderSvg, serializePreset, transitions} from '../dist/index.js';

const el = id => document.getElementById(id);
const canvas = el('canvas');
const controls = ['layout','style','grouping'];
const defaults = {schema:'ozma.graph-preset/v1', name:'Observatory',experience:{
  schema:'ozma.experience/v1',layout:'orbit',style:'stars',grouping:'group',
  palette:{ready:'#65ecdf',active:'#80ffad',blocked:'#ff817d',closed:'#cda1ff',running:'#65ecdf',queued:'#ffbf64',failed:'#ff817d'}
}};
let preset = structuredClone(defaults);
let frames=[], index=0, timer, animation, scene, positions=[], selected='', matches, drag;
let camera={zoom:1,x:0,y:0}, orientation={yaw:0,pitch:0};
let loadId=0, presetId=0, activeCues, audio;
const sound=document.createElement('button');
sound.type='button'; sound.textContent='Sound off'; sound.setAttribute('aria-pressed','false');
el('play').after(sound);
const status = text => {el('status').textContent=text;};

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
  clearInterval(timer); timer=undefined; el('play').textContent='Play'; silence();
}
function fit() {camera={zoom:1,x:0,y:0};orientation={yaw:0,pitch:0};}
function color(node) {
  const palette=preset.experience.palette;
  return palette && Object.hasOwn(palette,node.state) ? palette[node.state] : '#77d9ff';
}
function draw(extra={}) {
  if(!scene) return;
  positions=paint(canvas,scene,{color,camera,selected,highlight:matches,style:preset.experience.style,...extra});
}
function inspect() {
  const node=scene?.marks.find(m=>m.node.id===selected)?.node;
  if(!node) selected='';
  el('inspector').textContent=node ? [node.label,node.kind,node.state,node.group,
    `${scene.links.filter(l=>l.edge.source===selected||l.edge.target===selected).length} links`].filter(Boolean).join(' · ') : 'Select a record to inspect it.';
  const query=el('search').value.trim().toLowerCase();
  const list=(scene?.marks??[]).filter(({node:n})=>[n.label,n.kind,n.group,n.state,n.id].join(' ').toLowerCase().includes(query));
  matches=query?new Set(list.map(m=>m.node.id)):undefined;
  const records=el('records'); records.replaceChildren();
  for(const {node:n} of list.slice(0,100)) {
    const button=document.createElement('button'); button.type='button';
    button.textContent=[n.label,n.state].filter(Boolean).join(' · '); button.setAttribute('aria-pressed',String(n.id===selected));
    button.onclick=()=>{selected=n.id;inspect();draw();records.querySelector('[aria-pressed=true]')?.focus({preventScroll:true});};
    records.append(button);
  }
  if(list.length>100) records.append(`Showing 100 of ${list.length}. Narrow the search.`);
}
function render() {
  cancelAnimationFrame(animation);
  const snapshot=frames[index]?.snapshot;
  scene=snapshot?compose(snapshot.graph,preset.experience,{width:1100,height:720},orientation):undefined;
  el('stats').textContent=scene?`${scene.marks.length} nodes · ${scene.links.length} links`:'No graph';
  el('source').textContent=snapshot?`${snapshot.source} · revision ${snapshot.revision}`:'No source';
  const ap=snapshot?.aperture;
  el('coverage').textContent=ap?`${ap.stale?'STALE · ':''}${ap.scope} · omitted: ${ap.omittedNodes??'?'} nodes / ${ap.omittedEdges??'?'} links`:'—';
  el('position').textContent=frames.length?`${index+1} / ${frames.length}`:'0 / 0';
  el('scrub').max=String(Math.max(0,frames.length-1)); el('scrub').value=String(index);
  el('play').disabled=el('scrub').disabled=frames.length<2;
  el('exportSvg').disabled=!scene;
  inspect();
  if(scene) draw(); else {positions=[];canvas.getContext('2d').clearRect(0,0,canvas.width,canvas.height);}
}
function setFrame(next) {
  const before=frames[index]?.snapshot, forward=next===index+1;
  index=next;render();
  if(!forward || !before) return;
  const after=frames[index].snapshot;
  playCues(before,after);
  if(matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const changed=new Set(transitions(before,after).map(e=>e.id));
  if(!changed.size) return;
  const links=newLinks(before,after), start=performance.now();
  function tick(now) {
    const pulse=Math.max(0,1-(now-start)/800);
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
    input.oninput=()=>{preset.experience.palette={...preset.experience.palette,[state]:input.value};draw();};
    label.append(input,document.createTextNode(state)); root.append(label);
  }
  if(states.size>24) root.append('First 24 states shown.');
}
function setPreset(next) {
  preset=next; el('name').value=next.name;
  for(const key of controls) el(key).value=next.experience[key]??'group';
  paletteControls();fit();render();
}
function clear() {
  loadId++;stop();frames=[];index=0;selected='';el('search').value='';fit();paletteControls();render();status('Graph cleared.');
}
async function open(read,label) {
  clear();const id=loadId;
  try {
    const text=await read(); if(loadId!==id) return;
    const next=readDocument(text); if(!next.length) throw Error();
    frames=next;paletteControls();render();status(label);
  }catch{if(loadId===id){clear();status('Could not load graph. Check format, revisions, scope and 10 MiB limit.');}}
}
function fileHandler(id,action) {
  el(id).onchange=e=>{const file=e.target.files[0];e.target.value='';if(file) action(file);};
}
fileHandler('open',file=>open(()=>{if(file.size>10*1024*1024)throw Error();return file.text();},`Local · ${file.name}`));
fileHandler('importPreset',async file=>{
  const id=++presetId;
  try {if(file.size>1024*1024)throw Error();const next=parsePreset(await file.text());if(id===presetId){setPreset(next);status('Preset imported.');}}
  catch{if(id===presetId)status('Invalid preset. Previous view retained.');}
});
function download(name,type,text) {
  const a=document.createElement('a');a.download=name;a.href=URL.createObjectURL(new Blob([text],{type}));a.click();
  setTimeout(()=>URL.revokeObjectURL(a.href),1000);
}
el('exportPreset').onclick=()=>{
  try{download('experience.json','application/json',serializePreset(preset));}
  catch{status('Check the preset name and colors before saving.');}
};
el('exportSvg').onclick=()=>{if(scene)download('scene.svg','image/svg+xml',renderSvg(scene,preset.experience));};
el('example').onclick=()=>open(async()=> (await fetch('../examples/observatory.json')).text(),'Example · Observatory');
el('clear').onclick=clear;
el('reset').onclick=()=>{presetId++;setPreset(structuredClone(defaults));status('Preset reset.');};
el('name').oninput=e=>{preset.name=e.target.value;};
for(const key of controls) el(key).onchange=e=>{preset.experience[key]=e.target.value;fit();render();};
el('search').oninput=()=>{inspect();draw();};
el('play').onclick=()=>{
  if(timer){stop();return;}
  if(index===frames.length-1)setFrame(0);
  el('play').textContent='Pause';
  timer=setInterval(()=>{if(index===frames.length-1)stop();else setFrame(index+1);},1000);
};
el('scrub').oninput=e=>{stop();setFrame(e.target.valueAsNumber);};
document.addEventListener('visibilitychange',()=>{if(document.hidden)stop();});
el('fit').onclick=()=>{fit();render();};
for(const [key,factor] of [['zoomIn',1.4],['zoomOut',1/1.4]]) el(key).onclick=()=>{
  camera.zoom=Math.min(100,Math.max(1,camera.zoom*factor));draw();
};
canvas.onpointerdown=e=>{canvas.setPointerCapture(e.pointerId);drag={x:e.clientX,y:e.clientY,origin:{...camera},angle:{...orientation}};};
canvas.onpointermove=e=>{
  if(!drag)return;
  const dx=e.clientX-drag.x,dy=e.clientY-drag.y;
  if(preset.experience.layout==='spatial'&&!e.shiftKey){orientation={yaw:drag.angle.yaw+dx*.01,pitch:Math.min(1.56,Math.max(-1.56,drag.angle.pitch-dy*.01))};render();}
  else{camera.x=drag.origin.x+dx;camera.y=drag.origin.y+dy;draw();}
};
canvas.onpointercancel=()=>drag=undefined;
canvas.onpointerup=e=>{
  if(drag && Math.hypot(drag.x-e.clientX,drag.y-e.clientY)<5){
    const box=canvas.getBoundingClientRect();
    selected=positions.findLast(m=>Math.hypot(m.x+box.left-e.clientX,m.y+box.top-e.clientY)<=Math.max(9,m.r))?.node.id??'';
    inspect();draw();
  }
  drag=undefined;
};
new ResizeObserver(()=>draw()).observe(canvas);
setPreset(preset);
el('example').click();
