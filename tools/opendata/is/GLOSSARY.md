# Icelandic (is) glossary and style guide

The Icelandic pack (`tools/opendata/is/`), the Icelandic pictures
(`tools/opengfx/words/is.json`, `tools/opennet/words/is.json`) and the
port's own words (`crates/engine/src/lang/is.rs`) follow this glossary.
Every text is the project's own; no commercial edition's prose is used
(there was no Icelandic edition of Widget Workshop).

This translation has not been reviewed by a native speaker. It was
written in modern standard Icelandic and checked against the sources
listed at the end; the open questions are listed there too.

## Address and voice

- The game says **þú** to the player. Instructions in running text use
  the imperative with the clitic pronoun, as Icelandic does in speech
  and in children's books: *Smelltu á...*, *Ýttu á...*, *Dragðu...*,
  *Veldu...*, *Skrifaðu...*, *Prófaðu...*.
- Commands (menu items, push buttons) are **infinitives**, the
  convention of Icelandic software: *Opna*, *Vista*, *Vista sem...*,
  *Loka*, *Afturkalla*, *Afrita*, *Líma*, *Hætta við*.
- Status-bar hints are infinitive phrases too (*Opna skjal af diski*).
- Labels in the parts' settings dialogs are nouns or noun phrases.
- Tone: friendly, playful and plain, like a 1990s educational game for
  children; short sentences, everyday words where they are exact, the
  native technical word where one is established.

## Numbers, units, typography

- Units are metric, as in the Swedish pack (meters, km/h, kilograms).
- **Decimal comma**, **thousands with a dot**, as is usual in Icelandic
  print and in Iceland's standard number format: *8.848 m*, *0,17 g*,
  *27.200 km/h*. Four-digit numbers also take the dot (*1.280 m*);
  years and similar codes do not (*1996*).
- *E*-notation of the game's tables stays, with a decimal comma:
  *5,97E+24 kg*.
- Quotation marks „…“ (0x84 … 0x93 in Windows-1252). Dash: a spaced
  en dash ` – `.
- Units after a number with a space: *10 sek.*, *440 Hz*, *1 g*.
- Note names: Icelandic, like German and Swedish, calls B natural **H**.
- Ordinals with a dot: *1.*, *2.*

## Terms

