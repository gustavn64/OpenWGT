# OpenWDATA: the port's own data

OpenWDATA is everything Widget Workshop reads from its CD besides the
pictures (OpenWGFX, `tools/opengfx`) and the sounds (OpenWSFX,
`tools/opensfx`): the dialogs, the menu, the messages, the parts' texts
and tables, the palette, the help, the puzzles and the sample widgets.
With the three packs OpenWGT runs with no CD at all (`openwgt --open`,
and what it does when no CD is given or found), as OpenTTD runs on
OpenGFX, OpenSFX and OpenMSX.

The pack is built into the program from `crates/engine/opendata`
(`engine::opendata`):

```text
<MODULE>/<type>/<id>.bin   resources in the game's own formats, in the
                           overrides' layout (engine::assets)
WIDGET.PZL                 the puzzles (formats::pzl)
HELP.TXT                   the help (formats::helptext)
samples/<NAME>.WGT         the sample widgets
```

`openwgt --opendata=DIR` reads a folder in the same layout instead.

## Sources

| here | what | built by |
|---|---|---|
| `src/palette.json` | the 256 colours | `build.py` |
| `src/tables.json` | the parts' tables: knots (1014), points and rects where the code draws and clicks (1010–1013), each part's numbers (1021) | `build.py` |
| `src/dialogs/<id>.json` | every dialog's layout and labels | `build.py` |
| `src/menus.json`, `src/accelerators.json` | the menu bar and its shortcuts | `build.py` |
| `src/strings.json` | the messages, prompts and the tray's help lines | `build.py` |
| `src/combos.json` | the drop-down lists' choices | `build.py` |
| `src/texts/<MODULE>/<id>.txt` | the parts' descriptions (1000–2046) and construction tips (3000–4046), the About box's credits (10000) | `build.py` |
| `help/HELP.TXT` | the help, in OpenWGT's help format | copied by `build.py` |
| `samples/*.txt`, `puzzles/*.txt` | the sample widgets and the puzzles, as recipes | `cargo run -p engine --example recipe -- tools/opendata crates/engine/opendata` |

```sh
nix develop
python3 tools/opendata/build.py                  # src/ and help/ into the pack
cargo run --release -p engine --example recipe -- tools/opendata crates/engine/opendata
cargo run --release -p engine --example recipe -- --parts   # every part's knots
```

`build.py --verify EXPORT` compares the built resources with a CD's
(`openwgt --export=EXPORT CD.iso`): every format but the texts must come
out byte for byte the same, which is what keeps saved widgets, the
parts' wiring and the dialogs working as the game expects.

## English

The parts are called by their names in the tray (strings 2501–2564), in
the dialogs, the texts and the help alike: AND Gate (OR, XOR, NOT),
Keypress, Numeric Keypad, Converter, Two-way Splitter, Win / Lose
Checker.

## Swedish

The Swedish pack, `crates/engine/opendata-sv`, is built from the same
sources with `sv/` over them: `sv/src/` holds the texts that differ
(strings, menus, the drop-down lists, every dialog, the parts' texts),
`sv/help/HELP.TXT` the help, `sv/samples/` and `sv/puzzles/` the
recipes with Swedish labels. The tables, the palette and the layout are
shared.

```sh
python3 tools/opendata/build.py --lang sv
cargo run --release -p engine --example recipe -- \
    --data crates/engine/opendata-sv tools/opendata/sv crates/engine/opendata-sv
```

The words follow one glossary, shared with OpenWGFX's Swedish pictures
and the port's own words (`engine::lang`):
widget uppfinning, part del, puzzle pussel, parts tray verktygslåda,
the tray's folder flik (with its pages, sida), worksheet arbetsyta, wire
sladd, knot kontakt, joint knutpunkt, the tools pekaren, saxen and
handen, GO/STOP START/STOPP, ON/OFF PÅ/AV, YES/NO JA/NEJ,
AND/OR/XOR/NOT OCH/ELLER/XELLER/INTE (OCH-grind, ...), Preset/Custom
Förval/Eget, the scientist Doc, the CD skivan (Byt skiva..., Spela utan
skivan, Widget Workshop-skivan), CD image skivavbildning, the Settings
window Inställningar.
The parts reckon in meters, km/h and kilograms, as in the Swedish
edition (`engine::gadgets::science::Physics`), so the texts do, with
spaces between thousands and a decimal comma: 8 848 m, 0,17 g.

## French

The French pack, `crates/engine/opendata-fr`, is built the same way from
`fr/` (`fr/src/`, `fr/help/HELP.TXT`, `fr/samples/`, `fr/puzzles/`):

```sh
python3 tools/opendata/build.py --lang fr
cargo run --release -p engine --example recipe -- \
    --data crates/engine/opendata-fr tools/opendata/fr crates/engine/opendata-fr
```

Its terms follow the French edition's (Eurêka, le Laboratoire du savant
fou) where it has them; its sentences are the port's own, as everywhere
(the French CD's strings aren't copied), and so are the port's own words
(`engine::lang`). The game says *tu*. The glossary, shared with
OpenWGFX's French pictures and `engine::lang`:
widget Eurêka (un Eurêka, des Eurêkas), part pièce, puzzle problème,
parts tray fenêtre à outils, worksheet zone de travail, wire connexion,
joint jonction, knot borne, input/output entrée/sortie, control box boîte
de contrôle, settings réglages, YES/NO OUI/NON, TRUE/FALSE VRAI/FAUX,
AND/OR/XOR/NOT ET/OU/XOU/INV (Porte ET, ...); GO/STOP and ON/OFF stay,
as in the edition. Also: the tray's folder dossier (with its pages,
page), the tools Pointeur, Ciseaux and Main, Preset/Custom
Liste/Au choix, save enregistrer (never sauvegarder), clipboard
Presse-papiers, stand-alone widget Eurêka indépendant, the scientist Doc,
the CD le CD (Changer de CD..., Jouer sans le CD, CD de Widget Workshop),
CD image image du CD, the Settings window Paramètres (a part's settings
are its réglages). French typography: a no-break space (U+00A0, 0xA0 in
Windows-1252, which every font draws as a space and no line breaks at)
before `:`, `;`, `!` and `?`, so that a wrapped line never starts with
one; not in an English title (Widget Workshop: A Mad Scientist's
Laboratory).
The parts reckon in meters, km/h and kilograms, as in the edition, so
the texts do: 8 848 m, 0,17 g, 39 889 km/h. The help and the
worksheet's labels can't show œ, so the pack writes *oe* throughout
(Coeur), as the edition does.

