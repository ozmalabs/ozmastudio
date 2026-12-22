import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import test from 'node:test';

test('all authored examples run in the standalone file host', () => {
  for (const name of ['orbit', 'layers', 'matrix', 'spatial']) {
    const result = spawnSync(process.execPath, ['render.mjs', 'examples/observatory.json', `examples/${name}.json`], {encoding:'utf8'});
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stderr, /Revision 8/);
    assert.match(result.stdout, /^<svg /);
    assert.match(result.stdout, /Dome shutter/);
    assert.equal(result.stdout.includes('Wind'), name !== 'layers');
  }
});