| English | Icelandic | notes |
|---|---|---|
| widget | **uppfinning** (f., pl. uppfinningar) | *Widget Workshop* stays as the product name; *Widget Workshop-diskurinn* |
| part | **hlutur** (m., hlut, hlut, hlutar; pl. hlutir, hluti, hlutum, hluta) | as in *varahlutur*, spare part |
| puzzle | **þraut** (f., pl. þrautir) | |
| parts tray | **verkfærakassi** (m., def. verkfærakassinn) | it holds the tools and the parts |
| the tray's folder / its pages | **flipi** (m., pl. flipar) / **síða** (f.) | *Fyrri síða*, *Næsta síða* |
| worksheet | **vinnusvæði** (n.) | |
| wire | **vír** (m., pl. vírar) | everyday word; *leiðsla* is the formal one |
| knot | **tengi** (n., pl. tengi) | the connection points on a part |
| joint (a bend in a wire) | **hnútur** (m., pl. hnútar) | |
| Pointer / Cut / Move tool | **Bendillinn**, **Skærin**, **Höndin** | tooltips name the tool alone |
| Control Box | **stjórnborð** (n.) | |
| GO / STOP | **RÆSA** / **STOPP** | button names, kept in capitals: *Ýttu á RÆSA* |
| ON / OFF | pictures: **Á** / **AF**; text: **kveikt** / **slökkt** | *kveikja á ljósinu*, *slökkva á hljóðinu*; short tooltips *Ljós á/af*, *Hljóð á/af* |
| YES / NO | **JÁ** / **NEI** | |
| TRUE / FALSE | **SATT** / **ÓSATT** | |
| AND / OR / XOR / NOT | **OG** / **EÐA** / **XEÐA** / **EKKI** | |
| AND Gate, OR Gate, XOR Gate, NOT Gate | **OG-gátt**, **EÐA-gátt**, **XEÐA-gátt**, **EKKI-gátt** | Tölvuorðasafnið's *og-gátt*, *eða-gátt*, *ekki-gátt*; XEÐA is formed on the same pattern (Tölvuorðasafnið's term is *aðeins-eða-gátt*, too long for the labels) |
| logic gate | **rökhlið** (n.) | Tölvuorðasafnið |
| Preset / Custom | **Forstillt** / **Eigið** | |
| the scientist Doc | **Doc** | a name, not inflected |
| the CD | **diskurinn** (geisladiskurinn) | *Skipta um disk...*, *Spila án disksins* |
| CD image | **diskmynd** (f.) | |
| Settings (window) | **Stillingar** | a part's settings: *stillingar hlutarins* |
| save | **vista** | |
| open / close | **opna** / **loka** | |
| clipboard | **klippiborð** (n.) | |
| stand-alone widget | **sjálfstæð uppfinning** | |
| sample widget | **sýnidæmi** (n.) | |
| input / output | **inntak** / **úttak** (n.) | |
| signal | **merki** (n.) | |
| value | **gildi** (n.) | |
| number | **tala** (f.); digit **tölustafur** | |
| switch | **rofi** (m.) | |
| relay | **liði** (m.) | |
| circuit | **rás** (f.) | |
| current / voltage | **straumur** / **spenna** | |
| short circuit | **skammhlaup** (n.) | |
| sensor | **nemi** (m.) | |
| pulse | **púls** (m.) | |
| toggle | **víxla** | |
| trigger | **ræsa** | |
| run (a widget) | **keyra** / *setja í gang* | |
| Construction Tip | **Smíðaráð** (n.) | |
| sticker | **límmiði** (m.) | |
| link | **tengill** (m.) | |
| download | **sækja** (*hala niður*) | |
| debugging | **kembing**; debug **kemba** | Tölvuorðasafnið |
| probe / watch / breakpoint | **mælipunktur** / **vakt** / **rofstaður** (m., pl. rofstaðir) | *rofstaður*: Tölvuorðasafnið, Hugbúnaðarþýðingar |
| tick (the simulation's step) | **tif** (n.) | |
| timeline | **tímalína** (f.) | Tölvuorðasafnið |
| script | **skrifta** (f., pl. skriftur) | from Tölvuorðasafnið's *skriftumál* |
| editor | **ritill** (m.) | |
| pixel | **díll** (m., pl. dílar) | |
| factorial | **aðfeldi** (n.) | Orðabanki (also *hrópmerktur*, read *n hrópmerkt*) |
| NAND / NOR | **EKKI-OG** / **EKKI-EÐA** | |
| a comparison setting (Comparer, Win / Lose Checker) | **sú sama og**, **ekki sú sama og**, **stærri en**, **minni en**, **ekki minni en** (greater or equal), **ekki stærri en** (less or equal) | agrees with *tala* (f.); every choice takes the nominative, so the label after the choices (*seinni talan*, *talan*) fits all six (*jöfn* would need the dative) |
| ON pulse / ON signal | **kveikjupúls** / **kveikjumerki** | |
| hertz | **rið** (n.); symbol *Hz* | Orðabanki |
| knock (a keypress as a pulse) | **bankhögg** (n.) | the puzzles' word |
| math part | **reiknihlutur** (m.) | |
| binary | **tvíunda-** (*Tvíundasamleggjari*); *í tvíundum* | Tölvuorðasafnið's *tvíunda-* |
| splitter (any of the three) | **kvísl** (f.) | after *Tvíkvísl*, *Þríkvísl*, *Fjórkvísl* |
| tape player | **segulbandstæki** (n.) | |
| kitchen timer | **eggjaklukka** (f.) | |
| port (of a program) | **yfirfærsla** (f.) | the credits |
| number pad (of the keyboard) | **talnalyklaborð** (n.) | kept apart from the part *Talnaborð* |
| square wave | **ferhyrningsbylgja** (f.) | |
| relay server (network parts) | **miðlari** (m.) | |
| fork (of a project) | **afleiða** (f.) | with *(fork)* in the help |
| heads / tails | **LAND** / **SJÓR** (pictures and texts); *hliðin með landvættunum* / *hliðin með fiskinum* | after the coin's pictures |

## The parts' names

| English | Icelandic |
|---|---|
| Pendulum | Pendúll |
| Gravity Chamber | Þyngdarklefi |
| Cannon | Fallbyssa |
| Stopwatch | Skeiðklukka |
| Totaler | Tölusafnari |
| Coin Toss | Krónukast |
| Random Number Generator | Slembitalnagjafi |
| Tuning Fork | Tónkvísl |
| Digital Clock | Stafræn klukka |
| Keypress | Ásláttur |
| Metronome | Taktmælir |
| Light Switch | Ljósrofi |
| Three-Digit Display | Þriggja stafa skjár |
| Ten-Digit Display | Tíu stafa skjár |
| Slider | Sleði |
| Light Bulb | Ljósapera |
| Heart | Hjarta |
| Color Mixer | Litablandari |
| Two-way / Three-way / Four-way Splitter | Tvíkvísl / Þríkvísl / Fjórkvísl |
| Adder | Samleggjari |
| Subtractor | Frádragari |
| Multiplier | Margfaldari |
| Divider | Deilir |
| Three-Digit Number | Þriggja stafa tala |
| Mini Three-Digit Number | Lítil þriggja stafa tala |
| Solar System | Sólkerfið |
| Math Functions | Stærðfræðiföll |
| Area/Volume | Flatarmál/rúmmál |
| Converter | Breytir |
| Numeric Keypad | Talnaborð |
| Comparer | Samberi |
| Switcher | Víxlari |
| Recorder | Upptökutæki |
| Speaker | Hátalari |
| Mouse Distance Measurer | Músarfjarlægðarmælir |
| Mouse Button | Músarhnappur |
| Counter | Teljari |
| Animal Sounds | Dýrahljóð |
| Assorted Sounds | Ýmis hljóð |
| Sound Transformer | Hljóðbreytir |
| Sound Switch | Hljóðrofi |
| Message List | Skilaboðalisti |
| Billboard | Ljósaskilti |
| Dynamite Plunger | Dínamítkveikja |
| Strip Chart | Síriti |
| Graphic Projector | Myndvarpi |
| Win / Lose Checker | Dómari |
| Sticker | Límmiði |
| Label | Miði |
| Oscilloscope | Sveiflusjá |
| Script Part | Skriftuhlutur |
| Sender / Receiver | Sendir / Viðtæki |

The tray's folders: Skjáhlutir (Display Parts), Tímahlutir (Timer
Parts), Hljóðhlutir (Sound Parts), Talnahlutir (Number Parts),
Rofahlutir (Switch Parts), Textahlutir (Text Parts), Ofurhlutir (Super
Parts).