The French edition's dialogs have layouts of their own; the pack keeps
OpenWDATA's (shared by every language), with labels that fit them.

## German

The German pack, `crates/engine/opendata-de`, is built the same way from
`de/`. There was never a German edition: every German text is the
port's own, translated from the English sources with the Swedish and
French as references. The game says *du*. The style guide and the
glossary, shared with OpenWGFX's German pictures
(`tools/opengfx/words/de.json`) and `engine::lang`, are in
[de/GLOSSARY.md](de/GLOSSARY.md): widget Erfindung, part Bauteil, puzzle
Rätsel, parts tray Baukasten, worksheet Arbeitsfläche, wire Kabel, knot
Anschluss, joint Knotenpunkt, GO/STOP LOS/STOPP, ON/OFF EIN/AUS, UND-,
ODER-, XOR-, NICHT-Gatter, Preset/Custom Vorgabe/Eigene. The parts reckon
in meters, km/h and kilograms, as in the Swedish pack, and the texts
write German numbers: a decimal comma and a no-break space (U+00A0)
between thousands, 8 848 m, 0,17 g; „…“ quotes and a spaced en dash.

## Adding a language

Every language is a set of folders named by its code (ISO 639-1, such as
`da`; ISO 639-3 where there's none, such as `non`) and one line in
`crates/engine/src/lang/mod.rs`. The build scripts find the folders, the
engine embeds whatever packs are built (`crates/engine/build.rs`), and
the tests check every language in `Lang::ALL`. For a language `xx`:

1. **The port's own words**: `crates/engine/src/lang/xx.rs`, a copy of
   `sv.rs` with every right-hand side translated. It holds only
   `pub(super) fn words(en: &str) -> Option<&'static str>` with the same
   keys in the same order (the test
   `lang::tests::every_language_covers_the_same_words` checks
   that, and that `{}`, `\n`, `\t` and `&` stay).
2. **The registration**: one line in the `languages!` list in
   `crates/engine/src/lang/mod.rs`, after the others (the place in the
   list is the stored index, so it only grows):
   `Xx => xx { code: "xx", name: "<endonym>", langid: Some(0x..) },` with
   the Windows primary language id where there is one (none for a
   historical language: leave `langid` out), `aliases: &["..."]` for
   other codes that should pick it (Norwegian: `no` and `nn` pick
   `nb`), `experimental: true` for one the Settings list marks so, and
   `numbers: ('.', ',')` if its texts group thousands with something
   other than a space or don't write a decimal comma (thousands
   separator, then decimal separator; the default is `(' ', ',')`, and
   a no-break space always counts as a thousands separator; the test
   `the_packs_presets_say_what_the_tables_hold` reads the presets'
   numbers by it). A `cancel` word is only for the languages a CD came
   out in. The name is the language's own, as the Settings window lists
   it.
3. **OpenWDATA**: `tools/opendata/xx/` exactly as `sv/`: `src/strings.json`,
   `src/menus.json`, `src/combos.json`, every dialog in `src/dialogs/`,
   every text in `src/texts/`, `help/HELP.TXT`, `samples/*.txt` and
   `puzzles/*.txt` (only `label`, `title` and `text` lines translated),
   and `GLOSSARY.md`, the language's style guide and glossary. Strings
   59136 to 59141 stay English (left out of `strings.json`). Every
   help names the languages in its Settings topic (the keywords, the
   language button, OpenWDATA): add the new one there in every
   `HELP.TXT` (English, `sv/`, `fr/`, ...), which changes those packs too.
