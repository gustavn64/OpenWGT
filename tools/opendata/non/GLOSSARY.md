# OpenWGT in Old Norse (non): glossary and notes

This is a historical-language localization. Old Norse had no words for
computers, files, sound recording or logic gates; most of the game's
technical vocabulary here is therefore modern coinage from attested roots
(see the etymological glossary below, where every coinage is marked as
such and its formation given). The attested words were checked against
the dictionaries listed under References. Corrections are welcome.

## Period, variety and spelling

- **Variety:** Old West Norse, in the Old Icelandic form of about 1200-1250
  (the language of the classical sagas as normally edited).
- **Spelling:** the standard normalized orthography of the editions in the
  *Íslenzk fornrit* series and of the dictionaries of Zoëga (1910) and
  Cleasby & Vigfusson (1874), in the "modernized" form Íslenzk fornrit uses:
  - **ö** for both the o-ogonek vowel (u-umlaut of a: *hönd*, *söngr*,
    *tölu*) and the o-slash vowel (front rounded o; the game uses the common
    normalized *gera*, not a form with o-slash): Windows-1252 has no
    o-ogonek, and Íslenzk fornrit writes ö for both, so the mapping loses
    no distinction that the edition itself keeps. The dictionaries'
    o-ogonek and o-slash headwords are read with ö here (Zoëga's headword
    for "hand" is written *hönd*).
  - **æ** for both *æ* and the oe-ligature (*færa*, *bæta*, *dæmi*).
    Windows-1252 has the oe-ligature, but the port's bitmap fonts do not
    draw it reliably, and Íslenzk fornrit writes æ; the dictionaries'
    oe-ligature headwords are therefore spelled with æ here (Zoëga's
    headword for "to bring" is written *færa*).
  - long vowels with the acute (á é í ó ú ý), þ and ð as in the editions;
    no length marks on consonants beyond doubling.
  - middle voice in **-sk** (*opnask*, *finnsk*, *breytisk*), not the later
    -st; **ór** (not úr), **hon** (not hún), **ok** (not og), **ek** (not
    ég), **eigi**/**ekki**, nominative **-r** without a svarabhakti vowel
    (*maðr*, *hlutr*, *þráðr*).
  - **pt** for the old labial before t, as in the dictionaries' headwords
    (*eptir*, *aptr*, *opt*/*optar*, *lopt*), and **z** where the
    dictionaries write it (*hirzla*, *gæzla*, *neztr*, 2nd person *bazt*).
  - **v** is dropped before **u** and **o** as in the editions
    (*valslöngva*, but *valslöngu*, *valslöngunni*).
- **Grammar** follows Gordon and Barnes (see References): strong and weak
  declension, case government of prepositions (*í*, *á* with dat./acc.,
  *ór*, *frá* with dat., *til* with gen.), verbs agreeing in person and
  number.

## Address and style

- The player is addressed with **þú** (singular), as in the sagas; commands
  use the singular imperative (*Opna*, *Geym*, *Drep á*, *Ýt á*, *Vel*,
  *Tak*, *Sæk*, *Lát*, *Breyt*, *Hætt við*).
- Menu items and buttons are imperatives or nouns; help and part
  descriptions are plain, short main clauses. Long technical English
  sentences are split or simplified.

## Numbers, units, typography

- Arabic digits as the game needs them. Number format as in Icelandic
  today: decimal comma, thousands point (*8.848 m*, *0,17 g*, *5,99E+24
  kg*).
- Metric units, as the Swedish overlay converts them (m, kg, km/h, cm);
  musical note B is written **H**, as in Icelandic and Swedish.
- Quotation marks and dashes as in the English files; no typographic
  quotes are introduced. All files are Windows-1252.
- Capital letters for the game's keyword-like states as in English
  (GAKK, STÖÐVA, Á, AF, SATT, ÓSATT).

## Core terms

| English | Old Norse | Note |
|---|---|---|
| widget | **smíð** f. (pl. smíðir) | "a piece of craftsmanship" |
| part | **hlutr** m. | |
| puzzle | **gáta** f.; solve = **ráða** | unsolved = *óráðinn* |
| parts tray | **hlutakista** f. | "parts chest" |
| folder (of the tray) / page | **hólf** n. / **blað** n. | |
| worksheet | **smiðja** f. | "smithy, workshop" |
| wire | **þráðr** m. | |
| knot | **knútr** m. | |
| joint | **liðr** m. | |
| tools (pointer, cut, move) | **Ör**, **Skæri**, **Hönd** | arrow, shears, hand |
| GO / STOP | **GAKK** / **STÖÐVA** | imperatives of *ganga*, *stöðva* |
| ON / OFF | **Á** / **AF** | |
| YES / NO | **JÁ** / **NEI** | |
| TRUE / FALSE | **SATT** / **ÓSATT** | |
| AND / OR / XOR / NOT | **OK** / **EÐA** / **XEÐA** / **EIGI** | gates: *OK-hlið* etc. (*hlið* n. "gate") |
| Preset / Custom | **Valit** / **Eigit** | "chosen" / "one's own" |
| Doc | **Doc** | the game's character, a name |
| CD / CD image | **skífa** f. / **skífumynd** f. | "disc" |
| Settings | **Skipan** f. | "arrangement" |
| save / open / load | **geyma** / **opna** / **sækja** | |
| clipboard | **spjald** n. | "tablet" |
| stand-alone widget | **sjálfgeng smíð** | "self-going work" |
| input / output | **inngangr** / **útgangr** m. | |
| script (of a part) / editor | **galdr** m. / **ritill** m. | "spell"; scripted part *galdrahlutr* |
| click / right-click | **drepa á** / **drepa hægra knappi á** | "strike on" |
| press (a button, the GO button) | **ýta á** | "push on" |
| file / folder (on disk) | **skrá** f. / **hirzla** f. | |
| window / screen | **gluggr** m. / **skjár** m. | |
| tick | **slag** n. | "beat" |
| computer | **reiknivél** f. | |
| memory / disk | **minni** n. / **diskr** m. | |
| program | **forrit** n. | |
| link | **hlekkr** m. | "chain link" |
| download / record | **sækja** / **taka upp** | |
| signal | **merki** n. | |
| text / letter, digit / number | **letr** n. / **stafr** m. / **tala** f. | |
| mouse / key / keyboard | **mús** f. / **lykill** m. / **lyklaborð** n. | |
| second / minute / hour | **sekúnda** / **mínúta** / **stund** f. | |
| pixel | **depill** m. | "dot" |
| gravity | **fallafl** n. | "fall-strength" |
| OK (button) / Cancel | **Gott** / **Hætt við** | |
| Ready (status bar) | **Til reiðu** | |
| Help | **Hjálp** f. | |
| to wire, connect | **tengja** (imp. *Teng*) | one verb throughout |
| Oscilloscope | **Sveiflusjá** f. | after modern Icelandic |
| Sender / Receiver | **Sendir** / **Viðtakandi** m. | |
| channel / Channel name: | **rás** f. / **Rásarnafn:** | |
| BUSY | **Í ÖNNUM** | "in the midst of work" |
| SEND / RECEIVE (picture words) | **SEND** / **TAK VIÐ** | imperatives |
| Random (channel button) | **Kasta hlut** | "cast a lot" |
| Timing: | **Tímamál:** | |
| Dots only | **Deplar einir** | |
| Stand-alone (window title) | **Sjálfgengt** | |

## Strings left as in English, and why

- **Doc**: the game's character, a proper name.
- **OpenWGT**, **Widget Workshop**, **Maxis**, **JavaScript**, **definePart**,
  **.WGT**, **.WAV**, **.js**, key names (Ctrl, F1-F8): names and code.
- **Mount Everest**, **Empire State Building**, **Apollo 10**, **T. rex**,
  **Vesuvius**, planet names (Latin forms *Merkurius*, *Saturnus*,
  *Neptunus*, as in medieval learned texts): proper names.
- **Sin**, **Cos**, **Tan**, **Hz**, **km/h**, **E+24**: mathematical and
  unit symbols.
- Dialog 2026 item **Button**: kept as in the Swedish overlay (an internal
  control the game never shows).
