// A same-origin presentation window gets painted pixels only. No graph, key or URL is sent.
export function presentation(button,redraw,status){
  let child,surface;
  function close(){
    if(child && !child.closed)child.close();
    child=surface=undefined;button.textContent='Open display';
  }
  button.onclick=()=>{
    if(child && !child.closed){close();return;}
    child=window.open('','_blank','popup,width=1280,height=800');
    if(!child){status('Allow pop-ups to open a second display.');return;}
    child.opener=null;
    const doc=child.document;
    doc.title='Ozma Studio · Display';
    const css=doc.createElement('link');css.rel='stylesheet';css.href=new URL('./display.css',import.meta.url).href;
    doc.head.append(css);
    surface=doc.createElement('canvas');surface.setAttribute('aria-label','Studio presentation');doc.body.append(surface);
    child.addEventListener('resize',redraw);
    child.addEventListener('pagehide',()=>{child=surface=undefined;button.textContent='Open display';},{once:true});
    button.textContent='Close display';redraw();
  };
  window.addEventListener('pagehide',close);
  return (layers,label)=>{
    if(!child || child.closed || !surface)return;
    try{
      const w=child.innerWidth,h=child.innerHeight;
      if(surface.width!==w)surface.width=w;
      if(surface.height!==h)surface.height=h;
      const ctx=surface.getContext('2d');
      ctx.fillStyle='#050c17';ctx.fillRect(0,0,w,h);
      for(const layer of layers){
        if(!layer.width || !layer.height)continue;
        const scale=Math.min(w/layer.width,(h-42)/layer.height);
        if(scale<=0)continue;
        const width=layer.width*scale,height=layer.height*scale;
        ctx.drawImage(layer,(w-width)/2,(h-42-height)/2,width,height);
      }
      ctx.font='15px monospace';ctx.fillStyle='#b7f5ed';ctx.fillText(label,18,h-16,Math.max(1,w-36));
    }catch{close();}
  };
}
