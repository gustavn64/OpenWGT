//! Every language's texts against the English sources they're translated
//! from (`tools/opendata`, `tools/openparts`, `tools/opennet`, each with
//! `<code>/` over `src/`): the same strings, menus, drop-down lists,
//! dialogs, texts, help topics, puzzles and samples, none empty; in each
//! the same `%s`/`%d`/`{}` placeholders, `&` mnemonics (and no two of a
//! menu or dialog on one letter where the English has none), dialog
//! controls and code (picture names, input filters, the radio groups'
//! digits); all in Windows-1252, and drawn by every font the port brings
//! (`tools/opendata/README.md`, "Adding a language").

use crate::lang::Lang;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A little JSON reader, for the sources (the engine has no JSON crate).
pub mod json {
    /// A JSON value, its objects' keys in their order.
    #[derive(Debug, Clone, PartialEq)]
    pub enum Json {
        Null,
        Bool(bool),
        /// As written.
        Num(String),
        Str(String),
        Arr(Vec<Json>),
        Obj(Vec<(String, Json)>),
    }

    impl Json {
        /// The member `key` of an object.
        #[must_use]
        pub fn get(&self, key: &str) -> Option<&Json> {
            match self {
                Json::Obj(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
                _ => None,
            }
        }

        #[must_use]
        pub fn str(&self) -> Option<&str> {
            match self {
                Json::Str(s) => Some(s),
                _ => None,
            }
        }

        #[must_use]
        pub fn arr(&self) -> &[Json] {
            match self {
                Json::Arr(a) => a,
                _ => &[],
            }
        }

        #[must_use]
        pub fn obj(&self) -> &[(String, Json)] {
            match self {
                Json::Obj(m) => m,
                _ => &[],
            }
        }
    }

    /// Reads `text`, panicking with `what` where it isn't JSON.
    #[must_use]
    pub fn parse(text: &str, what: &str) -> Json {
        let mut p = Parser {
            s: text.as_bytes(),
            at: 0,
            what,
        };
        let v = p.value();
        p.ws();
        assert_eq!(p.at, p.s.len(), "{what}: more after the JSON");
        v
    }

    struct Parser<'a> {
        s: &'a [u8],
        at: usize,
        what: &'a str,
    }

    impl Parser<'_> {
        fn ws(&mut self) {
            while self.s.get(self.at).is_some_and(u8::is_ascii_whitespace) {
                self.at += 1;
            }
        }

        fn fail(&self, why: &str) -> ! {
            panic!("{}: {why} at byte {}", self.what, self.at)
        }

        fn eat(&mut self, b: u8) {
            self.ws();
            if self.s.get(self.at) != Some(&b) {
                self.fail(&format!("{:?} expected", b as char));
            }
            self.at += 1;
        }

        fn value(&mut self) -> Json {
            self.ws();
            match self.s.get(self.at) {
                Some(b'{') => {
                    self.at += 1;
                    let mut m = Vec::new();
                    self.ws();
                    if self.s.get(self.at) == Some(&b'}') {
                        self.at += 1;
                        return Json::Obj(m);
                    }
                    loop {
                        self.ws();
                        let k = self.string();
                        self.eat(b':');
                        m.push((k, self.value()));
                        self.ws();
                        match self.s.get(self.at) {
                            Some(b',') => self.at += 1,
                            Some(b'}') => {
                                self.at += 1;
                                return Json::Obj(m);
                            }
                            _ => self.fail("',' or '}' expected"),
                        }
                    }
                }
                Some(b'[') => {
                    self.at += 1;
                    let mut a = Vec::new();
                    self.ws();
                    if self.s.get(self.at) == Some(&b']') {
                        self.at += 1;
                        return Json::Arr(a);
                    }
                    loop {
                        a.push(self.value());
                        self.ws();
                        match self.s.get(self.at) {
                            Some(b',') => self.at += 1,
                            Some(b']') => {
                                self.at += 1;
                                return Json::Arr(a);
                            }
                            _ => self.fail("',' or ']' expected"),
                        }
                    }
                }
                Some(b'"') => Json::Str(self.string()),
                Some(b't') => self.word("true", Json::Bool(true)),
                Some(b'f') => self.word("false", Json::Bool(false)),
                Some(b'n') => self.word("null", Json::Null),
                Some(b'-' | b'0'..=b'9') => {
                    let start = self.at;
                    while self
                        .s
                        .get(self.at)
                        .is_some_and(|b| b.is_ascii_digit() || b"+-.eE".contains(b))
                    {
                        self.at += 1;
                    }
                    Json::Num(String::from_utf8_lossy(&self.s[start..self.at]).into_owned())
                }
                _ => self.fail("a value expected"),
            }
        }

