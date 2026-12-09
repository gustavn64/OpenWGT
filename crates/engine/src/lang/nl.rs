//! The Dutch of the port's own words (there was no Dutch edition; the
//! player is addressed with je).

#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Ja",
        "&No" => "&Nee",
        "&Retry" => "&Opnieuw",
        "Cancel" => "Annuleren",
        // The common file dialogs.
        "Load widget" => "Uitvinding openen",
        "Save Widget as" => "Uitvinding opslaan als",
        "Download widget" => "Uitvinding downloaden",
        "Import from self-running widget" => "Zelfstandige uitvinding importeren",
        "Save Into Stand Alone Widget" => "Opslaan als zelfstandige uitvinding",
        "Import from Wave format file" => "Importeren uit geluidsbestand (Wave)",
        "Saved widgets (*.wgt)" => "Opgeslagen uitvindingen (*.wgt)",
        "Self running widgets (*.exe)" => "Zelfstandige uitvindingen (*.exe)",
        "Wave files (*.wav)" => "Geluidsbestanden (*.wav)",
        "Save &in:" => "Opslaan &in:",
        "Look &in:" => "Zoeken &in:",
        "File &name:" => "Bestands&naam:",
        "Save as &type:" => "Opslaan als &type:",
        "Files of &type:" => "Bestands&typen:",
        "&Save" => "Op&slaan",
        "&Open" => "&Openen",
        "Widget Workshop CD" => "Widget Workshop-cd",
        "untitled.wgt" => "naamloos.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Kan het helpbestand niet vinden\nHet moet in dezelfde map staan als Widget Workshop en WIDGET.HLP heten"
        }
        "&Contents" => "&Inhoud",
        "&Index" => "Inde&x",
        "I&ndex" => "I&ndex",
        "&Back" => "&Vorige",
        "&Print" => "Af&drukken",
        "Windows Help" => "Windows Help",
        "Help Topics: {}" => "Help-onderwerpen: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Typ de eerste letters van het woord dat je zoekt."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Klik op het trefwoord dat je wilt en dan op Weergeven."
        }
        "&Display" => "&Weergeven",
        // The port's Settings window.
        "Settings" => "Instellingen",
        "UI scale" => "Schaal",
        "&Automatic (the display's)" => "&Automatisch (van het scherm)",
        "&Enhancements" => "Ver&beteringen",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "De onderdelenbak toont een hele map tegelijk; vensters worden in hun geheel versleept."
        }
        "&Full screen" => "Volledig &scherm",
        "&Change CD..." => "Andere &cd...",
        "Play &without the CD" => "Spelen &zonder de cd",
        "&Language:" => "&Taal:",
        "Language: the CD's ({})" => "Taal: die van de cd ({})",
        "{} (experimental)" => "{} (experimenteel)",
        "Close" => "Sluiten",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Opslaan om te do&wnloaden",
        "&Download a Widget..." => "Een uitvinding &downloaden...",
        "Open Widget &Link\tCtrl+V" => "Uitvindings&link openen\tCtrl+V",
        "Copy Lin&k to Widget" => "Lin&k naar uitvinding kopiëren",
        "&Settings..." => "&Instellingen...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "Hulpmiddelen voor &foutopsporing",
        "&Debug" => "&Foutopsporing",
        "&Pause\tF6" => "&Pauze\tF6",
        "&Step 1 Tick\tF7" => "&Stap 1 tik\tF7",
        "Step 1 S&econd" => "Stap 1 s&econde",
        "&Normal Speed" => "&Normale snelheid",
        "Slow Motion &1/2" => "Vertraagd &1/2",
        "Slow Motion 1/&4" => "Vertraagd 1/&4",
        "Slow Motion 1/1&0" => "Vertraagd 1/1&0",
        "Slow Motion 1/&60" => "Vertraagd 1/&60",
        "Stop Sc&ripts" => "Sc&ripts stoppen",
        "tick {}" => "tik {}",
        "paused" => "gepauzeerd",
        "changed, unread" => "gewijzigd, niet ingelezen",
        "Script: {}" => "Script: {}",
        "&Apply" => "&Toepassen",
        "{}: the script is applied." => "{}: het script is toegepast.",
        "&Vim keys in the script editor" => "&Vim-toetsen in de scripteditor",
        "&External editor" => "&Externe editor",
        "{}: saved there, it comes back here." => "{}: sla je het daar op, dan komt het hier terug.",
        "{} changed: read again." => "{} is gewijzigd: opnieuw ingelezen.",
        "on" => "aan",
        "off" => "uit",
        "picture {}" => "plaatje {}",
        "sound {} s" => "geluid {} s",
        "no object" => "geen object",
        "&Console\tF8" => "&Console\tF8",
        "&Graph" => "&Grafiek",
        "&Watch List" => "&Volglijst",
        "Graph" => "Grafiek",
        "Watch List" => "Volglijst",
        "Follow" => "Volgen",
        "ticks/pixel" => "tikken/pixel",
        "pixels/tick" => "pixels/tik",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Klik met rechts op een draad, een aansluiting of een onderdeel en kies Grafiek tonen."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Klik met rechts op een draad, een aansluiting of een onderdeel om het te volgen, of om de uitvoering te onderbreken als het verandert."
        }
        "Probes" => "Meetpunten",
        "Watches" => "Volgpunten",
        "Breakpoints" => "Onderbrekingspunten",
        "{} changes" => "{} wijzigingen",
        "when" => "wanneer",
        "held {}" => "{} keer onderbroken",
        "probes" => "meetpunten",
        "watches" => "volgpunten",
        "breakpoints" => "onderbrekingspunten",
        "at most {} {}" => "hoogstens {} {}",
        "Held at tick {}: {}" => "Onderbroken bij tik {}: {}",
        "Show &Graph" => "&Grafiek tonen",
        "Add &Probe" => "&Meetpunt toevoegen",
        "&Watch" => "&Volgen",
        "&Break When Changes" => "&Onderbreken bij wijziging",
        "&Name This Part..." => "Onderdeel een &naam geven...",
        "&Copy Reference" => "Verwijzing &kopiëren",
        "&Timeline" => "&Tijdlijn",
        "Timeline" => "Tijdlijn",
        "tick {} / {}" => "tik {} / {}",
        "tick {} of {}" => "tik {} van {}",
        "too long to go back in" => "te lang om terug te spoelen",
        "GO to record a run" => "Druk op START om een uitvoering op te nemen",
        "The run is too long to go back in; the timeline stops." => {
            "De uitvoering is te lang om terug te spoelen; de tijdlijn stopt."
        }
        "nothing is recorded yet: GO first" => "er is nog niets opgenomen: eerst START",
        "the run was too long to go back in" => "de uitvoering was te lang om terug te spoelen",
        "the widget changed since that run" => "de uitvinding is sinds die uitvoering gewijzigd",
        "Console" => "Console",
        "Stop" => "Stoppen",
        "runs" => "draait",
        "waits" => "wacht",
        "line" => "regel",
        "Scripts stopped." => "Scripts gestopt.",
        "A script is running; try again when it waits." => "Er draait een script; probeer het opnieuw als het wacht.",
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: er is hier geen {} om het uit te voeren.",
        "not in the widget" => "niet in de uitvinding",
        "{} is no longer in the widget." => "{} zit niet meer in de uitvinding.",
        "{} is in the widget now; it is saved with it." => "{} zit nu in de uitvinding en wordt ermee opgeslagen.",
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} ingelezen ({} regels): met de regel hierboven voer je het uit of houd je het in de uitvinding."
        }
        "{}: not a text file." => "{}: geen tekstbestand.",
        "Keep" => "Houden",
        "There is no language here for scripted parts." => "Er is hier geen taal voor scriptonderdelen.",
        "{} is the script of part #{} now." => "{} is nu het script van onderdeel #{}.",
        "part" => "onderdeel",
        "not allowed" => "niet toegestaan",
        "This widget comes with scripts." => "Bij deze uitvinding horen scripts.",
        "&Show" => "&Tonen",
        "&Run" => "&Uitvoeren",
        "&Don't run" => "&Niet uitvoeren",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "De scripts van de uitvinding staan hierboven; geen ervan draait voordat je het start."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => "Er staat een link naar {} op het Klembord ({} tekens).",
        "the widget" => "de uitvinding",
        "The link could not be copied." => "De link kon niet worden gekopieerd.",
        "The clipboard holds no link to a widget." => "Op het Klembord staat geen link naar een uitvinding.",
        "That link holds no widget." => "Die link bevat geen uitvinding.",
        "The widget could not be downloaded." => "De uitvinding kon niet worden gedownload.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Kies de schijfkopie van Widget Workshop",
        "CD image" => "Schijfkopie",
        "All files" => "Alle bestanden",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Dat is geen schijfkopie van Widget Workshop ({}). Kies een andere."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} is geen schijfkopie van Widget Workshop ({}). Sleep een andere hierheen."
        }
        "no WWGADGET.DLL on it" => "er staat geen WWGADGET.DLL op",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Sleep de schijfkopie van het spel (.iso) naar dit venster, of een map met de bestanden van de cd."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Er is hier geen bestandsvenster om hem mee te kiezen (geen xdg-desktop-portal, geen zenity)."
        }
        "Esc goes back to the game." => "Met Esc ga je terug naar het spel.",
        "OpenWGT didn't start again: {}" => "OpenWGT kon niet opnieuw starten: {}",
        "OpenWGT stopped: {}" => "OpenWGT is gestopt: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "De schijfkopie wordt gelezen…",
        "The CD image didn't read: {}." => "De schijfkopie kon niet worden gelezen: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Die schijfkopie is niet van Widget Workshop: er staat geen WWGADGET.DLL op."
        }
        "That file doesn't open as a CD image: {}." => "Dat bestand kan niet als schijfkopie worden geopend: {}.",
        // The parts' first words, the original's code's.
        "Label" => "Label",
        "Message One" => "Bericht één",
        "Message Two" => "Bericht twee",
        "Message Three" => "Bericht drie",
        "Message Four" => "Bericht vier",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Wijzigingen in {} opslaan?",
        "{} already exists.\nDo you want to replace it?" => "{} bestaat al.\nWil je het vervangen?",
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nPad niet gevonden.\nControleer of het juiste pad is opgegeven."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nBestand niet gevonden.\nControleer of de juiste bestandsnaam is opgegeven."
        }
        "Nothing to fit" => "Niets passend te maken",
        "Your widget is already fit to any Windows screen" => "Je uitvinding past al op elk Windows-scherm",
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Wil je echt alle puzzels als onopgelost markeren?\nDit kan niet ongedaan worden gemaakt\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Kan het bestand WIDGET.SLF niet vinden\nHet moet in dezelfde map staan als Widget Workshop\n"
        }
        "There was an error while recording sound" => "Er ging iets mis bij het opnemen van geluid",
        "Can`t open file" => "Kan het bestand niet openen",
        "Bad file format" => "Ongeldige bestandsindeling",
        "Can't import non-8 bit sound" => "Kan alleen 8-bits geluid importeren",
        // The planets' captions (the Solar System; the Dutch names, as the
        // pack's Zonnestelsel texts have them).
        "MERCURY" => "MERCURIUS",
        "VENUS" => "VENUS",
        "EARTH" => "AARDE",
        "MARS" => "MARS",
        "JUPITER" => "JUPITER",
        "SATURN" => "SATURNUS",
        "URANUS" => "URANUS",
        "NEPTUNE" => "NEPTUNUS",
        "PLUTO" => "PLUTO",
        _ => return None,
    })
}
