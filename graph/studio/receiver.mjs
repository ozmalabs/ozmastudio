const key=location.hash.slice(1);history.replaceState(null,'',location.pathname);
const canvas=document.querySelector('canvas'),ctx=canvas.getContext('2d');
function draw(image){
  canvas.width=innerWidth;canvas.height=innerHeight;
  if(!image){ctx.fillStyle='#b7f5ed';ctx.font='18px monospace';ctx.fillText('Display unavailable',20,40);return;}
  const scale=Math.min(innerWidth/image.width,innerHeight/image.height);
  const w=image.width*scale,h=image.height*scale;
  ctx.drawImage(image,(innerWidth-w)/2,(innerHeight-h)/2,w,h);image.close();
}
async function refresh(){
  try{
    const response=await fetch('/display',{headers:{authorization:`Bearer ${key}`},signal:AbortSignal.timeout(2000)});
    if(response.status===403){draw();return;}
    draw(response.status===200?await createImageBitmap(await response.blob()):null);
  }catch{draw();}
  setTimeout(refresh,500);
}
draw();if(/^[a-f0-9]{64}$/.test(key))refresh();
