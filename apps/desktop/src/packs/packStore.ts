import { invoke } from '@tauri-apps/api/core';
import { formatError } from '../boundary/runtime';

/**
 * The pack store's Tauri commands (`src-tauri/src/packs/`, technical-design §7.1-§7.5). A key is
 * passed to the key store once and never read back, logged or kept here.
 */

export interface PackSource {
  kind: 'file' | 'github';
  repo?: string;
  /** Unix seconds. */
  pulledAt: number;
  version: string;
  /** Why the last GitHub check failed; the stored pack is kept. */
  lastError?: string;
}

export interface StoredPack {
  packId: string;
  name: string | null;
  version: string | null;
  maker: string | null;
  /** The manifest's licence: its text, or an SPDX id with its text. */
  license: string | { spdx?: string; text?: string } | null;
  source: PackSource | null;
  errors: string[];
  offered: boolean;
}

export interface PullOutcome {
  outcome: 'stored' | 'unchanged';
  pack: StoredPack;
}

/** One engine explanation row (`crates/formula-sheet` `Row`): the value as printed and how it came to be. */
export interface PackRow {
  id: string;
  label: string;
  value: string;
  parts: { label: string; value: string }[];
}

/** A pack record as its member file holds it; the sheet tab reads only these fields. */
export interface PackRecord {
  kind: string;
  name: string;
  text?: string;
}

/** One piece of a pack's `layout/sheet.json` (docs/packs/sheet-layout.md). */
export type SheetPiece = { place: { x: number; span: number; under?: boolean; row_span?: number }; heading?: string } & (
  | { piece: 'text'; text: string }
  | { piece: 'number'; row: string; label?: string }
  | { piece: 'box_group'; boxes: number; label?: string }
  | { piece: 'track'; track: { kind: string; name: string } }
  | { piece: 'list'; kinds: string[]; blank_lines?: number }
  | { piece: 'image'; image: string }
  | { piece: 'rule_text'; record: { kind: string; name: string } }
);

export interface SheetLayout {
  pages: { title?: string; pieces: SheetPiece[] }[];
}

/** A command's refusal as lines: the checker returns every error, other commands one text. */
export function errorLines(cause: unknown): string[] {
  return Array.isArray(cause) ? cause.map(String) : [formatError(cause)];
}

export function licenceText(license: StoredPack['license']): string {
  if (!license) return 'No licence';
  if (typeof license === 'string') return license;
  return [license.spdx, license.text].filter(Boolean).join(': ') || 'No licence';
}

/** The repo whose key a removal forgets: a GitHub pack's, unless another stored pack pulls from it. */
export function keyToForget(pack: StoredPack, packs: StoredPack[]): string | null {
  const repo = pack.source?.kind === 'github' ? pack.source.repo : undefined;
  if (!repo) return null;
  return packs.some((other) => other.packId !== pack.packId && other.source?.repo === repo) ? null : repo;
}

export function listPacks(): Promise<StoredPack[]> {
  return invoke<StoredPack[]>('list_packs');
}

export function uploadPack(path: string): Promise<StoredPack> {
  return invoke<StoredPack>('upload_pack', { path });
}

/** Keeps a pasted key (private repo) in the system's key store first, then pulls the latest release. */
export async function addGithubPack(repo: string, key: string): Promise<PullOutcome> {
  if (key.trim()) {
    await invoke('save_pack_key', { repo, key });
  }
  return invoke<PullOutcome>('add_github_pack', { repo });
}

export async function removePack(pack: StoredPack, packs: StoredPack[]): Promise<void> {
  await invoke('remove_pack', { packId: pack.packId });
  const repo = keyToForget(pack, packs);
  if (repo) {
    await invoke('forget_pack_key', { repo });
  }
}
