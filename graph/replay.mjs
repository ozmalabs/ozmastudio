#!/usr/bin/env node
import { readFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { decodeRecording } from './dist/recording.js';
import { compose } from './dist/experience.js';
import { renderSvg } from './dist/svg.js';

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  try {
    if (process.argv.length !== 5) throw new Error('Usage: node replay.mjs RECORDING.json EXPERIENCE.json INDEX');
    const [recordingPath, experiencePath, indexText] = process.argv.slice(2);
    const index = Number(indexText);
    const frames = decodeRecording(await readFile(recordingPath, 'utf8'));
    if (!Number.isSafeInteger(index) || index < 0 || index >= frames.length) throw new Error('Frame index out of range');
    const experience = JSON.parse(await readFile(experiencePath, 'utf8'));
    const scene = compose(frames[index].snapshot.graph, experience, { width: 960, height: 640 });
    process.stdout.write(renderSvg(scene, experience) + '\n');
  } catch (error) {
    process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  }
}