4. **The port's parts**: `tools/openparts/xx/src/` and
   `tools/opennet/xx/src/`, as their `sv/` (the parts' names, dialogs,
   Doc texts; `opennet` also `words.txt`, the channel names' words).
5. **The picture words**: `tools/opengfx/words/xx.json`, the keys of
   `words/sv.json` (a key left out stays English), the network parts'
   SEND/RECEIVE among them (`tools/opennet/draw.py` reads them here).
   Three pictures draw their words in small pixel fonts: IN/OUT in
   `TINY_FONT` (`sheets/chrome.py`), ON/OFF and AM/PM in `GLYPHS`
   (`sheets/_numbers_kit.py`), HEADS/TAILS in `_G`
   (`sheets/_science_kit.py`). Each needs a glyph for every letter of
   its words: add the missing ones (that doesn't change the other
   languages' pictures; an accented capital follows Å's or Ú's), and
   the test `every_picture_word_has_its_pixel_letters` checks it.
6. **Build the packs** (in `nix develop`):
   ```sh
   python3 tools/opendata/build.py --lang xx
   cargo run --release -p engine --example recipe -- \
       --data crates/engine/opendata-xx tools/opendata/xx crates/engine/opendata-xx
   python3 tools/openparts/build.py
   python3 tools/opennet/build.py
   python3 tools/opennet/draw.py
   tools/opengfx/make.py EXPORT --lang xx
   cargo run --release -p engine --example render_parts -- EXPORT PARTS-XX \
       --overlay crates/engine/opengfx-xx --data crates/engine/opendata-xx --lang xx
   tools/opengfx/make.py EXPORT --lang xx --parts PARTS-XX
   ```
   (`EXPORT` as in `tools/opengfx/README.md`). The other languages' packs
   must come out byte for byte as they were: `git status` shows nothing
   for them.
7. **The web page**: `crates/openwgt/src/web.js` (the start form's words
   `XX` in `WORDS`, and `TURN`, `LANGUAGE`), the `<option>` in
   `crates/openwgt/web/index.html`, the link and the feature list in
   `crates/openwgt/web/front.html`, the lists in `README.md` and
   `docs/web.md`, and a section here.
8. **Test**: `cargo test --release --locked --workspace`. For every
   language it checks that each overlay has every text of the English
   sources and nothing else, none empty; that dialogs keep their
   controls, ids and layout and only the labels differ; the same
   `%s %d %1 {}` placeholders and as many `&` mnemonics, with no two
   alike in one menu or dialog where the English has none; that
   shortcuts and code-like texts (`Pic1004`, input filters, a radio's
   group digit) stay; Windows-1252 throughout; that every bundled font
   draws every character used; that every dialog label fits its control
   (`editor::dialog::tests::every_label_fits_in_every_language`); and
   that the built pack loads and says its language. Then look at the
   game in the language (Settings ▸ Language): the editor with the tray,
   the parts' settings, the help, a puzzle.

No code names a language but the CD editions' (English, Swedish,
French). What the code takes from a language comes from its own files:
the port's parts' names and words (Sender 2565, Receiver 2566,
Oscilloscope 2567, Scripted Part 2568, BUSY, the channel label in dialog
2900, Automatic in dialog 2902) from `tools/opennet/xx/src` and
`tools/openparts/xx/src`, which the tests read back; the number format
from the registration's `numbers`. The units are metric for every
language without an edition of its own: the physics (`Physics::of`),
the mouse's centimeters and the hearts' kilograms are the Swedish
pack's, so a pack's texts give its numbers as `sv/` does.

Texts are Windows-1252: a letter outside it (ǫ, ƿ, ȝ, macrons, ő) has to
be written another way; every bundled font draws all of Windows-1252
but `ƒ` (Þ ð Ð Á Ö, Œ, „ “ – ...), which the tests check. The picture sheets' small pixel
fonts have only the letters their words need: step 5. A language without a CD edition says its code in
string 0x7F00 of its pack (`build.py` writes it), which is how the engine
knows a pack's language.

## Rules

- **The numbers are the game's interface.** Knot places, the code's
  points and rectangles, dialog layouts and control ids, string and
  dialog ids are what the code and every saved widget rely on; they
  stay as they are.
- **Every text is the project's own.** Descriptions, tips, messages,
  labels, the help, the puzzles and the samples are written for OpenWGT,
  in its own words; no prose of the original's. Very short generic UI
  words (OK, Cancel, Open..., a part's plain name, units) aren't anyone's.
- **Some texts are code.** A dialog's `Pic1004` names a picture sheet, an
  edit field's text like `5#` is its input filter, a drop-down list's
  choices are taken by their place (the numbers in them only say what
  the part's table holds there), `%s`/`%d` and `&` mnemonics are the
  code's: keep them as they are.
- **Labels fit their controls.** A dialog control's rectangle is in
  dialog units (about 4 to a character across in MS Sans Serif 8).

`extract.py` read the first sources from the CD; it's not run again
(it would overwrite the project's texts with the CD's).
