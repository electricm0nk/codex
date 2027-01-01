import { invoke } from '@tauri-apps/api/core';
import type { SavedSheetPdf } from '../../boundary/saveSheetPdf';
import type { PrintPaper } from '../../settings/printPaper';
import type { PackRecord, PackRow, SheetLayout } from '../packStore';

/**
 * The build screens' data (technical-design §7.8, docs/packs/build-steps.md): a pack's build steps
 * as `pack_build_steps` gives them, in `order`, each piece with what its screen offers; and the
 * pack character commands of `src-tauri/src/packs/character.rs`. The app checks every answer in
 * `pack_apply_step`; nothing here decides what the pack allows.
 */

export interface ValueRange {
  min: number;
  max: number;
}

interface PieceBase {
  name: string;
  /** Help printed beside the piece. */
  text?: string;
  /** The record names the piece's `from` or `targets` names. */
  options: string[];
}

export type BuildPiece = PieceBase &
  (
    | { piece: 'pick_list'; count?: number; where?: string; optional?: boolean }
    | { piece: 'point_buy'; points: number; range: ValueRange; costs: [number, number][] }
    | { piece: 'array_assignment'; values: number[]; range?: ValueRange }
    | { piece: 'rolled_value'; count?: number; dice?: string; steps?: string[]; range?: ValueRange }
    | {
        piece: 'kit_or_money';
        kit: { text: string; from_choice?: string };
        money: { amount: number; unit?: string; text?: string; buys?: { kind: string; count: number }[] };
        shop: { kind: string; name: string; price: number }[];
      }
    | { piece: 'text_box'; lines?: number }
  );

export interface BuildStep {
  name: string;
  order: number;
  text?: string;
  text_only?: boolean;
  pieces?: BuildPiece[];
}

/** One step's answers (`StepAnswer`): values by target, picks and texts by piece name. */
export interface StepAnswer {
  method?: string;
  values: Record<string, number>;
  picks: Record<string, string[]>;
  texts: Record<string, string>;
}

/** The saved pack character (`PackCharacter`); the screens pass it back to each command as given. */
export interface PackCharacter {
  schema_version: number;
  character_id: string;
  display_label: string;
  saved_at: number;
  game_system: string;
  pack: { id: string; version: string; rules_version: string };
  choices: {
    abilities: Record<string, number>;
    picks: Record<string, string[]>;
    track_current: Record<string, number>;
    texts: Record<string, string>;
  };
}

export interface PackView {
  character: PackCharacter;
  rows: PackRow[];
  errors: string[];
}

export const VALUE_PIECES = ['point_buy', 'array_assignment', 'rolled_value'] as const;

export function emptyAnswer(): StepAnswer {
  return { values: {}, picks: {}, texts: {} };
}

export function valuePieces(step: BuildStep): BuildPiece[] {
  return (step.pieces ?? []).filter((p) => (VALUE_PIECES as readonly string[]).includes(p.piece));
}

/** The value method in use: the one the player chose, or the only one the step has. */
export function chosenMethod(step: BuildStep, answer: StepAnswer): BuildPiece | undefined {
  const methods = valuePieces(step);
  return methods.length === 1 ? methods[0] : methods.find((p) => p.name === answer.method);
}

/** A point buy's points left: its points less the pack's cost of each target's value (unset = `range.min`). */
export function pointsLeft(piece: Extract<BuildPiece, { piece: 'point_buy' }>, values: Record<string, number>): number {
  const cost = new Map(piece.costs);
  return piece.options.reduce((left, target) => left - (cost.get(values[target] ?? piece.range.min) ?? 0), piece.points);
}

/** The answer as sent: a point buy's untouched targets stand at `range.min`, as its screen shows them. */
export function answerToSend(step: BuildStep, answer: StepAnswer): StepAnswer {
  const method = chosenMethod(step, answer);
  if (method?.piece !== 'point_buy') return answer;
  const values = Object.fromEntries(method.options.map((t) => [t, answer.values[t] ?? method.range.min]));
  return { ...answer, values };
}

export function packBuildSteps(packId: string): Promise<BuildStep[]> {
  return invoke<BuildStep[]>('pack_build_steps', { packId });
}

export function packNewCharacter(packId: string): Promise<PackView> {
  return invoke<PackView>('pack_new_character', { packId });
}

export function packApplyStep(character: PackCharacter, step: string, answer: StepAnswer): Promise<PackView> {
  return invoke<PackView>('pack_apply_step', { character, step, answer });
}

export function packSaveCharacter(character: PackCharacter): Promise<PackView> {
  return invoke<PackView>('pack_save_character', { character });
}

/** One saved character of a pack (`SavedPackCharacter`): the label the print uses and the pack version it was saved with. */
export interface SavedPackCharacter {
  character_id: string;
  label: string;
  pack_version: string;
  /** Unix milliseconds of the save. */
  saved_at_ms: number;
}

/** The saved characters of a stored pack, newest first. */
export function packListCharacters(packId: string): Promise<SavedPackCharacter[]> {
  return invoke<SavedPackCharacter[]>('pack_list_characters', { packId });
}

/** Deletes a saved character's file; an id with no saved file rejects with the command's error lines. */
export function packDeleteCharacter(characterId: string): Promise<void> {
  return invoke<void>('pack_delete_character', { characterId });
}

/** A saved character, computed against the newest stored copy of its pack (a dropped record is a warning row). */
export function packLoadCharacter(characterId: string): Promise<PackView> {
  return invoke<PackView>('pack_load_character', { characterId });
}

/** The sheet tab's inputs (`pack_sheet_inputs`): the pack's layout as the print reads it, and the records its `list` and `rule_text` pieces name. */
export interface SheetInputs {
  layout: SheetLayout | null;
  records: PackRecord[];
}

export function packSheetInputs(packId: string): Promise<SheetInputs> {
  return invoke<SheetInputs>('pack_sheet_inputs', { packId });
}

/** What `pack_print` takes (`PackPrintRequest`): with no `filePath` it writes a temp PDF; either way it opens the file. */
export interface PackPrintRequest {
  characterId: string;
  paper: PrintPaper;
  filePath?: string;
}

/** Save PDF or Print for a saved pack character; a refusal rejects with the command's error lines. */
export function packPrint(request: PackPrintRequest): Promise<SavedSheetPdf> {
  return invoke<SavedSheetPdf>('pack_print', { request });
}

export function packCloneCharacter(characterId: string): Promise<PackView> {
  return invoke<PackView>('pack_clone_character', { characterId });
}

export function packExportCharacter(characterId: string, filePath: string): Promise<void> {
  return invoke<void>('pack_export_character', { characterId, filePath });
}

export type PackImport = { kind: 'Imported'; view: PackView } | { kind: 'NotPackCharacter' };

export function packImportCharacter(filePath: string): Promise<PackImport> {
  return invoke<PackImport>('pack_import_character', { filePath });
}
