# Old English (ang) glossary for OpenWGT

This is a historical-language localization in the Old English of about the
year 1000. Old English has no native speakers; words for things the period
did not know are modern coinages from attested roots, and the table at the
end marks each word as attested or coined, with its reference. Corrections
are welcome.

## Period, dialect and spelling

- **Language:** Late West Saxon of about the year 1000, the standard written
  language of Ælfric and his contemporaries.
- **Spelling:** the normalized Late West Saxon spelling of the grammars and
  dictionaries, **without length marks** (no macrons or acute accents; Windows-1252
  has no macron vowels, and acute accents are not used as a substitute).
  Both þ and ð are used (þ mostly word-initially, ð inside and at the end of
  words, as a tendency only; the manuscripts use both freely). æ is used; wynn
  is written w and yogh is written g. Late West Saxon y stands for early ie
  (hyran, gelyfan, sylf).
- **Capitals:** only the first word of a label and names are capitalized, as in
  the Swedish and French files. Part names are written as names in running
  text (se Rimere, þæt Leohtfæt).
- **Address:** the user is addressed with the singular **þu** (þin, þinne, þinum).
  Commands are singular imperatives: strong verbs bare (ga, ceos, drep, writ,
  sec, teoh), weak verbs class 1 in -e or bare (sete, lege, feg, ætyw), class 2
  in -a (opena, clænsa, cunna, adilga).
- **References** (works this spelling and vocabulary follow):
  - Joseph Bosworth and T. Northcote Toller, *An Anglo-Saxon Dictionary*
    (Oxford: Clarendon Press, 1898); T. Northcote Toller, *Supplement* (1921);
    online edition at bosworthtoller.com (Charles University, Prague). Every
    "ATTESTED" mark below was checked against this online edition, including
    its Supplement entries: headword, spelling, class or gender and sense.
    The number after "BT #" is the entry number of the homograph meant.
    Clark Hall's *Concise Anglo-Saxon Dictionary* was not consulted.
  - *Dictionary of Old English: A to Le online*, ed. Angus Cameron, Ashley
    Crandell Amos, Antonette diPaolo Healey et al. (Toronto: Dictionary of Old
    English Project, 2024). **Not** checked systematically for this
    localization (subscription); a reviewer with access should prefer it for
    words in A to Le.
  - Bruce Mitchell and Fred C. Robinson, *A Guide to Old English*, 8th ed.
    (Wiley-Blackwell, 2012): normalized spelling, inflection.
  - A. Campbell, *Old English Grammar* (Oxford: Clarendon Press, 1959):
    inflection, Late West Saxon sound changes.
  - Julius Zupitza (ed.), *Ælfrics Grammatik und Glossar* (Berlin: Weidmann,
    1880): Ælfric's own grammatical and technical vocabulary (e.g. stæf 'letter'), the model for coining words for new things.
  No page numbers or individual attestations from these works are claimed here.

## Windows-1252 mapping

