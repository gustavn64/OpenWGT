//! Danish (`da`): the port's own words in Danish, after the Danish
//! OpenWDATA glossary (`tools/opendata/da/GLOSSARY.md`). There was no Danish
//! edition; the words are the port's own. The game says "du"; Windows'
//! Danish for the plain words Windows said.

/// The Danish of the port's own words.
#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Ja",
        "&No" => "&Nej",
        "&Retry" => "&Prøv igen",
        "Cancel" => "Annuller",
        // The common file dialogs.
        "Load widget" => "Åbn opfindelse",
        "Save Widget as" => "Gem opfindelsen som",
        "Download widget" => "Hent opfindelse",
        "Import from self-running widget" => "Importér selvstændig opfindelse",
        "Save Into Stand Alone Widget" => "Gem som selvstændig opfindelse",
        "Import from Wave format file" => "Importér fra lydfil (Wave)",
        "Saved widgets (*.wgt)" => "Gemte opfindelser (*.wgt)",
        "Self running widgets (*.exe)" => "Selvstændige opfindelser (*.exe)",
        "Wave files (*.wav)" => "Lydfiler (*.wav)",
        "Save &in:" => "Gem &i:",
        "Look &in:" => "Søg &i:",
        "File &name:" => "Fil&navn:",
        "Save as &type:" => "Gem som fil&type:",
        "Files of &type:" => "Fil&type:",
        "&Save" => "&Gem",
        "&Open" => "&Åbn",
        "Widget Workshop CD" => "Widget Workshop-cd'en",
        "untitled.wgt" => "unavngivet.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Hjælpefilen kan ikke findes\nDen skal ligge i samme mappe som Widget Workshop og hedde WIDGET.HLP"
        }
        "&Contents" => "&Indhold",
        "&Index" => "In&deks",
        "I&ndex" => "I&ndeks",
        "&Back" => "&Tilbage",
        "&Print" => "&Udskriv",
        "Windows Help" => "Windows Hjælp",
        "Help Topics: {}" => "Hjælpeemner: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Skriv de første bogstaver i det ord, du leder efter."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Klik på det ord i indekset, du vil se, og klik så på Vis."
        }
        "&Display" => "&Vis",
        // The port's Settings window.
        "Settings" => "Indstillinger",
        "UI scale" => "Skalering",
        "&Automatic (the display's)" => "&Automatisk (skærmens)",
        "&Enhancements" => "&Forbedringer",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "Byggekassen viser en hel fane ad gangen; vinduer trækkes hele."
        }
        "&Full screen" => "Fuld s&kærm",
        "&Change CD..." => "Skift &cd...",
        "Play &without the CD" => "Spil &uden cd'en",
        "&Language:" => "&Sprog:",
        "Language: the CD's ({})" => "Sprog: cd'ens ({})",
        "{} (experimental)" => "{} (eksperimentel)",
        "Close" => "Luk",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Gem til &hentning",
        "&Download a Widget..." => "Hent en &opfindelse...",
        "Open Widget &Link\tCtrl+V" => "Åbn &link til opfindelse\tCtrl+V",
        "Copy Lin&k to Widget" => "&Kopiér link til opfindelsen",
        "&Settings..." => "&Indstillinger...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "Fejlsøgnings&værktøjer",
        "&Debug" => "Fejl&søg",
        "&Pause\tF6" => "&Pause\tF6",
        "&Step 1 Tick\tF7" => "1 tik &frem\tF7",
        "Step 1 S&econd" => "1 s&ekund frem",
        "&Normal Speed" => "&Normal fart",
        "Slow Motion &1/2" => "Slowmotion &1/2",
        "Slow Motion 1/&4" => "Slowmotion 1/&4",
        "Slow Motion 1/1&0" => "Slowmotion 1/1&0",
        "Slow Motion 1/&60" => "Slowmotion 1/&60",
        "Stop Sc&ripts" => "Stop sc&ripts",
        "tick {}" => "tik {}",
        "paused" => "på pause",
        "changed, unread" => "ændret, ulæst",
        "Script: {}" => "Script: {}",
        "&Apply" => "&Anvend",
        "{}: the script is applied." => "{}: scriptet er anvendt.",
        "&Vim keys in the script editor" => "Vi&m-taster i scripteditoren",
        "&External editor" => "&Ekstern editor",
        "{}: saved there, it comes back here." => "{}: gemmer du det dér, kommer det hertil.",
        "{} changed: read again." => "{} er ændret: indlæst igen.",
        "on" => "til",
        "off" => "fra",
        "picture {}" => "billede {}",
        "sound {} s" => "lyd {} s",
        "no object" => "intet objekt",
        "&Console\tF8" => "&Konsol\tF8",
        "&Graph" => "&Graf",
        "&Watch List" => "&Overvågningsliste",
        "Graph" => "Graf",
        "Watch List" => "Overvågningsliste",
        "Follow" => "Følg",
        "ticks/pixel" => "tik/pixel",
        "pixels/tick" => "pixel/tik",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Højreklik på en ledning, et stik eller en del, og vælg Vis graf."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Højreklik på en ledning, et stik eller en del for at overvåge den eller standse kørslen, når den ændrer sig."
        }
        "Probes" => "Målepunkter",
        "Watches" => "Overvågninger",
        "Breakpoints" => "Stoppunkter",
        "{} changes" => "{} ændringer",
        "when" => "når",
        "held {}" => "holdt {}",
        "probes" => "målepunkter",
        "watches" => "overvågninger",
        "breakpoints" => "stoppunkter",
        "at most {} {}" => "højst {} {}",
        "Held at tick {}: {}" => "Holdt ved tik {}: {}",
        "Show &Graph" => "Vis &graf",
        "Add &Probe" => "Tilføj &målepunkt",
        "&Watch" => "&Overvåg",
        "&Break When Changes" => "&Stop ved ændring",
        "&Name This Part..." => "&Navngiv delen...",
        "&Copy Reference" => "&Kopiér reference",
        "&Timeline" => "&Tidslinje",
        "Timeline" => "Tidslinje",
        "tick {} / {}" => "tik {} / {}",
        "tick {} of {}" => "tik {} af {}",
        "too long to go back in" => "for lang til at gå tilbage i",
        "GO to record a run" => "Tryk START for at optage",
        "The run is too long to go back in; the timeline stops." => {
            "Kørslen er for lang til at gå tilbage i; tidslinjen stopper."
        }
        "nothing is recorded yet: GO first" => "intet er optaget endnu: tryk START først",
        "the run was too long to go back in" => "kørslen var for lang til at gå tilbage i",
        "the widget changed since that run" => "opfindelsen er ændret siden den kørsel",
        "Console" => "Konsol",
        "Stop" => "Stop",
        "runs" => "kører",
        "waits" => "venter",
        "line" => "linje",
        "Scripts stopped." => "Scripts stoppet.",
        "A script is running; try again when it waits." => "Et script kører; prøv igen, når det venter.",
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: her er ingen {}, der kan køre det.",
        "not in the widget" => "ikke i opfindelsen",
        "{} is no longer in the widget." => "{} er ikke længere i opfindelsen.",
        "{} is in the widget now; it is saved with it." => "{} er i opfindelsen nu og gemmes sammen med den.",
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} indlæst ({} linjer): rækken ovenfor kører det eller beholder det i opfindelsen."
        }
        "{}: not a text file." => "{}: ikke en tekstfil.",
        "Keep" => "Behold",
        "There is no language here for scripted parts." => "Her er intet sprog til scriptdele.",
        "{} is the script of part #{} now." => "{} er nu scriptet til del #{}.",
        "part" => "del",
        "not allowed" => "ikke tilladt",
        "This widget comes with scripts." => "Denne opfindelse har scripts med.",
        "&Show" => "&Vis",
        "&Run" => "&Kør",
        "&Don't run" => "Kør &ikke",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Opfindelsens scripts står ovenfor; ingen af dem kører, før du selv starter det."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => "Et link til {} ligger i Udklipsholder ({} tegn).",
        "the widget" => "opfindelsen",
        "The link could not be copied." => "Linket kunne ikke kopieres.",
        "The clipboard holds no link to a widget." => "Udklipsholder har intet link til en opfindelse.",
        "That link holds no widget." => "Det link indeholder ingen opfindelse.",
        "The widget could not be downloaded." => "Opfindelsen kunne ikke hentes.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Vælg et cd-billede af Widget Workshop",
        "CD image" => "Cd-billede",
        "All files" => "Alle filer",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Det er ikke et cd-billede af Widget Workshop ({}). Vælg et andet."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} er ikke et cd-billede af Widget Workshop ({}). Slip et andet."
        }
        "no WWGADGET.DLL on it" => "WWGADGET.DLL mangler på det",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Slip spillets cd-billede (.iso) på dette vindue, eller en mappe med cd'ens filer."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Her er ingen fildialog at vælge det med (hverken xdg-desktop-portal eller zenity)."
        }
        "Esc goes back to the game." => "Esc fører tilbage til spillet.",
        "OpenWGT didn't start again: {}" => "OpenWGT kunne ikke starte igen: {}",
        "OpenWGT stopped: {}" => "OpenWGT stoppede: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Læser cd-billedet…",
        "The CD image didn't read: {}." => "Cd-billedet kunne ikke læses: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Det cd-billede er ikke Widget Workshops: WWGADGET.DLL mangler."
        }
        "That file doesn't open as a CD image: {}." => "Filen kan ikke åbnes som cd-billede: {}.",
        // The parts' first words, the original's code's.
        "Label" => "Etiket",
        "Message One" => "Første besked",
        "Message Two" => "Anden besked",
        "Message Three" => "Tredje besked",
        "Message Four" => "Fjerde besked",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Gem ændringerne i {}?",
        "{} already exists.\nDo you want to replace it?" => "{} findes allerede.\nVil du erstatte den?",
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nStien blev ikke fundet.\nTjek, at stien er rigtig."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nFilen blev ikke fundet.\nTjek, at filnavnet er rigtigt."
        }
        "Nothing to fit" => "Intet at tilpasse",
        "Your widget is already fit to any Windows screen" => "Din opfindelse passer allerede til alle Windows-skærme",
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Vil du virkelig markere alle gåder som uløste?\nDet kan ikke fortrydes\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Filen WIDGET.SLF kan ikke findes\nDen skal ligge i samme mappe som Widget Workshop\n"
        }
        "There was an error while recording sound" => "Der skete en fejl under optagelsen af lyden",
        "Can`t open file" => "Filen kan ikke åbnes",
        "Bad file format" => "Forkert filformat",
        "Can't import non-8 bit sound" => "Kan kun importere 8-bit-lyd",
        // The planets' captions (the Solar System; Danish names).
        "MERCURY" => "MERKUR",
        "VENUS" => "VENUS",
        "EARTH" => "JORDEN",
        "MARS" => "MARS",
        "JUPITER" => "JUPITER",
        "SATURN" => "SATURN",
        "URANUS" => "URANUS",
        "NEPTUNE" => "NEPTUN",
        "PLUTO" => "PLUTO",
        _ => return None,
    })
}
