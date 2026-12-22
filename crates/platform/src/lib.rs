//! The window, input and display. The game hands over an 8-bit framebuffer
//! and a palette each frame, and a true-colour picture over part of it
//! (a film); the GPU does the palette lookup and scales the picture to
//! the window by the UI scale, letterboxed, keeping the pixels sharp at
//! scales that aren't whole.
//! [`audio`] plays the sound.
//!
//! The window is resizable. Its client area divided by the UI scale (1
//! to [`MAX_UI_SCALE`] in quarters, from the display's scale factor
//! unless the command line or the settings file fixes it, [`UiScale`])
//! is the desktop the game lays out for ([`App::resize`]), as the
//! original laid out for the Windows desktop. F11 or Alt+Enter (and
//! Ctrl+Cmd+F on macOS) toggle borderless fullscreen; those keys don't
//! reach the game. The window's size, position and fullscreen state are
//! remembered in the port's settings file ([`settings`]). The mouse
//! pointer is the system's, in the shape the frame asks for ([`Cursor`]).
//! [`theme`] tells whether the system is in dark mode. A file dropped
//! onto the window goes to [`App::dropped`], text read from the
//! [`clipboard`] to [`App::pasted`]. [`run`] may run more than once,
//! one window after another (natively).

//!
//! In the browser (`wasm32`, `docs/web.md`) the window is the page's
//! `<canvas id="widget">`, the GPU set up asynchronously (WebGPU, else
//! WebGL2), the files come from what's mounted ([`fs`], [`data`]), and
//! what would go to the terminal goes to the console ([`web`]).

/// In the browser `std`'s standard error goes nowhere: what the platform
/// says goes to the console.
#[cfg(target_arch = "wasm32")]
macro_rules! eprintln {
    ($($t:tt)*) => {
        $crate::web::log(&format!($($t)*))
    };
}

pub mod audio;
pub mod clipboard;
pub mod data;
mod display;
pub mod fs;
mod keys;
pub mod settings;
pub mod storage;
pub mod theme;
#[cfg(target_arch = "wasm32")]
pub mod web;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use web_time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, Touch, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, ModifiersState, PhysicalKey};
use winit::window::{CursorIcon, Fullscreen, Window, WindowId};

pub use display::Error;
pub use settings::UiScale;
use settings::WindowSettings;

/// The smallest desktop the game lays out for, the original's minimum.
/// A smaller window gets a framebuffer this big, letterboxed.
pub const MIN_DESKTOP: (u32, u32) = (640, 480);
/// The largest UI scale.
pub const MAX_UI_SCALE: f64 = 4.0;
/// The window's client area when neither the command line nor the
/// settings file gives one, in desktop pixels: the original's
/// recommended 800×600.
pub const DEFAULT_DESKTOP: (u32, u32) = (800, 600);

/// How long a finger held still on a touch screen takes to be a double
/// click ([`Runner::long_press`]): longer than the game's double-click time
/// (500 ms), so that the press itself is a click of its own.
const LONG_PRESS: Duration = Duration::from_millis(650);
/// How far (game pixels) a finger may move and still be held still.
const LONG_PRESS_SLOP: i32 = 4;

/// How many pixels of a touchpad's scrolling make one wheel notch.
pub const WHEEL_PIXELS: f64 = 40.0;

/// Adds a wheel event's `delta` to what's left over in `rest` and takes
/// the whole notches out: `(dx, dy)`, scrolling right and up positive,
/// as Windows counts them. Lines are notches, pixels count
/// [`WHEEL_PIXELS`] each; a high-resolution wheel's or a touchpad's
/// fractions add up. (`winit`'s deltas say which way the content moves:
/// up and to the left for a scroll up and right.)
#[must_use]
pub fn wheel_notches(rest: &mut (f64, f64), delta: MouseScrollDelta) -> (i32, i32) {
    let (x, y) = match delta {
        MouseScrollDelta::LineDelta(x, y) => (-f64::from(x), f64::from(y)),
        MouseScrollDelta::PixelDelta(p) => (-p.x / WHEEL_PIXELS, p.y / WHEEL_PIXELS),
    };
    rest.0 += x;
    rest.1 += y;
    let whole = |r: &mut f64| {
        let n = r.trunc();
        *r -= n;
        // A notch count is small; anything past `i32` is noise.
        #[allow(clippy::cast_possible_truncation)]
        let n = n.clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32;
        n
    };
    (whole(&mut rest.0), whole(&mut rest.1))
}

/// How often the game is updated and redrawn.
const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 60);
/// How early natively a step may come before it's due
/// ([`Runner::step_native`]): a timer wakes a little early.
#[cfg(not(target_arch = "wasm32"))]
const NATIVE_SLACK: Duration = Duration::from_millis(2);
/// In the browser every display frame steps, unless it comes sooner than
/// this after the last (a display much faster than 60 Hz): frames come
/// unevenly, and one a little early skipped is a visible jerk.
#[cfg(target_arch = "wasm32")]
const BROWSER_STEP: Duration = Duration::from_millis(6);

/// What the game shows: palette indices, top row first, and 256 RGB colours.
pub struct Frame<'a> {
    pub width: u32,
    pub height: u32,
    pub pixels: &'a [u8],
    pub palette: &'a [[u8; 3]; 256],
    /// A true-colour picture on top.
    pub overlay: Option<Overlay<'a>>,
    /// The mouse pointer's shape over the window (`Screen.Cursor`).
    pub cursor: Cursor,
    /// A pointer of the game's own, shown instead of `cursor`.
    pub cursor_image: Option<CursorImage<'a>>,
    /// The window's title, if the game sets one.
    pub title: Option<&'a str>,
}

/// A pointer picture of the game's own (a Windows cursor resource), shown
/// as the system's pointer, scaled with the picture.
#[derive(Debug, Clone, Copy)]
pub struct CursorImage<'a> {
    /// Tells pictures apart: the same key is the same picture.
    pub key: u32,
    pub width: u16,
    pub height: u16,
    /// The hot spot, from the top left.
    pub hot: (u16, u16),
    /// RGBA, top row first.
    pub rgba: &'a [u8],
}

