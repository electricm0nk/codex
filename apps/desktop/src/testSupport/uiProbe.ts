/**
 * Dev-only UI probe for the headless smoke harness
 * (`apps/desktop/scripts/ui-smoke/`).
 *
 * `installUiProbe()` watches `document.body` (see the note in
 * `installUiProbe` on why not just `#root`) with a debounced
 * `MutationObserver` (plus an initial fire) and reports a JSON snapshot of
 * "what is actually on screen" — headings, body text, and every interactive element's name and
 * window-relative rect — to the Rust side via the `record_ui_probe` command.
 * The runner then reads that file back and clicks by name instead of by
 * hard-coded pixel coordinates, so UI layout drift fails loudly (element not
 * found) instead of silently clicking the wrong thing.
 *
 * Only ever wired up from `main.tsx` when `import.meta.env.DEV` is true, and
 * only does anything when a real Tauri runtime is present — this file must
 * be a safe no-op in a production build and in any non-Tauri (e.g. plain
 * browser/test) context.
 */
import { invoke } from '@tauri-apps/api/core';
import { loadDeleteCharacter } from '../boundary/loadDeleteCharacter';
import { hasTauriRuntime } from '../boundary/runtime';

export interface UiProbeRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface UiProbeTarget {
  name: string;
  tag: string;
  rect: UiProbeRect;
  disabled: boolean;
}

export interface UiProbeSelect {
  name: string;
  optionCount: number;
}

/**
 * One queued instruction from the runner's DOM command channel
 * (`scripts/ui-smoke/lib/commandChannel.mjs` writes these,
 * `poll_ui_probe_command` in `ui_probe.rs` hands them over). `op` picks
 * which of `target`/`text`/`key`/`index` apply — see `executeCommand`.
 */
export interface UiProbeCommand {
  id: string;
  op: 'click' | 'type' | 'select' | 'key' | 'scroll' | 'deleteCharacter';
  /** The element name for click/select; the character id for deleteCharacter. */
  target?: string;
  text?: string;
  key?: string;
  index?: number;
  /** click/select: match `target` against each control's `labelOf` (`label`), or each element's data-testid (`testid`). */
  by?: 'label' | 'testid';
}

/** What happened the last time a queued command was executed, echoed back on the next probe report. */
export interface UiProbeLastCommand {
  id: string;
  ok: boolean;
  error?: string;
  matchedName?: string;
  /** When the webview executed it (Date.now()): a timed tab click's start (scripts/ui-smoke/lib/tabTiming.mjs). */
  at?: number;
}

/** One backend command the app sent: its name, and when it was sent and answered (Date.now()); no `end` while pending. */
export interface UiProbeCommandRecord {
  cmd: string;
  start: number;
  end?: number;
}

export interface UiProbeSnapshot {
  ts: number;
  mode?: string;
  headings: string[];
  /**
   * Generated `::before` text on any h1-h3, as `"<heading>: <marker>"` -- text a stylesheet draws
   * that `headings`/`bodyText` cannot see (a community theme's `h2:before { content: "H2 " }`).
   */
  headingMarkers: string[];
  bodyText: string;
  targets: UiProbeTarget[];
  selects: UiProbeSelect[];
  dialogs: string[];
  /** Every text area's current value: typed text that `bodyText` (innerText) does not include (SD-40 E3.6). */
  fieldValues: string[];
  /** Every `data-testid` box and whether it is wholly on screen: inside the window and every box that clips it. */
  boxes: Array<{ id: string; fullyVisible: boolean }>;
  /** Each box whose content is taller than it and scrolls (its data-testid, else its first class, else its tag). */
  scrolling: string[];
  /** The selected tab of each tab bar: an `aria-selected="true"` element, or the one bold button of a row of buttons. */
  selectedTabs: string[];
  /** The last backend commands the app sent (the probe's own two left out), oldest first. */
  commands: UiProbeCommandRecord[];
  /** When the observer last saw a DOM mutation (Date.now()), before the report debounce. */
  mutatedAt: number;
  lastCommand?: UiProbeLastCommand;
}

