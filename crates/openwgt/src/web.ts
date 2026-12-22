// The browser build's storage and start form (docs/web.md), for
// src/web.rs (build.rs compiles it to web.js beside it). The files are
// kept in one IndexedDB database:
//
// - "cd": the game's CD image the player picked, as the Blob the file
//   input gave (key "image": { blob, name, size }). IndexedDB keeps
//   Blobs without reading them into memory, in every browser and on the
//   page's own thread.
// - "files": the port's own files, the widgets the player saves
//   (*.WGT), WIDGET.INI and settings.ini, by their path below the
//   storage's mount point, as Uint8Arrays.
//
// and three small marks beside it: localStorage "openwgt-lang", the
// packs' language picked last; localStorage "openwgt-no-cd", that the
// player chose to play without the CD; sessionStorage "openwgt-change-cd",
// that the next start shows the form (Settings ▸ Change CD...).
//
// Nothing is fetched or sent anywhere: the files come from the player.

const DB = "openwgt";
let opened: Promise<IDBDatabase> | null = null;

// The database's two object stores.
type StoreName = "cd" | "files";

// The stored CD image ("cd", key "image").
interface StoredCd {
  blob: Blob;
  name: string;
  size: number;
}

function db(): Promise<IDBDatabase> {
  if (!opened) {
    opened = new Promise((resolve, reject) => {
      const req = indexedDB.open(DB, 1);
      req.onupgradeneeded = () => {
        req.result.createObjectStore("cd");
        req.result.createObjectStore("files");
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }
  return opened;
}

function request<T>(req: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function store(name: StoreName, mode: IDBTransactionMode): Promise<IDBObjectStore> {
  return (await db()).transaction(name, mode).objectStore(name);
}

function done(tx: IDBTransaction): Promise<void> {
  return new Promise<void>((resolve, reject) => {
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
    tx.onabort = () => reject(tx.error);
  });
}

// The changes to "files", one after the other in the order the game
// made them.
let queue: Promise<void> = Promise.resolve();

function change(f: (s: IDBObjectStore) => void): void {
  queue = queue
    .then(async () => {
      const s = await store("files", "readwrite");
      f(s);
      await done(s.transaction);
    })
    .catch((e) => console.error("storage:", e));
}

export function putFile(path: string, data: Uint8Array): void {
  // `data` is a view of the module's memory: copy it now.
  const copy = new Uint8Array(data);
  change((s) => s.put(copy, path));
}

export function deleteFile(path: string): void {
  change((s) => s.delete(path));
}

export async function storedFiles(): Promise<[string, Uint8Array][]> {
  await queue;
  const s = await store("files", "readonly");
  // (putFile stores Uint8Arrays only)
  const [keys, values] = await Promise.all([request(s.getAllKeys()), request(s.getAll() as IDBRequest<Uint8Array[]>)]);
  return keys.map((k, i): [string, Uint8Array] => [String(k), new Uint8Array(values[i])]);
}

export async function readBlob(blob: Blob, start: number, end: number): Promise<Uint8Array> {
  return new Uint8Array(await blob.slice(start, end).arrayBuffer());
}

export async function forgetCd(): Promise<void> {
  const s = await store("cd", "readwrite");
  s.delete("image");
  await done(s.transaction);
}

function size(n: number): string {
  return (n / (1024 * 1024)).toFixed(0) + " MB";
}

// The session's mark that the next start shows the form even with an
// image stored (Settings > Change CD...).
const CHANGE = "openwgt-change-cd";

// The mark that the player chose to play without the CD (Settings ▸ Play
// without the CD, or the start form's link), kept until a CD is started.
const NO_CD = "openwgt-no-cd";

// The language picked last: the start form's list or Settings ▸ Language.
const LANG = "openwgt-lang";

function storage<T>(f: () => T): T | null {
  try {
    return f();
  } catch (e) {
    console.error("storage:", e);
    return null;
  }
}

// The page's query without `open` and `lang=`: the player's other
// options, which the reloads here keep, as they keep the widget link.
function options(): string {
  return location.search.replace(/[?&](open|lang=[^&]*)(?=&|$)/g, "").replace(/^&/, "?");
}

// The page's query to play without the CD, in `lang` if given, the
// player's other options kept.
function withoutCd(lang: string | null): string {
  const q = options();
  return `${q && q !== "?" ? q + "&open" : "?open"}${lang ? `&lang=${lang}` : ""}`;
}

// A visit after playing without the CD goes on without it, in the
// language it names, else the one picked last: the address gets `open`
// and `lang=` before the game reads it.
if (storage(() => localStorage.getItem(NO_CD)) !== null && !/[?&]open(&|$)/.test(location.search)) {
  const asked = /[?&]lang=([^&]*)/.exec(location.search);
  const lang = asked ? asked[1] : storage(() => localStorage.getItem(LANG));
  history.replaceState(null, "", `${withoutCd(lang)}${location.hash}`);
}

// The start form's words in the port's languages, for a browser in one.
// French puts a no-break space ( ) before ":".
// A form's words by the id of the element that shows each.
type Words = Record<string, string>;
const SV: Words = {
  "t-cd": "Spelets skivavbildning (.iso)",
  "t-kept": "Sparad sedan förra gången:",
  "t-kept2": ". Välj en annan för att byta.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (Mac/PC-skivan), den svenska utgåvan " +
    "Uppfinnarverkstan eller den franska, Eurêka, le Laboratoire du savant fou. Avbildningen sparas " +
    "i den här webbläsaren och skickas ingenstans, precis som uppfinningarna du sparar. Uppfinningar " +
    "som dras till spelet öppnas, och Arkiv ▸ Spara för nedladdning och Ladda ner en uppfinning ger " +
    "dig dem igen. Arkiv ▸ Kopiera länk till uppfinningen gör en länk som öppnar uppfinningen för " +
    "alla som har skivan.",
  "play-open": "Spela utan skivan",
  start: "Starta",
  "t-open-note": "Utan skivan använder spelet OpenWGT:s egna bilder, ljud, texter och pussel, på",
  "t-cd-lang": "Med skivan talar det skivans språk.",
  "t-enhanced": "Förbättringar",
  "t-enhanced-note":
    "Några ändringar som gör spelet lättare att använda än originalet: lådan visar en hel flik på en " +
    "gång, och fönstren flyttas hela när de dras. Kryssa ur rutan för att få allt precis som i " +
    "originalet; Alternativ ▸ Inställningar slår också på och av det senare.",
};
const FR: Words = {
  "t-cd": "L'image du CD du jeu (.iso)",
  "t-kept": "Gardée depuis la dernière fois :",
  "t-kept2": ". Choisis-en une autre pour la remplacer.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (le CD Mac/PC), sa version suédoise, " +
    "Uppfinnarverkstan, ou sa version française, Eurêka, le Laboratoire du savant fou. L'image " +
    "reste dans ce navigateur et n'est envoyée nulle part, tout comme les Eurêkas que tu " +
    "enregistres. Les Eurêkas glissés sur le jeu s'ouvrent, et Fichier ▸ Enregistrer pour " +
    "téléchargement et Télécharger un Eurêka te les rendent. Fichier ▸ Copier le lien vers " +
    "l'Eurêka crée un lien qui ouvre l'Eurêka pour tous ceux qui ont le CD.",
  "play-open": "Jouer sans le CD",
  start: "Démarrer",
  "t-open-note": "Sans le CD, le jeu utilise les images, sons, textes et problèmes d'OpenWGT, en",
  "t-cd-lang": "Avec le CD, il parle la langue du CD.",
  "t-enhanced": "Améliorations",
  "t-enhanced-note":
    "Quelques changements qui rendent le jeu plus facile à utiliser que l'original : la fenêtre à " +
    "outils montre un dossier entier d'un coup, et les fenêtres se déplacent en entier quand tu les " +
    "fais glisser. Décoche la case pour que tout soit exactement comme dans l'original ; " +
    "Options ▸ Paramètres le change aussi plus tard.",
};
const DE: Words = {
  "t-cd": "Das CD-Abbild des Spiels (.iso)",
  "t-kept": "Gespeichert seit dem letzten Mal:",
  "t-kept2": ". Wähle ein anderes, um es zu ersetzen.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (die Mac/PC-CD), die schwedische Ausgabe " +
    "Uppfinnarverkstan oder die französische, Eurêka, le Laboratoire du savant fou. Das Abbild bleibt " +
    "in diesem Browser und wird nirgendwohin geschickt, genau wie die Erfindungen, die du speicherst. " +
    "Erfindungen, die du auf das Spiel ziehst, werden geöffnet, und Datei ▸ Zum Herunterladen speichern " +
    "und Erfindung herunterladen geben sie dir wieder. Datei ▸ Link zur Erfindung kopieren macht einen " +
    "Link, der die Erfindung für alle öffnet, die die CD haben.",
  "play-open": "Ohne CD spielen",
  start: "Starten",
  "t-open-note": "Ohne CD nimmt das Spiel die eigenen Bilder, Töne, Texte und Rätsel von OpenWGT, auf",
  "t-cd-lang": "Mit der CD spricht es die Sprache der CD.",
  "t-enhanced": "Verbesserungen",
  "t-enhanced-note":
    "Ein paar Änderungen, die das Spiel leichter bedienbar machen als das Original: Der Baukasten " +
    "zeigt einen ganzen Reiter auf einmal, und Fenster werden beim Ziehen ganz verschoben. Nimm den " +
    "Haken heraus, damit alles genau wie im Original ist; Optionen ▸ Einstellungen schaltet das " +
    "auch später ein und aus.",
};

const IS: Words = {
  "t-cd": "Diskmynd leiksins (.iso)",
  "t-kept": "Geymd frá síðasta skipti:",
  "t-kept2": ". Veldu aðra til að skipta henni út.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (Mac/PC-diskurinn), sænska útgáfan " +
    "Uppfinnarverkstan eða sú franska, Eurêka, le Laboratoire du savant fou. Diskmyndin er geymd " +
    "í þessum vafra og er ekki send neitt, rétt eins og uppfinningarnar sem þú vistar. Uppfinningar " +
    "sem þú dregur á leikinn opnast, og Skrá ▸ Vista til niðurhals og Sækja uppfinningu gefa þér " +
    "þær aftur. Skrá ▸ Afrita tengil á uppfinninguna býr til tengil sem opnar uppfinninguna fyrir " +
    "alla sem eiga diskinn.",
  "play-open": "Spila án disksins",
  start: "Byrja",
  "t-open-note": "Án disksins notar leikurinn eigin myndir, hljóð, texta og þrautir OpenWGT, á tungumálinu",
  "t-cd-lang": "Með diskinum talar hann tungumál disksins.",
  "t-enhanced": "Endurbætur",
  "t-enhanced-note":
    "Nokkrar breytingar sem gera leikinn þægilegri í notkun en upprunalega útgáfan: verkfærakassinn " +
    "sýnir heilan flipa í einu, og gluggar færast í heilu lagi þegar þeir eru dregnir. Taktu hakið " +
    "úr reitnum til að hafa allt nákvæmlega eins og í upprunalegu útgáfunni; Valkostir ▸ Stillingar " +
    "kveikir og slekkur líka á því seinna.",
};

const DA: Words = {
  "t-cd": "Spillets cd-billede (.iso)",
  "t-kept": "Gemt fra sidst:",
  "t-kept2": ". Vælg et andet for at skifte det ud.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (Mac/pc-cd'en), den svenske udgave " +
    "Uppfinnarverkstan eller den franske, Eurêka, le Laboratoire du savant fou. Billedet bliver " +
    "i denne browser og bliver ikke sendt nogen steder hen, præcis som de opfindelser, du gemmer. " +
    "Opfindelser, du trækker hen på spillet, bliver åbnet, og Filer ▸ Gem til hentning og Hent en " +
    "opfindelse giver dig dem tilbage. Filer ▸ Kopiér link til opfindelsen laver et link, der åbner " +
    "opfindelsen for alle, der har cd'en.",
  "play-open": "Spil uden cd'en",
  start: "Start",
  "t-open-note": "Uden cd'en bruger spillet OpenWGT's egne billeder, lyde, tekster og gåder, på",
  "t-cd-lang": "Med cd'en taler det cd'ens sprog.",
  "t-enhanced": "Forbedringer",
  "t-enhanced-note":
    "Et par ændringer, der gør spillet lettere at bruge end originalen: Byggekassen viser en hel " +
    "fane ad gangen, og vinduer bliver trukket hele. Fjern fluebenet, så alt er præcis som i " +
    "originalen; Valg ▸ Indstillinger slår det også til og fra senere.",
};

const NB: Words = {
  "t-cd": "Spillets CD-bilde (.iso)",
  "t-kept": "Lagret siden sist:",
  "t-kept2": ". Velg et annet for å bytte det ut.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (Mac/PC-CD-en), den svenske utgaven " +
    "Uppfinnarverkstan eller den franske, Eurêka, le Laboratoire du savant fou. CD-bildet blir " +
    "i denne nettleseren og sendes ingen steder, akkurat som oppfinnelsene du lagrer. Oppfinnelser " +
    "du drar inn i spillet, åpnes, og Fil ▸ Lagre for nedlasting og Last ned en oppfinnelse gir " +
    "deg dem tilbake. Fil ▸ Kopier lenke til oppfinnelsen lager en lenke som åpner oppfinnelsen " +
    "for alle som har CD-en.",
  "play-open": "Spill uten CD-en",
  start: "Start",
  "t-open-note": "Uten CD-en bruker spillet OpenWGTs egne bilder, lyder, tekster og oppgaver, på",
  "t-cd-lang": "Med CD-en snakker det CD-ens språk.",
  "t-enhanced": "Forbedringer",
  "t-enhanced-note":
    "Noen endringer som gjør spillet lettere å bruke enn originalen: verktøykassen viser en hel fane " +
    "om gangen, og vinduer flyttes i sin helhet når du drar dem. Fjern haken for å få alt akkurat " +
    "som i originalen; Alternativer ▸ Innstillinger slår det av og på senere også.",
};

const NL: Words = {
  "t-cd": "De schijfkopie van het spel (.iso)",
  "t-kept": "Opgeslagen sinds de vorige keer:",
  "t-kept2": ". Kies een andere om die te vervangen.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (de Mac/pc-cd), de Zweedse uitgave " +
    "Uppfinnarverkstan of de Franse, Eurêka, le Laboratoire du savant fou. De schijfkopie blijft " +
    "in deze browser en wordt nergens heen gestuurd, net als de uitvindingen die je opslaat. " +
    "Uitvindingen die je op het spel sleept, gaan open, en Bestand ▸ Opslaan om te downloaden " +
    "en Een uitvinding downloaden geven ze je terug. Bestand ▸ Link naar uitvinding kopiëren maakt een " +
    "link die de uitvinding opent voor iedereen die de cd heeft.",
  "play-open": "Spelen zonder de cd",
  start: "Starten",
  "t-open-note": "Zonder de cd gebruikt het spel de eigen plaatjes, geluiden, teksten en puzzels van OpenWGT, in",
  "t-cd-lang": "Met de cd spreekt het de taal van de cd.",
  "t-enhanced": "Verbeteringen",
  "t-enhanced-note":
    "Een paar veranderingen die het spel makkelijker maken dan het origineel: de onderdelenbak " +
    "toont een hele map tegelijk, en vensters worden in hun geheel versleept. Haal het vinkje weg " +
    "om alles precies zo te hebben als in het origineel; met Opties ▸ Instellingen zet je het " +
    "ook later aan of uit.",
};

const NON: Words = {
  "t-cd": "Skífumynd leiksins (.iso)",
  "t-kept": "Geymd síðan síðast:",
  "t-kept2": ". Vel aðra at setja í hennar stað.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (Mac/PC-skífan), ina sænsku gerð hennar " +
    "Uppfinnarverkstan eða ina valsku, Eurêka, le Laboratoire du savant fou. Myndin helzk í þessum " +
    "vafra ok er hvergi send, sem smíðir þær er þú geymir. Smíðir er þú dregr á leikinn eru opnaðar, " +
    "ok Skrá ▸ Geym til at sækja ok Sæk smíð gefa þér þær aptr. Skrá ▸ Rita eptir hlekk smíðar " +
    "gerir hlekk er opnar smíðina hverjum er skífuna á.",
  "play-open": "Leika án skífu",
  start: "Byrja",
  "t-open-note": "Án skífu tekr leikrinn myndir OpenWGT sjálfs, hljóð, letr ok gátur, á",
  "t-cd-lang": "Með skífunni mælir hann á tungu skífunnar.",
  "t-enhanced": "Bætr",
  "t-enhanced-note":
    "Nökkurar breytingar er gera leikinn hægra at nota en inn forna: hlutakistan sýnir heilt hólf " +
    "í senn, ok gluggar færask allir er þeir eru dregnir. Tak merkit af, svá at allt sé sem í inum " +
    "forna; Kostir ▸ Skipan kveikir þat ok slekkr ok síðar.",
};

const ANG: Words = {
  "t-cd": "Þæs searuplegan disces anlicnes (.iso)",
  "t-kept": "Gehealden fram þam æftemestan siþe:",
  "t-kept2": ". Ceos oþre on hire stede.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (se Mac/PC-disc), his Sweona fadung " +
    "Uppfinnarverkstan oþþe his Frencisce, Eurêka, le Laboratoire du savant fou. Seo anlicnes wunaþ " +
    "on þissum nettsceawere and ne bið nahwider sended, swa swa þa searu þe þu healdest. Searu þe " +
    "þu on þone plegan tihst beoþ geopenod, and Gewrit ▸ Heald and læd ut and Hlad searu of nette " +
    "syllaþ hi þe eft. Gewrit ▸ Awrit hlencan to searwe macaþ hlencan þe þæt searu openaþ eallum " +
    "þe þone disc habbaþ.",
  "play-open": "Plega butan disce",
  start: "Ongin",
  "t-open-note": "Butan disce brycþ se plega OpenWGTes agenra biliþa, swega, worda and rædelsa, on",
  "t-cd-lang": "Mid disce sprecþ he þæs disces geþeode.",
  "t-enhanced": "Eacan",
  "t-enhanced-note":
    "Sume wendinga þe þone plegan eaþran to brucenne doþ þonne se ealda wæs: seo cyst ætywþ eall " +
    "an fæc ætgædere, and eagþyrl faraþ eall, þonne þu hi tihst. Do þæt mearc aweg, and eall bið " +
    "eallunga swa se ealda; Cyras ▸ Gesetnessa wendeþ þæt eac æfter on and of.",
};

const GOH: Words = {
  "t-cd": "Tes spíles scîbûn bílde (.iso)",
  "t-kept": "Pehálten fóne démo júngesten mâle:",
  "t-kept2": ". Chíus éin ánderez, íz ze wéhselônne.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (tíu Mac/PC-scîba), tíu swêdisca ûzgába " +
    "Uppfinnarverkstan álde díu frénkisca, Eurêka, le Laboratoire du savant fou. Táz bílde blîbet in " +
    "dísemo nézzescóuwâre únde ne gât níener ûz, sámo sô dîe giziuga, tîe dû behaltest. Kiziuga, " +
    "tîe dû ûf táz spíl zíehest, wérdent íntân, únde Scríft ▸ Pehált ze hólônne únde Kiziug hólôn " +
    "gébent sie dír wíder. Scríft ▸ Scrîb kiziuges pánt ába máchôt éin bánt, táz tén giziug " +
    "íntûot állên, tîe dîa scîbûn hábent.",
  "play-open": "Spílo âne scîbûn",
  start: "Pegín",
  "t-open-note": "Âne scîbûn nímet táz spíl OpenWGTes éigeniu bílde, scélle, wórt únde râtiscûn, in",
  "t-cd-lang": "Mit téro scîbûn sprichet íz tîa sprâcha déro scîbûn.",
  "t-enhanced": "Pézzerunga",
  "t-enhanced-note":
    "Ételiche wéhsela, tîe dáz spíl lîhtera ze brûchenne máchônt tánne dáz álta: tér téilchásto " +
    "zéigôt éin gánz fáh ze éinemo mâle, únde fénster fárent kánz, sô man sie zíehet. Ním dáz " +
    "zéichen ába, táz állez éigenlîcho sî sô in démo álten; Wála ▸ Kesézzeda wéhselôt íz óuh sîd.",
};

const GMH: Words = {
  "t-cd": "Des spiles schîbe als ein brief (.iso)",
  "t-kept": "Behalten sît dem jungesten mâle:",
  "t-kept2": ". Kius einen andern an sîne stat.",
  "t-note":
    "Widget Workshop: A Mad Scientist's Laboratory (die PC/Mac-schîbe), ir swëdische ûzgâbe " +
    "Uppfinnarverkstan oder ir franzeise, Eurêka, le Laboratoire du savant fou. Der brief blîbet " +
    "in disem netzeschouwære unde wirt niender hin gesant, als die vünde, die dû behaltest. Vünde, " +
    "die dû ûf daz spil ziuhest, tuont sich ûf, unde Brief ▸ Behalt ze abeladen unde Hol einen vunt " +
    "hër abe gëbent si dir wider. Brief ▸ Schrîp daz vuntbant abe machet ein bant, daz den vunt " +
    "allen den ûf tuot, die die schîbe hânt.",
  "play-open": "Spil âne die schîbe",
  start: "Hebe an",
  "t-open-note": "Âne die schîbe nimet daz spil OpenWGT eigeniu bilde, schal, wort unde rætsel, in",
  "t-cd-lang": "Mit der schîben sprichet ez der schîben sprâche.",
  "t-enhanced": "Bezzerunge",
  "t-enhanced-note":
    "Ëtelîche wandel, die daz spil lîhter ze nützen machent dan daz alte: der schrîn zeiget ein " +
    "ganzez vach ze mâle, unde vënster ziuhet man ganz. Nim daz zeichen ûz dem vëlde, sô ist allez " +
    "rëhte als in dem alten; Wal ▸ Ordenunge kêret ez ouch sît an unde ûz.",
};

// The start form's words by language code (English is the page's own).
const WORDS: Partial<Record<string, Words>> = {
  sv: SV,
  fr: FR,
  de: DE,
  is: IS,
  da: DA,
  nb: NB,
  nl: NL,
  non: NON,
  ang: ANG,
  goh: GOH,
  gmh: GMH,
};

// The page's own words outside the form, in every language.
// The languages the page has its own words in.
type Lang = "en" | "sv" | "fr" | "de" | "is" | "da" | "nb" | "nl" | "non" | "ang" | "goh" | "gmh";
const TURN: Record<Lang, string> = {
  en: "Turn the phone sideways for a bigger workshop.",
  sv: "Vänd telefonen på sidan för en större verkstad.",
  fr: "Tourne le téléphone sur le côté pour un atelier plus grand.",
  de: "Drehe das Handy quer für eine größere Werkstatt.",
  is: "Snúðu símanum á hliðina fyrir stærra verkstæði.",
  da: "Vend telefonen på siden for et større værksted.",
  nb: "Snu telefonen på siden for et større verksted.",
  nl: "Draai je telefoon een kwartslag voor een grotere werkplaats.",
  non: "Snú símanum á hlið, þá verðr smiðjan meiri.",
  ang: "Wend þin handsearu on þa side for maran weorchuse.",
  goh: "Chêre dînen hántréchenâri úbertwérh úmbe éina mêra wérchstát.",
  gmh: "Kêre den spiegel twërhes, sô wirt diu wërcstat grœzer.",
};
const LANGUAGE: Record<Lang, string> = {
  en: "Language",
  sv: "Språk",
  fr: "Langue",
  de: "Sprache",
  is: "Tungumál",
  da: "Sprog",
  nb: "Språk",
  nl: "Taal",
  non: "Tunga",
  ang: "Geþeode",
  goh: "Sprâcha",
  gmh: "Sprâche",
};

function isLang(code: string): code is Lang {
  return Object.hasOwn(TURN, code);
}

// The page's element `id` if it's a `type` (an <input>, a <select>...),
// else null.
function element<T extends HTMLElement>(id: string, type: { new (): T; prototype: T }): T | null {
  const el = document.getElementById(id);
  return el instanceof type ? el : null;
}

// The page's element `id`, which the start form has: a `type`.
function need<T extends HTMLElement>(id: string, type: { new (): T; prototype: T }): T {
  const el = element(id, type);
  if (!el) throw new Error(`the page has no #${id}`);
  return el;
}

// Puts the page in the language `code`: its `lang` (which the touch
// screen's text box follows, platform::web) and the words outside the
// form. The form's language first, the game's once it starts.
export function pageLanguage(code: string): void {
  if (!isLang(code)) return;
  document.documentElement.lang = code;
  const turn = document.getElementById("turn");
  if (turn) turn.textContent = TURN[code];
  const lang = document.getElementById("lang");
  if (lang) lang.setAttribute("aria-label", LANGUAGE[code]);
}

// The form in the browser's language, and its language list, which
// "Play without the CD" follows (`?open&lang=`): the one picked last
// time, else the browser's.
function formLanguage(): void {
  // The language tag's first part ("de" of "de-AT"); Norwegian ("no",
  // "nn") reads Bokmål's words.
  const primary = (navigator.language || "").toLowerCase().split("-")[0];
  const browser = ({ no: "nb", nn: "nb" } as Record<string, string>)[primary] || primary;
  const words = WORDS[browser];
  if (words) {
    for (const [id, text] of Object.entries(words)) {
      const el = document.getElementById(id);
      if (el) el.textContent = text;
    }
  }
  pageLanguage(words ? browser : "en");
  const lang = element("lang", HTMLSelectElement);
  const open = element("play-open", HTMLAnchorElement);
  if (!lang || !open) return;
  const picked = storage(() => localStorage.getItem(LANG));
  lang.value = picked || (words ? browser : "en");
  open.onclick = () => storage(() => localStorage.setItem(NO_CD, "1"));
  const follow = () => {
    // The page's own options and widget link stay, the language changed.
    open.href = `${withoutCd(lang.value)}${location.hash}`;
    storage(() => localStorage.setItem(LANG, lang.value));
  };
  lang.onchange = follow;
  follow();
}

// The game switched to the language `code` without the CD (Settings ▸
// Language), with no reload: it's kept for the start form's list and
// later visits, the address becomes `?open&lang=code` (the query's other
// options and the hash, a widget link, kept) so that a reload or a
// bookmark plays in it, and the page's own words follow.
export function changeLang(code: string): void {
  storage(() => localStorage.setItem(LANG, code));
  history.replaceState(history.state, "", `${withoutCd(code)}${location.hash}`);
  pageLanguage(code);
}

// Settings ▸ Play without the CD: the page again without it, and so on
// later visits until a CD is started; the stored image is kept.
export function playWithoutCd(): void {
  storage(() => localStorage.setItem(NO_CD, "1"));
  location.search = withoutCd(storage(() => localStorage.getItem(LANG)));
}

// Reloads the page into the start form, the stored image kept: Start
// without picking another goes on with it. The player's options and the
// widget link stay; playing without the CD doesn't.
export function changeCd(): void {
  storage(() => sessionStorage.setItem(CHANGE, "1"));
  storage(() => localStorage.removeItem(NO_CD));
  location.search = options();
}

// Resolves to the CD image: the stored one at once, else (or after
// changeCd) once the player presses Start in the start form (#setup)
// with one. A newly picked image is stored first. `error` says why the
// last one didn't do. The form's Enhancements box starts as `enhanced`
// and calls `onEnhanced` with each change, at once: Play without the CD
// leaves the page. The game's sound starts with the first click or
// key either way (platform::audio::resume).
export async function chooseCd(
  error: string,
  enhanced: boolean,
  onEnhanced: (enhanced: boolean) => void,
): Promise<Blob> {
  formLanguage();
  let stored: StoredCd | undefined;
  try {
    stored = await request((await store("cd", "readonly")).get("image") as IDBRequest<StoredCd | undefined>);
  } catch (e) {
    console.error("storage:", e);
  }
  let change = false;
  try {
    change = sessionStorage.getItem(CHANGE) !== null;
    sessionStorage.removeItem(CHANGE);
  } catch (e) {
    console.error("storage:", e);
  }
  if (stored && !change && !error) return stored.blob;
  const setup = need("setup", HTMLElement);
  const enhancedBox = need("enhanced", HTMLInputElement);
  const setupError = need("setup-error", HTMLElement);
  const start = need("start", HTMLButtonElement);
  setup.hidden = false;
  enhancedBox.checked = enhanced;
  enhancedBox.onchange = () => onEnhanced(enhancedBox.checked);
  setupError.textContent = error || "";
  setupError.hidden = !error;
  need("cd-stored", HTMLElement).hidden = !stored;
  if (stored) need("cd-name", HTMLElement).textContent = `${stored.name} (${size(stored.size)})`;
  const cd = need("cd-file", HTMLInputElement);
  cd.value = "";
  const update = () => (start.disabled = !(stored || cd.files?.length));
  cd.onchange = update;
  update();
  start.focus();
  return new Promise<Blob>((resolve) => {
    start.onclick = async () => {
      const file = cd.files?.[0];
      const blob = file ?? stored?.blob;
      // (Start is disabled without one)
      if (!blob) return;
      start.disabled = true;
      storage(() => localStorage.removeItem(NO_CD));
      const note: string[] = [];
      if (file) {
        try {
          const s = await store("cd", "readwrite");
          const image: StoredCd = { blob: file, name: file.name, size: file.size };
          s.put(image, "image");
          await done(s.transaction);
        } catch (e) {
          console.error("storage:", e);
          note.push("The browser didn't keep the CD image; it asks again next time.");
        }
      }
      // Asks the browser not to clear the storage when space runs low.
      if (navigator.storage && navigator.storage.persist) navigator.storage.persist().catch(() => {});
      for (const n of note) console.warn(n);
      setup.hidden = true;
      resolve(blob);
    };
  });
}