impl CursorImage<'_> {
    /// The picture `scale` times as big (nearest neighbour), as RGBA.
    #[must_use]
    pub fn scaled(&self, scale: u32) -> Vec<u8> {
        let scale = scale.max(1) as usize;
        let (w, h) = (usize::from(self.width), usize::from(self.height));
        let mut out = Vec::with_capacity(w * h * 4 * scale * scale);
        for y in 0..h * scale {
            for x in 0..w * scale {
                let i = ((y / scale) * w + x / scale) * 4;
                out.extend_from_slice(self.rgba.get(i..i + 4).unwrap_or(&[0; 4]));
            }
        }
        out
    }
}

/// The mouse pointer's shapes the game sets through `Screen.Cursor`
/// (`TScreen.SetCursor`, en 10f8:5dbe), shown as the system's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cursor {
    /// `crDefault` (0): the arrow.
    #[default]
    Default,
    /// `crHourGlass` (-11): the system's busy pointer.
    HourGlass,
    /// `crNoDrop` (-13): the VCL's no-drop pointer, the circle with a
    /// bar (its own resource in the EXE; the system's here).
    NoDrop,
    /// `IDC_IBEAM`: the text pointer, over a text field.
    Text,
}

impl Cursor {
    fn icon(self) -> CursorIcon {
        match self {
            Cursor::Default => CursorIcon::Default,
            Cursor::HourGlass => CursorIcon::Wait,
            Cursor::NoDrop => CursorIcon::NoDrop,
            Cursor::Text => CursorIcon::Text,
        }
    }
}

/// RGB pixels, top row first, `width` × `height` at `x`, `y` in the
/// framebuffer (a film MCI draws into a window, past the palette).
#[derive(Debug, Clone, Copy)]
pub struct Overlay<'a> {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub rgb: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// Input in framebuffer coordinates, which may lie outside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    MouseMove {
        x: i32,
        y: i32,
    },
    MouseDown {
        x: i32,
        y: i32,
        button: Button,
    },
    MouseUp {
        x: i32,
        y: i32,
        button: Button,
    },
    /// The mouse wheel turned at `x`, `y` (a port extension: the
    /// original's Windows 3.1 had no wheel). `dy` is in notches, positive
    /// away from the user (scrolling up), as Windows' `WM_MOUSEWHEEL`
    /// counts them; `dx` in notches scrolling right, from a tilting wheel
    /// or a touchpad.
    /// Touchpads' pixel deltas are added up into notches
    /// ([`WHEEL_PIXELS`] each).
    Wheel {
        x: i32,
        y: i32,
        dx: i32,
        dy: i32,
    },
    /// A Windows virtual-key code (`VK_*`), as `OnKeyDown` gets it.
    KeyDown(u16),
    KeyUp(u16),
    /// Text a key typed, in the keyboard's own layout (`å`, `@` with
    /// `AltGr`, a dead key's `é`), after its [`Input::KeyDown`]: what
    /// Windows' `WM_CHAR` gave the original's text fields. No control
    /// characters, and nothing while Ctrl (without Alt) or the
    /// Command/Windows key is held, as those keys are shortcuts.
    Text(String),
    /// The window's close button.
    Close,
}

/// A text field's text for a touch screen's own text box
/// ([`App::take_text_tapped`]): lines apart by `\n`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub text: String,
    pub multiline: bool,
    /// How many characters it takes.
    pub max: usize,
}

/// Whether the main pointer is a finger: in a phone's or a tablet's
/// browser. Natively it's taken as a mouse.
#[must_use]
pub fn touch_screen() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web::touch_screen();
    #[cfg(not(target_arch = "wasm32"))]
    false
}

/// The least height (game pixels) the automatic UI scale leaves on a
/// touch screen ([`touch_scale`]).
pub const TOUCH_MIN_HEIGHT: u32 = 360;

/// The automatic UI scale on a touch screen: the one that makes the
/// desktop `width` wide (the toolbars, so that they fill the screen's
/// width exactly, not in quarters: a phone's pixels are too small to see
/// the uneven ones) while leaving it [`TOUCH_MIN_HEIGHT`] high; 1 to
/// [`MAX_UI_SCALE`].
#[must_use]
pub fn touch_scale(client: (u32, u32), width: u32) -> f64 {
    let fit = (f64::from(client.0) / f64::from(width.max(1))).min(f64::from(client.1) / f64::from(TOUCH_MIN_HEIGHT));
    fit.clamp(1.0, MAX_UI_SCALE)
}

/// A file dropped onto the window: its name, where it is (natively; the
/// browser gives only its bytes) and its bytes.
#[derive(Debug, Clone)]
pub struct DroppedFile {
    pub name: String,
    pub path: Option<PathBuf>,
    pub data: Vec<u8>,
}

pub trait App {
    /// Advances the game by `elapsed`.
    fn update(&mut self, elapsed: Duration);
    fn input(&mut self, input: Input);
    fn frame(&self) -> Frame<'_>;
    /// Whether the game has quit.
    fn finished(&self) -> bool;
    /// The desktop the game lays out for is now `width` × `height`: the
    /// window's client area divided by the UI scale. Called once before
    /// the first frame and after every change. It may be smaller than
    /// [`MIN_DESKTOP`]; the frame may be bigger than it, and is then
    /// letterboxed.
    fn resize(&mut self, width: u32, height: u32);
    /// A file was dropped onto the window (a port extension).
    fn dropped(&mut self, _file: DroppedFile) {}
    /// Whether the game wants key presses with no text field edited (a
    /// running Keypress): in the browser a touch screen's keyboard comes
    /// up.
    fn wants_text(&self) -> bool {
        false
    }
    /// The text field just pressed, once: after a finger's tap the browser
    /// edits it in a text box of its own ([`App::text_edited`]).
    fn take_text_tapped(&mut self) -> Option<TextEdit> {
        None
    }
    /// The text field's new text, edited in the browser's text box.
    fn text_edited(&mut self, _text: String) {}
    /// How wide the game's toolbars are (game pixels): on a touch screen
    /// the automatic UI scale makes them fill the screen's width.
    fn touch_width(&self) -> u32 {
        MIN_DESKTOP.0
    }
    /// Whether a finger held still on a touch screen is a double click
    /// ([`LONG_PRESS`]); while the game runs a held finger is a held
    /// button.
    fn long_press_doubles(&self) -> bool {
        false
    }
    /// A file or folder dropped onto the window natively, before it's
    /// read for [`App::dropped`]: whether the app took it as it is (a CD
    /// image, too big to read whole).
    fn dropped_path(&mut self, _path: &Path) -> bool {
        false
    }
    /// The clipboard's text, as [`clipboard::request_text`] asked.
    fn pasted(&mut self, _text: String) {}
    /// A UI scale the game asks for now (its settings), asked once each
    /// frame: the window follows it at once and remembers it.
    fn take_ui_scale(&mut self) -> Option<UiScale> {
        None
    }
    /// The UI scale asked for and the one it gives now, which is smaller
    /// while an automatic one doesn't fit; called before the first frame
    /// and after every change.
    fn ui_scale_changed(&mut self, _asked: UiScale, _scale: f64) {}
    /// Full screen on or off as the game asks now (its settings), asked
    /// once each frame.
    fn take_fullscreen(&mut self) -> Option<bool> {
        None
    }
    /// The window went full screen or back (also by F11 or the browser);
    /// called before the first frame and after every change.
    fn fullscreen_changed(&mut self, _on: bool) {}
}

