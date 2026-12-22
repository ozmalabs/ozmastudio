// Loopback-only workspace: serve a fixed asset list, never open or upload user data.
import {createServer} from 'node:http';
import {readFile, readdir} from 'node:fs/promises';
import {pathToFileURL} from 'node:url';

const types = {html:'text/html', css:'text/css', mjs:'text/javascript', js:'text/javascript', json:'application/json'};
export async function workspaceServer() {
  const paths = new Set(['/studio/index.html','/studio/studio.css','/studio/studio.mjs','/examples/observatory.json']);
  for (const name of await readdir(new URL('./dist/', import.meta.url))) {
    if (/^[a-zA-Z0-9_-]+\.js$/.test(name)) paths.add(`/dist/${name}`);
  }
  return createServer(async (req,res)=>{
    res.setHeader('Content-Security-Policy', "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'");
    res.setHeader('X-Content-Type-Options','nosniff');
    res.setHeader('Cache-Control','no-store');
    if (!['GET','HEAD'].includes(req.method)) return res.writeHead(405).end();
    if (req.url === '/' || req.url === '/studio/') return res.writeHead(302,{location:'/studio/index.html'}).end();
    if (!paths.has(req.url)) return res.writeHead(404).end();
    try {
      const data=await readFile(new URL('.'+req.url,import.meta.url));
      res.writeHead(200,{'Content-Type':types[req.url.split('.').at(-1)]+'; charset=utf-8'}).end(data);
    } catch {res.writeHead(404).end();}
  });
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href===import.meta.url) {
  const app=await workspaceServer();
  app.listen(Number(process.env.PORT ?? 4178),'127.0.0.1',()=>console.log(`Studio: http://127.0.0.1:${app.address().port}/`));
}