        fn word(&mut self, w: &str, v: Json) -> Json {
            if !self.s[self.at..].starts_with(w.as_bytes()) {
                self.fail(&format!("{w} expected"));
            }
            self.at += w.len();
            v
        }

        fn hex4(&mut self) -> u32 {
            let h = self.s.get(self.at..self.at + 4).unwrap_or_else(|| self.fail("\\u"));
            self.at += 4;
            u32::from_str_radix(std::str::from_utf8(h).unwrap_or(""), 16).unwrap_or_else(|_| self.fail("\\u"))
        }

        fn string(&mut self) -> String {
            self.eat(b'"');
            let mut out: Vec<u8> = Vec::new();
            loop {
                let Some(&b) = self.s.get(self.at) else { self.fail("unterminated string") };
                self.at += 1;
                match b {
                    b'"' => break,
                    b'\\' => {
                        let e = self.s.get(self.at).copied().unwrap_or(0);
                        self.at += 1;
                        let c = match e {
                            b'n' => '\n',
                            b't' => '\t',
                            b'r' => '\r',
                            b'b' => '\u{8}',
                            b'f' => '\u{c}',
                            b'"' | b'\\' | b'/' => e as char,
                            b'u' => {
                                let mut u = self.hex4();
                                if (0xd800..0xdc00).contains(&u) && self.s[self.at..].starts_with(b"\\u") {
                                    self.at += 2;
                                    let lo = self.hex4();
                                    u = 0x10000 + ((u - 0xd800) << 10) + (lo - 0xdc00);
                                }
                                char::from_u32(u).unwrap_or('\u{fffd}')
                            }
                            _ => self.fail("bad escape"),
                        };
                        out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                    }
                    _ => out.push(b),
                }
            }
            String::from_utf8(out).unwrap_or_else(|_| self.fail("not UTF-8"))
        }
    }
}

use json::Json;

/// The repository's `tools/<family>`.
fn tools(family: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools").join(family)
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn load(p: &Path) -> Json {
    json::parse(&read(p), &p.display().to_string())
}

/// `name` (under `src/`) in `lang`: its overlay's, else the English.
fn source(family: &str, lang: Lang, name: &str) -> PathBuf {
    let own = tools(family).join(lang.code()).join("src").join(name);
    if lang != Lang::En && own.exists() {
        own
    } else {
        tools(family).join("src").join(name)
    }
}

/// String `id` of a family's sources in `lang` (its overlay's, else the
/// English).
#[must_use]
pub fn string(family: &str, lang: Lang, id: u32) -> Option<String> {
    let key = id.to_string();
    let own = tools(family).join(lang.code()).join("src/strings.json");
    if lang != Lang::En
        && own.exists()
        && let Some(s) = load(&own).get(&key)
    {
        return s.str().map(str::to_owned);
    }
    load(&tools(family).join("src/strings.json")).get(&key)?.str().map(str::to_owned)
}

/// The text of control `item` of dialog `dialog` in a family's sources,
/// in `lang`.
#[must_use]
pub fn dialog_text(family: &str, lang: Lang, dialog: u32, item: u32) -> Option<String> {
    let d = load(&source(family, lang, &format!("dialogs/{dialog}.json")));
    d.get("items")?
        .arr()
        .iter()
        .find(|i| i.get("id") == Some(&Json::Num(item.to_string())))?
        .get("text")?
        .str()
        .map(str::to_owned)
}

/// The placeholders of a text: printf's (`%s`, `%d`, `%ld`, `%5.2f`,
/// `%%`), FormatMessage's (`%1`) and the port's `{}`, as a multiset.
fn placeholders(s: &str) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let mut j = i + 1;
            while j < b.len() && b"-+#0".contains(&b[j]) {
                j += 1;
            }
            while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'.') {
                j += 1;
            }
            while j < b.len() && (b[j] == b'l' || b[j] == b'h') {
                j += 1;
            }
            // FormatMessage's digits end where the digits do (`%1.`)
            let digits = i + 1 + b[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
            if j < b.len() && (b"sdiuxXcfeg%".contains(&b[j])) {
                *out.entry(s[i..=j].to_owned()).or_default() += 1;
                i = j + 1;
                continue;
            } else if digits > i + 1 {
                *out.entry(s[i..digits].to_owned()).or_default() += 1;
                i = digits;
                continue;
            }
        } else if b[i..].starts_with(b"{}") {
            *out.entry("{}".to_owned()).or_default() += 1;
            i += 2;
            continue;
        }
        i += 1;
    }
    out
}

