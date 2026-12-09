# OpenWGT German (de): style guide and glossary

The reference for every German text of OpenWGT: the OpenWDATA overlay
(this folder), the port's own words (`crates/engine/src/lang/de.rs`), the
picture words (`tools/opengfx/words/de.json`) and the network and open
parts' overlays (`tools/opennet/de`, `tools/openparts/de`). A recurring
term that isn't listed here is added here.

There was never a German edition of Widget Workshop. Everything is
translated from the project's own English texts, with the Swedish and
French overlays as references for meaning, tone and what is translated
and what is kept. No prose of any commercial edition or other product is
copied.

## Address, tone, typography

- The game says **du** (lowercase: du, dich, dir, dein); instructions in
  the singular imperative: Klicke, Ziehe, Drücke, Wähle, Öffne,
  Speichere, Verbinde, Probiere; Sieh, Nimm, Gib, Lies. Menu items and
  buttons use the usual Windows infinitives (Öffnen, Speichern,
  Abbrechen, Rückgängig).
- Friendly, lively, a bit funny, never babyish or bureaucratic: the game
  is for children of about 8 to 14. Short sentences, correct technical
  meaning.
- Spelling after the 2006 reform (Duden); ß where it belongs; umlauts
  always written.
- Quotation marks „…“ (U+201E, U+201C), inner ‚…‘ (U+201A, U+2018).
  Dash: an en dash with spaces, " – " (U+2013). Ellipsis in prose "…"
  (U+2026); menu items and buttons that open a dialog keep the three dots
  "..." as the English has them. No space before ! ? : ;.