- **Pic...** names, edit-field filters such as *5#*, ids and radio-group
  digit suffixes: code, unchanged by rule.
- Strings 59136-59141 are left out, as in the Swedish overlay.

## Open uncertainties

- Many technical words are coinages (marked COINED below); several follow
  modern Icelandic (*reiknivél*, *forrit*, *skrá*, *tíðni*, *sveiflusjá*,
  *þríund/fimmund/áttund*), which is the most natural source of
  transparent native formations, but they are not Old Norse.
- *Hlutfall* for the Random Number Generator uses the attested sense
  "casting of lots"; in modern Icelandic the word means "ratio".
- *Fallafl* (gravity) was chosen over the modern Icelandic *þyngdarafl*
  because the latter does not fit the dialog labels.
- *GAKK*/*STÖÐVA* and *HREINSA* (RESET) are longer than the Swedish picture
  words; no shorter period word fits the sense.
- The receiver's name *Viðtakandi* is 2 px wider than its label in the
  Receiver dialog (the Swedish *Mottagare* does not fit either).
- Gender agreement of labels that stand next to a value (e.g. "SATT er
  fyrri talan er: minni en hin síðari.") was solved with constructions
  that read correctly for the feminine *tala*; a few such splices are
  unavoidably stilted.

## References

- Geir T. Zoëga, *A Concise Dictionary of Old Icelandic*. Oxford:
  Clarendon Press, 1910.
- Richard Cleasby and Gudbrand Vigfusson, *An Icelandic-English
  Dictionary*. Oxford: Clarendon Press, 1874.
- *ONP: Dictionary of Old Norse Prose / Ordbog over det norrøne
  prosasprog*. University of Copenhagen, onp.ku.dk.
- E. V. Gordon, *An Introduction to Old Norse*. Oxford: Clarendon Press,
  1927 (2nd ed., rev. A. R. Taylor, 1957).
- Michael P. Barnes, *A New Introduction to Old Norse. Part I: Grammar*.
  London: Viking Society for Northern Research, 1999.
- *Íslenzk fornrit*. Reykjavík: Hið íslenzka fornritafélag, 1933- (the
  normalized spelling followed here).

In the glossary below, ATTESTED means the word is a headword (or the
regular inflected form of one) in Zoëga 1910 ("Z") and/or Cleasby &
Vigfusson 1874 ("CV"), checked against digitized texts of both; the sense
used in the game may be an extension of the dictionary sense, which the
note then says. ONP was not searched entry by entry, so no claim is made
about ONP attestation. COINED means no headword was found in either
dictionary; the note gives the formation from attested elements.

The glossary lists every content word of the overlay (strings, menus,
dialogs, part texts, help, recipes, picture words, the port's own words)
under its dictionary form, in the game's spelling. Left out are function
words (pronouns, articles, numerals, the common prepositions, conjunctions
and adverbs), proper names, and code or English names (see above). Zoëga
spells the negative prefix ó- as ú-; such words are marked "Z spells ú-".
The dictionary sense column gives the first sense of the first matching
headword, abridged; where the game uses another sense or another headword
of the same spelling, the note says so.

## Etymological glossary

<!-- generated from the project's lexicon; do not edit by hand below -->

| Word | Dictionary sense (first sense, abridged) | Status | Note: sense in the game, or formation |
|---|---|---|---|
| aðfeldi |  | COINED | factorial; modern Icelandic mathematical term |
| afl | m. hearth of a forge | ATTESTED Z, CV | here afl n. "strength, force" (the second headword) |
| aldr | m. age, life-time | ATTESTED Z, CV | age |
| aldri | adv. never | ATTESTED Z, CV |  |
| amerískr |  | COINED | American; Ameríka (name) + -skr adjective suffix, after norrænn/enskr |
| andi | m. breath, breathing | ATTESTED Z, CV |  |
| annarrhvárr | adj. pron. in dual sense, [A. S. oþar-hveða], Lat. ... | ATTESTED CV | either (of two); neuter annathvárt ... eða used for either ... or |
| annáll | m. chronological register, annals | ATTESTED Z, CV |  |
| áfram | adv. forward, onward | ATTESTED Z, CV |  |
| án | prep. without | ATTESTED Z, CV |  |
| ár | n. year | ATTESTED Z, CV | here ár n. "year" |
| áttfaldr | adj. eightfold | ATTESTED CV | eightfold; átta num. + -faldr as in tvífaldr |
| áttund |  | COINED | octave, after modern Icelandic; átta num. + -und as in tíund |
| bandleikari |  | COINED | Tape Player part; band + leikari, calque of sv bandspelare |
| beinn | a. straight | ATTESTED Z, CV | straight (beint) |
| beita | f. bait, esp. for fish | ATTESTED Z, CV | here "to apply, use" |
| benda | v. to beckon, make a size with the head or hand | ATTESTED Z, CV | "to point" |
| bending | f. sign, token | ATTESTED Z, CV | sign, token, hint |
| bera | v. to bear, carry, convey | ATTESTED Z, CV | bring |
| berr | a. bare, naked | ATTESTED Z, CV |  |
| biðja | v. to ask, beg a thing of one | ATTESTED Z, CV |  |
| bil | n. an open space left | ATTESTED Z, CV | range (talnabil) |
| bila | v. to give way, break, crack | ATTESTED Z, CV | to give way, break |
| birta | v. to brighten, light up, illuminate | ATTESTED Z, CV | appear (birtisk) |
| bitasamleggjari |  | COINED | bit adder (8-bit adder sample); biti m. + samleggjari (see that word) |
| biti | m. bit, mouthful | ATTESTED Z, CV |  |
| bíða | v. to abide, wait for, with gen., bíð þú mín hér, wait for ... | ATTESTED Z, CV | wait |
| blað | n. leaf of a plant | ATTESTED Z, CV |  |
| blanda | v. to blend, mix, e-t e-u, with a thing | ATTESTED Z, CV | mix |
| blár | a. blue, livid | ATTESTED Z, CV | blue |
| blika | v. to gleam, twinkle | ATTESTED Z, CV | to gleam, twinkle |
| boð | n. bid, offer | ATTESTED Z, CV | message |
| boðfjöl |  | COINED | billboard; boð n. + fjöl f. |
| bogmaðr | m. bowman, archer | ATTESTED Z, CV |  |
| braut | f. road | ATTESTED Z, CV | track |
| breyta | v. to change, alter | ATTESTED Z, CV | change |
| breyting | f. change | ATTESTED Z, CV |  |
| brot | n. breaking | ATTESTED Z, CV |  |
| brott | adv. away, off, = braut, burt | ATTESTED Z, CV |  |
| bumbusláttr |  | COINED | drumbeat (sound list); bumba f. + sláttr m. |
| búfé | n. live stock, esp. the milch kine | ATTESTED Z, CV | livestock ("barnyard") |
| búgarðr | m. farm | ATTESTED Z, CV | farmyard |
| byggja | v. older form byggva | ATTESTED Z, CV | build (on) |
| bylgja | f. billow | ATTESTED Z, CV |  |
| byrja | v. to originate | ATTESTED Z, CV | start |
| byssukúla |  | COINED | bullet (Converter speeds); byssa f. (Cleasby-Vigfusson: box; later gun) + kúla f. |
| bæta | v. to better, improve | ATTESTED Z, CV |  |
| dagr | m. day | ATTESTED Z, CV | day |
| deila | v. to divide into parts | ATTESTED Z, CV | divide |
| deilari |  | COINED | Divider (part); deila v. + agent suffix -ari |
| depill | m. spot, dot | ATTESTED Z, CV | dot, pixel; attested headword, sense extended here |
| diskr | m. plate, dish | ATTESTED Z, CV | here "disk" (computer), from "plate, dish" |
| dómari | m. judge | ATTESTED Z, CV | m. judge (dómarans er at sitja). |
| draga | v. to draw, drag, pull | ATTESTED Z, CV | here "to drag, draw" |
| dragslá |  | COINED | Slider (part); draga v. + slá f. |
| draugligr |  | COINED | spooky (sound list); draugr m. + -ligr adjective suffix |
| drepa | v. I. with acc. or absol | ATTESTED Z, CV |  |
| duga | v. to help, aid, support, with dat | ATTESTED Z, CV | work, suffice |
| dýr | n. animal, beast, quadruped, opp. to birds and reptiles | ATTESTED Z, CV | animal |
| dýrahljóð |  | COINED | animal sound(s); dýr n. + hljóð n. |
| dæmi | n. proof, reason | ATTESTED Z, CV | case |
| efni | n. stuff, material | ATTESTED Z, CV |  |
| efri | a. compar | ATTESTED Z, CV |  |
| eigandi | m. owner, possessor | ATTESTED Z, CV | owner |
| eigin | n. one’s own, one’s property | ATTESTED Z, CV | "own" |
| eiginn | a. own, proper | ATTESTED Z, CV |  |
| eignarréttr |  | COINED | copyright; eign f. + réttr m. |
| einhverr | pron. see einnhverr | ATTESTED Z, CV |  |
| einkunn | f. mark of ownership | ATTESTED Z, CV |  |
| einungis | adv. like öllungis, solely, only | ATTESTED CV |  |
| eldfjall | n. a fire-hill, volcano | ATTESTED CV |  |
| eldhúsklukka |  | COINED | kitchen timer (sound list); eldhús n. + klukka f. |
| ella | adv. conj. else, otherwise | ATTESTED Z, CV |  |
| enda | conj. with subj | ATTESTED Z, CV | end |
| endimark | n. limit, end | ATTESTED Z, CV | limit, end, goal ("finish line") |
| eptirmynd | f. a copy, drawing | ATTESTED CV | copy |
| eyða | v. to make empty | ATTESTED Z, CV |  |
| eyðimerkrmús |  | COINED | gerbil; eyðimörk 'desert' + mús 'mouse' |
| fagna | v. to rejoice in a thing | ATTESTED Z, CV |  |
| fagr | a. fair, fine, beautiful | ATTESTED Z, CV | fair (comp. fegri) |
| falla | v. to fall | ATTESTED Z, CV | fall |
| fallafl |  | COINED | gravity; fall n. + afl n. ("fall-strength"; modern Icelandic þyngdarafl did not fit) |
| fallklefi |  | COINED | Gravity Chamber (part); fall n. + klefi m. |
| fara | v. to move, pass along, go | ATTESTED Z, CV |  |
| fastr | a. fast, firm, sticking fast to the spot | ATTESTED Z, CV |  |
| fá | v. to grasp with the hands, get hold of | ATTESTED Z, CV | be available (fæsk) |
| fela | v. to hide, conceal | ATTESTED Z, CV |  |
| ferð | f. journey | ATTESTED Z, CV | speed; trip; attested headword, sense extended here |
| ferhyrndr | a. with four corners, square | ATTESTED Z |  |
| ferill | m. track, trace | ATTESTED Z, CV | trace, graph |
| ferningr |  | COINED | square; not in Zoega/CV under this form; formation from attested parts, see glossary |
| ferningsrót |  | COINED | square root; ferningr + rót |
| fet | n. pace, step | ATTESTED Z, CV | foot |
| fimmund |  | COINED | fifth (interval), after modern Icelandic; fimm num. + -und as in tíund |
| finna | v. to find | ATTESTED Z, CV | find out |
| fiskr | m. fish | ATTESTED Z, CV |  |
| fíll | m. elephant | ATTESTED Z, CV | elephant |
| fílshjarta |  | COINED | elephant heart (Heart part); fíll m. + hjarta n. |
| fjarlægð | f. distance, Rb. 476, passim | ATTESTED CV | distance |
| fjarri | adv. far off | ATTESTED Z, CV |  |
| fjórði | adj. [Germ. vierte | ATTESTED CV |  |
| fjórfaldr | a. fourfold | ATTESTED Z | fourfold; fjórir num. + -faldr as in tvífaldr |
| fjórkvísl |  | COINED | Four-way Splitter; fjórir num. + kvísl f. |
| fjöðr | f. feather, quill | ATTESTED Z, CV |  |
| fleiri | a. compar | ATTESTED Z, CV |  |
| fljúga | v. to fly | ATTESTED Z, CV | fly |
| flokkr | m. body of men | ATTESTED Z, CV | group, body of men |
| fluga | f. fly | ATTESTED Z, CV |  |
| flugskip |  | COINED | airplane (Converter speeds); fljúga v. + skip n. |
| flökta | v. to, flutter and fly about | ATTESTED Z, CV | to flutter |
| forrit |  | COINED | for- + rit n.: program (modern Icelandic) |
| frádragari |  | COINED | Subtractor (part); frá prep. + draga v. + agent suffix -ari |
| frádráttarmerki |  | COINED | minus sign; frádráttr + merki |
| frjáls | a. free, opp. to þræll | ATTESTED Z, CV | free |
| fróðleikr | m. knowledge, information | ATTESTED Z, CV | information, facts |
| fullorðinn | pp. full-grown, of age | ATTESTED Z |  |
| fullr | a. full of | ATTESTED Z, CV |  |
| fylgja | v. to accompany, help, with dat | ATTESTED Z, CV | "to follow" |
| fylla | v. to fill | ATTESTED Z, CV | fill |
| fyrirsögn | f. dictation, instruction | ATTESTED Z, CV | dictation, instruction; used for puzzle instructions and for a title |
| fyrr | adv. before, sooner | ATTESTED Z, CV |  |
| fyrri | a. compar. former | ATTESTED Z, CV | "the former, first (of two)" |
| fyrst | adv. superl. first | ATTESTED Z |  |
| fyrstr | a. superl. the first, foremost | ATTESTED Z |  |
| fæða | v. to feed, give food to | ATTESTED Z, CV | here "to feed" (a value into a part) |
| færa | v. to bring, convey | ATTESTED Z, CV |  |
| galdr | m. magic song, charm | ATTESTED Z, CV | here "script" (of a scripted part), from "charm, spell" |
| galdrahlutr |  | COINED | Script part (addendum); galdr m. + hlutr m. |
| galdraritill |  | COINED | script editor; galdr m. + ritill (see that word) |
| gamall | a. old | ATTESTED Z, CV |  |
| ganga | v. to walk | ATTESTED Z, CV | "to go"; GAKK (imperative) is the game's GO |
| gangr | m. walking | ATTESTED Z, CV |  |
| gaukr | m. cuckoo | ATTESTED Z, CV | cuckoo |
| gáta | f. riddle | ATTESTED Z, CV |  |
| gátuskrá |  | COINED | puzzle file (WIDGET.PZL); gáta f. + skrá f. |
| gefa | v. to give | ATTESTED Z, CV | give; release (gefa út) |
| gegn | prep. with dat., against | ATTESTED Z, CV | here prep. "against" |
| gegnum | prep. with acc. through | ATTESTED Z, CV |  |
| geisli | m. = geisl | ATTESTED Z, CV | radius (sense extended from 'ray'); attested headword, sense extended here |
| gera | v. see gøra | ATTESTED Z, CV | make |
| gerð | see gørð | ATTESTED Z, CV | here "kind, type" |
| gerr | a. see görr | ATTESTED Z, CV | here "ready-made" (alla gerva) |
| geta | v. I. with acc | ATTESTED Z, CV | here "to be able" |
| getgáta | f. guess-work | ATTESTED CV | guess |
| geyma | v. to heed, mind, watch | ATTESTED Z, CV | keep |
| geymsla | f. keeping, care | ATTESTED Z, CV | f. keeping, care. |
| gildi | n. payment, tribute | ATTESTED Z, CV | payment, worth; used for "value" (sense extension) |
| gizka | to guess | ATTESTED CV | guess |
| gígatonn |  | COINED | gigaton (Solar System weights); giga- (Greek, unit prefix) + tonn (loan, ton) |
| gleyma | v. to make a merry noise | ATTESTED Z, CV | here "to forget" (the second headword) |
| gluggr | m. opening | ATTESTED Z, CV | here "window" (of the program) |
| gnýr | m. clash, din | ATTESTED Z, CV | clash, din (noisy room) |
| góðr | a. good, morally commendable | ATTESTED Z, CV |  |
| gólf | n. floor | ATTESTED Z, CV | floor |
| gráða | f. step | ATTESTED Z, CV | step; fig. degree (used for angle degrees) |
| grár | a. grey | ATTESTED Z, CV | grey |
| greina | v. to divide into parts | ATTESTED Z, CV | to divide, distinguish |
| grunnr | m. bottom | ATTESTED Z, CV | here "ground, base" |
| grænn | a. green | ATTESTED Z, CV | green |
| gulr | a. yellow | ATTESTED Z, CV |  |
| gæta | v. to watch, take care of, guard, with gen | ATTESTED Z, CV | keep an eye on |
| gæzla | f. watch, keeping | ATTESTED Z, CV |  |
| gæzluskrá |  | COINED | Watch List (debugger); gæzla f. + skrá f. |
| göltr | m. boar, hog | ATTESTED Z, CV |  |
| hafa | v. to have | ATTESTED Z, CV |  |
| hagligr | a. skilful, handy, neat | ATTESTED Z, CV | handy, fit |
| halda | v. I. with dat | ATTESTED Z, CV |  |
| hali | m. tail | ATTESTED Z, CV | tails (of a coin); attested headword, sense extended here |
| hani | m. cock | ATTESTED Z, CV | rooster |
| happ | n. good luck | ATTESTED Z, CV |  |
| hálfr | a. half | ATTESTED Z, CV |  |
| hár | a. high | ATTESTED Z, CV | here hár a. "high" |
| hefja | v. to heave, raise, lift | ATTESTED Z, CV | raise |
| heill | a. hale, sound | ATTESTED Z, CV | whole (number) |
| heim | adv. home, homewards | ATTESTED Z, CV |  |
| helminga | v. to halve | ATTESTED Z, CV |  |
| helmingr | m. half | ATTESTED Z, CV | half |
| herblástr | m. blast of trumpets | ATTESTED Z, CV |  |
| hertz |  | COINED | unit name, kept as is |
| heyra | v. to hear | ATTESTED Z, CV | hear |
| héri | m. [A. S. hara | ATTESTED CV |  |
| himintungl | n. heavenly body | ATTESTED Z, CV | heavenly body, planet; attested headword, sense extended here |
| himinvág |  | COINED | Solar System sample title ("sky scale"); himinn m. + vág f. |
| hingat | adv. hither | ATTESTED Z, CV |  |
| hirzla | f. keeping | ATTESTED Z, CV | here "folder" (on disk), from "keeping place, box" |
| hjarta | n. heart | ATTESTED Z, CV |  |
| hjálp | f. help | ATTESTED Z, CV |  |
| hjálpa | v. to help | ATTESTED Z, CV | "to help" |
| hjálparefni |  | COINED | help topic; hjálp f. + efni n. |
| hlátr | m. laughter | ATTESTED Z, CV |  |
| hlekkr | m. link | ATTESTED Z, CV |  |
| hlið | n. gate, gateway | ATTESTED Z, CV | side |
| hliðarinngangr |  | COINED | side input: hlið f. (side, ATTESTED) + inngangr |
| hliðartala |  | COINED | value at an input (side number); hlið f. + tala f. |
| hljóð | n. silence, hearing | ATTESTED Z, CV | here "sound" |
| hljóðbreytir |  | COINED | Sound Transformer (part); hljóð n. + breyta v. + agent suffix -ir |
| hljóðgeymir |  | COINED | Recorder (part); hljóð n. + geyma v. + agent suffix -ir |
| hljóðhlutr |  | COINED | sound part: hljóð + hlutr |
| hljóðinngangr |  | COINED | sound input; hljóð n. + inngangr m. |
| hljóðkort |  | COINED | sound card; hljóð + kort 'card' (kort itself a later loan) |
| hljóðnemi |  | COINED | microphone; hljóð + nema 'take'; modern Icelandic |
| hljóðrofi |  | COINED | Sound Switch (part); hljóð n. + rofi (see that word) |
| hljóðskrá |  | COINED | sound file (.WAV); hljóð n. + skrá f. |
| hljóma | to sound, of a musical voice, Pass. passim | ATTESTED CV |  |
| hljómr | m. sound, tune | ATTESTED Z, CV |  |
| hlutakista |  | COINED | parts tray; hlutr m. + kista f. |
| hlutfall | n. casting of lots | ATTESTED Z, CV | Random Number Generator ("casting of lots"); modern Icelandic "ratio" |
| hluti | m. part | ATTESTED Z, CV |  |
| hlutr | m. lot | ATTESTED Z, CV | here "thing, object", used for the game's "part" |
| hlýða | v. to listen | ATTESTED Z, CV | listen |
| hraðr | a. swift, fleet | ATTESTED Z, CV | swift (comparative hraðar) |
| hreinn | a. clean | ATTESTED Z, CV | pure |
| hreinsa | v. to make clean, cleanse | ATTESTED Z, CV |  |
| hreyfa | v. to move, stir, with acc | ATTESTED Z, CV |  |
| hringr | m. ring, circle | ATTESTED Z, CV | circle |
| hrútr | m. ram | ATTESTED Z, CV |  |
| hugboðsspjald |  | COINED | tip cards (Tips menu); hugboð n. + spjald n. |
| hugr | m. mind | ATTESTED Z, CV |  |
| hundr | m. dog, hound | ATTESTED Z, CV | dog |
| hundshjarta |  | COINED | dog heart (Heart part); hundr m. + hjarta n. |
| hvárki | see hvárrgi | ATTESTED CV | neither |
| hverfa | v. to have a circular or rotatory motion, turn round | ATTESTED Z, CV | here "to turn" (Hverf aftr = Revert) |
| hvíla | v. with acc. to rest | ATTESTED Z, CV | "to rest" |
| hvíld | f. rest, repose | ATTESTED Z, CV |  |
| hæð | f. height | ATTESTED Z, CV | height |
| hægr | a. easy, convenient | ATTESTED Z, CV | easy (comp. hægra) |
| hætta | v. to leave of, with dat | ATTESTED Z, CV | here "to stop, quit" (Hætt við = Cancel) |
| höfuð | n. head | ATTESTED Z, CV | heads (of a coin); attested headword, sense extended here |
| höfuðrofi |  | COINED | "master switch": höfuð + rofi (rofi itself COINED, see main glossary) |
| högg | n. stroke, blow | ATTESTED Z, CV |  |
| hönd | f. hand | ATTESTED Z, CV |  |
| illa | adv. badly, ill | ATTESTED Z |  |
| innganga | f. entrance | ATTESTED Z, CV |  |
| inngangr | m. = innganga | ATTESTED Z, CV | input |
| inni | adv. in-doors | ATTESTED Z, CV | here inni adv. "inside" |
| jafn | a. even | ATTESTED Z, CV | equal |
| jafna | v. to cut even, to trim | ATTESTED Z, CV | round (a number) |
| jafnan | adv. constantly, always | ATTESTED Z, CV | normally, always |
| jafnhár |  | COINED | equal to (Comparer, "equally high"); jafn a. + hár a. |
| jafnmargr |  | COINED | equally many; jafn a. + margr a. |
| jafnskjótt | adv. immediately, at once | ATTESTED Z | as soon as |
| jarðardagr |  | COINED | Earth day (Solar System); jörð f. + dagr m. |
| jarðarstund |  | COINED | Earth hour (Solar System); jörð f. + stund f. |
| já | adv. yea, yes | ATTESTED Z, CV | "yes"; JÁ is the game's YES |
| járnmaðr |  | COINED | iron man (song sample); járn n. + maðr m. |
| jörð | f. earth, opp. to himinn | ATTESTED Z, CV |  |
| jötunn | m. giant | ATTESTED Z, CV | giant |
| kalla | v. to call, shout, cry | ATTESTED Z, CV |  |
| kanna | f. can, tankard | ATTESTED Z, CV | explore |
| kast | n. cast, throw of a net | ATTESTED Z, CV |  |
| kasta | v. to cast, throw, with dat | ATTESTED Z, CV | toss |
| keppa | v. to contend, strive hard | ATTESTED Z, CV | to contend, strive (race) |
| kista | f. chest | ATTESTED Z, CV |  |
| kílógramm |  | COINED | kilogram; loan |
| kílómetri |  | COINED | kilometre; loan |
| klapp | n. pat, patting | ATTESTED Z, CV | clap |
| klappa | v. to pat, stroke gently | ATTESTED Z, CV |  |
| klapprofi |  | COINED | clap switch: klapp (ATTESTED) + rofi |
| klefi | m. closet | ATTESTED Z, CV |  |
| kliðr | m. din, murmur | ATTESTED Z, CV | buzzer; attested headword, sense extended here |
| klukka | f. bell | ATTESTED Z, CV | here "clock", from "bell" |
| klukknahljóð | n. peal of bells | ATTESTED Z |  |
| klukkugerð |  | COINED | clock type (Digital Clock dialog); klukka f. + gerð f. |
| knappr | m. knob | ATTESTED Z, CV | knob |
| knútr | m. knot | ATTESTED Z, CV |  |
| knýja | v. to knock | ATTESTED Z, CV |  |
| knöttr | m. ball | ATTESTED Z, CV |  |
| koma | v. to come | ATTESTED Z, CV | "to come" |
| kostr | m. choice, alternative | ATTESTED Z, CV |  |
| kósínus |  | COINED | cosine; Latin loan |
| krabbi | m. a crab | ATTESTED Z, CV |  |
| kunna | v. to know, understand | ATTESTED Z, CV |  |
| kúla | f. knob, boss, ball | ATTESTED Z, CV | sphere |
| kveðja | v. to call on, summon | ATTESTED Z, CV | here "greeting" |
| kveikja | v. to light, kindle | ATTESTED Z, CV | turn on (kindle) |
| kvikna | v. to quicken, come to life | ATTESTED Z, CV | to come to life, kindle (bulbs light up) |
| kvísl | f. branch | ATTESTED Z, CV |  |
| kyrr | a. still, quiet, at rest | ATTESTED Z, CV |  |
| kýr | f. cow | ATTESTED Z, CV | cow |
| köttr | m. cat | ATTESTED Z, CV | cat |
| lag | n. stratum, layer | ATTESTED Z, CV | here "tune, melody" |
| laga | v. to prepare, make ready | ATTESTED Z, CV |  |
| langr | a. long, of space and time | ATTESTED Z, CV |  |
| lágr | a. low, low down | ATTESTED Z, CV |  |
| láss | m. lock | ATTESTED Z, CV |  |
| láta | v. to set, put, place | ATTESTED Z, CV |  |
| leggja | v. to lay, place | ATTESTED Z, CV |  |
| leið | f. way | ATTESTED Z, CV | way |
| leika | v. to play | ATTESTED Z, CV | here "to play" (a sound, a game) |
| leikinn | a. playful, gay | ATTESTED Z, CV |  |
| leikr | m. game, play, sport | ATTESTED Z, CV | here "game, play" |
| leita | v. to seek, search, with gen | ATTESTED Z, CV |  |
| lengd | f. length | ATTESTED Z, CV | length |
| lengr | adv. compar., see lengi | ATTESTED Z |  |
| león | n. lion | ATTESTED Z, CV |  |
| lesa | v. to pick up, gather | ATTESTED Z, CV | read |
| lestr | m. f. reading | ATTESTED Z, CV |  |
| letr | n. letters, writing | ATTESTED Z, CV |  |
| letrhlutr |  | COINED | text part (part group); letr n. + hlutr m. |
| letrskrá |  | COINED | text file; letr n. + skrá f. |
| leyfi | n. leave, permission | ATTESTED Z, CV | n. leave, permission. |
| leynd | f. secrecy, concealment, hiding | ATTESTED Z, CV |  |
| leynihurð |  | COINED | secret door (sample); leyni n. + hurð f. |
| léttr | a. light, opp. to þungr | ATTESTED Z, CV | light, easy |
| liðr | m. joint of the body | ATTESTED Z, CV |  |
| litblandari |  | COINED | Color Mixer (part); litr m. + blanda v. + agent suffix -ari |
| litr | m. colour, hue | ATTESTED Z, CV | colour |
| líða | v. to go, pass, glide | ATTESTED Z, CV | pass (of time) |
| lína | f. line, rope | ATTESTED Z, CV | here "line" |
| línurit |  | COINED | chart, Strip Chart (part), after modern Icelandic; lína f. + rit n. |
| lítill | a. little, small in size | ATTESTED Z, CV |  |
| ljós | n. a burning light | ATTESTED Z, CV | light |
| ljósaleikr |  | COINED | ljós n. + leikr m.: light show |
| ljósker | n. lantern, lamp | ATTESTED Z, CV |  |
| ljósrofi |  | COINED | Light Switch (part); ljós n. + rofi (see that word) |
| loga | v. to burn with a flame, to blaze | ATTESTED Z, CV | to burn with a flame (a light stays lit) |
| loka | f. bolt of a door | ATTESTED Z, CV | here "to close" |
| lopt | n. air, atmosphere, sky | ATTESTED Z, CV | air, atmosphere |
| lúðr | m. trumpet | ATTESTED Z, CV |  |
| lúka | v. to shut | ATTESTED Z, CV |  |
| lykildrep |  | COINED | Keypress (part); lykill m. + drep n. |
| lykill | m. key | ATTESTED Z, CV |  |
| lykiltala |  | COINED | key number (Keypress letter code); lykill m. + tala f. |
| lyklaborð |  | COINED | keyboard; not in Zoega/CV under this form; formation from attested parts, see glossary |
| lýsa | v. to light up, illuminate | ATTESTED Z, CV | light up |
| lægja | v. to lower, let down | ATTESTED Z, CV | lower |
| læsa | v. to lock, with dat | ATTESTED Z, CV |  |
| maðr | m. man | ATTESTED Z, CV | person |
| mannshjarta |  | COINED | human heart (Heart part); maðr m. + hjarta n. |
| margfalda | v. to multiply | ATTESTED Z, CV | multiply |
| margfaldandi |  | COINED | factor (multiplier factor): pres. part. of margfalda (itself COINED with Margfaldari) |
| margfaldari |  | COINED | Multiplier (part); margfalda v. + agent suffix -ari |
| margfeldi |  | COINED | product; margfalda + -i, modern Icelandic |
| margr | a. in sing. a collect. sense, both as subst. and a., many a | ATTESTED Z, CV | "many" |
| mark | n. mark, token, sign | ATTESTED Z, CV | mark, sign; used for target/limit |
| mál | n. speech, faculty of speech | ATTESTED Z, CV | measure, measurement system |
| málbreytir |  | COINED | Converter (part, converts measures); mál n. + breyta v. + agent suffix -ir |
| málmbylgja |  | COINED | metal waves (sound list); málmr m. + bylgja f. |
| meðaltal |  | COINED | average; meðal + tal, modern Icelandic |
| mega | v. to be able to do, with acc | ATTESTED Z, CV |  |
| merki | n. boundary, = landa~ | ATTESTED Z, CV | here "sign, signal" |
| metramál |  | COINED | metric system; metri + mál |
| metri |  | COINED | metre; Latin/French loan as in modern Icelandic |
| miðja | f. the middle | ATTESTED Z, CV |  |
| miðnætti | n. midnight | ATTESTED Z, CV |  |
| mikill | a. great, tall, of stature | ATTESTED Z, CV |  |
| minnka | v. to lessen, diminish | ATTESTED Z, CV | dim (lessen) |
| mínúta | f. a minute in time or degree, Rb | ATTESTED CV |  |
| mjök | adv. with verbs, much, greatly | ATTESTED Z, CV |  |
| muna | v. to remember | ATTESTED Z, CV | here "to remember" |
| munr | m. mind | ATTESTED Z, CV | difference |
| mús | f. mouse | ATTESTED Z, CV | here also the computer mouse |
| músarknappr |  | COINED | Mouse Button (part); mús f. + knappr m. |
| músferðarmælir |  | COINED | Mouse Distance Measurer (part); mús f. + ferð f. + mælir m. |
| mynd | f. shape, form | ATTESTED Z, CV | here "picture, image" |
| myndaröð |  | COINED | picture set (Graphic Projector); mynd f. + röð f. |
| myndvarpi |  | COINED | Graphic Projector (part); mynd f. + varpa v. + agent suffix -i |
| mæla | v. to speak, with acc. and absol | ATTESTED Z, CV | measure |
| mælir | m. measure | ATTESTED Z, CV |  |
| mær | a. = mjór | ATTESTED Z, CV | here Mærin "the Maiden" (Virgo) |
| nafn | n. name | ATTESTED Z, CV |  |
| naut | n. neat, cattle | ATTESTED Z, CV | here Nautit "the Bull" (Taurus) |
| ná | v. to get hold of, reach, overtake, with dat | ATTESTED Z, CV |  |
| náð | f. grace, mercy, = miskunn | ATTESTED Z, CV |  |
| neðri | a. compar. lower, nether | ATTESTED Z, CV |  |
| neðstr |  | COINED | lowest; superlative of neðri a. (Zoëga gives neztr) |
| nefna | v. to name | ATTESTED Z, CV | "to name" |
| nei | adv. kveða ~ við e-u, to say no to | ATTESTED Z, CV |  |
| nið | n. pl. the waning moon | ATTESTED Z, CV |  |
| niðri | adv. down, in a low position | ATTESTED Z, CV |  |
| nóg | adv. enough | ATTESTED Z |  |
| nógr | a. ample, abundant = gnógligr, gnógr | ATTESTED Z, CV | enough |
| núll |  | COINED | zero; Latin loan, modern Icelandic |
| nýr | a. new | ATTESTED Z, CV |  |
| nýta | v. to make use of | ATTESTED Z, CV |  |
| næmr | a. quick at learning | ATTESTED Z, CV |  |
| nær | adv. prep. with dat | ATTESTED Z, CV |  |
| næstr | a. superl. next | ATTESTED Z, CV |  |
| of | prep. with dat. and acc., over = yfir | ATTESTED Z, CV | here "too" (of lítill "too small") |
| ofrhlutr |  | COINED | super part (part group); ofr adv. + hlutr m. |
| opinn | a. open | ATTESTED Z, CV | open |
| opna | v. to open | ATTESTED Z, CV | "to open" |
| opt | adv. often, frequently | ATTESTED Z, CV |  |
| orð | n. word | ATTESTED Z, CV |  |
| orðaskrá |  | COINED | orð n. + skrá f.: index (help viewer button) |
| orðsending | f. message | ATTESTED Z, CV | message |
| orðtak | n. phrase, expression | ATTESTED Z, CV | phrase |
| óbreyttr | pp. unaltered | ATTESTED Z (Z spells ú-) | unchanged: ó- + pp. of breyta (ATTESTED) |
| óðr | a. mad, frantic | ATTESTED Z, CV | "mad" (picture word Óðr spekingr, Mad Scientist) |
| ókunnr | a. unknown, strange | ATTESTED Z (Z spells ú-) | as úkunnr (Zoëga ú- spelling): unknown, stranger |
| ólesinn |  | COINED | unread; ó- negative prefix + lesinn, past participle of lesa v. |
| ónefndr |  | COINED | unnamed; ó- negative prefix + nefndr, past participle of nefna v. |
| óopinberr |  | COINED | unofficial; ó- + opinberr (attested 'public') |
| óp | n. shout, shouting, crying | ATTESTED Z, CV | shout |
| ósannr | a. untrue | ATTESTED Z (Z spells ú-) | false (ÓSATT = FALSE); ó- negative prefix + sannr a. |
| ósigr | m. defeat | ATTESTED Z (Z spells ú-) | as úsigr m. defeat (Zoëga spells the negative prefix ú-) |
| ósigrshljóð |  | COINED | lose sound; ó- + sigr (ósigr itself not in Zoëga/CV) + hljóð |
| pakka | að to pack, tie up | ATTESTED CV |  |
| peningr | m. | ATTESTED Z | coin |
| peningskast |  | COINED | Coin Toss (part); penningr m. + kast n. |
| prófa | v. to try | ATTESTED Z, CV | to try, test |
| prýða | v. to adorn, ornament, make beautiful | ATTESTED Z, CV | adorn |
| pund | n. pound | ATTESTED Z, CV | pound |
| raða | [röð], to place in order, with dat | ATTESTED CV | to arrange in a row (imp. rað); röð f. row ATTESTED Zoëga |
| rangr | a. wry, crooked, opp. to rétr’ | ATTESTED Z, CV | wrong |
| rauðr | a. red | ATTESTED Z, CV | red |
| raun | f. trial, test | ATTESTED Z, CV | test; attested headword, sense extended here |
| ráða | v. to advise, counsel, ~ e-m e-t | ATTESTED Z, CV | decide |
| ráðinn | pp. resolved, determined | ATTESTED Z, CV |  |
| rás | f. race, running | ATTESTED Z, CV | here "channel" (Sender/Receiver), extended from "course, running" |
| rásarnafn |  | COINED | rás f. (course, ATTESTED Zoëga) + nafn n.: channel name |
| reiða | v. to cary on horseback | ATTESTED Z, CV | here in til reiðu "ready" (status bar) |
| reikna | this word occurs in writers of the 13th and 14th ... | ATTESTED CV | work out, compute |
| reiknibragð |  | COINED | math function; reikna + bragð 'trick, art' |
| reiknihlutr |  | COINED | math part (part group); reikna v. + hlutr m. |
| reiknispjald |  | COINED | calculator; reikna + spjald 'tablet' |
| reiknivél |  | COINED | computer, after modern Icelandic; reikna v. + vél f. |
| reitr | m. a space marked out | ATTESTED Z, CV |  |
| renna | v. to run | ATTESTED Z, CV | "to run" |
| reyna | v. to try, prove | ATTESTED Z, CV |  |
| reynsla | f. experience, Vídal., freq. in mod. usage | ATTESTED CV |  |
| réttr | a. straight | ATTESTED Z, CV | "right, correct" |
| rit | n. writing | ATTESTED Z, CV | writing; the texts |
| rita | v. to write, = ríta | ATTESTED Z, CV | write, type |
| ritill |  | COINED | editor (of scripts), after modern Icelandic; rita v. + agent suffix -ill |
| rjúfa | v. to break a hole in, break | ATTESTED Z, CV |  |
| rofahlutr |  | COINED | switch part (part group); rofi (see that word) + hlutr m. |
| rofalauss |  | COINED | without a break, continuous; rof n. + lauss a. |
| rofi |  | COINED | switch (Light Switch, Sound Switch); rof n. + agent suffix -i, from rjúfa v. "to break" |
| rúm | n. room, space | ATTESTED Z, CV | volume, room |
| rödd | f. voice | ATTESTED Z, CV | voice |
| röð | f. row, series | ATTESTED Z | set, row |
| saga | v. to saw, cut with a saw | ATTESTED Z, CV | "story, tale" |
| saman | adv. together, in common | ATTESTED Z, CV |  |
| samjafnari |  | COINED | Comparer (part); samjafna v. + agent suffix -ari |
| samleggjari |  | COINED | Adder (part); saman adv. + leggja v. + agent suffix -ari |
| samr | a. the same | ATTESTED Z, CV |  |
| samtala |  | COINED | sum; sam- + tala, modern Icelandic |
| samteljari |  | COINED | Totaler (part); saman adv. + telja v. + agent suffix -ari |
| sannr | a. true | ATTESTED Z, CV |  |
| segja | v. to say, tell | ATTESTED Z, CV |  |
| sekúnda |  | COINED | second (of time), loan as in modern Icelandic; Latin secunda (pars minuta) |
| senda | v. to send, dispatxh | ATTESTED Z, CV |  |
| sendir |  | COINED | Sender (addendum part); senda v. + agent suffix -ir |
| senn | adv. at the same time, at a time | ATTESTED Z, CV |  |
| sentimetri |  | COINED | centimetre; loan |
| setja | v. to seat, set, place, put | ATTESTED Z, CV |  |
| setning | f. position, site | ATTESTED Z, CV | sentence (sense extended); attested headword, sense extended here |
| sigr | m. victory | ATTESTED Z, CV |  |
| sigrdómari |  | COINED | Win / Lose Checker (part); sigr m. + dómari m. |
| sigrhljóð |  | COINED | win sound; sigr + hljóð |
| sí | adv. contracted from sin, [Goth. sinteino = [Greek], sinteins ... | ATTESTED CV |  |
| síðari | compar. the later | ATTESTED CV |  |
| síðarr | adv. compar | ATTESTED Z |  |
| sínus |  | COINED | sine; Latin loan |
| sjá | pron. dem. m. and f. this, that | ATTESTED Z, CV | here "to see" (sjá v.; the first headword is the pronoun) |
| sjálfgengr |  | COINED | stand-alone, self-running (Sjálfgengt); sjálfr pron. + ganga v. |
| skammr | a. short | ATTESTED Z | short |
| skeiðklukka |  | COINED | Stopwatch (part), after modern Icelandic; skeið n. + klukka f. |
| skilyrði | n. = skilorð | ATTESTED Z, CV | condition (= skilorð) |
| skipan | f. order, arrangement | ATTESTED Z, CV | here "settings", from "arrangement, order" |
| skipta | v. to divide | ATTESTED Z, CV | matter (skiptir engu) |
| skífa | f. slice | ATTESTED Z, CV | here "disc, CD", from "slice, disc" |
| skífumynd |  | COINED | CD image; skífa f. + mynd f. |
| skjaldbaka |  | COINED | turtle (Heart part), after modern Icelandic; skjöldr m. + bak n. |
| skjaldbökuhjarta |  | COINED | turtle heart; skjaldbaka (see that word) + hjarta n. |
| skjár | m. a window-frame with a transparent membrane over it, ... | ATTESTED Z, CV | here "screen" (as in modern Icelandic), from "window-membrane" |
| skjóta | v. to shoot with a weapon, with dat | ATTESTED Z, CV | shoot, fire |
| skorta | v. to be lacking to one | ATTESTED Z, CV |  |
| skot | n. shooting, shot | ATTESTED Z, CV | shot |
| skotferð |  | COINED | trajectory (Cannon dialog); skot n. + ferð f. |
| skraut | n. ornament, finery | ATTESTED Z, CV | decoration |
| skrautmynd |  | COINED | Sticker (part); skraut n. + mynd f. |
| skrá | f. piece of dry skin or parchment | ATTESTED Z, CV | here "file" (as in modern Icelandic), from "scroll, list" |
| skráargluggr |  | COINED | file window (file dialog); skrá f. + gluggr m. |
| skráarnafn |  | COINED | file name; skrá f. + nafn n. |
| skrárkyn |  | COINED | file type; skrá f. + kyn n. |
| skulu | v. shall | ATTESTED Z, CV |  |
| skýring | f. explanation, elucidation | ATTESTED Z, CV | note, explanation |
| skæri | n. pl. a pair of shears | ATTESTED Z, CV |  |
| slag | n. blow, stroke | ATTESTED Z, CV | beat |
| slagmælir |  | COINED | Metronome (part); slag n. + mælir m. |
| slá | v. to smite, strike | ATTESTED Z, CV | key in (slá inn) |
| sláttr | m. mowing | ATTESTED Z, CV | beat, pulse |
| sleði | m. sledge | ATTESTED Z, CV |  |
| sleppa | v. to slip, glide | ATTESTED Z, CV |  |
| sléttr | a. plain, flat, even, smooth | ATTESTED Z, CV |  |
| slíkr | a. such | ATTESTED Z, CV |  |
| slökkva | v. to extinguish, put out | ATTESTED Z | turn off (quench) |
| smár | a. small, little | ATTESTED Z, CV |  |
| smiðja | f. smithy | ATTESTED Z, CV | here the game's "worksheet", from "smithy, workshop" |
| smíð | f. making, building | ATTESTED Z, CV | here the game's "widget", from "piece of craftsmanship" |
| smíða | v. to work in wood or metals, to make, build, erect | ATTESTED Z, CV | build |
| smíðarráð |  | COINED | "construction tip" header: smíð f. + ráð n. (advice), both ATTESTED Zoëga |
| smíðarskrá |  | COINED | widget file (.WGT); smíð f. + skrá f. |
| sníða | v. to cut | ATTESTED Z, CV | to cut ("Integer cuts the fraction off") |
| snúa | v. to turn, with dat | ATTESTED Z, CV |  |
| snúðr | m. twist, twirl | ATTESTED Z, CV | twist, twirl; used for "dial" (sense extension) |
| sofa | v. to sleep | ATTESTED Z, CV | to sleep ("bedtime" rendered mál er at sofa) |
| sól | f. sun | ATTESTED Z, CV | sun |
| spákona | f. prophetess | ATTESTED Z, CV |  |
| spekingr | m. a wise man, sage | ATTESTED Z, CV |  |
| spjald | n. tablet, square, = speld | ATTESTED Z, CV | here "clipboard; card", from "tablet" |
| sporðdreki | m. the Scorpion | ATTESTED Z, CV |  |
| sprengikveikir |  | COINED | Dynamite Plunger (part); sprengja v. + kveikja v. + agent suffix -ir |
| springa | v. to spring, bound | ATTESTED Z, CV | go off, explode |
| spurning | f. question | ATTESTED Z, CV | question |
| spyrja | v. to track, trace steps or footprints | ATTESTED Z, CV | ask |
| staða | f. standing | ATTESTED Z, CV |  |
| staðr | m. ‘stead’, place, spot | ATTESTED Z, CV | place |
| stafr | m. staff, post in a building, = uppstöðutré | ATTESTED Z, CV | letter, digit |
| standa | v. to stand, opp. to sitja or liggja | ATTESTED Z, CV |  |
| stál | n. steel | ATTESTED Z, CV |  |
| steingeit | f. ibex | ATTESTED Z, CV |  |
| sterkr | a. strong, stark | ATTESTED Z, CV | strong |
| stig | n. step, pace | ATTESTED Z, CV | degree |
| stilla | v. to still, soothe, calm | ATTESTED Z, CV |  |
| stíga | v. to step, tread | ATTESTED Z, CV |  |
| stjarna | f. star | ATTESTED Z, CV | f. star; spec. polar star. |
| stjörnumark | n. constellation | ATTESTED Z, CV |  |
| stofa | f. sitting-room | ATTESTED Z, CV | sitting-room |
| stórr | a. big, great, of size | ATTESTED Z, CV |  |
| strengr | m. string, cord, rope | ATTESTED Z, CV | string, cord |
| stund | f. a certain length of time, a while | ATTESTED Z, CV |  |
| stuttr | a. short | ATTESTED Z, CV |  |
| styðja | v. to rest | ATTESTED Z, CV | endorse, support |
| stýra | v. to steer, with dat | ATTESTED Z, CV | control, steer |
| stækka | v. to make bigger = stœra 1 | ATTESTED Z, CV |  |
| stærð | f. pride | ATTESTED Z, CV | size |
| stöðugr | a. steady, stable | ATTESTED Z, CV | steady |
| stöðva | v. to stop | ATTESTED Z, CV |  |
| sundr | adv. asunder, = í s | ATTESTED Z, CV |  |
| svar | n. reply, answer, only in pl., svör | ATTESTED Z, CV |  |
| svara | v. to reply, answer, absol. or with double dat., s. e-m e-u | ATTESTED Z, CV |  |
| sveifla | v. to swing, sweep | ATTESTED Z, CV |  |
| sveiflusjá |  | COINED | sveifla f. + sjá (see): oscilloscope; modern Icelandic word |
| sveiflutími |  | COINED | period length (Pendulum); sveifla f. + tími m. |
| sveit | v. body of men, small detachment | ATTESTED Z, CV | here "band, company" (sample title Sveit hjartna) |
| sýn | f. the faculty of vision, sight | ATTESTED Z, CV |  |
| sýna | v. to show | ATTESTED Z, CV |  |
| sýnihlutr |  | COINED | display part (part group); sýna v. + hlutr m. |
| sækja | v. to seek | ATTESTED Z, CV |  |
| sönghetja |  | COINED | Song Hero (sample title); söngr m. + hetja f. |
| söngmaðr | m. singer | ATTESTED Z, CV | m. singer. |
| taka | v. to take, catch, seize | ATTESTED Z, CV | take |
| tal | n. talk, parley, conversation | ATTESTED Z, CV |  |
| tala | f. speech, discourse | ATTESTED Z, CV | here "number" |
| talnabil |  | COINED | number range; tala f. + bil n. |
| talnaborð |  | COINED | Numeric Keypad (part); tala f. + borð n. |
| talnahlutr |  | COINED | number part (part group); tala f. + hlutr m. |
| talnaklukka |  | COINED | Digital Clock (part); tala f. + klukka f. |
| talnalás |  | COINED | "code lock": tala + lás |
| tangens |  | COINED | tangent; Latin loan |
| telja | v. to count, number | ATTESTED Z, CV | count as (telsk) |
| teljari |  | COINED | counter; not in Zoega/CV under this form; formation from attested parts, see glossary |
| tengja | v. to fasten, tie together | ATTESTED Z, CV | connect (wires, affiliation) |
| teningr | m. die | ATTESTED Z | cube |
| tilraun | f. trial, experiment | ATTESTED Z, CV | f. trial, experiment (gera raun). |
| tíðni |  | COINED | frequency, after modern Icelandic; tíðr a. + abstract suffix -ni |
| tímahlutr |  | COINED | time part (part group); tími m. + hlutr m. |
| tímalína |  | COINED | Timeline (debugger window); tími m. + lína f. |
| tímamark |  | COINED | time limit: tími + mark |
| tímamál |  | COINED | timing (addendum label); tími m. + mál n. |
| tími | m. time | ATTESTED Z, CV |  |
| tístafaskjár |  | COINED | Ten-Digit Display (part); tíu num. + stafr m. + skjár m. |
| tónkvísl |  | COINED | Tuning Fork (part); tónn m. + kvísl f. |
| tónn | m. musical sound, tone | ATTESTED Z, CV | tone |
| tugabrot |  | COINED | decimal (fraction); tugr 'ten' + brot 'fraction'; modern Icelandic |
| tunga | f. tongue | ATTESTED Z, CV |  |
| tungl | n. the moon | ATTESTED Z, CV |  |
| tvisvar | adv. twice | ATTESTED Z, CV |  |
| tvíburi | m. a twin, esp. in dual, Fms. i. 4, Slurl, i. 1, Rb. 100 | ATTESTED CV |  |
| tvífaldr | a. twofold, double | ATTESTED Z, CV | twofold, double |
| tvíkvísl |  | COINED | Two-way Splitter (part); tví- prefix + kvísl f. |
| tvíund |  | COINED | binary (numbers in base two); tví- prefix + -und as in tíund |
| uggr | m. fear, apprehension | ATTESTED Z, CV | fear, apprehension ("set the mood": vekr ugg) |
| undarligr | a. wonderful, extraordinary, marvellous | ATTESTED Z, CV |  |
| ungbarn | n. infant | ATTESTED Z, CV |  |
| upphaf | n. beginning | ATTESTED Z, CV |  |
| uppspretta | f. spring fountain-head | ATTESTED Z, CV | spring, source |
| upptaka | f. taking up | ATTESTED Z, CV | recording |
| útganga | f. a going out | ATTESTED Z, CV |  |
| útgangr | m. a going out | ATTESTED Z, CV | output |
| úti | adv. out, out-of-doors | ATTESTED Z, CV |  |
| útritun |  | COINED | printing; út adv. + rita v. + -un |
| valslöngva | f. ‘war-sling’, catapult | ATTESTED Z, CV |  |
| vara | v. to warn, caution | ATTESTED Z, CV |  |
| varla | adv. hardly, scarcely | ATTESTED Z, CV | hardly, scarcely |
| vatn | n. water, fresh water | ATTESTED Z, CV |  |
| vatnsberi | m. water-bearer, Aquarius | ATTESTED Z |  |
| vaxa | v. to wax, grow | ATTESTED Z, CV |  |
| vág | f. balance, scales | ATTESTED Z, CV |  |
| vegamót | n. pl. meeting of roads | ATTESTED Z, CV | junction (railroad switch); attested headword, sense extended here |
| vekja | v. to waken, rouse from sleep | ATTESTED Z, CV |  |
| velja | v. to choose, select, pick out | ATTESTED Z, CV |  |
| venjuliga | adv. usually | ATTESTED Z, CV |  |
| vera | v. to be, exist | ATTESTED Z, CV |  |
| verða | v. to happen, come to pass | ATTESTED Z, CV |  |
| verðr | m. meal | ATTESTED Z, CV | here verðr a. "worth" (er tveggja vert) |
| verk | n. work, business | ATTESTED Z, CV | work; the port it builds on |
| verkaskrá |  | COINED | task list (debugger); verk n. + skrá f. |
| vél | f. artifice, craft, device | ATTESTED Z, CV | engine (sense 'device, contrivance'); attested headword, sense extended here |
| viðtakandi | m. receiver | ATTESTED Z, CV |  |
| viðvörunarljós |  | COINED | warning light: viðvörun (ATTESTED Zoëga) + ljós |
| vilja | v. to will, wish, with infin | ATTESTED Z, CV |  |
| villa | f. error, falsehood | ATTESTED Z, CV |  |
| villuleit |  | COINED | debugging; villa f. + leit f. |
| villuleitartól |  | COINED | debugging tool; villuleit (see that word) + tól n. |
| vingjarnliga | adv. friendly, kindly | ATTESTED Z, CV |  |
| vinr | m. friend | ATTESTED Z, CV |  |
| vinstri | a. compar. the left | ATTESTED Z, CV | left |
| vita | v. to have sense, be conscious | ATTESTED Z, CV |  |
| vídd | f. width, wideness, extension | ATTESTED Z, CV | area (sense extended); attested headword, sense extended here |
| víðr | a. wide, large, extensive | ATTESTED Z, CV | a. wide, large, extensive (víðir skógar) |
| vísun |  | COINED | reference (Copy Reference), after modern Icelandic; vísa v. + -un |
| vænta | v. to give one hope of, v. e-m e-u | ATTESTED Z, CV |  |
| vörumerki |  | COINED | trademark; vara 'ware' + merki 'mark'; modern Icelandic |
| xeða |  | COINED | XOR (gate name XEÐA); X (letter, as in the English gate name) + eða conj. |
| ymr | m. humming-sound, groaning | ATTESTED Z, CV |  |
| ytri | better ýtri, a. compar., outer | ATTESTED Z, CV |  |
| ýmiss | a. now this, now that | ATTESTED Z, CV |  |
| ýta | v. to push out, launch | ATTESTED Z, CV |  |
| ýtiknappr |  | COINED | Push Button (part); ýta v. + knappr m. |
| þangat | adv. thither, to that place | ATTESTED Z, CV |  |
| þéttleiki | m. tightness, thickness | ATTESTED CV |  |
| þjóta | v. to emit a loud or whistling sound, of the wind, surf, ... | ATTESTED Z, CV | rush |
| þráðr | m. thread | ATTESTED Z, CV |  |
| þriði | ord. numb. the third | ATTESTED Z, CV |  |
| þríkvísl |  | COINED | Three-way Splitter; þrír num. + kvísl f. |
| þrístafaskjár |  | COINED | Three-Digit Display (part); þrír num. + stafr m. + skjár m. |
| þríund |  | COINED | third (interval), after modern Icelandic; þrír num. + -und as in tíund |
| þrjóta | v. impers | ATTESTED Z, CV | to fail, run out (þrot n. ATTESTED) |
| þungr | a. heavy, weighty | ATTESTED Z, CV | heavy, hard ("hard level") |
| þurfa | v. to need, want | ATTESTED Z, CV |  |
| þvermál |  | COINED | diameter, after modern Icelandic; þverr a. + mál n. |
| þverra | v. to wane, grow less, decrease | ATTESTED Z, CV |  |
| þyngd | f. heaviness, weight | ATTESTED Z |  |
| þökk | f. pleasure, liking | ATTESTED Z, CV | thanks (kunna þökk) |
| öfugr | a. turned the wrong way with the tail or back foremost | ATTESTED Z | opposite, backwards |
| önn | f. work, business, trouble | ATTESTED Z, CV |  |
| ör | a prefixed particle, prop. = ór | ATTESTED Z, CV | arrow |
| öruggr | a. out of danger, safe, secure | ATTESTED Z, CV |  |
