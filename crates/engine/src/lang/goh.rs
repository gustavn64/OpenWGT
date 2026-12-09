//! Old High German (`goh`): the port's own words in the
//! Alemannic of St. Gallen around the year 1000, after Notker III's
//! language, in a normalized spelling with his accents (acute on short
//! stressed vowels, circumflex on long ones), after the goh OpenWDATA
//! glossary (`tools/opendata/goh/GLOSSARY.md`), which also marks the
//! modern coinages. The game says "dû".

/// The Old High German of the port's own words.
#[allow(clippy::too_many_lines, clippy::match_same_arms)] // one word for two English ones
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Jâ",
        "&No" => "&Néin",
        "&Retry" => "&Chóro áber",
        "Cancel" => "Ferlâz",
        // The common file dialogs.
        "Load widget" => "Kiziug íntûon",
        "Save Widget as" => "Kiziug pehálten álsô",
        "Download widget" => "Kiziug hólôn",
        "Import from self-running widget" => "Ûzer éinluzzemo giziuge hólôn",
        "Save Into Stand Alone Widget" => "Álsô éinluzzen giziug pehálten",
        "Import from Wave format file" => "Scál ûzer Wave-scrífte hólôn",
        "Saved widgets (*.wgt)" => "Pehaltene giziuga (*.wgt)",
        "Self running widgets (*.exe)" => "Éinluzze giziuga (*.exe)",
        "Wave files (*.wav)" => "Wave-scrífte (*.wav)",
        "Save &in:" => "&Wâr behálten:",
        "Look &in:" => "&Wâr sûochen:",
        "File &name:" => "Scríft&námo:",
        "Save as &type:" => "Pehált álsô &slahta:",
        "Files of &type:" => "Scríft&slahta:",
        "&Save" => "&Pehált",
        "&Open" => "Ín&tûo",
        "Widget Workshop CD" => "Widget Workshop-scîba",
        "untitled.wgt" => "ungenámôt.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Ih ne fíndo dîa hélfascríft\nSî sól lígen in démo sélben scrîne sô Widget Workshop únde héizen WIDGET.HLP"
        }
        "&Contents" => "&Ráchâ",
        "&Index" => "&Wórtzála",
        "I&ndex" => "Wórt&zála",
        "&Back" => "&Wíder",
        "&Print" => "Ûz&scrîb",
        "Windows Help" => "Windows-hélfa",
        "Help Topics: {}" => "Hélfo ráchâ: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Scrîb tîe êristen bûohstába des wórtes, táz tû sûochest."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Chlápho dáz wórt, táz tû wíle, únde dára nâh Zéigo."
        }
        "&Display" => "&Zéigo",
        // The port's Settings window.
        "Settings" => "Kesézzeda",
        "UI scale" => "Mâza",
        "&Automatic (the display's)" => "&Sélbo (tes spîegeles)",
        "&Enhancements" => "&Pézzerunga",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "Tér téilchásto zéigôt éin gánz fáh ze éinemo mâle; fénster zíehent sih kánz."
        }
        "&Full screen" => "&Kánzêr spîegel",
        "&Change CD..." => "&Wéhselo scîbûn...",
        "Play &without the CD" => "Spílo â&ne scîbûn",
        "&Language:" => "Sprâ&cha:",
        "Language: the CD's ({})" => "Sprâcha: téro scîbûn ({})",
        "Close" => "Peslíuz",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Pehált ze &hólônne",
        "&Download a Widget..." => "&Hólo éinen giziug...",
        "Open Widget &Link\tCtrl+V" => "Íntûo giziuges &pánt\tCtrl+V",
        "Copy Lin&k to Widget" => "Sc&rîb kiziuges pánt ába",
        "&Settings..." => "&Kesézzeda...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "&Írresûocha",
        "&Debug" => "&Írresûocha",
        "&Pause\tF6" => "&Rásto\tF6",
        "&Step 1 Tick\tF7" => "&Fúre 1 slág\tF7",
        "Step 1 S&econd" => "Fúre 1 s&écunda",
        "&Normal Speed" => "&Kewóniu snélli",
        "Slow Motion &1/2" => "Lángsamo &1/2",
        "Slow Motion 1/&4" => "Lángsamo 1/&4",
        "Slow Motion 1/1&0" => "Lángsamo 1/1&0",
        "Slow Motion 1/&60" => "Lángsamo 1/&60",
        "Stop Sc&ripts" => "Kestílle gebó&t",
        "tick {}" => "slág {}",
        "paused" => "rástôt",
        "changed, unread" => "kewéhselôt, ungelésen",
        "Script: {}" => "Kebót: {}",
        "&Apply" => "&Wírche",
        "{}: the script is applied." => "{}: táz kebót íst kewórht.",
        "&Vim keys in the script editor" => "&Vim-chnópha in démo gebótscrîbâre",
        "&External editor" => "Ánderêr scrîbâ&ri",
        "{}: saved there, it comes back here." => "{}: pehéltest tû íz târ, sô chúmet íz hára.",
        "{} changed: read again." => "{} gewéhselôt: áber gelésen.",
        "on" => "ána",
        "off" => "ába",
        "picture {}" => "pílde {}",
        "sound {} s" => "scál {} s",
        "no object" => "nehéin díng",
        "&Console\tF8" => "&Wórtbret\tF8",
        "&Graph" => "Zála&bílde",
        "&Watch List" => "Wárta&zála",
        "Graph" => "Zálabílde",
        "Watch List" => "Wártazála",
        "Follow" => "Fólge",
        "ticks/pixel" => "slága/stúpf",
        "pixels/tick" => "stúpfa/slág",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Chlápho mit téro zésewûn éinen drât, éinen chnóden álde éinen téil, tára nâh Zéigo zálabílde."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Chlápho mit téro zésewûn éinen drât, éinen chnóden álde éinen téil, táz tû sîn wártêst, álde dáz tér lóuf stánde, sô ér sih wéhselôt."
        }
        "Probes" => "Méz-stúpfa",
        "Watches" => "Wártâ",
        "Breakpoints" => "Stánt-stúpfa",
        "{} changes" => "{} wéhsela",
        "when" => "wénne",
        "held {}" => "kestánden {}",
        "probes" => "méz-stúpfa",
        "watches" => "wártâ",
        "breakpoints" => "stánt-stúpfa",
        "at most {} {}" => "zemêiste {} {}",
        "Held at tick {}: {}" => "Kestánden in démo slége {}: {}",
        "Show &Graph" => "Zéigo &zálabílde",
        "Add &Probe" => "Fûoge zûo &méz-stúpf",
        "&Watch" => "&Wárte",
        "&Break When Changes" => "&Stánt, sô ér sih wéhselôt",
        "&Name This Part..." => "&Námo dísen téil...",
        "&Copy Reference" => "Scrîb &zéichen ába",
        "&Timeline" => "Zîtzî&la",
        "Timeline" => "Zîtzîla",
        "tick {} / {}" => "slág {} / {}",
        "tick {} of {}" => "slág {} fóne {}",
        "too long to go back in" => "ze láng ze wíderfárenne",
        "GO to record a run" => "LÓUF, sô wírdet tér lóuf kescríben",
        "The run is too long to go back in; the timeline stops." => {
            "Tér lóuf íst ze láng ze wíderfárenne; tíu zîtzîla hábet énde."
        }
        "nothing is recorded yet: GO first" => "nóh níeht íst kescríben: êrest LÓUF",
        "the run was too long to go back in" => "tér lóuf wás ze láng ze wíderfárenne",
        "the widget changed since that run" => "tér giziug hábet sih kewéhselôt sîd témo lóufe",
        "Console" => "Wórtbret",
        "Stop" => "Stánt",
        "runs" => "lóufet",
        "waits" => "pîtet",
        "line" => "zîla",
        "Scripts stopped." => "Tíu gebót sínt kestíllet.",
        "A script is running; try again when it waits." => "Éin gebót lóufet; chóro áber, sô íz pîtet.",
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: hîer ne íst nehéin {}, tér íz lóufen lâze.",
        "not in the widget" => "níeht in démo giziuge",
        "{} is no longer in the widget." => "{} ne íst níeht mêr in démo giziuge.",
        "{} is in the widget now; it is saved with it." => "{} íst nû in démo giziuge únde wírdet mit ímo behálten.",
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} gelésen ({} zîlûn): sîn zîla óbe lâzet íz lóufen álde behéltet íz in démo giziuge."
        }
        "{}: not a text file." => "{}: nehéin wórtscríft.",
        "Keep" => "Pehált",
        "There is no language here for scripted parts." => "Hîer ne íst nehéin sprâcha fúre gebótetéila.",
        "{} is the script of part #{} now." => "{} íst nû dáz kebót tes téiles #{}.",
        "part" => "téil",
        "not allowed" => "níeht erlóubet",
        "This widget comes with scripts." => "Tísêr giziug prínget kebót mit ímo.",
        "&Show" => "&Zéigo",
        "&Run" => "&Lâz lóufen",
        "&Don't run" => "Ne lâz &níeht lóufen",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Tes kiziuges kebót stânt óbe gescríben; nehéinez lóufet, êr dû íz pegínnêst."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => "Éin bánt ze {} lît in démo behaltnísse ({} bûohstába).",
        "the widget" => "témo giziuge",
        "The link could not be copied." => "Táz pánt ne máhta níeht ába gescríben wérden.",
        "The clipboard holds no link to a widget." => "Táz pehaltnísse ne hábet nehéin bánt ze éinemo giziuge.",
        "That link holds no widget." => "In démo bánte ne íst nehéin giziug.",
        "The widget could not be downloaded." => "Tér giziug ne máhta níeht kehólôt wérden.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Chíus téro Widget Workshop-scîbûn bílde",
        "CD image" => "Scîbûn bílde",
        "All files" => "Álle scrífte",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Táz ne íst níeht Widget Workshopes scîbûn bílde ({}). Chíus éin ánderez."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} ne íst níeht Widget Workshopes scîbûn bílde ({}). Lâz éin ánderez hára fállen."
        }
        "no WWGADGET.DLL on it" => "târ ne íst nehéin WWGADGET.DLL ána",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Lâz tes spíles scîbûn bílde (.iso) ûf tíz fénster fállen, álde éin scrîni mit sînên scríften."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Hîer ne íst nehéin scríftfénster, târ mit tû íz chíesêst (nehéin xdg-desktop-portal, nehéin zenity)."
        }
        "Esc goes back to the game." => "Esc kât wíder ze démo spíle.",
        "OpenWGT didn't start again: {}" => "OpenWGT ne begónda níeht áber: {}",
        "OpenWGT stopped: {}" => "OpenWGT stûont: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Ih lîso dáz scîbûn bílde…",
        "The CD image didn't read: {}." => "Táz scîbûn bílde ne líez sih níeht lésen: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Táz scîbûn bílde ne íst níeht Widget Workshopes: íz ne hábet nehéin WWGADGET.DLL."
        }
        "That file doesn't open as a CD image: {}." => "Tíu scríft ne mág man níeht álsô scîbûn bílde íntûon: {}.",
        // The parts' first words, the original's code's.
        "Label" => "Zéichen",
        "Message One" => "Pótescáft éin",
        "Message Two" => "Pótescáft zwô",
        "Message Three" => "Pótescáft trîo",
        "Message Four" => "Pótescáft fîer",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Sól ih tíe wéhsela in {} behálten?",
        "{} already exists.\nDo you want to replace it?" => "{} íst jû dâr.\nWíle dû íz wéhselôn?",
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nTér wég ne wárd níeht fúnden.\nChíus, úbe dér wég réht íst."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nTíu scríft ne wárd níeht fúnden.\nChíus, úbe dér scríftnámo réht íst."
        }
        "Nothing to fit" => "Níeht ze gefûogenne",
        "Your widget is already fit to any Windows screen" => "Tîn giziug kât jû in îogelîchen Windows-spîegel",
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Wíle dû wârlîcho álle râtiscâ álsô ungelôsto zéichenen?\nTáz ne mág man níeht wíder tûon\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Ih ne fíndo dîa scríft WIDGET.SLF\nSî mûoz lígen in démo sélben scrîne sô Widget Workshop\n"
        }
        "There was an error while recording sound" => "Tô dér scál gescríben wárd, kescáh éin írretûom",
        "Can`t open file" => "Tîa scríft ne mág ih níeht íntûon",
        "Bad file format" => "Úbeliu scríftslahta",
        "Can't import non-8 bit sound" => "Ih ne mág níeht hólôn wán 8-bit-scál",
        // The planets' captions (the Solar System): their Latin names, as
        // a Latin-schooled writer of 1000 would give them, and the native
        // ÉRDA for the Earth.
        "MERCURY" => "MERCURIUS",
        "VENUS" => "VENUS",
        "EARTH" => "ÉRDA",
        "MARS" => "MARS",
        "JUPITER" => "JUPITER",
        "SATURN" => "SATURNUS",
        "URANUS" => "URANUS",
        "NEPTUNE" => "NEPTUNUS",
        "PLUTO" => "PLUTO",
        _ => return None,
    })
}
