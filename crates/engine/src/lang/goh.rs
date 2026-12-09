//! Old High German (`goh`, experimental): the port's own words in the
//! Alemannic of St. Gallen around the year 1000, after Notker III's
//! language, in a normalized spelling with his accents (acute on short
//! stressed vowels, circumflex on long ones), after the goh OpenWDATA
//! glossary (`tools/opendata/goh/GLOSSARY.md`), which also marks the
//! modern coinages. The game says "dû".

/// The Old High German of the port's own words.
#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Jâ",
        "&No" => "&Néin",
        "&Retry" => "&Chóro áber",
        "Cancel" => "Ferlâz",
        // The common file dialogs.
        "Load widget" => "Giziug íntûon",
        "Save Widget as" => "Giziug behálten álsô",
        "Download widget" => "Giziug hólôn",
        "Import from self-running widget" => "Ûzer éinluzzemo giziuge hólôn",
        "Save Into Stand Alone Widget" => "Álsô éinluzzen giziug behálten",
        "Import from Wave format file" => "Scal ûzer Wave-scrífte hólôn",
        "Saved widgets (*.wgt)" => "Behaltene giziuga (*.wgt)",
        "Self running widgets (*.exe)" => "Éinluzze giziuga (*.exe)",
        "Wave files (*.wav)" => "Wave-scrífte (*.wav)",
        "Save &in:" => "&Wâr behálten:",
        "Look &in:" => "&Wâr sûochen:",
        "File &name:" => "Scríft&námo:",
        "Save as &type:" => "Behált álsô &slahta:",
        "Files of &type:" => "Scríft&slahta:",
        "&Save" => "&Behált",
        "&Open" => "Ín&tûo",
        "Widget Workshop CD" => "Widget Workshop-scîba",
        "untitled.wgt" => "ungenámôt.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Ih ne fíndo día hélfascríft\nSî sól lígen in démo sélben scrîne sô Widget Workshop únde héizen WIDGET.HLP"
        }
        "&Contents" => "&Ráchâ",
        "&Index" => "&Wórtzála",
        "I&ndex" => "Wórt&zála",
        "&Back" => "&Wíder",
        "&Print" => "Ûz&scrîb",
        "Windows Help" => "Windows-hélfa",
        "Help Topics: {}" => "Hélfo ráchâ: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Scrîb díe êristen bûohstába des wórtes, dáz dû sûochest."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Chlápho dáz wórt, dáz dû wíle, únde dára nâh Zéigo."
        }
        "&Display" => "&Zéigo",
        // The port's Settings window.
        "Settings" => "Gesézzeda",
        "UI scale" => "Mâza",
        "&Automatic (the display's)" => "&Sélbo (des spîegeles)",
        "&Enhancements" => "&Bézzerunga",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "Dér teilchasto zéigôt éin gánz fah ze éinemo mâle; fénster zíehent sih gánz."
        }
        "&Full screen" => "&Gánzêr spîegel",
        "&Change CD..." => "&Wéhselo scîbûn...",
        "Play &without the CD" => "Spílo â&ne scîbûn",
        "&Language:" => "S&prâcha:",
        "Language: the CD's ({})" => "Sprâcha: dero scîbûn ({})",
        "{} (experimental)" => "{} (ze chórônne)",
        "Close" => "Beslíuz",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Behált ze &hólônne",
        "&Download a Widget..." => "&Hólo éinen giziug...",
        "Open Widget &Link\tCtrl+V" => "Íntûo giziuges &bánt\tCtrl+V",
        "Copy Lin&k to Widget" => "Sc&rîb giziuges bánt ába",
        "&Settings..." => "&Gesézzeda...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "&Írresûocha",
        "&Debug" => "&Írresûocha",
        "&Pause\tF6" => "&Rásto\tF6",
        "&Step 1 Tick\tF7" => "&Fúre 1 slág\tF7",
        "Step 1 S&econd" => "Fúre 1 s&écunda",
        "&Normal Speed" => "&Gewóniu snélli",
        "Slow Motion &1/2" => "Lángsamo &1/2",
        "Slow Motion 1/&4" => "Lángsamo 1/&4",
        "Slow Motion 1/1&0" => "Lángsamo 1/1&0",
        "Slow Motion 1/&60" => "Lángsamo 1/&60",
        "Stop Sc&ripts" => "Gestílle gebó&t",
        "tick {}" => "slág {}",
        "paused" => "rástôt",
        "changed, unread" => "gewéhselôt, ungelésen",
        "Script: {}" => "Gebót: {}",
        "&Apply" => "&Wírche",
        "{}: the script is applied." => "{}: dáz gebót íst gewórht.",
        "&Vim keys in the script editor" => "&Vim-chnópha in démo gebótscrîbâre",
        "&External editor" => "Ánderêr scrîbâ&ri",
        "{}: saved there, it comes back here." => "{}: behéltest dû íz dâr, sô chúmet íz hára.",
        "{} changed: read again." => "{} gewéhselôt: áber gelésen.",
        "on" => "ána",
        "off" => "ába",
        "picture {}" => "bílde {}",
        "sound {} s" => "scal {} s",
        "no object" => "nehéin díng",
        "&Console\tF8" => "&Wórtbret\tF8",
        "&Graph" => "&Zálabílde",
        "&Watch List" => "Wárta&zála",
        "Graph" => "Zálabílde",
        "Watch List" => "Wártazála",
        "Follow" => "Fólge",
        "ticks/pixel" => "slága/stúpf",
        "pixels/tick" => "stúpfa/slág",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Chlápho mit dero zésewûn éinen drât, éinen chnóden álde éinen teil, dára nâh Zéigo zálabílde."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Chlápho mit dero zésewûn éinen drât, éinen chnóden álde éinen teil, dáz dû sîn wártêst, álde dáz dér lóuf stánde, sô ér sih wéhselôt."
        }
        "Probes" => "Méz-stúpfa",
        "Watches" => "Wártâ",
        "Breakpoints" => "Stánt-stúpfa",
        "{} changes" => "{} wéhsela",
        "when" => "wénne",
        "held {}" => "gestánden {}",
        "probes" => "méz-stúpfa",
        "watches" => "wártâ",
        "breakpoints" => "stánt-stúpfa",
        "at most {} {}" => "zemêiste {} {}",
        "Held at tick {}: {}" => "Gestánden in démo slége {}: {}",
        "Show &Graph" => "Zéigo &zálabílde",
        "Add &Probe" => "Fûoge zûo &méz-stúpf",
        "&Watch" => "&Wárte",
        "&Break When Changes" => "&Stánt, sô ér sih wéhselôt",
        "&Name This Part..." => "&Námo dísen teil...",
        "&Copy Reference" => "Scrîb &zéichen ába",
        "&Timeline" => "&Zîtzîla",
        "Timeline" => "Zîtzîla",
        "tick {} / {}" => "slág {} / {}",
        "tick {} of {}" => "slág {} fóne {}",
        "too long to go back in" => "ze láng ze wíderfárenne",
        "GO to record a run" => "LÓUF, sô wírdet dér lóuf gescríben",
        "The run is too long to go back in; the timeline stops." => {
            "Dér lóuf íst ze láng ze wíderfárenne; díu zîtzîla hábet énde."
        }
        "nothing is recorded yet: GO first" => "nóh níeht íst gescríben: êrest LÓUF",
        "the run was too long to go back in" => "dér lóuf wás ze láng ze wíderfárenne",
        "the widget changed since that run" => "dér giziug hábet sih gewéhselôt sîd démo lóufe",
        "Console" => "Wórtbret",
        "Stop" => "Stánt",
        "runs" => "lóufet",
        "waits" => "bîtet",
        "line" => "zîla",
        "Scripts stopped." => "Díu gebót sínt gestíllet.",
        "A script is running; try again when it waits." => "Éin gebót lóufet; chóro áber, sô íz bîtet.",
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{}: hîer ne íst nehéin {}, dér íz lóufen lâze.",
        "not in the widget" => "níeht in démo giziuge",
        "{} is no longer in the widget." => "{} ne íst níeht mêr in démo giziuge.",
        "{} is in the widget now; it is saved with it." => "{} íst nû in démo giziuge únde wírdet mit ímo behálten.",
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} gelésen ({} zîlûn): sîn zîla óbe lâzet íz lóufen álde behéltet íz in démo giziuge."
        }
        "{}: not a text file." => "{}: nehéin wórtscríft.",
        "Keep" => "Behált",
        "There is no language here for scripted parts." => "Hîer ne íst nehéin sprâcha fúre gebóteteila.",
        "{} is the script of part #{} now." => "{} íst nû dáz gebót des teiles #{}.",
        "part" => "teil",
        "not allowed" => "níeht erlóubet",
        "This widget comes with scripts." => "Dísêr giziug brínget gebót mit ímo.",
        "&Show" => "&Zéigo",
        "&Run" => "&Lâz lóufen",
        "&Don't run" => "Ne lâz &níeht lóufen",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Des giziuges gebót stânt óbe gescríben; nehéinez lóufet, êr dû íz begínnêst."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => "Éin bánt ze {} lît in démo behaltnísse ({} bûohstába).",
        "the widget" => "démo giziuge",
        "The link could not be copied." => "Dáz bánt ne máhta níeht ába gescríben wérden.",
        "The clipboard holds no link to a widget." => "Dáz behaltnísse ne hábet nehéin bánt ze éinemo giziuge.",
        "That link holds no widget." => "In démo bánte ne íst nehéin giziug.",
        "The widget could not be downloaded." => "Dér giziug ne máhta níeht gehólôt wérden.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Chíus dero Widget Workshop-scîbûn bílde",
        "CD image" => "Scîbûn bílde",
        "All files" => "Álle scrífte",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Dáz ne íst níeht Widget Workshopes scîbûn bílde ({}). Chíus éin ánderez."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} ne íst níeht Widget Workshopes scîbûn bílde ({}). Lâz éin ánderez hára fállen."
        }
        "no WWGADGET.DLL on it" => "dâr ne íst nehéin WWGADGET.DLL ána",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Lâz des spíles scîbûn bílde (.iso) ûf díz fénster fállen, álde éin scrîni mit sînên scríften."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Hîer ne íst nehéin scríftfénster, dâr mit dû íz chíesêst (nehéin xdg-desktop-portal, nehéin zenity)."
        }
        "Esc goes back to the game." => "Esc gât wíder ze démo spíle.",
        "OpenWGT didn't start again: {}" => "OpenWGT ne begónda níeht áber: {}",
        "OpenWGT stopped: {}" => "OpenWGT stûont: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Ih líso dáz scîbûn bílde…",
        "The CD image didn't read: {}." => "Dáz scîbûn bílde ne líez sih níeht lésen: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Dáz scîbûn bílde ne íst níeht Widget Workshopes: íz ne hábet nehéin WWGADGET.DLL."
        }
        "That file doesn't open as a CD image: {}." => "Día scríft ne mág man níeht álsô scîbûn bílde íntûon: {}.",
        // The parts' first words, the original's code's.
        "Label" => "Zéichen",
        "Message One" => "Bóteskáft éin",
        "Message Two" => "Bóteskáft zwô",
        "Message Three" => "Bóteskáft drîo",
        "Message Four" => "Bóteskáft fíer",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Sól ih díe wéhsela in {} behálten?",
        "{} already exists.\nDo you want to replace it?" => "{} íst jû dâr.\nWíle dû íz wéhselôn?",
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nDér wég ne wárd níeht fúnden.\nChíus, úbe dér wég réht íst."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nDíu scríft ne wárd níeht fúnden.\nChíus, úbe dér scríftnámo réht íst."
        }
        "Nothing to fit" => "Níeht ze gefûogenne",
        "Your widget is already fit to any Windows screen" => "Dîn giziug gât jû in îogelîchen Windows-spîegel",
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Wíle dû wârlîcho álle râtiscâ álsô ungelôsto zéichenen?\nDáz ne mág man níeht wíder tûon\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Ih ne fíndo día scríft WIDGET.SLF\nSî mûoz lígen in démo sélben scrîne sô Widget Workshop\n"
        }
        "There was an error while recording sound" => "Dô dér scal gescríben wárd, gescáh éin írretûom",
        "Can`t open file" => "Día scríft ne mág ih níeht íntûon",
        "Bad file format" => "Úbeliu scríftslahta",
        "Can't import non-8 bit sound" => "Ih ne mág níeht hólôn wán 8-bit-scal",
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
