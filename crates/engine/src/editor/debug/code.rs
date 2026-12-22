//! The script editor's text ([`super::edit`]): its lines, a caret and a
//! selection, Undo, and the keys of a plain editor (the arrows, Shift to
//! select, Ctrl+Z, Ctrl+S to apply) or, with vim keys on (Settings), a
//! part of vim's: normal, insert and visual modes, counts and `.`; the
//! motions `h j k l w b e W B E 0 ^ $ gg G { } % H M L`, `f F t T` with
//! `;` and `,`; the operators `d c y > < gu gU g~` with a motion, doubled
//! or over a text object (`iw aw i" a" i( a( i{ a{ i[ a[ i< a<`);
//! `x X r ~ J D C Y s S p P o O a A i I u` and Ctrl+R; scrolling with
//! Ctrl+D U F B E Y; in insert mode Ctrl+W, Ctrl+U and Ctrl+H; the
//! searches `/ ? n N * #` (plain text, not patterns); and the commands
//! `:w :q :q! :wq :x :N :$` and `:s/a/b/` (with `%` or `N,M` and the
//! flag `g`). Ctrl+C and Ctrl+[ act as Esc. No registers, marks or macros.
//!
//! Positions are a row and a byte in it. A tab shows as spaces to the next
//! multiple of [`TAB`]; indenting puts in [`INDENT`] spaces.

/// A tab's width on screen.
pub const TAB: usize = 4;
/// What Tab, `>` and an opened block indent by.
const INDENT: &str = "  ";
/// The most the text takes, in bytes.
pub const MAX_BYTES: usize = 256 * 1024;
/// How many edits Undo keeps.
const MAX_UNDO: usize = 200;

const VK_BACK: u16 = 0x08;
const VK_TAB: u16 = 0x09;
const VK_RETURN: u16 = 0x0d;
const VK_ESCAPE: u16 = 0x1b;
const VK_C: u16 = 0x43;
const VK_OEM_4: u16 = 0xdb;
const VK_PRIOR: u16 = 0x21;
const VK_NEXT: u16 = 0x22;
const VK_END: u16 = 0x23;
const VK_HOME: u16 = 0x24;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_DELETE: u16 = 0x2e;

/// A place in the text: a row and a byte in its line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    pub row: usize,
    pub col: usize,
}

impl Pos {
    #[must_use]
    pub const fn new(row: usize, col: usize) -> Pos {
        Pos { row, col }
    }
}

/// What a key or a text asks of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Out {
    None,
    /// The text to the part or the script (Ctrl+S, `:w`).
    Apply,
    /// Applied, then the window closed (`:wq`).
    ApplyClose,
    /// The window closed, the changes kept for the next time (Esc).
    Close,
    /// The window closed, the changes not applied dropped (`:q!`).
    Discard,
    /// Text for the clipboard.
    Copy(String),
    /// The clipboard's text wanted (Ctrl+V): it comes to [`Code::paste`].
    Paste,
}

/// Vim's modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Insert,
    Visual,
    VisualLine,
}

/// The vim keys' state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vim {
    pub mode: Mode,
    /// The keys of a command typed so far (`2d`).
    pending: String,
    /// The line after `:` or `/`, while one is typed.
    pub command: Option<String>,
    /// The last search.
    search: Option<String>,
    /// What `d`, `c`, `y` took last, and whether it was whole lines.
    register: (String, bool),
    /// The last search goes backward (`?`, `#`), and matches whole words
    /// (`*`, `#`).
    back: bool,
    whole: bool,
    /// The last `f`, `F`, `t` or `T` and its character, for `;` and `,`.
    find: Option<(char, char)>,
    /// The last change's keys and the text typed in insert mode after it
    /// (for `.`).
    last: Option<(String, String)>,
    /// The text typed since a change began insert mode.
    recording: Option<String>,
    /// `.` is running the last change.
    replaying: bool,
}