/// How the window opens; what isn't given comes from the settings file.
#[derive(Debug, Clone, Default)]
pub struct WindowOptions {
    /// The client area's size in logical pixels (`--window-size=WxH`).
    pub size: Option<(u32, u32)>,
    /// Fullscreen or not (`--fullscreen`, `--windowed`).
    pub fullscreen: Option<bool>,
    /// The UI scale (`--ui-scale=N|auto`).
    pub ui_scale: Option<UiScale>,
    /// The settings file the window's state is read from and written back
    /// to when the game ends; none to remember nothing.
    pub settings_file: Option<PathBuf>,
    /// The name the desktop knows the program by: on Linux the Wayland
    /// app id and the X11 class, which a desktop matches to the program's
    /// `.desktop` file (and so finds its icon) by.
    pub app_id: Option<String>,
    /// The window's own icon (its title bar and task bar on Windows and
    /// X11), as raw RGBA.
    pub icon: Option<WindowIcon>,
}

/// A window icon: `width` by `height` pixels, RGBA, row by row.
#[derive(Debug, Clone, Copy)]
pub struct WindowIcon {
    pub rgba: &'static [u8],
    pub width: u32,
    pub height: u32,
}

/// `scale` to the nearest quarter, 1 to [`MAX_UI_SCALE`].
fn quarters(scale: f64) -> f64 {
    ((scale * 4.0).round() / 4.0).clamp(1.0, MAX_UI_SCALE)
}

/// The UI scale for a client area `client` (physical pixels) on a display
/// with `scale_factor`, in quarters from 1 to [`MAX_UI_SCALE`]: a fixed
/// one as it is, else the scale factor, made smaller while the desktop
/// it leaves would be smaller than [`MIN_DESKTOP`].
#[must_use]
pub fn ui_scale(client: (u32, u32), scale_factor: f64, scale: UiScale) -> f64 {
    let auto = match scale {
        UiScale::Fixed(n) => return quarters(n),
        UiScale::Auto => quarters(scale_factor),
    };
    let fits = |s: f64| {
        let d = desktop(client, s);
        d.0 >= MIN_DESKTOP.0 && d.1 >= MIN_DESKTOP.1
    };
    let mut scale = auto;
    while scale > 1.0 && !fits(scale) {
        scale -= 0.25;
    }
    scale
}

/// The desktop a client area `client` gives at UI scale `scale`.
#[must_use]
pub fn desktop(client: (u32, u32), scale: f64) -> (u32, u32) {
    let scale = scale.max(1.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // A hair over, so that a scale that divides a size exactly (a touch
    // screen's, `touch_scale`) isn't a pixel short by rounding.
    let at = |px: u32| (f64::from(px) / scale + 1e-6).floor() as u32;
    (at(client.0), at(client.1))
}

/// How many times the game's pointer picture is enlarged, for a game
/// pixel `scale` window pixels big on a display with `scale_factor`: the
/// browser and macOS take a pointer picture in logical units (CSS pixels,
/// points) and enlarge it by the scale factor themselves, the others take
/// it in the display's own pixels (Wayland too: winit gives the compositor
/// its buffer scale, or a viewport of the picture's size over it).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn cursor_scale(scale: f64, scale_factor: f64) -> u32 {
    let logical = cfg!(any(target_arch = "wasm32", target_os = "macos"));
    let s = if logical { scale / scale_factor.max(0.25) } else { scale };
    (s.round() as u32).max(1)
}

/// Whether `code` with `modifiers` toggles fullscreen: F11, Alt+Enter, and
/// Ctrl+Cmd+F on macOS.
fn fullscreen_key(code: KeyCode, modifiers: ModifiersState) -> bool {
    match code {
        KeyCode::F11 => true,
        KeyCode::Enter | KeyCode::NumpadEnter => modifiers.alt_key(),
        KeyCode::KeyF => cfg!(target_os = "macos") && modifiers.control_key() && modifiers.super_key(),
        _ => false,
    }
}

/// What was last set on the window: the pointer (a system one or the
/// game's, by key and scale, with the game's made so far) and the title.
#[derive(Default)]
struct Shown {
    cursor: Cursor,
    custom: Option<(u32, u32)>,
    custom_cursors: std::collections::HashMap<(u32, u32), winit::window::CustomCursor>,
    title: String,
}

