//! Middle High German (`gmh`, experimental): the port's own words in
//! a normalized Middle High German of about 1200, after the glossary
//! `tools/opendata/gmh/GLOSSARY.md`. The game says "dû"; words for
//! things the language had no word for are coinages, marked there.

/// The Middle High German of the port's own words.
#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Jâ",
        "&No" => "&Nein",
        "&Retry" => "&Versuoche aber",
        "Cancel" => "Lâ stân",
        // The common file dialogs.
        "Load widget" => "Lade einen vunt",
        "Save Widget as" => "Behalt den vunt als",
        "Download widget" => "Hol einen vunt her abe",
        "Import from self-running widget" => "Nim ûz einem lëdigen vunde",
        "Save Into Stand Alone Widget" => "Behalt als lëdigen vunt",
        "Import from Wave format file" => "Nim ûz einem schalbriefe (Wave)",
        "Saved widgets (*.wgt)" => "Behaltene vünde (*.wgt)",
        "Self running widgets (*.exe)" => "Lëdige vünde (*.exe)",
        "Wave files (*.wav)" => "Schalbrieve (*.wav)",
        "Save &in:" => "Behalt &in:",
        "Look &in:" => "Suoche &in:",
        "File &name:" => "Des briefes &name:",
        "Save as &type:" => "Behalt als &art:",
        "Files of &type:" => "Brieve der &art:",
        "&Save" => "&Behalt",
        "&Open" => "&Tuo ûf",
        "Widget Workshop CD" => "Diu schîbe von Widget Workshop",
        "untitled.wgt" => "namelôs.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Ich vinde den hëlfebrief niht\nEr sol in der sëlben laden ligen als Widget Workshop unde WIDGET.HLP heizen"
        }
        "&Contents" => "&Wëgewîser",
        "&Index" => "&Register",
        "I&ndex" => "Re&gister",
        "&Back" => "&Wider",
        "&Print" => "&Schrîp ûz",
        "Windows Help" => "Windows-hëlfe",
        "Help Topics: {}" => "Hëlfe: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Schrîp die êrsten buochstaben des wortes, daz dû suochest."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Drücke daz wort, daz dû wilt, unde dar nâch Zeige."
        }
        "&Display" => "&Zeige",
        // The port's Settings window.
        "Settings" => "Ordenunge",
        "UI scale" => "Groeze",
        "&Automatic (the display's)" => "&Sëlbe (des spiegels)",
        "&Enhancements" => "&Bezzerunge",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "Der schrîn zeiget ein ganzez vach ze mâle; vënster ziuhet man ganz."
        }
        "&Full screen" => "&Ganzer spiegel",
        "&Change CD..." => "&Wëhsel die schîbe...",
        "Play &without the CD" => "Spil &âne die schîbe",
        "&Language:" => "&Sprâche:",
        "Language: the CD's ({})" => "Sprâche: der schîben ({})",
        "{} (experimental)" => "{} (ein versuoch)",
        "Close" => "Tuo zuo",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Behalt ze abe&laden",
        "&Download a Widget..." => "&Hol einen vunt her abe...",
        "Open Widget &Link\tCtrl+V" => "Tuo &daz vuntbant ûf\tCtrl+V",
        "Copy Lin&k to Widget" => "&Schrîp daz vuntbant abe",
        "&Settings..." => "&Ordenunge...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "&Gebresten-geziuc",
        "&Debug" => "&Gebresten",
        "&Pause\tF6" => "&Ruowe\tF6",
        "&Step 1 Tick\tF7" => "&Trit 1 slac\tF7",
        "Step 1 S&econd" => "Trit 1 sëcun&de",
        "&Normal Speed" => "&Gemeiniu snëlle",
        "Slow Motion &1/2" => "Træge &1/2",
        "Slow Motion 1/&4" => "Træge 1/&4",
        "Slow Motion 1/1&0" => "Træge 1/1&0",
        "Slow Motion 1/&60" => "Træge 1/&60",
        "Stop Sc&ripts" => "&Stille die schrifte",
        "tick {}" => "slac {}",
        "paused" => "ruowet",
        "changed, unread" => "gewandelt, ungelësen",
        "Script: {}" => "Schrift: {}",
        "&Apply" => "&Nim an",
        "{}: the script is applied." => "{}: diu schrift ist an genomen.",
        "&Vim keys in the script editor" => "&Vim-knöpfe in der schrift",
        "&External editor" => "&Vremder schrîbære",
        "{}: saved there, it comes back here." => "{}: behalt ez dort, sô kumt ez her wider.",
        "{} changed: read again." => "{} wandelte sich: aber gelësen.",
        "on" => "an",
        "off" => "ûz",
        "picture {}" => "bilde {}",
        "sound {} s" => "schal {} s",
        "no object" => "kein dinc",
        "&Console\tF8" => "Ges&præche\tF8",
        "&Graph" => "&Linie",
        "&Watch List" => "&Huotezëdel",
        "Graph" => "Linie",
        "Watch List" => "Huotezëdel",
        "Follow" => "Volge",
        "ticks/pixel" => "slege/punct",
        "pixels/tick" => "puncte/slac",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Drücke mit dem rëhten mûsknopfe einen drât, einen knoden oder ein stücke, dar nâch Zeige die linie."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Drücke mit dem rëhten mûsknopfe einen drât, einen knoden oder ein stücke, daz dû ez behüetest oder daz der louf stille stê, swenne ez sich wandelt."
        }
        "Probes" => "Mëzpuncte",
        "Watches" => "Huoten",
        "Breakpoints" => "Haltpuncte",
        "{} changes" => "{} wandel",
        "when" => "swenne",
        "held {}" => "hielt {}",
        "probes" => "mëzpuncte",
        "watches" => "huoten",
        "breakpoints" => "haltpuncte",
        "at most {} {}" => "ze meiste {} {}",
        "Held at tick {}: {}" => "Gehalten bî slage {}: {}",
        "Show &Graph" => "Zeige die &linie",
        "Add &Probe" => "Setze einen &mëzpunct",
        "&Watch" => "&Behüete",
        "&Break When Changes" => "&Halt, sô ez sich wandelt",
        "&Name This Part..." => "&Nenne diz stücke...",
        "&Copy Reference" => "Schrîp die &wîsunge abe",
        "&Timeline" => "&Zîtvaden",
        "Timeline" => "Zîtvaden",
        "tick {} / {}" => "slac {} / {}",
        "tick {} of {}" => "slac {} von {}",
        "too long to go back in" => "ze lanc, dar inne wider ze gânne",
        "GO to record a run" => "Drücke LOUF, sô merke ich den louf",
        "The run is too long to go back in; the timeline stops." => {
            "Der louf ist ze lanc, dar inne wider ze gânne; der zîtvaden endet."
        }
        "nothing is recorded yet: GO first" => "noch ist niht gemerket: drücke ê LOUF",
        "the run was too long to go back in" => "der louf was ze lanc, dar inne wider ze gânne",
        "the widget changed since that run" => "der vunt wandelte sich sît dem loufe",
        "Console" => "Gespræche",
        "Stop" => "Stille",
        "runs" => "loufet",
        "waits" => "bîtet",
        "line" => "zîle",
        "Scripts stopped." => "Die schrifte stânt stille.",
        "A script is running; try again when it waits." => {
            "Ein schrift loufet; versuoche ez aber, sô si bîtet."
        }
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: hie ist kein {}, daz si loufen lâze.",
        "not in the widget" => "niht in dem vunde",
        "{} is no longer in the widget." => "{} ist niht mêr in dem vunde.",
        "{} is in the widget now; it is saved with it." => {
            "{} ist nû in dem vunde; si wirt mit im behalten."
        }
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} geladen ({} zîlen): ir rîhe obene lât si loufen oder behaltet si in dem vunde."
        }
        "{}: not a text file." => "{}: kein schriftbrief.",
        "Keep" => "Behalt",
        "There is no language here for scripted parts." => {
            "Hie ist kein sprâche vür schriftstücke."
        }
        "{} is the script of part #{} now." => "{} ist nû diu schrift des stückes #{}.",
        "part" => "stücke",
        "not allowed" => "niht erloubet",
        "This widget comes with scripts." => "Dirre vunt bringet schrifte mit im.",
        "&Show" => "&Zeige",
        "&Run" => "Lâ &loufen",
        "&Don't run" => "Lâ &niht loufen",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Des vundes schrifte stânt obene; der deheiniu loufet, ê dû si loufen lâzest."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => {
            "Ein bant ze {} ist in dem horde ({} buochstaben)."
        }
        "the widget" => "dem vunde",
        "The link could not be copied." => "Daz bant liez sich niht abe schrîben.",
        "The clipboard holds no link to a widget." => "Der hort hât kein bant ze einem vunde.",
        "That link holds no widget." => "In dem bande ist kein vunt.",
        "The widget could not be downloaded." => "Der vunt liez sich niht her abe laden.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Kius daz schîbenbilde von Widget Workshop",
        "CD image" => "Schîbenbilde",
        "All files" => "Alle brieve",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Daz ist niht daz schîbenbilde von Widget Workshop ({}). Kius ein anderz."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} ist niht daz schîbenbilde von Widget Workshop ({}). Lâ ein anderz vallen."
        }
        "no WWGADGET.DLL on it" => "dar ûfe ist kein WWGADGET.DLL",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Lâ des spiles schîbenbilde (.iso) ûf diz vënster vallen, oder eine laden mit sînen brieven."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Hie ist kein brievevënster, dâ mite dû ez kiesest (noch xdg-desktop-portal noch zenity)."
        }
        "Esc goes back to the game." => "Esc gât wider ze dem spile.",
        "OpenWGT didn't start again: {}" => "OpenWGT begunde niht aber: {}",
        "OpenWGT stopped: {}" => "OpenWGT stuont stille: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Ich lise daz schîbenbilde…",
        "The CD image didn't read: {}." => "Daz schîbenbilde liez sich niht lësen: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Diz schîbenbilde ist niht von Widget Workshop: ez hât kein WWGADGET.DLL."
        }
        "That file doesn't open as a CD image: {}." => {
            "Der brief tuot sich niht ûf als schîbenbilde: {}."
        }
        // The parts' first words, the original's code's.
        "Label" => "Schrift",
        "Message One" => "Mære ein",
        "Message Two" => "Mære zwei",
        "Message Three" => "Mære driu",
        "Message Four" => "Mære vier",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Wilt dû den wandel an {} behalten?",
        "{} already exists.\nDo you want to replace it?" => {
            "{} ist ê dâ.\nWilt dû dar über schrîben?"
        }
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nDer wëc ist niht vunden.\nSich, ob dû den rëhten wëc gæbe."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nDer brief ist niht vunden.\nSich, ob dû des briefes rëhten namen gæbe."
        }
        "Nothing to fit" => "Hie ist niht ze rücken",
        "Your widget is already fit to any Windows screen" => {
            "Dîn vunt hât ê rûm ûf ieglîchem Windows-spiegel"
        }
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Wilt dû für wâr alliu rætsel als unerrâten zeichenen?\nDaz kanst dû niht wider nëmen\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Ich vinde den brief niht: WIDGET.SLF\nEr muoz in der sëlben laden ligen als Widget Workshop\n"
        }
        "There was an error while recording sound" => "Dô ich den schal merkte, misselanc ez",
        "Can`t open file" => "Der brief tuot sich niht ûf",
        "Bad file format" => "Des briefes gestalt ist unrëht",
        "Can't import non-8 bit sound" => "Ich nime niuwan schal mit 8 bit",
        // The planets' captions (the Solar System; the Swedish edition's,
        // with the pack's Jorden for its Tellus).
        "MERCURY" => "MERCURIUS",
        "VENUS" => "VÊNUS",
        "EARTH" => "ËRDE",
        "MARS" => "MARS",
        "JUPITER" => "JUPITER",
        "SATURN" => "SATURNUS",
        "URANUS" => "URANUS",
        "NEPTUNE" => "NEPTUNUS",
        "PLUTO" => "PLUTO",
        _ => return None,
    })
}
