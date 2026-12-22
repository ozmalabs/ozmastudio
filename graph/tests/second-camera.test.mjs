import test from 'node:test';
import assert from 'node:assert/strict';
import { SecondCamera } from '../dist/second-camera.js';

test('camera supports bounded rotate, pan, zoom and reset', () => {
  const camera = new SecondCamera();
  camera.move(30, -20, false);
  assert.deepEqual(camera.angle, { yaw: 0.3, pitch: 0.2 });
  camera.move(50, 25, true);
  assert.deepEqual(camera.camera, { x: 50, y: 25, zoom: 1 });
  camera.zoom(2);
  assert.equal(camera.camera.zoom, 2);
  camera.move(20, -10, true);
  assert.deepEqual(camera.camera, { x: 60, y: 20, zoom: 2 });
  camera.move(1e8, 1e8, false);
  assert.equal(camera.angle.yaw, Math.PI);
  assert.equal(camera.angle.pitch, -1.56);
  camera.zoom(1e8);
  assert.equal(camera.camera.zoom, 100);
  camera.reset();
  assert.deepEqual(camera.angle, { yaw: 0, pitch: 0 });
  assert.deepEqual(camera.camera, { x: 0, y: 0, zoom: 1 });
});

test('orbit is gentle, reduced-motion safe and does not jump after pauses', () => {
  const camera = new SecondCamera();
  camera.tick(1000, true);
  camera.tick(2000, true);
  assert.ok(Math.abs(camera.angle.yaw - 0.012) < 1e-12); // long frame is capped
  camera.tick(5000, false);
  assert.ok(Math.abs(camera.angle.yaw - 0.012) < 1e-12);
  camera.tick(5100, true);
  assert.ok(Math.abs(camera.angle.yaw - 0.024) < 1e-12);
  camera.tick(900000, true);
  assert.ok(Math.abs(camera.angle.yaw - 0.036) < 1e-12);
});