impl Shown {
    /// Sets `frame`'s pointer and title on `w` where they changed.
    fn update(&mut self, w: &Window, event_loop: &ActiveEventLoop, frame: &Frame<'_>, ui_scale: f64) {
        if let Some(img) = frame.cursor_image {
            let v = display::View::new(w.inner_size(), frame.width, frame.height, ui_scale);
            let scale = cursor_scale(f64::from(v.scale), w.scale_factor());
            let key = (img.key, scale);
            if self.custom != Some(key) {
                if let std::collections::hash_map::Entry::Vacant(e) = self.custom_cursors.entry(key) {
                    let (hx, hy) = img.hot;
                    let s = u16::try_from(scale).unwrap_or(1);
                    let source = winit::window::CustomCursor::from_rgba(
                        img.scaled(scale),
                        img.width * s,
                        img.height * s,
                        hx * s,
                        hy * s,
                    );
                    if let Ok(src) = source {
                        e.insert(event_loop.create_custom_cursor(src));
                    }
                }
                if let Some(cursor) = self.custom_cursors.get(&key) {
                    w.set_cursor(cursor.clone());
                }
                self.custom = Some(key);
            }
        } else if frame.cursor != self.cursor || self.custom.is_some() {
            self.custom = None;
            self.cursor = frame.cursor;
            w.set_cursor(frame.cursor.icon());
        }
        if let Some(t) = frame.title
            && t != self.title
        {
            t.clone_into(&mut self.title);
            w.set_title(t);
        }
    }
}

struct Runner<A> {
    app: A,
    title: String,
    /// The window's size and fullscreen (the page has no window to
    /// size), the UI scale and the settings file.
    options: WindowOptions,
    window: Option<(Arc<Window>, display::Display)>,
    last: Instant,
    /// Natively: when the next step is due, a frame after the last was
    /// due, so that steps keep to 60 a second however the events wake the
    /// loop.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    due: Instant,
    /// In the browser: when a frame was asked for that hasn't come yet.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    frame_asked: Option<Instant>,
    mouse: (i32, i32),
    /// The finger that is the mouse on a touch screen, while it's down.
    finger: Option<u64>,
    /// Full screen as last told to the game.
    told_fullscreen: Option<bool>,
    /// When and where the finger came down, while it may still be a long
    /// press: held still, not yet one.
    pressing: Option<(Instant, (i32, i32))>,
    /// The finger's long press was a double click: the rest of its touch is
    /// ignored.
    pressed_long: bool,
    error: Option<Error>,
    /// The desktop last handed to [`App::resize`].
    desktop: (u32, u32),
    /// The UI scale asked for, and the one it gave last.
    ui: UiScale,
    scale: f64,
    /// What the game was last told of them.
    told: Option<(UiScale, f64)>,
    modifiers: ModifiersState,
    /// The wheel's movement not yet handed on as whole notches.
    wheel: (f64, f64),
    /// Keys whose press toggled fullscreen, whose release the game
    /// doesn't get either.
    swallowed: Vec<KeyCode>,
    /// The code each key held down was given, which its release gets too
    /// (a letter's code follows the layout: [`layout_letter`]).
    held: Vec<(KeyCode, u16)>,
    /// What the settings file gets at the end: the windowed size and
    /// position, and whether the window is fullscreen.
    remembered: WindowSettings,
    /// The pointer and the title last set on the window.
    shown: Shown,
    /// The browser's window while its GPU is being set up, and where the
    /// display comes when it is.
    #[cfg(target_arch = "wasm32")]
    pending: Option<(Arc<Window>, display::Pending)>,
}

impl<A: App> Runner<A> {
    /// The game's step, if `min` has passed since the last: whether it
    /// took one.
    #[cfg(target_arch = "wasm32")]
    fn step(&mut self, min: Duration) -> bool {
        let now = Instant::now();
        if now < self.last + min {
            return false;
        }
        self.app.update(now - self.last);
        self.last = now;
        true
    }

    /// Natively the game's step, if it's due (or nearly, [`NATIVE_SLACK`]):
    /// whether it took one. The next is due a frame after this one was,
    /// or, after a stall, a frame from now.
    #[cfg(not(target_arch = "wasm32"))]
    fn step_native(&mut self) -> bool {
        let now = Instant::now();
        if now + NATIVE_SLACK < self.due {
            return false;
        }
        self.app.update(now - self.last);
        self.last = now;
        self.due = if now > self.due + FRAME {
            now + FRAME
        } else {
            self.due + FRAME
        };
        true
    }

    /// A mouse button pressed or let go.
    fn mouse_button(&mut self, state: ElementState, b: MouseButton) {
        if state == ElementState::Pressed {
            audio::resume();
        }
        let button = match b {
            MouseButton::Right => Some(Button::Right),
            MouseButton::Middle => Some(Button::Middle),
            MouseButton::Left => Some(Button::Left),
            _ => None,
        };
        if let Some(button) = button {
            let (x, y) = self.mouse;
            self.app.input(match state {
                ElementState::Pressed => Input::MouseDown { x, y, button },
                ElementState::Released => Input::MouseUp { x, y, button },
            });
            // With a mouse a text field is typed into in place.
            let _ = self.app.take_text_tapped();
        }
    }

    /// A touch screen: the first finger down is the mouse with its left
    /// button held (the game has no use for the others), moved to where
    /// it touches first, so that what's under it is pointed at as the
    /// mouse would; other fingers meanwhile are ignored.
    fn touch(&mut self, t: Touch) {
        let (x, y) = self.to_frame(t.location);
        match t.phase {
            TouchPhase::Started if self.finger.is_none() => {
                self.finger = Some(t.id);
                self.pressing = Some((Instant::now(), (x, y)));
                self.pressed_long = false;
                audio::resume();
                self.mouse = (x, y);
                self.app.input(Input::MouseMove { x, y });
                self.app.input(Input::MouseDown {
                    x,
                    y,
                    button: Button::Left,
                });
            }
            TouchPhase::Moved if self.finger == Some(t.id) && self.pressed_long => {}
            TouchPhase::Moved if self.finger == Some(t.id) && (x, y) != self.mouse => {
                if self
                    .pressing
                    .is_some_and(|(_, p)| (p.0 - x).abs() > LONG_PRESS_SLOP || (p.1 - y).abs() > LONG_PRESS_SLOP)
                {
                    self.pressing = None;
                }
                self.mouse = (x, y);
                self.app.input(Input::MouseMove { x, y });
            }
            TouchPhase::Ended | TouchPhase::Cancelled if self.finger == Some(t.id) && self.pressed_long => {
                self.finger = None;
            }
            TouchPhase::Ended | TouchPhase::Cancelled if self.finger == Some(t.id) => {
                self.finger = None;
                self.pressing = None;
                if (x, y) != self.mouse {
                    self.mouse = (x, y);
                    self.app.input(Input::MouseMove { x, y });
                }
                self.app.input(Input::MouseUp {
                    x,
                    y,
                    button: Button::Left,
                });
                // A tapped text field: the browser's own text box edits it.
                if let Some(field) = self.app.take_text_tapped() {
                    #[cfg(target_arch = "wasm32")]
                    web::edit_text(&field);
                    #[cfg(not(target_arch = "wasm32"))]
                    let _ = field;
                }
            }
            _ => {}
        }
    }

