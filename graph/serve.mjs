// Loopback-only workspace: serve a fixed asset list, never open or upload user data.
import {createServer} from 'node:http';
import {readFile, readdir} from 'node:fs/promises';
import {pathToFileURL} from 'node:url';
import {randomBytes} from 'node:crypto';
import {createFeed} from './live.mjs';
import {displayRelay} from './relay.mjs';
import {createMultiFeed} from './multi-live.mjs';

const types = {html:'text/html', css:'text/css', mjs:'text/javascript', js:'text/javascript', json:'application/json'};
export async function workspaceServer({livePath,intervalMs,display=false}={}) {
  const relay=display?displayRelay():undefined;
  const feed=Array.isArray(livePath)?createMultiFeed(livePath,{intervalMs}):livePath ? createFeed(livePath,{intervalMs}) : null;
  const key=feed ? randomBytes(32).toString('hex') : '';
  const paths = new Set(['/studio/index.html','/studio/studio.css','/studio/studio.mjs','/examples/observatory.json']);
  paths.add('/studio/display.mjs');paths.add('/studio/display.css');
  paths.add('/studio/receiver.mjs');paths.add('/studio/receiver.html');
  paths.add('/studio/share.mjs');
  for (const name of await readdir(new URL('./dist/', import.meta.url))) {
    if (/^[a-zA-Z0-9_-]+\.js$/.test(name)) paths.add(`/dist/${name}`);
  }
  const server=createServer(async (req,res)=>{
    res.setHeader('Content-Security-Policy', "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'");
    res.setHeader('X-Content-Type-Options','nosniff');
    res.setHeader('Cache-Control','no-store');
    res.setHeader('Referrer-Policy','no-referrer');
    res.setHeader('Cross-Origin-Resource-Policy','same-origin');
    const host=`127.0.0.1:${server.address()?.port}`;
    if (req.headers.host!==host || (req.headers.origin && req.headers.origin!==`http://${host}`)) return res.writeHead(403).end();
    if(relay && req.url==='/display')return relay.route(req,res);
    if (!['GET','HEAD'].includes(req.method)) return res.writeHead(405).end();
    if (feed && req.method==='GET' && req.url===`/events/${key}`) {
      if (req.headers['sec-fetch-site'] && req.headers['sec-fetch-site']!=='same-origin') return res.writeHead(403).end();
      feed.subscribe(req,res);
      return;
    }
    if (req.url === '/' || req.url === '/studio/') return res.writeHead(302,{location:'/studio/index.html'}).end();
    if (!paths.has(req.url)) return res.writeHead(404).end();
    try {
      const data=await readFile(new URL('.'+req.url,import.meta.url));
      res.writeHead(200,{'Content-Type':types[req.url.split('.').at(-1)]+'; charset=utf-8'}).end(data);
    } catch {res.writeHead(404).end();}
  });
  const fragment=[feed&&'live='+key,relay&&'display='+relay.owner].filter(Boolean).join('&');
  server.workspaceUrl=()=>`http://127.0.0.1:${server.address().port}/studio/index.html${fragment?'#'+fragment:''}`;
  server.on('close',()=>relay?.close());
  server.stopFeed=()=>feed?.close();
  return server;
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href===import.meta.url) {
  const args=process.argv.slice(2);
  const display=args[0]==='--display';if(display)args.shift();
  if (args.length%2 || args.some((arg,i)=>i%2?!arg:arg!=='--live')) throw Error('Usage: node serve.mjs [--display] [--live SNAPSHOT.json]...');
  const files=args.filter((_,i)=>i%2);
  const app=await workspaceServer({livePath:files.length>1?files:files[0],display});
  app.listen(Number(process.env.PORT ?? 4178),'127.0.0.1',()=>console.log(`Studio${display||args.length?' (private link; do not share)':''}: ${app.workspaceUrl()}`));
  for(const signal of ['SIGINT','SIGTERM'])process.once(signal,()=>{app.stopFeed();app.close();});
}