fn mnemonics(s: &str) -> usize {
    s.replace("&&", "").matches('&').count()
}

/// The mnemonic letter of `s`, lower case.
fn mnemonic(s: &str) -> Option<char> {
    let s = s.replace("&&", "");
    let i = s.find('&')?;
    s[i + 1..].chars().next().map(|c| c.to_lowercase().next().unwrap_or(c))
}

/// What's wrong with the texts, one line each.
#[derive(Default)]
struct Problems(Vec<String>);

impl Problems {
    fn add(&mut self, s: String) {
        self.0.push(s);
    }

    /// A translation `t` of `en`, at `at`.
    fn text(&mut self, at: &str, en: &str, t: &str) {
        if t.trim().is_empty() && !en.trim().is_empty() {
            self.add(format!("{at}: empty"));
        }
        if placeholders(en) != placeholders(t) {
            self.add(format!("{at}: placeholders {:?} -> {:?}", placeholders(en), placeholders(t)));
        }
        if mnemonics(en) != mnemonics(t) {
            self.add(format!("{at}: & mnemonics {en:?} -> {t:?}"));
        }
        if !formats::cp1252::holds(t) {
            self.add(format!("{at}: not Windows-1252: {t:?}"));
        }
    }

    /// A translation `t` of prose `en` (a text, a label), where `&` is
    /// just a character.
    fn prose(&mut self, at: &str, en: &str, t: &str) {
        if t.trim().is_empty() && !en.trim().is_empty() {
            self.add(format!("{at}: empty"));
        }
        if !formats::cp1252::holds(t) {
            self.add(format!("{at}: not Windows-1252: {t:?}"));
        }
    }

    /// No two of `ts` share a mnemonic letter unless two of `ens` do.
    fn letters(&mut self, at: &str, ens: &[&str], ts: &[&str]) {
        let dups = |ss: &[&str]| {
            let mut seen = BTreeMap::<char, usize>::new();
            for m in ss.iter().filter_map(|s| mnemonic(s)) {
                *seen.entry(m).or_default() += 1;
            }
            seen.into_iter().filter(|&(_, n)| n > 1).map(|(c, _)| c).collect::<Vec<_>>()
        };
        let (e, t) = (dups(ens), dups(ts));
        if e.is_empty() && !t.is_empty() {
            self.add(format!("{at}: more than one & on {t:?}"));
        }
    }

    fn check(self, what: &str) {
        assert!(self.0.is_empty(), "{what}:\n{}", self.0.join("\n"));
    }
}

/// Whether an item of a dialog's is code, not words: no text, a picture's
/// name (`Pic1004`) or an edit field's input filter.
fn is_code(item: &Json) -> bool {
    let Some(t) = item.get("text").and_then(Json::str) else { return true };
    let pic = t.strip_prefix("Pic").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    pic || item.get("class").and_then(Json::str) == Some("edit")
}

fn style(item: &Json) -> u32 {
    item.get("style")
        .and_then(Json::str)
        .and_then(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok())
        .unwrap_or(0)
}