Part names are written with a capital letter when they name the part
(*Settu Ljósrofa á vinnusvæðið*) and inflect normally: *Ljósrofinn*,
*Ljósrofann*, *Ljósrofanum*, *Ljósrofans*. Where a name is a phrase
(*Þriggja stafa tala*), the head noun inflects (*Þriggja stafa tölu*).

## The pictures' words

`tools/opengfx/words/is.json` and `tools/opennet/words/is.json`, kept as
short as the Swedish ones where Icelandic allows:

- *RÆSA* / *STOPP* (GO / STOP), *Á* / *AF* (ON / OFF), *OG*, *EÐA*,
  *XEÐA*, *EKKI*; *FH* / *EH* (AM / PM: *fyrir hádegi*, *eftir hádegi*).
- The settings' knot arrows: *I* / *Ú* (*inntak*, *úttak*), one letter
  each like the French *E* / *S*, since the arrows hold two tiny letters
  and *INN* has three.
- The Strip Chart's RESET is *HREINSA* (it clears the chart), the
  keypad's ENTER *SENDA* (it sends the number on); the texts name them so.
- The Totaler: *MEÐALTAL*, *SUMMA*, *HÆST*, *LÆGST*. The Converter: *m*,
  *kg*, *fet*, *pd* (pund).
- The Sender and Receiver: *SENDA*, *TAKA VIÐ*; the busy sign *Á TALI*,
  as a telephone line is busy.
- Longer than both English and Swedish, with no shorter word that keeps
  the meaning: *HREINSA* (RESET), *Óður vísindamaður* (Mad Scientist),
  *Sporðdrekinn* and *Bogmaðurinn* (zodiac names), *Örugglega* (For sure).
