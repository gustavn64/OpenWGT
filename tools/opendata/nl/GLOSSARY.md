# OpenWGT in Dutch (nl): glossary and style

The Dutch pack (`tools/opendata/nl/`), the Dutch picture words
(`tools/opengfx/words/nl.json`, `tools/opennet/words/nl.json`), the
port's own words (`crates/engine/src/lang/nl.rs`) and the overlays of the
port's own parts (`tools/openparts/nl/`, `tools/opennet/nl/`) follow this
one glossary.

There was no Dutch edition of Widget Workshop that this pack could follow;
every Dutch text here is the project's own, translated from OpenWGT's
English texts, with the Swedish and French packs as references for meaning
and tone. The translation has **not** been reviewed by a native speaker.

## Language and tone

- Standard Dutch (Algemeen Nederlands), meant to read naturally in both the
  Netherlands and Flanders; spelling after the Woordenlijst Nederlandse
  Taal (the Groene Boekje). Where a word is more at home in the Netherlands,
  it is listed below.
- The game talks to the player with **je/jij** (jouw, je), as Dutch
  children's software does; imperatives in the singular stem form: Klik,
  Sleep, Druk, Kies, Open, Bewaar, Verbind, Probeer, Zet.
- Short buttons and menu items use the usual Dutch Windows infinitives:
  Openen, Opslaan, Annuleren, Afdrukken, Sluiten, Ongedaan maken.
- Tone: friendly, lively, a bit funny, short sentences, never babyish.
- The Dutch ij is always written as the two letters **ij** (IJ at the start of a
  capitalized word: IJs), since Windows-1252 has no single-letter ij.

## Typography and numbers

- Decimal comma; thousands grouped with a dot: 8.848 m, 27.200 km/h,
  0,17 g, 0,00014 kg. Four-digit quantities are grouped too (8.848 m);
  years are not (1995). Exponent notation stays as the part shows it
  (5,99E+24 kg).
- Units are metric, as in the Swedish pack (the parts reckon in meters,
  km/h and kilograms there): m, km, km/h, kg, g, cm, uur, min., s. The
  numbers in the drop-down lists are the Swedish pack's, which match the
  parts' tables.
- Quotation marks: “...” (U+201C, U+201D), inner ‘...’.
- Dash: en dash with spaces “ – ” (as the Swedish pack does).
- Menu items and buttons that open a window keep the three dots `...`.
- No space before `:`, `;`, `!`, `?`.
- Compounds are written together, with a hyphen after a capitalized
  word part or abbreviation (EN-poort, START-knop, cd-speler,
  Widget Workshop-cd) and where vowels would clash (zee-eend).
- Every character is in Windows-1252 (é, ë, ï, ö, “ ” ‘ ’ – … are).

## Terms

