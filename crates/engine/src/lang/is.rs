//! The Icelandic of the port's own words, in the terms of the Icelandic
//! OpenWDATA (tools/opendata/is/GLOSSARY.md): an uppfinning, the
//! klippiborð, vista. The game says "þú"; commands are infinitives.

/// The Icelandic of the port's own words.
#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Já",
        "&No" => "&Nei",
        "&Retry" => "&Reyna aftur",
        "Cancel" => "Hætta við",
        // The common file dialogs.
        "Load widget" => "Opna uppfinningu",
        "Save Widget as" => "Vista uppfinninguna sem",
        "Download widget" => "Sækja uppfinningu",
        "Import from self-running widget" => "Flytja inn sjálfstæða uppfinningu",
        "Save Into Stand Alone Widget" => "Vista sem sjálfstæða uppfinningu",
        "Import from Wave format file" => "Flytja inn hljóðskrá (Wave)",
        "Saved widgets (*.wgt)" => "Vistaðar uppfinningar (*.wgt)",
        "Self running widgets (*.exe)" => "Sjálfstæðar uppfinningar (*.exe)",
        "Wave files (*.wav)" => "Hljóðskrár (*.wav)",
        "Save &in:" => "Vista &í:",
        "Look &in:" => "Leita &í:",
        "File &name:" => "Skráar&nafn:",
        "Save as &type:" => "Vista sem &gerð:",
        "Files of &type:" => "Skráa&gerð:",
        "&Save" => "&Vista",
        "&Open" => "&Opna",
        "Widget Workshop CD" => "Widget Workshop-diskurinn",
        "untitled.wgt" => "nafnlaus.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Hjálparskráin finnst ekki\nHún á að vera í sömu möppu og Widget Workshop og heita WIDGET.HLP"
        }
        "&Contents" => "&Efnisyfirlit",
        "&Index" => "&Atriðaskrá",
        "I&ndex" => "Atriðas&krá",
        "&Back" => "&Til baka",
        "&Print" => "&Prenta",
        "Windows Help" => "Windows-hjálp",
        "Help Topics: {}" => "Hjálparefni: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Skrifaðu fyrstu stafina í orðinu sem þú leitar að."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Smelltu á atriðið sem þú vilt sjá og svo á Sýna."
        }
        "&Display" => "&Sýna",
        // The port's Settings window.
        "Settings" => "Stillingar",
        "UI scale" => "Stærð",
        "&Automatic (the display's)" => "&Sjálfvirkt (skjásins)",
        "&Enhancements" => "&Endurbætur",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "Verkfærakassinn sýnir heilan flipa í einu; gluggar dragast í heilu lagi."
        }
        "&Full screen" => "&Fylla skjáinn",
        "&Change CD..." => "Skipta um &disk...",
        "Play &without the CD" => "S&pila án disksins",
        "&Language:" => "&Tungumál:",
        "Language: the CD's ({})" => "Tungumál: disksins ({})",
        "{} (experimental)" => "{} (tilraun)",
        "Close" => "Loka",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Vista &til niðurhals",
        "&Download a Widget..." => "Sækja &uppfinningu...",
        "Open Widget &Link\tCtrl+V" => "Opna uppfinningartengi&l\tCtrl+V",
        "Copy Lin&k to Widget" => "A&frita tengil á uppfinninguna",
        "&Settings..." => "&Stillingar...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "&Kembitól",
        "&Debug" => "&Kemba",
        "&Pause\tF6" => "&Hlé\tF6",
        "&Step 1 Tick\tF7" => "&Eitt tif áfram\tF7",
        "Step 1 S&econd" => "Ein &sekúnda áfram",
        "&Normal Speed" => "&Venjulegur hraði",
        "Slow Motion &1/2" => "Hægspilun &1/2",
        "Slow Motion 1/&4" => "Hægspilun 1/&4",
        "Slow Motion 1/1&0" => "Hægspilun 1/1&0",
        "Slow Motion 1/&60" => "Hægspilun 1/&60",
        "Stop Sc&ripts" => "Stöðva sk&riftur",
        "tick {}" => "tif {}",
        "paused" => "í hléi",
        "changed, unread" => "breytt, ólesið",
        "Script: {}" => "Skrifta: {}",
        "&Apply" => "&Virkja",
        "{}: the script is applied." => "{}: skriftan er orðin virk.",
        "&Vim keys in the script editor" => "&Vim-lyklar í skrifturitlinum",
        "&External editor" => "&Ytri ritill",
        "{}: saved there, it comes back here." => "{}: það sem þú vistar þar kemur hingað.",
        "{} changed: read again." => "{} breyttist: lesið aftur.",
        "on" => "á",
        "off" => "af",
        "picture {}" => "mynd {}",
        "sound {} s" => "hljóð {} s",
        "no object" => "ekkert viðfang",
        "&Console\tF8" => "S&kipanagluggi\tF8",
        "&Graph" => "&Graf",
        "&Watch List" => "V&aktlisti",
        "Graph" => "Graf",
        "Watch List" => "Vaktlisti",
        "Follow" => "Fylgja",
        "ticks/pixel" => "tif/díl",
        "pixels/tick" => "dílar/tif",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Hægrismelltu á vír, tengi eða hlut og veldu Sýna graf."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Hægrismelltu á vír, tengi eða hlut til að vakta það, eða til að stöðva keyrsluna þegar það breytist."
        }
        "Probes" => "Mælipunktar",
        "Watches" => "Vaktir",
        "Breakpoints" => "Stöðvunarpunktar",
        "{} changes" => "{} breytingar",
        "when" => "þegar",
        "held {}" => "stöðvað {}",
        "probes" => "mælipunktar",
        "watches" => "vaktir",
        "breakpoints" => "stöðvunarpunktar",
        "at most {} {}" => "hámark {} {}",
        "Held at tick {}: {}" => "Stöðvað við tif {}: {}",
        "Show &Graph" => "Sýna &graf",
        "Add &Probe" => "Bæta við &mælipunkti",
        "&Watch" => "&Vakta",
        "&Break When Changes" => "&Stöðva við breytingu",
        "&Name This Part..." => "&Nefna hlutinn...",
        "&Copy Reference" => "&Afrita tilvísun",
        "&Timeline" => "&Tímalína",
        "Timeline" => "Tímalína",
        "tick {} / {}" => "tif {} / {}",
        "tick {} of {}" => "tif {} af {}",
        "too long to go back in" => "of löng til að fara aftur í",
        "GO to record a run" => "Ýttu á RÆSA til að taka upp keyrslu",
        "The run is too long to go back in; the timeline stops." => {
            "Keyrslan er of löng til að fara aftur í hana; tímalínan hættir."
        }
        "nothing is recorded yet: GO first" => "ekkert tekið upp enn: ýttu fyrst á RÆSA",
        "the run was too long to go back in" => "keyrslan var of löng til að fara aftur í hana",
        "the widget changed since that run" => "uppfinningin hefur breyst síðan í þeirri keyrslu",
        "Console" => "Skipanagluggi",
        "Stop" => "Stöðva",
        "runs" => "keyrir",
        "waits" => "bíður",
        "line" => "lína",
        "Scripts stopped." => "Skriftur stöðvaðar.",
        "A script is running; try again when it waits." => "Skrifta er í gangi; reyndu aftur þegar hún bíður.",
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: hér vantar {} til að keyra hana.",
        "not in the widget" => "ekki í uppfinningunni",
        "{} is no longer in the widget." => "{} er ekki lengur í uppfinningunni.",
        "{} is in the widget now; it is saved with it." => "{} er nú í uppfinningunni og vistast með henni.",
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} lesin inn ({} línur): línan hér fyrir ofan keyrir hana eða geymir hana í uppfinningunni."
        }
        "{}: not a text file." => "{}: ekki textaskrá.",
        "Keep" => "Geyma",
        "There is no language here for scripted parts." => "Hér er ekkert forritunarmál fyrir skriftuhluti.",
        "{} is the script of part #{} now." => "{} er nú skrifta hlutar #{}.",
        "part" => "hlutur",
        "not allowed" => "ekki leyft",
        "This widget comes with scripts." => "Þessari uppfinningu fylgja skriftur.",
        "&Show" => "&Sýna",
        "&Run" => "&Keyra",
        "&Don't run" => "Keyra &ekki",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Skriftur uppfinningarinnar eru taldar upp hér fyrir ofan; engin þeirra keyrir fyrr en þú ræsir hana."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => "Tengill á {} er á klippiborðinu ({} stafir).",
        "the widget" => "uppfinninguna",
        "The link could not be copied." => "Ekki tókst að afrita tengilinn.",
        "The clipboard holds no link to a widget." => "Á klippiborðinu er enginn tengill á uppfinningu.",
        "That link holds no widget." => "Í þessum tengli er engin uppfinning.",
        "The widget could not be downloaded." => "Ekki tókst að sækja uppfinninguna.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Veldu diskmynd af Widget Workshop",
        "CD image" => "Diskmynd",
        "All files" => "Allar skrár",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Þetta er ekki diskmynd af Widget Workshop ({}). Veldu aðra."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} er ekki diskmynd af Widget Workshop ({}). Slepptu annarri."
        }
        "no WWGADGET.DLL on it" => "WWGADGET.DLL vantar á hana",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Slepptu diskmynd leiksins (.iso) á þennan glugga, eða möppu með skrám disksins."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Hér er enginn skráagluggi til að velja hana með (hvorki xdg-desktop-portal né zenity)."
        }
        "Esc goes back to the game." => "Esc fer aftur í leikinn.",
        "OpenWGT didn't start again: {}" => "OpenWGT fór ekki aftur í gang: {}",
        "OpenWGT stopped: {}" => "OpenWGT stöðvaðist: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Les diskmyndina…",
        "The CD image didn't read: {}." => "Ekki tókst að lesa diskmyndina: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Þessi diskmynd er ekki af Widget Workshop: á henni er engin WWGADGET.DLL."
        }
        "That file doesn't open as a CD image: {}." => "Ekki er hægt að opna skrána sem diskmynd: {}.",
        // The parts' first words, the original's code's.
        "Label" => "Miði",
        "Message One" => "Skilaboð eitt",
        "Message Two" => "Skilaboð tvö",
        "Message Three" => "Skilaboð þrjú",
        "Message Four" => "Skilaboð fjögur",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Vista breytingarnar á {}?",
        "{} already exists.\nDo you want to replace it?" => "{} er þegar til.\nViltu skipta henni út?",
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nSlóðin fannst ekki.\nAthugaðu hvort slóðin sé rétt."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nSkráin fannst ekki.\nAthugaðu hvort skráarnafnið sé rétt."
        }
        "Nothing to fit" => "Ekkert að aðlaga",
        "Your widget is already fit to any Windows screen" => "Uppfinningin þín passar nú þegar á alla skjái",
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Viltu örugglega merkja allar þrautir óleystar?\nÞað er ekki hægt að afturkalla það\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Skráin WIDGET.SLF finnst ekki\nHún verður að vera í sömu möppu og Widget Workshop\n"
        }
        "There was an error while recording sound" => "Villa kom upp við hljóðupptöku",
        "Can`t open file" => "Ekki hægt að opna skrána",
        "Bad file format" => "Rangt skráarsnið",
        "Can't import non-8 bit sound" => "Hljóðið verður að vera 8 bita",
        // The planets' captions (the Solar System), the Icelandic names.
        "MERCURY" => "MERKÚRÍUS",
        "VENUS" => "VENUS",
        "EARTH" => "JÖRÐIN",
        "MARS" => "MARS",
        "JUPITER" => "JÚPÍTER",
        "SATURN" => "SATÚRNUS",
        "URANUS" => "ÚRANUS",
        "NEPTUNE" => "NEPTÚNUS",
        "PLUTO" => "PLÚTÓ",
        _ => return None,
    })
}