const INTERACTIVE_SELECTOR = [
  'button',
  'a',
  'input',
  'select',
  'textarea',
  '[role="tab"]',
  '[role="menuitem"]',
  // The rich-text editor's text area (MDXEditor labels it "editable markdown").
  '[contenteditable="true"]',
].join(', ');

/**
 * An element's "name" for the probe: the same trimmed textContent ||
 * aria-label || placeholder || title chain the harness spec calls for, with
 * one addition — an `id` fallback for form controls (character-name,
 * player-name, …) that carry no visible/accessible label of their own. Without
 * it those fields would report an empty name and be untargetable by name at
 * all, which defeats the "DOM truth instead of pixel coordinates" point of
 * this probe.
 */
function nameOf(el: Element): string {
  const text = (el.textContent ?? '').trim();
  if (text) return text;
  const ariaLabel = el.getAttribute('aria-label');
  if (ariaLabel && ariaLabel.trim()) return ariaLabel.trim();
  const placeholder = el.getAttribute('placeholder');
  if (placeholder && placeholder.trim()) return placeholder.trim();
  const title = el.getAttribute('title');
  if (title && title.trim()) return title.trim();
  const id = el.getAttribute('id');
  if (id && id.trim()) return id.trim();
  return '';
}

/**
 * Picks which candidate name the DOM command channel's `target` string
 * refers to, in three tiers -- exact match first, then prefix, then plain
 * substring -- falling through to the next tier only when the current one
 * has no candidates at all. `index` (default 0) selects the nth candidate
 * *within whichever tier matched*, so a screen with two same-named controls
 * (e.g. a disabled/enabled pair across a re-render boundary, or a repeated
 * row action; a negative index counts from the end) is still addressable by position without the caller needing
 * to know which tier its name will land in.
 *
 * Pure and DOM-free on purpose: this is the piece a regression here would
 * make every `click`/`type` step in the harness target silently wrong
 * elements, so it is unit-tested directly (`uiSmokeCommandChannel.test.ts`)
 * without needing a real DOM or a running app.
 *
 * Returns -1 when nothing in `names` matches at any tier.
 */
export function matchCommandTarget(names: string[], target: string, index = 0): number {
  const exact: number[] = [];
  const prefix: number[] = [];
  const contains: number[] = [];
  names.forEach((name, i) => {
    if (name === target) {
      exact.push(i);
    } else if (name.startsWith(target)) {
      prefix.push(i);
    } else if (name.includes(target)) {
      contains.push(i);
    }
  });
  for (const tier of [exact, prefix, contains]) {
    if (tier.length > 0) {
      // A negative index counts from the end of the tier (-1 = the last).
      return tier[index < 0 ? tier.length + index : index] ?? tier[0]!;
    }
  }
  return -1;
}

function isDisabled(el: Element): boolean {
  if (el instanceof HTMLButtonElement || el instanceof HTMLInputElement ||
      el instanceof HTMLSelectElement || el instanceof HTMLTextAreaElement) {
    return el.disabled;
  }
  return el.getAttribute('aria-disabled') === 'true';
}

function collectTargets(root: Element): UiProbeTarget[] {
  const targets: UiProbeTarget[] = [];
  root.querySelectorAll(INTERACTIVE_SELECTOR).forEach((el) => {
    const rect = el.getBoundingClientRect();
    targets.push({
      name: nameOf(el),
      tag: el.tagName.toLowerCase(),
      rect: { x: Math.round(rect.x), y: Math.round(rect.y), w: Math.round(rect.width), h: Math.round(rect.height) },
      disabled: isDisabled(el),
    });
  });
  return targets;
}

