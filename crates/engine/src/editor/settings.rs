//! The port's own Settings window (Options ▸ Settings...), in the look of
//! the original's dialogs: the UI scale, which the window follows at once,
//! and the one switch for all of the port's enhancements of the original
//! ([`super::tray`]'s whole-folder tray, windows dragged whole), with the
//! debugging tools' under it while they're on ([`super::debug`]). The host
//! keeps them ([`super::Editor::take_ui_scale`],
//! [`super::Editor::take_enhanced`], [`super::Editor::take_debug_tools`]).
//! Without a CD the language button switches the game to the next
//! language at once ([`super::Editor::take_change_lang`]).
//! Change CD... asks the host for another CD image
//! ([`super::Editor::take_change_cd`]); Play without the CD starts the
//! game again on the port's own packs, and keeps to them
//! ([`super::Editor::take_play_without_cd`]).

use crate::assets::Assets;
use crate::gfx::{IRect, Surface};
use crate::lang::{Lang, tr, trf};

use super::dialog::{CAPTION_H, FRAME, check_mark, close_box, draw_window};
use super::ui;

/// The UI scale the player asks for: the display's, or a fixed one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scale {
    Auto,
    Fixed(f64),
}

/// The smallest and largest UI scale, and the step of − and +.
pub const MIN_SCALE: f64 = 1.0;
pub const MAX_SCALE: f64 = 4.0;
const STEP: f64 = 0.25;

const W: i32 = 252;
const MARGIN: i32 = 10;
const BUTTON_W: i32 = 75;
const CHANGE_W: i32 = 95;
const BUTTON_H: i32 = 23;
const SMALL: i32 = 23;
const CHECK_H: i32 = 16;
/// The enhancements' note under their switch.
const NOTE: &str = "The parts tray shows a whole folder at once; windows drag whole.";
/// The height the debugging tools' switches add (with the enhancements on):
/// theirs and the script editor's vim keys'.
const DEBUG_H: i32 = 2 * (CHECK_H + 4);

/// The parts a letter presses: their labels' underlined letters.
const MNEMONIC_PARTS: [(Part, &str); 8] = [
    (Part::Auto, "&Automatic (the display's)"),
    (Part::Enhanced, "&Enhancements"),
    (Part::DebugTools, "&Debugging tools"),
    (Part::VimKeys, "&Vim keys in the script editor"),
    (Part::FullScreen, "&Full screen"),
    (Part::Language, "&Language:"),
    (Part::ChangeCd, "&Change CD..."),
    (Part::NoCd, "Play &without the CD"),
];

/// What an input did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    None,
    Scale(Scale),
    Enhanced(bool),
    /// The debugging tools on or off.
    DebugTools(bool),
    /// Vim keys in the script editor on or off.
    VimKeys(bool),
    /// Another language (without a CD): the game switches to it at once.
    Language(Lang),
    /// Play without the CD: the game starts again on the port's own
    /// packs, and keeps to them until another CD is picked.
    PlayWithoutCd,
    /// Full screen on or off.
    FullScreen(bool),
    /// Change CD...: the window closes and the host picks another.
    ChangeCd,
    Close,
}

/// The parts of the window that take clicks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Close,
    CloseBox,
    Auto,
    Smaller,
    Bigger,
    Enhanced,
    DebugTools,
    VimKeys,
    Language,
    FullScreen,
    ChangeCd,
    NoCd,
}

const PARTS: [Part; 12] = [
    Part::Close,
    Part::CloseBox,
    Part::Auto,
    Part::Smaller,
    Part::Bigger,
    Part::Enhanced,
    Part::DebugTools,
    Part::VimKeys,
    Part::Language,
    Part::FullScreen,
    Part::ChangeCd,
    Part::NoCd,
];

