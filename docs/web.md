# The browser build

The port runs in a browser as WebAssembly (`wasm32-unknown-unknown`),
without Emscripten: winit draws into a `<canvas>`, wgpu renders with
WebGPU or WebGL2, cpal plays through WebAudio, and wasm-bindgen glues it
to the page. The editor is the same code as natively; only the start,
the files and the clock differ.

## Building

Needs the `wasm32-unknown-unknown` target, the `wasm-bindgen` CLI in
the version the crates pin (`wasm-bindgen = "=0.2.130"` in
`crates/openwgt/Cargo.toml` and `crates/platform/Cargo.toml`; the CLI
refuses a module from another version), clang and `llvm-ar` for QuickJS
(scripts in JavaScript, which is C, built for wasm32), and node with npm,
for the TypeScript compiler of `package.json` (`npm ci` installs it in
`node_modules/`):

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
npm ci
tools/build-web.sh            # release build into web/
tools/build-web.sh --debug    # quicker to build, slow to run
```

The script runs `cargo build -p openwgt --target wasm32-unknown-unknown`
and `wasm-bindgen --target web`, copies the page
(`crates/openwgt/web/index.html`), its web manifest and the icon next to
the output, and compiles the page's start (`crates/openwgt/web/main.ts`)
into it: `web/` holds `index.html`, `main.js`, `manifest.webmanifest`,
`icon.png`, `widget.js`, `widget_bg.wasm` and `snippets/` (the storage
code, `crates/openwgt/src/web.ts`, and the touch keyboard's field,
`crates/platform/src/web_text.ts`, for `platform::web`). `web/` is ignored by git.

The page's own code is TypeScript (strict). The two crates' `build.rs`
compile theirs with `tsc` when building for wasm32 (`cargo build` and
`cargo check --target wasm32-unknown-unknown` alike), into a `.js` beside
the `.ts` (`src/web.js`, `src/web_text.js`: ignored by git) that
`#[wasm_bindgen(module = ...)]` binds; they take `$TSC`, else
`node_modules/.bin/tsc`, else `tsc` on the PATH. Native builds don't run
it and don't need node. `npm run check` typechecks all three
(`tsconfig.json` beside each, sharing `tsconfig.base.json`).

Upgrading wasm-bindgen means changing the pin in both crates and
installing the matching CLI.

## The site

`.github/workflows/build.yml` builds the site on every push and puts it
on every release as `openwgt-web.zip`, without the CD's data (the
workflow fails if anything but the pages, the icon, the manifest, the
glue and the module is in the build):

```text
openwgt-web/index.html     the front page (crates/openwgt/web/front.html):
                           playing, the CD, the downloads, the source
openwgt-web/icon.png
openwgt-web/play/          the game: the build's index.html, main.js, widget.js,
                           widget_bg.wasm, snippets/, the manifest
```

Any static host serves it as it is. The project's own,
<https://gustavn.se/openwgt>, takes each release's zip from the site's
own repository; this one knows nothing of it.

## Serving and running

Any static HTTP server does; the module can't load from `file://`:

```sh
python3 -m http.server -d web 8000    # then open http://localhost:8000/
```

On the first start the page asks for the game's CD image: the Mac/PC CD's
`.iso` (the Swedish and French editions' too) or the OS/2 CD's
`WW1_01A.ISO`. **Play without the CD** (the query `?open`) skips it: the
game runs on the port's own packs, OpenWGFX, OpenWSFX and OpenWDATA,
built into the module. **Start** reads the image into memory and opens
the editor. Later starts skip the form and open the editor on the image
it kept. Options ▸ Settings ▸ **Change CD...** (after "Save changes?")
reloads the page into the form, which shows the kept image: **Start**
goes on with it, picking another file replaces it. The form's
**Enhancements** box is the Settings window's (on unless turned off),
kept in the browser's `settings.ini` the moment it's ticked or unticked,
so it holds for Play without the CD too. If the kept image no longer
reads or opens, the form asks for one again. The page never fetches or
sends the CD's data: the image comes from the player.

Playing without the CD lasts: after the form's **Play without the CD**
or Options ▸ Settings ▸ **Play without the CD**, later visits go on
without it too, the stored image kept but unused, until a CD is started
from the form (Change CD... brings the form back). The packs then come
in the language picked before, else the browser's; the CD's language
isn't kept for them. The page's other options and its widget link stay
through these reloads.

The form and the page's other words (the hint to turn a phone, the
status line, a touch screen's text box) are in the browser's language
if the port speaks it, English otherwise, and once the game starts in
the game's; the form's list picks the language **Play without the CD**
starts in (`?open&lang=`), remembered in the browser's `localStorage`.
Settings ▸ Language switches the game at once, without reloading the
page: the address becomes `?open&lang=` (its other options and its
hash kept, `history.replaceState`), so that a reload or a bookmark plays
in that language too, and the choice is remembered the same way.

A browser won't let a page play sound before a click or key press: the
`AudioContext` is resumed on every click or key press
(`platform::audio::resume`), so the sound starts with the first.

## Phones and tablets

The first finger down is the mouse, its left button held; a finger held
still for 0.65 s is a double click (a part's settings), except while the
widget runs, where it's a held button. A tapped text field (a dialog's,
or the file name) is edited in the browser's own text box over the game,
with the device's keyboard, its letters and corrections; OK hands the
text back. While a running widget has a Keypress, a hidden text field on
the page has the focus after a touch, which brings up the keyboard;
what's typed into it becomes the game's key presses.

The page fills what's visible of the screen (`100dvh`), and the keyboard
shrinks it instead of covering it (`interactive-widget=resizes-content`),
so the game lays out above it. Pull-to-refresh, the page's bounce and a
held finger's menu are off. Added to the home screen, the game starts
full screen and in landscape (`manifest.webmanifest`); Options ▸
Settings ▸ **Full screen** does the same in the browser.

## Storage

`web.ts` keeps the files in the browser's IndexedDB (database
`openwgt`): the CD image as the `Blob` the file input gave
(IndexedDB keeps it without reading it into memory), and the port's own
files, mounted at `/storage` (`platform::storage::WEB_STORAGE`): the
widgets the player saves, `WIDGET.INI` (the solved puzzles) and
`settings.ini`. The editor's file dialogs start and stay there.