- Numbers: decimal comma (0,17 g; 1,8 m); thousands grouped by a no-break
  space U+00A0 (8 848 m, 27 200 km/h) from five digits on, and in
  four-digit numbers beside bigger ones. Units are metric, as in the
  Swedish pack: m, km, km/h, kg, g, cm, °C, with the Swedish numbers (they
  are what the parts' tables hold), not the English imperial ones.
  Times 12:30.
- Compounds per Duden, written together or with a hyphen: UND-Gatter,
  LOS-Knopf, Widget-Workshop-CD, CD-Abbild, Rechtsklick.
- Every character must be in Windows-1252 (ä ö ü Ä Ö Ü ß „ “ ‚ ‘ – … are);
  no other typographic characters, no emoji.

## Glossary

| English | German |
|---|---|
| widget (the player's invention) | Erfindung (die Erfindung, deine Erfindung) |
| Widget Workshop (the title) | stays Widget Workshop; "A Mad Scientist's Laboratory" stays English as part of the title |
| part | Bauteil (das); in compounds -teil: Anzeigeteile |
| puzzle | Rätsel |
| parts tray | Baukasten |
| the tray's folder / its page | Reiter / Seite |
| worksheet | Arbeitsfläche |
| wire | Kabel |
| knot (a part's plug point) | Anschluss (Eingang / Ausgang) |
| joint (a bend or junction in a wire) | Knotenpunkt |
| input / output | Eingang / Ausgang (E / A on the settings' arrows) |
| signal / value | Signal / Wert |
| Control Box | Steuerpult |
| the tools: Pointer, Cut, Move | Zeiger, Schere, Hand |
| GO / STOP | LOS / STOPP (LOS-Knopf, STOPP-Knopf) |
| ON / OFF | EIN / AUS (in running text also an/aus, einschalten/ausschalten) |
| YES / NO | JA / NEIN (buttons &Ja / &Nein) |
| TRUE / FALSE | WAHR / FALSCH |
| AND / OR / XOR / NOT | UND / ODER / XOR / NICHT; UND-Gatter, ODER-Gatter, XOR-Gatter (Exklusiv-ODER), NICHT-Gatter |
| logic gate | Logikgatter, Gatter |
| relay / switch / sensor | Relais / Schalter / Sensor |
| button (on screen, on a part) | Knopf (Schaltfläche only where the Windows term is needed) |
| Preset / Custom | Vorgabe / Eigene |
| the scientist Doc | Doc (der Doc), a „verrückter Wissenschaftler“ |
| CD / CD image | die CD (CD wechseln..., Ohne CD spielen, Widget-Workshop-CD) / CD-Abbild |
| Settings (the window) | Einstellungen; a part's settings: die Einstellungen des Bauteils |
| save / load / open / Save As | speichern / laden / öffnen / Speichern unter |
| clipboard | Zwischenablage |
| stand-alone widget | eigenständige Erfindung |
| sample widget | Beispielerfindung (Beispiele) |
| help / contents / index / help topics | Hilfe / Inhalt / Index / Hilfethemen |
| message (box) | Meldung |
| sticker / label (text on the worksheet) | Aufkleber / Beschriftung |
| click / double-click / right-click / drag | klicken / doppelklicken / mit der rechten Maustaste klicken (Rechtsklick) / ziehen |
| run / halt a widget | laufen lassen, starten / anhalten |
| win / lose | gewinnen / verlieren (Gewonnen! Verloren!) |
| sound (audio on/off) / a part's noise | Ton / Geräusch; the Sound parts: Klangteile |
| note names (Tuning Fork) | German: C, Cis, D, Dis, E, F, Fis, G, Gis, A, Ais, H (English B = H) |

### The parts

Their names (strings 2501–2568) are used everywhere, in running text as
ordinary nouns with their article (die Glühbirne, der Lichtschalter, das
UND-Gatter, der Zähler):

Pendel, Schwerkraftkammer, Kanone, Stoppuhr, Summierer (Totaler),
Münzwurf, Zufallszahlengenerator, Stimmgabel, Digitaluhr, Tastendruck
(Keypress), Metronom, Lichtschalter, Dreistellige Anzeige, Zehnstellige
Anzeige, Schieberegler, Glühbirne, Herz, Farbmischer, Zweifachverteiler,
Dreifachverteiler, Vierfachverteiler (the Splitters; „Verteiler“ in
short), Addierer, Subtrahierer, Multiplizierer, Dividierer, Dreistellige
Zahl, Sonnensystem, Mathefunktionen, Fläche/Volumen, Umrechner
(Converter), Zehnertastatur (Numeric Keypad), Vergleicher (Comparer),
UND-Gatter, ODER-Gatter, XOR-Gatter, NICHT-Gatter, Umschalter (Switcher),
Rekorder, Lautsprecher, Mauswegmesser (Mouse Distance Measurer),
Maustaste, Zähler, Tierstimmen, Allerlei Geräusche (Assorted Sounds),
Klangverwandler (Sound Transformer), Geräuschschalter (Sound Switch),
Meldungsliste, Plakatwand (Billboard), Dynamitzünder (Dynamite Plunger),
Linienschreiber (Strip Chart), Bildprojektor (Graphic Projector),
Gewinnprüfer (Win / Lose Checker), Aufkleber, Kleine dreistellige Zahl,
Beschriftung (Label).
The port's own parts: Oszilloskop, Skriptbauteil (Scripted Part),
Sender, Empfänger (Receiver), BESETZT (BUSY), Kanalname.
The tray's folders: Anzeigeteile, Zeitteile, Klangteile, Zahlenteile,
Schalterteile, Textteile, Superteile.

### Windows words

Datei, Bearbeiten, Optionen, Hilfe; Neu, Öffnen..., Speichern, Speichern
unter..., Drucken, Beenden; Rückgängig, Wiederholen, Ausschneiden,
Kopieren, Einfügen, Löschen, Alles markieren; OK, Abbrechen, Ja, Nein,
Schließen, Übernehmen, Zurück, Weiter, Inhalt, Index, Suchen; Unbenannt.
Shortcuts after a menu item's tab stay as the English has them
(Ctrl+S); the help names keys as they are printed on German keyboards
(Strg, Entf, Umschalt).

## What is code

As in the README's Rules: `%s %d %1 {}` and the like (the same ones, as
many), `&` mnemonics (as many as the English; no two in one menu or
dialog on the same letter unless the English shares one too), `\n` where
it is layout, the shortcut after `\t`, a settings radio button's last
character (its group digit: `Eigene:2`), `Pic1004`, an edit field's input
filter (`5#`), drop-down lists' order and numbers, ids, file names and
product names. `cargo test` checks all of these for every language, and
that every label fits its control.