function collectSelects(root: Element): UiProbeSelect[] {
  const selects: UiProbeSelect[] = [];
  let index = 0;
  root.querySelectorAll('select').forEach((el) => {
    index += 1;
    const ariaLabel = el.getAttribute('aria-label');
    // A handful of `<select>`s in this app (e.g. the Appearance panel's
    // base-color-scheme and theme pickers) carry no aria-label or id at
    // all. `select#<n>` (1-based document order among selects currently on
    // screen) is a last-resort but STABLE name for those — stable because
    // each such screen only ever renders one fixed, ordered set of
    // anonymous selects, not because it would survive a reorder.
    const name = (ariaLabel && ariaLabel.trim()) || el.getAttribute('id') || `select#${index}`;
    selects.push({ name, optionCount: el.querySelectorAll('option').length });
  });
  return selects;
}

function collectDialogs(root: Element): string[] {
  const dialogs: string[] = [];
  root.querySelectorAll('[role="dialog"]').forEach((el) => {
    const ariaLabel = el.getAttribute('aria-label');
    if (ariaLabel && ariaLabel.trim()) {
      dialogs.push(ariaLabel.trim());
      return;
    }
    const heading = el.querySelector('h1, h2, h3, h4, h5, h6');
    dialogs.push((heading?.textContent ?? '').trim());
  });
  return dialogs;
}

function collectHeadings(root: Element): string[] {
  const headings: string[] = [];
  root.querySelectorAll('h1, h2, h3').forEach((el) => {
    const text = (el.textContent ?? '').trim();
    if (text) headings.push(text);
  });
  return headings;
}

/**
 * The text a computed `content` value draws, or `null` when it draws none: `"H2 "` -> `H2 `;
 * `none`, `normal` and `""` -> `null`. Only a single quoted string counts (counters and `attr()`
 * would need a fuller parser; no heading here uses them).
 */