fn dialogs(p: &mut Problems, family: &str, lang: Lang) {
    let base = tools(family).join("src/dialogs");
    let over = tools(family).join(lang.code()).join("src/dialogs");
    let w = format!("{family}/{}", lang.code());
    for f in files(&base, "json") {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        let g = over.join(&name);
        if !g.exists() {
            p.add(format!("{w}/dialogs/{name}: missing"));
            continue;
        }
        let (a, b) = (load(&f), load(&g));
        let at = format!("{w}/dialogs/{name}");
        let keys = |j: &Json| j.obj().iter().map(|(k, _)| k.clone()).collect::<Vec<_>>();
        if keys(&a) != keys(&b) {
            p.add(format!("{at}: not the English's fields"));
        }
        for (k, v) in a.obj() {
            if k != "title" && k != "items" && b.get(k) != Some(v) {
                p.add(format!("{at}: {k} differs"));
            }
        }
        if let (Some(x), Some(y)) = (a.get("title").and_then(Json::str), b.get("title").and_then(Json::str)) {
            p.text(&format!("{at}/title"), x, y);
        } else if a.get("title") != b.get("title") {
            p.add(format!("{at}: title"));
        }
        let (ia, ib) = (a.get("items").map_or(&[][..], Json::arr), b.get("items").map_or(&[][..], Json::arr));
        if ia.len() != ib.len() {
            p.add(format!("{at}: {} controls, the English {}", ib.len(), ia.len()));
            continue;
        }
        let (mut ens, mut ts) = (Vec::new(), Vec::new());
        for (x, y) in ia.iter().zip(ib) {
            let id = match x.get("id") {
                Some(Json::Num(n)) => n.clone(),
                other => format!("{other:?}"),
            };
            let at = format!("{at}/{id}");
            if keys(x) != keys(y) {
                p.add(format!("{at}: not the English's fields"));
            }
            for (k, v) in x.obj() {
                if k != "text" && y.get(k) != Some(v) {
                    p.add(format!("{at}: {k} differs"));
                }
            }
            if is_code(x) {
                if x.get("text") != y.get("text") {
                    p.add(format!("{at}: code changed: {:?} -> {:?}", x.get("text"), y.get("text")));
                }
                continue;
            }
            let (Some(xt), Some(yt)) = (x.get("text").and_then(Json::str), y.get("text").and_then(Json::str)) else {
                p.add(format!("{at}: no text"));
                continue;
            };
            p.text(&at, xt, yt);
            // A radio button's group: its caption's last character.
            let radio = x.get("class").and_then(Json::str) == Some("button") && matches!(style(x) & 0xf, 4 | 9);
            if radio && xt.ends_with(|c: char| c.is_ascii_digit()) && xt.chars().last() != yt.chars().last() {
                p.add(format!("{at}: the radio group's digit: {xt:?} -> {yt:?}"));
            }
            ens.push(xt);
            ts.push(yt);
        }
        p.letters(&at, &ens, &ts);
    }
    unexpected(p, &base, &over, &w);
}

/// The files with extension `ext` under `dir`, sorted, at any depth.
fn files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(files(&p, ext));
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case(ext)) {
            out.push(p);
        }
    }
    out.sort();
    out
}

/// Files of the overlay's that the English hasn't.
fn unexpected(p: &mut Problems, base: &Path, over: &Path, w: &str) {
    for g in files(over, "json").into_iter().chain(files(over, "txt")) {
        let rel = g.strip_prefix(over).unwrap();
        if !base.join(rel).exists() {
            p.add(format!("{w}: {} has no English", rel.display()));
        }
    }
}