    /// A finger held still for [`LONG_PRESS`] is a double click where it
    /// came down (the game's double click opens a part's settings), if the
    /// game takes it so: it lets go, then clicks there twice (the press,
    /// held past the double-click time, was a click of its own).
    fn long_press(&mut self) {
        let Some((since, (x, y))) = self.pressing else { return };
        if Instant::now() < since + LONG_PRESS {
            return;
        }
        self.pressing = None;
        if !self.app.long_press_doubles() {
            return;
        }
        self.pressed_long = true;
        let (mx, my) = self.mouse;
        let left = Button::Left;
        self.app.input(Input::MouseUp {
            x: mx,
            y: my,
            button: left,
        });
        if (x, y) != self.mouse {
            self.mouse = (x, y);
            self.app.input(Input::MouseMove { x, y });
        }
        for _ in 0..2 {
            self.app.input(Input::MouseDown { x, y, button: left });
            self.app.input(Input::MouseUp { x, y, button: left });
        }
        let _ = self.app.take_text_tapped();
    }

    fn to_frame(&self, pos: PhysicalPosition<f64>) -> (i32, i32) {
        let Some((window, _)) = &self.window else {
            return (0, 0);
        };
        let f = self.app.frame();
        let v = display::View::new(window.inner_size(), f.width, f.height, self.scale);
        #[allow(clippy::cast_possible_truncation)]
        let at = |p: f64, offset: f32| ((p - f64::from(offset)) / f64::from(v.scale)).floor() as i32;
        (at(pos.x, v.offset[0]), at(pos.y, v.offset[1]))
    }

    /// Works out the desktop from the window's size and tells the game if
    /// it changed.
    fn update_desktop(&mut self) {
        let Some((window, _)) = &self.window else { return };
        let size = window.inner_size();
        let client = (size.width, size.height);
        let scale = if self.ui == UiScale::Auto && touch_screen() {
            touch_scale(client, self.app.touch_width())
        } else {
            ui_scale(client, window.scale_factor(), self.ui)
        };
        let desktop = desktop(client, scale);
        // Scales are whole quarters, exact in a float.
        #[allow(clippy::float_cmp)]
        if scale != self.scale {
            self.scale = scale;
            window.request_redraw();
        }
        if desktop != self.desktop && desktop.0 > 0 && desktop.1 > 0 {
            self.desktop = desktop;
            self.app.resize(desktop.0, desktop.1);
            window.request_redraw();
        }
        if self.told != Some((self.ui, scale)) {
            self.told = Some((self.ui, scale));
            self.app.ui_scale_changed(self.ui, scale);
        }
    }

    /// The game asks for UI scale `ui`: the window follows it, and the
    /// settings file has it at once.
    fn set_ui(&mut self, ui: UiScale) {
        if ui == self.ui {
            return;
        }
        self.ui = ui;
        self.remembered.ui_scale = Some(ui);
        if let Some(path) = &self.options.settings_file
            && let Err(e) = settings::save_value(path, "ui_scale", &ui.to_string())
        {
            eprintln!("{}: {e}", path.display());
        }
        self.update_desktop();
    }

    /// Stops on `error`, which `run` returns natively and the page
    /// shows in the browser.
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: Error) {
        #[cfg(target_arch = "wasm32")]
        web::show_error(&error.to_string());
        self.error = Some(error);
        event_loop.exit();
    }

    /// Ends the event loop as the game finished; in the browser, whose
    /// canvas would just stop, the page says so.
    fn exit(event_loop: &ActiveEventLoop) {
        #[cfg(target_arch = "wasm32")]
        if !event_loop.exiting() {
            web::show_status("The game has ended. Reload the page to play again.", false);
        }
        event_loop.exit();
    }

    /// In the browser: takes the display once its GPU is set up.
    #[cfg(target_arch = "wasm32")]
    fn take_display(&mut self, event_loop: &ActiveEventLoop) {
        let Some((_, slot)) = &self.pending else { return };
        let Some(result) = slot.borrow_mut().take() else {
            return;
        };
        let Some((window, _)) = self.pending.take() else { return };
        match result {
            Ok(d) => {
                self.window = Some((window, d));
                self.update_desktop();
                self.last = Instant::now();
            }
            Err(e) => self.fail(event_loop, e),
        }
    }

    fn toggle_fullscreen(&mut self) {
        let Some((window, _)) = &self.window else { return };
        let full = window.fullscreen().is_none();
        self.set_fullscreen(full);
    }

    fn set_fullscreen(&mut self, on: bool) {
        let Some((window, _)) = &self.window else { return };
        window.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
        self.remembered.fullscreen = on;
    }

    /// Tells the game if the window went full screen or back.
    fn tell_fullscreen(&mut self) {
        let Some((window, _)) = &self.window else { return };
        let on = window.fullscreen().is_some();
        if self.told_fullscreen != Some(on) {
            self.told_fullscreen = Some(on);
            self.app.fullscreen_changed(on);
        }
    }

    /// A key, unless it toggles fullscreen; `letter` is the letter it
    /// types in the keyboard's layout. Whether what it types goes on to
    /// the game (a key the game has no code for types too).
    fn key(&mut self, code: KeyCode, letter: Option<u16>, pressed: bool, repeat: bool) -> bool {
        if pressed && fullscreen_key(code, self.modifiers) {
            if !repeat {
                self.toggle_fullscreen();
            }
            if !self.swallowed.contains(&code) {
                self.swallowed.push(code);
            }
            return false;
        }
        if !pressed && let Some(i) = self.swallowed.iter().position(|&c| c == code) {
            self.swallowed.swap_remove(i);
            return false;
        }
        // A key the game has no code for still types what it types.
        let Some(vk) = keys::virtual_key(code) else {
            return pressed;
        };
        let held = self.held.iter().position(|&(c, _)| c == code);
        let vk = match (pressed, held) {
            (true, Some(i)) => self.held[i].1,
            (true, None) => {
                let vk = letter.unwrap_or(vk);
                self.held.push((code, vk));
                vk
            }
            (false, Some(i)) => self.held.swap_remove(i).1,
            (false, None) => vk,
        };
        self.app
            .input(if pressed { Input::KeyDown(vk) } else { Input::KeyUp(vk) });
        pressed
    }

    /// The text a key typed, unless it's a shortcut.
    fn typed(&mut self, text: &str) {
        let m = self.modifiers;
        if (m.control_key() && !m.alt_key()) || m.super_key() {
            return;
        }
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        if !text.is_empty() {
            self.app.input(Input::Text(text));
        }
    }
}

