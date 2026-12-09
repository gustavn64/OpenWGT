//! The Old English (ang) of the port's own words: Late West Saxon of
//! about 1000 (an experimental historical localization; see
//! tools/opendata/ang/GLOSSARY.md).

/// The Old English of the port's own words.
#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Gea",
        "&No" => "&Nese",
        "&Retry" => "Cunna &eft",
        "Cancel" => "Forlæt",
        // The common file dialogs.
        "Load widget" => "Hlad searu",
        "Save Widget as" => "Heald þæt searu swa",
        "Download widget" => "Hlad searu of nette",
        "Import from self-running widget" => "Inlæd of sylfgangendum searwe",
        "Save Into Stand Alone Widget" => "Heald on anstandendum searwe",
        "Import from Wave format file" => "Inlæd of sweggewrite (Wave)",
        "Saved widgets (*.wgt)" => "Gehealden searu (*.wgt)",
        "Self running widgets (*.exe)" => "Sylfgangende searu (*.exe)",
        "Wave files (*.wav)" => "Sweggewritu (*.wav)",
        "Save &in:" => "Heald &in:",
        "Look &in:" => "Loca &on:",
        "File &name:" => "Gewrites &nama:",
        "Save as &type:" => "Heald swa &cynn:",
        "Files of &type:" => "Gewrita &cynn:",
        "&Save" => "&Heald",
        "&Open" => "&Opena",
        "Widget Workshop CD" => "Widget Workshop-disc",
        "untitled.wgt" => "namleas.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Ne mæg ic findan þæt fultumgewrit\nHit sceal beon on þam ylcan fætelse þe Widget Workshop on is, and hatan WIDGET.HLP"
        }
        "&Contents" => "&Innung",
        "&Index" => "&Getæl",
        "I&ndex" => "Ge&tæl",
        "&Back" => "&Eft",
        "&Print" => "Þ&rycing",
        "Windows Help" => "Windows-fultum",
        "Help Topics: {}" => "Fultumes cwidas: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Writ þa forman stafas þæs wordes þe þu secst."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Drep þæt word on þam getæle þe þu wilt, and drep þonne Ætyw."
        }
        "&Display" => "Æt&yw",
        // The port's Settings window.
        "Settings" => "Gesetnessa",
        "UI scale" => "Micelnes",
        "&Automatic (the display's)" => "&Sylfwilles (þæs sceawbredes)",
        "&Enhancements" => "&Eacan",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "Seo dæla cyst ætywþ eall fæc togædere; eagþyrlu beoþ ealle getogen."
        }
        "&Full screen" => "&Eall sceawbred",
        "&Change CD..." => "&Wrixl disc...",
        "Play &without the CD" => "&Plega butan disce",
        "&Language:" => "&Geþeode:",
        "Language: the CD's ({})" => "Geþeode: þæs disces ({})",
        "{} (experimental)" => "{} (fandung)",
        "Close" => "Beluc",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Heald and &læd ut",
        "&Download a Widget..." => "Hlad sea&ru of nette...",
        "Open Widget &Link\tCtrl+V" => "Opena searwes hlen&can\tCtrl+V",
        "Copy Lin&k to Widget" => "A&writ hlencan to searwe",
        "&Settings..." => "&Gesetnessa...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "S&meagendlic tol",
        "&Debug" => "&Smeagung",
        "&Pause\tF6" => "&Rest\tF6",
        "&Step 1 Tick\tF7" => "&Ga 1 slege\tF7",
        "Step 1 S&econd" => "Ga 1 &bearhtm",
        "&Normal Speed" => "Gewunelic swi&ftnes",
        "Slow Motion &1/2" => "Slaw fær &1/2",
        "Slow Motion 1/&4" => "Slaw fær 1/&4",
        "Slow Motion 1/1&0" => "Slaw fær 1/1&0",
        "Slow Motion 1/&60" => "Slaw fær 1/&60",
        "Stop Sc&ripts" => "St&ille bebodgewritu",
        "tick {}" => "slege {}",
        "paused" => "gerest",
        "changed, unread" => "awended, ungeræd",
        "Script: {}" => "Bebodgewrit: {}",
        "&Apply" => "&Freme",
        "{}: the script is applied." => "{}: þæt bebodgewrit is gefremed.",
        "&Vim keys in the script editor" => "&Vim-cæga þæs bebodgewrites betendes",
        "&External editor" => "&Uteweard betend",
        "{}: saved there, it comes back here." => "{}: gehealden þær, hit cymþ hider eft.",
        "{} changed: read again." => "{} wæs awended: eft geræd.",
        "on" => "on",
        "off" => "of",
        "picture {}" => "biliþ {}",
        "sound {} s" => "sweg {} s",
        "no object" => "nan þing",
        "&Console\tF8" => "&Cwidbred\tF8",
        "&Graph" => "&Stricwrit",
        "&Watch List" => "&Weardtalu",
        "Graph" => "Stricwrit",
        "Watch List" => "Weardtalu",
        "Follow" => "Folga",
        "ticks/pixel" => "slegas/prica",
        "pixels/tick" => "prican/slege",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Drep mid þam swiðran muscnæpe on wir, cnottan oþþe dæl, and ceos þonne Ætyw stricwrit."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Drep mid þam swiðran muscnæpe on wir, cnottan oþþe dæl to weardienne, oþþe to healdenne þone ryne þonne hit went."
        }
        "Probes" => "Fandunga",
        "Watches" => "Wearda",
        "Breakpoints" => "Brycestowa",
        "{} changes" => "{} wendinga",
        "when" => "þonne",
        "held {}" => "heold {}",
        "probes" => "fandunga",
        "watches" => "wearda",
        "breakpoints" => "brycestowa",
        "at most {} {}" => "ne ma þonne {} {}",
        "Held at tick {}: {}" => "Gehealden æt slege {}: {}",
        "Show &Graph" => "Ætyw &stricwrit",
        "Add &Probe" => "&Ec fandunge",
        "&Watch" => "&Wearda",
        "&Break When Changes" => "&Brec þonne hit went",
        "&Name This Part..." => "&Nemn þisne dæl...",
        "&Copy Reference" => "&Awrit tæcnunge",
        "&Timeline" => "&Tidline",
        "Timeline" => "Tidline",
        "tick {} / {}" => "slege {} / {}",
        "tick {} of {}" => "slege {} þara {}",
        "too long to go back in" => "to lang to faranne on bæc",
        "GO to record a run" => "Drep GA to awritenne ryne",
        "The run is too long to go back in; the timeline stops." => {
            "Se ryne is to lang to faranne on bæc; seo tidline geswicþ."
        }
        "nothing is recorded yet: GO first" => "naht nis gyt awriten: drep GA ærest",
        "the run was too long to go back in" => "se ryne wæs to lang to faranne on bæc",
        "the widget changed since that run" => "þæt searu is awended æfter þam ryne",
        "Console" => "Cwidbred",
        "Stop" => "Stand",
        "runs" => "yrnþ",
        "waits" => "bidaþ",
        "line" => "line",
        "Scripts stopped." => "Þa bebodgewritu stodon.",
        "A script is running; try again when it waits." => {
            "Bebodgewrit yrnþ; cunna eft þonne hit bidaþ."
        }
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: her nis nan {} þe hit drifan mæge.",
        "not in the widget" => "na on þam searwe",
        "{} is no longer in the widget." => "{} nis na leng on þam searwe.",
        "{} is in the widget now; it is saved with it." => {
            "{} is nu on þam searwe; hit biþ mid him gehealden."
        }
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} gehladen ({} linan): his ræw her bufan drifþ hit oþþe hylt hit on þam searwe."
        }
        "{}: not a text file." => "{}: nis na wordgewrit.",
        "Keep" => "Hafa",
        "There is no language here for scripted parts." => {
            "Her nis nan gereord for bebodgewritdælum."
        }
        "{} is the script of part #{} now." => "{} is nu þæt bebodgewrit þæs dæles #{}.",
        "part" => "dæl",
        "not allowed" => "ne alyfed",
        "This widget comes with scripts." => "Þis searu hæfþ bebodgewritu mid him.",
        "&Show" => "Æt&yw",
        "&Run" => "&Drif",
        "&Don't run" => "&Ne drif",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Þæs searwes bebodgewritu standaþ her bufan; nan of him ne yrnþ ær þu hit onginne."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => {
            "Hlenca to {} liþ on þam hordbrede ({} stafa)."
        }
        "the widget" => "þam searwe",
        "The link could not be copied." => "Man ne meahte þone hlencan awritan.",
        "The clipboard holds no link to a widget." => "Þæt hordbred hæfþ nænne hlencan to searwe.",
        "That link holds no widget." => "Se hlenca hæfþ nan searu.",
        "The widget could not be downloaded." => "Man ne meahte þæt searu of nette hladan.",
        // Choosing the CD natively (the widget crate's `pick`), and starting
        // again.
        "Choose the Widget Workshop CD image" => "Ceos þæs Widget Workshop-disces anlicnesse",
        "CD image" => "Disces anlicnes",
        "All files" => "Ealle gewritu",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Þæt nis na anlicnes þæs Widget Workshop-disces ({}). Ceos oþre."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} nis na anlicnes þæs Widget Workshop-disces ({}). Læt oþre feallan."
        }
        "no WWGADGET.DLL on it" => "nis WWGADGET.DLL þæron",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Læt feallan þæs plegan disces anlicnesse (.iso) on þis eagþyrl, oþþe fætels mid his gewritum."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Her nis nan gewrita eagþyrl þe þu hie mid ceosan mihte (nan xdg-desktop-portal, nan zenity)."
        }
        "Esc goes back to the game." => "Esc gæþ eft to þam plegan.",
        "OpenWGT didn't start again: {}" => "OpenWGT ne ongan eft: {}",
        "OpenWGT stopped: {}" => "OpenWGT geswac: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Ic ræde þæs disces anlicnesse…",
        "The CD image didn't read: {}." => "Man ne meahte þæs disces anlicnesse rædan: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Seo disces anlicnes nis na Widget Workshopes: heo næfþ WWGADGET.DLL."
        }
        "That file doesn't open as a CD image: {}." => {
            "Þæt gewrit ne openaþ swa disces anlicnes: {}."
        }
        // The parts' first words, the original's code's.
        "Label" => "Writ",
        "Message One" => "Forme ærende",
        "Message Two" => "Oþer ærende",
        "Message Three" => "Þridde ærende",
        "Message Four" => "Feorðe ærende",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Wilt þu healdan þa wendinga on {}?",
        "{} already exists.\nDo you want to replace it?" => {
            "{} is ær gewriten.\nWilt þu hit wrixlan?"
        }
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nMan ne fand þone weg.\nSceawa þæt se weg riht sy."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nMan ne fand þæt gewrit.\nSceawa þæt þæs gewrites nama riht sy."
        }
        "Nothing to fit" => "Naht to gefegenne",
        "Your widget is already fit to any Windows screen" => {
            "Þin searu is ær gefeged to ælcum Windows-sceawbrede"
        }
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Wilt þu soðlice mearcian ealle rædelsas swa unarædde?\nNe mæg man þis undon\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Ne mæg ic findan þæt gewrit WIDGET.SLF\nHit sceal beon on þam ylcan fætelse þe Widget Workshop on is\n"
        }
        "There was an error while recording sound" => "Gedwola wearþ þa þa man sweg awrat",
        "Can`t open file" => "Ne mæg man þæt gewrit openian",
        "Bad file format" => "Yfel gewrites hiw",
        "Can't import non-8 bit sound" => "Man mæg inlædan 8-bita sweg ana",
        // The planets' captions (the Solar System; Latin names in Old English
        // spelling, Eorþe for the Earth).
        "MERCURY" => "MERCURIUS",
        "VENUS" => "VENUS",
        "EARTH" => "EORÞE",
        "MARS" => "MARS",
        "JUPITER" => "IUPITER",
        "SATURN" => "SATURNUS",
        "URANUS" => "URANUS",
        "NEPTUNE" => "NEPTUNUS",
        "PLUTO" => "PLUTO",
        _ => return None,
    })
}
