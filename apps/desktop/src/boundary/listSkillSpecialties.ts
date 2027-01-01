import { invoke } from '@tauri-apps/api/core';
import { formatError, hasTauriRuntime } from './runtime';

/**
 * The Craft, Perform and Profession specialties a character can take ranks in (`Perform (Dance)`),
 * read from the Core Rulebook's skill records through `list_reference_library_catalog`
 * (`src-tauri/src/reference_library_catalog.rs`). Each specialty is a skill of its own. The
 * `(Untrained)` records are the untrained check, not a specialty to take.
 */
export async function listSkillSpecialties(): Promise<string[]> {
  if (!hasTauriRuntime()) {
    throw new Error('Tauri runtime not available for loading skill specialties');
  }
  try {
    const response = await invoke<{ entries: Array<{ name: string }> }>('list_reference_library_catalog', {
      book: 'core_rulebook',
      kindDir: 'skill',
    });
    return specialtyNames(response.entries.map((entry) => entry.name));
  } catch (cause: unknown) {
    throw new Error(`Failed to load skill specialties: ${formatError(cause)}`);
  }
}

/** The specialty names among skill record names, sorted: `Craft (...)`, `Perform (...)`, `Profession (...)`. */
export function specialtyNames(names: readonly string[]): string[] {
  return names.filter((name) => /^(Craft|Perform|Profession) \((?!Untrained\))/.test(name)).sort();
}