/// The letter key `key` is in the keyboard's layout, as Windows'
/// virtual-key code (`A` on an AZERTY keyboard's Q key, as Windows has
/// it): `None` for anything but a letter A to Z.
fn layout_letter(key: &Key) -> Option<u16> {
    let Key::Character(s) = key else { return None };
    let mut chars = s.chars();
    let c = chars.next()?;
    (chars.next().is_none() && c.is_ascii_alphabetic()).then(|| u16::from(c.to_ascii_uppercase() as u8))
}

impl<A: App> ApplicationHandler for Runner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        self.resumed_web(event_loop);
        #[cfg(not(target_arch = "wasm32"))]
        self.resumed_native(event_loop);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        #[cfg(target_arch = "wasm32")]
        self.take_display(event_loop);
        self.handle(event_loop, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_arch = "wasm32")]
        {
            self.take_display(event_loop);
            for f in web::take_drops() {
                self.app.dropped(f);
            }
            for text in web::take_edited() {
                self.app.text_edited(text);
            }
            for (vk, down) in web::take_typed() {
                self.app.input(if down { Input::KeyDown(vk) } else { Input::KeyUp(vk) });
            }
        }
        self.long_press();
        for t in clipboard::take_pasted() {
            self.app.pasted(t);
        }
        if let Some(ui) = self.app.take_ui_scale() {
            self.set_ui(ui);
        }
        if let Some(on) = self.app.take_fullscreen() {
            self.set_fullscreen(on);
        }
        self.tell_fullscreen();
        // In the browser the game steps with the display's frames
        // (`requestAnimationFrame`), each frame asking for the next, so
        // that every step is shown once; this only starts the loop, or
        // starts it again should a frame not come. Elsewhere a timer steps.
        #[cfg(target_arch = "wasm32")]
        {
            let now = Instant::now();
            if self.frame_asked.is_none_or(|t| now >= t + 4 * FRAME) && self.window.is_some() {
                // No frame for a while: the tab is hidden or the canvas off
                // the screen, where the browser stops them. The game goes on
                // unseen, as often as the browser wakes the page.
                if self.frame_asked.is_some() {
                    self.step(BROWSER_STEP);
                }
                if let Some((w, _)) = &self.window {
                    w.request_redraw();
                }
                self.frame_asked = Some(now);
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(now + 4 * FRAME));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.step_native()
                && let Some((w, _)) = &self.window
            {
                w.request_redraw();
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(self.due));
        }
        if self.app.finished() {
            Self::exit(event_loop);
        }
    }
}