/// The window.
#[derive(Debug, Clone)]
#[allow(clippy::struct_excessive_bools)]
pub struct SettingsBox {
    /// The scale asked for and the one it gives now.
    pub scale: Scale,
    pub current: f64,
    pub enhanced: bool,
    /// The debugging tools' switch, shown while the enhancements are on.
    pub debug_tools: bool,
    /// Vim keys in the script editor, under the tools' switch.
    pub vim_keys: bool,
    /// The language played in, and what decides it: only the player's
    /// choice can be changed here. The language button goes round the
    /// languages, each press switching to the next.
    pub lang: Lang,
    pub lang_from: LangFrom,
    /// Whether the window is full screen.
    pub full_screen: bool,
    window: IRect,
    /// The part the mouse holds down.
    pressed: Option<Part>,
}

/// What decides the language the game plays in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LangFrom {
    /// The player, in this window: the port's own packs, built in.
    Player,
    /// The CD's own.
    Cd,
    /// A data pack from a folder, its words being in it (no CD).
    Pack,
}

/// `s` one step bigger (`up`) or smaller, in whole steps from 1 to 4.
#[must_use]
pub fn step(s: f64, up: bool) -> f64 {
    let n = (s / STEP).round() + if up { 1.0 } else { -1.0 };
    (n * STEP).clamp(MIN_SCALE, MAX_SCALE)
}

/// `s` as the window shows it: "1.5×", to two decimals (a touch
/// screen's automatic scale isn't in quarters).
#[must_use]
pub fn label(s: f64) -> String {
    format!("{}×", (s * 100.0).round() / 100.0)
}

impl SettingsBox {
    /// The window centred in `area`.
    #[must_use]
    pub fn new(
        assets: &Assets,
        area: IRect,
        scale: Scale,
        current: f64,
        enhanced: bool,
        debug_tools: bool,
        full_screen: bool,
    ) -> SettingsBox {
        let lang = assets.lang;
        let lang_from = if assets.from_cd() {
            LangFrom::Cd
        } else if assets.lang_from_pack {
            LangFrom::Pack
        } else {
            LangFrom::Player
        };
        let h = Self::height(assets, enhanced);
        let window = IRect::sized(
            area.x0 + (area.width() - W) / 2,
            area.y0 + (area.height() - h) / 2,
            W,
            h,
        );
        SettingsBox {
            scale,
            current,
            enhanced,
            debug_tools,
            vim_keys: false,
            lang,
            lang_from,
            full_screen,
            window,
            pressed: None,
        }
    }

    /// The window again on `assets` (the game switched to another
    /// language): their language, its words' height, the same corner.
    #[must_use]
    pub fn relaid(&self, assets: &Assets) -> SettingsBox {
        let mut b = SettingsBox::new(
            assets,
            self.window,
            self.scale,
            self.current,
            self.enhanced,
            self.debug_tools,
            self.full_screen,
        );
        b.move_to((self.window.x0, self.window.y0));
        b.vim_keys = self.vim_keys;
        b
    }

    fn note(assets: &Assets) -> Vec<String> {
        ui::font(assets).map_or_else(Vec::new, |f| ui::wrap(f, tr(NOTE), W - 2 * FRAME - 2 * MARGIN - 17))
    }

    fn height(assets: &Assets, enhanced: bool) -> i32 {
        let lh = ui::font(assets).map_or(13, |f| i32::from(f.height));
        let note = i32::try_from(Self::note(assets).len()).unwrap_or(0) * lh;
        let debug = if enhanced { DEBUG_H } else { 0 };
        debug
            + 2 * FRAME
            + CAPTION_H
            + 3 * MARGIN
            + lh
            + 4
            + CHECK_H
            + 6
            + SMALL
            + 2 * MARGIN
            + CHECK_H
            + note
            + MARGIN
            + CHECK_H
            + MARGIN
            + BUTTON_H
            + MARGIN
            + BUTTON_H
            + MARGIN
            + BUTTON_H
            + MARGIN
    }

    /// The client area's top left.
    fn client(&self) -> (i32, i32) {
        (
            self.window.x0 + FRAME + MARGIN,
            self.window.y0 + FRAME + CAPTION_H + MARGIN,
        )
    }

