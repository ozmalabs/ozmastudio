import { admit, type Snapshot } from './aperture.js';

const MAX_CAPACITY = 10_000;

/** Bounded replay of admitted observations. Stream changes and unusable observations reset history. */
export class HistoryBuffer {
  private readonly capacity: number;
  private entries: { snapshot: Snapshot; at: number }[] = [];

  constructor(capacity: number) {
    if (!Number.isSafeInteger(capacity) || capacity < 1) throw new Error('History capacity must be a positive safe integer');
    this.capacity = Math.min(capacity, MAX_CAPACITY);
  }

  push(input: Snapshot, at: number): void {
    if (!Number.isSafeInteger(at) || at < 0) {
      this.clear();
      throw new Error('Observation time must be a non-negative safe integer');
    }

    let snapshot: Snapshot;
    try {
      snapshot = admit(input);
    } catch (error) {
      this.clear();
      throw error;
    }

    if (snapshot.aperture.stale) { this.clear(); return; }
    const previous = this.entries.at(-1);
    if (!previous) {
      this.entries.push({ snapshot, at });
      return;
    }

    const old = previous.snapshot;
    if (snapshot.source === old.source && snapshot.aperture.id === old.aperture.id &&
        snapshot.aperture.generation < old.aperture.generation) throw new Error('Aperture generation regressed');
    const sameStream = snapshot.source === old.source && snapshot.aperture.id === old.aperture.id &&
      snapshot.aperture.scope === old.aperture.scope && snapshot.aperture.generation === old.aperture.generation;
    if (!sameStream) {
      this.clear();
      this.entries.push({ snapshot, at });
      return;
    }

    if (at < previous.at) throw new Error('Observation time regressed');
    if (snapshot.revision < old.revision) throw new Error('Snapshot revision regressed');
    if (snapshot.revision === old.revision) {
      if (JSON.stringify(snapshot) !== JSON.stringify(old)) throw new Error('Conflicting snapshots in the same stream');
      return;
    }

    this.entries.push({ snapshot, at });
    if (this.entries.length > this.capacity) this.entries.shift();
  }

  frames(): { snapshot: Snapshot; at: number }[] {
    return this.entries.map(({ snapshot, at }) => ({ snapshot: admit(snapshot), at }));
  }

  clear(): void {
    this.entries = [];
  }
}