impl<A: App> Runner<A> {
    /// In the browser: the page's canvas as the window, which follows
    /// the page's layout; the GPU is set up asynchronously and the
    /// display taken when it's there ([`Runner::take_display`]).
    #[cfg(target_arch = "wasm32")]
    fn resumed_web(&mut self, event_loop: &ActiveEventLoop) {
        use winit::platform::web::WindowAttributesExtWebSys;

        if self.pending.is_some() {
            return;
        }
        // The page's size is its own; only the UI scale is remembered.
        let saved = self.options.settings_file.as_deref().map(WindowSettings::load);
        self.ui = self
            .options
            .ui_scale
            .or(saved.and_then(|s| s.ui_scale))
            .unwrap_or_default();
        web::watch_drops();
        let canvas = web::canvas();
        let append = canvas.is_none();
        let attrs = Window::default_attributes()
            .with_title(self.title.clone())
            .with_canvas(canvas)
            .with_append(append)
            .with_prevent_default(true)
            .with_focusable(true);
        match event_loop.create_window(attrs) {
            Ok(w) => {
                let w = Arc::new(w);
                w.focus_window();
                if let Some(c) = winit::platform::web::WindowExtWebSys::canvas(&*w) {
                    web::setup_text(&c);
                }
                let slot = display::Display::start(event_loop, Arc::clone(&w));
                self.pending = Some((w, slot));
            }
            Err(e) => self.fail(event_loop, Error::Window(e.to_string())),
        }
        self.last = Instant::now();
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn resumed_native(&mut self, event_loop: &ActiveEventLoop) {
        let saved = self
            .options
            .settings_file
            .as_deref()
            .map_or_default(WindowSettings::load);
        self.ui = self.options.ui_scale.or(saved.ui_scale).unwrap_or_default();
        // By default the desktop is 800×600: at a fixed UI scale that many
        // pixels times the scale, else that many points.
        let size = self.options.size.or(saved.size).unwrap_or_else(|| {
            let UiScale::Fixed(n) = self.ui else {
                return DEFAULT_DESKTOP;
            };
            let factor = event_loop.primary_monitor().map_or(1.0, |m| m.scale_factor()).max(0.25);
            let n = quarters(n);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let points = |px: u32| (f64::from(px) * n / factor).ceil() as u32;
            (points(DEFAULT_DESKTOP.0), points(DEFAULT_DESKTOP.1))
        });
        let fullscreen = self.options.fullscreen.unwrap_or(saved.fullscreen);
        self.remembered = WindowSettings {
            size: Some(size),
            position: saved.position,
            fullscreen,
            ui_scale: Some(self.ui),
        };
        let mut attrs = Window::default_attributes()
            .with_title(self.title.clone())
            .with_inner_size(LogicalSize::new(size.0, size.1))
            .with_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)));
        if let Some((x, y)) = saved.position {
            attrs = attrs.with_position(PhysicalPosition::new(x, y));
        }
        if let Some(i) = self.options.icon {
            match winit::window::Icon::from_rgba(i.rgba.to_vec(), i.width, i.height) {
                Ok(icon) => attrs = attrs.with_window_icon(Some(icon)),
                Err(e) => eprintln!("the window icon: {e}"),
            }
        }
        #[cfg(any(
            target_os = "linux",
            target_os = "freebsd",
            target_os = "dragonfly",
            target_os = "netbsd",
            target_os = "openbsd"
        ))]
        if let Some(id) = &self.options.app_id {
            // (the X11 and the Wayland extension set the same name)
            use winit::platform::wayland::WindowAttributesExtWayland;
            attrs = attrs.with_name(id.clone(), id.clone());
        }
        let result = event_loop
            .create_window(attrs)
            .map_err(|e| Error::Window(e.to_string()))
            .and_then(|w| {
                let w = Arc::new(w);
                let d = display::Display::new(event_loop, w.clone())?;
                Ok((w, d))
            });
        match result {
            Ok(w) => self.window = Some(w),
            Err(e) => {
                self.fail(event_loop, e);
                return;
            }
        }
        self.update_desktop();
        self.last = Instant::now();
    }

    fn handle(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.app.input(Input::Close),
            WindowEvent::Resized(size) => {
                if let Some((w, d)) = &mut self.window {
                    d.resize(size);
                    if w.fullscreen().is_none() && size.width > 0 && size.height > 0 {
                        let logical: LogicalSize<u32> = size.to_logical(w.scale_factor());
                        self.remembered.size = Some((logical.width, logical.height));
                    }
                }
                self.update_desktop();
            }
            WindowEvent::ScaleFactorChanged { .. } => self.update_desktop(),
            WindowEvent::Moved(position) => {
                if let Some((w, _)) = &self.window
                    && w.fullscreen().is_none()
                {
                    self.remembered.position = Some((position.x, position.y));
                }
            }
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::CursorMoved { position, .. } => {
                let (x, y) = self.to_frame(position);
                if (x, y) != self.mouse {
                    self.mouse = (x, y);
                    self.app.input(Input::MouseMove { x, y });
                }
            }
            WindowEvent::MouseInput { state, button: b, .. } => self.mouse_button(state, b),
            WindowEvent::Touch(t) => self.touch(t),
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = wheel_notches(&mut self.wheel, delta);
                if (dx, dy) != (0, 0) {
                    let (x, y) = self.mouse;
                    self.app.input(Input::Wheel { x, y, dx, dy });
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed {
                    audio::resume();
                }
                if let PhysicalKey::Code(code) = event.physical_key {
                    let letter = layout_letter(&event.logical_key);
                    if self.key(code, letter, event.state == ElementState::Pressed, event.repeat)
                        && let Some(text) = &event.text
                    {
                        self.typed(text);
                    }
                }
            }
            WindowEvent::DroppedFile(path) if self.app.dropped_path(&path) => {}
            WindowEvent::DroppedFile(path) => match std::fs::read(&path) {
                Ok(data) => self.app.dropped(DroppedFile {
                    name: path.file_name().map_or_default(|n| n.to_string_lossy().into_owned()),
                    path: Some(path),
                    data,
                }),
                Err(e) => eprintln!("{}: {e}", path.display()),
            },
            WindowEvent::RedrawRequested => {
                #[cfg(target_arch = "wasm32")]
                {
                    self.long_press();
                    self.step(BROWSER_STEP);
                    web::want_text(self.app.wants_text());
                }
                if let Some((w, d)) = &mut self.window {
                    // The next frame, asked for once this one is over
                    // (winit drops a request made during it).
                    #[cfg(target_arch = "wasm32")]
                    {
                        let next = Arc::clone(w);
                        wasm_bindgen_futures::spawn_local(async move { next.request_redraw() });
                        self.frame_asked = Some(Instant::now());
                    }
                    let frame = self.app.frame();
                    self.shown.update(w, event_loop, &frame, self.scale);
                    // Every frame is shown again, changed or not: a window
                    // system, or the browser behind a phone's keyboard, may
                    // have lost what it showed. Only what changed is sent.
                    if let Err(e) = d.draw(&frame, self.scale) {
                        self.fail(event_loop, e);
                    }
                }
            }
            _ => {}
        }
        if self.app.finished() {
            Self::exit(event_loop);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    /// The event loop, kept for the next [`run`]: winit makes only one.
    static EVENT_LOOP: std::cell::RefCell<Option<EventLoop<()>>> = const { std::cell::RefCell::new(None) };
}

/// Opens a window as `options` say and runs `app` until it finishes or
/// the event loop ends, then remembers the window in the settings file.
/// Natively it can run again, with another window, after it returns.
///
/// # Errors
/// If no window or GPU device can be set up.
pub fn run<A: App + 'static>(title: &str, options: WindowOptions, app: A) -> Result<(), Error> {
    let ui = options.ui_scale.unwrap_or_default();
    let runner = Runner {
        app,
        title: title.to_owned(),
        options,
        window: None,
        last: Instant::now(),
        due: Instant::now(),
        frame_asked: None,
        mouse: (0, 0),
        finger: None,
        told_fullscreen: None,
        pressing: None,
        pressed_long: false,
        error: None,
        desktop: (0, 0),
        ui,
        scale: 1.0,
        told: None,
        modifiers: ModifiersState::empty(),
        wheel: (0.0, 0.0),
        swallowed: Vec::new(),
        held: Vec::new(),
        remembered: WindowSettings::default(),
        shown: Shown {
            title: title.to_owned(),
            ..Shown::default()
        },
        #[cfg(target_arch = "wasm32")]
        pending: None,
    };
    // The browser's event loop runs from the page's events after this
    // returns; nothing is remembered at the end, the page has no window
    // to place.
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        let event_loop = EventLoop::new().map_err(|e| Error::Window(e.to_string()))?;
        event_loop.spawn_app(runner);
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    run_native(runner)
}

