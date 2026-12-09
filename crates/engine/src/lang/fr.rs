//! French (`fr`): the port's own words in French, after the French
//! edition (Eurêka) and the French OpenWDATA's glossary
//! (`tools/opendata/README.md`).

/// The French of the port's own words, in its own French as the Swedish
/// is its own Swedish (the French edition's sentences aren't copied):
/// Windows' French for the plain words Windows said, the French
/// OpenWDATA's terms (an Eurêka, the Presse-papiers, enregistrer). The
/// game says "tu"; a no-break space (`\u{a0}`) goes before `:`, `;`,
/// `!` and `?`, so that a line never starts with one.
#[allow(clippy::too_many_lines)]
pub(super) fn words(en: &str) -> Option<&'static str> {
    Some(match en {
        // Message boxes (Windows' buttons).
        "&Yes" => "&Oui",
        "&No" => "&Non",
        "&Retry" => "&Réessayer",
        "Cancel" => "Annuler",
        // The common file dialogs.
        "Load widget" => "Ouvrir un Eurêka",
        "Save Widget as" => "Enregistrer ton Eurêka sous",
        "Download widget" => "Télécharger un Eurêka",
        "Import from self-running widget" => "Importer un Eurêka indépendant",
        "Save Into Stand Alone Widget" => "Enregistrer en Eurêka indépendant",
        "Import from Wave format file" => "Importer un fichier son (Wave)",
        "Saved widgets (*.wgt)" => "Eurêkas enregistrés (*.wgt)",
        "Self running widgets (*.exe)" => "Eurêkas indépendants (*.exe)",
        "Wave files (*.wav)" => "Fichiers son (*.wav)",
        "Save &in:" => "Enregistrer &dans\u{a0}:",
        "Look &in:" => "Rechercher &dans\u{a0}:",
        "File &name:" => "&Nom de fichier\u{a0}:",
        "Save as &type:" => "&Type\u{a0}:",
        "Files of &type:" => "&Type de fichiers\u{a0}:",
        "&Save" => "&Enregistrer",
        "&Open" => "&Ouvrir",
        "Widget Workshop CD" => "CD de Widget Workshop",
        "untitled.wgt" => "sansnom.wgt",
        // WinHelp.
        "Can't find help file\nIt should be in the same folder as Widget Workshop and be named WIDGET.HLP" => {
            "Le fichier d'aide est introuvable.\nIl doit se trouver dans le même dossier que Widget Workshop et s'appeler WIDGET.HLP"
        }
        "&Contents" => "&Sommaire",
        "&Index" => "&Index",
        "I&ndex" => "I&ndex",
        "&Back" => "&Précédent",
        "&Print" => "Imp&rimer",
        "Windows Help" => "Aide de Windows",
        "Help Topics: {}" => "Rubriques d'aide\u{a0}: {}",
        "&1  Type the first few letters of the word you're looking for." => {
            "&1  Tape les premières lettres du mot que tu cherches."
        }
        "&2  Click the index entry you want, and then click Display." => {
            "&2  Clique sur le mot voulu, puis sur Afficher."
        }
        "&Display" => "&Afficher",
        // The port's Settings window.
        "Settings" => "Paramètres",
        "UI scale" => "Échelle",
        "&Automatic (the display's)" => "&Automatique (celle de l'écran)",
        "&Enhancements" => "A&méliorations",
        "The parts tray shows a whole folder at once; windows drag whole." => {
            "La fenêtre à outils montre tout un dossier\u{a0}; les fenêtres glissent en entier."
        }
        "&Full screen" => "&Plein écran",
        "&Change CD..." => "&Changer de CD...",
        "Play &without the CD" => "Jouer &sans le CD",
        "&Language:" => "&Langue\u{a0}:",
        "Language: the CD's ({})" => "Langue\u{a0}: celle du CD ({})",
        "{} (experimental)" => "{} (expérimental)",
        "Close" => "Fermer",
        // The port's File menu, Options menu.
        "Save to Do&wnload" => "Enregistrer pour télé&chargement",
        "&Download a Widget..." => "&Télécharger un Eurêka...",
        "Open Widget &Link\tCtrl+V" => "Ouvrir un &lien d'Eurêka\tCtrl+V",
        "Copy Lin&k to Widget" => "Copier le lien &vers l'Eurêka",
        "&Settings..." => "&Paramètres...",
        // The debugging tools (Settings, the Debug menu, the status, the
        // pointer's note).
        "&Debugging tools" => "Outils de &débogage",
        "&Debug" => "&Débogage",
        "&Pause\tF6" => "&Pause\tF6",
        "&Step 1 Tick\tF7" => "Avancer d'un &tick\tF7",
        "Step 1 S&econd" => "Avancer d'une s&econde",
        "&Normal Speed" => "Vitesse &normale",
        "Slow Motion &1/2" => "Ralenti &1/2",
        "Slow Motion 1/&4" => "Ralenti 1/&4",
        "Slow Motion 1/1&0" => "Ralenti 1/1&0",
        "Slow Motion 1/&60" => "Ralenti 1/&60",
        "Stop Sc&ripts" => "A&rrêter les scripts",
        "tick {}" => "tick {}",
        "paused" => "en pause",
        "changed, unread" => "changé, pas encore lu",
        "Script: {}" => "Script : {}",
        "&Apply" => "&Appliquer",
        "{}: the script is applied." => "{} : le script est appliqué.",
        "&Vim keys in the script editor" => "Touches &Vim dans l'éditeur de scripts",
        "&External editor" => "Éditeur e&xterne",
        "{}: saved there, it comes back here." => "{} : enregistré là-bas, il revient ici.",
        "{} changed: read again." => "{} a changé : relu.",
        "on" => "marche",
        "off" => "arrêt",
        "picture {}" => "image {}",
        "sound {} s" => "son {} s",
        "no object" => "aucun objet",
        "&Console\tF8" => "&Console\tF8",
        "&Graph" => "&Graphique",
        "&Watch List" => "&Liste de surveillance",
        "Graph" => "Graphique",
        "Watch List" => "Liste de surveillance",
        "Follow" => "Suivre",
        "ticks/pixel" => "ticks/pixel",
        "pixels/tick" => "pixels/tick",
        "Right-click a wire, a knot or a part, then Show Graph." => {
            "Cliquez avec le bouton droit sur un fil, un nœud ou une pièce, puis Afficher le graphique."
        }
        "Right-click a wire, a knot or a part to watch it, or to hold the run when it changes." => {
            "Cliquez avec le bouton droit sur un fil, un nœud ou une pièce pour le surveiller, ou pour suspendre la marche quand il change."
        }
        "Probes" => "Sondes",
        "Watches" => "Surveillances",
        "Breakpoints" => "Points d'arrêt",
        "{} changes" => "{} changements",
        "when" => "quand",
        "held {}" => "arrêté {}",
        "probes" => "sondes",
        "watches" => "surveillances",
        "breakpoints" => "points d'arrêt",
        "at most {} {}" => "au plus {} {}",
        "Held at tick {}: {}" => "Suspendu au tick {} : {}",
        "Show &Graph" => "Afficher le &graphique",
        "Add &Probe" => "Ajouter une &sonde",
        "&Watch" => "Sur&veiller",
        "&Break When Changes" => "&Arrêter quand il change",
        "&Name This Part..." => "&Nommer la pièce...",
        "&Copy Reference" => "&Copier la référence",
        "&Timeline" => "C&hronologie",
        "Timeline" => "Chronologie",
        "tick {} / {}" => "tick {} / {}",
        "tick {} of {}" => "tick {} sur {}",
        "too long to go back in" => "trop longue pour revenir en arrière",
        "GO to record a run" => "GO pour enregistrer une marche",
        "The run is too long to go back in; the timeline stops." => {
            "La marche est trop longue pour revenir en arrière ; la chronologie s'arrête."
        }
        "nothing is recorded yet: GO first" => "rien n'est encore enregistré : GO d'abord",
        "the run was too long to go back in" => "la marche était trop longue pour revenir en arrière",
        "the widget changed since that run" => "l'Eurêka a changé depuis cette marche",
        "Console" => "Console",
        "Stop" => "Arrêter",
        "runs" => "tourne",
        "waits" => "attend",
        "line" => "ligne",
        "Scripts stopped." => "Scripts arrêtés.",
        "A script is running; try again when it waits." => "Un script tourne ; réessayez quand il attend.",
        // The widget's scripts.
        "{}: there is no {} here to run it." => "{} : aucun {} ici pour l'exécuter.",
        "not in the widget" => "pas dans l'Eurêka",
        "{} is no longer in the widget." => "{} n'est plus dans l'Eurêka.",
        "{} is in the widget now; it is saved with it." => {
            "{} est maintenant dans l'Eurêka ; il est enregistré avec lui."
        }
        "{} loaded ({} lines): its row above runs it, or keeps it in the widget." => {
            "{} chargé ({} lignes) : sa ligne ci-dessus l'exécute ou le garde dans l'Eurêka."
        }
        "{}: not a text file." => "{} : pas un fichier texte.",
        "Keep" => "Garder",
        "There is no language here for scripted parts." => "Aucun langage ici pour les pièces scriptées.",
        "{} is the script of part #{} now." => "{} est maintenant le script de la pièce n° {}.",
        "part" => "pièce",
        "not allowed" => "non permis",
        "This widget comes with scripts." => "Cet Eurêka est accompagné de scripts.",
        "&Show" => "A&fficher",
        "&Run" => "&Exécuter",
        "&Don't run" => "&Ne pas exécuter",
        "The widget's scripts are listed above; none of them runs until you start it." => {
            "Les scripts de l'Eurêka sont listés ci-dessus ; aucun ne s'exécute avant que vous le lanciez."
        }
        // Links and downloads.
        "A link to {} is on the clipboard ({} characters)." => {
            "Un lien vers {} est dans le Presse-papiers ({} caractères)."
        }
        "the widget" => "l'Eurêka",
        "The link could not be copied." => "Le lien n'a pas pu être copié.",
        "The clipboard holds no link to a widget." => "Le Presse-papiers ne contient aucun lien vers un Eurêka.",
        "That link holds no widget." => "Ce lien ne contient aucun Eurêka.",
        "The widget could not be downloaded." => "L'Eurêka n'a pas pu être téléchargé.",
        // Choosing the CD natively (the widget crate's `pick`), and
        // starting again.
        "Choose the Widget Workshop CD image" => "Choisis une image du CD de Widget Workshop",
        "CD image" => "Image de CD",
        "All files" => "Tous les fichiers",
        "That isn't Widget Workshop's CD image ({}). Choose another." => {
            "Ce n'est pas une image du CD de Widget Workshop ({}). Choisis-en une autre."
        }
        "{} isn't Widget Workshop's CD image ({}). Drop another." => {
            "{} n'est pas une image du CD de Widget Workshop ({}). Dépose-en une autre."
        }
        "no WWGADGET.DLL on it" => "WWGADGET.DLL n'y est pas",
        "Drop the game's CD image (.iso) on this window, or a folder with its files." => {
            "Dépose l'image du CD du jeu (.iso) sur cette fenêtre, ou un dossier avec ses fichiers."
        }
        "There's no file dialog here to choose it with (no xdg-desktop-portal, no zenity)." => {
            "Il n'y a pas ici de fenêtre pour la choisir (ni xdg-desktop-portal, ni zenity)."
        }
        "Esc goes back to the game." => "Échap ramène au jeu.",
        "OpenWGT didn't start again: {}" => "OpenWGT n'a pas pu redémarrer\u{a0}: {}",
        "OpenWGT stopped: {}" => "OpenWGT s'est arrêté\u{a0}: {}",
        // The browser's start (the widget crate's `web`).
        "Reading the CD image…" => "Lecture de l'image du CD…",
        "The CD image didn't read: {}." => "L'image du CD n'a pas pu être lue\u{a0}: {}.",
        "That CD image isn't Widget Workshop's: it has no WWGADGET.DLL." => {
            "Cette image n'est pas celle du CD de Widget Workshop\u{a0}: WWGADGET.DLL n'y est pas."
        }
        "That file doesn't open as a CD image: {}." => "Ce fichier ne s'ouvre pas comme une image de CD\u{a0}: {}.",
        // The parts' first words, the original's code's.
        "Label" => "Étiquette",
        "Message One" => "Message un",
        "Message Two" => "Message deux",
        "Message Three" => "Message trois",
        "Message Four" => "Message quatre",
        // The game's own messages the code has (not its resources).
        "Save changes to {}?" => "Enregistrer les modifications de {}\u{a0}?",
        "{} already exists.\nDo you want to replace it?" => "{} existe déjà.\nVeux-tu le remplacer\u{a0}?",
        "{}\nPath not found.\nPlease verify the correct path was given." => {
            "{}\nCe dossier n'existe pas.\nVérifie le chemin indiqué."
        }
        "{}\nFile not found.\nPlease verify the correct file name was given." => {
            "{}\nCe fichier n'existe pas.\nVérifie le nom de fichier indiqué."
        }
        "Nothing to fit" => "Rien à ajuster",
        "Your widget is already fit to any Windows screen" => "Ton Eurêka tient déjà sur tous les écrans",
        "Do you really want to mark all puzzles as unsolved?\nThis is a permanent change\n" => {
            "Veux-tu vraiment marquer tous les problèmes comme non résolus\u{a0}?\nTu ne pourras pas revenir en arrière\n"
        }
        "Can't find file: WIDGET.SLF\nIt must be in the same directory as Widget Workshop\n" => {
            "Le fichier WIDGET.SLF est introuvable\nIl doit se trouver dans le même dossier que Widget Workshop\n"
        }
        "There was an error while recording sound" => "Quelque chose s'est mal passé pendant l'enregistrement du son",
        "Can`t open file" => "Ce fichier ne peut pas être ouvert",
        "Bad file format" => "Ce fichier n'a pas le bon format",
        "Can't import non-8 bit sound" => "Seuls les sons 8 bits peuvent être importés",
        // The planets' captions (the Solar System; as the French edition
        // writes them, not in capitals).
        "MERCURY" => "Mercure",
        "VENUS" => "Vénus",
        "EARTH" => "Terre",
        "MARS" => "Mars",
        "JUPITER" => "Jupiter",
        "SATURN" => "Saturne",
        "URANUS" => "Uranus",
        "NEPTUNE" => "Neptune",
        "PLUTO" => "Pluton",
        _ => return None,
    })
}
