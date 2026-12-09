//! The Old Norse (Old Icelandic, c. 1200-1250) of the port's own words:
//! an experimental historical localization (see tools/opendata/non/GLOSSARY.md).
//! Normalized spelling as in Íslenzk fornrit (o-ogonek and o-slash written ö, oe-ligature written æ). The game says
//! "þú"; commands are imperatives.

/// The Old Norse of the port's own words.
#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Já",
        "&No" => "&Nei",
        "&Retry" => "&Reyn aftr",
        "Cancel" => "Hætt við",
        // The common file dialogs.
        "Load widget" => "Opna smíð",
        "Save Widget as" => "Geym smíðina sem",
        "Download widget" => "Sæk smíð",
        "Import from self-running widget" => "Tak inn ór sjálfgengri smíð",
        "Save Into Stand Alone Widget" => "Geym sem sjálfgenga smíð",
        "Import from Wave format file" => "Tak inn ór hljóðskrá (Wave)",
        "Saved widgets (*.wgt)" => "Geymdar smíðir (*.wgt)",
        "Self running widgets (*.exe)" => "Sjálfgengar smíðir (*.exe)",
        "Wave files (*.wav)" => "Hljóðskrár (*.wav)",
        "Save &in:" => "Geym í &hirzlu:",
        "Look &in:" => "Leita í &hirzlu:",
        "File &name:" => "&Nafn skrár:",
        "Save as &type:" => "Geym sem skrár&kyn:",
        "Files of &type:" => "Skrár&kyn:",
        "&Save" => "&Geym",
        "&Open" => "&Opna",
        "Widget Workshop CD" => "Widget Workshop-skífan",
        "untitled.wgt" => "ónefnd.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Hjálparskráin finnsk eigi\nHon skal vera í sömu hirzlu sem Widget Workshop ok heita WIDGET.HLP"
        }
        "&Contents" => "&Efni",
        "&Index" => "&Orðaskrá",
        "I&ndex" => "O&rðaskrá",
        "&Back" => "&Aftr",
        "&Print" => "Rita ú&t",
        "Windows Help" => "Windows-hjálp",
        "Help Topics: {}" => "Hjálparefni: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Rita fyrstu stafi orðs þess er þú leitar."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Drep á orð þat er þú vilt sjá, ok síðan á Sýn."
        }
        "&Display" => "&Sýn",
        // The port's Settings window.
        "Settings" => "Skipan",
        "UI scale" => "Stærð",
        "&Automatic (the display's)" => "&Eptir skjánum",
        "&Enhancements" => "&Bætr",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "Hlutakistan sýnir heilt hólf í senn; gluggar dragask heilir."
        }
        "&Full screen" => "&Allr skjárinn",
        "&Change CD..." => "&Skipt um skífu...",
        "Play &without the CD" => "&Leik án skífunnar",
        "&Language:" => "&Tunga:",
        "Language: the CD's ({})" => "Tunga: skífunnar ({})",
        "{} (experimental)" => "{} (til reynslu)",
        "Close" => "Loka",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Geym til at sækj&a",
        "&Download a Widget..." => "&Sæk smíð...",
        "Open Widget &Link\tCtrl+V" => "Opna h&lekk smíðar\tCtrl+V",
        "Copy Lin&k to Widget" => "&Rita eptir hlekk smíðar",
        "&Settings..." => "&Skipan...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "&Villuleitartól",
        "&Debug" => "&Villuleit",
        "&Pause\tF6" => "&Hvíl\tF6",
        "&Step 1 Tick\tF7" => "&Stíg 1 slag\tF7",
        "Step 1 S&econd" => "Stíg 1 s&ekúndu",
        "&Normal Speed" => "&Réttr gangr",
        "Slow Motion &1/2" => "Hægt &1/2",
        "Slow Motion 1/&4" => "Hægt 1/&4",
        "Slow Motion 1/1&0" => "Hægt 1/1&0",
        "Slow Motion 1/&60" => "Hægt 1/&60",
        "Stop Sc&ripts" => "Stöðva ga&ldra",
        "tick {}" => "slag {}",
        "paused" => "í hvíld",
        "changed, unread" => "breytt, ólesit",
        "Script: {}" => "Galdr: {}",
        "&Apply" => "&Beit",
        "{}: the script is applied." => "{}: galdrinum er beitt.",
        "&Vim keys in the script editor" => "V&im-lyklar í galdraritli",
        "&External editor" => "Ytri &ritill",
        "{}: saved there, it comes back here." => "{}: geym þar, ok kemr þat hingat.",
        "{} changed: read again." => "{} breyttisk: lesit aftr.",
        "on" => "á",
        "off" => "af",
        "picture {}" => "mynd {}",
        "sound {} s" => "hljóð {} s",
        "no object" => "engi hlutr",
        "&Console\tF8" => "&Annáll\tF8",
        "&Graph" => "&Ferill",
        "&Watch List" => "&Gæzluskrá",
        "Graph" => "Ferill",
        "Watch List" => "Gæzluskrá",
        "Follow" => "Fylg",
        "ticks/pixel" => "slög/depill",
        "pixels/tick" => "deplar/slag",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Drep hægra knappi á þráð, knút eða hlut, ok síðan á Sýn feril."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Drep hægra knappi á þráð, knút eða hlut til at gæta hans, eða til at halda ganginum þá er hann breytisk."
        }
        "Probes" => "Mælar",
        "Watches" => "Gæzlur",
        "Breakpoints" => "Stöðvar",
        "{} changes" => "{} breytingar",
        "when" => "nær",
        "held {}" => "haldit {}",
        "probes" => "mælar",
        "watches" => "gæzlur",
        "breakpoints" => "stöðvar",
        "at most {} {}" => "eigi fleiri en {} {}",
        "Held at tick {}: {}" => "Haldit at slagi {}: {}",
        "Show &Graph" => "Sýn &feril",
        "Add &Probe" => "Bæt við &mæli",
        "&Watch" => "&Gæt",
        "&Break When Changes" => "&Stöðva er breytisk",
        "&Name This Part..." => "&Nefn þenna hlut...",
        "&Copy Reference" => "&Rita eptir vísun",
        "&Timeline" => "&Tímalína",
        "Timeline" => "Tímalína",
        "tick {} / {}" => "slag {} / {}",
        "tick {} of {}" => "slag {} af {}",
        "too long to go back in" => "of langr til at fara aftr í",
        "GO to record a run" => "Ýt á GAKK til at rita gang",
        "The run is too long to go back in; the timeline stops." => {
            "Gangrinn er of langr til at fara aftr í; tímalínan endar."
        }
        "nothing is recorded yet: GO first" => "ekki er enn ritat: ýt fyrst á GAKK",
        "the run was too long to go back in" => "gangrinn var of langr til at fara aftr í",
        "the widget changed since that run" => "smíðin hefir breytzk síðan sá gangr var",
        "Console" => "Annáll",
        "Stop" => "Stöðva",
        "runs" => "gengr",
        "waits" => "bíðr",
        "line" => "lína",
        "Scripts stopped." => "Galdrar stöðvaðir.",
        "A script is running; try again when it waits." => {
            "Galdr gengr; reyn aftr þá er hann bíðr."
        }
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: hér er ekki {} til at láta hann ganga.",
        "not in the widget" => "eigi í smíðinni",
        "{} is no longer in the widget." => "{} er eigi lengr í smíðinni.",
        "{} is in the widget now; it is saved with it." => {
            "{} er nú í smíðinni ok geymisk með henni."
        }
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} lesinn ({} línur): röð hans hér fyrir ofan lætr hann ganga eða heldr honum í smíðinni."
        }
        "{}: not a text file." => "{}: eigi letrskrá.",
        "Keep" => "Halt",
        "There is no language here for scripted parts." => "Hér er engi tunga fyrir galdrahluti.",
        "{} is the script of part #{} now." => "{} er nú galdr hlutar #{}.",
        "part" => "hlutr",
        "not allowed" => "eigi leyft",
        "This widget comes with scripts." => "Þessi smíð hefir galdra með sér.",
        "&Show" => "&Sýn",
        "&Run" => "&Lát ganga",
        "&Don't run" => "Lát &eigi ganga",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Galdrar smíðarinnar eru taldir hér fyrir ofan; enginn þeirra gengr fyrr en þú lætr hann ganga."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => {
            "Hlekkr: {}. Hann er nú á spjaldinu ({} stafir)."
        }
        "the widget" => "smíðin",
        "The link could not be copied." => "Eigi tóksk at rita eptir hlekkinum.",
        "The clipboard holds no link to a widget." => "Á spjaldinu er engi hlekkr til smíðar.",
        "That link holds no widget." => "Í þeim hlekk er engi smíð.",
        "The widget could not be downloaded." => "Eigi tóksk at sækja smíðina.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Vel skífumynd Widget Workshop",
        "CD image" => "Skífumynd",
        "All files" => "Allar skrár",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Þat er eigi skífumynd Widget Workshop ({}). Vel aðra."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} er eigi skífumynd Widget Workshop ({}). Slepp annarri hér."
        }
        "no WWGADGET.DLL on it" => "engi WWGADGET.DLL á henni",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Slepp skífumynd leiksins (.iso) á þenna glugg, eða hirzlu með skrám hennar."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Hér er engi skráagluggr til at velja hana með (hvárki xdg-desktop-portal né zenity)."
        }
        "Esc goes back to the game." => "Esc ferr aftr til leiksins.",
        "OpenWGT didn't start again: {}" => "OpenWGT byrjaði eigi aftr: {}",
        "OpenWGT stopped: {}" => "OpenWGT stöðvaðisk: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Les skífumyndina…",
        "The CD image didn't read: {}." => "Eigi mátti lesa skífumyndina: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Sú skífumynd er eigi af Widget Workshop: á henni er engi WWGADGET.DLL."
        }
        "That file doesn't open as a CD image: {}." => "Sú skrá opnask eigi sem skífumynd: {}.",
        // The parts' first words, the original's code's.
        "Label" => "Letr",
        "Message One" => "Fyrsta orðsending",
        "Message Two" => "Önnur orðsending",
        "Message Three" => "Þriðja orðsending",
        "Message Four" => "Fjórða orðsending",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Geyma breytingar á {}?",
        "{} already exists.\nDo you want to replace it?" => {
            "{} er þegar til.\nVilt þú setja aðra í hennar stað?"
        }
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nLeiðin finnsk eigi.\nGæt at leiðin sé rétt."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nSkráin finnsk eigi.\nGæt at skráarnafnit sé rétt."
        }
        "Nothing to fit" => "Ekki at minnka",
        "Your widget is already fit to any Windows screen" => {
            "Smíð þín kemsk nú þegar á hvern skjá"
        }
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Vilt þú víst merkja allar gátur óráðnar?\nÞat verðr eigi aftr tekit\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Skráin WIDGET.SLF finnsk eigi\nHon verðr at vera í sömu hirzlu sem Widget Workshop\n"
        }
        "There was an error while recording sound" => "Villa varð meðan hljóð var upp tekit",
        "Can`t open file" => "Skráin opnask eigi",
        "Bad file format" => "Röng gerð skrár",
        "Can't import non-8 bit sound" => "Einungis má taka inn 8-bita hljóð",
        // The planets' captions (the Solar System; the Swedish edition's,
        // with the pack's Jorden for its Tellus).
        "MERCURY" => "MERCURIUS",
        "VENUS" => "VENUS",
        "EARTH" => "JÖRÐ",
        "MARS" => "MARS",
        "JUPITER" => "JUPITER",
        "SATURN" => "SATURNUS",
        "URANUS" => "URANUS",
        "NEPTUNE" => "NEPTUNUS",
        "PLUTO" => "PLUTO",
        _ => return None,
    })
}