fn menus(p: &mut Problems, at: &str, x: &Json, y: &Json) {
    match (x, y) {
        (Json::Obj(_), Json::Obj(_)) => {}
        _ => {
            if x != y {
                p.add(format!("{at}: {x:?} -> {y:?}"));
            }
            return;
        }
    }
    for (k, v) in x.obj() {
        if !matches!(k.as_str(), "text" | "popup" | "items") && y.get(k) != Some(v) {
            p.add(format!("{at}: {k} differs"));
        }
    }
    for k in ["text", "popup"] {
        let Some(e) = x.get(k).and_then(Json::str) else { continue };
        let t = y.get(k).and_then(Json::str).unwrap_or_default();
        if !e.trim().is_empty() {
            p.text(at, e, t);
        } else if e != t {
            p.add(format!("{at}: {e:?} -> {t:?}"));
        }
        // The shortcut after a tab is the code's.
        if let Some((_, key)) = e.split_once('\t')
            && t.split_once('\t').map(|(_, k)| k) != Some(key)
        {
            p.add(format!("{at}: the shortcut {key:?} -> {t:?}"));
        }
    }
    if let Some(xi) = x.get("items") {
        let yi = y.get("items").map_or(&[][..], Json::arr);
        if xi.arr().len() != yi.len() {
            p.add(format!("{at}: {} items, the English {}", yi.len(), xi.arr().len()));
            return;
        }
        let label = |j: &Json| j.get("text").or_else(|| j.get("popup")).and_then(Json::str).unwrap_or_default().to_owned();
        let ens: Vec<String> = xi.arr().iter().map(label).collect();
        let ts: Vec<String> = yi.iter().map(label).collect();
        p.letters(
            at,
            &ens.iter().map(String::as_str).collect::<Vec<_>>(),
            &ts.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        for (n, (a, b)) in xi.arr().iter().zip(yi).enumerate() {
            menus(p, &format!("{at}/{n}"), a, b);
        }
    }
}

/// The status bar's indicators (EXT, CAP, NUM, SCRL, OVR, REC), which
/// stay English in every language (as Windows has them).
const ENGLISH_STRINGS: [&str; 6] = ["59136", "59137", "59138", "59139", "59140", "59141"];

fn family(p: &mut Problems, family: &str, lang: Lang) {
    let base = tools(family).join("src");
    let over = tools(family).join(lang.code()).join("src");
    let w = format!("{family}/{}", lang.code());
    if !over.is_dir() {
        p.add(format!("{w}: no overlay"));
        return;
    }
    for name in ["strings.json", "combos.json", "menus.json"] {
        if !base.join(name).exists() {
            continue;
        }
        if !over.join(name).exists() {
            p.add(format!("{w}/{name}: missing"));
            continue;
        }
        let (a, b) = (load(&base.join(name)), load(&over.join(name)));
        let mut ka: Vec<&str> = a.obj().iter().map(|(k, _)| k.as_str()).collect();
        if name == "strings.json" {
            ka.retain(|k| !ENGLISH_STRINGS.contains(k));
        }
        let kb: Vec<&str> = b.obj().iter().map(|(k, _)| k.as_str()).collect();
        for k in &ka {
            if !kb.contains(k) {
                p.add(format!("{w}/{name}: no {k}"));
            }
        }
        for k in &kb {
            if !ka.contains(k) {
                p.add(format!("{w}/{name}: {k} isn't the English's"));
            }
        }
        for &k in &ka {
            let (Some(x), Some(y)) = (a.get(k), b.get(k)) else { continue };
            let at = format!("{w}/{name}/{k}");
            match name {
                "strings.json" => p.text(&at, x.str().unwrap_or_default(), y.str().unwrap_or_default()),
                "combos.json" => {
                    // [control id, choice] pairs, taken by their place.
                    let ids = |j: &Json| j.arr().iter().map(|c| c.arr().first().cloned()).collect::<Vec<_>>();
                    if ids(x) != ids(y) {
                        p.add(format!("{at}: not the English's choices"));
                        continue;
                    }
                    for (c, d) in x.arr().iter().zip(y.arr()) {
                        let s = |j: &Json| j.arr().get(1).and_then(Json::str).unwrap_or_default().to_owned();
                        p.text(&at, &s(c), &s(d));
                    }
                }
                _ => menus(p, &at, x, y),
            }
        }
    }
    dialogs(p, family, lang);
    for f in files(&base.join("texts"), "txt") {
        let rel = f.strip_prefix(base.join("texts")).unwrap();
        let g = over.join("texts").join(rel);
        let at = format!("{w}/texts/{}", rel.display());
        if !g.exists() {
            p.add(format!("{at}: missing"));
            continue;
        }
        p.prose(&at, &read(&f), &read(&g));
    }
}

/// The topics of a help file: each one's id (`{#id}`, else its title's
/// slug) and how many links it has.
fn topics(help: &str) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for line in help.lines() {
        if let Some(t) = line.strip_prefix("= ") {
            let id = match t.rsplit_once("{#") {
                Some((_, id)) => id.trim_end().trim_end_matches('}').to_owned(),
                None => t.to_lowercase().split_whitespace().collect::<Vec<_>>().join("-"),
            };
            out.push((id, 0));
        } else if let Some(last) = out.last_mut() {
            last.1 += line.matches("](#").count();
        }
    }
    out
}

