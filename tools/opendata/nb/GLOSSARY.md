# Norwegian Bokmål (nb): glossary and style

The Norwegian Bokmål pack is built from the English sources with `nb/`
over them, in the same way as `sv/` and `fr/` (see `../README.md`). Its
words follow this glossary, which the port's own words
(`crates/engine/src/lang/nb.rs`), the pictures' words
(`tools/opengfx/words/nb.json`, OpenNet's among them) and the
overlays of OpenParts and OpenNet (`tools/openparts/nb`,
`tools/opennet/nb`) share.

There was never a Norwegian edition of Widget Workshop. Every Norwegian
text here is the project's own, translated from the project's English
texts, with the Swedish and French overlays as references for meaning
and tone. The translation has **not** been reviewed by a native speaker.

## Language and norm

- Standard Bokmål after Språkrådet's current norm, with Bokmålsordboka
  (ordbokene.no) as the reference. Not Nynorsk, not Riksmål.
- Moderate, common forms, used consistently:
  - feminine nouns take the **-en** form (boken, siden, hånden, klokken,
    lampen, kassen); no -a forms;
  - weak verbs take **-et** in the past (lagret, koblet, åpnet, endret);
  - *fram* (not *frem*): *fram og tilbake*, *Fram 1 tikk*, *Bildeframviser*;
  - *sju* (not *syv*), *ennå*, *høyst*; no dialect or Riksmål forms
    (no *efter*, *sne*, *nu*), and nothing Danish (*hvad*, *kun*, *blive*).
- The player is called **du** (du, deg, din/ditt/dine), lowercase.
  Instructions are imperatives in the singular: Klikk, Dra, Trykk, Velg,
  Koble, Prøv, Lag, Skriv, Legg, Åpne, Lagre. Short buttons and menu items
  use the same imperative style as Norwegian Windows (Åpne, Lagre, Avbryt,
  Lukk, Angre).
- The tone is a playful 1990s workshop for children: short sentences,
  everyday words, a bit of fun, technically correct.

## Typography and numbers

- Decimal comma (0,17 g; 1,8 m; 2,36 g), thousands grouped by a no-break
  space (U+00A0, 0xA0 in Windows-1252) in numbers of five digits or more,
  and in four-digit numbers next to bigger ones in the same list
  (8 848 m, 1 280 m, 27 200 km/t). Years and plain numbers like 1000 in
  a range stay ungrouped.
- Units are metric, as in the Swedish pack (the parts reckon in meters,
  km/t and kilograms there): m, km, km/t (*kilometer i timen*, the usual
  Norwegian abbreviation, not km/h), kg, g, cm, °C, s. Pounds are *pund*
  (*lb* on the Converter's picture), feet *fot*.
- Times: 12:30; 12 and 24 hours (*12-timers*, *24-timers*); AM/PM as
  *fm*/*em*.
- Quotation marks: «...» (0xAB, 0xBB); inner '...'.
- Dash in prose: an en dash with spaces, " – " (0x96). Hyphens in
  compounds with a capitalized word, an abbreviation or a digit:
  OG-port, CD-en, CD-bilde, 8-bits, .WAV-fil, Widget Workshop-CD-en.
- Menu items and buttons that open a dialog keep three dots "..." as the
  English does.
- No space before ! ? : ; (unlike French).
- Every character is in Windows-1252: æ ø å Æ Ø Å, é (as in *idé*,
  *kafé*), « » – are; no other characters are used.

## Glossary

| English | Norwegian Bokmål |
|---|---|
| widget (the player's invention) | oppfinnelse (en oppfinnelse, oppfinnelsen, oppfinnelser) |
| Widget Workshop (the title) | stays *Widget Workshop*; "A Mad Scientist's Laboratory" stays English as part of the title |
| part | del (en del, delen, deler, delene) |
| puzzle | oppgave (en oppgave, oppgaven, oppgaver); to solve: løse |
| parts tray | verktøykasse (verktøykassen) |
| the tray's folder | fane (fanen, faner) |
| the tray's page | side (siden) |
| worksheet | arbeidsflate (arbeidsflaten) |
| wire | ledning (ledningen); to wire: koble (koble til, koble sammen) |
| knot (a part's connection point) | kontakt (kontakten, kontakter) |
| joint (a wire's bend point) | knutepunkt (et knutepunkt, knutepunktet, knutepunkter) |
| the Pointer tool | pekeren (Peker-verktøyet) |
| the Cut tool (scissors) | saksen (Saks-verktøyet) |
| the Move tool (hand) | hånden (Hånd-verktøyet) |
| GO / STOP | START / STOPP (START-knappen, STOPP-knappen) |
| ON / OFF | PÅ / AV (in running text: på / av; "Light On/Off" = Lys av/på) |
| YES / NO | JA / NEI |
| TRUE / FALSE | SANN / USANN (sann, usann in running text) |
| AND / OR / XOR / NOT | OG / ELLER / XOR / IKKE |
| AND Gate, OR Gate, XOR Gate, NOT Gate | OG-port, ELLER-port, XOR-port, IKKE-port |
| logic gate | logisk port |
| Preset / Custom (the settings' choices) | Liste / Egen |
| the scientist Doc | Doc (the name stays) |
| the Doc button | Doc-knappen |
| the CD | CD-en (Bytt CD..., Spill uten CD-en, Widget Workshop-CD-en) |
| CD image | CD-bilde (et CD-bilde, CD-bildet) |
| the Settings window | Innstillinger |
| a part's settings | innstillinger (delens innstillinger) |
| save | lagre (never *spare*) |
| open / load | åpne; a puzzle: hente (Hent oppgave...) |
| clipboard | utklippstavlen |
| stand-alone widget | frittstående oppfinnelse |
| input / output | inngang / utgang; on the knots' arrows I / U (see below) |
| control box (GO, STOP, Light, Sound) | kontrollpanelet |
| sample widget | eksempel (eksempeloppfinnelse) |
| link (widget link) | lenke |
| download | laste ned |
| run (a widget runs) | gå, kjøre (oppfinnelsen går; kjør) |
| tick (one step of the simulation) | tikk (et tikk, tikket, tikk) |
| signal | signal (et signal) |
| on/off value | på eller av |
| number (a value on a wire) | tall |
| digit | siffer (sifre) |
| current | strøm |
| switch (part kind) | bryter (bryteren) |
| relay | relé (et relé, releet) |
| lamp, light bulb | lampe, lyspære |
| speaker | høyttaler |
| pulse | puls |
| frequency | frekvens |
| pitch | tonehøyde |
| beat (Metronome) | slag |
| range (of numbers) | tallområde |
| gravity | tyngdekraft |
| period (pendulum) | svingetid |
| script (the port's scripts) | skript (et skript, skriptet) |
| console | konsoll |
| breakpoint | stoppunkt |
| probe (debugging) | målepunkt |
| watch (debugging) | overvåking |
| sender / receiver (network parts) | Sender / Mottaker |
| channel, channel name | kanal, kanalnavn |
| Random (the network parts' button) | Tilfeldig |
| BUSY (a taken channel) | OPPTATT |
| Scripted Part | Skriptdel |
| editor (the script editor, an external one) | editor (skripteditoren, Ekstern editor) |
| debugging tools, Debug menu | feilsøkingsverktøy, Feilsøk |
| slow motion | sakte film |
| step (one tick on) | Fram 1 tikk |
| timeline | tidslinje |
| record a run | ta opp en kjøring |
| apply (a script) | bruk (Windows' Bruk); *tatt i bruk* |
| reset (to zero) | nullstille; the Strip Chart's picture says NULL |
| math part (puzzle 4) | regnedel |
| number pad (the keyboard's) | det numeriske tastaturet (not *talltastatur*, the part) |

### The parts' names

| English | Norwegian Bokmål |
|---|---|
| Pendulum | Pendel |
| Gravity Chamber | Tyngdekraftkammer |
| Cannon | Kanon |
| Stopwatch | Stoppeklokke |
| Totaler | Summerer |
| Coin Toss | Myntkast (HEADS / TAILS: KRONE / MYNT, as in «kron eller mynt») |
| Random Number Generator | Slumptallgenerator |
| Tuning Fork | Stemmegaffel |
| Digital Clock | Digitalklokke |
| Keypress | Tastetrykk |
| Metronome | Metronom |
| Light Switch | Lysbryter |
| Three-Digit Display / Ten-Digit Display | Tresifret display / Tisifret display |
| Slider | Glidebryter |
| Light Bulb | Lyspære |
| Heart | Hjerte |
| Color Mixer | Fargeblander |
| Two-way / Three-way / Four-way Splitter | Toveisfordeler / Treveisfordeler / Fireveisfordeler |
| Adder, Subtractor, Multiplier, Divider | Adderer, Subtraherer, Multipliserer, Dividerer |
| Three-Digit Number, Mini Three-Digit Number | Tresifret tall, Lite tresifret tall |
| Solar System | Solsystemet |
| Math Functions | Mattefunksjoner |
| Area/Volume | Areal/volum |
| Converter | Omregner |
| Numeric Keypad | Talltastatur |
| Comparer | Sammenligner |
| Switcher | Veksler |
| Recorder | Opptaker |
| Speaker | Høyttaler |
| Mouse Distance Measurer | Museavstandsmåler |
| Mouse Button | Museknapp |
| Push Button | Trykknapp |
| Counter | Teller |
| Animal Sounds | Dyrelyder |
| Assorted Sounds | Blandede lyder |
| Sound Transformer | Lydforvandler |
| Sound Switch | Lydbryter |
| Message List | Meldingsliste |
| Billboard | Oppslagstavle |
| Dynamite Plunger | Dynamitt-tenner |
| Strip Chart | Kurveskriver |
| Graphic Projector | Bildeframviser |
| Win / Lose Checker | Vinn/tap-sjekker |
| Sticker | Klistremerke |
| Label | Etikett |
| Oscilloscope | Oscilloskop |

The tray's folders: Visningsdeler, Tidsdeler, Lyddeler, Talldeler,
Bryterdeler, Tekstdeler, Superdeler.

## The pictures' words

`tools/opengfx/words/nb.json` (OpenNet's SEND / RECEIVE too) keeps to the
Swedish lengths. The knots' arrows have room for two tiny letters, so IN /
OUT are **I** / **U** (*inn* / *ut*; like the German pack's E / A), as
*INN* does not fit. RESET is **NULL** (the Swedish NOLLA; *NULLSTILL* is
too long for the Strip Chart's side). AVERAGE is **SNITT** (short for
*gjennomsnitt*), TOTAL **SUM**, ENTER stays **ENTER** (the key's name on
Norwegian keyboards). HEADS / TAILS are **KRONE** / **MYNT**. A few are a
letter or two longer than the Swedish and could not be shorter without
another word: STEMME (VOICE), GÅ INN / HER, Vekten, Steinbukken, Kanskje.
OpenNet's SEND / RECEIVE are **SENDE** / **MOTTA** (both infinitives, as
the German SENDEN / EMPFANGEN; the imperative *SEND* would be the English).

## Intentionally untranslated

- *Widget Workshop*, *Widget Workshop: A Mad Scientist's Laboratory*,
  *Maxis*, *OpenWGT*, *OpenWDATA*, *OpenWGFX*, *OpenWSFX*: names.
- *Doc*: the scientist's name.
- *OK*: as in Norwegian Windows.
- *XOR*: the Norwegian textbooks write XOR-port (or "eksklusiv ELLER");
  a Norwegian one-word form like Swedish XELLER is not established, so
  the gate keeps XOR, and its texts explain it as "enten-eller".
- File names, extensions and formats (WIDGET.HLP, WIDGET.PZL,
  WIDGET.SLF, WWGADGET.DLL, .WGT, .wav, *.exe), key names (Ctrl, F1,
  Esc, Enter in shortcuts), program names (xdg-desktop-portal, zenity,
  Vim), and the status bar's EXT/CAP/NUM/SCRL/OVR/REC (left to the
  English, as in the Swedish pack).
- The keyboard shortcuts after a tab in the menus.
- The tone names of the Tuning Fork stay the English letters except B,
  which is H in Norwegian (as in the Swedish pack).
- Landmarks keep their usual Norwegian names (Mount Everest, Empire State
  Building, Eiffeltårnet, Vesuv).

## Open uncertainties

- *oppgave* for "puzzle" is clear but less playful than the English;
  *nøtt* ("en hard nøtt å knekke") was considered and not used, because a
  menu of "nøtter" may not be read as puzzles at once.
- *kontakt* for a part's knot: the everyday word also means a plug or
  socket, which fits; *tilkoblingspunkt* would be more exact but too long
  for the labels.
- *Summerer*, *Sammenligner*, *Veksler*, *Omregner*: agent nouns in -er
  like the textbooks' *adderer*; *Summerer* is not in Bokmålsordboka as
  a noun.
- *Kurveskriver* for the Strip Chart (a pen recorder), *Bildeframviser*
  for the Graphic Projector and *Dynamitt-tenner* for the Dynamite
  Plunger are descriptive choices, not established product names.
- *Liste* / *Egen* for Preset / Custom are short to fit the radio buttons;
  *Forhåndsvalg* / *Egendefinert* would be more formal and too long.
- *Tilfeldig* for the network parts' Random button is an adjective, not a
  verb like the Swedish *Slumpa*; Bokmål has no short everyday verb for
  it. It fits the button.
- *editor* for the script editor: Bokmålsordboka gives *editor* for a
  text-editing program; Norwegian Windows says *redigeringsprogram*, which
  is too long for the button.
- *Gå tilbake* for Revert (back to the saved widget) is longer than the
  English; menu items have the room.
- The Help window's Index is *Register* (as a book's index), not
  Windows' longer *Stikkordregister*.
- *display* is used for the digit displays as in everyday Norwegian
  (Bokmålsordboka has it); *skjerm* would suggest a screen.