export function headingMarkerText(content: string): string | null {
  const match = /^(["'])(.*)\1$/.exec(content.trim());
  return match && match[2] !== '' ? match[2]! : null;
}

function collectHeadingMarkers(root: Element): string[] {
  const markers: string[] = [];
  root.querySelectorAll('h1, h2, h3').forEach((el) => {
    const marker = headingMarkerText(window.getComputedStyle(el, '::before').content);
    if (marker !== null) markers.push(`${(el.textContent ?? '').trim()}: ${marker}`);
  });
  return markers;
}

/**
 * Best-effort screen label derived from the visible headings — every
 * catalog/panel screen renders its own name as an `<h2>` (see
 * `CharacterHubPage.tsx`'s `Mode` union and each screen's own header), so
 * this is a plain first-match lookup, not a parser. Returns undefined when
 * nothing recognizable is on screen (e.g. mid-transition).
 */
function deriveMode(headings: string[]): string | undefined {
  return headings.length > 0 ? headings[0] : undefined;
}

/** True when `rect` has size and lies inside every clip rect (half a pixel of rounding allowed). */
export function rectInside(rect: UiProbeRect, clips: UiProbeRect[]): boolean {
  if (rect.w <= 0 || rect.h <= 0) return false;
  const e = 0.5;
  return clips.every((c) => rect.x >= c.x - e && rect.y >= c.y - e && rect.x + rect.w <= c.x + c.w + e && rect.y + rect.h <= c.y + c.h + e);
}

function rectOf(el: Element): UiProbeRect {
  const r = el.getBoundingClientRect();
  return { x: r.x, y: r.y, w: r.width, h: r.height };
}

function clipsOf(el: Element): UiProbeRect[] {
  const clips: UiProbeRect[] = [{ x: 0, y: 0, w: window.innerWidth, h: window.innerHeight }];
  for (let a = el.parentElement; a; a = a.parentElement) {
    const style = window.getComputedStyle(a);
    if (style.overflowX !== 'visible' || style.overflowY !== 'visible') clips.push(rectOf(a));
  }
  return clips;
}

function collectBoxes(root: Element): UiProbeSnapshot['boxes'] {
  return Array.from(root.querySelectorAll('[data-testid]'), (el) => ({
    id: el.getAttribute('data-testid') ?? '',
    fullyVisible: rectInside(rectOf(el), clipsOf(el)),
  }));
}

function collectScrolling(root: Element): string[] {
  const names: string[] = [];
  root.querySelectorAll('*').forEach((el) => {
    if (el.scrollHeight <= el.clientHeight + 1) return;
    const overflowY = window.getComputedStyle(el).overflowY;
    if (overflowY !== 'auto' && overflowY !== 'scroll') return;
    names.push(el.getAttribute('data-testid') || el.classList[0] || el.tagName.toLowerCase());
  });
  return names;
}

function collectSelectedTabs(root: Element): string[] {
  const names = Array.from(root.querySelectorAll('[aria-selected="true"]'), nameOf);
  // shortcut: the sheet's top tab bar marks its tab by font weight only (no aria-selected), so a row of 3+
  // buttons with exactly one bold is read as a tab bar; drop this once that bar carries aria-selected.
  root.querySelectorAll('div:not([role="tablist"])').forEach((bar) => {
    const kids = Array.from(bar.children);
    if (kids.length < 3 || !kids.every((kid) => kid instanceof HTMLButtonElement)) return;
    const bold = kids.filter((kid) => Number(window.getComputedStyle(kid).fontWeight) >= 700);
    if (bold.length === 1) names.push(nameOf(bold[0]!));
  });
  return names;
}

// The probe's own commands; every other command is recorded (a timed tab's command time).
const PROBE_COMMANDS = new Set(['record_ui_probe', 'poll_ui_probe_command']);
const COMMAND_LOG_MAX = 300;
const commandLog: UiProbeCommandRecord[] = [];
let lastMutationAt = 0;

/** The command a Tauri IPC request goes to (`ipc://localhost/<cmd>`, `http://ipc.localhost/<cmd>` on Windows); null for any other fetch. */
export function ipcCommandOf(input: unknown): string | null {
  const url = typeof input === 'string' ? input : input instanceof URL ? input.href : (input as { url?: unknown } | null)?.url;
  const match = typeof url === 'string' ? /^(?:ipc:\/\/localhost|https?:\/\/ipc\.localhost)\/([^?#]+)/.exec(url) : null;
  return match ? decodeURIComponent(match[1]!) : null;
}

type FetchLike = (input: never, init?: never) => Promise<Response>;

/**
 * `fetchImpl` with each Tauri command it posts recorded in `log`: its start when sent, its end when its
 * answer's body has been read (or the request failed), then `onEnd`. The probe's own commands and any
 * other fetch pass through unrecorded.
 */
export function recordingFetch<F extends FetchLike>(fetchImpl: F, log: UiProbeCommandRecord[], onEnd: () => void): F {
  return ((input: never, init?: never) => {
    const cmd = ipcCommandOf(input);
    if (cmd === null || PROBE_COMMANDS.has(cmd)) return fetchImpl(input, init);
    const record: UiProbeCommandRecord = { cmd, start: Date.now() };
    log.push(record);
    if (log.length > COMMAND_LOG_MAX) log.splice(0, log.length - COMMAND_LOG_MAX);
    const done = () => {
      if (record.end != null) return;
      record.end = Date.now();
      onEnd();
    };
    return fetchImpl(input, init).then(
      (response) => {
        // Tauri reads the answer with one of these; the command ends when that read does.
        for (const read of ['json', 'text', 'arrayBuffer'] as const) {
          const original = response[read].bind(response) as () => Promise<unknown>;
          Object.defineProperty(response, read, { value: () => original().finally(done) });
        }
        return response;
      },
      (error: unknown) => {
        done();
        throw error;
      },
    );
  }) as F;
}

/**
 * Records each backend command's start and end, and reports when one ends (a command can end without
 * changing the DOM, and a pending one blocks a timed tab's settle). Tauri defines
 * `window.__TAURI_INTERNALS__.invoke` read-only, so the probe wraps the `fetch` that invoke's custom-protocol
 * IPC posts each command with.
 * shortcut: a command sent by Tauri's postMessage fallback (after a custom-protocol failure) is not recorded;
 * record it there too if a screen run ever shows that fallback in its log.
 */
function recordCommands(onEnd: () => void): void {
  try {
    window.fetch = recordingFetch(window.fetch.bind(window), commandLog, onEnd);
  } catch (error) {
    // The probe must never crash the app it observes: without the records a timed tab fails, nothing else does.
    console.warn('ui probe: backend commands are not recorded', error);
  }
}

function buildSnapshot(root: Element): UiProbeSnapshot {
  const headings = collectHeadings(root);
  return {
    ts: Date.now(),
    mode: deriveMode(headings),
    headings,
    headingMarkers: collectHeadingMarkers(root),
    bodyText: (root as HTMLElement).innerText ?? '',
    targets: collectTargets(root),
    selects: collectSelects(root),
    dialogs: collectDialogs(root),
    fieldValues: Array.from(root.querySelectorAll('textarea'), (el) => el.value),
    boxes: collectBoxes(root),
    scrolling: collectScrolling(root),
    selectedTabs: collectSelectedTabs(root),
    commands: commandLog.map((record) => ({ ...record })),
    mutatedAt: lastMutationAt,
  };
}

/** Every interactive element currently in the DOM, in document order -- the same set/order `collectTargets` reports. */
function collectInteractiveElements(): Element[] {
  return Array.from(document.body.querySelectorAll(INTERACTIVE_SELECTOR));
}

/**
 * A control's label: its aria-label, else the text of the `<label>` around it, else the aria-label of
 * the `role="group"` it sits in. Rows of buttons that all read "Move to" differ only here, a checkbox
 * has no other name, and a confirm button is told apart by its group ("Discard Dagger").
 */
function labelOf(el: Element): string {
  return (
    (el.getAttribute('aria-label') ?? '').trim() ||
    (el.closest('label')?.textContent ?? '').trim() ||
    (el.closest('[role="group"][aria-label]')?.getAttribute('aria-label') ?? '').trim()
  );
}

/** Resolves a command's `target`/`index` against the live DOM via `matchCommandTarget`. `null` when nothing matches. */
function findElementByName(target: string, index: number, by?: 'label' | 'testid'): { el: Element; matchedName: string } | null {
  // `testid`: any element with a data-testid, e.g. a selectable row that is no control and has no name of its own.
  const elements = by === 'testid' ? Array.from(document.body.querySelectorAll('[data-testid]')) : collectInteractiveElements();
  const names = elements.map(by === 'testid' ? (el: Element) => el.getAttribute('data-testid') ?? '' : by === 'label' ? labelOf : nameOf);
  const matchIndex = matchCommandTarget(names, target, index);
  if (matchIndex === -1) {
    return null;
  }
  return { el: elements[matchIndex]!, matchedName: names[matchIndex]! };
}

/**
 * Sets a form control's value through its native property setter, then
 * dispatches `input`/`change` — the two-step sequence React 18's own
 * controlled-input tracking needs to notice the change at all. Setting
 * `.value` directly (or through the React-patched setter the DOM exposes
 * once React has mounted) leaves React's internal "last known value" out of
 * sync, so the very next real keystroke-shaped event is the one that
 * appears to fire, not this one; going through the ORIGINAL, unpatched
 * prototype setter avoids that entirely.
 */
function setNativeValue(el: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement, value: string): void {
  const proto =
    el instanceof HTMLTextAreaElement
      ? HTMLTextAreaElement.prototype
      : el instanceof HTMLSelectElement
        ? HTMLSelectElement.prototype
        : HTMLInputElement.prototype;
  const setter = Object.getOwnPropertyDescriptor(proto, 'value')?.set;
  if (setter) {
    setter.call(el, value);
  } else {
    // No native setter found (should not happen for these three element
    // types) -- fall back to a plain assignment rather than throwing, so
    // the command still has a chance of working.
    (el as HTMLInputElement).value = value;
  }
  el.dispatchEvent(new Event('input', { bubbles: true }));
  el.dispatchEvent(new Event('change', { bubbles: true }));
}

/** Dispatches a real `keydown` then `keyup` `KeyboardEvent` for `keyName` on `document.activeElement` (falling back to `document`). */
function dispatchKey(keyName: string): void {
  const target: EventTarget = document.activeElement ?? document;
  const init: KeyboardEventInit = { bubbles: true, cancelable: true, key: keyName };
  target.dispatchEvent(new KeyboardEvent('keydown', init));
  target.dispatchEvent(new KeyboardEvent('keyup', init));
}

/**
 * Executes one queued `UiProbeCommand` against the real DOM and reports what
 * happened. Every op dispatches a genuine DOM event/method call (`el.click()`,
 * a native-setter-driven `input`/`change`, a real `KeyboardEvent`) -- never a
 * synthetic OS-level input event -- which is the whole point of this channel:
 * deterministic where `xdotool` under Xvfb+WebKitGTK is not (see this
 * module's own header comment).
 */
function executeCommand(cmd: UiProbeCommand): UiProbeLastCommand | Promise<UiProbeLastCommand> {
  try {
    switch (cmd.op) {
      case 'deleteCharacter': {
        // Harness cleanup (SD-36 F6d): a row that created a character deletes
        // it again through the app's own `delete_character` command -- the
        // same path Load Character's Delete button uses -- so even a
        // `--keep-data` run leaves only the seeded starter behind. The one
        // async op: the answer is reported once the command has actually
        // resolved, never before.
        const characterId = cmd.target ?? '';
        if (!characterId) {
          return { id: cmd.id, ok: false, error: 'deleteCharacter needs a character id in `target`' };
        }
        return loadDeleteCharacter(characterId).then(
          (response) => ({ id: cmd.id, ok: response.ok, error: response.error, matchedName: characterId }),
          (cause: unknown) => ({ id: cmd.id, ok: false, error: cause instanceof Error ? cause.message : String(cause) }),
        );
      }
      case 'click': {
        const found = findElementByName(cmd.target ?? '', cmd.index ?? 0, cmd.by);
        if (!found) {
          return { id: cmd.id, ok: false, error: `no element named '${cmd.target ?? ''}'` };
        }
        const { el, matchedName } = found;
        (el as HTMLElement).scrollIntoView({ block: 'center' });
        // A real user click focuses a text-entry control as part of the
        // mousedown that precedes it; `el.click()` alone dispatches only the
        // click event and does not reliably carry that side effect in this
        // webview (observed directly: a `type` command right after a `click`
        // on a search box's `<input>` found no focused element at all).
        // Focusing explicitly first makes `click` -> `type` behave like the
        // two-step user gesture it stands in for, for every field the runner
        // clicks before typing into.
        // A row with tabIndex (found by testid) takes focus too, so a following `key Enter` reaches it.
        if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement || el instanceof HTMLSelectElement || (el as HTMLElement).isContentEditable || (cmd.by === 'testid' && (el as HTMLElement).tabIndex >= 0)) {
          (el as HTMLElement).focus();
        }
        const at = Date.now();
        (el as HTMLElement).click();
        return { id: cmd.id, ok: true, matchedName, at };
      }
      case 'type': {
        // No `target`: types into whatever currently has focus, matching
        // `driver.sh type`'s own contract -- the runner always issues a
        // `click` step on the field first, exactly as it did for xdotool.
        const active = document.activeElement;
        // A rich-text editor (MDXEditor's contenteditable): the browser's own insertText edit at the caret,
        // which the editor takes as typing.
        if ((active as HTMLElement | null)?.isContentEditable) {
          // The probe's click has no coordinates; put the caret at the end, where a click below the text would.
          const selection = document.getSelection();
          selection?.selectAllChildren(active!);
          selection?.collapseToEnd();
          const inserted = document.execCommand('insertText', false, cmd.text ?? '');
          return inserted ? { id: cmd.id, ok: true, matchedName: nameOf(active!) } : { id: cmd.id, ok: false, error: 'the focused editor refused the text' };
        }
        if (
          !(active instanceof HTMLInputElement) &&
          !(active instanceof HTMLTextAreaElement) &&
          !(active instanceof HTMLSelectElement)
        ) {
          return { id: cmd.id, ok: false, error: 'no focused input/textarea/select to type into' };
        }
        setNativeValue(active, cmd.text ?? '');
        return { id: cmd.id, ok: true, matchedName: nameOf(active) };
      }
      case 'select': {
        const found = findElementByName(cmd.target ?? '', cmd.index ?? 0, cmd.by);
        if (!found || !(found.el instanceof HTMLSelectElement)) {
          return { id: cmd.id, ok: false, error: `no <select> named '${cmd.target ?? ''}'` };
        }
        const select = found.el;
        const wanted = cmd.text ?? '';
        const option = Array.from(select.options).find(
          (candidate) => candidate.text === wanted || candidate.value === wanted,
        );
        if (!option) {
          return { id: cmd.id, ok: false, error: `no option '${wanted}' in '${cmd.target ?? ''}'` };
        }
        setNativeValue(select, option.value);
        return { id: cmd.id, ok: true, matchedName: found.matchedName };
      }
      case 'key': {
        dispatchKey(cmd.key ?? '');
        return { id: cmd.id, ok: true };
      }
      case 'scroll': {
        window.scrollBy(0, cmd.index ?? 400);
        return { id: cmd.id, ok: true };
      }
      default:
        return { id: cmd.id, ok: false, error: `unknown op: ${String((cmd as { op: unknown }).op)}` };
    }
  } catch (cause: unknown) {
    return { id: cmd.id, ok: false, error: cause instanceof Error ? cause.message : String(cause) };
  }
}

/**
 * Starts the DOM command channel's polling loop: ask the Rust side
 * (`poll_ui_probe_command`) for one queued command, execute it if present,
 * then wait 100ms and poll again. Runs for the page's whole lifetime (this
 * hook is only ever installed once, from `main.tsx`, and never torn down) --
 * there is no cleanup path to wire it into.
 *
 * **Deliberately a self-rescheduling `setTimeout` chain, not `setInterval`.**
 * `setInterval(fn, 100)` fires `fn` every 100ms *regardless of whether the
 * previous call finished* -- it does not wait on the `invoke()` promise
 * inside. This webview's own documented IPC/paint latency varies wildly
 * (well under a second up to 60+ seconds for the same call in different
 * sessions -- see `run.mjs`'s own comments), so an interval-based poll can
 * queue a new `invoke('poll_ui_probe_command')` every 100ms while an earlier
 * one is still pending. Under real load this was observed to snowball into
 * an unbounded backlog of in-flight IPC calls that starved the whole
 * channel for tens of seconds at a stretch (`sendCommand` timeouts on
 * ordinary `key`/`click` commands, ten-plus rows in a row, self-resolving
 * only once nothing more was being sent) -- a self-inflicted flood, not a
 * genuine app hang. Scheduling the next poll only after the current one
 * settles caps in-flight polls at exactly one, so a slow round trip merely
 * delays the next poll instead of compounding with it.
 */
function startCommandChannel(onExecuted: (result: UiProbeLastCommand) => void): void {
  const pollOnce = () => {
    invoke<string | null>('poll_ui_probe_command')
      .then((raw) => {
        if (!raw) {
          return;
        }
        let cmd: UiProbeCommand;
        try {
          cmd = JSON.parse(raw) as UiProbeCommand;
        } catch {
          return;
        }
        return Promise.resolve(executeCommand(cmd)).then(onExecuted);
      })
      .catch(() => {
        // Same posture as record_ui_probe's own failure handling: never let
        // a probe-channel hiccup disturb the app it is observing.
      })
      .finally(() => {
        setTimeout(pollOnce, 100);
      });
  };
  pollOnce();
}

/**
 * Installs the probe. Safe to call unconditionally from `main.tsx` — it
 * checks `hasTauriRuntime()` itself and does nothing outside a real Tauri
 * window (e.g. `vite` alone, or a unit test importing this module).
 */
export function installUiProbe(): void {
  if (!hasTauriRuntime()) {
    return;
  }
  const root = document.getElementById('root');
  if (!root) {
    return;
  }

  // Observe `document.body`, not `#root` itself: several of this app's own
  // dialogs (ItemPickerModal, LevelUpDialog, SkillAllocationDialog,
  // ThemeBrowserModal — all `createPortal(..., document.body)`) mount as
  // DOM siblings of `#root`, not descendants of it. A `#root`-scoped
  // observer and snapshot would silently never see the Add Weapon/Armor/
  // Gear/Spell/Feat picker, the level-up dialog, the skill-allocation
  // dialog, or the theme browser — exactly the affordances this harness
  // exists to smoke-test. `document.body` contains `#root` as a subtree, so
  // nothing that would have been captured under the narrower scope is lost.
  const observedRoot: Element = document.body;

  let debounceHandle: ReturnType<typeof setTimeout> | null = null;
  // The DOM command channel's own last-executed-command result, echoed on
  // every subsequent report until the next command overwrites it -- the
  // runner correlates this against the command `id` it just sent.
  let lastCommand: UiProbeLastCommand | undefined;
  const report = () => {
    const snapshot = buildSnapshot(observedRoot);
    if (lastCommand) {
      snapshot.lastCommand = lastCommand;
    }
    invoke('record_ui_probe', { payload: JSON.stringify(snapshot) }).catch(() => {
      // The probe must never crash the app it is observing. A write
      // failure (e.g. CODEX_UI_PROBE_FILE unset outside a smoke run) is
      // silently ignored — the Rust side no-ops in that case too.
    });
  };

  const scheduleReport = () => {
    if (debounceHandle !== null) {
      clearTimeout(debounceHandle);
    }
    debounceHandle = setTimeout(report, 150);
  };

  recordCommands(scheduleReport);
  const observer = new MutationObserver(() => {
    lastMutationAt = Date.now();
    scheduleReport();
  });
  observer.observe(observedRoot, { attributes: true, characterData: true, childList: true, subtree: true });
  // A window resize moves boxes without a DOM mutation; the rows' `fullyVisible` / `noScroll` read them after one.
  window.addEventListener('resize', scheduleReport);

  // Initial fire so the very first screen (before any mutation happens) is
  // still captured.
  report();

  // DOM command channel: executing a command (e.g. `key Escape` against a
  // screen with nothing open) does not always produce a DOM mutation, so it
  // cannot rely on `scheduleReport`'s debounce to ever fire -- report
  // immediately, every time, so the runner's wait for `lastCommand.id`
  // reliably resolves instead of occasionally riding out to its own timeout.
  startCommandChannel((result) => {
    lastCommand = result;
    report();
  });
}

// Exported for the harness's own unit tests (target-name derivation and the
// command channel's name-matching tiers must not silently regress) — not
// part of the runtime's own call surface.
export const __testables = { nameOf, labelOf, deriveMode, matchCommandTarget, executeCommand };