    /// The rectangles: the UI scale's group, its check box, −, the value,
    /// +, the enhancements' check box, full screen's, the language's
    /// button, Play without the CD, Change CD..., Close.
    fn layout(&self, assets: &Assets) -> Layout {
        let lh = ui::font(assets).map_or(13, |f| i32::from(f.height));
        let (x, y) = self.client();
        let inner = W - 2 * FRAME - 2 * MARGIN;
        let group = IRect::sized(x, y + lh / 2, inner, lh / 2 + MARGIN + CHECK_H + 6 + SMALL + MARGIN);
        let auto = IRect::sized(x + MARGIN, y + lh + 4, inner - 2 * MARGIN, CHECK_H);
        let row = auto.y1 + 6;
        let smaller = IRect::sized(x + MARGIN + 17, row, SMALL, SMALL);
        let value = IRect::sized(smaller.x1 + 4, row, 56, SMALL);
        let bigger = IRect::sized(value.x1 + 4, row, SMALL, SMALL);
        let enhanced = IRect::sized(x, group.y1 + MARGIN, inner, CHECK_H);
        let note = i32::try_from(Self::note(assets).len()).unwrap_or(0) * lh;
        // The debugging tools' switch, under the enhancements' note while
        // they're on.
        let debug_tools = IRect::sized(x + 17, enhanced.y1 + note + 4, inner - 17, CHECK_H);
        let vim_keys = IRect::sized(x + 34, debug_tools.y1 + 4, inner - 34, CHECK_H);
        let below = if self.enhanced { vim_keys.y1 } else { enhanced.y1 + note };
        let full_screen = IRect::sized(x, below + MARGIN, inner, CHECK_H);
        let close = IRect::sized(
            self.window.x1 - FRAME - MARGIN - BUTTON_W,
            self.window.y1 - FRAME - MARGIN - BUTTON_H,
            BUTTON_W,
            BUTTON_H,
        );
        let change_cd = IRect::sized(x, close.y0, CHANGE_W, BUTTON_H);
        let no_cd = IRect::sized(x, close.y0 - MARGIN - BUTTON_H, inner, BUTTON_H);
        let language = IRect::sized(x, no_cd.y0 - MARGIN - BUTTON_H, inner, BUTTON_H);
        Layout {
            group,
            auto,
            smaller,
            value,
            bigger,
            enhanced,
            debug_tools,
            vim_keys,
            language,
            full_screen,
            change_cd,
            no_cd,
            close,
        }
    }

    fn rect(&self, l: &Layout, p: Part) -> IRect {
        match p {
            Part::Close => l.close,
            Part::CloseBox => close_box(self.window),
            Part::Auto => l.auto,
            Part::Smaller => l.smaller,
            Part::Bigger => l.bigger,
            Part::Enhanced => l.enhanced,
            Part::DebugTools => l.debug_tools,
            Part::VimKeys => l.vim_keys,
            Part::Language => l.language,
            Part::FullScreen => l.full_screen,
            Part::ChangeCd => l.change_cd,
            Part::NoCd => l.no_cd,
        }
    }

    /// The scale − and + start from: the fixed one, or what Automatic
    /// gives now.
    fn shown(&self) -> f64 {
        match self.scale {
            Scale::Auto => self.current,
            Scale::Fixed(s) => s,
        }
    }

    fn enabled(&self, p: Part) -> bool {
        match p {
            Part::Smaller => self.shown() > MIN_SCALE,
            Part::Bigger => self.shown() < MAX_SCALE,
            Part::Language => self.lang_from == LangFrom::Player,
            Part::DebugTools => self.enhanced,
            Part::VimKeys => self.enhanced && self.debug_tools,
            // Only with a CD: without one the game is on the packs.
            Part::NoCd => self.lang_from == LangFrom::Cd,
            _ => true,
        }
    }