impl Vim {
    fn new() -> Vim {
        Vim {
            mode: Mode::Normal,
            pending: String::new(),
            command: None,
            search: None,
            register: (String::new(), false),
            back: false,
            whole: false,
            find: None,
            last: None,
            recording: None,
            replaying: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snap {
    lines: Vec<String>,
    caret: Pos,
}

/// The text being edited.
#[derive(Debug, Clone)]
pub struct Code {
    pub lines: Vec<String>,
    pub caret: Pos,
    /// Where a selection began; the caret is its other end.
    pub anchor: Option<Pos>,
    /// The first row and (on screen) column shown.
    pub top: usize,
    pub left: usize,
    /// How many rows and columns show (the window says).
    pub page: usize,
    pub cols: usize,
    /// The column Up and Down keep to (on screen).
    want: Option<usize>,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    /// The last edit was typing, which the next typing joins (one Undo).
    typing: bool,
    pub vim: Option<Vim>,
    /// A word for the status line (a vim error, a search not found).
    pub message: Option<String>,
    /// The text as last applied.
    saved: String,
    /// How many edits were begun (a change shows as it moving).
    edits: usize,
}

/// What a character is, for words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Space,
    Word,
    Punct,
}

fn class(c: char) -> Class {
    if c.is_whitespace() {
        Class::Space
    } else if c.is_alphanumeric() || c == '_' || c == '$' {
        Class::Word
    } else {
        Class::Punct
    }
}

/// What a character is for WORDs (`W`, `B`, `E`): anything but a space is
/// one kind.
fn cls(c: char, big: bool) -> Class {
    match class(c) {
        Class::Punct if big => Class::Word,
        k => k,
    }
}

/// Whether the match of `len` bytes at `i` in `text` is a whole word.
fn is_whole(text: &str, i: usize, len: usize) -> bool {
    let word = |c: char| class(c) == Class::Word;
    !text[..i].chars().next_back().is_some_and(word) && !text[i + len..].chars().next().is_some_and(word)
}
/// Byte `col` of `line` on screen: tabs to the next multiple of [`TAB`].
#[must_use]
pub fn screen_col(line: &str, col: usize) -> usize {
    let mut x = 0;
    for (i, c) in line.char_indices() {
        if i >= col {
            break;
        }
        x = if c == '\t' { (x / TAB + 1) * TAB } else { x + 1 };
    }
    x
}

/// The byte of `line` at screen column `x` (the nearest character's
/// start).
#[must_use]
pub fn col_at(line: &str, x: usize) -> usize {
    let mut at = 0;
    for (i, c) in line.char_indices() {
        let next = if c == '\t' { (at / TAB + 1) * TAB } else { at + 1 };
        if next > x {
            // Past its middle: after it.
            return if x * 2 >= at + next { i + c.len_utf8() } else { i };
        }
        at = next;
    }
    line.len()
}

/// The leading spaces and tabs of `line`.
fn indent_of(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

/// `f` for `F` and back, `t` for `T` and back.
fn flip(k: char) -> char {
    if k.is_uppercase() {
        k.to_ascii_lowercase()
    } else {
        k.to_ascii_uppercase()
    }
}
impl Code {
    /// `text` to edit, with vim keys or not.
    #[must_use]
    pub fn new(text: &str, vim: bool) -> Code {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        Code {
            lines: text.split('\n').map(str::to_owned).collect(),
            caret: Pos::default(),
            anchor: None,
            top: 0,
            left: 0,
            page: 20,
            cols: 60,
            want: None,
            undo: Vec::new(),
            redo: Vec::new(),
            typing: false,
            vim: vim.then(Vim::new),
            message: None,
            saved: text,
            edits: 0,
        }
    }

    /// The text, lines apart by `\n`.
    #[must_use]
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    /// Whether it's changed since it was last applied.
    #[must_use]
    pub fn changed(&self) -> bool {
        self.text() != self.saved
    }

    /// The text as last applied.
    #[must_use]
    pub fn saved(&self) -> &str {
        &self.saved
    }

    /// The text as it is now is applied.
    pub fn mark_saved(&mut self) {
        self.saved = self.text();
    }

    /// Back to the text as last applied.
    pub fn revert(&mut self) {
        let vim = self.vim.is_some();
        let saved = self.saved.clone();
        *self = Code::new(&saved, vim);
    }

    /// Vim keys on or off (Settings).
    pub fn set_vim(&mut self, on: bool) {
        if on != self.vim.is_some() {
            self.vim = on.then(Vim::new);
            self.anchor = None;
        }
    }

    /// The vim mode, with vim keys on.
    #[must_use]
    pub fn mode(&self) -> Option<Mode> {
        self.vim.as_ref().map(|v| v.mode)
    }

    fn line(&self) -> &str {
        &self.lines[self.caret.row]
    }

    fn len(&self, row: usize) -> usize {
        self.lines.get(row).map_or(0, String::len)
    }

    /// The text's end.
    fn end(&self) -> Pos {
        let row = self.lines.len() - 1;
        Pos::new(row, self.len(row))
    }

    /// `p` inside the text, on a character's start.
    fn clamp(&self, p: Pos) -> Pos {
        let row = p.row.min(self.lines.len() - 1);
        let line = &self.lines[row];
        let mut col = p.col.min(line.len());
        while !line.is_char_boundary(col) {
            col -= 1;
        }
        Pos::new(row, col)
    }

    /// In vim's normal mode the caret is on a character, not past the
    /// last.
    fn settle(&mut self) {
        if matches!(self.mode(), Some(Mode::Normal | Mode::Visual | Mode::VisualLine)) {
            let line = self.line();
            if !line.is_empty() && self.caret.col >= line.len() {
                let last = line.char_indices().last().map_or(0, |(i, _)| i);
                self.caret.col = last;
            }
        }
    }

    /// The character after `p` (at the line's end: the next line's
    /// start).
    fn next(&self, p: Pos) -> Pos {
        let line = &self.lines[p.row];
        match line[p.col..].chars().next() {
            Some(c) => Pos::new(p.row, p.col + c.len_utf8()),
            None if p.row + 1 < self.lines.len() => Pos::new(p.row + 1, 0),
            None => p,
        }
    }

    /// The character before `p`.
    fn prev(&self, p: Pos) -> Pos {
        if p.col > 0 {
            let line = &self.lines[p.row];
            let c = line[..p.col].chars().next_back().map_or(1, char::len_utf8);
            Pos::new(p.row, p.col - c)
        } else if p.row > 0 {
            Pos::new(p.row - 1, self.len(p.row - 1))
        } else {
            p
        }
    }

    /// The character at `p`, a line's end being a space.
    fn char_at(&self, p: Pos) -> Option<char> {
        let line = &self.lines[p.row];
        match line[p.col..].chars().next() {
            Some(c) => Some(c),
            None if p.row + 1 < self.lines.len() => Some('\n'),
            None => None,
        }
    }

    /// The selection, first end first, if it isn't empty.
    #[must_use]
    pub fn selection(&self) -> Option<(Pos, Pos)> {
        let a = self.anchor?;
        let (s, e) = if a <= self.caret {
            (a, self.caret)
        } else {
            (self.caret, a)
        };
        match self.mode() {
            // Vim's visual modes take the caret's character, or whole
            // lines.
            Some(Mode::VisualLine) => {
                let end = if e.row + 1 < self.lines.len() {
                    Pos::new(e.row + 1, 0)
                } else {
                    Pos::new(e.row, self.len(e.row))
                };
                let start = if e.row + 1 >= self.lines.len() && s.row > 0 {
                    Pos::new(s.row - 1, self.len(s.row - 1))
                } else {
                    Pos::new(s.row, 0)
                };
                Some((start, end))
            }
            Some(Mode::Visual) => Some((s, self.next(e))),
            _ => (s != e).then_some((s, e)),
        }
    }

    /// The text from `a` to `b`.
    #[must_use]
    pub fn slice(&self, a: Pos, b: Pos) -> String {
        if a.row == b.row {
            return self.lines[a.row][a.col..b.col].to_owned();
        }
        let mut s = self.lines[a.row][a.col..].to_owned();
        for row in a.row + 1..b.row {
            s.push('\n');
            s.push_str(&self.lines[row]);
        }
        s.push('\n');
        s.push_str(&self.lines[b.row][..b.col]);
        s
    }

    /// The selected text.
    #[must_use]
    pub fn selected(&self) -> Option<String> {
        self.selection().map(|(a, b)| self.slice(a, b))
    }

    // ---- edits --------------------------------------------------------

    /// Before an edit: Undo's step (typing joins the last typing's).
    fn begin(&mut self, typing: bool) {
        self.edits += 1;
        if !(typing && self.typing) {
            self.undo.push(Snap {
                lines: self.lines.clone(),
                caret: self.caret,
            });
            if self.undo.len() > MAX_UNDO {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.typing = typing;
    }

    fn undo(&mut self) {
        if let Some(s) = self.undo.pop() {
            self.redo.push(Snap {
                lines: std::mem::replace(&mut self.lines, s.lines),
                caret: self.caret,
            });
            self.caret = self.clamp(s.caret);
            self.anchor = None;
        } else {
            self.message = Some("Already at the oldest change".into());
        }
        self.typing = false;
    }

    fn redo(&mut self) {
        if let Some(s) = self.redo.pop() {
            self.undo.push(Snap {
                lines: std::mem::replace(&mut self.lines, s.lines),
                caret: self.caret,
            });
            self.caret = self.clamp(s.caret);
            self.anchor = None;
        }
        self.typing = false;
    }

    /// Takes out the text from `a` to `b`; the caret goes to `a`.
    fn remove(&mut self, a: Pos, b: Pos) -> String {
        let cut = self.slice(a, b);
        let tail = self.lines[b.row][b.col..].to_owned();
        self.lines[a.row].truncate(a.col);
        self.lines[a.row].push_str(&tail);
        self.lines.drain(a.row + 1..=b.row);
        self.caret = a;
        self.anchor = None;
        cut
    }

    /// Puts `t` in at the caret (over the selection), the caret after it.
    fn put(&mut self, t: &str) {
        if let Some((a, b)) = self.selection() {
            self.remove(a, b);
        }
        let room = MAX_BYTES.saturating_sub(self.lines.iter().map(|l| l.len() + 1).sum());
        let mut t = t;
        if t.len() > room {
            let mut n = room;
            while !t.is_char_boundary(n) {
                n -= 1;
            }
            t = &t[..n];
        }
        let p = self.caret;
        let tail = self.lines[p.row][p.col..].to_owned();
        self.lines[p.row].truncate(p.col);
        let mut parts = t.split('\n');
        if let Some(first) = parts.next() {
            self.lines[p.row].push_str(first);
        }
        let mut row = p.row;
        for part in parts {
            row += 1;
            self.lines.insert(row, part.to_owned());
        }
        let col = self.lines[row].len();
        self.lines[row].push_str(&tail);
        self.caret = Pos::new(row, col);
        self.anchor = None;
    }

    /// A line break, the line's indent kept (and one more after an
    /// opening bracket).
    fn new_line(&mut self) {
        self.begin(false);
        let line = self.line();
        let before = &line[..self.caret.col];
        let mut indent = indent_of(before).to_owned();
        if before.trim_end().ends_with(['{', '(', '[']) {
            indent.push_str(INDENT);
        }
        self.put(&format!("\n{indent}"));
    }

    /// Rows `a..=b` indented by one step, or one step less.
    fn indent_rows(&mut self, a: usize, b: usize, more: bool) {
        for row in a..=b {
            let line = &mut self.lines[row];
            if more {
                if !line.is_empty() {
                    line.insert_str(0, INDENT);
                }
            } else {
                let n = line.len() - line.trim_start_matches(' ').len();
                let n = if line.starts_with('\t') { 1 } else { n.min(INDENT.len()) };
                line.drain(..n);
            }
        }
        self.caret = self.clamp(self.caret);
        if let Some(a) = self.anchor {
            self.anchor = Some(self.clamp(a));
        }
    }

    /// Text typed (or pasted): in at the caret.
    pub fn type_text(&mut self, t: &str) -> Out {
        self.message = None;
        if let Some(v) = &self.vim
            && v.mode != Mode::Insert
        {
            for (i, c) in t.char_indices() {
                let out = self.vim_char(c);
                if out != Out::None {
                    self.follow();
                    return out;
                }
                // `i`, `a`, `o`...: the rest is typed in.
                if self.mode() == Some(Mode::Insert) {
                    return self.type_text(&t[i + c.len_utf8()..]);
                }
            }
            self.follow();
            return Out::None;
        }
        let t: String = t
            .chars()
            .filter(|&c| !c.is_control() || c == '\n' || c == '\t')
            .collect();
        if t.is_empty() {
            return Out::None;
        }
        // A closing bracket alone on its line goes back a step.
        let line = self.line();
        if t == "}" && line[..self.caret.col].trim().is_empty() && self.caret.col >= INDENT.len() {
            self.begin(true);
            let row = self.caret.row;
            self.indent_rows(row, row, false);
        }
        self.begin(!t.contains('\n'));
        self.put(&t);
        self.record(&t);
        self.want = None;
        self.follow();
        Out::None
    }

    /// The clipboard's text, pasted at the caret.
    pub fn paste(&mut self, t: &str) {
        let t = t.replace("\r\n", "\n").replace('\r', "\n");
        self.begin(false);
        if let Some(v) = &mut self.vim
            && v.mode != Mode::Insert
        {
            v.mode = Mode::Normal;
        }
        self.put(&t);
        self.settle();
        self.follow();
    }

    /// Everything selected.
    pub fn select_all(&mut self) {
        self.anchor = Some(Pos::default());
        self.caret = self.end();
    }

    // ---- the caret ---------------------------------------------------

    /// The caret to `p`, selecting from where it was with `extend`.
    pub fn move_to(&mut self, p: Pos, extend: bool) {
        let visual = matches!(self.mode(), Some(Mode::Visual | Mode::VisualLine));
        if extend || visual {
            self.anchor.get_or_insert(self.caret);
        } else {
            self.anchor = None;
        }
        self.caret = self.clamp(p);
        self.typing = false;
    }

    /// Up or down `n` rows, keeping to the column.
    fn rows(&self, down: bool, n: usize) -> Pos {
        let want = self.want.unwrap_or_else(|| screen_col(self.line(), self.caret.col));
        let row = if down {
            (self.caret.row + n).min(self.lines.len() - 1)
        } else {
            self.caret.row.saturating_sub(n)
        };
        Pos::new(row, col_at(&self.lines[row], want))
    }

    fn vertical(&mut self, down: bool, n: usize, extend: bool) {
        let want = self.want.unwrap_or_else(|| screen_col(self.line(), self.caret.col));
        let p = self.rows(down, n);
        self.move_to(p, extend);
        self.want = Some(want);
        self.settle();
    }

    /// The first character that isn't a space on row `row`.
    fn first_char(&self, row: usize) -> Pos {
        Pos::new(row, indent_of(&self.lines[row]).len())
    }

    /// The next word's start (vim's `w`; an empty line is a word).
    fn word_start(&self, p: Pos, big: bool) -> Pos {
        let mut q = p;
        if let Some(c) = self.char_at(q) {
            let k = cls(c, big);
            if k != Class::Space {
                while self.char_at(q).is_some_and(|c| cls(c, big) == k && c != '\n') {
                    q = self.next(q);
                }
            }
        }
        while let Some(c) = self.char_at(q) {
            if c == '\n' {
                q = self.next(q);
                if self.lines[q.row].is_empty() {
                    return q;
                }
                continue;
            }
            if cls(c, big) != Class::Space {
                break;
            }
            q = self.next(q);
        }
        q
    }

    /// The word's start before `p` (vim's `b`).
    fn word_back(&self, p: Pos, big: bool) -> Pos {
        let mut q = self.prev(p);
        while q > Pos::default() && self.char_at(q).is_some_and(|c| cls(c, big) == Class::Space) {
            if q.col == 0 && self.lines[q.row].is_empty() {
                return q;
            }
            q = self.prev(q);
        }
        let Some(k) = self.char_at(q).map(|c| cls(c, big)) else {
            return q;
        };
        while q.col > 0 {
            let b = self.prev(q);
            if self.char_at(b).map(|c| cls(c, big)) != Some(k) {
                break;
            }
            q = b;
        }
        q
    }

    /// The word's end after `p` (vim's `e`: its last character).
    fn word_end(&self, p: Pos, big: bool) -> Pos {
        let mut q = self.next(p);
        while self.char_at(q).is_some_and(|c| cls(c, big) == Class::Space) && q < self.end() {
            q = self.next(q);
        }
        let Some(k) = self.char_at(q).map(|c| cls(c, big)) else {
            return q;
        };
        loop {
            let n = self.next(q);
            if n == q || n.row != q.row || self.char_at(n).map(|c| cls(c, big)) != Some(k) {
                return q;
            }
            q = n;
        }
    }

    /// The caret's row and column in the window's view.
    pub fn follow(&mut self) {
        let page = self.page.max(1);
        if self.caret.row < self.top {
            self.top = self.caret.row;
        } else if self.caret.row >= self.top + page {
            self.top = self.caret.row + 1 - page;
        }
        let x = screen_col(self.line(), self.caret.col);
        let cols = self.cols.max(4);
        if x < self.left {
            self.left = x.saturating_sub(4);
        } else if x >= self.left + cols {
            self.left = x + 4 - cols;
        }
    }

    /// The view scrolled by `n` rows (the wheel).
    pub fn scroll(&mut self, n: i32) {
        let most = self.lines.len().saturating_sub(1);
        let by = usize::try_from(n.unsigned_abs()).unwrap_or(0);
        self.top = if n < 0 {
            self.top.saturating_sub(by)
        } else {
            (self.top + by).min(most)
        };
    }

    // ---- keys ---------------------------------------------------------

    /// A key, with Shift and Ctrl as they're held.
    pub fn key(&mut self, vk: u16, shift: bool, ctrl: bool) -> Out {
        self.message = None;
        let out = match self.mode() {
            Some(Mode::Insert) | None => self.plain_key(vk, shift, ctrl),
            Some(_) => self.vim_key(vk, ctrl),
        };
        self.follow();
        out
    }

    /// A key of the plain editor (and vim's insert mode).
    #[allow(clippy::too_many_lines)]
    fn plain_key(&mut self, vk: u16, shift: bool, ctrl: bool) -> Out {
        if ctrl {
            return match vk {
                // A, C, X, V, Z, Y, S.
                VK_C | VK_OEM_4 if self.vim.is_some() => self.plain_key(VK_ESCAPE, false, false),
                0x48 if self.vim.is_some() => self.plain_key(VK_BACK, false, false),
                0x57 | 0x55 if self.vim.is_some() => {
                    self.delete_before(vk == 0x57);
                    Out::None
                }
                0x41 => {
                    self.select_all();
                    Out::None
                }
                0x43 => Out::Copy(self.selected().unwrap_or_else(|| format!("{}\n", self.line()))),
                0x58 => {
                    let Some((a, b)) = self.selection() else {
                        return Out::None;
                    };
                    self.begin(false);
                    Out::Copy(self.remove(a, b))
                }
                0x56 => Out::Paste,
                0x5a if shift => {
                    self.redo();
                    Out::None
                }
                0x5a => {
                    self.undo();
                    Out::None
                }
                0x59 => {
                    self.redo();
                    Out::None
                }
                0x53 => Out::Apply,
                VK_HOME => {
                    self.move_to(Pos::default(), shift);
                    Out::None
                }
                VK_END => {
                    self.move_to(self.end(), shift);
                    Out::None
                }
                VK_LEFT => {
                    self.move_to(self.word_back(self.caret, false), shift);
                    Out::None
                }
                VK_RIGHT => {
                    self.move_to(self.word_start(self.caret, false), shift);
                    Out::None
                }
                _ => Out::None,
            };
        }
        if vk != VK_UP && vk != VK_DOWN && vk != VK_PRIOR && vk != VK_NEXT {
            self.want = None;
        }
        match vk {
            VK_ESCAPE => {
                if let Some(v) = &mut self.vim {
                    v.mode = Mode::Normal;
                    if let Some(text) = v.recording.take()
                        && let Some(last) = &mut v.last
                    {
                        last.1 = text;
                    }
                    self.anchor = None;
                    self.caret = self.prev_on_line(self.caret);
                    self.typing = false;
                } else if self.anchor.is_some() {
                    self.anchor = None;
                } else {
                    return Out::Close;
                }
            }
            VK_LEFT => match self.selection() {
                Some((a, _)) if !shift => self.move_to(a, false),
                _ => self.move_to(self.prev(self.caret), shift),
            },
            VK_RIGHT => match self.selection() {
                Some((_, b)) if !shift => self.move_to(b, false),
                _ => self.move_to(self.next(self.caret), shift),
            },
            VK_UP => self.vertical(false, 1, shift),
            VK_DOWN => self.vertical(true, 1, shift),
            VK_PRIOR => self.vertical(false, self.page.max(2) - 1, shift),
            VK_NEXT => self.vertical(true, self.page.max(2) - 1, shift),
            VK_HOME => {
                // The line's text, then its very start.
                let first = self.first_char(self.caret.row);
                let p = if self.caret == first {
                    Pos::new(self.caret.row, 0)
                } else {
                    first
                };
                self.move_to(p, shift);
            }
            VK_END => self.move_to(Pos::new(self.caret.row, self.len(self.caret.row)), shift),
            VK_BACK => {
                if let Some((a, b)) = self.selection() {
                    self.begin(false);
                    self.remove(a, b);
                } else if self.caret > Pos::default() {
                    self.begin(true);
                    let p = self.caret;
                    let before = &self.line()[..p.col];
                    // In an indent, a step back.
                    let a = if p.col > 0 && before.trim().is_empty() && before.ends_with(INDENT) {
                        Pos::new(p.row, p.col - INDENT.len())
                    } else {
                        self.prev(p)
                    };
                    let cut = self.remove(a, p);
                    self.unrecord(cut.chars().count());
                }
            }
            VK_DELETE => {
                if let Some((a, b)) = self.selection() {
                    self.begin(false);
                    self.remove(a, b);
                } else if self.caret < self.end() {
                    self.begin(true);
                    let (a, b) = (self.caret, self.next(self.caret));
                    self.remove(a, b);
                }
            }
            VK_RETURN => {
                self.new_line();
                self.record("\n");
            }
            VK_TAB => match self.selection() {
                Some((a, b)) if a.row != b.row => {
                    self.begin(false);
                    let last = if b.col == 0 { b.row - 1 } else { b.row };
                    self.indent_rows(a.row, last, !shift);
                }
                _ if shift => {
                    self.begin(false);
                    let row = self.caret.row;
                    self.indent_rows(row, row, false);
                }
                _ => {
                    self.begin(true);
                    let x = screen_col(self.line(), self.caret.col);
                    let n = INDENT.len() - x % INDENT.len();
                    self.put(&" ".repeat(n));
                }
            },
            _ => {}
        }
        Out::None
    }

    /// The character before `p` on its line (vim leaving insert mode).
    fn prev_on_line(&self, p: Pos) -> Pos {
        if p.col == 0 { p } else { self.prev(p) }
    }

    /// Insert mode's Ctrl+W (the word before the caret) and Ctrl+U (the
    /// line's start, or its indent) taken out.
    fn delete_before(&mut self, word: bool) {
        let p = self.caret;
        if p == Pos::default() {
            return;
        }
        let before = &self.line()[..p.col];
        let keep = if p.col == 0 {
            None
        } else if word {
            let t = before.trim_end();
            let keep = t.chars().next_back().map_or(0, |c| {
                let k = class(c);
                t.trim_end_matches(|c| class(c) == k).len()
            });
            Some(keep)
        } else {
            let indent = indent_of(before).len();
            Some(if p.col > indent { indent } else { 0 })
        };
        let a = keep.map_or_else(|| self.prev(p), |col| Pos::new(p.row, col));
        self.begin(false);
        let cut = self.remove(a, p);
        self.unrecord(cut.chars().count());
    }

    // ---- vim ----------------------------------------------------------

    fn vim(&mut self) -> &mut Vim {
        self.vim.get_or_insert_with(Vim::new)
    }

    fn set_mode(&mut self, m: Mode) {
        let caret = self.caret;
        let v = self.vim();
        v.mode = m;
        v.pending.clear();
        match m {
            Mode::Visual | Mode::VisualLine => {
                self.anchor.get_or_insert(caret);
            }
            Mode::Normal => {
                self.anchor = None;
                self.settle();
            }
            Mode::Insert => self.anchor = None,
        }
        self.typing = false;
    }

    /// A key in vim's normal and visual modes (the letters come as text).
    fn vim_key(&mut self, vk: u16, ctrl: bool) -> Out {
        // Ctrl+C and Ctrl+[ are Esc, whatever is half typed.
        if ctrl && matches!(vk, VK_C | VK_OEM_4) {
            return self.vim_key(VK_ESCAPE, false);
        }
        if self.vim.as_ref().is_some_and(|v| v.command.is_some()) {
            return self.command_key(vk, ctrl);
        }
        let visual = matches!(self.mode(), Some(Mode::Visual | Mode::VisualLine));
        if ctrl {
            let page = self.page.max(2) - 1;
            match vk {
                0x52 => self.redo(),
                0x53 => return Out::Apply,
                0x44 => self.vertical(true, self.page / 2, visual),
                0x55 => self.vertical(false, self.page / 2, visual),
                0x46 => self.vertical(true, page, visual),
                0x42 => self.vertical(false, page, visual),
                0x45 => self.scroll_view(true),
                0x59 => self.scroll_view(false),
                0x56 => return Out::Paste,
                _ => {}
            }
            return Out::None;
        }
        match vk {
            VK_ESCAPE => {
                self.vim().pending.clear();
                if visual {
                    self.set_mode(Mode::Normal);
                }
            }
            VK_LEFT | VK_BACK => self.vim_motion('h'),
            VK_RIGHT => self.vim_motion('l'),
            VK_UP => self.vim_motion('k'),
            VK_DOWN => self.vim_motion('j'),
            VK_HOME => self.vim_motion('0'),
            VK_END => self.vim_motion('$'),
            VK_PRIOR => self.vertical(false, self.page.max(2) - 1, visual),
            VK_NEXT => self.vertical(true, self.page.max(2) - 1, visual),
            VK_RETURN => {
                let row = (self.caret.row + 1).min(self.lines.len() - 1);
                self.move_to(self.first_char(row), visual);
            }
            VK_DELETE => return self.vim_char('x'),
            _ => {}
        }
        Out::None
    }

    /// The view scrolled by a row (Ctrl+E, Ctrl+Y), the caret kept in it.
    fn scroll_view(&mut self, down: bool) {
        let last = self.lines.len() - 1;
        self.top = if down {
            (self.top + 1).min(last)
        } else {
            self.top.saturating_sub(1)
        };
        let bottom = (self.top + self.page.max(1) - 1).min(last);
        let row = self.caret.row.clamp(self.top, bottom);
        if row != self.caret.row {
            let want = self.want.unwrap_or_else(|| screen_col(self.line(), self.caret.col));
            let visual = matches!(self.mode(), Some(Mode::Visual | Mode::VisualLine));
            self.move_to(Pos::new(row, col_at(&self.lines[row], want)), visual);
            self.want = Some(want);
            self.settle();
        }
    }

    /// A motion key alone, as typed.
    fn vim_motion(&mut self, c: char) {
        self.vim().pending.clear();
        let _ = self.vim_char(c);
    }

    /// A key of the line after `:`, `/` or `?`.
    fn command_key(&mut self, vk: u16, ctrl: bool) -> Out {
        let Some(v) = &mut self.vim else { return Out::None };
        let Some(line) = &mut v.command else { return Out::None };
        // Ctrl+H is Backspace; Ctrl+U and Ctrl+W take the line or a word.
        let vk = if ctrl && vk == 0x48 { VK_BACK } else { vk };
        if ctrl {
            match vk {
                0x55 => line.truncate(1),
                0x57 => {
                    let body = line[1..].trim_end().trim_end_matches(|c: char| !c.is_whitespace());
                    let keep = 1 + body.len();
                    line.truncate(keep);
                }
                VK_BACK => {}
                _ => return Out::None,
            }
            if vk != VK_BACK {
                return Out::None;
            }
        }
        match vk {
            VK_ESCAPE => v.command = None,
            VK_BACK => {
                if line.len() <= 1 {
                    v.command = None;
                } else {
                    line.pop();
                }
            }
            VK_RETURN => {
                let line = v.command.take().unwrap_or_default();
                return self.run_command(&line);
            }
            _ => {}
        }
        Out::None
    }

    /// The line after `:`, `/` or `?` entered.
    fn run_command(&mut self, line: &str) -> Out {
        let back = match line.chars().next() {
            Some('/') => Some(false),
            Some('?') => Some(true),
            _ => None,
        };
        if let Some(back) = back {
            let pat = &line[1..];
            let v = self.vim();
            if !pat.is_empty() {
                v.search = Some(pat.to_owned());
                v.whole = false;
            }
            v.back = back;
            self.search(!back);
            return Out::None;
        }
        let cmd = line.trim_start_matches(':').trim();
        match cmd {
            "w" => Out::Apply,
            "wq" | "x" => Out::ApplyClose,
            "q" if self.changed() => {
                self.message = Some("E37: No write since last change (add ! to override)".into());
                Out::None
            }
            "q" => Out::Close,
            "q!" => Out::Discard,
            "" => Out::None,
            _ => {
                if let Ok(n) = cmd.parse::<usize>() {
                    let row = n.max(1).min(self.lines.len()) - 1;
                    self.move_to(self.first_char(row), false);
                } else if cmd == "$" {
                    self.move_to(self.first_char(self.lines.len() - 1), false);
                } else if !self.substitute(cmd) {
                    self.message = Some(format!("E492: Not an editor command: {cmd}"));
                }
                Out::None
            }
        }
    }

    /// `:s/a/b/` with a range and the flag `g`, plain text; whether `cmd`
    /// was one.
    fn substitute(&mut self, cmd: &str) -> bool {
        let Some(i) = cmd.find(|c: char| c.is_ascii_alphabetic()) else {
            return false;
        };
        let (range, rest) = cmd.split_at(i);
        let Some(rest) = rest.strip_prefix('s') else {
            return false;
        };
        let Some(delim) = rest.chars().next().filter(char::is_ascii_punctuation) else {
            return false;
        };
        // The parts apart by an unescaped delimiter.
        let (mut parts, mut cur) = (Vec::new(), String::new());
        let mut chars = rest[1..].chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some(d) if d == delim => cur.push(d),
                    Some(d) => {
                        cur.push('\\');
                        cur.push(d);
                    }
                    None => cur.push('\\'),
                }
            } else if c == delim {
                parts.push(std::mem::take(&mut cur));
            } else {
                cur.push(c);
            }
        }
        parts.push(cur);
        let flags = parts.get(2).map_or("", String::as_str);
        if parts.len() < 2 || !(flags.is_empty() || flags == "g") {
            self.message = Some(format!("E488: Trailing characters: {cmd}"));
            return true;
        }
        let last = self.lines.len() - 1;
        let addr = |t: &str| match t.trim() {
            "." => Some(self.caret.row),
            "$" => Some(last),
            n => n.parse::<usize>().ok().map(|n| n.max(1).min(last + 1) - 1),
        };
        let rows = match range.trim() {
            "" => Some((self.caret.row, self.caret.row)),
            "%" => Some((0, last)),
            r => match r.split_once(',') {
                Some((x, y)) => addr(x).zip(addr(y)),
                None => addr(r).map(|x| (x, x)),
            },
        };
        let Some((a, b)) = rows.filter(|(a, b)| a <= b) else {
            self.message = Some("E16: Invalid range".into());
            return true;
        };
        let all = flags == "g";
        let pat = if parts[0].is_empty() {
            self.vim.as_ref().and_then(|v| v.search.clone()).unwrap_or_default()
        } else {
            parts[0].clone()
        };
        if pat.is_empty() {
            self.message = Some("E35: No previous regular expression".into());
            return true;
        }
        let mut new = self.lines.clone();
        let (mut count, mut at) = (0, a);
        for (row, line) in new.iter_mut().enumerate().take(b + 1).skip(a) {
            let hits = if all {
                line.matches(&pat).count()
            } else {
                usize::from(line.contains(&pat))
            };
            if hits > 0 {
                *line = if all {
                    line.replace(&pat, &parts[1])
                } else {
                    line.replacen(&pat, &parts[1], 1)
                };
                count += hits;
                at = row;
            }
        }
        if count == 0 {
            self.message = Some(format!("E486: Pattern not found: {pat}"));
        } else if new.iter().map(|l| l.len() + 1).sum::<usize>() > MAX_BYTES {
            self.message = Some("E342: Out of memory".into());
        } else {
            self.begin(false);
            self.lines = new;
            self.caret = self.first_char(at);
            self.anchor = None;
            let v = self.vim();
            v.search = Some(pat);
            v.whole = false;
        }
        true
    }

    /// The last search's next match after the caret (or before it).
    fn search(&mut self, forward: bool) {
        let Some((pat, whole)) = self.vim.as_ref().and_then(|v| v.search.clone().map(|p| (p, v.whole))) else {
            return;
        };
        let text = self.text();
        // The caret as an offset into the text.
        let at: usize = self.lines[..self.caret.row].iter().map(|l| l.len() + 1).sum::<usize>() + self.caret.col;
        let hits: Vec<usize> = text
            .match_indices(&pat)
            .map(|(i, _)| i)
            .filter(|&i| !whole || is_whole(&text, i, pat.len()))
            .collect();
        let found = if forward {
            hits.iter().find(|&&i| i > at).or(hits.first())
        } else {
            hits.iter().rev().find(|&&i| i < at).or(hits.last())
        };
        let Some(&off) = found else {
            self.message = Some(format!("E486: Pattern not found: {pat}"));
            return;
        };
        let mut rest = off;
        for (row, l) in self.lines.iter().enumerate() {
            if rest <= l.len() {
                let p = Pos::new(row, rest);
                let visual = matches!(self.mode(), Some(Mode::Visual | Mode::VisualLine));
                self.move_to(p, visual);
                return;
            }
            rest -= l.len() + 1;
        }
    }

    /// `*` and `#`: the word at or after the caret searched for, whole.
    fn search_word(&mut self, back: bool) {
        let line = self.line();
        let col = self.caret.col;
        let is_word = |c: char| class(c) == Class::Word;
        let Some(start) = line[col..]
            .char_indices()
            .find(|&(_, c)| is_word(c))
            .map(|(i, _)| col + i)
        else {
            self.message = Some("E348: No string under cursor".into());
            return;
        };
        let from = line[..start].trim_end_matches(is_word).len();
        let to = line.len() - line[start..].trim_start_matches(is_word).len();
        let word = line[from..to].to_owned();
        let v = self.vim();
        v.search = Some(word);
        v.whole = true;
        v.back = back;
        // From the word's start, so `#` doesn't find the word itself.
        self.caret.col = from;
        self.search(!back);
    }

    /// A character typed in vim's normal or visual mode.
    fn vim_char(&mut self, c: char) -> Out {
        if let Some(line) = self.vim.as_mut().and_then(|v| v.command.as_mut()) {
            line.push(c);
            return Out::None;
        }
        let visual = matches!(self.mode(), Some(Mode::Visual | Mode::VisualLine));
        let keys = format!("{}{c}", self.vim().pending);
        let edits = self.edits;
        let out = self.vim_char_run(c);
        // A change (or an insert) done: kept for `.`.
        let insert = self.mode() == Some(Mode::Insert);
        let idle = self.vim.as_ref().is_some_and(|v| !v.replaying && v.pending.is_empty());
        if !visual && idle && !keys.ends_with('.') && (self.edits != edits || insert) {
            let v = self.vim();
            v.last = Some((keys, String::new()));
            v.recording = insert.then(String::new);
        }
        out
    }

    /// The last change again (`.`), with its own count or `count`.
    fn repeat_change(&mut self, count: Option<usize>) -> Out {
        let Some((keys, text)) = self.vim.as_ref().and_then(|v| v.last.clone()) else {
            return Out::None;
        };
        let keys = match count {
            Some(n) => format!("{n}{}", keys.trim_start_matches(|c: char| c.is_ascii_digit())),
            None => keys,
        };
        self.vim().replaying = true;
        for c in keys.chars() {
            let _ = self.vim_char(c);
        }
        if self.mode() == Some(Mode::Insert) {
            for c in text.chars() {
                if c == '\n' {
                    self.new_line();
                } else {
                    let _ = self.type_text(&c.to_string());
                }
            }
            self.plain_key(VK_ESCAPE, false, false);
        }
        self.vim().replaying = false;
        Out::None
    }

    /// Text typed in insert mode after a change: kept for `.`.
    fn record(&mut self, t: &str) {
        if let Some(r) = self.vim.as_mut().and_then(|v| v.recording.as_mut()) {
            r.push_str(t);
        }
    }

    /// `n` characters of it taken back again.
    fn unrecord(&mut self, n: usize) {
        if let Some(r) = self.vim.as_mut().and_then(|v| v.recording.as_mut()) {
            for _ in 0..n {
                r.pop();
            }
        }
    }

    /// The characters of a vim command typed so far, run.
    #[allow(clippy::too_many_lines)]
    fn vim_char_run(&mut self, c: char) -> Out {
        let mode = self.mode().unwrap_or(Mode::Normal);
        let visual = matches!(mode, Mode::Visual | Mode::VisualLine);
        let v = self.vim();
        v.pending.push(c);
        let keys = v.pending.clone();
        // The count, then an operator, then a motion or the command.
        let digits = keys.chars().take_while(|d| d.is_ascii_digit() && *d != '0').count();
        let digits = if digits > 0 {
            digits + keys[digits..].chars().take_while(char::is_ascii_digit).count()
        } else {
            0
        };
        let count: Option<usize> = keys[..digits].parse().ok();
        let rest = &keys[digits..];
        if rest.is_empty() {
            return Out::None;
        }
        let n = count.unwrap_or(1);
        if rest == "." && !visual {
            self.vim().pending.clear();
            return self.repeat_change(count);
        }
        // `r` and a character: the characters under the caret replaced.
        if let Some(r) = rest.strip_prefix('r') {
            let Some(with) = r.chars().next() else { return Out::None };
            self.vim().pending.clear();
            let line = self.line();
            let from = self.caret.col;
            let chars: Vec<(usize, char)> = line[from..].char_indices().take(n).collect();
            if chars.len() == n {
                self.begin(false);
                let end = from + chars.last().map_or(0, |(i, c)| i + c.len_utf8());
                let s = with.to_string().repeat(n);
                self.lines[self.caret.row].replace_range(from..end, &s);
                self.caret.col = from + s.len() - with.len_utf8();
            }
            return Out::None;
        }
        let (op, motion) = match rest.chars().next() {
            Some(o @ ('d' | 'c' | 'y' | '>' | '<')) if !visual => (Some(o), &rest[1..]),
            // `gu`, `gU` and `g~`: the case.
            Some('g') if !visual => match rest[1..].chars().next() {
                Some(o @ ('u' | 'U' | '~')) => (Some(o), &rest[2..]),
                _ => (None, rest),
            },
            _ => (None, rest),
        };
        if op.is_some() && motion.is_empty() {
            return Out::None;
        }
        // An operator twice: whole lines.
        if let Some(o) = op
            && motion.starts_with(o)
        {
            self.vim().pending.clear();
            let a = self.caret.row;
            let b = (a + n - 1).min(self.lines.len() - 1);
            return self.operate_rows(o, a, b);
        }
        // A motion with its count digits after the operator (`d2w`).
        let (n, motion) = {
            let d = motion.chars().take_while(|d| d.is_ascii_digit() && *d != '0').count();
            if d > 0 {
                let d = d + motion[d..].chars().take_while(char::is_ascii_digit).count();
                let m: usize = motion[..d].parse().unwrap_or(1);
                (n * m, &motion[d..])
            } else {
                (n, motion)
            }
        };
        // A start of a longer one: `g`, `f` and its character, `i` and its object.
        if motion.is_empty()
            || matches!(motion, "g" | "f" | "F" | "t" | "T")
            || (matches!(motion, "i" | "a") && (op.is_some() || visual))
        {
            return Out::None;
        }
        let motion = motion.to_owned();
        self.vim().pending.clear();
        let mut cs = motion.chars();
        if let (Some(k @ ('f' | 'F' | 't' | 'T')), Some(ch), None) = (cs.next(), cs.next(), cs.next()) {
            self.vim().find = Some((k, ch));
        }
        if motion.len() == 2 && matches!(motion.as_bytes()[0], b'i' | b'a') && (op.is_some() || visual) {
            return self.object(op, &motion, n);
        }
        if let Some((to, lines, inclusive)) = self.motion(&motion, n, count, op) {
            return match op {
                None => {
                    self.move_to(to, visual);
                    if !visual {
                        self.settle();
                    }
                    if !matches!(motion.as_str(), "j" | "k") {
                        self.want = None;
                    }
                    Out::None
                }
                Some(o) if lines => {
                    let (a, b) = if to.row < self.caret.row {
                        (to.row, self.caret.row)
                    } else {
                        (self.caret.row, to.row)
                    };
                    self.operate_rows(o, a, b)
                }
                Some(o) => {
                    let (a, mut b) = if to < self.caret {
                        (to, self.caret)
                    } else {
                        (self.caret, to)
                    };
                    if inclusive {
                        b = self.next(b).max(b);
                        if b.row != a.row && b.col == 0 && to.row == a.row {
                            b = Pos::new(a.row, self.len(a.row));
                        }
                    }
                    self.operate(o, a, b)
                }
            };
        }
        if visual {
            return self.visual_command(&motion);
        }
        self.normal_command(&motion, n)
    }

    /// Where motion `m` goes `n` times from the caret; whether it takes
    /// whole lines, and whether its end character is in it.
    #[allow(clippy::too_many_lines)]
    fn motion(&self, m: &str, n: usize, count: Option<usize>, op: Option<char>) -> Option<(Pos, bool, bool)> {
        let p = self.caret;
        let last_row = self.lines.len() - 1;
        Some(match m {
            "h" => {
                let mut q = p;
                for _ in 0..n {
                    q = self.prev_on_line(q);
                }
                (q, false, false)
            }
            "l" | " " => {
                let mut q = p;
                for _ in 0..n {
                    let next = self.next(q);
                    if next.row != q.row {
                        break;
                    }
                    // In normal mode, not past the last character.
                    if op.is_none() && next.col >= self.len(q.row) {
                        break;
                    }
                    q = next;
                }
                (q, false, false)
            }
            "j" => (self.rows(true, n), true, false),
            "k" => (self.rows(false, n), true, false),
            "w" | "W" => {
                let big = m == "W";
                // `cw` is `ce`: the spaces after the word stay.
                if op == Some('c') && self.char_at(p).is_some_and(|c| class(c) != Class::Space) {
                    let mut q = p;
                    for i in 0..n {
                        q = if i == 0 && self.word_end_here(q, big) {
                            q
                        } else {
                            self.word_end(q, big)
                        };
                    }
                    return Some((q, false, true));
                }
                let mut q = p;
                for _ in 0..n {
                    q = self.word_start(q, big);
                }
                // An operator stops at the line's end.
                if op.is_some() && q.row > p.row {
                    q = Pos::new(p.row, self.len(p.row));
                }
                (q, false, false)
            }
            "b" | "B" => {
                let big = m == "B";
                let mut q = p;
                for _ in 0..n {
                    q = self.word_back(q, big);
                }
                (q, false, false)
            }
            "e" | "E" => {
                let big = m == "E";
                let mut q = p;
                for _ in 0..n {
                    q = self.word_end(q, big);
                }
                (q, false, true)
            }
            "0" => (Pos::new(p.row, 0), false, false),
            "^" => (self.first_char(p.row), false, false),
            "$" => {
                let row = (p.row + n - 1).min(last_row);
                let len = self.len(row);
                let end = if op.is_some() || len == 0 {
                    len
                } else {
                    self.lines[row].char_indices().last().map_or(0, |(i, _)| i)
                };
                (Pos::new(row, end), false, op.is_none())
            }
            "gg" => (
                self.first_char(count.unwrap_or(1).max(1).min(last_row + 1) - 1),
                true,
                false,
            ),
            "G" => (
                self.first_char(count.map_or(last_row, |c| c.max(1).min(last_row + 1) - 1)),
                true,
                false,
            ),
            "}" => {
                let mut row = p.row;
                for _ in 0..n {
                    row += 1;
                    while row < last_row && !self.lines[row].trim().is_empty() {
                        row += 1;
                    }
                }
                (Pos::new(row.min(last_row), 0), false, false)
            }
            "{" => {
                let mut row = p.row;
                for _ in 0..n {
                    row = row.saturating_sub(1);
                    while row > 0 && !self.lines[row].trim().is_empty() {
                        row -= 1;
                    }
                }
                (Pos::new(row, 0), false, false)
            }
            "%" => (self.bracket_match()?, false, true),
            "H" | "L" => {
                let (top, bottom) = (self.top, (self.top + self.page.max(1) - 1).min(last_row));
                let row = if m == "H" {
                    (top + n - 1).min(bottom)
                } else {
                    bottom.saturating_sub(n - 1).max(top)
                };
                (self.first_char(row), true, false)
            }
            "M" => {
                let bottom = (self.top + self.page.max(1) - 1).min(last_row);
                (self.first_char(self.top + (bottom - self.top) / 2), true, false)
            }
            ";" | "," => {
                let (k, c) = self.vim.as_ref()?.find?;
                let k = if m == "," { flip(k) } else { k };
                self.find_char(k, c, n, true)?
            }
            _ if m.len() >= 2 && matches!(m.as_bytes()[0], b'f' | b'F' | b't' | b'T') => {
                let mut cs = m.chars();
                let k = cs.next()?;
                self.find_char(k, cs.next()?, n, false)?
            }
            _ => return None,
        })
    }

    /// Whether `p` is on a word's last character.
    fn word_end_here(&self, p: Pos, big: bool) -> bool {
        let Some(k) = self.char_at(p).map(|c| cls(c, big)) else {
            return false;
        };
        let n = self.next(p);
        n.row != p.row || self.char_at(n).map(|c| cls(c, big)) != Some(k)
    }

    /// `f`, `F`, `t` or `T` (`k`) to `c`, `n` times on the line; with
    /// `again` (`;`, `,`) a `t` or `T` right before `c` goes on to the next.
    fn find_char(&self, k: char, c: char, n: usize, again: bool) -> Option<(Pos, bool, bool)> {
        let p = self.caret;
        let line = self.line();
        let chars: Vec<(usize, char)> = line.char_indices().collect();
        let at = chars.iter().position(|&(i, _)| i == p.col)?;
        let skip = usize::from(again && matches!(k, 't' | 'T'));
        let found = if matches!(k, 'f' | 't') {
            chars
                .iter()
                .enumerate()
                .skip(at + 1 + skip)
                .filter(|(_, (_, x))| *x == c)
                .nth(n - 1)?
                .0
        } else {
            chars
                .iter()
                .enumerate()
                .take(at.saturating_sub(skip))
                .rev()
                .filter(|(_, (_, x))| *x == c)
                .nth(n - 1)?
                .0
        };
        let j = match k {
            't' => found - 1,
            'T' => found + 1,
            _ => found,
        };
        Some((Pos::new(p.row, chars[j].0), false, matches!(k, 'f' | 't')))
    }

    /// The bracket matching the first one at or after the caret on its
    /// line.
    fn bracket_match(&self) -> Option<Pos> {
        let line = self.line();
        let (col, b) = line[self.caret.col..]
            .char_indices()
            .find(|(_, c)| "()[]{}".contains(*c))
            .map(|(i, c)| (self.caret.col + i, c))?;
        let (other, forward) = match b {
            '(' => (')', true),
            '[' => (']', true),
            '{' => ('}', true),
            ')' => ('(', false),
            ']' => ('[', false),
            _ => ('{', false),
        };
        let mut q = Pos::new(self.caret.row, col);
        let mut depth = 0;
        loop {
            let nq = if forward { self.next(q) } else { self.prev(q) };
            if nq == q {
                return None;
            }
            q = nq;
            match self.char_at(q) {
                Some(c) if c == b => depth += 1,
                Some(c) if c == other => {
                    if depth == 0 {
                        return Some(q);
                    }
                    depth -= 1;
                }
                _ => {}
            }
        }
    }
    /// Operator `o` over `a..b`.
    fn operate(&mut self, o: char, a: Pos, b: Pos) -> Out {
        if a == b && o != 'c' {
            return Out::None;
        }
        let text = self.slice(a, b);
        match o {
            'y' => {
                self.vim().register = (text.clone(), false);
                self.caret = a;
                Out::Copy(text)
            }
            'd' | 'c' => {
                self.begin(false);
                self.remove(a, b);
                self.vim().register = (text, false);
                if o == 'c' {
                    self.set_mode(Mode::Insert);
                } else {
                    self.settle();
                }
                Out::None
            }
            '>' | '<' => self.operate_rows(o, a.row, b.row),
            'u' | 'U' | '~' => {
                self.recase(o, a, b);
                Out::None
            }
            _ => Out::None,
        }
    }

    /// The text from `a` to `b` in lower case (`gu`), upper case (`gU`) or
    /// the other case (`g~`); the caret goes to `a`.
    fn recase(&mut self, o: char, a: Pos, b: Pos) {
        let text = self.slice(a, b);
        let new: String = text
            .chars()
            .flat_map(|c| match o {
                'u' => c.to_lowercase().collect::<Vec<_>>(),
                'U' => c.to_uppercase().collect(),
                _ if c.is_uppercase() => c.to_lowercase().collect(),
                _ => c.to_uppercase().collect(),
            })
            .collect();
        if new != text {
            self.begin(false);
            self.remove(a, b);
            self.put(&new);
        }
        self.caret = a;
        self.settle();
    }
    /// Operator `o` over rows `a..=b`, whole.
    fn operate_rows(&mut self, o: char, a: usize, b: usize) -> Out {
        let text: String = self.lines[a..=b].iter().flat_map(|l| [l.as_str(), "\n"]).collect();
        match o {
            'y' => {
                self.vim().register = (text.clone(), true);
                Out::Copy(text)
            }
            'd' => {
                self.begin(false);
                self.vim().register = (text, true);
                if self.lines.len() == b - a + 1 {
                    self.lines = vec![String::new()];
                } else {
                    self.lines.drain(a..=b);
                }
                let row = a.min(self.lines.len() - 1);
                self.caret = self.first_char(row);
                self.anchor = None;
                Out::None
            }
            'c' => {
                self.begin(false);
                self.vim().register = (text, true);
                let indent = indent_of(&self.lines[a]).to_owned();
                self.lines.drain(a + 1..=b);
                self.lines[a].clone_from(&indent);
                self.caret = Pos::new(a, indent.len());
                self.set_mode(Mode::Insert);
                Out::None
            }
            '>' | '<' => {
                self.begin(false);
                self.indent_rows(a, b, o == '>');
                self.caret = self.first_char(self.caret.row);
                Out::None
            }
            'u' | 'U' | '~' => {
                let end = Pos::new(b, self.len(b));
                self.recase(o, Pos::new(a, 0), end);
                self.caret = self.clamp(Pos::new(a, self.caret.col));
                Out::None
            }
            _ => Out::None,
        }
    }

    /// Text object `m` (`iw`, `a(`...) under operator `op`, or selected in
    /// visual mode.
    fn object(&mut self, op: Option<char>, m: &str, n: usize) -> Out {
        let Some((a, b)) = self.text_object(m, n, op) else {
            return Out::None;
        };
        if let Some(o) = op {
            return self.operate(o, a, b);
        }
        if a != b {
            self.anchor = Some(a);
            self.caret = self.clamp(self.prev(b));
        }
        Out::None
    }

    /// The text from the first to just before the second position that
    /// object `m` (`i` or `a` and a character) means at the caret.
    fn text_object(&self, m: &str, n: usize, op: Option<char>) -> Option<(Pos, Pos)> {
        let inner = m.starts_with('i');
        match m.chars().nth(1)? {
            c @ ('w' | 'W') => self.word_object(inner, n, c == 'W'),
            q @ ('"' | '\'' | '`') => self.quote_object(inner, q),
            '(' | ')' | 'b' => self.pair_object(inner, '(', ')', op),
            '{' | '}' | 'B' => self.pair_object(inner, '{', '}', op),
            '[' | ']' => self.pair_object(inner, '[', ']', op),
            '<' | '>' => self.pair_object(inner, '<', '>', op),
            _ => None,
        }
    }

    /// `iw` or `aw`, `n` times, on the caret's line.
    fn word_object(&self, inner: bool, n: usize, big: bool) -> Option<(Pos, Pos)> {
        let line = self.line();
        let offs: Vec<usize> = line.char_indices().map(|(i, _)| i).collect();
        let ks: Vec<Class> = line.chars().map(|c| cls(c, big)).collect();
        let at = offs.iter().position(|&i| i == self.caret.col)?;
        // The end of the run that starts at `from`.
        let run = |from: usize| from + ks[from..].iter().take_while(|&&k| k == ks[from]).count();
        let mut start = at;
        while start > 0 && ks[start - 1] == ks[at] {
            start -= 1;
        }
        let mut end = run(start);
        if inner {
            for _ in 1..n {
                if end < ks.len() {
                    end = run(end);
                }
            }
        } else {
            let space = ks[at] == Class::Space;
            // A word takes the spaces after it, a run of spaces the word after.
            if end < ks.len() && (space || ks[end] == Class::Space) {
                end = run(end);
            } else if !space {
                while start > 0 && ks[start - 1] == Class::Space {
                    start -= 1;
                }
            }
            for _ in 1..n {
                if end < ks.len() {
                    end = run(end);
                    if end < ks.len() && ks[end] == Class::Space {
                        end = run(end);
                    }
                }
            }
        }
        let byte = |i: usize| offs.get(i).copied().unwrap_or(line.len());
        Some((
            Pos::new(self.caret.row, byte(start)),
            Pos::new(self.caret.row, byte(end)),
        ))
    }

    /// `i"` or `a"` (and `'`, `` ` ``): the pair on the caret's line that
    /// has the caret in it, or the next one.
    fn quote_object(&self, inner: bool, q: char) -> Option<(Pos, Pos)> {
        let line = self.line();
        let mut quotes = Vec::new();
        let mut escaped = false;
        for (i, c) in line.char_indices() {
            if c == q && !escaped {
                quotes.push(i);
            }
            escaped = c == '\\' && !escaped;
        }
        let col = self.caret.col;
        let pairs = || (0..quotes.len() / 2).map(|i| (quotes[2 * i], quotes[2 * i + 1]));
        let (a, b) = pairs()
            .find(|&(a, b)| a <= col && col <= b)
            .or_else(|| pairs().find(|&(a, _)| a > col))?;
        let row = self.caret.row;
        if inner {
            return Some((Pos::new(row, a + 1), Pos::new(row, b)));
        }
        // The spaces after it go with it, else the ones before.
        let (mut s, mut e) = (a, b + 1);
        let after = line[e..].len() - line[e..].trim_start_matches([' ', '\t']).len();
        if after > 0 {
            e += after;
        } else {
            s = line[..a].trim_end_matches([' ', '\t']).len();
        }
        Some((Pos::new(row, s), Pos::new(row, e)))
    }

    /// `i(` or `a(` (and the other brackets): the pair around the caret.
    fn pair_object(&self, inner: bool, open: char, close: char, op: Option<char>) -> Option<(Pos, Pos)> {
        let (a, z) = self.pair_around(open, close)?;
        if !inner {
            return Some((a, self.next(z)));
        }
        let start = self.next(a);
        // A block with the brackets on lines of their own: the lines
        // between (not the bracket's, for `c`, `>` and `<`).
        if z.row > a.row
            && self.lines[a.row][start.col..].trim().is_empty()
            && self.lines[z.row][..z.col].trim().is_empty()
        {
            let s = Pos::new(a.row + 1, 0);
            if matches!(op, Some('c' | '>' | '<')) {
                if z.row == s.row {
                    return Some((s, s));
                }
                return Some((s, Pos::new(z.row - 1, self.len(z.row - 1))));
            }
            return Some((s, Pos::new(z.row, 0)));
        }
        Some((start, z))
    }

    /// The `open` and `close` that the caret is in or on.
    fn pair_around(&self, open: char, close: char) -> Option<(Pos, Pos)> {
        let mut q = self.caret;
        let a = if self.char_at(q) == Some(open) {
            q
        } else {
            if self.char_at(q) == Some(close) {
                q = self.prev(q);
            }
            let mut depth = 0;
            loop {
                match self.char_at(q) {
                    Some(c) if c == close => depth += 1,
                    Some(c) if c == open => {
                        if depth == 0 {
                            break q;
                        }
                        depth -= 1;
                    }
                    _ => {}
                }
                let p = self.prev(q);
                if p == q {
                    return None;
                }
                q = p;
            }
        };
        let (mut q, mut depth) = (a, 0);
        loop {
            let nq = self.next(q);
            if nq == q {
                return None;
            }
            q = nq;
            match self.char_at(q) {
                Some(c) if c == open => depth += 1,
                Some(c) if c == close => {
                    if depth == 0 {
                        return Some((a, q));
                    }
                    depth -= 1;
                }
                _ => {}
            }
        }
    }

    /// A command of visual mode: an operator over the selection.
    fn visual_command(&mut self, k: &str) -> Out {
        let lines = self.mode() == Some(Mode::VisualLine);
        let Some(a) = self.anchor else { return Out::None };
        let (s, e) = if a <= self.caret {
            (a, self.caret)
        } else {
            (self.caret, a)
        };
        let out = match k {
            "v" => {
                let m = if lines { Mode::Visual } else { Mode::Normal };
                self.set_mode(m);
                return Out::None;
            }
            "V" => {
                let m = if lines { Mode::Normal } else { Mode::VisualLine };
                self.set_mode(m);
                return Out::None;
            }
            "o" => {
                self.anchor = Some(self.caret);
                self.caret = a;
                return Out::None;
            }
            ":" => {
                self.set_mode(Mode::Normal);
                self.vim().command = Some(":".into());
                return Out::None;
            }
            "u" | "U" | "~" => {
                let o = k.chars().next().unwrap_or('~');
                self.anchor = None;
                if lines {
                    self.recase(o, Pos::new(s.row, 0), Pos::new(e.row, self.len(e.row)));
                } else {
                    let end = self.next(e);
                    self.recase(o, s, end);
                }
                Out::None
            }
            "J" => {
                self.set_mode(Mode::Normal);
                self.caret = Pos::new(s.row, 0);
                return self.normal_command("J", e.row - s.row + 1);
            }
            "d" | "x" | "y" | "c" | ">" | "<" | "s" => {
                let o = match k {
                    "x" => 'd',
                    "s" => 'c',
                    _ => k.chars().next().unwrap_or('d'),
                };
                self.anchor = None;
                self.vim().mode = Mode::Normal;
                if lines || o == '>' || o == '<' {
                    self.operate_rows(o, s.row, e.row)
                } else {
                    let end = self.next(e);
                    self.operate(o, s, end)
                }
            }
            _ => return Out::None,
        };
        if self.mode() == Some(Mode::Visual) || self.mode() == Some(Mode::VisualLine) {
            self.set_mode(Mode::Normal);
        }
        out
    }

    /// A command of normal mode, `n` times where that means something.
    #[allow(clippy::too_many_lines)]
    fn normal_command(&mut self, k: &str, n: usize) -> Out {
        let row = self.caret.row;
        match k {
            "i" => self.set_mode(Mode::Insert),
            "a" => {
                if !self.line().is_empty() {
                    self.caret = self.next(self.caret).min(Pos::new(row, self.len(row)));
                }
                self.set_mode(Mode::Insert);
            }
            "I" => {
                self.caret = self.first_char(row);
                self.set_mode(Mode::Insert);
            }
            "A" => {
                self.caret = Pos::new(row, self.len(row));
                self.set_mode(Mode::Insert);
            }
            "o" | "O" => {
                self.begin(false);
                let indent = indent_of(&self.lines[row]).to_owned();
                let at = if k == "o" { row + 1 } else { row };
                self.lines.insert(at, indent.clone());
                self.caret = Pos::new(at, indent.len());
                self.set_mode(Mode::Insert);
            }
            "v" => self.set_mode(Mode::Visual),
            "V" => self.set_mode(Mode::VisualLine),
            "x" | "X" => {
                let (a, b) = if k == "x" {
                    let mut b = self.caret;
                    for _ in 0..n {
                        let nb = self.next(b);
                        if nb.row != row {
                            b = Pos::new(row, self.len(row));
                            break;
                        }
                        b = nb;
                    }
                    (self.caret, b)
                } else {
                    let mut a = self.caret;
                    for _ in 0..n {
                        a = self.prev_on_line(a);
                    }
                    (a, self.caret)
                };
                if a != b {
                    let out = self.operate('d', a, b);
                    self.settle();
                    return out;
                }
            }
            "D" | "C" => {
                let end = Pos::new(row, self.len(row));
                let o = if k == "D" { 'd' } else { 'c' };
                let out = self.operate(o, self.caret, end);
                return out;
            }
            "s" => {
                let b = self.next(self.caret).min(Pos::new(row, self.len(row)));
                return self.operate('c', self.caret, b);
            }
            "S" => return self.operate_rows('c', row, row),
            "Y" => return self.operate_rows('y', row, (row + n - 1).min(self.lines.len() - 1)),
            "p" | "P" => {
                let (text, lines) = self.vim().register.clone();
                if text.is_empty() {
                    return Out::None;
                }
                self.begin(false);
                if lines {
                    let at = if k == "p" { row + 1 } else { row };
                    let mut new: Vec<String> = Vec::new();
                    for _ in 0..n {
                        new.extend(text.trim_end_matches('\n').split('\n').map(str::to_owned));
                    }
                    for (i, l) in new.into_iter().enumerate() {
                        self.lines.insert(at + i, l);
                    }
                    self.caret = self.first_char(at);
                } else {
                    if k == "p" && !self.line().is_empty() {
                        self.caret = self.next(self.caret).min(Pos::new(row, self.len(row)));
                    }
                    self.put(&text.repeat(n));
                    self.caret = self.prev(self.caret);
                }
                self.settle();
            }
            "J" => {
                let last = (row + n.max(2) - 1).min(self.lines.len() - 1);
                if last > row {
                    self.begin(false);
                    for _ in row..last {
                        let next = self.lines.remove(row + 1);
                        let line = &mut self.lines[row];
                        let keep = line.trim_end().len();
                        line.truncate(keep);
                        self.caret = Pos::new(row, line.len());
                        let next = next.trim_start();
                        if !next.is_empty() && !line.is_empty() {
                            line.push(' ');
                        }
                        line.push_str(next);
                    }
                }
            }
            "u" => {
                for _ in 0..n {
                    self.undo();
                }
                self.settle();
            }
            "n" | "N" => {
                let back = self.vim().back;
                for _ in 0..n {
                    self.search((k == "n") != back);
                }
            }
            "*" | "#" => self.search_word(k == "#"),
            "ZZ" => return Out::ApplyClose,
            "ZQ" => return Out::Discard,
            ":" | "/" | "?" => self.vim().command = Some(k.into()),
            "~" => {
                let line = self.line();
                if let Some(ch) = line[self.caret.col..].chars().next() {
                    self.begin(false);
                    let swapped: String = if ch.is_uppercase() {
                        ch.to_lowercase().collect()
                    } else {
                        ch.to_uppercase().collect()
                    };
                    let from = self.caret.col;
                    self.lines[row].replace_range(from..from + ch.len_utf8(), &swapped);
                    self.caret = self.next(Pos::new(row, from)).min(Pos::new(row, self.len(row)));
                    self.settle();
                }
            }
            // A start of a longer command: wait for the rest.
            "g" | "r" | "Z" | "d" | "c" | "y" | ">" | "<" => {
                k.clone_into(&mut self.vim().pending);
            }
            _ => {}
        }
        Out::None
    }

    /// What the status line says: vim's mode or command line, a message,
    /// where the caret is.
    #[must_use]
    pub fn status(&self) -> String {
        let at = format!("{}:{}", self.caret.row + 1, screen_col(self.line(), self.caret.col) + 1);
        let left = if let Some(m) = &self.message {
            m.clone()
        } else if let Some(v) = &self.vim {
            if let Some(c) = &v.command {
                c.clone()
            } else {
                match v.mode {
                    Mode::Insert => "-- INSERT --".into(),
                    Mode::Visual => "-- VISUAL --".into(),
                    Mode::VisualLine => "-- VISUAL LINE --".into(),
                    // Shown, so it's plain that the vim keys are on.
                    Mode::Normal if v.pending.is_empty() => "-- NORMAL --".into(),
                    Mode::Normal => v.pending.clone(),
                }
            }
        } else {
            String::new()
        };
        if left.is_empty() { at } else { format!("{left}   {at}") }
    }

    /// Whether the caret shows as a block (vim's normal and visual modes).
    #[must_use]
    pub fn block_caret(&self) -> bool {
        matches!(self.mode(), Some(Mode::Normal | Mode::Visual | Mode::VisualLine))
            && self.vim.as_ref().is_some_and(|v| v.command.is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> Code {
        Code::new(text, false)
    }

    fn vim(text: &str) -> Code {
        Code::new(text, true)
    }

    /// Keys typed as vim gets them: letters as text, `<Esc>`, `<CR>`.
    fn keys(c: &mut Code, ks: &str) -> Out {
        let mut out = Out::None;
        let mut rest = ks;
        'keys: while let Some(ch) = rest.chars().next() {
            for (name, vk) in [("<Esc>", VK_ESCAPE), ("<CR>", VK_RETURN), ("<BS>", VK_BACK)] {
                if let Some(r) = rest.strip_prefix(name) {
                    out = c.key(vk, false, false);
                    rest = r;
                    continue 'keys;
                }
            }
            out = c.type_text(&ch.to_string());
            rest = &rest[ch.len_utf8()..];
        }
        out
    }

    #[test]
    fn typing_enter_and_indent() {
        let mut c = plain("");
        c.type_text("if (x) {");
        c.key(VK_RETURN, false, false);
        c.type_text("go();");
        c.key(VK_RETURN, false, false);
        c.type_text("}");
        assert_eq!(c.text(), "if (x) {\n  go();\n}");
        // Backspace in an indent takes a step.
        let mut c = plain("  ");
        c.caret = Pos::new(0, 2);
        c.key(VK_BACK, false, false);
        assert_eq!(c.text(), "");
        // Tab with lines selected indents them; Shift+Tab takes it back.
        let mut c = plain("a\nb\nc");
        c.move_to(Pos::new(1, 1), true);
        c.key(VK_TAB, false, false);
        assert_eq!(c.text(), "  a\n  b\nc");
        c.key(VK_TAB, true, false);
        assert_eq!(c.text(), "a\nb\nc");
    }

    #[test]
    fn selecting_cutting_and_undo() {
        let mut c = plain("hello world");
        c.key(VK_END, true, false);
        assert_eq!(c.selected().as_deref(), Some("hello world"));
        c.key(VK_HOME, false, false);
        c.key(VK_RIGHT, true, true);
        assert_eq!(c.selected().as_deref(), Some("hello "));
        assert_eq!(c.key(0x58, false, true), Out::Copy("hello ".into()));
        assert_eq!(c.text(), "world");
        c.type_text("big ");
        c.type_text("w");
        assert_eq!(c.text(), "big wworld");
        // One Undo takes the typing, another the cut.
        c.key(0x5a, false, true);
        assert_eq!(c.text(), "world");
        c.key(0x5a, false, true);
        assert_eq!(c.text(), "hello world");
        c.key(0x59, false, true);
        assert_eq!(c.text(), "world");
        // Up and Down keep the column; åäö are one character each.
        let mut c = plain("åäö x\nab\nåäö y");
        c.caret = Pos::new(0, "åäö".len());
        c.key(VK_DOWN, false, false);
        assert_eq!(c.caret, Pos::new(1, 2));
        c.key(VK_DOWN, false, false);
        assert_eq!(c.caret, Pos::new(2, "åäö".len()));
        assert!(!c.changed() && c.status() == "3:4");
        assert_eq!(c.key(0x53, false, true), Out::Apply);
        assert_eq!(c.key(VK_ESCAPE, false, false), Out::Close);
    }

    #[test]
    fn vim_moves_and_edits() {
        let mut c = vim("one two three\nfour five\n\nsix");
        keys(&mut c, "w");
        assert_eq!(c.caret, Pos::new(0, 4));
        keys(&mut c, "dw");
        assert_eq!(c.lines[0], "one three");
        keys(&mut c, "u");
        assert_eq!(c.lines[0], "one two three");
        keys(&mut c, "cwTWO<Esc>");
        assert_eq!(c.lines[0], "one TWO three");
        assert_eq!(c.caret, Pos::new(0, 6));
        keys(&mut c, "$");
        assert_eq!(c.caret, Pos::new(0, 12));
        keys(&mut c, "0d$");
        assert_eq!(c.lines[0], "");
        keys(&mut c, "jyyP");
        assert_eq!(c.lines[..3], ["", "four five", "four five"]);
        keys(&mut c, "2dd");
        assert_eq!(c.lines, ["", "", "six"]);
        keys(&mut c, "GA!<Esc>");
        assert_eq!(c.lines[2], "six!");
        keys(&mut c, "ggOtop<Esc>");
        assert_eq!(c.lines[0], "top");
        keys(&mut c, "0xp");
        assert_eq!(c.lines[0], "otp");
        keys(&mut c, "03rz");
        assert_eq!(c.lines[0], "zzz");
        assert_eq!(c.mode(), Some(Mode::Normal));
    }

    #[test]
    fn vim_visual_search_and_commands() {
        let mut c = vim("let a = 1;\nlet b = 2;\nlog(a + b);");
        keys(&mut c, "Vjd");
        assert_eq!(c.lines, ["log(a + b);"]);
        keys(&mut c, "/b<CR>");
        assert_eq!(c.caret, Pos::new(0, 8));
        keys(&mut c, "0vey");
        assert_eq!(c.vim.as_ref().unwrap().register.0, "log");
        keys(&mut c, ">>");
        assert_eq!(c.lines[0], "  log(a + b);");
        assert_eq!(keys(&mut c, ":q<CR>"), Out::None);
        assert!(c.status().starts_with("E37"));
        assert_eq!(keys(&mut c, ":w<CR>"), Out::Apply);
        c.mark_saved();
        assert_eq!(keys(&mut c, ":q<CR>"), Out::Close);
        assert_eq!(keys(&mut c, ":wq<CR>"), Out::ApplyClose);
        assert_eq!(keys(&mut c, "x:q!<CR>"), Out::Discard);
        keys(&mut c, "i<Esc>");
        assert_eq!(c.status(), "-- NORMAL --   1:2");
        keys(&mut c, "i");
        assert!(c.status().starts_with("-- INSERT --"));
    }

    /// A key with Ctrl held.
    fn ctrl(c: &mut Code, vk: u16) -> Out {
        c.key(vk, false, true)
    }

    #[test]
    fn ctrl_c_is_escape() {
        let mut c = vim("abc def");
        keys(&mut c, "ixy");
        assert_eq!(ctrl(&mut c, VK_C), Out::None);
        assert_eq!((c.mode(), c.text().as_str()), (Some(Mode::Normal), "xyabc def"));
        assert_eq!(c.caret, Pos::new(0, 1));
        // Visual, visual line, the command lines and a half typed command.
        keys(&mut c, "v");
        ctrl(&mut c, VK_C);
        assert_eq!((c.mode(), c.anchor), (Some(Mode::Normal), None));
        keys(&mut c, "V");
        ctrl(&mut c, VK_OEM_4);
        assert_eq!(c.mode(), Some(Mode::Normal));
        keys(&mut c, ":wq");
        assert_eq!(c.status(), ":wq   1:2");
        assert_eq!(ctrl(&mut c, VK_C), Out::None);
        assert!(c.vim.as_ref().unwrap().command.is_none());
        keys(&mut c, "/ab");
        ctrl(&mut c, VK_OEM_4);
        assert!(c.vim.as_ref().unwrap().command.is_none());
        keys(&mut c, "2d");
        ctrl(&mut c, VK_C);
        assert_eq!(c.status(), "-- NORMAL --   1:2");
        keys(&mut c, "w");
        assert_eq!(c.text(), "xyabc def");
        // Plain keys keep Ctrl+C as copy; in vim, `y` copies.
        let mut p = plain("hi");
        p.select_all();
        assert_eq!(ctrl(&mut p, VK_C), Out::Copy("hi".into()));
        assert_eq!(keys(&mut c, "yy"), Out::Copy("xyabc def\n".into()));
    }

    #[test]
    fn vim_find_bigwords_and_brackets() {
        let mut c = vim("foo.bar baz");
        keys(&mut c, "W");
        assert_eq!(c.caret, Pos::new(0, 8));
        keys(&mut c, "B");
        assert_eq!(c.caret, Pos::new(0, 0));
        keys(&mut c, "E");
        assert_eq!(c.caret, Pos::new(0, 6));
        keys(&mut c, "0fb");
        assert_eq!(c.caret, Pos::new(0, 4));
        keys(&mut c, ";");
        assert_eq!(c.caret, Pos::new(0, 8));
        keys(&mut c, ",");
        assert_eq!(c.caret, Pos::new(0, 4));
        keys(&mut c, "0tb");
        assert_eq!(c.caret, Pos::new(0, 3));
        keys(&mut c, ";");
        assert_eq!(c.caret, Pos::new(0, 7));
        keys(&mut c, "$Fo");
        assert_eq!(c.caret, Pos::new(0, 2));
        keys(&mut c, "0dtb");
        assert_eq!(c.text(), "bar baz");
        let mut c = vim("if (a[1]) x");
        keys(&mut c, "f(%");
        assert_eq!(c.caret, Pos::new(0, 8));
        keys(&mut c, "%");
        assert_eq!(c.caret, Pos::new(0, 3));
        keys(&mut c, "d%");
        assert_eq!(c.text(), "if  x");
    }

    #[test]
    fn vim_screen_rows_and_scrolling() {
        let mut c = vim("a\nb\nc\nd\ne\nf\ng\nh\ni\nj");
        c.page = 4;
        keys(&mut c, "L");
        assert_eq!(c.caret.row, 3);
        keys(&mut c, "M");
        assert_eq!(c.caret.row, 1);
        keys(&mut c, "H");
        assert_eq!(c.caret.row, 0);
        ctrl(&mut c, 0x46);
        assert_eq!(c.caret.row, 3);
        ctrl(&mut c, 0x42);
        assert_eq!(c.caret.row, 0);
        ctrl(&mut c, 0x44);
        assert_eq!(c.caret.row, 2);
        keys(&mut c, "gg");
        ctrl(&mut c, 0x45);
        assert_eq!((c.top, c.caret.row), (1, 1));
        ctrl(&mut c, 0x59);
        assert_eq!((c.top, c.caret.row), (0, 1));
    }

    #[test]
    fn vim_repeat_with_dot() {
        let mut c = vim("a b c d e");
        keys(&mut c, "dw.");
        assert_eq!(c.text(), "c d e");
        keys(&mut c, ".");
        assert_eq!(c.text(), "d e");
        let mut c = vim("abcdef");
        keys(&mut c, "x2.");
        assert_eq!(c.text(), "def");
        let mut c = vim("x\ny\nz");
        keys(&mut c, "Aa<Esc>j.j.");
        assert_eq!(c.text(), "xa\nya\nza");
        let mut c = vim("aa bb cc");
        keys(&mut c, "cwX<Esc>w.");
        assert_eq!(c.text(), "X X cc");
        assert_eq!(c.mode(), Some(Mode::Normal));
        // Yanking is no change.
        keys(&mut c, "yw$.");
        assert_eq!(c.text(), "X X cX");
    }

    #[test]
    fn vim_text_objects() {
        let mut c = vim("foo(bar, baz) end");
        keys(&mut c, "fbdi(");
        assert_eq!(c.text(), "foo() end");
        keys(&mut c, "da(");
        assert_eq!(c.text(), "foo end");
        let mut c = vim("say \"hi there\" now");
        keys(&mut c, "fhci\"X<Esc>");
        assert_eq!(c.text(), "say \"X\" now");
        keys(&mut c, "da\"");
        assert_eq!(c.text(), "say now");
        let mut c = vim("foo bar");
        keys(&mut c, "wdaw");
        assert_eq!(c.text(), "foo");
        keys(&mut c, "0diw");
        assert_eq!(c.text(), "");
        let mut c = vim("fn x() {\n  a;\n  b;\n}");
        keys(&mut c, "jdi{");
        assert_eq!(c.text(), "fn x() {\n}");
        let mut c = vim("f(ab)");
        keys(&mut c, "lvi(d");
        assert_eq!(c.text(), "f()");
        let mut c = vim("a [b, c] d");
        keys(&mut c, "fbya[");
        assert_eq!(c.vim.as_ref().unwrap().register.0, "[b, c]");
    }

    #[test]
    fn vim_case_operators() {
        let mut c = vim("hello world");
        keys(&mut c, "gUw");
        assert_eq!(c.text(), "HELLO world");
        keys(&mut c, "g~~");
        assert_eq!(c.text(), "hello WORLD");
        keys(&mut c, "guu");
        assert_eq!(c.text(), "hello world");
        keys(&mut c, "wvlU");
        assert_eq!(c.text(), "hello WOrld");
        keys(&mut c, "u");
        assert_eq!(c.text(), "hello world");
        keys(&mut c, "0gUiw");
        assert_eq!(c.text(), "HELLO world");
    }

    #[test]
    fn vim_searches() {
        let mut c = vim("a foo b\nfoo x\nfoobar foo");
        keys(&mut c, "w*");
        assert_eq!(c.caret, Pos::new(1, 0));
        keys(&mut c, "n");
        assert_eq!(c.caret, Pos::new(2, 7));
        keys(&mut c, "N");
        assert_eq!(c.caret, Pos::new(1, 0));
        keys(&mut c, "#");
        assert_eq!(c.caret, Pos::new(0, 2));
        keys(&mut c, "gg?foo<CR>");
        assert_eq!(c.caret, Pos::new(2, 7));
        keys(&mut c, "n");
        assert_eq!(c.caret, Pos::new(2, 0));
        keys(&mut c, "N");
        assert_eq!(c.caret, Pos::new(2, 7));
        keys(&mut c, "?zzz<CR>");
        assert!(c.status().starts_with("E486"));
    }

    #[test]
    fn vim_substitute_and_quit_keys() {
        let mut c = vim("aa aa\nab\nab");
        keys(&mut c, ":s/a/b/<CR>");
        assert_eq!(c.text(), "ba aa\nab\nab");
        keys(&mut c, ":%s/a/x/g<CR>");
        assert_eq!(c.text(), "bx xx\nxb\nxb");
        keys(&mut c, "u");
        assert_eq!(c.text(), "ba aa\nab\nab");
        keys(&mut c, ":2,3s/b/B/<CR>");
        assert_eq!(c.text(), "ba aa\naB\naB");
        keys(&mut c, ":2s/a\\/b/q/<CR>");
        assert!(c.status().starts_with("E486"));
        keys(&mut c, ":1s/a/b<CR>");
        assert_eq!(c.text(), "bb aa\naB\naB");
        keys(&mut c, ":$<CR>");
        assert_eq!(c.caret.row, 2);
        assert_eq!(keys(&mut c, "ZZ"), Out::ApplyClose);
        assert_eq!(keys(&mut c, "ZQ"), Out::Discard);
    }

    #[test]
    fn vim_insert_and_command_line_ctrl_keys() {
        let mut c = vim("");
        keys(&mut c, "ifoo bar");
        ctrl(&mut c, 0x57);
        assert_eq!(c.text(), "foo ");
        ctrl(&mut c, 0x55);
        assert_eq!(c.text(), "");
        keys(&mut c, "abc");
        ctrl(&mut c, 0x48);
        assert_eq!(c.text(), "ab");
        assert_eq!(c.mode(), Some(Mode::Insert));
        keys(&mut c, "<Esc>:ab cd");
        ctrl(&mut c, 0x48);
        assert_eq!(c.status(), ":ab c   1:2");
        ctrl(&mut c, 0x57);
        assert_eq!(c.vim.as_ref().unwrap().command.as_deref(), Some(":ab "));
        ctrl(&mut c, 0x55);
        assert_eq!(c.vim.as_ref().unwrap().command.as_deref(), Some(":"));
    }
    #[test]
    fn columns_on_screen() {
        assert_eq!(screen_col("\tx", 1), 4);
        assert_eq!(screen_col("åx", "å".len()), 1);
        assert_eq!(col_at("\tx", 4), 1);
        assert_eq!(col_at("\tx", 1), 0);
        assert_eq!(col_at("åäö", 2), "åä".len());
        assert_eq!(col_at("ab", 9), 2);
    }
}
