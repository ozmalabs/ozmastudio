import { parsePreset, serializePreset, type Preset } from './preset.js';
import type { Experience } from './experience.js';
import { compose } from './experience.js';
import { parseShots, type Shot } from './choreography.js';
import {parseEnvironment,type Environment} from './world.js';
import {parseBehaviors,type Behavior} from './behaviors.js';

type Camera={zoom:number;panX:number;panY:number;yaw:number;pitch:number};
export type WorldView={schema:'org.ozma.world-view/1';revision:1;required:['camera/v1','environment/v1'];camera:Camera;environment:Environment};
type SceneCut={name:string;view:WorldView;layout:Experience['layout'];comparison:Experience['layout']|null;depth:boolean};
type Landmark={name:string;region:string;id:string;binding:string;x:number;y:number;z:number};

/** Pan offsets use fractions of the fitted scene, independent of screen size. */
export type Workspace = {
  schema: 'ozma.workspace/v1';
  preset: Preset;
  comparison: Experience['layout'] | null;
  shots?: Shot[];
  environment?: Environment;
  camera:Camera;
  scenes?:SceneCut[];
  landmarks?:Landmark[];
  behaviors?:Behavior[];
};

function exact(value:unknown, keys:string[]):void {
  if (!value || typeof value!=='object' || Array.isArray(value) ||
      Object.keys(value).length!==keys.length || keys.some(key=>!Object.hasOwn(value,key))) {
    throw new Error('Invalid workspace fields');
  }
}

function checkCamera(c:Camera){
  exact(c,['zoom','panX','panY','yaw','pitch']);
  if (!Object.values(c).every(Number.isFinite) || c.zoom<1 || c.zoom>100 ||
      Math.abs(c.panX)>100 || Math.abs(c.panY)>100 || Math.abs(c.yaw)>2*Math.PI || Math.abs(c.pitch)>1.56) throw Error('Invalid camera');
}
export function parseWorldView(raw:unknown,capabilities:ReadonlySet<string>):WorldView{
  exact(raw,['schema','revision','required','camera','environment']);
  const v=raw as WorldView;
  if(v.schema!=='org.ozma.world-view/1'||v.revision!==1||!Array.isArray(v.required)||v.required.length!==2||
    !v.required.includes('camera/v1')||!v.required.includes('environment/v1')||!v.required.every(x=>capabilities.has(x)))throw Error('Unsupported world view');
  checkCamera(v.camera);
  if(!v.environment)throw Error('Missing environment');
  return {...v,required:['camera/v1','environment/v1'],camera:{...v.camera},environment:parseEnvironment(v.environment)};
}
function named(items:{name:string}[],max:number){
  if(!Array.isArray(items)||items.length>max||items.some(s=>typeof s?.name!=='string'||!s.name.trim()||s.name.length>80)||new Set(items.map(s=>s.name)).size!==items.length)throw Error('Invalid names');
}
export function parseWorkspace(text:string):Workspace {
  if (typeof text!=='string' || text.length>300*1024) throw new Error('Invalid workspace size');
  const value=JSON.parse(text) as Workspace;
  const hasShots=value!=null && Object.hasOwn(value,'shots');
  const hasEnvironment=value!=null && Object.hasOwn(value,'environment');
  const optional=['shots','environment','scenes','landmarks','behaviors'].filter(k=>value && Object.hasOwn(value,k));
  exact(value,['schema','preset','comparison','camera',...optional]);
  if(value.behaviors!==undefined)value.behaviors=parseBehaviors(value.behaviors);
  if(value.landmarks!==undefined){
    named(value.landmarks,64);
    for(const l of value.landmarks){
      exact(l,['name','region','binding','id','x','y','z']);
      if(typeof l.region!=='string'||l.region.length>80)throw Error('Invalid region');
      if(![l.id,l.binding].every(x=>typeof x==='string' && x.length>0 && x.length<=4096)||![l.x,l.y,l.z].every(n=>Number.isFinite(n)&&Math.abs(n)<=1))throw Error('Invalid landmark');
    }
  }
  if(hasEnvironment)value.environment=parseEnvironment(value.environment);
  if(hasShots)value.shots=parseShots(value.shots);
  if (value.schema!=='ozma.workspace/v1') throw new Error('Unsupported workspace schema');
  value.preset=parsePreset(JSON.stringify(value.preset));
  if (value.comparison!==null) compose({nodes:[],edges:[]},
    {...value.preset.experience,layout:value.comparison},{width:1,height:1});
  checkCamera(value.camera);
  if(value.scenes!==undefined){
    named(value.scenes,12);
    for(const cut of value.scenes){
      exact(cut,['name','view','layout','comparison','depth']);
      if(typeof cut.depth!=='boolean'||!cut.layout)throw Error('Invalid scene');
      for(const layout of [cut.layout,cut.comparison])if(layout!==null)compose({nodes:[],edges:[]},{...value.preset.experience,layout},{width:1,height:1});
      cut.view=parseWorldView(cut.view,new Set(['camera/v1','environment/v1']));
    }
  }
  return value;
}

export function serializeWorkspace(value:Workspace):string {
  serializePreset(value.preset);
  const text=JSON.stringify(value);
  parseWorkspace(text);
  return text;
}
