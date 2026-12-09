//! Swedish (`sv`): the port's own words in Swedish, after the Swedish
//! edition (Uppfinnarverkstan) and the Swedish OpenWDATA's glossary
//! (`tools/opendata/README.md`).

/// The Swedish of the port's own words.
#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Ja",
        "&No" => "&Nej",
        "&Retry" => "&Försök igen",
        "Cancel" => "Avbryt",
        // The common file dialogs.
        "Load widget" => "Öppna uppfinning",
        "Save Widget as" => "Spara uppfinningen som",
        "Download widget" => "Ladda ner uppfinning",
        "Import from self-running widget" => "Importera fristående uppfinning",
        "Save Into Stand Alone Widget" => "Spara som fristående uppfinning",
        "Import from Wave format file" => "Importera från ljudfil (Wave)",
        "Saved widgets (*.wgt)" => "Sparade uppfinningar (*.wgt)",
        "Self running widgets (*.exe)" => "Fristående uppfinningar (*.exe)",
        "Wave files (*.wav)" => "Ljudfiler (*.wav)",
        "Save &in:" => "Spara &i:",
        "Look &in:" => "Leta &i:",
        "File &name:" => "Fil&namn:",
        "Save as &type:" => "Spara som fil&typ:",
        "Files of &type:" => "Fil&typ:",
        "&Save" => "&Spara",
        "&Open" => "&Öppna",
        "Widget Workshop CD" => "Widget Workshop-skivan",
        "untitled.wgt" => "namnlös.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Hittar inte hjälpfilen\nDen ska ligga i samma mapp som Widget Workshop och heta WIDGET.HLP"
        }
        "&Contents" => "&Innehåll",
        "&Index" => "&Register",
        "I&ndex" => "Re&gister",
        "&Back" => "&Tillbaka",
        "&Print" => "Skriv &ut",
        "Windows Help" => "Windows Hjälp",
        "Help Topics: {}" => "Hjälpavsnitt: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Skriv de första bokstäverna i ordet du letar efter."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Klicka på det ord du vill se och sedan på Visa."
        }
        "&Display" => "&Visa",
        // The port's Settings window.
        "Settings" => "Inställningar",
        "UI scale" => "Skala",
        "&Automatic (the display's)" => "&Automatiskt (skärmens)",
        "&Enhancements" => "&Förbättringar",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "Verktygslådan visar en hel flik åt gången; fönster dras hela."
        }
        "&Full screen" => "&Helskärm",
        "&Change CD..." => "&Byt skiva...",
        "Play &without the CD" => "Spela &utan skivan",
        "&Language:" => "&Språk:",
        "Language: the CD's ({})" => "Språk: skivans ({})",
        "{} (experimental)" => "{} (experimentellt)",
        "Close" => "Stäng",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Spara för ne&dladdning",
        "&Download a Widget..." => "Ladda ner en &uppfinning...",
        "Open Widget &Link\tCtrl+V" => "Öppna uppfinnings&länk\tCtrl+V",
        "Copy Lin&k to Widget" => "Ko&piera länk till uppfinningen",
        "&Settings..." => "&Inställningar...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "Felsöknings&verktyg",
        "&Debug" => "&Felsök",
        "&Pause\tF6" => "&Paus\tF6",
        "&Step 1 Tick\tF7" => "&Stega 1 tick\tF7",
        "Step 1 S&econd" => "Stega 1 s&ekund",
        "&Normal Speed" => "&Normal fart",
        "Slow Motion &1/2" => "Ultrarapid &1/2",
        "Slow Motion 1/&4" => "Ultrarapid 1/&4",
        "Slow Motion 1/1&0" => "Ultrarapid 1/1&0",
        "Slow Motion 1/&60" => "Ultrarapid 1/&60",
        "Stop Sc&ripts" => "Stoppa sk&ript",
        "tick {}" => "tick {}",
        "paused" => "pausad",
        "changed, unread" => "ändrad, oläst",
        "Script: {}" => "Skript: {}",
        "&Apply" => "&Verkställ",
        "{}: the script is applied." => "{}: skriptet är verkställt.",
        "&Vim keys in the script editor" => "&Vim-tangenter i skriptredigeraren",
        "&External editor" => "&Extern redigerare",
        "{}: saved there, it comes back here." => "{}: när du sparar där kommer det hit.",
        "{} changed: read again." => "{} ändrades: inläst igen.",
        "on" => "på",
        "off" => "av",
        "picture {}" => "bild {}",
        "sound {} s" => "ljud {} s",
        "no object" => "inget objekt",
        "&Console\tF8" => "&Konsol\tF8",
        "&Graph" => "&Graf",
        "&Watch List" => "&Bevakningslista",
        "Graph" => "Graf",
        "Watch List" => "Bevakningslista",
        "Follow" => "Följ",
        "ticks/pixel" => "tick/pixel",
        "pixels/tick" => "pixlar/tick",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Högerklicka på en tråd, en knut eller en del och välj Visa graf."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Högerklicka på en tråd, en knut eller en del för att bevaka den, eller för att hålla körningen när den ändras."
        }
        "Probes" => "Mätpunkter",
        "Watches" => "Bevakningar",
        "Breakpoints" => "Brytpunkter",
        "{} changes" => "{} ändringar",
        "when" => "när",
        "held {}" => "höll {}",
        "probes" => "mätpunkter",
        "watches" => "bevakningar",
        "breakpoints" => "brytpunkter",
        "at most {} {}" => "högst {} {}",
        "Held at tick {}: {}" => "Hölls vid tick {}: {}",
        "Show &Graph" => "Visa &graf",
        "Add &Probe" => "Lägg till &mätpunkt",
        "&Watch" => "&Bevaka",
        "&Break When Changes" => "&Bryt när den ändras",
        "&Name This Part..." => "&Namnge delen...",
        "&Copy Reference" => "&Kopiera referens",
        "&Timeline" => "&Tidslinje",
        "Timeline" => "Tidslinje",
        "tick {} / {}" => "tick {} / {}",
        "tick {} of {}" => "tick {} av {}",
        "too long to go back in" => "för lång för att gå tillbaka i",
        "GO to record a run" => "Tryck GO för att spela in en körning",
        "The run is too long to go back in; the timeline stops." => {
            "Körningen är för lång för att gå tillbaka i; tidslinjen slutar."
        }
        "nothing is recorded yet: GO first" => "inget är inspelat än: tryck GO först",
        "the run was too long to go back in" => "körningen var för lång för att gå tillbaka i",
        "the widget changed since that run" => "uppfinningen har ändrats sedan den körningen",
        "Console" => "Konsol",
        "Stop" => "Stoppa",
        "runs" => "kör",
        "waits" => "väntar",
        "line" => "rad",
        "Scripts stopped." => "Skripten stoppade.",
        "A script is running; try again when it waits." => "Ett skript kör; försök igen när det väntar.",
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: här finns inget {} som kan köra det.",
        "not in the widget" => "inte i uppfinningen",
        "{} is no longer in the widget." => "{} finns inte längre i uppfinningen.",
        "{} is in the widget now; it is saved with it." => "{} finns i uppfinningen nu och sparas med den.",
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} inläst ({} rader): raden ovan kör det eller behåller det i uppfinningen."
        }
        "{}: not a text file." => "{}: inte en textfil.",
        "Keep" => "Behåll",
        "There is no language here for scripted parts." => "Här finns inget språk för skriptdelar.",
        "{} is the script of part #{} now." => "{} är skriptet för del #{} nu.",
        "part" => "del",
        "not allowed" => "inte tillåtet",
        "This widget comes with scripts." => "Den här uppfinningen har skript med sig.",
        "&Show" => "Vi&sa",
        "&Run" => "&Kör",
        "&Don't run" => "Kör &inte",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Uppfinningens skript står ovan; inget av dem kör förrän du startar det."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => "En länk till {} ligger i Urklipp ({} tecken).",
        "the widget" => "uppfinningen",
        "The link could not be copied." => "Länken kunde inte kopieras.",
        "The clipboard holds no link to a widget." => "Urklipp har ingen länk till en uppfinning.",
        "That link holds no widget." => "Länken har ingen uppfinning i sig.",
        "The widget could not be downloaded." => "Uppfinningen kunde inte laddas ner.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Välj en skivavbildning av Widget Workshop",
        "CD image" => "Skivavbildning",
        "All files" => "Alla filer",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Det är ingen skivavbildning av Widget Workshop ({}). Välj en annan."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} är ingen skivavbildning av Widget Workshop ({}). Släpp en annan."
        }
        "no WWGADGET.DLL on it" => "WWGADGET.DLL saknas på den",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Släpp spelets skivavbildning (.iso) på det här fönstret, eller en mapp med skivans filer."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Här finns ingen fildialog att välja den med (varken xdg-desktop-portal eller zenity)."
        }
        "Esc goes back to the game." => "Esc går tillbaka till spelet.",
        "OpenWGT didn't start again: {}" => "OpenWGT kunde inte starta om: {}",
        "OpenWGT stopped: {}" => "OpenWGT stannade: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Läser skivavbildningen…",
        "The CD image didn't read: {}." => "Skivavbildningen gick inte att läsa: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Den skivavbildningen är inte Widget Workshops: WWGADGET.DLL saknas."
        }
        "That file doesn't open as a CD image: {}." => "Filen går inte att öppna som skivavbildning: {}.",
        // The parts' first words, the original's code's.
        "Label" => "Etikett",
        "Message One" => "Meddelande ett",
        "Message Two" => "Meddelande två",
        "Message Three" => "Meddelande tre",
        "Message Four" => "Meddelande fyra",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Spara ändringarna i {}?",
        "{} already exists.\nDo you want to replace it?" => "{} finns redan.\nVill du ersätta den?",
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nSökvägen hittades inte.\nKontrollera att sökvägen är rätt."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nFilen hittades inte.\nKontrollera att filnamnet är rätt."
        }
        "Nothing to fit" => "Inget att anpassa",
        "Your widget is already fit to any Windows screen" => "Din uppfinning får redan plats på alla skärmar",
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Vill du verkligen markera alla pussel som olösta?\nDet går inte att ångra\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Hittar inte filen WIDGET.SLF\nDen måste ligga i samma mapp som Widget Workshop\n"
        }
        "There was an error while recording sound" => "Ett fel uppstod när ljudet spelades in",
        "Can`t open file" => "Kan inte öppna filen",
        "Bad file format" => "Felaktigt filformat",
        "Can't import non-8 bit sound" => "Kan bara importera 8-bitars ljud",
        // The planets' captions (the Solar System; the Swedish edition's,
        // with the pack's Jorden for its Tellus).
        "MERCURY" => "MERKURIUS",
        "VENUS" => "VENUS",
        "EARTH" => "JORDEN",
        "MARS" => "MARS",
        "JUPITER" => "JUPITER",
        "SATURN" => "SATURNUS",
        "URANUS" => "URANUS",
        "NEPTUNE" => "NEPTUNUS",
        "PLUTO" => "PLUTO",
        _ => return None,
    })
}