Three small marks are kept outside it: `localStorage["openwgt-lang"]`, the
language the start form's list (or Settings ▸ Language) picked for
playing without the CD; `localStorage["openwgt-no-cd"]`, set when the
player chose to play without the CD, so that later visits do so too
until a CD is started from the form; and
`sessionStorage["openwgt-change-cd"]`, which Change CD... sets for the
reload into the start form, and the form clears.

Widgets also come and go as files of the player's (`editor::download`):

- A file dropped onto the page opens like File ▸ Open, after "Save
  changes?" (`platform::web::watch_drops` reads it). It has no path, so
  the title shows its name and Save goes to Save As with that name, into
  the storage. Natively a file dropped onto the window opens the same
  way, and Save writes back to it.
- File ▸ **Save to Download** hands the widget to the browser as a
  download under its name (`WIDGET.WGT` while untitled), as Save would
  write it; it doesn't count as saved, and the storage is left alone.
  Greyed for a puzzle, which only Save As makes a widget of.
- File ▸ **Download a Widget...** picks a widget in the storage, or one
  of the CD's samples, and downloads it.

These two items are the port's own (commands `0x9001`, `0x9002`), added
after Save Into a Stand-Alone Widget only in the browser.

## Widget links

A widget fits in a link (`engine::link`): the page with the widget in
its fragment, which the browser never sends to the server, so the site
still never sees a widget.

```
https://gustavn.se/openwgt/play/#n=CLOCK.WGT&w=Ae1a…
```

`n` is the widget's name (optional, percent-encoded); `w` is base64url,
without padding, of a format byte and the `.WGT` as Save writes it.
Format 1 is raw deflate (`miniz_oxide`; `zlib` with `wbits=-15` makes
the same). A widget's pictures and sounds are the CD's, which whoever
opens the link has too, so the CD's samples are links of 2 to 23 KB,
most 3 to 5; each Recorder adds its 40000-sample recording, which
barely compresses. Browsers take that; chats with a message limit may
not.

- File ▸ **Copy Link to Widget** puts the link to the widget on the
  clipboard, as Save would write it, and says how long it is. In the
  browser the link points at the page it was made on, natively at the
  site's. It doesn't count as saved; greyed for a puzzle, as Save to
  Download is.
- File ▸ **Open Widget Link** (Ctrl+V, Shift+Insert) opens the link on
  the clipboard as a dropped widget (Save goes to Save As with its
  name), after "Save changes?". Its command is MFC's `ID_EDIT_PASTE`
  (`0xe125`), which the CD's accelerators already give those keys and
  the original left unused. The browser may ask before letting the page
  read the clipboard; white space in the link (a chat's line breaks) is
  ignored.
- Opened with a link as its address, the page opens the widget once the
  CD is in, as `?MYWIDGET.WGT` does; a link pasted into the address bar
  of the open page opens too. Natively a link is an argument like a
  widget's file (`openwgt CD.iso 'https://…#w=…'`).

The clipboard is `platform::clipboard`: arboard natively (X11, Wayland
where the compositor offers data control, Windows, macOS),
`navigator.clipboard` in the browser, which the page only has over
HTTPS or from `localhost`. Both items are the port's own, on every
platform, after the download items (natively after Save Into a
Stand-Alone Widget).

## Options

The page's query string takes the command line's options without their
`--`: `?no-audio`, `?ui-scale=2`, `?open` (no CD), `?opengfx`,
`?opensfx` and `?opendata` (the port's own graphics, sounds and data
with the CD, the built-in packs; a folder after `=` means nothing
there), `?lang=CODE` such as `?lang=en`, `?lang=sv`, `?lang=fr` or
`?lang=de` (the packs' language without a CD; else the one Settings ▸ Language picked, else the
browser's), `?relay=URL` (the network parts' relay,
[net-parts.md](net-parts.md)). A `.WGT` name opens that widget from the
storage (`?MYWIDGET.WGT`). `--overrides`, `--export` and the window's size mean
nothing there. A bad option stops the page with the reason shown at the
bottom. What the port would print on the terminal goes to
the browser's console.
