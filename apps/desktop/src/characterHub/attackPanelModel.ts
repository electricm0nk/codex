/**
 * Tiles for the sheet's Attack panel (v0.8 F-9). Every value is an engine
 * number formatted for display: `baseAttackBonus` and `melee` are
 * `PilotSnapshotDto.baseAttackBonus` / `.baselineMeleeAttackBonus` (or the
 * recompute equivalents); `ranged` (SD-42 E4.20), `cmb` and `cmd` are read
 * off the engine's explanations (`combat.baseline_ranged_attack_bonus`, …)
 * and are `null` until those arrive — a sheet with no ranged row shows the
 * empty box. Per-weapon attack totals are the Weapons block's, not here.
 */
export interface AttackTile {
  label: 'BAB' | 'Melee' | 'Ranged' | 'CMB' | 'CMD';
  value: string;
}

function signed(value: number): string {
  return value < 0 ? String(value) : `+${value}`;
}

/** The attacks after the first of a baseline full attack: `combat.baseline_<kind>_iterative_attack.<n>` (n from 2), in n order. */
export function furtherAttacks(explanations: readonly { id: string; value: number }[], kind: 'melee' | 'ranged'): number[] {
  const head = `combat.baseline_${kind}_iterative_attack.`;
  return explanations
    .filter((row) => row.id.startsWith(head) && /^\d+$/.test(row.id.slice(head.length)))
    .sort((a, b) => Number(a.id.slice(head.length)) - Number(b.id.slice(head.length)))
    .map((row) => row.value);
}

export function buildAttackTiles(input: {
  baseAttackBonus: number;
  melee: number;
  ranged: number | null;
  cmb: number | null;
  cmd: number | null;
  /** The attacks after the first, from `furtherAttacks`; the tile then shows the whole set joined by `/`. */
  meleeFurther?: number[];
  rangedFurther?: number[];
}): AttackTile[] {
  return [
    { label: 'BAB', value: signed(input.baseAttackBonus) },
    { label: 'Melee', value: [input.melee, ...(input.meleeFurther ?? [])].map(signed).join('/') },
    { label: 'Ranged', value: input.ranged === null ? '' : [input.ranged, ...(input.rangedFurther ?? [])].map(signed).join('/') },
    { label: 'CMB', value: input.cmb === null ? '—' : signed(input.cmb) },
    { label: 'CMD', value: input.cmd === null ? '—' : String(input.cmd) },
  ];
}
