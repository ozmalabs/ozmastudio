import {randomBytes} from 'node:crypto';

/** One opt-in, memory-only display. The viewer capability cannot publish. */
export function displayRelay(now=Date.now){
  const owner=randomBytes(32).toString('hex');
  let viewer,expiry=0,image,updated=0;
  const reset=()=>{viewer=image=undefined;expiry=updated=0;};
  const timer=setInterval(()=>{
    if(now()>=expiry)reset();else if(now()-updated>4000)image=undefined;
  },1000);timer.unref();
  async function route(req,res){
    const key=req.headers.authorization;
    if(req.method==='GET' && viewer && key===`Bearer ${viewer}` && now()<expiry){
      if(!image || now()-updated>4000)return res.writeHead(204).end();
      return res.writeHead(200,{'Content-Type':'image/jpeg'}).end(image);
    }
    if(key!==`Bearer ${owner}` || !req.headers.origin)return res.writeHead(403).end();
    if(req.method==='POST'){
      reset();viewer=randomBytes(32).toString('hex');expiry=now()+600_000;
      return res.writeHead(200,{'Content-Type':'text/plain'}).end(viewer);
    }
    if(req.method==='DELETE'){reset();return res.writeHead(204).end();}
    if(req.method!=='PUT' || !viewer || req.headers['x-display']!==viewer || now()>=expiry)return res.writeHead(403).end();
    const session=viewer;
    const size=Number(req.headers['content-length']);
    if(!Number.isSafeInteger(size)||size<4||size>1024*1024||req.headers['content-type']!=='image/jpeg')return res.writeHead(400).end();
    const parts=[];
    try{for await(const chunk of req)parts.push(chunk);}catch{return res.destroy();}
    const frame=Buffer.concat(parts);
    if(viewer!==session || now()>=expiry || frame.readUInt16BE(0)!==0xffd8 || frame.readUInt16BE(size-2)!==0xffd9)return res.writeHead(400).end();
    image=frame;updated=now();res.writeHead(204).end();
  }
  return {owner,route,close(){clearInterval(timer);reset();}};
}