    /// What pressing `p` does.
    fn act(&mut self, p: Part) -> Outcome {
        if !self.enabled(p) {
            return Outcome::None;
        }
        match p {
            Part::Close | Part::CloseBox => Outcome::Close,
            Part::Auto => {
                self.scale = match self.scale {
                    Scale::Auto => Scale::Fixed(self.current),
                    Scale::Fixed(_) => Scale::Auto,
                };
                Outcome::Scale(self.scale)
            }
            Part::Smaller | Part::Bigger => {
                self.scale = Scale::Fixed(step(self.shown(), p == Part::Bigger));
                Outcome::Scale(self.scale)
            }
            Part::Enhanced => {
                self.enhanced = !self.enhanced;
                // The debugging tools' switch comes and goes with them.
                let d = if self.enhanced { DEBUG_H } else { -DEBUG_H };
                self.window.y1 += d;
                Outcome::Enhanced(self.enhanced)
            }
            Part::DebugTools => {
                self.debug_tools = !self.debug_tools;
                Outcome::DebugTools(self.debug_tools)
            }
            Part::VimKeys => {
                self.vim_keys = !self.vim_keys;
                Outcome::VimKeys(self.vim_keys)
            }
            Part::Language => {
                // The next language, round.
                let all = Lang::ALL;
                let i = all.iter().position(|&l| l == self.lang).unwrap_or(0);
                self.lang = all[(i + 1) % all.len()];
                Outcome::Language(self.lang)
            }
            // The check box follows the window, as the host says
            // (`Editor::set_full_screen`): a browser may refuse.
            Part::FullScreen => Outcome::FullScreen(!self.full_screen),
            Part::ChangeCd => Outcome::ChangeCd,
            Part::NoCd => Outcome::PlayWithoutCd,
        }
    }

    /// The window in frame coordinates.
    pub(super) fn window(&self) -> IRect {
        self.window
    }

    /// The window moved by its caption, its corner to `to`.
    pub(super) fn move_to(&mut self, to: (i32, i32)) {
        self.window = self.window.offset(to.0 - self.window.x0, to.1 - self.window.y0);
    }

    /// Whether `p` (frame coordinates) is on the window.
    #[must_use]
    pub fn contains(&self, p: (i32, i32)) -> bool {
        self.window.contains(p.0, p.1)
    }

    pub fn mouse_down(&mut self, assets: &Assets, p: (i32, i32)) {
        let l = self.layout(assets);
        self.pressed = PARTS.into_iter().find(|&k| self.rect(&l, k).contains(p.0, p.1));
    }

    /// The mouse went up at `p`: the pressed part acts if it's still under
    /// it.
    pub fn mouse_up(&mut self, assets: &Assets, p: (i32, i32)) -> Outcome {
        let l = self.layout(assets);
        match self.pressed.take() {
            Some(k) if self.rect(&l, k).contains(p.0, p.1) => self.act(k),
            _ => Outcome::None,
        }
    }

    /// A key: Enter and Esc close, A, E and F are the check boxes, − and +
    /// the scale, C Change CD....
    pub fn key(&mut self, vk: u16) -> Outcome {
        let part = match vk {
            0x0d | 0x1b => Part::Close,
            0x6d | 0xbd => Part::Smaller,
            0x6b | 0xbb => Part::Bigger,
            // The check boxes' and Change CD's underlined letters, in the
            // language shown.
            _ => {
                let c = char::from(u8::try_from(vk).unwrap_or(0)).to_ascii_lowercase();
                let Some(part) = MNEMONIC_PARTS
                    .into_iter()
                    .find(|(_, label)| ui::mnemonic(tr(label)).map(|m| m.to_ascii_lowercase()) == Some(c))
                    .map(|(p, _)| p)
                else {
                    return Outcome::None;
                };
                part
            }
        };
        self.act(part)
    }

