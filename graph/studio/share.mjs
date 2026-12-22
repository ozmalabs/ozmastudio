export function share(key,button,field,redraw,status){
  let viewer,interval,busy=false,expires,requesting=false;
  const headers={authorization:`Bearer ${key}`};
  const surface=document.createElement('canvas'),ctx=surface.getContext('2d');
  function end(){
    if(!viewer && !requesting)return;
    requesting=false;viewer=undefined;clearInterval(interval);clearTimeout(expires);
    field.hidden=true;field.value='';button.textContent='Display link';surface.width=1;
    void fetch('/display',{method:'DELETE',headers,keepalive:true}).catch(()=>{});
  }
  button.hidden=!key;
  button.onclick=async()=>{
    if(viewer || requesting){end();return;}
    if(!confirm('Share rendered graph pixels, including visible labels, with anyone who has this link for up to 10 minutes?'))return;
    requesting=true;
    try{
      const response=await fetch('/display',{method:'POST',headers});
      const token=await response.text();
      if(!requesting)return;
      if(!response.ok || !/^[a-f0-9]{64}$/.test(token))throw Error();
      viewer=token;requesting=false;field.hidden=false;field.value=new URL(`./receiver.html#${viewer}`,location.href).href;
      field.select();button.textContent='Revoke display';expires=setTimeout(end,600000);
      interval=setInterval(redraw,1000);redraw();
    }catch{end();status('Display unavailable.');}
  };
  window.addEventListener('pagehide',end);
  document.addEventListener('visibilitychange',()=>{if(document.hidden)end();});
  let last=-Infinity;
  function send(layers){
    if(!viewer || busy || performance.now()-last<400 || !layers.length)return;
    last=performance.now();busy=true;const token=viewer;
    const first=layers[0],scale=Math.min(1,1280/first.width,900/first.height);
    surface.width=Math.max(1,first.width*scale);surface.height=Math.max(1,first.height*scale);
    ctx.fillStyle='#050c17';ctx.fillRect(0,0,surface.width,surface.height);
    for(const layer of layers)ctx.drawImage(layer,0,0,surface.width,surface.height);
    surface.toBlob(async blob=>{
      try{
        if(token!==viewer)return;
        if(!blob || !(await fetch('/display',{method:'PUT',headers:{...headers,'x-display':token},body:blob,signal:AbortSignal.timeout(2500)})).ok)throw Error();
      }catch{if(viewer===token)end();}finally{busy=false;}
    },'image/jpeg',.82);
  }
  return {end,send};
}