| English | Dutch | notes |
|---|---|---|
| widget | **uitvinding** (de; mv. uitvindingen) | the player's invention, like Swedish *uppfinning*; *Widget Workshop* stays as the title |
| stand-alone widget | zelfstandige uitvinding | |
| part | **onderdeel** (het; mv. onderdelen) | |
| puzzle | **puzzel** (de; mv. puzzels) | |
| parts tray | **onderdelenbak** | |
| the tray's folder / tab / page | **map** / **tab** / **pagina** | the seven folders with their tabs; *bladeren* = flip pages |
| worksheet, work area | **werkblad** | |
| wire, connection | **draad** (mv. draden) | “Remove All Connections” = Alle draden verwijderen |
| knot | **aansluiting** (mv. aansluitingen) | the dots on a part where wires plug in |
| joint, bend | **knikpunt** | a bend in a wire |
| input / output | **ingang** / **uitgang** | picture words IN / UIT |
| Pointer, Cut, Move tool | **aanwijzer**, **schaar**, **hand** | the three tools (Windows' Dutch *aanwijzer* for the pointer) |
| GO / STOP | **START** / **STOP** | as on the toolbar's pictures; the START-knop, de STOP-knop |
| ON / OFF | **AAN** / **UIT** | |
| YES / NO | **JA** / **NEE** | |
| TRUE / FALSE | **WAAR** / **ONWAAR** | |
| AND / OR / XOR / NOT | **EN** / **OF** / **EXOF** / **NIET** | the gates: EN-poort, OF-poort, EXOF-poort (exclusieve OF), NIET-poort (*poort* = logic gate); the usual Dutch gate names |
| Preset / Custom | **Lijst** / **Eigen** | pick from the list / type your own value |
| the scientist Doc | **Doc** | a name |
| the CD | **de cd** (mv. cd's) | Groene Boekje spelling; *Andere cd...*, *Spelen zonder de cd*, *de Widget Workshop-cd* |
| CD image | **schijfkopie** | Windows' Dutch term for a disc image |
| Settings (the port's window) | **Instellingen** | a part's settings are also its *instellingen* |
| save | **opslaan** (bewaren in running text) | |
| clipboard | **Klembord** | Windows' Dutch term |
| Control Box | **Bedieningspaneel** | |
| settings window (of a part) | instellingenvenster | |
| tick (of the simulation) | **tik** (mv. tikken) | |
| run (of a widget) | **draaien**, een run = *uitvoering* | “while it runs” = terwijl hij draait |
| signal, value | signaal, waarde | |
| number / digit | **getal** / **cijfer** | |
| relay, switch | relais, schakelaar | |
| splitter | **verdeler** | Tweewegverdeler ... |
| probe / watch / breakpoint | meetpunt / volgen (Volglijst) / onderbrekingspunt | debugging tools |
| script | script (mv. scripts) | |
| debugging tools / Debug menu | hulpmiddelen voor foutopsporing / Foutopsporing | |
| timeline, console, graph, watch list | tijdlijn, console, grafiek, Volglijst | |
| slow motion | vertraagd (Vertraagd 1/2) | |
| link, download | link, downloaden | |
| NAND / NOR | NEN-poort / NOF-poort | the usual Dutch names (nl.wikipedia *Logische poort*); not used in the texts so far |
| Construction Tip / Hint | Bouwtip | |
| Tape Player | Cassettespeler | |
| ESP Cards | Telepathiekaarten | a picture set |
| Standard units (U.S.) | Amerikaanse eenheden | as the Swedish pack |
| Random (button) | Willekeurig | |
| tools (the three) | gereedschappen | |
| sample widgets | voorbeelduitvindingen | |
| number pad | numeriek toetsenblok | |
| square wave | blokgolf | |
| decimals | kommagetallen | |
| the network relay | de server ertussen | the senders' help |

### The parts

| English | Dutch |
|---|---|
| Pendulum | Slinger |
| Gravity Chamber | Zwaartekrachtkamer |
| Cannon | Kanon |
| Stopwatch | Stopwatch |
| Totaler | Totalisator |
| Coin Toss | Kop of munt (HEADS/TAILS: KOP/MUNT) |
| Random Number Generator | Toevalsgenerator |
| Tuning Fork | Stemvork |
| Digital Clock | Digitale klok |
| Keypress | Toetsaanslag |
| Metronome | Metronoom |
| Light Switch | Lichtschakelaar |
| Three-Digit Display / Ten-Digit Display | Driecijferig display / Tiencijferig display |
| Slider | Schuifregelaar |
| Light Bulb | Gloeilamp |
| Heart | Hart |
| Color Mixer | Kleurenmenger |
| Two-way (Three-way, Four-way) Splitter | Tweewegverdeler (Driewegverdeler, Vierwegverdeler) |
| Adder, Subtractor, Multiplier, Divider | Opteller, Aftrekker, Vermenigvuldiger, Deler |
| Three-Digit Number / Mini Three-Digit Number | Driecijferig getal / Klein driecijferig getal |
| Solar System | Zonnestelsel |
| Math Functions | Wiskundefuncties |
| Area/Volume | Oppervlakte/inhoud |
| Converter | Omrekenaar |
| Numeric Keypad | Cijfertoetsen |
| Comparer | Vergelijker |
| AND / OR / XOR / NOT Gate | EN-poort / OF-poort / EXOF-poort / NIET-poort |
| Switcher | Omschakelaar |
| Recorder | Recorder |
| Speaker | Luidspreker |
| Mouse Distance Measurer | Muisafstandsmeter |
| Mouse Button | Muisknop |
| Push Button | Drukknop |
| Counter | Teller |
| Animal Sounds / Assorted Sounds | Dierengeluiden / Allerlei geluiden |
| Sound Transformer / Sound Switch | Geluidsvervormer / Geluidsschakelaar |
| Message List | Berichtenlijst |
| Billboard | Reclamebord |
| Dynamite Plunger | Dynamietontsteker |
| Strip Chart | Strookschrijver |
| Graphic Projector | Beeldprojector |
| Win / Lose Checker | Winstcontrole |
| Sticker | Sticker |
| Label (Text Label) | Label |
| Oscilloscope | Oscilloscoop |
| Scripted Part | Scriptonderdeel |
| Sender / Receiver | Zender / Ontvanger (picture words ZEND / ONTVANG) |

The tray's folders: Weergave (Display), Tijd (Timer), Geluid (Sound),
Getallen (Number), Schakelaars (Switch), Tekst (Text), Super; as
tooltips Weergaveonderdelen, Tijdonderdelen, Geluidsonderdelen,
Getalonderdelen, Schakelonderdelen, Tekstonderdelen, Superonderdelen.

## Left in English on purpose

- *Widget Workshop*, *OpenWGT*, *Doc*: names.
- File names and formats (WIDGET.PZL, WIDGET.SLF, .WGT, .WAV, *.wgt),
  keys (Ctrl, Shift, Enter, Esc, F1), and the status bar's EXT, CAP, NUM,
  SCRL, OVR, REC (the code's), as in the Swedish pack; the keyboard
  shortcuts stay as they are.
- Sticker, Recorder, Stopwatch, display, Label, script: ordinary Dutch
  words in current use, kept because the Dutch word is the same.
- Note names in the Tuning Fork's list keep the letter names with `#`
  (G#, not Gis), which fit the list; B is B, as in Dutch.

In running text the part names are written as in the tray, with a capital
letter (de Slinger, een Gloeilamp, deze Vergelijker), as the English and
French texts do; the Swedish pack writes them in lowercase. Quoted labels
of lists and buttons use “...”: kies “Maanfasen”.

## Picture words

The words drawn into the parts' pictures (`opengfx/words/nl.json`) are
short capitals: START, STOP, IN, UIT, EN, OF, EXOF, NIET, AAN, UIT, WIS
(RESET), ZEND, ONTVANG, BEZET. A few are wider than the Swedish ones and
should be checked in the drawn pictures: GEMIDDELD, GROOTSTE, KLEINSTE,
HET ANTWOORD IS, GESTUURD, Weegschaal, Boogschutter, Misschien, Niet
vandaag. AM/PM are VM/NM; feet and pounds on the Converter's pictures
are voet and lb.

## Netherlands forms

None of the texts depends on a form used only in the Netherlands, but
these choices read slightly more Dutch than Flemish:

- *vm.* / *nm.* (VM/NM on the clock) for a.m./p.m.; Flanders mostly writes
  the 24-hour clock.
- *voet* and *pond* for the imperial units of the Converter (Kilogram naar
  pond): *pond* is also the everyday Dutch half kilo (500 g); the texts
  mean the English pound (0,45 kg).

## Numbers in the code (for the integration)

The pack groups thousands with a dot (8.848 m). The engine's number reading
for the non-English packs assumes a space as the group separator and a
comma as the decimal point; Dutch needs the dot as the group separator.

## Long labels

All dialog labels fit their controls. Some labels are more than 20 %
wider than both the English and the Swedish and were kept because the
Dutch Windows word is the standard one or a part's name is: Annuleren,
Ongedaan maken, Bestand, Terugzetten, Afdrukken, Alle bestanden (*.*),
Twee pagina's, Omschakelaar, Oppervlakte/inhoud, Vermenigvuldiger,
Geluidsschakelaar, Lichtschakelaar, and the tray's tooltips
(Tekstonderdelen ...).

## Open uncertainties

- Part names chosen without a Dutch edition to follow: Totalisator
  (Totaler), Winstcontrole (Win / Lose Checker), Strookschrijver (Strip
  Chart), Reclamebord (Billboard), Omschakelaar (Switcher), Toetsaanslag
  (Keypress).
- Lijst / Eigen for Preset / Custom is short but unusual; *Vooraf
  ingesteld* would be the usual Windows wording but is much longer.
- *schijfkopie* for a CD image is Windows' word; many players say *image*
  or *iso-bestand*.
- The sender texts say “vriend of vriendin” and “vriend”; a gender-neutral
  word (*maatje*) could replace them.
- “Omgekeerde wereld” (a puzzle title), the clipped timer message “Druk
  STOP, dan START”, and the reworded Mars/Jupiter line of a sample.
- Not reviewed by a native speaker; every text should be read by one
  before it is called final.
