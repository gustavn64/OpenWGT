// A touch screen's keyboard and text box, for src/web.rs (build.rs
// compiles this to web_text.js beside it): a hidden text field that has
// the focus while the game wants key presses, what's typed into it
// turned into the game's key presses (Windows' virtual-key codes), and
// the browser's own text box for editing a text field's text.

const KEEP = "~~";
const SPECIAL: Partial<Record<string, number>> = { Backspace: 8, Tab: 9, Enter: 13, Escape: 27, End: 35, Home: 36,
  ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Delete: 46 };
const SHIFTED_DIGITS = ")!@#$%^&*(";
// A character's virtual-key code, and whether Shift is held for it.
const PUNCT: Partial<Record<string, [number, boolean]>> = { " ": [32, false], ".": [0xbe, false], ",": [0xbc, false],
  "-": [0xbd, false], "_": [0xbd, true], "/": [0xbf, false], "\\": [0xdc, false], ":": [0xba, true],
  ";": [0xba, false], "'": [0xde, false], "=": [0xbb, false], "+": [0xbb, true], "[": [0xdb, false],
  "]": [0xdd, false], "~": [0xc0, true], "\n": [13, false] };
let field: HTMLInputElement | null = null, canvas: HTMLCanvasElement | null = null, wanted = false, touched = -1e9;
// The key presses since text_take: (virtual-key code, pressed) pairs.
let keys: number[] = [];

function key(vk: number, shift: boolean): void {
  if (shift) keys.push(16, 1);
  keys.push(vk, 1);
  if (shift) keys.push(16, 0);
  setTimeout(() => keys.push(vk, 0), 80);
}
function typed(c: string): void {
  const code = c.charCodeAt(0);
  if (c >= "a" && c <= "z") return key(code - 32, false);
  if (c >= "A" && c <= "Z") return key(code, true);
  if (c >= "0" && c <= "9") return key(code, false);
  const d = SHIFTED_DIGITS.indexOf(c);
  if (d >= 0) return key(48 + d, true);
  const p = PUNCT[c];
  if (p) key(p[0], p[1]);
}
function reset(field: HTMLInputElement): void {
  field.value = KEEP;
  try { field.setSelectionRange(KEEP.length, KEEP.length); } catch (_) {}
}
function changed(field: HTMLInputElement): void {
  const v = field.value;
  let same = 0;
  while (same < KEEP.length && same < v.length && v[same] === KEEP[same]) same++;
  for (let i = same; i < KEEP.length; i++) key(8, false);
  for (const c of v.slice(same)) typed(c);
  reset(field);
}
function focus(field: HTMLInputElement): void {
  field.focus({ preventScroll: true });
  reset(field);
}
export function text_setup(c: HTMLCanvasElement): void {
  if (field) return;
  canvas = c;
  const f = document.createElement("input");
  field = f;
  f.type = "text";
  for (const [k, v] of [["autocomplete", "off"], ["autocapitalize", "off"], ["autocorrect", "off"],
      ["spellcheck", "false"], ["aria-hidden", "true"], ["tabindex", "-1"]]) f.setAttribute(k, v);
  f.style.cssText = "position:fixed;left:0;bottom:0;width:1px;height:1px;opacity:0;border:0;" +
    "padding:0;margin:0;font-size:16px;pointer-events:none";
  document.body.appendChild(f);
  reset(f);
  f.addEventListener("input", (e) => { if (!(e instanceof InputEvent && e.isComposing)) changed(f); });
  f.addEventListener("compositionend", () => changed(f));
  f.addEventListener("keydown", (e) => {
    const vk = SPECIAL[e.key];
    if (vk !== undefined) { e.preventDefault(); key(vk, false); return; }
    // A keyboard's shortcuts (Ctrl+S) still reach the game.
    if ((e.ctrlKey || e.metaKey) && e.key.length === 1) {
      const c = e.key.toUpperCase().charCodeAt(0);
      if ((c >= 65 && c <= 90) || (c >= 48 && c <= 57)) {
        e.preventDefault();
        keys.push(17, 1, c, 1, c, 0, 17, 0);
      }
    }
  });
  c.addEventListener("pointerup", (e) => {
    if (e.pointerType === "mouse") return;
    touched = performance.now();
    if (wanted) focus(f);
  });
}
export function text_want(on: boolean): void {
  if (!field || on === wanted) return;
  wanted = on;
  if (on) {
    if (performance.now() - touched < 1500) focus(field);
  } else if (document.activeElement === field) {
    field.blur();
    if (canvas) canvas.focus({ preventScroll: true });
  }
}
let edited: string[] = [];
// The Cancel button's word by the page's language (its `lang`).
const CANCEL: Partial<Record<string, string>> = { sv: "Avbryt", fr: "Annuler" };
// A text field tapped on a touch screen: the browser's own text box over
// the game, with the field's text, so the device's keyboard (its letters,
// corrections and selection) edits it; OK hands it back. Cancel is in
// the page's language (its `lang`, the game's: the widget crate's web.ts).
export function text_edit(text: string, multiline: boolean, max: number): void {
  const back = document.createElement("div");
  back.style.cssText = "position:fixed;inset:0;z-index:10;display:flex;align-items:flex-start;" +
    "justify-content:center;padding-top:8vh;background:rgba(0,0,0,.35)";
  const form = document.createElement("form");
  form.style.cssText = "box-sizing:border-box;width:min(92vw,32em);padding:12px;background:#c0c0c0;" +
    "border:2px solid;border-color:#fff #000 #000 #fff;font:16px system-ui,sans-serif";
  const field = multiline ? document.createElement("textarea") : document.createElement("input");
  if (field instanceof HTMLTextAreaElement) field.rows = 5;
  field.value = text;
  if (max > 0) field.maxLength = max;
  field.style.cssText = "box-sizing:border-box;width:100%;padding:6px;font:16px system-ui,sans-serif";
  const row = document.createElement("div");
  row.style.cssText = "display:flex;justify-content:flex-end;gap:8px;margin-top:10px";
  const button = (label: string, type: "button" | "submit"): HTMLButtonElement => {
    const b = document.createElement("button");
    b.type = type;
    b.textContent = label;
    b.style.cssText = "min-width:6em;padding:.4em 1em;font:16px system-ui,sans-serif";
    return b;
  };
  const cancelWord = CANCEL[document.documentElement.lang] || "Cancel";
  const cancel = button(cancelWord, "button"), ok = button("OK", "submit");
  row.append(cancel, ok);
  form.append(field, row);
  back.append(form);
  document.body.append(back);
  const close = (keep: boolean): void => {
    if (keep) edited.push(field.value);
    back.remove();
    if (canvas) canvas.focus({ preventScroll: true });
  };
  form.addEventListener("submit", (e) => { e.preventDefault(); close(true); });
  form.addEventListener("keydown", (e) => { if (e.key === "Escape") close(false); });
  cancel.addEventListener("click", () => close(false));
  back.addEventListener("pointerdown", (e) => { if (e.target === back) close(false); });
  field.focus();
  if (!multiline) field.select();
}
export function text_edited(): string[] {
  const e = edited;
  edited = [];
  return e;
}
export function coarse_pointer(): boolean {
  return window.matchMedia("(pointer: coarse)").matches;
}
export function text_take(): Int32Array {
  const k = keys;
  keys = [];
  return new Int32Array(k);
}