Every file must encode as Windows-1252 (the game's code page). The Old English
letters used all exist there:

| Letter | Code (cp1252) | Unicode |
|---|---|---|
| Æ / æ | 0xC6 / 0xE6 | U+00C6 / U+00E6 |
| Þ / þ | 0xDE / 0xFE | U+00DE / U+00FE |
| Ð / ð | 0xD0 / 0xF0 | U+00D0 / U+00F0 |

Mapped away: macron and acute length marks (ā, ǣ, é → a, æ, e), ǽ → æ,
wynn ƿ → w, yogh ȝ → g, dotted ċ ġ → c g, the Tironian et ⁊ → and.
In help, part texts, puzzles and samples only ASCII punctuation and Latin-1
letters are used (no en dash, ellipsis, curly quotes or œ), because those
fonts may lack glyphs in 0x80-0x9F. Mnemonics (&) sit on ASCII letters only,
never on þ, ð or æ, so that Alt+letter works on any keyboard.

## Numbers and units

- Arabic digits. **Decimal point** (1.8 m), a **no-break space** (U+00A0,
  0xA0 in Windows-1252) as thousands separator (8 848 m, 1 000 000).
  Old English has no convention of its own for written decimals; the
  point follows the English original and avoids the clash of a decimal
  comma with list commas in running text.
- **Metric units**, taking the metric values of the Swedish edition (m, km,
  km/h, kg, cm, °C): Anglo-Saxon units (fot, mil) exist but would make the
  science parts confusing. "s" for seconds in lists; in prose bearhtm
  'second', minute 'minute', tid 'hour'.
- Fractions in prose use the Old English idiom where natural (feorþe healf
  '3.5').

## Typography

Modern punctuation as in English and Swedish. Question marks and full stops
as in English. Quotation marks in help and texts are plain ASCII.

## Core terminology

| English | Old English | Notes |
|---|---|---|
| widget | searu (n.; gen. searwes, dat. searwe; pl. searu) | 'device, contrivance' |
| invention / inventor | searu / searuwyrhta | |
| part | dæl (m.; pl. dælas) | |
| puzzle | rædels (m.; pl. rædelsas) | 'riddle' |
| parts tray | (dæla) cyst (f.) | 'chest, box' |
| tray folder (tab) | fæc (n.; pl. facu) | 'space, division' |
| page | leaf (n.) | Previous/Next Page: Ærre leaf / Æftere leaf |
| folder (disk) | fætels (m.) | 'vessel, bag' |
| worksheet | weorcbred (n.) | |
| wire | wir (m.; pl. wiras) | |
| knot | cnotta (m. weak; pl. cnottan) | |
| joint (bend) | lið (n.; pl. liðu) | |
| connection / to wire | gefeg (n.) / fegan | |
| Pointer, Scissors, Hand tools | Tæcnend, Sceara, Hand | |
| GO / STOP | GA / STAND | imperatives of gan, standan |
| SEND / RECEIVE (network parts' pictures) | ONSEND / ONFOH | imperatives of onsendan, onfon |
| ON / OFF | ON / OF | |
| YES / NO | Gea / Nese | |
| TRUE / FALSE | Soð / Leas | |
| AND / OR / XOR / NOT | AND / OÐÞE / AWÞER / NA | gates: AND-geat, OÐÞE-geat, AWÞER-geat, NA-geat |
| Preset / Custom | Gearu / Agen | |
| Doc (the mad scientist) | Doc, se wode uðwita | name kept |
| CD / CD image | disc / disces anlicnes | the Widget Workshop CD: Widget Workshop-disc |
| Settings / Options | Gesetnessa / Cyras | |
| Enhancements | Eacan | |
| Language | Geþeode (UI), gereord (programming language) | |
| save / open / load | healdan / openian / hladan | |
| file | gewrit (n.; pl. gewritu) | |
| clipboard | hordbred | |
| stand-alone widget | anstandende searu; self-running: sylfgangende searu | |
| input / output | ingang / utgang; pictures IN / UT | |
| click / drag / type | drepan / teon / writan | double-click: drep twiwa |
| copy / cut / paste | awritan / aceorfan / lecgan | |
| delete / undo | adilgian / undon | |
| window / screen | eagþyrl / sceawbred | |
| button / key / mouse | cnæp / cæg / mus | |
| program / computer | cræftgewrit / rimsearu | |
| script | bebodgewrit | Script Part: Bebodgewritdæl |
| link / download | hlenca / of nette hladan | |
| tick (simulation step) | slege | |
| debugging tools / console | Smeagendlic tol / Cwidbred | |
| label | Writ | |
| message | ærende | |
| number / digit | rim / stæf | |
| electricity, electric | liget- compounds | 'lightning' |
| win / lose | sige / lyre | |
| Construction Tip | Timbrunge ræd | |
| OK / Cancel / Apply Now / Close | Sy swa / Forlæt / Freme nu / Beluc | "Sy swa" 'so be it' is longer than OK, see below |

Part names (strings 2501-2564): Wagiend, Hefignescofa, Ligliðere, Tidgemet,
Eallrimere, Peninghlot, Hlotrimwyrhta, Stefnforca, Rimdægmæl, Cægþrycc,
Tidslege, Leohtwendel, Þreora stafa ætywend, Tyn stafa ætywend, Slidere,
Leohtfæt, Heorte, Bleomengung, Toscead on twa / þreo / feower, Ecere, Wanere,
Manigfealdere, Dælere, Rim þreora stafa, Sunnan hwyrfel, Rimcræftas,
Bradnes/Rum, Awendere, Rimcæga, Wiðmetere, AND-geat, OÐÞE-geat, AWÞER-geat,
NA-geat, Wendere, Swegwritere, Swegbyme, Musfyrlenmetend, Muscnæp, Rimere,
Deora stefna, Mislice swegas, Swegbregdere, Swegwendel, Ærendtalu,
Bodungbred, Ontendere, Stricwritere, Biliþweorpere, Sigesceawere, Clifmearc,
Lytel rim þreora stafa, Writ. OpenWGT's own parts: Yðsceawere
(oscilloscope), Bebodgewritdæl, Sendend, Onfangend. Tray folders:
Ætywdælas, Tiddælas, Swegdælas, Rimdælas, Wendeldælas, Worddælas, Oferdælas.

## Intentionally untranslated

- **OpenWGT, Widget Workshop, Maxis, Windows, Doc**: names.
- **File names and extensions** (untitled.wgt is namleas.wgt, but WIDGET.HLP,
  WIDGET.SLF, WWGADGET.DLL, .wgt, .exe, .wav, .iso stay), keyboard keys (Ctrl,
  Esc, F1), and program names (xdg-desktop-portal, zenity, Vim).
- **Sin, Cos, Tan**, the Hz note names and **B** (musical/mathematical symbols).
- **°Celsius, °Fahrenheit, kilogram, metras**: units named after people or
  taken from Latin/Greek; Old English has none of its own.
- **Mount Everest, Empire State Building, T. rex, Apollo 10** and similar
  proper names in the measure lists; planets and Latin-derived names are
  written in their Old English Latin forms (Mercurius, Iupiter, Saturnus).
- **&Undo** is not English: it is the Old English imperative of undon 'undo'.
  "to" in "°Celsius to °Fahrenheit" is Old English too.
- **1 minute**: minute is a loan (see the uncertainties).
- **cat-sun-oak**-style channel names in the help are program output and stay
  as the program prints them.

## Open uncertainties

- **minute** (a loan from Latin minuta) and **bearhtm** in the sense
  'second' are modern conventions; everyday Old English had no minutes and
  seconds.
- **Coined senses**: many attested words are used in a new, technical sense
  (disc 'CD', mus 'mouse', nett 'the Internet', hlenca 'link', cnæp
  'button', slege 'tick', gesetnessa 'settings', fandung 'probe'). The
  status column marks these as "sense COINED".
- **Imperatives and inflection** follow the grammars named above; a sample
  of the dialogs, help and texts was reviewed, not every inflected form.
  Strong/weak adjective forms and rare inflections are the places to check
  first.
- **feowerscyte** 'square' is an adjective used as a noun in the Math Functions
  list; **Scyldtosca** 'tortoise' is a calque; **twifealde** is shortened
  from attested twifealdlice.
- **hwyrfel** 'circuit': the online Bosworth-Toller entry shows no
  definition text, so its sense was not confirmed there.
- **Sy swa** ('so be it') for OK is three to four characters wider than OK; the
  buttons in the original dialogs are wide enough in the layouts checked so far,
  but the integration build should look at the smallest dialogs (10012).
- **Fonts**: þ, ð, æ are in 0xC0-0xFF, inside the range the port's fonts cover
  (32-255), but integration should check them on screen.
- The help's language section names only the languages that existed when it
  was written (Englisc, Sweona gereord, Frencisc).

## Etymological glossary

Every content word used in the files, with its status. **ATTESTED**: the lemma
is a headword of Bosworth-Toller (entry numbers of the online edition).
**ATTESTED (word); sense COINED**: the word exists, the meaning here is new.
**COINED**: not a headword; the formation from attested elements is given.
**NAME**: a proper name kept from English.

| Lemma | Class | Gloss (as used here) | Status | Reference / formation |
|---|---|---|---|---|
| abidan | v. st.1 | wait for (+gen.) | ATTESTED | BT #56 |
| aceorfan | v. st 3 | cut off | ATTESTED | BT #37429 |
| acsian | v. w2 | ask | ATTESTED | BT #201 |
| acwincan | v. st.3 | go out (of a light) | ATTESTED | BT #233 |
| adilgian | v. wk 2 | blot out; delete | ATTESTED | BT #37506 |
| adilgung | n. f. | deletion | COINED | adilgian + -ung (verbal noun, like styrung); not a BT headword |
| adune | adv. | down (hold a key down) | ATTESTED | BT, spelling variant of a-dún #297 |
| adwæscan | v. wk1 | put out, extinguish | ATTESTED | BT #37534 |
| æfre | adv. | ever, always | ATTESTED | BT #37662 |
| æftemest | adj. | last | ATTESTED | BT #448 |
| æfter | prep. | after | ATTESTED | BT #450 |
| æftera | adj. | previous / next | ATTESTED | BT #452 |
| æmtig | adj. | empty | ATTESTED | BT #670 |
| ænig | pron./adj. | any | ATTESTED | BT #692 |
| ærende | n. | message | ATTESTED | BT #37920 |
| ærendgewrit | n. | e-mail | ATTESTED (word); sense COINED | BT #755; 'letter'; sense C |
| ærendraca | m. weak | relay (server) | ATTESTED (word); sense COINED | BT #757; 'messenger'; sense C |
| ærendtalu | f. | Message List | COINED | ærende + talu |
| ærest | adv. | first | ATTESTED | BT #769 |
| ærra | adj. | former, previous | ATTESTED | BT #812 |
| ærre | adj. | previous / next | ATTESTED | BT, spelling variant of ǽrra #812 |
| ætgædere | adv. | together | ATTESTED | BT #919 |
| æþm | m. | breath | ATTESTED | BT #38064 |
| ætsomne | adv. | together | ATTESTED | BT #1001 |
| ætstandan | v. st.6 | stop (intr.) | ATTESTED | BT #1008 |
| Ætyw | imp. | Display (help button) | ATTESTED (word); sense COINED | BT #1036; ætywan; label guess |
| ætywan | v. wk 1 | show | ATTESTED | BT #1036 |
| ætywdælas | m. pl. | Display Parts | COINED | ætywan + dæl |
| ætywend | m. nd | (here) display (part) | COINED | ætywan + -end |
| ætywnes | f. | display (of a part) | ATTESTED | BT, spelling variant of æt-ýwnys #1037 |
| afandian | v. wk2 | to test, find out, check | ATTESTED | BT #1089 |
| afyrran | v. w1 | remove | ATTESTED | BT #1167 |
| agan | v. anom. (a-gan) | to pass, elapse | ATTESTED | BT #1182 |
| agen | adj. | own; custom | ATTESTED | BT #1203 |
| agnung | f. | copyright (keyword) | ATTESTED (word); sense COINED | BT #1261; 'ownership'; sense C |
| ahwær | adv. | anywhere | ATTESTED | BT #1376 |
| alyfan | v. wk 1 | allow | ATTESTED | BT #1529 |
| Americanisc | adj. | American | COINED | name + -isc |
| ana | adv. | only, alone | ATTESTED | BT #1611 |
| and | conj. | and (AND gate) | ATTESTED | BT #1664 |
| andswaru | f. | answer | ATTESTED | BT #1742 |
| anfeald | adj. | simple, single | ATTESTED | BT #1786 |
| angin | n. | beginning, start | ATTESTED | BT #1826; dat. anginne as in Ælfric 'on anginne' |
| anlice | adv. | only, solely | ATTESTED | BT #1894 |
| anlicnes | f. | likeness, image | ATTESTED | BT #1895 |
| anstandende | adj. | standing alone | ATTESTED | BT #1942 |
| ansund | adj. | whole, sound (integer) | ATTESTED (word); sense COINED | BT #1950; sense 'whole number' C |
| arædan | v. weak 1 | read, read out; pp. arædd 'solved' (riddles) | ATTESTED (word); sense COINED | BT #38876; sense 'solved' C, from 'read (a riddle)' |
| ariman | v. weak 1 | count, reckon up | ATTESTED | BT #2126 |
| ascufan | v. st.2 | push away/off | ATTESTED | BT #2246 |
| ascungplega | n. m. weak | quiz | COINED | ascung 'asking' + plega 'game' |
| ateorian | v. wk2 | be used up (greyed-out part) | ATTESTED | BT #39173 |
| aweg | adv. | away | ATTESTED | BT #2652 |
| awendan | v. wk 1 | change, translate | ATTESTED | BT #39309 |
| Awrit hlencan to searwe | phrase | Copy Link to Widget (menu) | COINED | label in the engine strings (ang.rs) |
| awritan | v. st 1 | write down, copy | ATTESTED | BT #39373 |
| awþer | pron./conj. | either (AWÞER 'XOR') | ATTESTED (word); sense COINED | BT #2758; sense C |
| axian | v. wk 2 | ask | ATTESTED | BT #2800 |
| axung | n. f. | question | ATTESTED | BT #2805 |
| bæc | n. | back (on bæc 'back') | ATTESTED | BT #2834 |
| bearhtm | m. | instant; (here) second | ATTESTED (word); sense COINED | BT #39570; sense C |
| beatan | v. st.7 | beat | ATTESTED | BT #3192 |
| bebod | n. | command; menu item | ATTESTED | BT #3210 |
| bebodbred | n. n. | menu bar | COINED | bebod 'command' + bred, like weorcbred |
| bebodgewrit | n. | script | COINED | bebod 'command' + gewrit |
| bebodgewritdæl | m. | Script Part | COINED | bebodgewrit + dæl |
| bebodtalu | n. f. | menu | COINED | bebod + talu 'list'; menus = bebodtala |
| becuman | v. st.4 | reach, arrive | ATTESTED | BT #39665 |
| befon | v. st7 | to cover, comprise | ATTESTED | BT #3395 |
| begen | num./adj. | both | ATTESTED | BT #3427 |
| behealdan | v. st.7 | watch | ATTESTED | BT #3482 |
| behofian | v. wk2 (+gen.) | to need | ATTESTED | BT #3521 |
| behydan | v. wk1 | to hide | ATTESTED | BT #3546 |
| belifan | v. st1 | to remain | ATTESTED | BT #3603 |
| belimpan | v. | to belong | ATTESTED | BT #3608 |
| belle | f. weak | bell | ATTESTED | BT #3616 |
| belucan | v. st 2 | lock, shut, close | ATTESTED | BT #3624 |
| beneoþan | prep./adv. | beneath | ATTESTED | BT #3661 |
| beodan | v. st.2 | offer | ATTESTED | BT #3688 |
| beorcan | v. st3 / st7 | to bark / to low | ATTESTED | BT #3724 |
| beran | v. st.4 | carry | ATTESTED | BT #40025 |
| berstan | v. st3 | to burst, go off | ATTESTED | BT #3872; 3sg birst |
| betan | v. wk 1 | improve, mend | ATTESTED | BT #4034 |
| betend | m. nd | improver; (here) editor | COINED | betan (BT #4034) + agent suffix -end; sense editor |
| betung | f. | improvement; (here) edit, enhancement | ATTESTED (word); sense COINED | BT #40246; sense C |
| betweonan | prep./adv. | between, among | ATTESTED | BT #4107 |
| betweox | prep. | between | ATTESTED | BT #4110 |
| betwux | prep. | between | ATTESTED | BT #4118 |
| bicnung | n. f. | hint | ATTESTED | BT #4220 |
| bidan | v. st 1 | wait | ATTESTED | BT #4227 |
| biddan | v. st.5 | ask for | ATTESTED | BT #40314 |
| biliþ | n. | image; picture | ATTESTED | BT #4354 |
| binnan | prep. | within | ATTESTED | BT #4378 |
| bita | m. | bite, bit; (here) bit | ATTESTED (word); sense COINED | BT #4509; sense C (8-bit) |
| blæd | m. | blast | ATTESTED | BT #4583; byman blæd for 'drum roll' (fanfare) |
| bleo | n. | colour | ATTESTED | BT #4641 |
| bleomengung | f. | Color Mixer (mixing of colours) | COINED | bleo + mengung |
| blicettan | v. wk1 | to flicker | ATTESTED | BT #4670 |
| blician | v. wk 2 | shine (blicþ) | ATTESTED | BT #40572 |
| bliþe | adj. | happy | ATTESTED | BT #40587 |
| bodungbred | n. | Billboard | COINED | bodung 'proclamation' + bred 'board' |
| bot | f. | fix, remedy | ATTESTED | BT #4887 |
| brad | adj. | wide | ATTESTED | BT #40770 |
| bradnes | f. | breadth; area | ATTESTED (word); sense COINED | BT #4914; sense C |
| brædu | f. | breadth; (here) diameter | ATTESTED | BT #4943 |
| brecan | v. st 4 | break | ATTESTED | BT #40838 |
| bred | n. | board | ATTESTED | BT #40842 |
| bregdan | v. st 3 | change, move | ATTESTED | BT #5022 |
| bringan | v. | bring | ATTESTED | BT #5165 |
| brucan | v. st.2 | use (the parts while running) | ATTESTED | BT #5244 |
| brycestow | f. | (here) breakpoint | COINED | bryce 'breaking' + stow 'place' |
| bucca | m. | he-goat (Capricorn) | ATTESTED (word); sense COINED | BT #5366; sense C |
| bufan | prep./adv. | above | ATTESTED | BT #5374 |
| butan | prep. | without | ATTESTED | BT #5504 |
| byge | n. m. | bend | ATTESTED | BT #5542 |
| byme | f. | trumpet | ATTESTED | BT #5568 |
| byrnan | v. st 3 | burn (byrnþ) | ATTESTED | BT #5648 |
| bysen | f. | example (pl. bysna 'samples') | ATTESTED | BT #5675 |
| bysig | adj. | busy | ATTESTED | BT #5681 |
| bysnsearu | n. n. | sample widget | COINED | bysen 'example' + searu |
| cæg | f. | key | ATTESTED | BT #5733 |
| cægbred | n. | keyboard | COINED | cæg + bred |
| cægþrycc | m. | Keypress | COINED | cæg + þrycc 'pressure' |
| catt | m. | cat | ATTESTED | BT, spelling variant of cat #5886 |
| ceapmearc | f. | trademark | COINED | ceap 'trade' + mearc 'mark' |
| centimeter | n. m. | centimetre | COINED | loan as meter |
| ceorfan | v. st.3 | cut | ATTESTED | BT #6046 |
| ceorl | n. m. / m. | farmer / farmstead | ATTESTED | BT #6049; ceorles tun = farmyard |
| ceosan | v. st 2 | choose | ATTESTED | BT #6060 |
| cild | n. | child | ATTESTED | BT #6138 |
| clæne | adj. | clean, tidy | ATTESTED | BT #6269 |
| clænsian | v. wk 2 | cleanse; (here) clear | ATTESTED | BT #6278 |
| clæp | interj. | thump (heart sound) | COINED | onomatopoeia, after clæppettan 'to palpitate' |
| clæppan | v. w1 | clap | ATTESTED (word); sense COINED | BT #41808; BT 'throb'; sense C |
| clifian | v. wk 2 | stick, adhere | ATTESTED | BT #6337 |
| clifmearc | f. | Sticker | COINED | clifian 'stick' + mearc 'mark' |
| clugge | n. f. weak | bell (chime) | ATTESTED | BT #41893 |
| clypian | v. wk 2 | call (clypaþ) | ATTESTED | BT #6402 |
| cnæp | m. | knob, top; button | ATTESTED (word); sense COINED | BT #6417; sense C |
| cnotta | m. | knot | ATTESTED | BT #6477 |
| cnucian | v. wk 2 | to knock | ATTESTED | BT #41972 |
| cnyll | n. m. | knell, ring | ATTESTED | BT #6484 |
| cofa | m. | chamber | ATTESTED | BT #6504 |
| crabba | m. | crab (Cancer) | ATTESTED | BT #6633 |
| cræft | n. m. | engine (credits) | ATTESTED | BT #42100; sense 'engine, machine' (Suppl.) |
| cræftgewrit | n. | program | COINED | cræft 'skill, craft' + gewrit |
| cu | f. | cow | ATTESTED | BT #6771 |
| cucu | adj. | alive | ATTESTED | BT #42208 |
| cucurucu | interj. | (sound word) | COINED | onomatopoeia kept from en |
| cuman | v. st 4 | come | ATTESTED | BT #6806 |
| cunnan | v. pret.-pres. | know | ATTESTED | BT #42233 |
| cunnian | v. wk 2 | try | ATTESTED | BT #6842 |
| cweþan | v. st 5 | say (cweþende) | ATTESTED | BT #42314 |
| cwic | adj. | alive | ATTESTED | BT #6957 |
| cwidbred | n. | (here) console | COINED | cwide 'statement' + bred 'board' |
| cwide | m. | saying, statement (cwidas 'topics') | ATTESTED | BT #6976 |
| cycene | f. weak | kitchen | ATTESTED | BT #7056 |
| Cycentidgemet | n. | kitchen timer | COINED | cycene + part name Tidgemet |
| cynn | n. | kind, sort; (here) file type | ATTESTED | BT #7159 |
| cyre | m. | choice (Cyras 'Options') | ATTESTED | BT #7194 |
| cyst | f. | chest, box; parts tray | ATTESTED | BT #7273 |
| dæd | f. | deed | ATTESTED | BT #7309 |
| dæg | m. | day | ATTESTED | BT #7328 |
| dægmæl | n. | sundial, clock | ATTESTED | BT #7345 |
| dæl | m. | part | ATTESTED | BT #7370 |
| dælan | v. wk 1 | divide, share | ATTESTED | BT #7371 |
| dælere | m. | divider; (here) Divider part | ATTESTED | BT #7374 |
| deman | v. w1 | decide | ATTESTED | BT #7554 |
| deop | adj. | deep, lower (pitch) | ATTESTED | BT #7597 |
| deor | n. | animal | ATTESTED | BT #7606 |
| deorc | adj. | dark | ATTESTED | BT #7614 |
| digol | adj. | secret (codes) | ATTESTED | BT #7688 |
| digolnes | f. | secret, privacy | ATTESTED | BT #7690 |
| disc | m. | dish, plate; CD, disk | ATTESTED (word); sense COINED | BT #7733; sense C |
| doc | - | Doc (name) | NAME (English, untranslated) | proper name kept from English; not an Old English word |
| don | v. anom. | do | ATTESTED | BT #7821 |
| dream | m. | joy, mirth | ATTESTED | BT #7866 |
| drepan | v. st 5 | strike; click, press | ATTESTED (word); sense COINED | BT #7922; sense C |
| drepcnæp | n. m. | push button (part) | COINED | drepan 'strike/press' + cnæp 'button' |
| drepe | m. | click | ATTESTED (word); sense COINED | BT #7923; 'stroke'; sense C |
| drifan | v. st 1 | drive; (here) run a script | ATTESTED (word); sense COINED | BT #7934; sense C |
| drycræft | m. | magic | ATTESTED | BT #8032 |
| duru | f. u-stem | door | ATTESTED | BT #8133 |
| dyne | m. | din, noise | ATTESTED | BT #8205 |
| dynian | v. wk2 | to din, resound | ATTESTED | BT #8209 |
| dynt | n. m. | blow, bump; 'hit, collision' | ATTESTED | BT #8211 |
| dyrne | adj. | secret | ATTESTED | BT #8225 |
| eac | adv. | also | ATTESTED | BT #8270 |
| eaca | n. m. weak | addition; pl. eacan = the enhancements setting | ATTESTED (word); sense COINED | BT #8271; sense C (UI term for 'enhancements') |
| eagþyrl | n. | eye-hole, window | ATTESTED | BT #8362 |
| eahta | num. | eight | ATTESTED | BT #8369 |
| eahtoða | num. | eighth; (here) octave | ATTESTED (word); sense COINED | BT #8377; sense C |
| eala | interj. | oops | ATTESTED (word); sense COINED | BT #8383; 'alas, oh'; sense C |
| eald | adj. | old (ealda, ealdan, ealdesta) | ATTESTED | BT #8395 |
| eall | adj. | all | ATTESTED | BT #8490 |
| eallrimere | m. | Totaler | COINED | eall 'all' + rimere 'reckoner' |
| eallunga | adv. | quite, entirely | ATTESTED | BT #8519 |
| ealneg | adv. | always | ATTESTED | BT #8528 |
| eare | n. n. | ear | ATTESTED | BT #8603 |
| earfoþe | n. | problem | ATTESTED | BT #43405 |
| eaþe | adv. | easily (eaþre) | ATTESTED | BT #62104 |
| ec | v. wk 1 (ecan) | add, increase (ec! 'add') | ATTESTED | BT #8825; imperative ec |
| ecan | v. wk 1 | increase, add | ATTESTED | BT #8825 |
| ecere | m. | Adder | COINED | ecan + -ere |
| ecg | n. f. | edge | ATTESTED | BT #8837 |
| edniwian | v. weak 2 | renew; 'reset (limits)' | ATTESTED | BT #8896 |
| efne | adv. | even, just | ATTESTED | BT #9037 |
| Eft | adv. | Back (help button) | ATTESTED | BT #9063; label guess |
| elles | adv. | else | ATTESTED | BT #9254 |
| emne | adv. | exactly, just | ATTESTED | BT #9348 |
| ende | m. | end | ATTESTED | BT #9385 |
| endebyrdnes | f. | order, sequence | ATTESTED | BT #44047 |
| endemearc | n. f. | finish line | COINED | ende + mearc |
| endian | v. wk2 | to end | ATTESTED | BT #9410 |
| Englisc | adj. | English | ATTESTED | BT #9433 |
| ent | n. m. | giant | ATTESTED | BT #9445 |
| eorþdæg | m. | (here) Earth day | COINED | eorþe + dæg |
| eorþe | f. weak | Earth | ATTESTED | BT #9587 |
| eorþtid | f. | (here) Earth hour | COINED | eorþe + tid |
| fadung | n. f. | version (licence) | ATTESTED (word); sense COINED | BT #9872; 'arrangement'; sense C |
| fæc | n. | space, division; tray folder | ATTESTED (word); sense COINED | BT #9873; sense 'compartment' C |
| fægrian | v. w2 | make look good | ATTESTED | BT #44350 |
| fær | n. | journey, motion | ATTESTED | BT #9954 |
| fæst | adj. | fast, fixed (fæstum) | ATTESTED | BT #10005 |
| fætels | m. | vessel, bag; disk folder | ATTESTED (word); sense COINED | BT #44464; sense C |
| fag | adj. | patterned, coloured (fancy backgrounds) | ATTESTED | BT #10067 |
| fandian | v. wk 2 | try, test | ATTESTED | BT #10106 |
| fandung | f. | trial, test; (here) probe | ATTESTED (word); sense COINED | BT #10108; sense C |
| faran | v. st 6 | go, travel | ATTESTED | BT #10118 |
| feallan | v. st 7 | fall (læt feallan 'drop') | ATTESTED | BT #44568 |
| fearr | m. | bull (Taurus) | ATTESTED | BT #10186 |
| feawa | adj. pl. | few | ATTESTED | BT #10191 |
| fedan | v. wk1 | to feed | ATTESTED | BT #44611 |
| fegan | v. wk 1 | join; to wire | ATTESTED | BT #44624 |
| feging | n. f. | joining (a wiring action) | ATTESTED | BT #10231; BT feging |
| fela | n./adj. | many | ATTESTED | BT #10235 |
| feld | m. | tick box; text box | ATTESTED (word); sense COINED | BT #10253; sense C |
| feor | adv. | far | ATTESTED | BT #10380 |
| feorr | adj. | far away (keyword) | ATTESTED | BT #10447 |
| feorsprecend | m. nd | phone | COINED | feor 'far' + sprecend 'speaker' |
| feorþa dæl | phrase | quarter | ATTESTED | BT #10456, #7370 |
| feorþe healf | num. phr. | three and a half | ATTESTED | BT #10456, #51974 |
| feower | num. | four | ATTESTED | BT #10472 |
| feowerscyte | adj. | four-cornered; feowerscytes (gen.) 'of a square' | ATTESTED | BT #10478; used substantivally 'square' |
| feþer | n. f. | feather | ATTESTED | BT #44897 |
| fif | num. | five | ATTESTED | BT #10666 |
| fifta | num. | fifth | ATTESTED | BT #10681 |
| findan | v. st 3 | find | ATTESTED | BT #44982 |
| finger | n. m. | finger | ATTESTED | BT #10721 |
| fisc | m. | fish (Pisces) | ATTESTED | BT #45083 |
| flan | n. m./f. | arrow (on a part) | ATTESTED | BT #10876 |
| fleon | v. st 2 | flee (flyhþ) | ATTESTED | BT #10921 |
| fleotan | v. st.2 | float | ATTESTED | BT #45206 |
| flitan | v. st1 | to contend, race | ATTESTED | BT #45242 |
| flocc | n. m. | group | ATTESTED | BT #10987 |
| flor | n. f./m. | floor | ATTESTED | BT #11007 |
| folgian | v. wk 2 | follow | ATTESTED | BT #11152 |
| forca | m. | fork | ATTESTED | BT #11239 |
| forceorfan | v. st.3 | cut short | ATTESTED | BT #11240 |
| foresceawung | f. | providence, foresight; (here) print preview | ATTESTED (word); sense COINED | BT #11355; sense C |
| forespræc | n. f. | preface, introduction | ATTESTED | BT #11376 |
| foreweard | adv. | to the front | ATTESTED | BT #11424 |
| forgitan | v. st. 5 | forget | ATTESTED | BT #11480 |
| forlætan | v. st 7 | leave, abandon; (here) Cancel | ATTESTED | BT #45795; forlætan |
| forma | adj. | first | ATTESTED | BT #11605 |
| forþ | adv. | forth, on | ATTESTED | BT #11801 |
| forðgewrit | n. | (here) progress record | COINED | forþ + gewrit |
| fot | m. | foot (pl. fet) | ATTESTED | BT #12072 |
| frætwe | n. f. pl. / v. wk2 | decoration / to adorn | ATTESTED | BT #12160 |
| frætwian | n. f. pl. / v. wk2 | decoration / to adorn | ATTESTED | BT #46282 |
| frætwung | f. | decoration | ATTESTED | BT #12162 |
| fremde | adj. | strange, stranger | ATTESTED | BT #12246 |
| fremman | v. wk 1 | do, perform; (here) apply | ATTESTED (word); sense COINED | BT #46375; sense C |
| Frencisc | adj. | French | ATTESTED | BT #46385 |
| freo | adj. | free | ATTESTED | BT #12271 |
| freond | m. | friend | ATTESTED | BT #12316 |
| fruma | n. m. weak | beginning; æt fruman 'at start' | ATTESTED | BT #46520 |
| frymð | f. | beginning | ATTESTED | BT #12580 |
| fulfremman | v. wk 1 | accomplish | ATTESTED | BT #12664 |
| full | adj. | full | ATTESTED | BT #12690 |
| fulneah | adv. | almost | ATTESTED | BT #12756 |
| fultum | m. | help | ATTESTED | BT #12780 |
| fultumian | v. w2 | support | ATTESTED | BT, spelling variant of fultomian #12777 |
| fylgan | v. weak 1 | follow; hwæt fylþ 'what follows' | ATTESTED | BT, spelling variant of fylgean #12841 |
| fyllan | v. wk 1 | fill | ATTESTED | BT #12851 |
| fyr | n. | fire | ATTESTED | BT #12877 |
| fyrbeorg | m. | (here) volcano | COINED | fyr 'fire' + beorg 'mountain' |
| fyrlen | n. | distance | ATTESTED | BT #12977 |
| gan | v. anom. | go (GA 'GO') | ATTESTED | BT #46934 |
| gastlic | adj. | ghostly, spooky | ATTESTED (word); sense COINED | BT #13337; 'ghostly, spiritual'; sense 'spooky' C |
| gea | interj. | yes | ATTESTED | BT #13355 |
| geac | m. | cuckoo | ATTESTED | BT #13356 |
| gear | n. | year | ATTESTED | BT #13470 |
| gearu | adj. | ready; preset | ATTESTED (word); sense COINED | BT #13520; sense C |
| gearwian | v. wk 2 | prepare | ATTESTED | BT #13534 |
| geat | n. | gate | ATTESTED | BT #13544 |
| gebindan | v. st 3 | bind | ATTESTED | BT #13679 |
| gebleod | adj. (part.) | coloured | ATTESTED | BT #13705 |
| gebringan | v. | bring | ATTESTED | BT #13772 |
| gebyrian | v. | to belong | ATTESTED | BT #13854 |
| gecynd | n. | nature, kind | ATTESTED | BT #13997 |
| gedeman | v. wk1 | to decide | ATTESTED | BT #14055 |
| gedwola | m. | error | ATTESTED | BT #14135 |
| geendian | v. w2 | finish, end | ATTESTED | BT #14228 |
| gefeg | n. | joining; connection | ATTESTED | BT #14304 |
| gehlyd | n. | noise | ATTESTED | BT #14724 |
| gehyran | v. weak 1 | hear | ATTESTED | BT #14839 |
| gelic | adj. | like, equal | ATTESTED | BT #14982 |
| Gelicwiðmetere | n. m. | Equal Comparitor (2012) | COINED | gelic + Wiðmetere |
| gelimpan | v. st3 | to happen | ATTESTED | BT #15010 |
| gelomlicnes | n. f. | frequency | ATTESTED | BT #48734 |
| gelyfan | v. wk 1 | believe (gelyfed) | ATTESTED | BT #15072 |
| gelytlian | v. wk 2 | make small (zoom out) | ATTESTED | BT #15089 |
| gemænsumung | n. f. | communication (network parts) | ATTESTED | BT #15125 |
| gemære | n. n. | boundary, limit | ATTESTED | BT #15129 |
| gemearc | n. | goal, limit | ATTESTED | BT #15169 |
| gemet | n. | measure | ATTESTED | BT #15217 |
| gemetgian | v. wk2 | to fit, moderate | ATTESTED | BT #15235 |
| gemunan | v. pret.-pres. | remember | ATTESTED | BT #15297 |
| gemynd | f./n. | memory | ATTESTED | BT #15306 |
| gemyndgian | v. wk2 | to remind | ATTESTED | BT #48971 |
| genoh | adv. | enough | ATTESTED | BT #15412 |
| geolo | adj. | grey / yellow | ATTESTED | BT #15482 |
| geond | prep. | throughout | ATTESTED | BT #15510 |
| georne | adv. | eagerly, closely | ATTESTED | BT #15577 |
| gereord | n. | language | ATTESTED | BT #15686 |
| gerestan | v. wk 1 | rest; (here) pause | ATTESTED | BT #15697 |
| gerihtan | v. wk1 | straighten; tune (harp) | ATTESTED | BT #15712 |
| gesælig | adj. | lucky, happy | ATTESTED | BT #15793 |
| gesamnung | n. f. | collection, pack | ATTESTED | BT #49477 |
| geseon | v. st 5 | see (geseo, geseonne) | ATTESTED | BT #15974 |
| gesetnes | f. | setting, institution; settings | ATTESTED (word); sense COINED | BT #15983; sense C |
| gesihþ | f. | view | ATTESTED | BT, spelling variant of ge-siht #16014 |
| gestillan | v. w1 | stop (trans.) | ATTESTED | BT #16172 |
| gestillend | m. nd | stopper (keyword) | COINED | gestillan + -end agent noun |
| geswican | v. st 1 | cease, stop | ATTESTED | BT #16275 |
| geswigian | v. wk2 | silence, mute | ATTESTED | BT #16281 |
| getæl | n. | number, tale; (here) index, total | ATTESTED | BT #16350 |
| getel | n. n. | count, total | ATTESTED | BT #16379 |
| getellan | v. wk 1 | count, reckon (mid geteald "counted in") | ATTESTED | BT #16386 |
| geþafian | v. w2 | endorse | ATTESTED | BT #16416; 'consent to' |
| geþanc | m. | idea | ATTESTED | BT #16420 |
| geþeode | n. | language | ATTESTED | BT #16448 |
| geþoht | n. m. | idea | ATTESTED | BT #16493 |
| geþwærlæcan | v. wk1 | to agree, match | ATTESTED | BT #16534 |
| getwisan | m. pl. | twins (Gemini) | ATTESTED | BT, spelling variant of ge-twisa #16661 |
| geweaxen | adj. | grown | ATTESTED | BT, spelling variant of ge-weaxan (participle) #16756 |
| geweorp | n. | throw | ATTESTED | BT #16787 |
| gewiht | n. | weight | ATTESTED | BT #16815 |
| gewiss | adj. | certain | ATTESTED | BT #16848 |
| gewissian | v. wk2 | to guide, determine | ATTESTED | BT #16851 |
| gewitan | v. st1 | to leave | ATTESTED | BT #50537 |
| gewrit | n. | writing, document; file | ATTESTED (word); sense COINED | BT #16905; sense C |
| gewritceosend | m. nd | file chooser | COINED | gewrit + ceosend 'chooser' |
| gewunelic | adj. | usual | ATTESTED | BT #16920 |
| gewunelice | adv. | normally | ATTESTED | BT #16921 |
| giet | adv. | yet (gyt, git) | ATTESTED | BT #17012 |
| gifan | v. st.5 | give | ATTESTED | BT #17017 |
| gleoman | m. | gleeman, minstrel | ATTESTED | BT #17222 |
| glidan | v. st.1 | slide | ATTESTED | BT #17235 |
| glof | n. f. | glove (Pointer's picture) | ATTESTED | BT #17260 |
| god | adj. | good (godne, selest) | ATTESTED | BT #17296 |
| græg | adj. | grey / yellow | ATTESTED | BT #17432 |
| grene | adj. | green | ATTESTED | BT #17490 |
| grund | m. | ground, background | ATTESTED | BT #17570 |
| gyman | v. wk1 (+gen.) | to heed | ATTESTED | BT #17734 |
| gyrd | f. | bar | ATTESTED | BT #17754; 'rod' |
| habban | v. weak 3 | have | ATTESTED | BT #17802 |
| hæft | n. n./m. | knob (of the Slider) | ATTESTED | BT #17853; 'haft, handle' |
| hæwen | adj. | blue | ATTESTED | BT #17996 |
| hana | m. | cock | ATTESTED | BT #18108 |
| hand | f. | hand | ATTESTED | BT #18110 |
| handslege | m. | handclap | COINED | hand + slege |
| hangian | v. wk2 | hang | ATTESTED | BT #18185 |
| hara | m. | hare | ATTESTED | BT #18188 |
| hatan | v. st 7 | be called | ATTESTED | BT #18214 |
| heafod | n. | head | ATTESTED | BT #18245 |
| heafodwendel | n. m. | master switch | COINED | heafod + wendel |
| heah | adj. | high, tall | ATTESTED | BT #18311 |
| heahþu | n. f. | height | ATTESTED | BT #18383 |
| Heald and læd ut | phrase | Save to Download (menu, web) | COINED | label in the engine strings (ang.rs) |
| healdan | v. st 7 | keep; save | ATTESTED (word); sense COINED | BT #18398; sense C |
| healf | f. | side | ATTESTED | BT #51971 |
| heap | n. m. | set (biliþheap = picture set) | ATTESTED | BT #18466; biliþheap C: biliþ + heap |
| hearpe | n. f. wk | harp | ATTESTED | BT #18524 |
| hefig | adj. | heavy | ATTESTED | BT #18588 |
| hefignes | f. | heaviness, gravity | ATTESTED | BT #18594 |
| hefignescofa | m. | Gravity Chamber | COINED | hefignes + cofa 'chamber' |
| Heofonwæge | f./n. | space scale (title) | COINED | heofon + wæge 'weight, balance'; title calque |
| heorte | f. | heart | ATTESTED | BT #52352 |
| heortslege | n. m. | heartbeat | COINED | heorte + slege 'beat' |
| hider | adv. | hither | ATTESTED | BT #18977 |
| hiw | n. | form, appearance; (here) format, phase | ATTESTED | BT #19127 |
| hladan | v. st 6 | load | ATTESTED | BT #52634 |
| hlæhter | m. | laughter | ATTESTED | BT, spelling variant of hleahtor #19195 |
| hleahtor | m. | laughter | ATTESTED | BT #19195 |
| hleapan | v. st.7 | leap, snap (wire to knot) | ATTESTED | BT #52685 |
| hlenca | m. | link (of a chain) | ATTESTED (word); sense COINED | BT #19214; sense C |
| hlot | n. | lot | ATTESTED | BT #19292 |
| hlotrimwyrhta | m. | Random Number Generator | COINED | hlot 'lot' + rim + wyrhta 'maker' |
| hlotword | n. | random word | COINED | hlot 'lot' + word |
| hlowan | v. st7 | to low, bellow | ATTESTED | BT #19299 |
| hlud | adj. | loud | ATTESTED | BT #19301 |
| hlutor | adj. | clear, pure (note) | ATTESTED | BT #52801 |
| hlyn | n. m. | hum, sound | ATTESTED | BT #19320 |
| hlynnan | v. wk1 | sound, resound | ATTESTED | BT #19323 |
| hlystan | v. wk1 (+dat./gen.) | to listen | ATTESTED | BT #19332 |
| hlystend | n. m. nd | microphone | ATTESTED (word); sense COINED | BT #19333; 'hearer'; sense C |
| hord | n. | storage | ATTESTED | BT #19504 |
| hordbred | n. | clipboard | COINED | hord 'store, treasure' + bred 'board' |
| hrædbebod | n. | shortcut | COINED | hræd 'quick' + bebod |
| hrædnes | n. f. | speed | ATTESTED | BT #19606 |
| hraþe | adv. (comp. hraþor) | quickly | ATTESTED | BT #19649 |
| hream | n. m. | shout | ATTESTED | BT #19656 |
| hreman | v. w1 | shout | ATTESTED | BT #53137 |
| hrinan | v. st.1 | touch (hrinende sceawbred = touch screen) | ATTESTED | BT #19775 |
| hrine | m. | tap | ATTESTED | BT #19778; 'touch' |
| hring | n. m. | ring, circle | ATTESTED | BT #19781 |
| hringan | v. wk 1 | to ring | ATTESTED | BT #19782 |
| hrinsceawbred | n. | touch screen | COINED | hrine 'touch' + sceawbred |
| hryman | v. wk 1 | cry out (hrymst) | ATTESTED | BT #19878 |
| hund | m. | dog | ATTESTED | BT #19917 |
| huru | adv. | at least | ATTESTED | BT #19994 |
| hus | n. | house | ATTESTED | BT #19996 |
| husfleoge | f. | housefly | COINED | hus + fleoge (both attested) |
| hwæþer | pron./conj. | which of two; whether | ATTESTED | BT #53472 |
| hwamm | n. m. | corner | ATTESTED | BT #20080 |
| hweol | n. n. | wheel, dial | ATTESTED | BT, spelling variant of hweogol #53532 |
| hwil | f. | while, time (þa hwile þe) | ATTESTED | BT #20152 |
| hwistlung | n. f. | whistling | ATTESTED | BT #20178 |
| hwit | adj. | white (hwite) | ATTESTED | BT #20179 |
| hwyrfan | v. wk 1 | turn; (here) revert | ATTESTED | BT #20225 |
| hwyrfel | m. | circuit; Solar System (Sunnan hwyrfel) | ATTESTED (word); sense COINED | BT #20227; sense C |
| hydan | v. weak 1 | hide | ATTESTED | BT #20239 |
| hygecræft | m. | mental power; (here) ESP cards | ATTESTED (word); sense COINED | BT #20256; sense C |
| hyran | v. wk 1 | hear (hyrþ) | ATTESTED | BT #20338 |
| hyrne | f. | corner | ATTESTED | BT #20363 |
| idel | adj. | empty | ATTESTED | BT #20428 |
| ilca | pron./adj. weak | same | ATTESTED | BT #20463 |
| ingang | m. | entrance; input | ATTESTED (word); sense COINED | BT #20575; sense C |
| inlædan | v. wk 1 | lead in; (here) import | ATTESTED | BT #20616 |
| innung | f. | contents | ATTESTED | BT #53971 |
| intinga | n. m. weak | topic (keyword for contents) | ATTESTED | BT #20697 |
| isen | adj. | of iron | ATTESTED | BT #20806 |
| isenmann | n. m. | robot | COINED | isen + mann ('robot tune' = isenmannes leoþ) |
| kilogram | n. n. indecl. | kilogram | COINED | loan, as in the main slice |
| kilometer | n. m. | kilometre | COINED | loan as meter; 'on kilometrum on tide' = km/h |
| lædan | v. wk 1 | lead | ATTESTED | BT #20929 |
| læppa | m. weak | flap, lappet; folder tab | ATTESTED | BT #20975 |
| læs | adv. | less | ATTESTED | BT #20990 |
| læssa | adj. comp./sup. | less / least; 'min' | ATTESTED | BT #20995 |
| læst | adj. comp./sup. | less / least; 'min' | ATTESTED | BT #20996 |
| læstan | v. wk1 | last | ATTESTED | BT #21000 |
| læt | adj. | late, slow (lator, lætran) | ATTESTED | BT #21007 |
| lætan | v. st 7 | let (læt, lætaþ) | ATTESTED | BT #21009 |
| laf | f. | remainder (to lafe 'left') | ATTESTED | BT #21034 |
| lang | adj. | long (lange, langum) | ATTESTED | BT #21145 |
| lar | n. f. | instructions | ATTESTED | BT #21175 |
| leaf | n. | leaf (of a book); page | ATTESTED | BT #21246 |
| leas | adj. | false | ATTESTED | BT #21279 |
| lecgan | v. wk 1 | lay | ATTESTED | BT #21326 |
| leng | adv. | longer | ATTESTED | BT #21380 |
| lengþ | f. | length | ATTESTED | BT #21389 |
| lengu | f. | length | ATTESTED | BT #21390 |
| leo | m. | lion (Leo) | ATTESTED | BT #21392 |
| leoht | n. | light | ATTESTED | BT #21442 |
| leohtfæt | n. | lamp; Light Bulb | ATTESTED | BT #21454 |
| leohtplega | n. m. wk | light show | COINED | leoht + plega |
| leohtwendel | m. | Light Switch | COINED | leoht + wendel |
| leornere | n. m. | learner | ATTESTED | BT #21480 |
| leornian | v. w2 | learn | ATTESTED | BT #21483 |
| leoþ | n. n. | song, tune | ATTESTED | BT #21492 |
| licgan | v. st 5 | lie | ATTESTED | BT #21566 |
| lician | v. wk 2 | please (licige) | ATTESTED | BT #21574 |
| liget | m./n. | lightning (liget- compounds 'electric') | ATTESTED (word); sense COINED | BT #21661; sense C |
| ligliðere | m. | Cannon | COINED | lig 'flame' + liðere 'sling' |
| lihtan | v. wk1 | shine, light up | ATTESTED | BT #54666 |
| line | f. | line | ATTESTED | BT #21725 |
| lið | n. | joint | ATTESTED | BT #21758 |
| liðere | m. | sling | ATTESTED | BT #21774 |
| loc | n. n. | lock | ATTESTED | BT #21800 |
| Loca on | phrase | Look in (file dialog) | ATTESTED (word); sense COINED | BT #24432 (on); imperative of locian |
| lyfan | v. wk 1 | allow (lyfþ) | ATTESTED | BT #21926 |
| lyfnes | f. | licence | ATTESTED | BT #21931; 'permission' |
| lyft | n. f./m. | air | ATTESTED | BT #21932 |
| lyftscip | n. | (here) airship | COINED | lyft 'air' + scip |
| lyhtan | v. wk1 | to light up, shine | ATTESTED | BT #21963 |
| lyre | m. | loss | ATTESTED | BT #21968 |
| lytel | adj. | little | ATTESTED | BT #21980 |
| lytlian | v. weak 2 | make smaller; button 'Shrink' | ATTESTED | BT #21999 |
| mæden | n. | maiden (Virgo) | ATTESTED | BT #22025 |
| mæl | n. | scale (keyword) | ATTESTED | BT #22137; 'measure' |
| mæst | adj. comp./sup. | more / most; 'max' | ATTESTED | BT #22227 |
| magan | pret.-pres. | can, may | ATTESTED | BT #55059 |
| manig | adj. | many (manige, manegum) | ATTESTED | BT #22338 |
| manigfealdere | m. | Multiplier | COINED | manigfealdian 'multiply' + -ere |
| manigfealdian | v. wk2 | to multiply | ATTESTED | BT #55102 |
| mann | m. | man, person | ATTESTED | BT #22348 |
| mara | adj. comp./sup. | more / most; 'max' | ATTESTED | BT #22406 |
| mare | adj./adv. | more | ATTESTED | BT #22406 |
| mearc | f. | mark | ATTESTED | BT #22481 |
| mearcian | v. wk 2 | mark | ATTESTED | BT #22490 |
| medeme | adj. | moderate, middling | ATTESTED | BT #22532 |
| mengan | v. wk1 | to mix | ATTESTED | BT #22613 |
| mengung | f. | mixing | ATTESTED | BT #22614 |
| metan | v. st 5 | measure | ATTESTED | BT #22707 |
| meter | n. m. | metre | ATTESTED (word); sense COINED | BT #22730; loan (Lat. metrum); pl. metras, dat. metrum, as in the main slice |
| metrisc | adj. | metric | COINED | metrum + -isc |
| micel | adj. | big | ATTESTED | BT #22770 |
| micelian | v. weak 2 | enlarge; button 'Zoom in' | ATTESTED | BT #22774 |
| micelnes | f. | size | ATTESTED | BT #22778 |
| micle | adv. | much | ATTESTED | BT #22787 |
| middæg | m. | midday (ÆM/ÆFM 'ær/æfter middæge') | ATTESTED | BT #22790 |
| middel | n. m. | middle; average | ATTESTED (word); sense COINED | BT #22801; sense C |
| midniht | n. f. | midnight | ATTESTED | BT #22839 |
| midrim | n. | (here) average | COINED | mid 'middle' + rim |
| minute | f. weak | minute | COINED | loan from Latin minuta (no OE word for the minute of time) |
| misfaran | v. st 6 | go wrong | ATTESTED | BT #22949 |
| mislic | adj. | various | ATTESTED | BT #55505 |
| mod | n. | mind | ATTESTED | BT #23026 |
| mona | m. | moon | ATTESTED | BT #23104 |
| motan | v. pret.-pres. | may, must (mot, mote) | ATTESTED | BT #23193 |
| mu | interj. | (elephant) rumble | COINED | onomatopoeia, mirrors the en/sv sound word |
| mus | f. | mouse | ATTESTED (word); sense COINED | BT #23255; sense C |
| muscnæp | m. | Mouse Button | COINED | mus + cnæp |
| musfyrlenmetend | m. nd | Mouse Distance Measurer | COINED | mus + fyrlen + metend |
| na | adv. | not (NA 'NOT') | ATTESTED | BT #23359 |
| næfre | adv. | never | ATTESTED | BT #23377 |
| naht | n. n. | nothing, zero; eft to nahte 'back to zero = auto reset' | ATTESTED | BT #23415; phrase C |
| nama | m. | name | ATTESTED | BT #23424 |
| namleas | adj. | nameless, untitled | COINED | nama + -leas |
| nan | pron./adj. | none, no | ATTESTED | BT #23433 |
| neah | adv./adj. | near (near, nyhsta) | ATTESTED | BT #23467 |
| near | adv. comp. | nearer, closer | ATTESTED | BT #23505 |
| nemnan | v. wk 1 | name | ATTESTED | BT #23547 |
| nese | interj. | no | ATTESTED | BT #23598 |
| nett | n. | net; the Internet | ATTESTED (word); sense COINED | BT #23614; sense C |
| netthlenca | m. weak | web link | COINED | nett + hlenca |
| nettsceawere | m. | web browser | COINED | terms' nett + sceawere 'viewer' |
| nigon | num. | nine | ATTESTED | BT #23706 |
| nihthiw | n. n. | night look | COINED | niht + hiw 'appearance' |
| niman | v. st. 4 | to take | ATTESTED | BT #23757 |
| niþemest | adj. sup. | bottom | ATTESTED | BT #23780 |
| niþera | adj. comp. | lower | ATTESTED | BT #23782 |
| niþerhlad | n. | download | COINED | niþer 'down' + hlad 'load'; for terms' 'of nette hladan' |
| Hlad searu of nette... | phrase | Download a Widget... (menu, web) | COINED | label in the engine strings (ang.rs) |
| niwe | adj. | new | ATTESTED | BT #23832 |
| nudæges | adj. | today's | COINED | nu + dæges, after nu to dæg |
| nyþer | adv. | down | ATTESTED | BT, spelling variant of niþer #23781 |
| ofdune | adv. | down (hold a key down) | ATTESTED | BT #23993 |
| oferdælas | m. pl. | Super Parts | COINED | ofer 'over' + dæl |
| oferwrit | n. | title (keyword) | ATTESTED | BT #24288; 'superscription' |
| oft | adv. | often | ATTESTED | BT #24375 |
| onælan | v. wk 1 | kindle (onælan) | ATTESTED | BT #24435 |
| onemn | prep./adv. | beside | ATTESTED | BT, spelling variant of on-efn #24522 |
| onfangend | m. nd | receiver | ATTESTED | BT #56497 |
| onfon | v. st 7 | receive | ATTESTED | BT #24545 |
| ongean | prep./adv. | against, back | ATTESTED | BT, spelling variant of on-geagn #24560 |
| onginn | n. n. | start, trigger | ATTESTED | BT, spelling variant of on-gin #24584 |
| onginnan | v. st 3 | begin | ATTESTED | BT #24585 |
| onlihtan | v. wk 1 | to light up, illuminate | ATTESTED | BT #24664 |
| onsendan | v. wk 1 | send forth; picture word ONSEND (SEND) | ATTESTED | BT #24733 |
| onstyrian | v. wk1 | move, stir | ATTESTED | BT #24772 |
| ontendan | v. wk 1 | kindle | ATTESTED | BT #24787 |
| ontendere | m. | Dynamite Plunger (igniter) | COINED | ontendan 'kindle' + -ere |
| open | adj. | open (source) | ATTESTED | BT #24874 |
| Opena searwes hlencan | phrase | Open Widget Link (menu) | COINED | label in the engine strings (ang.rs) |
| openian | v. wk 2 | open | ATTESTED | BT #24877 |
| oþer | adj./pron. | other, second (oþerne, oþrum, oþre) | ATTESTED | BT #56822 |
| oþþe | conj. | or (OÐÞE gate) | ATTESTED | BT #25083 |
| pening | m. | penny | ATTESTED | BT #25160 |
| peninghlot | n. | Coin Toss | COINED | pening + hlot 'lot' |
| pinn | n. m. | pin (cursor) | ATTESTED | BT #25219 |
| pipe | n. f. weak | pipe (border of pipes) | ATTESTED | BT #56901 |
| plega | m. | play, game | ATTESTED | BT #25268 |
| plegan | v. wk | play | ATTESTED | BT #25269 |
| plegere | n. m. | player | ATTESTED | BT #25270 |
| plegian | v. wk2 | to play (sound, game) | ATTESTED | BT #25272 |
| prica | m. | point, dot; (here) pixel | ATTESTED (word); sense COINED | BT #25351; sense C |
| Pricas ana | phrase | Dots only (label) | COINED | prica + ana |
| pund | n. m. / n. | foot / pound | ATTESTED | BT #25390 |
| raceteah | n. f. | chain | ATTESTED | BT #25434 |
| ræd | n. m. | advice, tip | ATTESTED | BT #25462 |
| rædan | v. st 7 | read | ATTESTED | BT #57053 |
| rædels | m. | riddle; puzzle | ATTESTED | BT #25475 |
| rædelsgewrit | n. | (here) puzzle file | COINED | rædels + gewrit |
| ræw | f. | row | ATTESTED | BT #25552 |
| ramm | m. | ram (Aries) | ATTESTED | BT #25564 |
| rand | m. | border, rim | ATTESTED | BT #25570 |
| read | adj. | red | ATTESTED | BT #25591 |
| riht | adj. | right, correct | ATTESTED | BT #25807 |
| rim | n. | number | ATTESTED | BT #25879 |
| riman | v. wk 1 | count | ATTESTED | BT #25881 |
| rimbred | n. n. | calculator | COINED | rim + bred (BT rimere 'computer' avoided: Counter part) |
| rimcæga | f. pl. | Numeric Keypad | COINED | rim + cæg |
| rimcægbred | n. | number pad | COINED | rim + terms' cægbred |
| rimcræft | m. | arithmetic (Rimcræftas 'Math Functions') | ATTESTED | BT #25883 |
| rimdægmæl | n. | Digital Clock | COINED | rim + dægmæl 'sundial' |
| rimere | m. | Counter | ATTESTED | BT #25887; rimere 'reckoner' |
| rimgemæru | n. n. pl. | number range | COINED | rim 'number' + gemæru 'bounds' |
| rimloca | n. m. wk | code lock | COINED | rim + loca 'lock' |
| rimsearu | n. | computer | COINED | rim 'number' + searu |
| rimstæf | m. | digit | COINED | rim + stæf |
| rimung | n. f. | count(down) | COINED | riman (BT #25881) + -ung |
| rum | n. | space, room; (here) volume | ATTESTED | BT #26015, #57405 |
| ryne | m. | run, course | ATTESTED | BT #26075 |
| rynenama | m. weak | channel name | COINED | ryne + nama |
| samsweg | m. | (here) chord | COINED | sam- 'together' + sweg |
| sceara | f. (pl.) | shears | ATTESTED | BT #26593 |
| scearp | adj. | sharp; 'sensitive' | ATTESTED | BT #26607 |
| sceawbred | n. | screen | COINED | sceawian 'look' + bred 'board' |
| sceawere | m. | watcher, viewer | ATTESTED | BT #26644 |
| sceawian | v. wk 2 | look, check | ATTESTED | BT #26645 |
| sceort | adj. | short | ATTESTED | BT #26716 |
| sceotan | v. st2 | to shoot, fire | ATTESTED | BT #26720 |
| scinan | v. st 1 | shine | ATTESTED | BT #26813 |
| scinlic | adj. | ghostly | ATTESTED | BT #26830 |
| scort | adj. | short | ATTESTED | BT #26980 |
| scot | n. n. | shot, shooting | ATTESTED | BT #26986 |
| scotlead | n. | (here) bullet | COINED | scot 'shot' + lead 'lead' |
| scotswiftnes | n. f. | muzzle velocity | COINED | scot 'shot' + swiftnes 'speed' |
| scufan | v. st. 2 | push, shove | ATTESTED | BT #27072 |
| sculan | v. pret.-pres. | shall, must (sceal, scyle, sculon) | ATTESTED | BT #27073 |
| Scyldtosca | m. weak | tortoise | COINED | scyld 'shield' + tosca 'frog/toad'; shell-creature calque (cf. Sw. sköldpadda); no OE word for tortoise found |
| scytta | m. | archer (Sagittarius) | ATTESTED | BT #27184 |
| searolic | adj. | ingenious, clever | ATTESTED | BT, spelling variant of searu-líc #27277 |
| searu | n. wa-stem | device, contrivance; widget | ATTESTED | BT #27264 |
| searuplega | m. weak | invention toy | COINED | searu + plega |
| secan | v. wk 1 | seek, find | ATTESTED | BT #27299 |
| secgan | v. wk 3 | say (segþ, secgþ, gesæd) | ATTESTED | BT #27305 |
| sellan | v. wk 1 | give (sylþ, syleþ, sele) | ATTESTED | BT #27410 |
| sendan | v. wk1 | send | ATTESTED | BT #27430 |
| sendend | m. nd | sender | COINED | sendan + -end |
| seofon | num. | seven | ATTESTED | BT #27456 |
| settan | v. wk 1 | set | ATTESTED | BT #27563 |
| sid | f. weak | side; sidan lengu 'side length' | ATTESTED | BT #27617 |
| side | n. f. weak | side | ATTESTED | BT #27617 |
| sige | m. | victory | ATTESTED | BT #27665 |
| sigesceawere | m. | Win / Lose Checker | COINED | sige + sceawere |
| singallice | adv. | continually | ATTESTED | BT #27807 |
| singan | v. st.3 | sing | ATTESTED | BT #27810 |
| sinus, cosinus, tangens | n. | sine, cosine, tangent | COINED | Latin terms as loans |
| sið | n. m. | journey, trip; time (ælce siþe) | ATTESTED | BT #27864 |
| siþþan | conj. | after, once | ATTESTED | BT #27885 |
| sittan | v. st 5 | sit (sittaþ, sit) | ATTESTED | BT #27890 |
| six | num. | six | ATTESTED | BT #27895 |
| slæpan | v. st 7 | sleep (slæpanne) | ATTESTED | BT #27933 |
| slaw | adj. | slow | ATTESTED | BT #27969 |
| slean | v. st. 6 | strike; heart: slihþ 'beats' | ATTESTED | BT #27976 |
| slege | m. | stroke, beat; tick | ATTESTED (word); sense COINED | BT #27986; sense C |
| slidere | m. | Slider | COINED | slidan (BT #28001) + -ere |
| slitan | v. st 1 | slit, tear (slit) | ATTESTED | BT #28033 |
| smæl | adj. | narrow, small (smalan) | ATTESTED | BT #28073 |
| smeagan | v. wk | to consider, explore | ATTESTED | BT #28085 |
| smeagendlic | adj. | contemplative; (here) for debugging | ATTESTED (word); sense COINED | BT #28087; sense C |
| smeagung | f. | inquiry; (here) debugging | ATTESTED (word); sense COINED | BT #28088; sense C |
| sona | adv. | soon, at once | ATTESTED | BT #28308 |
| soð | adj./n. | true; truth | ATTESTED | BT #28341, #28340 |
| soðlice | adv. | truly | ATTESTED | BT #28359 |
| spaca | n. m. weak | spoke; 'radius' | ATTESTED (word); sense COINED | BT #28371; sense C |
| spell | n. n. / f. wk | story / line | ATTESTED | BT #28445 |
| spowan | v. st 7 | succeed | ATTESTED | BT #28542 |
| spræcbelg | n. m. | speech balloon | COINED | spræc 'speech' + belg 'bag, bulge' |
| spræccræftgewrit | n. | chat program | COINED | spræc 'speech' + cræftgewrit |
| sprecan | v. st. 5 | speak; here 'communicate' | ATTESTED | BT #28567 |
| springan | v. st.3 | spring back | ATTESTED | BT #58408 |
| stæf | m. | letter; digit | ATTESTED | BT #28621 |
| stæger | n. f. | staircase | ATTESTED | BT #28642 |
| stæpe | n. m. | degree (of temperature, angle) | ATTESTED | BT #28663; 'step, degree' |
| stæpmælum | adv. | step by step | ATTESTED | BT #28665 |
| stæppan | v. st.6 | step | ATTESTED | BT #28667 |
| stæprim | n. | (here) step count | COINED | stæpe 'step' + rim |
| stafhiw | n. | font | COINED | stæf + hiw 'form' |
| standan | v. st 6 | stand (STAND 'STOP') | ATTESTED | BT #28736 |
| stede | n. m. | place, position | ATTESTED | BT #28830 |
| stefn | f. | voice | ATTESTED | BT #28845 |
| stefnforca | m. | Tuning Fork | COINED | stefn + forca 'fork' |
| steorbox | n. m. | Control Box | COINED | steor 'steering' + box (A 'box'); check vs main's UI name |
| stigan | v. st.1 | go up | ATTESTED | BT #28966 |
| stillan | v. wk 1 | still, stop | ATTESTED | BT #28993 |
| stille | adj./adv. | still | ATTESTED | BT #28996 |
| stow | n. f. | place | ATTESTED | BT #29086 |
| strælcæg | f. | arrow key | COINED | stræl 'arrow' + cæg |
| strang | adj. (comp. strengra) | strong | ATTESTED | BT #29107 |
| streng | n. m. | string | ATTESTED | BT #58635 |
| stric | n. m. | line, stroke (graph line) | ATTESTED | BT #29174 |
| strica | m. | stroke, line | ATTESTED | BT #29175 |
| stricwrit | n. | (here) graph | COINED | strica 'stroke' + writ |
| stricwritere | m. | Strip Chart | COINED | stricwrit + -ere |
| style | n. | steel | ATTESTED | BT #29244 |
| stypel | m. | tower | ATTESTED | BT #29255 |
| styran | v. wk 1 | steer, control; (here) activate | ATTESTED | BT #29258 |
| styrian | v. wk1 | move | ATTESTED | BT #29265 |
| styrung | n. f. | moving | ATTESTED | BT #29280 |
| sunne | f. | sun | ATTESTED | BT #29396 |
| sweg | m. | sound | ATTESTED | BT #29611 |
| swegbred | n. n. | sound card | COINED | sweg + bred, like weorcbred/cægbred |
| swegbregdere | m. | Sound Transformer | COINED | sweg + bregdan 'change' + -ere |
| swegbyme | f. | Speaker (trumpet) | COINED | sweg + byme 'trumpet' |
| swegfeng | n. m. | microphone | COINED | sweg + feng 'grasp, taking': thing that catches sound |
| sweggewrit | n. | sound file | COINED | sweg + gewrit |
| swegnimend | m. nd | microphone | COINED | sweg + nimend 'taker' |
| Swegplegere | n. m. | Tape Player (1003 only) | COINED | sweg + plegere; no part name in terms.md for the Tape Player |
| swegwendel | m. | Sound Switch | COINED | sweg + wendel |
| swegwritere | m. | Recorder | COINED | sweg + writere 'writer' |
| sweng | n. m. | swing, blow | ATTESTED | BT #29663 |
| swengtid | n. f. | period of a swing | COINED | sweng 'swing' + tid 'time' |
| swift | adj. | swift | ATTESTED | BT #29785 |
| swiftlice | adv. | fast | ATTESTED | BT #29787 |
| swiftnes | f. | speed | ATTESTED | BT #29788 |
| swige | adj. | silent | ATTESTED | BT #29794 |
| swigian | v. wk 2 | to be silent | ATTESTED | BT #29797 |
| swiþe | adv. (comp. swiþor) | strongly, more | ATTESTED | BT #29853 |
| swiðra | adj. | right (hand) | ATTESTED | BT #29874 |
| sylf | pron./adj. | self (sylfum, sylfne) | ATTESTED | BT #29972 |
| sylfgangende | adj. | (here) self-running | COINED | sylf + gangende |
| sylfwilles | adv. | voluntarily; (here) automatic | ATTESTED (word); sense COINED | BT, spelling variant of self-willes #27406 |
| symle | adv. | always | ATTESTED | BT #30018 |
| synderlic | adj. | special | ATTESTED | BT #30033 |
| tacen | n. n. | signal, sign | ATTESTED | BT, spelling variant of tácn #30108 |
| tacn | n. | sign | ATTESTED | BT #30108 |
| tacnian | v. wk2 | to mean, signify | ATTESTED | BT #30112 |
| tacnung | f. | sign, signification; (here) reference | ATTESTED (word); sense COINED | BT #30113; sense C |
| tæcnend | m. nd | index finger, pointer | ATTESTED | BT #30122 |
| tæfl | f./n. | tablet | ATTESTED (word); sense COINED | BT #30125; 'board'; sense C |
| tægl | m. | tail | ATTESTED | BT #30133 |
| talu | f. | tale, account; list | ATTESTED | BT #30197 |
| tellan | v. wk 1 | count, tell (telþ, tellaþ) | ATTESTED | BT #59030 |
| tengan | v. wk1 | to join, chain | ATTESTED (word); sense COINED | BT #30331 |
| teohfeld | m. | Drag Bar | COINED | teon + feld |
| teon | v. st 2 | draw, pull; drag | ATTESTED | BT #30345 |
| teosol | n. m. | die, cube; 'cube volume' | ATTESTED (word); sense COINED | BT #30373; sense C |
| teoþa dæl | phr. | decimal (place) | ATTESTED (word); sense COINED | BT #30377, #7370; 'tenth part'; rim mid teoþan dælum = number with decimals |
| þanc | m. | thanks; credits | ATTESTED | BT #31517 |
| þencan | v. wk 1 | think (þenc) | ATTESTED | BT #31654 |
| þeotan | v. st 2 | howl (þyt) | ATTESTED | BT #31772 |
| þicce | adj. | thick (þiccra) | ATTESTED | BT #31820 |
| þicnes | f. | thickness; (here) density | ATTESTED | BT #31830 |
| þider | adv. | thither | ATTESTED | BT #31833 |
| þing | n. | thing | ATTESTED | BT #31866 |
| þoðer | m. | ball | ATTESTED | BT #31966 |
| þridda | num. | third | ATTESTED | BT #32049 |
| þrowend | m. nd | scorpion (Scorpio) | ATTESTED | BT #32143 |
| þry | num. | three (þreo, þrim) | ATTESTED | BT #32157 |
| þrycc | m. | pressure | COINED | from þryccan (BT #32160) |
| þryccan | v. w1 | print | ATTESTED (word); sense COINED | BT #32160; 'press'; sense C |
| þrycing | f. | (here) printing | COINED | þryccan 'press' + -ing |
| þurfan | v. pret.-pres. | need | ATTESTED | BT #32251 |
| þusend | num. | thousand | ATTESTED | BT #32337 |
| þyddan | v. wk 1 | push, thrust | ATTESTED | BT #32392 |
| tid | f. | time, hour | ATTESTED | BT #30411 |
| tidgemet | n. | Stopwatch | COINED | tid + gemet 'measure' |
| tidline | f. | timeline | COINED | tid + line |
| Tidmæl | n. | Time scale (label) | COINED | tid + mæl 'measure'; mæl A |
| tidmearc | n. f. | time limit | COINED | tid + mearc |
| tidslege | m. | Metronome | COINED | tid + slege |
| tima | m. | time | ATTESTED | BT #30503 |
| timbrian | v. wk2 | build | ATTESTED | BT #30513 |
| timbrung | n. f. | building, construction | ATTESTED | BT #30514; heading 'Timbrunge ræd:' = Construction Tip |
| timpana | n. m. weak | drum, tabret | ATTESTED | BT #30522 |
| tobrecan | v. st4 | to break | ATTESTED | BT #30607 |
| tocnawan | v. st7 | to tell apart | ATTESTED | BT #30627 |
| tocuman | v. st 4 | arrive (tocymþ) | COINED | to + cuman; cf. to-cyme (BT #30636) "a coming" |
| todælan | v. wk1 | divide, split | ATTESTED | BT #30638 |
| togædere | adv. | together | ATTESTED | BT #30682 |
| tol | n. | tool | ATTESTED | BT #30742 |
| tolbred | n. n. | toolbar | COINED | tol + bred |
| tolysan | v. w1 | take apart | ATTESTED | BT #30767 |
| toscead | n. | distinction, separation; Splitter | ATTESTED (word); sense COINED | BT #30829; sense C |
| tosomne | adv. | together | ATTESTED | BT #30860 |
| tostencan | v. w1 | spread out | ATTESTED | BT #30868 |
| tredan | v. st 5 | tread | ATTESTED | BT #30977 |
| tun | n. m. / m. | farmer / farmstead | ATTESTED | BT #31127; ceorles tun = farmyard |
| tungol | n. | star, planet | ATTESTED | BT #31142 |
| twa | num. | two | ATTESTED | BT #31185 |
| twegen | num. | two | ATTESTED | BT #31196 |
| twifeald | num. | two | ATTESTED | BT #31254 |
| twifealde | adv. | in binary | COINED | regular -e adverb of twifeald (BT has twifealdlice 'doubly'); shorter form for line length |
| twig | n. | fork | ATTESTED (word); sense COINED | BT #31269; 'branch'; sense C |
| twisla | n. m. wk | fork (of ways) | ATTESTED | BT #31326; wegtwisla 'railway switch' = weg + twisla, C compound |
| twiwa | adv. | twice | ATTESTED | BT #31342 |
| tyn | num. | ten | ATTESTED | BT #31403 |
| ufan | adv. | on top | ATTESTED | BT #32464 |
| ufemest | adj. | upper / top / topmost | ATTESTED | BT #32468 |
| ufera | adj. | upper / top / topmost | ATTESTED | BT #32471 |
| ufeweard | adj. | upper / top / topmost | ATTESTED | BT #32473 |
| unaræd | adj. | (here) unsolved | COINED | un- + aræd 'solved, read' |
| uncuþ | adj. | unknown | ATTESTED | BT #32727 |
| underbæc | adv. | backwards; 'reverse' | ATTESTED | BT #32766 |
| underfon | v. st.7 | receive, get | ATTESTED | BT #32794 |
| undon | v. anom. | undo | ATTESTED | BT #32880 |
| uneaþe | adv. | barely | ATTESTED | BT #32890 |
| ungelic | adj. | unlike, not equal | ATTESTED | BT #33137 |
| ungemetgod | adj. (pp.) | unlimited | ATTESTED (word); sense COINED | BT #33178; 'immoderate'; sense C |
| ungerædd | adj. | unread | COINED | un- + gerædd, pp. of rædan (BT un-gerǽd #33209 means 'stupid', hence the new spelling) |
| unrot | adj. | sad | ATTESTED | BT #33664 |
| uteweard | adj. | outward, external | ATTESTED | BT #34124 |
| utgang | m. | exit; output | ATTESTED (word); sense COINED | BT #34130; sense C |
| utgifan | v. st5 | to release, publish | COINED | ut + gifan (BT #17017), for "release" |
| uðwita | m. | philosopher, scholar | ATTESTED | BT #34141 |
| uðwitigung | n. f. | science, philosophy | ATTESTED | BT #34143 |
| wac | adj. | weak (wacre) | ATTESTED | BT #34180 |
| wæge | f. | balance, scales (Libra) | ATTESTED | BT #34260 |
| wæter | n. | water | ATTESTED | BT #34482 |
| wætergyte | m. | (here) Aquarius | ATTESTED (word); sense COINED | BT #34515; sense C |
| wagian | v. w2 | swing | ATTESTED | BT #34579 |
| wagiend | m. nd | Pendulum | COINED | wagian 'wag, swing' + -end |
| wagung | f. | swing | ATTESTED (word); sense COINED | BT #34583; 'shaking'; sense C |
| wana | m. | lack; minus (wana-tacen) | ATTESTED | BT #34625 |
| wana-tacen | n. n. | minus sign | COINED | wana 'lack' + tacen |
| wanere | m. | Subtractor | COINED | wanian 'lessen' + -ere |
| wanian | v. wk 2 | lessen | ATTESTED | BT #34667 |
| warnian | v. wk 2 | warn (warnianne) | ATTESTED | BT #34703 |
| warnung | f. | warning | ATTESTED | BT #34704 |
| warnungleoht | n. n. | warning light | COINED | warnung + leoht |
| wealdan | v. st.7 | control | ATTESTED | BT #34752 |
| weard | f. | watch, guard | ATTESTED | BT #34829 |
| weardian | v. wk 2 | watch, guard | ATTESTED | BT #34836 |
| weardtalu | f. | Watch List | COINED | weard + talu |
| weaxan | v. | to wax / to wane | ATTESTED | BT #34889 |
| weg | m. | way, path | ATTESTED | BT #34964 |
| wel | adv. | well | ATTESTED | BT #34988 |
| wen | f. | likelihood | ATTESTED | BT #35062 |
| wena | n. m. wk | guess | ATTESTED | BT #35063 |
| wenan | v. wk1 | guess | ATTESTED | BT #35064 |
| wendan | v. wk 1 | turn, change | ATTESTED | BT #35069 |
| wendel | m. | (here) switch | COINED | wendan 'turn' + -el |
| wendere | m. | (here) Switcher | ATTESTED (word); sense COINED | BT #35081; wendan + -ere |
| wending | f. | turning; (here) change | ATTESTED | BT #35082 |
| weninga | adv. | perhaps | ATTESTED | BT #35087 |
| wenunga | adv. | perhaps | ATTESTED | BT #35097 |
| weorc | n. | work | ATTESTED | BT #35136 |
| weorcbred | n. | worksheet | COINED | weorc 'work' + bred 'board' |
| weorchus | n. n. | workshop | ATTESTED | BT #35144 |
| weorpan | v. st 3 | throw | ATTESTED | BT #35296 |
| weorþan | v. st.3 | become, turn (ON) | ATTESTED | BT #35305 |
| werod | n. | band, troop, choir | ATTESTED | BT #35404 |
| wesan | v. anom. | be (eart, wæs, wære) | ATTESTED | BT #35422 |
| westenmus | f. | (here) desert mouse | COINED | westen 'desert' + mus |
| wiglere | m. | soothsayer (Fortune teller) | ATTESTED | BT #35672 |
| wilcumærende | n. n. | welcome message | COINED | wilcuma + ærende |
| wilcume | interj. | welcome | ATTESTED | BT #35722 |
| willan | v. anom. | will, want | ATTESTED | BT #35772 |
| winestra | adj. (comp.) | left (hand side) | ATTESTED | BT #35895; used as winstran (weak dat.) |
| wir | m. | wire | ATTESTED | BT #35983 |
| wis | f. | manner, way | ATTESTED | BT #36031 |
| wissian | v. w2 | guide, steer | ATTESTED | BT #36063 |
| witan | v. pret.-pres. | know (wite, witanne) | ATTESTED | BT #36091 |
| Wiþerdæg | m. | Opposite Day | COINED | wiþer- 'against, contrary' (as in wiþerweard) + dæg; calque of the English title |
| wiðerweard | adj. | opposite | ATTESTED | BT #36192 |
| wiðmetan | v. st 5 | compare | ATTESTED | BT #36245 |
| wiðmetere | m. | Comparer | COINED | wiðmetan 'compare' + -ere |
| wiðmeting | n. f. | comparison | ATTESTED | BT #36251 |
| wlitig | adj. | beautiful | ATTESTED | BT #36363 |
| wod | adj. | mad | ATTESTED | BT #36378 |
| woh | adj./n. | wrong | ATTESTED | BT #36410, #36409 |
| wordgewrit | n. | (here) text file | COINED | word + gewrit |
| writ | n. | a writing; Label | ATTESTED | BT #36659 |
| writan | v. st 1 | write | ATTESTED | BT #36660 |
| wrixlan | v. wk 1 | change, exchange | ATTESTED | BT #36681 |
| wuf | interj. | woof | COINED | onomatopoeia |
| wulf | m. | wolf | ATTESTED | BT #36812 |
| wundorlic | adj. | wonderful, strange | ATTESTED | BT #36860 |
| wynstra | adj. | left / right | ATTESTED | BT #36938 |
| wynstre | adj. | left | ATTESTED | BT, spelling variant of wynstra #36938, winestra #35895 |
| wynsum | adj. | pleasant, fun | ATTESTED | BT #36939 |
| wyrcan | v. wk 1 | make | ATTESTED | BT #36947 |
| wyrhta | m. | maker | ATTESTED | BT #36972 |
| wyrttruma | m. | root (square root) | ATTESTED | BT #37042 |
| yfel | adj. | bad | ATTESTED | BT #37058 |
| ylca | adj./pron. | same (ylce, ilce, ylcan) | ATTESTED | BT, spelling variant of ilca #20463 |
| ylp | n. m. | elephant | ATTESTED | BT #37092 |
| ylpend | m. | elephant | ATTESTED | BT #37095, #9285 |
| ymbhwyrft | m. | outline | ATTESTED (word); sense COINED | BT #37161; 'circle'; sense C |
| yrnan | v. st 3 | run | ATTESTED | BT, spelling variant of irnan #20786 |
| yð | f. | wave | ATTESTED | BT #37278 |
| yðsceawere | m. | (here) wave viewer, oscilloscope | COINED | yð + sceawere |