    #[allow(clippy::too_many_lines)]
    pub fn draw(&self, s: &mut Surface, assets: &Assets) {
        let Some(font) = ui::font(assets) else { return };
        let l = self.layout(assets);
        let pressed = |k: Part| self.pressed == Some(k);
        draw_window(s, font, self.window, tr("Settings"), pressed(Part::CloseBox));
        // The group box: an etched frame with its title on it.
        let g = l.group;
        ui::edge(s, g, ui::SHADOW, ui::LIGHT);
        ui::edge(s, g.inset(1), ui::LIGHT, ui::SHADOW);
        let title = tr("UI scale");
        let title_r = IRect::sized(
            g.x0 + 8,
            g.y0 - i32::from(font.height) / 2,
            ui::width(font, title) + 4,
            i32::from(font.height),
        );
        s.fill(title_r, ui::FACE);
        ui::label(s, font, title_r.x0 + 2, title_r.y0, title, ui::BLACK);
        let auto = self.scale == Scale::Auto;
        check(
            s,
            font,
            l.auto,
            tr("&Automatic (the display's)"),
            auto,
            pressed(Part::Auto),
        );
        for (k, r, text) in [(Part::Smaller, l.smaller, "-"), (Part::Bigger, l.bigger, "+")] {
            ui::button(s, font, r, text, pressed(k), false, self.enabled(k));
        }
        s.fill(l.value, ui::WHITE);
        ui::sunken(s, l.value);
        let v = label(self.shown());
        let tx = l.value.x0 + (l.value.width() - ui::width(font, &v)) / 2;
        let ty = l.value.y0 + (l.value.height() - i32::from(font.height)) / 2;
        if auto {
            ui::label(s, font, tx, ty, &v, ui::SHADOW);
        } else {
            ui::label(s, font, tx, ty, &v, ui::BLACK);
        }
        check(
            s,
            font,
            l.enhanced,
            tr("&Enhancements"),
            self.enhanced,
            pressed(Part::Enhanced),
        );
        let mut y = l.enhanced.y1 + 2;
        for line in Self::note(assets) {
            ui::label(s, font, l.enhanced.x0 + 17, y, &line, ui::BLACK);
            y += i32::from(font.height);
        }
        if self.enhanced {
            let (r, on, down) = (l.debug_tools, self.debug_tools, pressed(Part::DebugTools));
            check(s, font, r, tr("&Debugging tools"), on, down);
            let (r, on, down) = (l.vim_keys, self.vim_keys, pressed(Part::VimKeys));
            if self.debug_tools {
                check(s, font, r, tr("&Vim keys in the script editor"), on, down);
            } else {
                grey_check(s, font, r, tr("&Vim keys in the script editor"), on);
            }
        }
        // A historical language says it's experimental.
        let name = if self.lang.experimental() {
            trf("{} (experimental)", &[self.lang.name()])
        } else {
            self.lang.name().to_owned()
        };
        let language = if self.lang_from == LangFrom::Cd {
            trf("Language: the CD's ({})", &[&name])
        } else {
            format!("{} {}", tr("&Language:"), name)
        };
        ui::button(
            s,
            font,
            l.language,
            &language,
            pressed(Part::Language),
            false,
            self.enabled(Part::Language),
        );
        check(
            s,
            font,
            l.full_screen,
            tr("&Full screen"),
            self.full_screen,
            pressed(Part::FullScreen),
        );
        ui::button(
            s,
            font,
            l.change_cd,
            tr("&Change CD..."),
            pressed(Part::ChangeCd),
            false,
            true,
        );
        ui::button(
            s,
            font,
            l.no_cd,
            tr("Play &without the CD"),
            pressed(Part::NoCd),
            false,
            self.enabled(Part::NoCd),
        );
        ui::button(s, font, l.close, tr("Close"), pressed(Part::Close), true, true);
    }
}

struct Layout {
    group: IRect,
    auto: IRect,
    smaller: IRect,
    value: IRect,
    bigger: IRect,
    enhanced: IRect,
    debug_tools: IRect,
    vim_keys: IRect,
    language: IRect,
    full_screen: IRect,
    change_cd: IRect,
    no_cd: IRect,
    close: IRect,
}

/// A check box that can't be changed now: greyed.
fn grey_check(s: &mut Surface, font: &formats::fnt::Font, r: IRect, text: &str, on: bool) {
    let b = IRect::sized(r.x0, r.y0 + (r.height() - 13) / 2, 13, 13);
    s.fill(b, ui::FACE);
    ui::sunken(s, b);
    if on {
        check_mark(s, b.x0 + 3, b.y0 + 3);
    }
    let ty = r.y0 + (r.height() - i32::from(font.height)) / 2;
    ui::grey_label(s, font, r.x0 + 17, ty, text);
}

