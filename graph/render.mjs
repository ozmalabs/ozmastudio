#!/usr/bin/env node
// Offline file host: one owner projection and one experience document in, one SVG out.
import { readFileSync } from 'node:fs';
import { present, renderSvg } from './dist/index.js';
import { parsePreset } from './dist/preset.js';
import { applyMaterials } from './dist/material.js';

const [source, program] = process.argv.slice(2);
if (!source || !program) {
  console.error('usage: node render.mjs SNAPSHOT.json EXPERIENCE.json');
  process.exitCode = 2;
} else {
  try {
    const read = path => JSON.parse(readFileSync(path, 'utf8'));
    const document = read(program);
    const preset = document.schema === 'ozma.graph-preset/v1' ? parsePreset(JSON.stringify(document)) : undefined;
    const experience = preset?.experience ?? document;
    const {scene, snapshot} = present(read(source), experience, {width: 1280, height: 800});
    const {stale, omittedNodes, omittedEdges} = snapshot.aperture;
    console.error(`Revision ${snapshot.revision}${stale ? ' · STALE' : ''} · omitted nodes: ${omittedNodes ?? 'unknown'}, edges: ${omittedEdges ?? 'unknown'}`);
    const styled = applyMaterials(scene, preset?.materials ?? []);
    console.log(renderSvg(styled.scene, experience, styled.colors));
  } catch (error) {
    console.error(`Cannot render graph: ${error.message}`);
    process.exitCode = 1;
  }
}