fn opendata_files(p: &mut Problems, lang: Lang) {
    let root = tools("opendata");
    let w = format!("opendata/{}", lang.code());
    let help = root.join(lang.code()).join("help/HELP.TXT");
    if help.exists() {
        let (en, t) = (read(&root.join("help/HELP.TXT")), read(&help));
        if let Err(e) = formats::helptext::parse(&t) {
            p.add(format!("{w}/help: {e:?}"));
        }
        if topics(&en) != topics(&t) {
            p.add(format!("{w}/help: not the English's topics (ids, in order) and links"));
        }
        if !formats::cp1252::holds(&t) {
            p.add(format!("{w}/help: not Windows-1252"));
        }
    } else {
        p.add(format!("{w}/help/HELP.TXT: missing"));
    }
    for d in ["puzzles", "samples"] {
        for f in files(&root.join(d), "txt") {
            let name = f.file_name().unwrap().to_string_lossy().into_owned();
            let g = root.join(lang.code()).join(d).join(&name);
            let at = format!("{w}/{d}/{name}");
            if !g.exists() {
                p.add(format!("{at}: missing"));
                continue;
            }
            let (a, b) = (read(&f), read(&g));
            let (la, lb): (Vec<&str>, Vec<&str>) = (a.split('\n').collect(), b.split('\n').collect());
            if la.len() != lb.len() {
                p.add(format!("{at}: {} lines, the English {}", lb.len(), la.len()));
                continue;
            }
            for (n, (x, y)) in la.iter().zip(&lb).enumerate() {
                if x == y || x.trim_start().starts_with('#') {
                    continue;
                }
                // Only a quoted text of a label, title or text line is words;
                // what's before the quote is the recipe's (its kind, part,
                // place), the same in every language.
                let head = |s: &str| s.split('"').next().unwrap_or_default().to_owned();
                let kind = x.split(' ').next().unwrap_or_default();
                if !matches!(kind, "label" | "title" | "text") || head(x) != head(y) {
                    p.add(format!("{at}:{}: not words: {x:?} -> {y:?}", n + 1));
                }
                p.prose(&format!("{at}:{}", n + 1), x, y);
            }
        }
    }
}

/// The families of texts a language has: the game's (OpenWDATA) and the
/// port's own parts'.
const FAMILIES: [&str; 3] = ["opendata", "openparts", "opennet"];

#[test]
fn every_language_has_every_text() {
    for lang in Lang::ALL.into_iter().filter(|&l| l != Lang::En) {
        let mut p = Problems::default();
        for f in FAMILIES {
            family(&mut p, f, lang);
        }
        opendata_files(&mut p, lang);
        p.check(&format!("{lang:?}"));
    }
}

/// The checks catch what they're for.
#[test]
fn the_checks_find_faults() {
    let mut p = Problems::default();
    p.text("a", "%d of %s", "%s");
    p.text("b", "&Open", "Öffnen");
    p.text("c", "Open", "");
    p.text("d", "x", "\u{3b1}");
    p.text("e", "{} parts", "Teile");
    p.letters("f", &["&Open", "&Save"], &["&Öffnen", "&öffnen"]);
    assert_eq!(p.0.len(), 6, "{:?}", p.0);
    let mut q = Problems::default();
    q.text("ok", "%ld %%: &Name %1", "&Name %1: %ld %%");
    q.text("ok", "while reading %1.", "när %1 lästes.");
    q.letters("ok", &["&a", "&a"], &["&b", "&b"]);
    assert!(q.0.is_empty(), "{:?}", q.0);
    assert_eq!(topics("= A\nx [l](#b) [m](#c)\n= B {#b}\n"), [("a".to_owned(), 2), ("b".to_owned(), 0)]);
    let j = json::parse(r#"{"a": [1, -2.5e3, "xä\"\n"], "b": {"c": null, "d": true}}"#, "test");
    assert_eq!(j.get("a").unwrap().arr()[2], Json::Str("x\u{e4}\"\n".into()));
    assert_eq!(j.get("b").unwrap().get("d"), Some(&Json::Bool(true)));
}

/// Every character a language's texts use, from every source of it.
fn characters(lang: Lang) -> std::collections::BTreeSet<char> {
    let mut out = std::collections::BTreeSet::new();
    for f in FAMILIES {
        for ext in ["json", "txt", "TXT"] {
            for p in files(&tools(f).join(lang.code()), ext) {
                out.extend(read(&p).chars());
            }
        }
    }
    out.extend(read(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("src/lang/{}.rs", lang.code()))).chars());
    out
}

