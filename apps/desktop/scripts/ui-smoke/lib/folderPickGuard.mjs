// The control for a native folder pick that lands outside the run's data root (retro key
// `ui-smoke-nativefile-typed-into-app`): the typed path reached the app instead of the GTK chooser,
// the chooser took its default folder, and the app made a campaign folder under the home folder.
// The real-store fingerprint covers the character store only, so it never saw one.
import { lstatSync, readdirSync, rmSync } from 'node:fs';
import { isAbsolute, join, relative, resolve } from 'node:path';

/** The campaign path the screen shows: its first line that is an absolute path (the create form's
 *  `<folder>/<name>`, the edit screen's folder), or null when none is shown. */
export function shownCampaignPath(snapshot) {
  const line = (snapshot?.bodyText ?? '').split('\n').map((l) => l.trim()).find((l) => l.startsWith('/'));
  return line ?? null;
}

/** Null when `shownPath` is inside `dataRoot`; else the red row's reason, naming both paths. */
export function folderPickProblem(shownPath, dataRoot) {
  const rel = relative(resolve(dataRoot), resolve(shownPath));
  if (rel === '' || (!rel.startsWith('..') && !isAbsolute(rel))) {
    return null;
  }
  return `the folder pick landed outside the run's data root: the app took '${shownPath}', the run's data root is '${dataRoot}'`;
}

/** Removes `dir` only when it and every entry under it were modified at or after `sinceMs`
 *  (so this run made all of it); symlinks are never followed. `older` counts the entries that keep it. */
export function removeIfMadeSince(dir, sinceMs) {
  let older = 0;
  const visit = (path) => {
    const stat = lstatSync(path);
    if (stat.mtimeMs < sinceMs) older += 1;
    if (stat.isDirectory()) {
      for (const name of readdirSync(path)) visit(join(path, name));
    }
  };
  try {
    visit(dir);
  } catch (cause) {
    if (cause?.code === 'ENOENT') return { removed: false, older: 0 };
    throw cause;
  }
  if (older > 0) return { removed: false, older };
  rmSync(dir, { recursive: true, force: true });
  return { removed: true, older: 0 };
}
