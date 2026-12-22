import { open, lstat } from 'node:fs/promises';
import { constants } from 'node:fs';
import { admit, composeSources } from './dist/index.js';

const MAX_BYTES = 10 * 1024 * 1024;
const MAX_AGE_MS = 15000;

/** Create an SSE feed which publishes a composition only when every slot is valid. */
export function createMultiFeed(paths, { intervalMs = 1000 } = {}) {
  if (!Array.isArray(paths) || paths.length < 2 || paths.length > 8 || paths.some(path => typeof path !== 'string' || !path)) throw new TypeError('2 to 8 snapshot file paths are required');
  if (!Number.isFinite(intervalMs) || intervalMs <= 0) throw new TypeError('intervalMs must be positive');
  const clients = new Map();
  let timer, closed = false, reading = false, generation, provenance, vector, revision = 0, current;

  const send = (res, event, value, id) => {
    const client = clients.get(res);
    if (!client || res.destroyed || res.writableEnded) return;
    if (client.blocked) { res.destroy(); return; }
    if (!res.write(`${id === undefined ? '' : `id: ${id}\n`}event: ${event}\ndata: ${JSON.stringify(value)}\n\n`)) {
      client.blocked = true;
      res.once('drain', () => { client.blocked = false; });
    }
  };
  const clear = () => {
    for (const [res, client] of clients) { if (client.key !== 'clear') send(res, 'clear', {}); client.key = 'clear'; }
  };
  const readOne = async path => {
    let handle;
    try {
      const info = await lstat(path);
      if (info.isSymbolicLink() || !info.isFile() || info.size > MAX_BYTES) throw Error('unavailable');
      handle = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
      const opened = await handle.stat();
      if (!opened.isFile() || opened.size > MAX_BYTES || Math.abs(Date.now() - opened.mtimeMs) > MAX_AGE_MS || info.ino !== opened.ino || info.dev !== opened.dev) throw Error('unavailable');
      const bytes = Buffer.alloc(opened.size);
      const { bytesRead } = await handle.read(bytes, 0, bytes.length, 0);
      const latest = await lstat(path);
      if (bytesRead !== opened.size || latest.isSymbolicLink() || latest.ino !== opened.ino || latest.dev !== opened.dev || latest.mtimeMs !== opened.mtimeMs) throw Error('changed');
      const snapshot = admit(JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes)));
      if (snapshot.aperture.stale) throw Error('stale');
      return { snapshot, content: JSON.stringify(snapshot), info: opened };
    } finally { await handle?.close().catch(() => {}); }
  };
  const poll = async (retry=true) => {
    if (closed || reading || !clients.size) return;
    reading = true;
    try {
      const slots = await Promise.all(paths.map(readOne));
      if(slots.reduce((sum,s)=>sum+s.info.size,0)>MAX_BYTES)throw Error('composition too large');
      const snapshots = slots.map(s => s.snapshot);
      const provenanceNow = JSON.stringify(snapshots.map(s => [s.source, s.aperture.id, s.aperture.scope]));
      const gen = JSON.stringify(snapshots.map(s => s.aperture.generation));
      const nextVector = JSON.stringify(snapshots.map(s => [s.aperture.generation, s.revision]));
      if (provenance !== undefined && provenance !== provenanceNow) throw Error('provenance changed');
      if (vector) {
        const prior = JSON.parse(vector), next = JSON.parse(nextVector);
        if (next.some((v, i) => v[0]<prior[i][0] || (v[0] === prior[i][0] && (v[1] < prior[i][1] || (v[1] === prior[i][1] && slots[i].content !== current[i]))))) throw Error('regression');
      }
      const composite = composeSources(snapshots);
      if(Buffer.byteLength(JSON.stringify(composite))>MAX_BYTES)throw Error('expanded composition too large');
      const changedGeneration = generation !== undefined && generation !== gen;
      if (changedGeneration) {
        for (const [res, client] of clients) { if (client.key !== 'clear') send(res, 'clear', {}); client.key = undefined; }
      }
      const final = await Promise.all(paths.map(async (path, i) => { const info = await lstat(path); return !info.isSymbolicLink() && info.ino === slots[i].info.ino && info.dev === slots[i].info.dev && info.mtimeMs === slots[i].info.mtimeMs && Math.abs(Date.now() - info.mtimeMs) <= MAX_AGE_MS; }));
      if (final.some(ok => !ok)) throw Error('changed');
      if (vector !== nextVector) revision++;
      composite.revision = revision;
      provenance = provenanceNow; generation = gen; vector = nextVector; current = slots.map(s=>s.content);
      for (const [res, client] of clients) {
        if (client.key === revision) continue;
        send(res, 'snapshot', composite, `${gen}:${revision}`); client.key = revision;
      }
    } catch(error) {
      if(retry && error.message==='changed'){
        reading=false;
        return await poll(false);
      }
      clear();
    }
    finally { reading = false; }
  };
  const start = () => { if (!timer && !closed) { timer = setInterval(() => void poll(), intervalMs); timer.unref?.(); void poll(); } };
  const subscribe = (req, res) => {
    if (closed) { res.end(); return; }
    res.writeHead(200, { 'content-type': 'text/event-stream; charset=utf-8', 'cache-control': 'no-cache, no-transform', connection: 'keep-alive', 'x-accel-buffering': 'no' });
    res.flushHeaders?.();
    const heartbeat = setInterval(() => { if (!res.destroyed && !res.writableEnded && !res.write(': heartbeat\n\n')) res.destroy(); }, Math.max(1000, intervalMs)); heartbeat.unref?.();
    const remove = () => { clearInterval(heartbeat); clients.delete(res); if (!clients.size && timer) { clearInterval(timer); timer = undefined; } };
    clients.set(res, { remove, blocked: false, key: undefined }); req.once('close', remove); res.once('close', remove); start();
  };
  return { subscribe, close() { if (closed) return; closed = true; if (timer) clearInterval(timer); timer = undefined; for (const [res, client] of clients) { client.remove(); res.end(); } } };
}