#[cfg(not(target_arch = "wasm32"))]
fn run_native<A: App>(mut runner: Runner<A>) -> Result<(), Error> {
    use winit::platform::run_on_demand::EventLoopExtRunOnDemand;

    let mut event_loop = match EVENT_LOOP.take() {
        Some(l) => l,
        None => EventLoop::new().map_err(|e| Error::Window(e.to_string()))?,
    };
    let ran = event_loop.run_app_on_demand(&mut runner);
    EVENT_LOOP.set(Some(event_loop));
    ran.map_err(|e| Error::Window(e.to_string()))?;
    if let Some(path) = &runner.options.settings_file
        && runner.remembered.size.is_some()
        && let Err(e) = runner.remembered.save(path)
    {
        eprintln!("{}: {e}", path.display());
    }
    runner.error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_follow_the_layout() {
        let ch = |s: &str| Key::Character(s.into());
        assert_eq!(layout_letter(&ch("a")), Some(0x41));
        assert_eq!(layout_letter(&ch("Q")), Some(0x51));
        assert_eq!(layout_letter(&ch("å")), None);
        assert_eq!(layout_letter(&ch(";")), None);
        assert_eq!(layout_letter(&ch("ab")), None);
        assert_eq!(layout_letter(&Key::Named(winit::keyboard::NamedKey::Enter)), None);
    }

    #[test]
    fn wheel_notches_add_up() {
        let mut rest = (0.0, 0.0);
        assert_eq!(wheel_notches(&mut rest, MouseScrollDelta::LineDelta(0.0, 1.0)), (0, 1));
        assert_eq!(
            wheel_notches(&mut rest, MouseScrollDelta::LineDelta(0.0, -2.0)),
            (0, -2)
        );
        // Content moving left is a scroll right.
        assert_eq!(wheel_notches(&mut rest, MouseScrollDelta::LineDelta(-1.0, 0.0)), (1, 0));
        // Fractions wait until they make a notch.
        assert_eq!(wheel_notches(&mut rest, MouseScrollDelta::LineDelta(0.0, 0.5)), (0, 0));
        assert_eq!(wheel_notches(&mut rest, MouseScrollDelta::LineDelta(0.0, 0.5)), (0, 1));
        let px = |y| MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, y));
        assert_eq!(wheel_notches(&mut rest, px(30.0)), (0, 0));
        assert_eq!(wheel_notches(&mut rest, px(30.0)), (0, 1));
        assert_eq!(wheel_notches(&mut rest, px(-100.0)), (0, -2));
    }

    #[test]
    #[allow(clippy::float_cmp)]
    fn touch_scales_fill_the_width() {
        // A phone upright, 720 pixels across: toolbars 507 wide fill it.
        assert_eq!(touch_scale((720, 1600), 507), 720.0 / 507.0);
        // On its side the height decides.
        assert_eq!(touch_scale((2400, 1000), 507), 1000.0 / 360.0);
        // Never below 1 nor above the most.
        assert_eq!(touch_scale((400, 300), 505), 1.0);
        assert_eq!(touch_scale((9000, 9000), 505), MAX_UI_SCALE);
    }

    #[test]
    fn cursor_scales() {
        // At UI scale 2 on a display of scale factor 2, the pointer's pixels
        // are 2 window pixels: twice as big where the window system wants
        // its own pixels, as it is where it enlarges it itself.
        let logical = cfg!(any(target_arch = "wasm32", target_os = "macos"));
        assert_eq!(cursor_scale(2.0, 2.0), if logical { 1 } else { 2 });
        assert_eq!(cursor_scale(1.5, 1.5), if logical { 1 } else { 2 });
        assert_eq!(cursor_scale(1.0, 1.0), 1);
        assert_eq!(cursor_scale(3.0, 1.5), if logical { 2 } else { 3 });
    }

    #[test]
    #[allow(clippy::float_cmp)]
    fn ui_scales() {
        let auto = UiScale::Auto;
        assert_eq!(ui_scale((1600, 1200), 2.0, auto), 2.0);
        assert_eq!(ui_scale((1600, 1200), 1.0, auto), 1.0);
        // The default window at 150% and 125%: 800×600 either way.
        assert_eq!(ui_scale((1200, 900), 1.5, auto), 1.5);
        assert_eq!(ui_scale((1000, 750), 1.25, auto), 1.25);
        // Too small for 640×480 at 2: the largest quarter that fits.
        assert_eq!(ui_scale((1200, 900), 2.0, auto), 1.75);
        assert_eq!(ui_scale((700, 500), 2.0, auto), 1.0);
        assert_eq!(ui_scale((3840, 2160), 3.0, auto), 3.0);
        assert_eq!(ui_scale((3840, 2160), 9.0, auto), 4.0);
        // A browser zoomed to 110%: the nearest quarter.
        assert_eq!(ui_scale((1920, 1080), 1.1, auto), 1.0);
        assert_eq!(ui_scale((800, 600), 1.0, UiScale::Fixed(2.0)), 2.0);
        assert_eq!(ui_scale((800, 600), 1.0, UiScale::Fixed(1.6)), 1.5);
        assert_eq!(ui_scale((800, 600), 1.0, UiScale::Fixed(7.0)), 4.0);
        assert_eq!(ui_scale((800, 600), 1.0, UiScale::Fixed(0.5)), 1.0);
        assert_eq!(desktop((1366, 700), 1.0), (1366, 700));
        assert_eq!(desktop((2733, 1401), 2.0), (1366, 700));
        assert_eq!(desktop((1201, 899), 1.5), (800, 599));
    }

    #[test]
    fn fullscreen_keys() {
        assert!(fullscreen_key(KeyCode::F11, ModifiersState::empty()));
        assert!(fullscreen_key(KeyCode::Enter, ModifiersState::ALT));
        assert!(!fullscreen_key(KeyCode::Enter, ModifiersState::empty()));
        assert!(!fullscreen_key(KeyCode::KeyF, ModifiersState::empty()));
    }
}