- The pixel fonts need glyphs the English and Swedish words did not: *Ú*
  (the knot arrows' tiny font), *Á* and *H* (the ON/OFF and AM/PM font),
  *Æ* and *U* (the Coin Toss's font).

## Intentionally untranslated

- *Widget Workshop*, *OpenWGT*, *OpenWDATA* and the like: product names.
- *Doc*: a character's name.
- *OK* becomes *Í lagi*, as on Icelandic Windows buttons.
- File names and patterns (*WIDGET.PZL*, `*.wgt`, `.WGT`), key names in
  shortcuts (*Ctrl+V*, *F6*, *Esc*), *Vim*, *xdg-desktop-portal*,
  *zenity*: code or names.
- The status bar's EXT/CAP/NUM/SCRL/OVR/REC (strings 59136–59141) and
  the keyboard shortcuts stay English, as in the other packs.
- *Sin*, *Cos*, *Tan*: the usual abbreviations, also in Icelandic.

## Sources checked

- Orðabanki Háskóla Íslands (ordabanki.hi.is), which includes
  *Tölvuorðasafnið* (5th ed. 2013 and the latest), *Hugbúnaðarþýðingar*
  (software translations) and the physics and electrical collections:
  rökhlið (logic gate), og-gátt, eða-gátt, ekki-gátt (AND/OR/NOT gate),
  samleggjari (adder), samberi (comparator), kvísltengi (splitter),
  slembitalnagjafi (random number generator), sveiflusjá
  (oscilloscope), sendir (transmitter), viðtæki (receiver), liði /
  rafliði (relay), rofi (switch), síriti (recorder), margfaldari
  (multiplier), breytir (converter), skriftumál (scripting language),
  kembing / kemba (debugging), tímalína (timeline), klippiborð
  (clipboard), inntak / úttak (input / output), flipi (tab), sleði
  (slider), bendill (pointer), tvíunda- (binary), aðfeldi (factorial),
  rið (hertz), talnaborð (numeric keypad), ásláttur
  (keystroke), forstilla (preset), vista, afturkalla, afrita, líma,
  flytja inn / út, ritill (editor), díll (pixel), tengill (link),
  límmiði (sticker), hnútur (node), skammhlaup (short circuit).
- Íðorðabanki Árnastofnunar (idord.arnastofnun.is) could not be
  consulted from the build environment (its pages need a browser).

## Open uncertainties

- *XEÐA* / *XEÐA-gátt* is formed after *og-gátt*, *eða-gátt*;
  Tölvuorðasafnið calls the exclusive-or gate *aðeins-eða-gátt* (also
  *misgildisgátt*), which is too long for the part's labels and picture;
  the help's index lists it as a keyword.
- *RÆSA* for GO is a choice (a verb, as on Icelandic machines' start
  buttons); *AF STAÐ* was the alternative.
- The Coin Toss's sides: Icelandic coins show the land spirits
  (*landvættir*) on one side and a sea creature on the other; the
  pictures say *LAND* / *SJÓR* (land and sea: *VÆTTIR* / *FISKUR* were
  wider than the coin's 28-pixel window). No fixed Icelandic
  heads-or-tails pair was confirmed.
- *Dómari* (judge) for the Win / Lose Checker, *Tölusafnari* for the
  Totaler, *Dínamítkveikja* for the Dynamite Plunger, *Frádragari* for
  the Subtractor and *Víxlari* for the Switcher are the pack's own
  names.
- *diskmynd* for a CD image is common usage; it was not found in the
  term banks consulted.
- *Ljósaskilti* (a lit sign) for the Billboard, shorter than
  *Auglýsingaskilti*; the part shows lit, scrolling text.
- Labels still more than a fifth longer than both English and Swedish,
  with no shorter word that keeps the meaning: *Í lagi* and *Hætta við*
  (OK, Cancel: the Icelandic Windows words), *Forstillt*, *Skipanagluggi*
  (Console), *Af handahófi* (Random),
  *Flatarmál/rúmmál*, *Afturkalla*, *Efnisyfirlit*, *Snúa aftur*
  (Revert), *Niður um fimmund*, *Annað veldi*. All fit their controls.
