import { open, lstat } from 'node:fs/promises';
import { constants } from 'node:fs';
import { admit } from './dist/index.js';

const MAX_BYTES = 10 * 1024 * 1024;

/** Create a local SSE feed from one explicitly configured owner-projected snapshot file. */
export function createFeed(path, { intervalMs = 1000, maxAgeMs = 15000 } = {}) {
  if (typeof path !== 'string' || !path) throw new TypeError('A snapshot file path is required');
  if (!Number.isFinite(intervalMs) || intervalMs <= 0) throw new TypeError('intervalMs must be positive');
  if (!Number.isFinite(maxAgeMs) || maxAgeMs <= 0) throw new TypeError('maxAgeMs must be positive');
  const clients = new Map();
  let timer;
  let closed = false;
  let provenance;
  let lastRevision = -1;
  let lastContent, reading=false, generation=-1;

  const send = (res, event, value) => {
    const client=clients.get(res);
    if (!client || res.destroyed || res.writableEnded) return;
    if (client.blocked) { res.destroy(); return; }
    if (!res.write(`event: ${event}\ndata: ${JSON.stringify(value)}\n\n`)) {
      client.blocked=true;
      res.once('drain',()=>{client.blocked=false;});
    }
  };
  const clear = () => {
    for (const [res,client] of clients) {
      if(client.key!=='clear') send(res, 'clear', {});
      client.key='clear';
    }
  };
  const poll = async () => {
    if (closed || reading || clients.size === 0) return;
    reading=true;
    let handle;
    try {
      const info = await lstat(path);
      if (info.isSymbolicLink() || !info.isFile() || info.size > MAX_BYTES) throw new Error('unavailable');
      handle = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
      const opened = await handle.stat();
      if (Math.abs(Date.now()-opened.mtimeMs)>maxAgeMs) throw new Error('expired');
      if (!opened.isFile() || opened.size > MAX_BYTES || info.ino!==opened.ino || info.dev!==opened.dev) throw new Error('unavailable');
      const bytes=Buffer.alloc(opened.size);
      const {bytesRead}=await handle.read(bytes,0,bytes.length,0);
      const latest=await lstat(path);
      if (bytesRead!==opened.size || latest.ino!==opened.ino || latest.dev!==opened.dev || latest.mtimeMs!==opened.mtimeMs) throw new Error('unavailable');
      const parsed = JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(bytes));
      const snapshot = admit(parsed);
      if (snapshot.aperture.stale) throw new Error('unavailable');
      const key = JSON.stringify([snapshot.source,snapshot.aperture.id,snapshot.aperture.scope]);
      const content=JSON.stringify(snapshot);
      // A private link is bound to its first source and scope for the server lifetime.
      if (provenance!==undefined && provenance!==key) throw new Error('scope changed');
      if (snapshot.aperture.generation<generation || snapshot.revision < lastRevision || (snapshot.revision===lastRevision && content!==lastContent)) throw new Error('unavailable');
      provenance=key;lastRevision=snapshot.revision;lastContent=content;generation=snapshot.aperture.generation;
      for (const [res,client] of clients) {
        if(client.key===snapshot.revision)continue;
        send(res,'snapshot',snapshot);
        client.key=snapshot.revision;
      }
    } catch {
      clear();
    } finally {
      await handle?.close().catch(() => {});
      reading=false;
    }
  };
  const start = () => {
    if (timer || closed) return;
    timer = setInterval(() => { void poll(); }, intervalMs);
    timer.unref?.();
    void poll();
  };
  const subscribe = (req, res) => {
    if (closed) { res.end(); return; }
    res.writeHead(200, {
      'content-type': 'text/event-stream; charset=utf-8',
      'cache-control': 'no-cache, no-transform',
      connection: 'keep-alive',
      'x-accel-buffering': 'no',
    });
    res.flushHeaders?.();
    const heartbeat = setInterval(() => {
      if (!res.destroyed && !res.writableEnded && !res.write(': heartbeat\n\n')) res.destroy();
    }, Math.max(1000, intervalMs));
    heartbeat.unref?.();
    const remove = () => {
      clearInterval(heartbeat);
      clients.delete(res);
      if (!clients.size && timer) { clearInterval(timer); timer = undefined; }
    };
    clients.set(res, {remove,blocked:false,key:undefined});
    req.once('close', remove);
    res.once('close', remove);
    start();
  };
  return {
    subscribe,
    close() {
      if (closed) return;
      closed = true;
      if (timer) clearInterval(timer);
      timer = undefined;
      for (const [res, client] of clients) { client.remove(); res.end(); }
    },
  };
}
