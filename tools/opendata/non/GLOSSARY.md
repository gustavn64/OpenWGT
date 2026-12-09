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
| SEND / RECEIVE (picture words) | **SENDA** / **TAKA VIÐ** | infinitives, as the French and German (the imperative *send* would read as the English) |
| IN / OUT (knot arrows) | **Í** / **ÚT** | *inn* is too wide for the down arrow |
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
Vigfusson 1874 ("CV"), or a compound listed under another headword
("sub-entry"), checked against digitized texts of both; the sense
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
| annáll | m. chronological register, annals | ATTESTED Z, CV | here a log of messages ("console"), extended from "annals, chronological register" |
| aptr | adv. back | ATTESTED Z, CV |  |
| auðr | a. empty, void, desolate | ATTESTED Z, CV |  |
| áfram | adv. forward, onward | ATTESTED Z, CV |  |
| án | prep. without | ATTESTED Z, CV |  |
| ár | n. year | ATTESTED Z, CV | here ár n. "year" |
| áttfaldr | adj. eightfold | ATTESTED CV | eightfold; átta num. + -faldr as in tvífaldr |
| áttund |  | COINED | octave, after modern Icelandic; átta num. + -und as in tíund |
| bandleikari |  | COINED | Tape Player part; band + leikari, calque of sv bandspelare |
| bandstrik |  | COINED | hyphen; band n. + strik n. (CV only "a kind of cloth"); "stroke, dash" sense and the verb strika are modern Icelandic, after modern Icelandic bandstrik |
| beinn | a. straight | ATTESTED Z, CV | straight (beint) |
| beita | f. bait, esp. for fish | ATTESTED Z, CV | here "to apply, use" |
| benda | v. to beckon, make a size with the head or hand | ATTESTED Z, CV | v. to beckon, make a sign; benda á here: point at / hover with the pointer (modern extension) |
| bending | f. sign, token | ATTESTED Z, CV | sign, token, hint |
| bera | v. to bear, carry, convey | ATTESTED Z, CV | bring |
| beygja | v. to bend, bow | ATTESTED Z, CV |  |
| bezt | adv. superl. to vel, best | ATTESTED Z |  |
| biðja | v. to ask, beg a thing of one | ATTESTED Z, CV |  |
| bil | n. an open space left | ATTESTED Z, CV | range (talnabil) |
| bila | v. to give way, break, crack | ATTESTED Z, CV | to give way, break |
| birta | v. to brighten, light up, illuminate | ATTESTED Z, CV | appear (birtisk) |
| bitasamleggjari |  | COINED | bit adder (8-bit adder sample); biti m. + samleggjari (see that word) |
| biti | m. bit, mouthful | ATTESTED Z, CV | here a computer bit (8-bita), extended from "bit, mouthful" |
| bíða | v. to abide, wait for, with gen., bíð þú mín hér, wait for ... | ATTESTED Z, CV | wait |
| bjóða | v. to offer | ATTESTED Z |  |
| blað | n. leaf of a plant | ATTESTED Z, CV |  |
| blaðra | v. to flutter to and fro, as a leaf in the wind | ATTESTED Z, CV | f. bladder; here: (help) balloon (modern extension) |
| blanda | v. to blend, mix, e-t e-u, with a thing | ATTESTED Z, CV | mix |
| blár | a. blue, livid | ATTESTED Z, CV | blue |
| blettr | m. pl. ir, [Engl. blot | ATTESTED CV | s, m., pl. ir, [Engl. blot; Dan. plet], |
| blika | v. to gleam, twinkle | ATTESTED Z, CV | to gleam, twinkle |
| boð | n. bid, offer | ATTESTED Z, CV | message |
| boðfjöl |  | COINED | billboard; boð n. + fjöl f. |
| bogmaðr | m. bowman, archer | ATTESTED Z, CV |  |
| bót | f. bettering, cure, remedy | ATTESTED Z, CV | improvement, remedy; pl. bætr = the port's "Enhancements" |
| braut | f. road | ATTESTED Z, CV | road, way; "orbit" (Brautarferð) is a modern extension; á braut "away" is not used |
| brautarferð |  | COINED | orbital speed; braut f. "road" (gen. brautar) + ferð f. "journey"; "orbit" and "speed" are modern Icelandic senses, not in Zoëga/CV ("Ferð á braut" is "travel away") |
| breiðr | a. broad | ATTESTED Z, CV |  |
| breyta | v. to change, alter | ATTESTED Z, CV | change |
| breyting | f. change | ATTESTED Z, CV |  |
| bréf | n. letter, witten deed | ATTESTED Z | n. letter; here: e-mail (modern extension) |
| brjóta | v. to break | ATTESTED Z, CV |  |
| brot | n. breaking | ATTESTED Z, CV | here a fraction (arithmetic), extended from "broken piece, fragment" |
| brott | adv. away, off, = braut, burt | ATTESTED Z, CV |  |
| bumbusláttr |  | COINED | drum beat; bumba f. "drum" (berja á bumbur) + sláttr m. "stroke, playing" |
| búfé | n. live stock, esp. the milch kine | ATTESTED Z, CV | livestock ("barnyard") |
| búgarðr | m. farm | ATTESTED Z, CV | farmyard |
| búinn | pp. prepared, fit, adapted | ATTESTED Z |  |
| byggja | v. older form byggva | ATTESTED Z, CV | byggja á "be based on" is a modern figurative use of "build, settle" |
| bylgja | f. billow | ATTESTED Z, CV | here a signal wave (ferningsbylgja), extended from "billow, wave" |
| byrja | v. to originate | ATTESTED Z, CV | start |
| byrjandi |  | COINED | present participle of byrja (ATTESTED): beginner |
| byssukúla |  | COINED | bullet (Converter speeds); byssa f. (Cleasby-Vigfusson: box; later gun) + kúla f. |
| bæta | v. to better, improve | ATTESTED Z, CV |  |
| dagr | m. day | ATTESTED Z, CV | day |
| deila | v. to divide into parts | ATTESTED Z, CV | divide; also "share" (files), extended from "divide, share out" |
| deilari |  | COINED | Divider (part); deila v. + agent suffix -ari |
| depill | m. spot, dot | ATTESTED Z, CV | dot, pixel; attested headword, sense extended here |
| digr | a. big, stout, opp. to grannr | ATTESTED Z, CV |  |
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
| dæmismíð |  | COINED | sample machine; dæmi n. "example, proof" + smíð f. "piece of work" |
| dökkr | a. dark | ATTESTED Z, CV |  |
| efni | n. stuff, material | ATTESTED Z, CV |  |
| efri | a. compar | ATTESTED Z, CV |  |
| efstr | a. superl. uppermost, opp. to ‘neðstr’ | ATTESTED Z |  |
| eiga | v. to own, possess | ATTESTED Z, CV |  |
| eigandi | m. owner, possessor | ATTESTED Z, CV | owner |
| eigin | n. one’s own, one’s property | ATTESTED Z, CV | "own" |
| eiginleikr | m. quality, peculiarity | ATTESTED Z, CV |  |
| eiginn | a. own, proper | ATTESTED Z, CV |  |
| eik | f. oak, also a tree in general | ATTESTED Z, CV |  |
| einfaldliga | adv. simply, singly | ATTESTED Z, CV |  |
| einfaldr | a. simple | ATTESTED Z, CV |  |
| einhverr | pron. see einnhverr | ATTESTED Z, CV |  |
| einkunn | f. mark of ownership | ATTESTED Z, CV | here a property (of a part), extended from "distinguishing mark" |
| einungis | adv. like öllungis, solely, only | ATTESTED CV |  |
| eldfjall | n. a fire-hill, volcano | ATTESTED CV | volcano; CV headword without an old citation, not in Zoëga: probably post-classical |
| eldhúsklukka |  | COINED | kitchen timer (sound list); eldhús n. + klukka f. |
| ella | adv. conj. else, otherwise | ATTESTED Z, CV |  |
| ellztr | a. superl. eldest, oldest | ATTESTED Z |  |
| enda | conj. with subj | ATTESTED Z, CV | end |
| endi | m. the end | ATTESTED Z, CV |  |
| endimark | n. limit, end | ATTESTED Z, CV | limit, end, goal ("finish line") |
| endir | m. esp. in nom., = endi | ATTESTED Z, CV |  |
| enska | f. the Engish language | ATTESTED Z, CV |  |
| eptirmynd |  | COINED | copy; eptir + mynd f. (CV lists eptirmynd only as modern) |
| eyða | v. to make empty | ATTESTED Z, CV |  |
| eyðimerkrmús |  | COINED | gerbil; eyðimörk 'desert' + mús 'mouse' |
| eyðing |  | COINED | verbal noun of eyða (ATTESTED Zoëga): deletion |
| eyra | n. ear | ATTESTED Z, CV |  |
| fagna | v. to rejoice in a thing | ATTESTED Z, CV |  |
| fagr | a. fair, fine, beautiful | ATTESTED Z, CV | fair (comp. fegri) |
| falla | v. to fall | ATTESTED Z, CV | fall |
| fallafl |  | COINED | gravity; fall n. + afl n. ("fall-strength"; modern Icelandic þyngdarafl did not fit) |
| fallklefi |  | COINED | Gravity Chamber (part); fall n. + klefi m. |
| fara | v. to move, pass along, go | ATTESTED Z, CV |  |
| fasta | v. to fast, abstain from food | ATTESTED Z, CV |  |
| fastr | a. fast, firm, sticking fast to the spot | ATTESTED Z, CV |  |
| fá | v. to grasp with the hands, get hold of | ATTESTED Z, CV | be available (fæsk) |
| fela | v. to hide, conceal | ATTESTED Z, CV |  |
| ferð | f. journey | ATTESTED Z, CV | speed; trip; attested headword, sense extended here |
| ferhyrndr | a. with four corners, square | ATTESTED Z |  |
| ferill | m. track, trace | ATTESTED Z, CV | trace, graph |
| ferningr |  | COINED | square, squared number; fjórir "four" + -ningr as in Cleasby-Vigfusson fer-menningr; Cleasby-Vigfusson has fer-hyrningr "a square" |
| ferningsbylgja |  | COINED | square wave; ferningr (coined, see there) + bylgja f. "billow, wave" |
| ferningsrót |  | COINED | square root; ferningr + rót |
| festa | v. to make fast, fasten | ATTESTED Z, CV |  |
| fet | n. pace, step | ATTESTED Z, CV | foot |
| fimmund |  | COINED | fifth (interval), after modern Icelandic; fimm num. + -und as in tíund |
| fingr | m. finger | ATTESTED Z, CV |  |
| finna | v. to find | ATTESTED Z, CV | find out |
| fiskr | m. fish | ATTESTED Z, CV |  |
| fíll | m. elephant | ATTESTED Z, CV | elephant |
| fílshjarta |  | COINED | elephant heart (Heart part); fíll m. + hjarta n. |
| fjarlægð | f. distance, Rb. 476, passim | ATTESTED CV | distance |
| fjarri | adv. far off | ATTESTED Z, CV |  |
| fjórði | adj. [Germ. vierte | ATTESTED CV |  |
| fjórðungsskref |  | COINED | quarter step; fjórðungr m. "fourth part" + skref n. "pace" |
| fjórfaldr | a. fourfold | ATTESTED Z | fourfold; fjórir num. + -faldr as in tvífaldr |
| fjórkvísl |  | COINED | Four-way Splitter; fjórir num. + kvísl f. |
| fjöðr | f. feather, quill | ATTESTED Z, CV |  |
| fleiri | a. compar | ATTESTED Z, CV |  |
| flestr | a. superl. most | ATTESTED Z |  |
| fletta | v. to strip | ATTESTED Z, CV | v. to strip; here: to leaf through pages (modern extension) |
| fljóta | v. to float on the water | ATTESTED Z, CV |  |
| fljúga | v. to fly | ATTESTED Z, CV | fly |
| flokkr | m. body of men | ATTESTED Z, CV | group, body of men |
| fluga | f. fly | ATTESTED Z, CV |  |
| flugskip |  | COINED | flug n. "flight" (ATTESTED Z, CV) + skip n. "ship" |
| flýtilykill |  | COINED | flýtir m. (haste) + lykill m.: keyboard shortcut |
| flökta | v. to, flutter and fly about | ATTESTED Z, CV | to flutter |
| forn | a. old | ATTESTED Z, CV |  |
| forrit |  | COINED | for- + rit n.: program (modern Icelandic) |
| forsögn | f. prophecy | ATTESTED Z, CV | f. dictation, instruction; replaces fyrirmæli (fyrirmæla = to injure by words) |
| framan | adv. from | ATTESTED Z, CV |  |
| frádragari |  | COINED | Subtractor (part); frá prep. + draga v. + agent suffix -ari |
| frádráttarmerki |  | COINED | minus sign; frádráttr + merki |
| frjáls | a. free, opp. to þræll | ATTESTED Z, CV | free |
| fróðleikr | m. knowledge, information | ATTESTED Z, CV | information, facts |
| frumkóði |  | COINED | frum- + kóði (loan): source code |
| fullgera | v. to fulfil, complete. perform | ATTESTED Z (Z spells gør-) | as fullgöra v. to complete (Zoëga gör- spelling; normalized gera as in this edition) |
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
| færsla |  | COINED | verbal noun of færa (ATTESTED Zoëga): a move |
| gagn | n. advantage, use | ATTESTED Z, CV | n., pl. gögn utensils; proofs, evidence; here: pl. gögn data (modern extension) |
| gagnstæðr | adj. reverse, contrary | ATTESTED CV |  |
| galdr | m. magic song, charm | ATTESTED Z, CV | here "script" (of a scripted part), from "charm, spell" |
| galdrahlutr |  | COINED | Script part (addendum); galdr m. + hlutr m. |
| galdraritill |  | COINED | script editor; galdr m. + ritill (see that word) |
| gamall | a. old | ATTESTED Z, CV |  |
| ganga | v. to walk | ATTESTED Z, CV | "to go"; GAKK (imperative) is the game's GO |
| gangr | m. walking | ATTESTED Z, CV |  |
| gaukr | m. cuckoo | ATTESTED Z, CV | cuckoo |
| gáta | f. riddle | ATTESTED Z, CV | f. riddle; here: puzzle (game level) (extension) |
| gátuskrá |  | COINED | puzzle file (WIDGET.PZL); gáta f. + skrá f. |
| gefa | v. to give | ATTESTED Z, CV | v. to give; gefa út here: to publish (modern sense, not verified in Z/CV) |
| gegnum | prep. with acc. through | ATTESTED Z, CV |  |
| geisli | m. = geisl | ATTESTED Z, CV | radius (sense extended from 'ray'); attested headword, sense extended here |
| gera | v. see gøra | ATTESTED Z, CV | make |
| gerð | see gørð | ATTESTED Z, CV | here "make, version", extended from "making, building" |
| gerr | a. see görr | ATTESTED Z, CV | here "ready-made" (alla gerva) |
| geta | v. I. with acc | ATTESTED Z, CV | here "to be able" |
| geyma | v. to heed, mind, watch | ATTESTED Z, CV | keep |
| geymsla | f. keeping, care | ATTESTED Z, CV | here storage (of the browser), extended from "keeping, care" |
| gildi | n. payment, tribute | ATTESTED Z, CV | payment, worth; used for "value" (sense extension) |
| gígatonn |  | COINED | gigaton (Solar System weights); giga- (Greek, unit prefix) + tonn (loan, ton) |
| glaðr | a. glad, gladsome, cheerful | ATTESTED Z, CV |  |
| gleyma | v. to make a merry noise | ATTESTED Z, CV | here "to forget" (the second headword) |
| glófi | m. glove | ATTESTED Z, CV | m. glove. |
| gluggr | m. opening | ATTESTED Z, CV | here "window" (of the program) |
| gnýr | m. clash, din | ATTESTED Z, CV | clash, din (noisy room) |
| góðr | a. good, morally commendable | ATTESTED Z, CV |  |
| gólf | n. floor | ATTESTED Z, CV | floor |
| gráða | f. step | ATTESTED Z, CV | step; fig. degree (used for angle degrees) |
| grár | a. grey | ATTESTED Z, CV | grey |
| greina | v. to divide into parts | ATTESTED Z, CV | to divide, distinguish |
| grunnr | m. bottom | ATTESTED Z, CV | bottom; here the workspace background (Sléttr grunnr), extended |
| grænn | a. green | ATTESTED Z, CV | green |
| gulr | a. yellow | ATTESTED Z, CV |  |
| gæta | v. to watch, take care of, guard, with gen | ATTESTED Z, CV | keep an eye on |
| gæzla | f. watch, keeping | ATTESTED Z, CV | watch, keeping; here the debugger's Watches list (pl. gæzlur), extended |
| gæzluskrá |  | COINED | Watch List (debugger); gæzla f. + skrá f. |
| hafa | v. to have | ATTESTED Z, CV |  |
| haga | v. to manage, arrange, with dat | ATTESTED Z, CV |  |
| hagligr | a. skilful, handy, neat | ATTESTED Z, CV | handy, fit |
| halda | v. I. with dat | ATTESTED Z, CV |  |
| hali | m. tail | ATTESTED Z, CV | tails (of a coin); attested headword, sense extended here |
| handa | prep. with dat. to, for | ATTESTED Z, CV |  |
| hanga | v. to hang, be suspended | ATTESTED Z, CV |  |
| hani | m. cock | ATTESTED Z, CV | rooster |
| happ | n. good luck | ATTESTED Z, CV |  |
| hálfgerr | a. only half, done, left half undone | ATTESTED Z (Z spells gør-) | as hálfgörr a. half-done (gör- spelling normalized to ger-) |
| hálfr | a. half | ATTESTED Z, CV |  |
| hár | a. high | ATTESTED Z, CV | here hár a. "high" |
| hefja | v. to heave, raise, lift | ATTESTED Z, CV | raise; also "begin" (Zoëga sense 3), as in at hefja ok stöðva |
| heill | a. hale, sound | ATTESTED Z, CV | whole (number) |
| heita | v. to call give a name to | ATTESTED Z, CV |  |
| helmingr | m. half | ATTESTED Z, CV | half |
| hending | f. catching | ATTESTED Z, CV | f. catching; rhyme; here: chance (modern sense, CV: mod. af hendingu; old only adv. hendingum by chance) |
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
| hjálpargluggr |  | COINED | help window; hjálp f. + gluggr m. "window" |
| hlaupa | v. to leap, jump | ATTESTED Z, CV |  |
| hlátr | m. laughter | ATTESTED Z, CV |  |
| hlekkr | m. link | ATTESTED Z, CV | link of a chain; here a web link, extended |
| hlið | n. gate, gateway | ATTESTED Z, CV | two homographs: hlið f. "side" (lengd hliðar) and hlið n. "gate", used for the logic gates (EIGI-hlið, OK-hliðit) |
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
| hljóma | to sound, of a musical voice, Pass. passim | ATTESTED CV | to sound; CV cites it only from the 17th century, not in Zoëga: post-classical |
| hljómr | m. sound, tune | ATTESTED Z, CV |  |
| hlutakista |  | COINED | parts tray; hlutr m. + kista f. |
| hlutfall | n. casting of lots | ATTESTED Z, CV | Random Number Generator ("casting of lots"); modern Icelandic "ratio" |
| hlutr | m. lot | ATTESTED Z, CV | here "thing, object", used for the game's "part" |
| hlýða | v. to listen | ATTESTED Z, CV | listen |
| horn | n. horn | ATTESTED Z, CV |  |
| hólf | n. = hválf | ATTESTED CV |  |
| hraði | m. fleetness, swiftness, freq. in mod. usage | ATTESTED CV | m. speed: CV only, freq. in mod. usage; not in Zoëga |
| hraðlykill |  | COINED | hraðr a. + lykill m.: shortcut (keyword only) |
| hraðr | a. swift, fleet | ATTESTED Z, CV | swift (comparative hraðar) |
| hreinn | a. clean | ATTESTED Z, CV | pure |
| hreinsa | v. to make clean, cleanse | ATTESTED Z, CV |  |
| hreyfa | v. to move, stir, with acc | ATTESTED Z, CV |  |
| hringja | v. to ring bells | ATTESTED Z, CV |  |
| hringr | m. ring, circle | ATTESTED Z, CV | circle |
| hrútr | m. ram | ATTESTED Z, CV |  |
| hryggr | m. backbone, spine | ATTESTED Z, CV |  |
| hugboðsspjald |  | COINED | ESP card; hugboð n. "presentiment" (Zoëga) gen. hugboðs + spjald n. "tablet" |
| hugmynd | f. ‘mind’s-shaping,’ a mod. rendering of idea | ATTESTED CV | f. idea: CV marks it a modern rendering of idea (not ON); keyword only |
| hugr | m. mind | ATTESTED Z, CV |  |
| hugsa | v. to think, think upon | ATTESTED Z, CV |  |
| hundr | m. dog, hound | ATTESTED Z, CV | dog |
| hundshjarta |  | COINED | dog heart (Heart part); hundr m. + hjarta n. |
| húnn | m. the knob at the top of the mast-head | ATTESTED Z, CV | m. knob at the mast-head; here: knob of the Slider (extension) |
| hvárki | see hvárrgi | ATTESTED CV | neither |
| hvárrtveggi | pron. each of the two, either, both | ATTESTED Z, CV |  |
| hverfa | v. to have a circular or rotatory motion, turn round | ATTESTED Z, CV | here "to turn" (Hverf aftr = Revert) |
| hvíla | v. with acc. to rest | ATTESTED Z, CV | "to rest" |
| hvíld | f. rest, repose | ATTESTED Z, CV |  |
| hvítr | a. white | ATTESTED Z, CV |  |
| hyggja | v. to think, believe | ATTESTED Z, CV |  |
| hæð | f. height | ATTESTED Z, CV | height |
| hæfa | v. to hit, with acc | ATTESTED Z, CV |  |
| hægja | v. to abate, with dat | ATTESTED Z, CV | to abate (with dat.); "slows the beat" = hægir slaginu |
| hægr | a. easy, convenient | ATTESTED Z, CV | easy, gentle; neuter hægt "slowly" (Slow Motion), extended |
| hægri | a. compar | ATTESTED Z |  |
| hætta | v. to leave of, with dat | ATTESTED Z, CV | here "to stop, quit" (Hætt við = Cancel) |
| höfuð | n. head | ATTESTED Z, CV | heads (of a coin); attested headword, sense extended here |
| höfuðrofi |  | COINED | "master switch": höfuð + rofi (rofi itself COINED, see main glossary) |
| höfundarréttr |  | COINED | copyright; höfundr m. "author" (Z, CV) gen. höfundar + réttr m. "right", after modern Icelandic höfundarréttur |
| höfundr | m. author, originator | ATTESTED Z, CV |  |
| högg | n. stroke, blow | ATTESTED Z, CV |  |
| hönd | f. hand | ATTESTED Z, CV |  |
| illa | adv. badly, ill | ATTESTED Z |  |
| inngangr | m. = innganga | ATTESTED Z, CV | entrance; here a part's input, extended |
| inni | adv. in-doors | ATTESTED Z, CV | here inni adv. "inside" |
| jaðarr | m. edge, border, selvage | ATTESTED Z, CV |  |
| jafn | a. even | ATTESTED Z, CV | equal |
| jafna | v. to cut even, to trim | ATTESTED Z, CV | make even; compare (Zoëga 4); jafna niðr "round down", extended |
| jafnan | adv. constantly, always | ATTESTED Z, CV | normally, always |
| jafnbreiðr | a. equally broad | ATTESTED Z |  |
| jafnhár |  | COINED | equal to (Comparer, "equally high"); jafn a. + hár a. |
| jafnmargr |  | COINED | equally many; jafn a. + margr a. |
| jafnskjótt | adv. immediately, at once | ATTESTED Z | as soon as |
| jafnvel | adv. as well, equally well | ATTESTED Z |  |
| jarðardagr |  | COINED | Earth day (Solar System); jörð f. + dagr m. |
| jarðarstund |  | COINED | Earth hour (Solar System); jörð f. + stund f. |
| já | adv. yea, yes | ATTESTED Z, CV | "yes"; JÁ is the game's YES |
| járnmaðr |  | COINED | iron man (song sample); járn n. + maðr m. |
| jörð | f. earth, opp. to himinn | ATTESTED Z, CV |  |
| jötunn | m. giant | ATTESTED Z, CV | giant |
| kalla | v. to call, shout, cry | ATTESTED Z, CV |  |
| kanna | f. can, tankard | ATTESTED Z, CV | explore |
| kapp | n. contest, zeal, eagerness, ardour | ATTESTED Z, CV | n. contest, zeal, eagerness, ardour; dei |
| kast | n. cast, throw of a net | ATTESTED Z, CV |  |
| kasta | v. to cast, throw, with dat | ATTESTED Z, CV | toss |
| kennsla | f. teaching, instruction | ATTESTED Z, CV |  |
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
| kominn | pp. come | ATTESTED Z |  |
| kostr | m. choice, alternative | ATTESTED Z, CV |  |
| kósínus |  | COINED | cosine; Latin loan |
| krabbi | m. a crab | ATTESTED Z, CV |  |
| kunna | v. to know, understand | ATTESTED Z, CV |  |
| kúla | f. knob, boss, ball | ATTESTED Z, CV | sphere |
| kveðja | v. to call on, summon | ATTESTED Z, CV | here "greeting" |
| kveikja | v. to light, kindle | ATTESTED Z, CV | turn on (kindle) |
| kvikna | v. to quicken, come to life | ATTESTED Z, CV | to come to life, kindle (bulbs light up) |
| kvísl | f. branch | ATTESTED Z, CV |  |
| kyn | n. kin, kindred | ATTESTED Z, CV |  |
| kyrr | a. still, quiet, at rest | ATTESTED Z, CV |  |
| kýr | f. cow | ATTESTED Z, CV | cow |
| köttr | m. cat | ATTESTED Z, CV | cat |
| lag | n. stratum, layer | ATTESTED Z, CV | here "tune, melody" |
| laga | v. to prepare, make ready | ATTESTED Z, CV |  |
| langr | a. long, of space and time | ATTESTED Z, CV |  |
| lauss | a. loose, opp. to fastr, ‘bundinn’ | ATTESTED Z, CV |  |
| lágr | a. low, low down | ATTESTED Z, CV |  |
| láss | m. lock | ATTESTED Z, CV |  |
| láta | v. to set, put, place | ATTESTED Z, CV |  |
| leggja | v. to lay, place | ATTESTED Z, CV | lay, put; leggja saman "add (numbers)", extended |
| leið | f. way | ATTESTED Z, CV | way |
| leika | v. to play | ATTESTED Z, CV | here "to play" (a sound, a game) |
| leikr | m. game, play, sport | ATTESTED Z, CV | here "game, play" |
| leita | v. to seek, search, with gen | ATTESTED Z, CV |  |
| lengd | f. length | ATTESTED Z, CV | length |
| lengi | adv. long, for a long time | ATTESTED Z, CV |  |
| lengja | v. to lengthen | ATTESTED Z, CV |  |
| lengr | adv. compar., see lengi | ATTESTED Z |  |
| león | n. lion | ATTESTED Z, CV |  |
| lesa | v. to pick up, gather | ATTESTED Z, CV | read |
| lestr | m. f. reading | ATTESTED Z, CV |  |
| letr | n. letters, writing | ATTESTED Z, CV |  |
| letrgerð |  | COINED | letr n. + gerð f.: typeface, font |
| letrhlutr |  | COINED | text part (part group); letr n. + hlutr m. |
| letrskrá |  | COINED | text file; letr n. + skrá f. |
| leyfa | v. to give leave to, allow, permit | ATTESTED Z, CV |  |
| leyfi | n. leave, permission | ATTESTED Z, CV | n. leave, permission. |
| leynd | f. secrecy, concealment, hiding | ATTESTED Z, CV |  |
| leyndarmál | n. secret affair, a secret | ATTESTED Z, CV | n. secret affair, a secret. |
| leyndr | pp. secret | ATTESTED Z |  |
| leynihurð |  | COINED | secret door (sample); leyni n. + hurð f. |
| leynitala |  | COINED | secret number; leyna v. "hide" (leyni- as in Zoëga's leyni- compounds) + tala f. "number" |
| léttr | a. light, opp. to þungr | ATTESTED Z, CV | light, easy |
| liðr | m. joint of the body | ATTESTED Z, CV | joint; also a bend point on a wire (liðu), extended |
| liggja | v. to lie | ATTESTED Z, CV |  |
| lita | v. to dye | ATTESTED Z, CV |  |
| litblandari |  | COINED | Color Mixer (part); litr m. + blanda v. + agent suffix -ari |
| litr | m. colour, hue | ATTESTED Z, CV | colour |
| líða | v. to go, pass, glide | ATTESTED Z, CV | pass (of time) |
| líf | n. life | ATTESTED Z, CV |  |
| líka | v. to please, satisfy, with dat | ATTESTED Z, CV |  |
| líma | v. to lime with mortar | ATTESTED Z, CV | here: paste (modern extension of "to glue") |
| lína | f. line, rope | ATTESTED Z, CV | line, cord; here a line of text or a drawn line, extended |
| línurit |  | COINED | chart, Strip Chart (part), after modern Icelandic; lína f. + rit n. |
| lítill | a. little, small in size | ATTESTED Z, CV |  |
| ljós | n. a burning light | ATTESTED Z, CV | light |
| ljósaleikr |  | COINED | ljós n. + leikr m.: light show |
| ljósker | n. lantern, lamp | ATTESTED Z, CV |  |
| ljósrofi |  | COINED | Light Switch (part); ljós n. + rofi (see that word) |
| loga | v. to burn with a flame, to blaze | ATTESTED Z, CV | to burn with a flame (a light stays lit) |
| lok | n. bolt | ATTESTED Z, CV |  |
| loka | f. bolt of a door | ATTESTED Z, CV | here "to close" |
| lopt | n. air, atmosphere, sky | ATTESTED Z, CV | air, atmosphere |
| lúðr | m. trumpet | ATTESTED Z, CV | trumpet; here the loudspeaker, extended |
| lúka | v. to shut | ATTESTED Z, CV |  |
| lykildrep |  | COINED | the Keypress part; lykill m. + drep n. "blow, stroke" (as in drepa á "click"); drep can also mean "killing" |
| lykill | m. key | ATTESTED Z, CV | key; here a keyboard key (R-lykill), extended |
| lykiltala |  | COINED | key number (Keypress letter code); lykill m. + tala f. |
| lyklaborð |  | COINED | keyboard; not in Zoega/CV under this form; formation from attested parts, see glossary |
| lýsa | v. to light up, illuminate | ATTESTED Z, CV | light up |
| lýsing | f. lighting, illumination | ATTESTED Z, CV | here: description (modern extension of "declaration, publication") |
| lægja | v. to lower, let down | ATTESTED Z, CV | lower |
| læsa | v. to lock, with dat | ATTESTED Z, CV |  |
| læstr | part. locked, having a lock, Dipl. iii. 4 | ATTESTED CV |  |
| maðr | m. man | ATTESTED Z, CV | person |
| mannshjarta |  | COINED | human heart (Heart part); maðr m. + hjarta n. |
| margfalda | v. to multiply | ATTESTED Z, CV | multiply |
| margfaldandi |  | COINED | multiplier; pres. part. of margfalda v. (ATTESTED Z, CV "to multiply"), pl. margfaldendr |
| margfaldari |  | COINED | Multiplier (part); margfalda v. + agent suffix -ari |
| margfeldi |  | COINED | product; margfalda + -i, modern Icelandic |
| margr | a. in sing. a collect. sense, both as subst. and a., many a | ATTESTED Z, CV | "many" |
| mark | n. mark, token, sign | ATTESTED Z, CV | mark, sign; used for target/limit |
| mál | n. speech, faculty of speech | ATTESTED Z, CV | measure, measurement system |
| málbreytir |  | COINED | Converter (part, converts measures); mál n. + breyta v. + agent suffix -ir |
| málmbylgja |  | COINED | metal waves (sound list); málmr m. + bylgja f. |
| meðaltal |  | COINED | average; meðal + tal, modern Icelandic |
| mega | v. to be able to do, with acc | ATTESTED Z, CV |  |
| megin | n. might, power, strenght | ATTESTED Z, CV |  |
| merki | n. boundary, = landa~ | ATTESTED Z, CV | here "sign, signal" |
| merkja | v. to mark | ATTESTED Z, CV | to mark; "tick a box" = merk við |
| metramál |  | COINED | metric system; metri + mál |
| metri |  | COINED | metre; Latin/French loan as in modern Icelandic |
| miðja | f. the middle | ATTESTED Z, CV |  |
| miðnætti | n. midnight | ATTESTED Z, CV |  |
| miðr | a. middle, lying in the middle | ATTESTED Z, CV |  |
| mikill | a. great, tall, of stature | ATTESTED Z, CV |  |
| millimaðr |  | COINED | milli + maðr: go-between, the relay server |
| minnisorð |  | COINED | minni n. + orð n.: note |
| minnka | v. to lessen, diminish | ATTESTED Z, CV | lessen, make smaller (Minnka smiðjuna) |
| minnst | adv. superl. least | ATTESTED Z |  |
| mínúta | f. a minute in time or degree, Rb | ATTESTED CV |  |
| mjök | adv. with verbs, much, greatly | ATTESTED Z, CV |  |
| muna | v. to remember | ATTESTED Z, CV | here "to remember" |
| munr | m. mind | ATTESTED Z, CV | difference |
| mús | f. mouse | ATTESTED Z, CV | here also the computer mouse |
| músarknappr |  | COINED | Mouse Button (part); mús f. + knappr m. |
| músferð |  | COINED | mouse movement; mús f. + ferð f. "journey"; attested mús compounds join with gen. (músarbragð, músagangr), so músarferð would be regular |
| músferðarmælir |  | COINED | Mouse Distance Measurer (part); mús f. + ferð f. + mælir m. |
| mynd | f. shape, form | ATTESTED Z, CV | here "picture, image" |
| myndaröð |  | COINED | picture set (Graphic Projector); mynd f. + röð f. |
| myndvarpi |  | COINED | Graphic Projector (part); mynd f. + varpa v. + agent suffix -i |
| mynstr |  | COINED | pattern; Low German loan as in modern Icelandic mynstur |
| myrkr | a. dark, murky | ATTESTED Z, CV |  |
| mæla | v. to speak, with acc. and absol | ATTESTED Z, CV | two verbs: mæla (-ta) "speak" and mæla (-da) "measure" (Zoëga), both used |
| mælikvarði |  | ATTESTED CV (sub-entry) | scale; Cleasby-Vigfusson s.v. kvarði: mæli-kvarði "a measure, proportion, of a map" |
| mælir | m. measure | ATTESTED Z, CV | measure; here a probe (Mælar), extended |
| mær | a. = mjór | ATTESTED Z, CV | here Mærin "the Maiden" (Virgo) |
| nafn | n. name | ATTESTED Z, CV |  |
| naut | n. neat, cattle | ATTESTED Z, CV | here Nautit "the Bull" (Taurus) |
| ná | v. to get hold of, reach, overtake, with dat | ATTESTED Z, CV |  |
| neðri | a. compar. lower, nether | ATTESTED Z, CV |  |
| neðstr |  | COINED | lowest; superlative of neðri a. (Zoëga gives neztr) |
| nefna | v. to name | ATTESTED Z, CV | "to name" |
| nei | adv. kveða ~ við e-u, to say no to | ATTESTED Z, CV |  |
| net | n. net, fishing-net | ATTESTED Z, CV | Netit here: the network / Internet (modern extension) |
| neztr | a. superl. nethermost, lowest, undermost | ATTESTED Z, CV |  |
| nið | n. pl. the waning moon | ATTESTED Z, CV |  |
| niðri | adv. down, in a low position | ATTESTED Z, CV |  |
| norræna | f. the Norse | ATTESTED Z, CV |  |
| nota | to make use of, with acc | ATTESTED CV |  |
| nóg | adv. enough | ATTESTED Z |  |
| nógr | a. ample, abundant = gnógligr, gnógr | ATTESTED Z, CV | enough |
| núll |  | COINED | zero; Latin loan, modern Icelandic |
| nýjung | f. innovation | ATTESTED Z, CV | f. innovation (landsfólkit var gjarnt á |
| nýkominn | just come | ATTESTED Z | just come. |
| nýr | a. new | ATTESTED Z, CV |  |
| næmr | a. quick at learning | ATTESTED Z, CV | quick at learning, keen; here "sensitive", extended |
| nær | adv. prep. with dat | ATTESTED Z, CV |  |
| næstr | a. superl. next | ATTESTED Z, CV |  |
| nætrásjóna |  | COINED | nótt f. + ásjóna f. (ATTESTED): night-time look |
| of | prep. with dat. and acc., over = yfir | ATTESTED Z, CV | here "too" (of lítill "too small") |
| ofrhlutr |  | COINED | super part (part group); ofr adv. + hlutr m. |
| opinn | a. open | ATTESTED Z, CV | open |
| opna | v. to open | ATTESTED Z, CV | "to open" |
| opt | adv. often, frequently | ATTESTED Z, CV |  |
| orð | n. word | ATTESTED Z, CV |  |
| orðablaðra |  | COINED | orð n. + blaðra f. (balloon, modern sense): speech balloon |
| orðaskrá |  | COINED | orð n. + skrá f.: index (help viewer button) |
| orðsending | f. message | ATTESTED Z, CV | message |
| orðsendingagluggr |  | COINED | message window; orðsending f. "message" + gluggr m. "window" |
| orðtak | n. phrase, expression | ATTESTED Z, CV | phrase |
| óbreyttr | pp. unaltered | ATTESTED Z (Z spells ú-) | unchanged: ó- + pp. of breyta (ATTESTED) |
| óðr | a. mad, frantic | ATTESTED Z, CV | "mad" (picture word Óðr spekingr, Mad Scientist) |
| ókunnr | a. unknown, strange | ATTESTED Z (Z spells ú-) | as úkunnr (Zoëga ú- spelling): unknown, stranger |
| ólesinn |  | COINED | unread; ó- negative prefix + lesinn, past participle of lesa v. |
| ólíkr | a. unlike, different | ATTESTED Z (Z spells ú-) |  |
| ónefndr |  | COINED | unnamed; ó- negative prefix + nefndr, past participle of nefna v. |
| óopinberr |  | COINED | unofficial; ó- + opinberr (attested 'public') |
| óp | n. shout, shouting, crying | ATTESTED Z, CV | shout |
| ósannr | a. untrue | ATTESTED Z (Z spells ú-) | false (ÓSATT = FALSE); ó- negative prefix + sannr a. |
| ósigr | m. defeat | ATTESTED Z (Z spells ú-) | as úsigr m. defeat (Zoëga spells the negative prefix ú-) |
| ósigrshljóð |  | COINED | ósigr m. (Zoëga úsigr "defeat") gen. ósigrs + hljóð n. |
| ótakmarkaðr |  | COINED | ó- + past participle of takmarka: unlimited |
| pakki | m. pack, bundle | ATTESTED Z, CV | pack, bundle; here a software package, extended |
| peningr | m. | ATTESTED Z | coin |
| peningskast |  | COINED | peningr m. (Zoëga's variant of penningr) gen. penings + kast n. "throw" |
| pípa | f. pipe, tube | ATTESTED Z, CV |  |
| prófa | v. to try | ATTESTED Z, CV | to try, test |
| prýða | v. to adorn, ornament, make beautiful | ATTESTED Z, CV | adorn |
| pund | n. pound | ATTESTED Z, CV | pound |
| raða | [röð], to place in order, with dat | ATTESTED CV | arrange in a row (imp. raða) |
| rammi |  | COINED | frame; modern Icelandic rammi (rammr a. strong is unrelated) |
| rangr | a. wry, crooked, opp. to rétr’ | ATTESTED Z, CV | wrong |
| rauðr | a. red | ATTESTED Z, CV | red |
| raun | f. trial, test | ATTESTED Z, CV | test; attested headword, sense extended here |
| ráð | n. counsel, advice | ATTESTED Z, CV |  |
| ráða | v. to advise, counsel, ~ e-m e-t | ATTESTED Z, CV | decide |
| ráðinn | pp. resolved, determined | ATTESTED Z, CV |  |
| ráðning | f. interpretation | ATTESTED Z, CV | here: solution of a puzzle (extension of "interpretation") |
| rás | f. race, running | ATTESTED Z, CV | here "channel" (Sender/Receiver), extended from "course, running" |
| rásarnafn |  | COINED | rás f. (course, ATTESTED Zoëga) + nafn n.: channel name |
| reiða | v. to cary on horseback | ATTESTED Z, CV | here in til reiðu "ready" (status bar) |
| reikna | this word occurs in writers of the 13th and 14th ... | ATTESTED CV | work out, compute |
| reiknibragð |  | COINED | math function; reikna + bragð 'trick, art' |
| reiknihlutr |  | COINED | math part (part group); reikna v. + hlutr m. |
| reikningr | m. reckoning, account | ATTESTED Z, CV | here: arithmetic, mathematics (modern sense, CV) |
| reiknispjald |  | COINED | calculator; reikna + spjald 'tablet' |
| reiknivél |  | COINED | computer, after modern Icelandic; reikna v. + vél f. |
| reitr | m. a space marked out | ATTESTED Z, CV | here: checkbox (extension of "space marked out, square") |
| renna | v. to run | ATTESTED Z, CV | "to run" |
| reyna | v. to try, prove | ATTESTED Z, CV |  |
| réttr | a. straight | ATTESTED Z, CV | "right, correct" |
| rit | n. writing | ATTESTED Z, CV | writing; the texts |
| rita | v. to write, = ríta | ATTESTED Z, CV | write, type |
| ritill |  | COINED | editor (of scripts), after modern Icelandic; rita v. + agent suffix -ill |
| rofahlutr |  | COINED | switch part (part group); rofi (see that word) + hlutr m. |
| rofalauss |  | COINED | without a break, continuous; rof n. + lauss a. |
| rofi |  | COINED | switch (Light Switch, Sound Switch); rof n. + agent suffix -i, from rjúfa v. "to break" |
| rúðunet |  | COINED | grid; rúða f. (CV, marked mod.; not in Zoëga) + net n. |
| rúm | n. room, space | ATTESTED Z, CV | volume, room |
| rödd | f. voice | ATTESTED Z, CV | voice |
| röð | f. row, series | ATTESTED Z | set, row |
| saga | v. to saw, cut with a saw | ATTESTED Z, CV | "story, tale" |
| saman | adv. together, in common | ATTESTED Z, CV |  |
| samfelldr | pp. joined together, composed | ATTESTED Z, CV |  |
| samjafnan | f. comparison | ATTESTED Z, CV |  |
| samjafnari |  | COINED | Comparer (part); samjafna v. + agent suffix -ari |
| samleggjari |  | COINED | Adder (part); saman adv. + leggja v. + agent suffix -ari |
| samr | a. the same | ATTESTED Z, CV |  |
| samtala |  | COINED | sum; sam- + tala, modern Icelandic |
| samteljari |  | COINED | Totaler (part); saman adv. + telja v. + agent suffix -ari |
| samþykkja | v. to consent to, with acc. or dat | ATTESTED Z, CV |  |
| sannr | a. true | ATTESTED Z, CV |  |
| segja | v. to say, tell | ATTESTED Z, CV |  |
| sekúnda |  | COINED | second (of time), loan as in modern Icelandic; Latin secunda (pars minuta) |
| senda | v. to send, dispatxh | ATTESTED Z, CV |  |
| sendir |  | COINED | Sender (addendum part); senda v. + agent suffix -ir |
| senn | adv. at the same time, at a time | ATTESTED Z, CV |  |
| sentimetri |  | COINED | centimetre; loan |
| setja | v. to seat, set, place, put | ATTESTED Z, CV |  |
| setning | f. position, site | ATTESTED Z, CV | sentence (sense extended); attested headword, sense extended here |
| sérstakr | adj. isolated, particular, apart | ATTESTED CV |  |
| sigr | m. victory | ATTESTED Z, CV |  |
| sigrdómari |  | COINED | Win / Lose Checker (part); sigr m. + dómari m. |
| sigrhljóð |  | COINED | win sound; sigr + hljóð |
| sitja | v. to sit, be seated | ATTESTED Z, CV |  |
| sí | adv. contracted from sin, [Goth. sinteino = [Greek], sinteins ... | ATTESTED CV |  |
| síða | f. side | ATTESTED Z, CV | here: page (modern extension of "side") |
| síðari | compar. the later | ATTESTED CV |  |
| síðarr | adv. compar | ATTESTED Z |  |
| síðastr | a. latest, last | ATTESTED Z |  |
| sími | m. cord, rope | ATTESTED Z | here: telephone (modern extension of "cord") |
| sínus |  | COINED | sine; Latin loan |
| sjá | pron. dem. m. and f. this, that | ATTESTED Z, CV | here "to see" (sjá v.; the first headword is the pronoun) |
| sjálfgengr |  | COINED | stand-alone, self-running (Sjálfgengt); sjálfr pron. + ganga v. |
| skammr | a. short | ATTESTED Z | short |
| skári | a. compar., better | ATTESTED Z, CV |  |
| skeiðklukka |  | COINED | Stopwatch (part), after modern Icelandic; skeið n. + klukka f. |
| skera | v. to cut | ATTESTED Z, CV |  |
| skilmáli | m. agreement, condition, stipulation | ATTESTED Z, CV | m. agreement, condition, stipulation (me |
| skilyrði | n. = skilorð | ATTESTED Z, CV | condition (= skilorð) |
| skipa | v. to arrange, place in order, draw up, with dat | ATTESTED Z, CV |  |
| skipan | f. order, arrangement | ATTESTED Z, CV | here "settings", from "arrangement, order" |
| skipanargluggr |  | COINED | command window; skipan f. "order, arrangement" + gluggr m. "window" |
| skipta | v. to divide | ATTESTED Z, CV | matter (skiptir engu) |
| skífa | f. slice | ATTESTED Z, CV | here "disc, CD", from "slice, disc" |
| skífumynd |  | COINED | CD image; skífa f. + mynd f. |
| skjaldbaka |  | COINED | turtle (Heart part), after modern Icelandic; skjöldr m. + bak n. |
| skjaldbökuhjarta |  | COINED | turtle heart; skjaldbaka (see that word) + hjarta n. |
| skjár | m. a window-frame with a transparent membrane over it, ... | ATTESTED Z, CV | here "screen" (as in modern Icelandic), from "window-membrane" |
| skjóta | v. to shoot with a weapon, with dat | ATTESTED Z, CV | shoot, fire |
| skjótr | m. vehicle, horse | ATTESTED Z, CV |  |
| skorta | v. to be lacking to one | ATTESTED Z, CV |  |
| skot | n. shooting, shot | ATTESTED Z, CV | shot |
| skotferð |  | COINED | trajectory (Cannon dialog); skot n. + ferð f. |
| skraut | n. ornament, finery | ATTESTED Z, CV | decoration |
| skrautmynd |  | COINED | Sticker (part); skraut n. + mynd f. |
| skrá | f. piece of dry skin or parchment | ATTESTED Z, CV | here: computer file (modern extension) |
| skrárgluggr |  | COINED | file window; skrá f. gen. skrár (Zoëga) + gluggr m., as skrárkyn |
| skrárkyn |  | COINED | file type; skrá f. + kyn n. |
| skrárnafn |  | COINED | file name; skrá f. gen. skrár (Zoëga) + nafn n., as skrárkyn |
| skulu | v. shall | ATTESTED Z, CV |  |
| skýring | f. explanation, elucidation | ATTESTED Z, CV | note, explanation |
| skæri | n. pl. a pair of shears | ATTESTED Z, CV |  |
| slag | n. blow, stroke | ATTESTED Z, CV | beat |
| slagmælir |  | COINED | Metronome (part); slag n. + mælir m. |
| slá | v. to smite, strike | ATTESTED Z, CV | strike; here "beat" (slagmælar slá, slær sem hjarta) |
| sláttr | m. mowing | ATTESTED Z, CV | mowing, playing (harp); "beat" after hjartsláttr (CV), extended |
| sleði | m. sledge | ATTESTED Z, CV | sledge; here the Slider part, extended |
| sleppa | v. to slip, glide | ATTESTED Z, CV |  |
| sléttr | a. plain, flat, even, smooth | ATTESTED Z, CV |  |
| slíkr | a. such | ATTESTED Z, CV |  |
| slokna | v. to expire, go out | ATTESTED Z, CV |  |
| slökkva | v. to extinguish, put out | ATTESTED Z | turn off (quench) |
| sløkkva | v. to extinguish, put out | ATTESTED Z | turn off (quench) |
| smár | a. small, little | ATTESTED Z, CV |  |
| smellr | m. smacking sound, crack | ATTESTED Z, CV | m. smacking sound, crack. |
| smiðja | f. smithy | ATTESTED Z, CV | here the game's "worksheet", from "smithy, workshop" |
| smíð | f. making, building | ATTESTED Z, CV | here the game's "widget", from "piece of craftsmanship" |
| smíða | v. to work in wood or metals, to make, build, erect | ATTESTED Z, CV | build |
| smíðarráð |  | COINED | "construction tip" header: smíð f. + ráð n. (advice), both ATTESTED Zoëga |
| smíðarskrá |  | COINED | widget file (.WGT); smíð f. + skrá f. |
| snerting |  | COINED | verbal noun of snerta: touch, tap |
| snertiskjár |  | COINED | snerta v. (touch) + skjár m.: touch screen |
| sníða | v. to cut | ATTESTED Z, CV | to cut ("Integer cuts the fraction off") |
| snúa | v. to turn, with dat | ATTESTED Z, CV |  |
| snúðr | m. twist, twirl | ATTESTED Z, CV | twist, twirl; used for "dial" (sense extension) |
| snyrta | to trim | ATTESTED CV |  |
| snyrtiligr | a. smart, elegant | ATTESTED Z | a. smart, elegant. |
| sofa | v. to sleep | ATTESTED Z, CV | to sleep ("bedtime" rendered mál er at sofa) |
| sól | f. sun | ATTESTED Z, CV | sun |
| spákona | f. prophetess | ATTESTED Z, CV |  |
| spekingr | m. a wise man, sage | ATTESTED Z, CV |  |
| spjald | n. tablet, square, = speld | ATTESTED Z, CV | here "clipboard; card", from "tablet" |
| spjaldtölva |  | COINED | spjald n. + tölva (COINED): tablet |
| spjallforrit |  | COINED | spjall n. (talk, ATTESTED) + forrit (COINED): chat program |
| spor | n. track, footprint | ATTESTED Z, CV | here: step, undo step (extension of "footstep") |
| sporðdreki | m. the Scorpion | ATTESTED Z, CV |  |
| sprengikveikir |  | COINED | Dynamite Plunger (part); sprengja v. + kveikja v. + agent suffix -ir |
| springa | v. to spring, bound | ATTESTED Z, CV | go off, explode |
| spurning | f. question | ATTESTED Z, CV | question |
| spurningaleikr |  | COINED | spurning f. + leikr m.: quiz |
| spyrja | v. to track, trace steps or footprints | ATTESTED Z, CV | ask |
| staðr | m. ‘stead’, place, spot | ATTESTED Z, CV | place |
| stafr | m. staff, post in a building, = uppstöðutré | ATTESTED Z, CV | letter, written character; "digit" (þriggja stafa tala) is an extension |
| standa | v. to stand, opp. to sitja or liggja | ATTESTED Z, CV |  |
| stál | n. steel | ATTESTED Z, CV |  |
| steingeit | f. ibex | ATTESTED Z, CV |  |
| sterkr | a. strong, stark | ATTESTED Z, CV | strong |
| stig | n. step, pace | ATTESTED Z, CV | step, degree; "level" of difficulty, extended |
| stigi | m. ladder | ATTESTED Z, CV | here: staircase (ljós í stiga) |
| stilla | v. to still, soothe, calm | ATTESTED Z, CV |  |
| stíga | v. to step, tread | ATTESTED Z, CV |  |
| stjarna | f. star | ATTESTED Z, CV | f. star; spec. polar star. |
| stjórn | f. steering, steerage | ATTESTED Z, CV |  |
| stjórnborð |  | COINED | stjórn f. + borð n. (both ATTESTED Zoëga): control board |
| stjörnumerki |  | COINED | sign of the zodiac; stjarna f. gen. stjörnu + merki n. (cf. CV tvíbura-merki "Gemini"; stjörnumark is "constellation") |
| stofa | f. sitting-room | ATTESTED Z, CV | sitting-room |
| stórr | a. big, great, of size | ATTESTED Z, CV |  |
| strengr | m. string, cord, rope | ATTESTED Z, CV | string, cord |
| stund | f. a certain length of time, a while | ATTESTED Z, CV |  |
| stundum | adv. sometimes, now and then | ATTESTED Z, CV |  |
| stuttr | a. short | ATTESTED Z, CV |  |
| styðja | v. to rest | ATTESTED Z, CV | endorse, support |
| stytta | v. to make short, shorten | ATTESTED Z, CV |  |
| stýra | v. to steer, with dat | ATTESTED Z, CV | control, steer |
| stýring |  | COINED | control, steering; stýra v. "steer" + -ing |
| stækka | v. to make bigger = stœra 1 | ATTESTED Z, CV |  |
| stærð | f. pride | ATTESTED Z, CV | size |
| stöðugr | a. steady, stable | ATTESTED Z, CV | steady |
| stöðva | v. to stop | ATTESTED Z, CV |  |
| sumr | a. some | ATTESTED Z, CV |  |
| sundr | adv. asunder, = í s | ATTESTED Z, CV |  |
| svar | n. reply, answer, only in pl., svör | ATTESTED Z, CV | answer; early prose has mostly the plural svör; the singular (the result of a calculation) follows later usage |
| svara | v. to reply, answer, absol. or with double dat., s. e-m e-u | ATTESTED Z, CV |  |
| sveifla | v. to swing, sweep | ATTESTED Z, CV | swing, swinging; here also "pendulum" (part name), extended |
| sveiflusjá |  | COINED | sveifla f. + sjá (see): oscilloscope; modern Icelandic word |
| sveiflutími |  | COINED | period length (Pendulum); sveifla f. + tími m. |
| sveit | v. body of men, small detachment | ATTESTED Z, CV | here "band, company" (sample title Sveit hjartna) |
| svæði | n. an open, exposed space | ATTESTED Z, CV |  |
| syngja | v. to ring, clash, whistle, of metals, weapons | ATTESTED Z, CV |  |
| sýn | f. the faculty of vision, sight | ATTESTED Z, CV |  |
| sýna | v. to show | ATTESTED Z, CV |  |
| sýnihlutr |  | COINED | display part (part group); sýna v. + hlutr m. |
| sækja | v. to seek | ATTESTED Z, CV |  |
| sænskr | a. Swedish, = svenskr | ATTESTED Z, CV | a. Swedish, = svenskr. |
| sönghetja |  | COINED | Song Hero (sample title); söngr m. + hetja f. |
| söngmaðr | m. singer | ATTESTED Z, CV | m. singer. |
| taka | v. to take, catch, seize | ATTESTED Z, CV | take |
| takmarka |  | COINED | from takmark n. (limit): to limit |
| takmörk | f. = takmark, pl. takmerkir, i. e. takmarkir, N. G. L. i. 336 | ATTESTED CV |  |
| tal | n. talk, parley, conversation | ATTESTED Z, CV |  |
| tala | f. speech, discourse | ATTESTED Z, CV | here "number" |
| talnabil |  | COINED | number range; tala f. + bil n. |
| talnaborð |  | COINED | Numeric Keypad (part); tala f. + borð n. |
| talnahlutr |  | COINED | number part (part group); tala f. + hlutr m. |
| talnakistill |  | COINED | number box (part); tala f. (gen. pl. talna) + kistill m. "little chest" |
| talnaklukka |  | COINED | Digital Clock (part); tala f. + klukka f. |
| talnaláss |  | COINED | combination lock; tala f. gen. pl. talna + láss m. "lock" (Z, CV; pl. lásar) |
| talnalykill |  | COINED | tala f. + lykill m.: number-pad key |
| tangens |  | COINED | tangent; Latin loan |
| telja | v. to count, number | ATTESTED Z, CV | count as (telsk) |
| teljari |  | COINED | counter; not in Zoega/CV under this form; formation from attested parts, see glossary |
| tengill |  | COINED | agent noun of tengja (ATTESTED Zoëga): plug |
| tenging | f. a joining, Mork. 138 | ATTESTED CV | f. a joining, Mork. 138 (points of meeti |
| tengja | v. to fasten, tie together | ATTESTED Z, CV | connect (wires, affiliation) |
| teningr | m. die | ATTESTED Z | die (kasta teningum); here also "cube" (rúm tenings), extended |
| tilraun | f. trial, experiment | ATTESTED Z, CV | f. trial, experiment (gera raun). |
| titull | m. dot, abbreviation | ATTESTED Z, CV | here: title (modern extension; ON dot, inscription) |
| tíðni |  | COINED | frequency, after modern Icelandic; tíðr a. + abstract suffix -ni |
| tímahlutr |  | COINED | time part (part group); tími m. + hlutr m. |
| tímakvarði |  | COINED | tími m. + kvarði m.: time scale (proposed Oscilloscope label) |
| tímalína |  | COINED | Timeline (debugger window); tími m. + lína f. |
| tímamark |  | COINED | time limit: tími + mark |
| tímamál |  | COINED | timing (addendum label); tími m. + mál n. |
| tími | m. time | ATTESTED Z, CV |  |
| tístafaskjár |  | COINED | Ten-Digit Display (part); tíu num. + stafr m. + skjár m. |
| tól | n. pl. tools | ATTESTED Z, CV |  |
| tólaröð |  | COINED | toolbar; tól n. pl. "tools" + röð f. "row" |
| tónkvísl |  | COINED | Tuning Fork (part); tónn m. + kvísl f. |
| tónn | m. musical sound, tone | ATTESTED Z, CV | tone |
| tugabrot |  | COINED | decimal (fraction); tugr 'ten' + brot 'fraction'; modern Icelandic |
| tunga | f. tongue | ATTESTED Z, CV |  |
| tungl | n. the moon | ATTESTED Z, CV |  |
| tvisvar | adv. twice | ATTESTED Z, CV |  |
| tvíburi | m. a twin, esp. in dual, Fms. i. 4, Slurl, i. 1, Rb. 100 | ATTESTED CV |  |
| tvídrep |  | COINED | tví- + drep n. (blow, ATTESTED): double click |
| tvífaldr | a. twofold, double | ATTESTED Z, CV | twofold, double |
| tvíkvísl |  | COINED | Two-way Splitter (part); tví- prefix + kvísl f. |
| tvíund |  | COINED | binary (numbers in base two); tví- prefix + -und as in tíund |
| tölubil |  | COINED | tala f. + bil n. (ATTESTED): number range |
| tölustafr |  | COINED | digit; tala f. "number" + stafr m. "written letter" |
| uggr | m. fear, apprehension | ATTESTED Z, CV | fear, apprehension ("set the mood": vekr ugg) |
| umgerð | f. sheath, scabbard | ATTESTED Z, CV |  |
| undarligr | a. wonderful, extraordinary, marvellous | ATTESTED Z, CV |  |
| undirstrika |  | COINED | to underline; undir prep. + strika (modern Icelandic; not in Zoëga/CV, where strik n. is only "a kind of cloth") |
| ungbarn | n. infant | ATTESTED Z, CV |  |
| uppfinning |  | COINED | upp + finna: invention |
| uppfinningaleikr |  | COINED | invention game; finna v. with upp "find out" + -ing, + leikr m. "game" |
| upphaf | n. beginning | ATTESTED Z, CV |  |
| upphafsstaða |  | COINED | upphaf n. + staða f. (both ATTESTED): starting position |
| uppspretta | f. spring fountain-head | ATTESTED Z, CV | spring, source |
| upptaka | f. taking up | ATTESTED Z, CV | taking up; "sound recording" (from taka upp) is a modern extension |
| útgangr | m. a going out | ATTESTED Z, CV | a going out, passage; here a part's output, extended |
| úti | adv. out, out-of-doors | ATTESTED Z, CV |  |
| útritun |  | COINED | printing; út + rita v. + -un (as vísun); modern Icelandic útritun means "check-out" |
| vakna | v. to awake, wake up | ATTESTED Z, CV |  |
| val | n. choice | ATTESTED Z, CV |  |
| valska | f. the French language, = völsk tunga | ATTESTED Z, CV |  |
| valskrá |  | COINED | menu; val n. "choice" (not valr m. "the slain", as in valkyrja) + skrá f. "scroll, list" |
| valskrárröð |  | COINED | menu bar; valskrá (coined, see there) + röð f. "row" |
| valslöngva | f. ‘war-sling’, catapult | ATTESTED Z, CV | catapult; here the Cannon part, extended |
| vandi | m. difficulty, difficult task | ATTESTED Z, CV |  |
| vara | v. to warn, caution | ATTESTED Z, CV |  |
| varla | adv. hardly, scarcely | ATTESTED Z, CV | hardly, scarcely |
| vatn | n. water, fresh water | ATTESTED Z, CV |  |
| vatnsberi | m. water-bearer, Aquarius | ATTESTED Z |  |
| vaxa | v. to wax, grow | ATTESTED Z, CV |  |
| vág | f. balance, scales | ATTESTED Z, CV |  |
| vefhlekkr |  | COINED | vefr + hlekkr m. (chain link, ATTESTED): web link |
| vefr | m. a web in the loom | ATTESTED Z, CV | here: the web (modern extension) |
| vefsíða |  | COINED | vefr + síða f.: web page |
| vefsjá |  | COINED | web browser; vefr m. + -sjá f. (modern Icelandic instrument noun from sjá v., as smásjá), after modern Icelandic vefsjá |
| vegamót | n. pl. meeting of roads | ATTESTED Z, CV | junction (railroad switch); attested headword, sense extended here |
| vegr | m. way, road | ATTESTED Z, CV |  |
| vekja | v. to waken, rouse from sleep | ATTESTED Z, CV |  |
| velja | v. to choose, select, pick out | ATTESTED Z, CV |  |
| venjuliga | adv. usually | ATTESTED Z, CV |  |
| venjuligr | usual | ATTESTED Z, CV |  |
| vera | v. to be, exist | ATTESTED Z, CV |  |
| verða | v. to happen, come to pass | ATTESTED Z, CV |  |
| verðr | m. meal | ATTESTED Z, CV | here verðr a. "worth" (er tveggja vert) |
| verk | n. work, business | ATTESTED Z, CV | work; the port it builds on |
| verka | v. to work | ATTESTED Z, CV |  |
| verkaskrá |  | COINED | task list (debugger); verk n. + skrá f. |
| vél | f. artifice, craft, device | ATTESTED Z, CV | engine (sense 'device, contrivance'); attested headword, sense extended here |
| viðbragðsleikr |  | COINED | reaction game; viðbragð n. "quick movement, start" + leikr m. "game" |
| viðtakandi | m. receiver | ATTESTED Z, CV |  |
| viðvörunarljós |  | COINED | warning light: viðvörun (ATTESTED Zoëga) + ljós |
| vilja | v. to will, wish, with infin | ATTESTED Z, CV |  |
| villa | f. error, falsehood | ATTESTED Z, CV |  |
| villuleit |  | COINED | debugging; villa f. + leit f. |
| villuleitartól |  | COINED | debugging tool; villuleit (see that word) + tól n. |
| vingjarnliga | adv. friendly, kindly | ATTESTED Z, CV |  |
| vinna | v. to work, labour, do work | ATTESTED Z, CV |  |
| vinr | m. friend | ATTESTED Z, CV |  |
| vinstri | a. compar. the left | ATTESTED Z, CV | left |
| vita | v. to have sense, be conscious | ATTESTED Z, CV |  |
| vídd | f. width, wideness, extension | ATTESTED Z, CV | area (sense extended); attested headword, sense extended here |
| víðlendr | a. having extensive lands, of a king | ATTESTED Z, CV | here: large, wide (playful extension; ON of a king with broad lands) |
| vísindahlutr |  | COINED | science part; vísindi n. pl. "knowledge" (modern sense "science") + hlutr m. "thing, part" |
| vísindaraun |  | COINED | science experiment; vísindi n. pl. "knowledge" + raun f. "trial, test" |
| vísindasmiðja |  | COINED | vísindi n. pl. + smiðja f.: science lab |
| vísindi | n. pl. knowledge, intelligence | ATTESTED Z | here: science (modern sense of "knowledge, lore") |
| víss | a. certain | ATTESTED Z, CV |  |
| vísun |  | COINED | reference (Copy Reference), after modern Icelandic; vísa v. + -un |
| vænta | v. to give one hope of, v. e-m e-u | ATTESTED Z, CV |  |
| vörumerki |  | COINED | trademark; vara 'ware' + merki 'mark'; modern Icelandic |
| xeða |  | COINED | XOR (gate name XEÐA); X (letter, as in the English gate name) + eða conj. |
| ymr | m. humming-sound, groaning | ATTESTED Z, CV |  |
| ytri | better ýtri, a. compar., outer | ATTESTED Z, CV |  |
| ýmiss | a. now this, now that | ATTESTED Z, CV |  |
| ýta | v. to push out, launch | ATTESTED Z, CV | push, launch; ýta á "press (a button)", extended |
| ýtiknappr |  | COINED | Push Button (part); ýta v. + knappr m. |
| þagga | v. to silence, put to silence | ATTESTED Z, CV |  |
| þangat | adv. thither, to that place | ATTESTED Z, CV |  |
| þéttleiki | m. tightness, thickness | ATTESTED CV | tightness, thickness (CV; not in Zoëga); here "density", extended |
| þjóta | v. to emit a loud or whistling sound, of the wind, surf, ... | ATTESTED Z, CV | rush |
| þótt | conj. contr. from þó at, although | ATTESTED Z, CV |  |
| þraut | f. hard strugggle, great exertion, labour, hard task | ATTESTED Z, CV |  |
| þráðr | m. thread | ATTESTED Z, CV |  |
| þrennr | a. trifile, threefold | ATTESTED Z, CV |  |
| þriði | ord. numb. the third | ATTESTED Z, CV |  |
| þríkvísl |  | COINED | Three-way Splitter; þrír num. + kvísl f. |
| þrístafaskjár |  | COINED | Three-Digit Display (part); þrír num. + stafr m. + skjár m. |
| þríund |  | COINED | third (interval), after modern Icelandic; þrír num. + -und as in tíund |
| þrjóta | v. impers | ATTESTED Z, CV | to fail, run out (þrot n. ATTESTED) |
| þrotinn | pp. from þrjóta | ATTESTED Z |  |
| þungr | a. heavy, weighty | ATTESTED Z, CV | heavy, hard ("hard level") |
| þurfa | v. to need, want | ATTESTED Z, CV |  |
| þvermál |  | COINED | diameter, after modern Icelandic; þverr a. + mál n. |
| þverra | v. to wane, grow less, decrease | ATTESTED Z, CV |  |
| þvílíkr | a. ‘such-like’, such | ATTESTED Z, CV |  |
| þyngd | f. heaviness, weight | ATTESTED Z |  |
| þytr | m. noise, whistling sound | ATTESTED Z, CV |  |
| þögn | f. silence | ATTESTED Z, CV |  |
| þökk | f. pleasure, liking | ATTESTED Z, CV | thanks (kunna þökk) |
| öfugr | a. turned the wrong way with the tail or back foremost | ATTESTED Z | opposite, backwards |
| önn | f. work, business, trouble | ATTESTED Z, CV |  |
| ör | a prefixed particle, prop. = ór | ATTESTED Z, CV | arrow |
| öruggr | a. out of danger, safe, secure | ATTESTED Z, CV |  |
| örvalykill |  | COINED | arrow key; ör f. "arrow" (gen. pl. örva) + lykill m. "key" |
