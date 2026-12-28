/**
 * Wraps a loader of a character-free catalog so the same arguments load once per app run. A rejected load is
 * not kept, so the next call tries again. Only the character-free calls go through this; per-character lists
 * stay live.
 *
 * The catalogs wrapped with it read the compiled corpus, not the rule-pack store, so adding or removing a pack
 * changes none of them (`src-tauri/src/packs/store.rs` holds only pack files). A catalog a pack could change
 * must not use this without a clear call.
 */
export function catalogOnce<A extends unknown[], T>(load: (...args: A) => Promise<T>): (...args: A) => Promise<T> {
  const entries = new Map<string, Promise<T>>();
  return (...args: A) => {
    const key = JSON.stringify(args);
    let entry = entries.get(key);
    if (!entry) {
      entry = load(...args);
      entries.set(key, entry);
      entry.catch(() => {
        if (entries.get(key) === entry) entries.delete(key);
      });
    }
    return entry;
  };
}
