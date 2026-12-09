//! Norwegian Bokmål (`nb`): the port's own words in Bokmål, after the
//! Norwegian OpenWDATA's glossary (`tools/opendata/nb/GLOSSARY.md`).
//! There was never a Norwegian edition; Windows' Norwegian for the plain
//! words Windows said. The game says "du"; commands are imperatives.

/// The Norwegian Bokmål of the port's own words.
#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Ja",
        "&No" => "&Nei",
        "&Retry" => "&Prøv igjen",
        "Cancel" => "Avbryt",
        // The common file dialogs.
        "Load widget" => "Åpne oppfinnelse",
        "Save Widget as" => "Lagre oppfinnelsen som",
        "Download widget" => "Last ned oppfinnelse",
        "Import from self-running widget" => "Importer frittstående oppfinnelse",
        "Save Into Stand Alone Widget" => "Lagre som frittstående oppfinnelse",
        "Import from Wave format file" => "Importer fra lydfil (Wave)",
        "Saved widgets (*.wgt)" => "Lagrede oppfinnelser (*.wgt)",
        "Self running widgets (*.exe)" => "Frittstående oppfinnelser (*.exe)",
        "Wave files (*.wav)" => "Lydfiler (*.wav)",
        "Save &in:" => "Lagre &i:",
        "Look &in:" => "Søk &i:",
        "File &name:" => "Fil&navn:",
        "Save as &type:" => "Lagre som fil&type:",
        "Files of &type:" => "Fil&type:",
        "&Save" => "&Lagre",
        "&Open" => "&Åpne",
        "Widget Workshop CD" => "Widget Workshop-CD-en",
        "untitled.wgt" => "navnløs.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Finner ikke hjelpefilen\nDen skal ligge i samme mappe som Widget Workshop og hete WIDGET.HLP"
        }
        "&Contents" => "&Innhold",
        "&Index" => "&Register",
        "I&ndex" => "Re&gister",
        "&Back" => "&Tilbake",
        "&Print" => "Skriv &ut",
        "Windows Help" => "Windows Hjelp",
        "Help Topics: {}" => "Hjelpeemner: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Skriv de første bokstavene i ordet du leter etter."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Klikk på ordet du vil se, og klikk deretter på Vis."
        }
        "&Display" => "&Vis",
        // The port's Settings window.
        "Settings" => "Innstillinger",
        "UI scale" => "Skala",
        "&Automatic (the display's)" => "&Automatisk (skjermens)",
        "&Enhancements" => "Forb&edringer",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "Verktøykassen viser en hel fane om gangen; vinduer dras i sin helhet."
        }
        "&Full screen" => "&Fullskjerm",
        "&Change CD..." => "&Bytt CD...",
        "Play &without the CD" => "Spill &uten CD-en",
        "&Language:" => "&Språk:",
        "Language: the CD's ({})" => "Språk: CD-ens ({})",
        "{} (experimental)" => "{} (eksperimentell)",
        "Close" => "Lukk",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Lagre for nedlas&ting",
        "&Download a Widget..." => "Last ned en &oppfinnelse...",
        "Open Widget &Link\tCtrl+V" => "Åpne oppfinnelseslen&ke\tCtrl+V",
        "Copy Lin&k to Widget" => "Ko&pier lenke til oppfinnelsen",
        "&Settings..." => "&Innstillinger...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "Feilsøkings&verktøy",
        "&Debug" => "Feil&søk",
        "&Pause\tF6" => "&Pause\tF6",
        "&Step 1 Tick\tF7" => "&Fram 1 tikk\tF7",
        "Step 1 S&econd" => "Fram 1 s&ekund",
        "&Normal Speed" => "&Normal fart",
        "Slow Motion &1/2" => "Sakte film &1/2",
        "Slow Motion 1/&4" => "Sakte film 1/&4",
        "Slow Motion 1/1&0" => "Sakte film 1/1&0",
        "Slow Motion 1/&60" => "Sakte film 1/&60",
        "Stop Sc&ripts" => "Stopp sk&ript",
        "tick {}" => "tikk {}",
        "paused" => "pauset",
        "changed, unread" => "endret, ulest",
        "Script: {}" => "Skript: {}",
        "&Apply" => "&Bruk",
        "{}: the script is applied." => "{}: skriptet er tatt i bruk.",
        "&Vim keys in the script editor" => "Vim-&taster i skripteditoren",
        "&External editor" => "&Ekstern editor",
        "{}: saved there, it comes back here." => "{}: når du lagrer der, kommer det hit.",
        "{} changed: read again." => "{} er endret: lest inn på nytt.",
        "on" => "på",
        "off" => "av",
        "picture {}" => "bilde {}",
        "sound {} s" => "lyd {} s",
        "no object" => "ikke noe objekt",
        "&Console\tF8" => "&Konsoll\tF8",
        "&Graph" => "&Graf",
        "&Watch List" => "&Overvåkingsliste",
        "Graph" => "Graf",
        "Watch List" => "Overvåkingsliste",
        "Follow" => "Følg",
        "ticks/pixel" => "tikk/piksel",
        "pixels/tick" => "piksler/tikk",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Høyreklikk på en ledning, en kontakt eller en del, og velg Vis graf."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Høyreklikk på en ledning, en kontakt eller en del for å overvåke den, eller for å stoppe kjøringen når den endres."
        }
        "Probes" => "Målepunkter",
        "Watches" => "Overvåkinger",
        "Breakpoints" => "Stoppunkter",
        "{} changes" => "{} endringer",
        "when" => "når",
        "held {}" => "stoppet {}",
        "probes" => "målepunkter",
        "watches" => "overvåkinger",
        "breakpoints" => "stoppunkter",
        "at most {} {}" => "høyst {} {}",
        "Held at tick {}: {}" => "Stoppet ved tikk {}: {}",
        "Show &Graph" => "Vis &graf",
        "Add &Probe" => "Legg til &målepunkt",
        "&Watch" => "&Overvåk",
        "&Break When Changes" => "&Stopp når den endres",
        "&Name This Part..." => "&Navngi delen...",
        "&Copy Reference" => "&Kopier referanse",
        "&Timeline" => "&Tidslinje",
        "Timeline" => "Tidslinje",
        "tick {} / {}" => "tikk {} / {}",
        "tick {} of {}" => "tikk {} av {}",
        "too long to go back in" => "for lang til å gå tilbake i",
        "GO to record a run" => "Trykk START for å ta opp en kjøring",
        "The run is too long to go back in; the timeline stops." => {
            "Kjøringen er for lang til å gå tilbake i; tidslinjen stopper."
        }
        "nothing is recorded yet: GO first" => "ingenting er tatt opp ennå: trykk START først",
        "the run was too long to go back in" => "kjøringen var for lang til å gå tilbake i",
        "the widget changed since that run" => "oppfinnelsen er endret siden den kjøringen",
        "Console" => "Konsoll",
        "Stop" => "Stopp",
        "runs" => "kjører",
        "waits" => "venter",
        "line" => "linje",
        "Scripts stopped." => "Skriptene er stoppet.",
        "A script is running; try again when it waits." => "Et skript kjører; prøv igjen når det venter.",
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: her finnes ingen {} som kan kjøre det.",
        "not in the widget" => "ikke i oppfinnelsen",
        "{} is no longer in the widget." => "{} er ikke lenger i oppfinnelsen.",
        "{} is in the widget now; it is saved with it." => "{} er i oppfinnelsen nå og lagres med den.",
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} lest inn ({} linjer): raden over kjører det eller beholder det i oppfinnelsen."
        }
        "{}: not a text file." => "{}: ikke en tekstfil.",
        "Keep" => "Behold",
        "There is no language here for scripted parts." => "Her finnes det ikke noe språk for skriptdeler.",
        "{} is the script of part #{} now." => "{} er skriptet til del #{} nå.",
        "part" => "del",
        "not allowed" => "ikke tillatt",
        "This widget comes with scripts." => "Denne oppfinnelsen har skript med seg.",
        "&Show" => "&Vis",
        "&Run" => "&Kjør",
        "&Don't run" => "&Ikke kjør",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Oppfinnelsens skript står over; ingen av dem kjører før du starter det."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => "En lenke til {} ligger på utklippstavlen ({} tegn).",
        "the widget" => "oppfinnelsen",
        "The link could not be copied." => "Lenken kunne ikke kopieres.",
        "The clipboard holds no link to a widget." => "Utklippstavlen har ingen lenke til en oppfinnelse.",
        "That link holds no widget." => "Den lenken har ingen oppfinnelse i seg.",
        "The widget could not be downloaded." => "Oppfinnelsen kunne ikke lastes ned.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Velg CD-bildet av Widget Workshop",
        "CD image" => "CD-bilde",
        "All files" => "Alle filer",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Det er ikke CD-bildet av Widget Workshop ({}). Velg et annet."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} er ikke CD-bildet av Widget Workshop ({}). Slipp et annet her."
        }
        "no WWGADGET.DLL on it" => "ingen WWGADGET.DLL på det",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Slipp spillets CD-bilde (.iso) i dette vinduet, eller en mappe med filene fra CD-en."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Her finnes ingen fildialog å velge det med (verken xdg-desktop-portal eller zenity)."
        }
        "Esc goes back to the game." => "Esc går tilbake til spillet.",
        "OpenWGT didn't start again: {}" => "OpenWGT startet ikke på nytt: {}",
        "OpenWGT stopped: {}" => "OpenWGT stoppet: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Leser CD-bildet…",
        "The CD image didn't read: {}." => "CD-bildet kunne ikke leses: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Det CD-bildet er ikke fra Widget Workshop: WWGADGET.DLL mangler."
        }
        "That file doesn't open as a CD image: {}." => "Filen kan ikke åpnes som CD-bilde: {}.",
        // The parts' first words, the original's code's.
        "Label" => "Etikett",
        "Message One" => "Melding én",
        "Message Two" => "Melding to",
        "Message Three" => "Melding tre",
        "Message Four" => "Melding fire",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Lagre endringene i {}?",
        "{} already exists.\nDo you want to replace it?" => "{} finnes allerede.\nVil du erstatte den?",
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nFant ikke banen.\nKontroller at banen er riktig."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nFant ikke filen.\nKontroller at filnavnet er riktig."
        }
        "Nothing to fit" => "Ingenting å tilpasse",
        "Your widget is already fit to any Windows screen" => "Oppfinnelsen din passer allerede på alle Windows-skjermer",
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Vil du virkelig merke alle oppgaver som uløste?\nDette kan ikke angres\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Finner ikke filen WIDGET.SLF\nDen må ligge i samme mappe som Widget Workshop\n"
        }
        "There was an error while recording sound" => "Det oppstod en feil under lydopptaket",
        "Can`t open file" => "Kan ikke åpne filen",
        "Bad file format" => "Feil filformat",
        "Can't import non-8 bit sound" => "Kan bare importere 8-bits lyd",
        // The planets' captions (the Solar System; the pack's Norwegian
        // names, as in its drop-down list).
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