/// A check box with its label, as the dialogs draw theirs.
fn check(s: &mut Surface, font: &formats::fnt::Font, r: IRect, text: &str, on: bool, pressed: bool) {
    let b = IRect::sized(r.x0, r.y0 + (r.height() - 13) / 2, 13, 13);
    s.fill(b, if pressed { ui::FACE } else { ui::WHITE });
    ui::sunken(s, b);
    if on {
        check_mark(s, b.x0 + 3, b.y0 + 3);
    }
    let ty = r.y0 + (r.height() - i32::from(font.height)) / 2;
    ui::label(s, font, r.x0 + 17, ty, text, ui::BLACK);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps() {
        assert!((step(1.0, true) - 1.25).abs() < f64::EPSILON);
        assert!((step(1.0, false) - 1.0).abs() < f64::EPSILON);
        assert!((step(4.0, true) - 4.0).abs() < f64::EPSILON);
        // An odd scale snaps to the steps.
        assert!((step(1.6, true) - 1.75).abs() < f64::EPSILON);
        assert_eq!(label(1.5), "1.5×");
        assert_eq!(label(2.0), "2×");
        assert_eq!(label(720.0 / 507.0), "1.42×");
    }

    #[test]
    fn keys_and_switches() {
        // The underlined letters are the English labels'.
        crate::lang::set(Lang::En);
        let mut b = SettingsBox {
            scale: Scale::Auto,
            current: 2.0,
            enhanced: true,
            debug_tools: false,
            vim_keys: false,
            lang: Lang::En,
            lang_from: LangFrom::Player,
            full_screen: false,
            window: IRect::default(),
            pressed: None,
        };
        // + from Automatic starts from what it gives now.
        assert_eq!(b.key(0x6b), Outcome::Scale(Scale::Fixed(2.25)));
        assert_eq!(b.key(0x41), Outcome::Scale(Scale::Auto));
        assert_eq!(b.key(0x41), Outcome::Scale(Scale::Fixed(2.0)));
        assert_eq!(b.key(0x56), Outcome::None, "vim keys only with the tools");
        assert_eq!(b.key(0x44), Outcome::DebugTools(true));
        assert_eq!(b.key(0x56), Outcome::VimKeys(true));
        assert_eq!(b.key(0x56), Outcome::VimKeys(false));
        assert_eq!(b.key(0x44), Outcome::DebugTools(false));
        assert_eq!(b.key(0x45), Outcome::Enhanced(false));
        assert_eq!(
            b.key(0x44),
            Outcome::None,
            "no debugging tools without the enhancements"
        );
        assert_eq!(b.key(0x45), Outcome::Enhanced(true));
        assert_eq!(b.key(0x45), Outcome::Enhanced(false));
        assert_eq!(b.key(0x46), Outcome::FullScreen(true));
        assert!(!b.full_screen, "only the host's word checks it");
        b.full_screen = true;
        assert_eq!(b.key(0x46), Outcome::FullScreen(false));
        b.scale = Scale::Fixed(1.0);
        assert_eq!(b.key(0x6d), Outcome::None, "− is greyed at 1×");
        // The language goes round, each press switching at once; closing
        // only closes.
        assert_eq!(b.key(0x4c), Outcome::Language(Lang::Sv));
        assert_eq!(b.lang, Lang::Sv);
        assert_eq!(b.key(0x4c), Outcome::Language(Lang::Fr));
        assert_eq!(b.lang, Lang::Fr);
        for &lang in Lang::ALL[3..].iter().chain(&[Lang::En]) {
            assert_eq!(b.key(0x4c), Outcome::Language(lang));
        }
        assert_eq!(b.key(0x1b), Outcome::Close);
        assert_eq!(b.key(0x57), Outcome::None, "no CD to leave");
        b.lang_from = LangFrom::Pack;
        assert_eq!(b.key(0x4c), Outcome::None, "a data folder's language stays");
        assert_eq!(b.key(0x57), Outcome::None, "no CD to leave");
        assert_eq!(b.lang, Lang::En);
        b.lang_from = LangFrom::Cd;
        assert_eq!(b.key(0x4c), Outcome::None, "a CD's language stays");
        assert_eq!(b.lang, Lang::En);
        assert_eq!(b.key(0x57), Outcome::PlayWithoutCd);
        assert_eq!(b.key(0x43), Outcome::ChangeCd);
        assert_eq!(b.key(0x1b), Outcome::Close);
    }
}
