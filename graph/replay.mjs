#!/usr/bin/env node
import { readFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { decodeRecording } from './dist/recording.js';
import { compose } from './dist/experience.js';
import { renderSvg } from './dist/svg.js';
import { parsePreset } from './dist/preset.js';
import { applyMaterials } from './dist/material.js';

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  try {
    if (process.argv.length !== 5) throw new Error('Usage: node replay.mjs RECORDING.json EXPERIENCE.json INDEX');
    const [recordingPath, experiencePath, indexText] = process.argv.slice(2);
    const index = Number(indexText);
    const frames = decodeRecording(await readFile(recordingPath, 'utf8'));
    if (!Number.isSafeInteger(index) || index < 0 || index >= frames.length) throw new Error('Frame index out of range');
    const text = await readFile(experiencePath, 'utf8');
    const document = JSON.parse(text);
    const preset = document.schema === 'ozma.graph-preset/v1' ? parsePreset(text) : undefined;
    const experience = preset?.experience ?? document;
    const scene = compose(frames[index].snapshot.graph, experience, { width: 960, height: 640 });
    const styled = applyMaterials(scene, preset?.materials ?? []);
    process.stdout.write(renderSvg(styled.scene, experience, styled.colors) + '\n');
  } catch (error) {
    process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  }
}