/// Every font the port brings draws every letter of Windows-1252 (what
/// any language of the port's can write in: its upper half, the letters
/// and punctuation above it but the little-used `ƒ`), and every
/// character each language's texts use: none falls back to the font's
/// default character, and each has ink but the spaces.
#[test]
fn every_font_draws_every_language() {
    let mut need: std::collections::BTreeSet<char> = formats::cp1252::decode(&(0xa0..=0xffu8).collect::<Vec<_>>())
        .chars()
        .chain("ŠŒŽšœžŸ‚„…–—‘’“”•€".chars())
        .collect();
    for lang in Lang::ALL {
        need.extend(characters(lang).into_iter().filter(|c| !c.is_control()));
    }
    let fonts = crate::assets::bundled_fonts();
    assert!(fonts.len() >= 6);
    let mut faults = Vec::new();
    for c in need {
        let bytes = formats::cp1252::encode(&c.to_string());
        assert!(formats::cp1252::holds(&c.to_string()), "{c:?} isn't Windows-1252");
        let b = bytes[0];
        for f in &fonts {
            let at = format!("{c:?} in {} {}", f.face, f.height);
            let i = b.checked_sub(f.first).map(usize::from);
            let Some(g) = i.and_then(|i| f.glyphs.get(i)) else {
                faults.push(format!("{at}: not in the font"));
                continue;
            };
            if matches!(b, b' ' | 0xa0 | 0xad) {
                continue;
            }
            if !g.bits.iter().any(|&x| x) {
                faults.push(format!("{at}: no ink"));
            } else if b != f.default_char && Some(g) == f.glyph(f.default_char) {
                faults.push(format!("{at}: the default character"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The glyphs of the pixel font `name` (a `NAME = { "X": [rows], ... }`
/// in a picture sheet of `tools/opengfx/sheets`): each letter's rows,
/// all one width.
fn pixel_font(sheet: &str, name: &str) -> BTreeMap<char, Vec<String>> {
    let p = tools("opengfx").join("sheets").join(sheet);
    let src = read(&p);
    let start = format!("\n{name} = {{\n");
    let body = src.split_once(&start).unwrap_or_else(|| panic!("{}: no {name}", p.display())).1;
    let body = body.split_once("\n}").expect("the font's end").0;
    let mut out = BTreeMap::new();
    for line in body.lines().map(str::trim).filter(|l| l.starts_with('"')) {
        let (key, rows) = line[1..].split_once("\": [").unwrap_or_else(|| panic!("{name}: {line}"));
        let mut k = key.chars();
        let (Some(c), None) = (k.next(), k.next()) else { panic!("{name}: {key:?} isn't one letter") };
        let rows: Vec<String> = rows.split('"').skip(1).step_by(2).map(str::to_owned).collect();
        assert!(!rows.is_empty() && rows.iter().all(|r| r.len() == rows[0].len()), "{name} {c:?}: ragged rows");
        out.insert(c, rows);
    }
    out
}

/// Every picture word drawn in a pixel font (the knots' arrows' IN/OUT,
/// the switches' and the clock's ON/OFF and AM/PM, the coin's
/// HEADS/TAILS) has every letter in that font, in every language with
/// words (`tools/opengfx/words/*.json`, registered or not) and English;
/// else its pictures can't be drawn (`tools/opendata/README.md`,
/// "Adding a language", step 5).
#[test]
fn every_picture_word_has_its_pixel_letters() {
    let tiny = pixel_font("chrome.py", "TINY_FONT");
    let bold = pixel_font("_numbers_kit.py", "GLYPHS");
    let coin = pixel_font("_science_kit.py", "_G");
    let uses = [
        ("IN", &tiny),
        ("OUT", &tiny),
        ("ON", &bold),
        ("OFF", &bold),
        ("AM", &bold),
        ("PM", &bold),
        ("HEADS", &coin),
        ("TAILS", &coin),
    ];
    let mut words: Vec<(String, Json)> = vec![("English".into(), Json::Obj(Vec::new()))];
    for f in files(&tools("opengfx").join("words"), "json") {
        words.push((f.display().to_string(), load(&f)));
    }
    assert!(words.len() >= 4, "the words of sv, fr and de");
    for (what, w) in &words {
        for (key, font) in &uses {
            let word = w.get(key).and_then(Json::str).unwrap_or(*key);
            for c in word.chars() {
                assert!(font.contains_key(&c), "{what}: {key} {word:?}: no {c:?} in its pixel font");
            }
        }
    }
}
