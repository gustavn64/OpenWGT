//! The language of the port's own words: what the original took from
//! Windows (message boxes' buttons, the common file dialogs, `WinHelp`) or
//! what the port adds (its Settings window, links, downloads). The
//! game's own texts come from its resources, the CD's or OpenWDATA's, in
//! their language; these follow it ([`set`], from the CD's resources'
//! language or the pack chosen).
//!
//! [`tr`] takes the English text, as written in the code, and gives it in
//! the current language; a text it has no translation for stays English.
//!
//! Each language's words are a file of their own here, `<code>.rs`
//! (`fn words`, Swedish's keys in Swedish's order); what the port knows of
//! the language is its line in the list below (`tools/opendata/README.md`,
//! "Adding a language").

use std::sync::atomic::{AtomicU8, Ordering};

/// What the port knows of a language.
pub struct Info {
    /// Its code: ISO 639-1 where there is one (`sv`), else ISO 639-3
    /// (`non`, Old Norse).
    pub code: &'static str,
    /// Other codes that mean it, as a locale or `--lang` says them
    /// (Bokmål's: `no`, and `nn`, Nynorsk, which has no pack of its own).
    pub aliases: &'static [&'static str],
    /// Its name in itself, for a list to choose from.
    pub name: &'static str,
    /// Its Windows primary `LANGID` (the low 10 bits), if Windows has one.
    pub langid: Option<u16>,
    /// MFC's word for Cancel (string `0xf221`), for a language a CD of the
    /// game came out in: how its CD, and its pack, say their language.
    /// Other packs say it by [`LANG_STRING`] (Bokmål's Cancel is Swedish's).
    pub cancel: Option<&'static str>,
    /// Whether a list offers it as experimental (a historical language).
    pub experimental: bool,
    /// How its texts write a number: the thousands separator, then the
    /// decimal one (`8 848`, `1,83`: a space and a comma, the default).
    /// A no-break space U+00A0 always counts as a thousands separator.
    pub numbers: (char, char),
    /// The port's own words in it, from the English (`lang/<code>.rs`).
    pub words: fn(&str) -> Option<&'static str>,
}

/// An [`Info`]'s fields a language's line doesn't give.
const BLANK: Info = Info {
    code: "",
    aliases: &[],
    name: "",
    langid: None,
    cancel: None,
    experimental: false,
    numbers: (' ', ','),
    words: |_| None,
};

/// The string a data pack names its language in (its code), in every
/// pack but the English, Swedish and French, which say it by their word
/// for Cancel; `tools/opendata/build.py` writes it.
pub const LANG_STRING: u32 = 0x7f00;

/// The languages, each `Variant => file { Info's fields }` (its words in
/// `lang/<file>.rs`), in the order a list offers them, English (the
/// default) first. The order is also the index the current language is
/// kept by ([`set`]); the Settings file keeps the code. Each language's
/// line has an empty line round it, so that languages added side by side
/// don't touch each other's lines.
macro_rules! languages {
    ($($v:ident => $m:ident { $($f:ident: $val:expr),* $(,)? },)*) => {
        $(mod $m;)*

        /// A language the port speaks.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        pub enum Lang {
            #[default]
            $($v,)*
        }

        impl Lang {
            /// Every language, in the order a list offers them.
            pub const ALL: [Lang; [$(stringify!($v),)*].len()] = [$(Lang::$v,)*];

            /// What the port knows of it.
            #[must_use]
            pub fn info(self) -> &'static Info {
                match self {
                    $(Lang::$v => {
                        const INFO: Info = Info { $($f: $val,)* words: $m::words, ..BLANK };
                        &INFO
                    })*
                }
            }
        }
    };
}

languages! {
    En => en { code: "en", name: "English", langid: Some(0x09), cancel: Some("Cancel"), numbers: (',', '.') },
    Sv => sv { code: "sv", name: "svenska", langid: Some(0x1d), cancel: Some("Avbryt") },
    Fr => fr { code: "fr", name: "français", langid: Some(0x0c), cancel: Some("Annuler") },

    De => de { code: "de", name: "Deutsch", langid: Some(0x07), numbers: ('\u{a0}', ',') },

    // Is => is { code: "is", name: "íslenska", langid: Some(0x0f), numbers: ('.', ',') },

    // Da => da { code: "da", name: "dansk", langid: Some(0x06), numbers: ('.', ',') },

    // Nb => nb { code: "nb", aliases: &["no", "nn"], name: "norsk bokmål", langid: Some(0x14) },

    // Nl => nl { code: "nl", name: "Nederlands", langid: Some(0x13), numbers: ('.', ',') },

    // Non => non { code: "non", name: "dönsk tunga", experimental: true },

    // Ang => ang { code: "ang", name: "Englisc", experimental: true },

    // Goh => goh { code: "goh", name: "diutisk", experimental: true },

    // Gmh => gmh { code: "gmh", name: "tiutsch", experimental: true },
}

impl Lang {
    /// Its code: `en`, `sv`, `fr`, `de`, ... (ISO 639-1; ISO 639-3 for a
    /// language with no two-letter code).
    #[must_use]
    pub fn code(self) -> &'static str {
        self.info().code
    }

    /// Its name in itself, for a list to choose from.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.info().name
    }

    /// How its texts write a number: (thousands separator, decimal
    /// separator).
    #[must_use]
    pub fn numbers(self) -> (char, char) {
        self.info().numbers
    }

    /// Whether a list should say it's experimental.
    #[must_use]
    pub fn experimental(self) -> bool {
        self.info().experimental
    }

    /// The language of a code or locale (`sv`, `sv-SE`, `sv_SE.UTF-8`,
    /// `nb-NO`, `no`, `non`, any case): its first subtag, whole, is the
    /// code or an alias of one; `None` for one the port doesn't speak.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Lang> {
        let primary = code.trim().split(['-', '_', '.', '@']).next()?.to_ascii_lowercase();
        Lang::ALL
            .into_iter()
            .find(|l| l.info().code == primary || l.info().aliases.contains(&primary.as_str()))
    }

    /// The language of a game's resources: their `LANGID` if they have one
    /// (the CDs' are language-neutral), else what their strings say
    /// ([`Lang::of_strings`]).
    #[must_use]
    pub fn of_resources(r: &formats::pe::Resources) -> Option<Lang> {
        r.language
            .map(Lang::from_langid)
            .or_else(|| Lang::of_strings(|id| r.string(id)))
    }

    /// The language of a string table, a CD's or a data pack's (`string`
    /// gives a string by its id): the pack's [`LANG_STRING`] if it has
    /// one, else MFC's word for Cancel (string `0xf221`: "Cancel",
    /// "Avbryt", "Annuler").
    pub fn of_strings(string: impl Fn(u32) -> Option<String>) -> Option<Lang> {
        string(LANG_STRING)
            .and_then(|c| Lang::from_code(&c))
            .or_else(|| Lang::of_cancel(&string(0xf221)?))
    }

    /// The language whose word for Cancel `word` is (MFC's string
    /// `0xf221`, a CD's or a data pack's).
    #[must_use]
    pub fn of_cancel(word: &str) -> Option<Lang> {
        let word = word.trim().to_lowercase();
        Lang::ALL
            .into_iter()
            .find(|l| l.info().cancel.is_some_and(|c| c.to_lowercase() == word))
    }

    /// The language of a Windows `LANGID` (its primary language, the low
    /// 10 bits: `0x1d` Swedish, `0x0c` French, `0x14` Norwegian);
    /// English for any other.
    #[must_use]
    pub fn from_langid(id: u16) -> Lang {
        Lang::ALL
            .into_iter()
            .find(|l| l.info().langid == Some(id & 0x3ff))
            .unwrap_or_default()
    }
}

#[cfg(not(test))]
static CURRENT: AtomicU8 = AtomicU8::new(0);

// In tests the language is each test's own (each runs on a thread of
// its own, starting in English), so that one switching it can't change
// another's words halfway.
#[cfg(test)]
thread_local! {
    static CURRENT: AtomicU8 = const { AtomicU8::new(0) };
}

fn store(n: u8) {
    #[cfg(not(test))]
    CURRENT.store(n, Ordering::Relaxed);
    #[cfg(test)]
    CURRENT.with(|c| c.store(n, Ordering::Relaxed));
}

fn load() -> u8 {
    #[cfg(not(test))]
    return CURRENT.load(Ordering::Relaxed);
    #[cfg(test)]
    CURRENT.with(|c| c.load(Ordering::Relaxed))
}

/// Makes `lang` the language of the port's own words from now on.
pub fn set(lang: Lang) {
    store(lang as u8);
}

/// The current language.
#[must_use]
pub fn current() -> Lang {
    Lang::ALL.get(usize::from(load())).copied().unwrap_or_default()
}

/// `en` in the current language.
#[must_use]
pub fn tr(en: &'static str) -> &'static str {
    (current().info().words)(en).unwrap_or(en)
}

/// `en` in the current language with each `{}` replaced by the next of
/// `args`.
#[must_use]
pub fn trf(en: &'static str, args: &[&str]) -> String {
    let mut out = String::new();
    let mut args = args.iter();
    let mut rest = tr(en);
    while let Some(i) = rest.find("{}") {
        out.push_str(&rest[..i]);
        out.push_str(args.next().copied().unwrap_or_default());
        rest = &rest[i + 2..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_and_words() {
        assert_eq!(Lang::from_code("sv-SE"), Some(Lang::Sv));
        assert_eq!(Lang::from_code("sv_SE.UTF-8"), Some(Lang::Sv));
        assert_eq!(Lang::from_code("EN"), Some(Lang::En));
        assert_eq!(Lang::from_code("fr-CA"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("de_AT.UTF-8"), Some(Lang::De));
        assert_eq!(Lang::from_code("xx"), None);
        assert_eq!(Lang::from_code(""), None);
        assert_eq!(Lang::from_langid(0x040c), Lang::Fr);
        assert_eq!(Lang::from_langid(0x041d), Lang::Sv);
        assert_eq!(Lang::from_langid(0x0407), Lang::De);
        assert_eq!(Lang::from_langid(0x0409), Lang::En);
        assert_eq!(Lang::from_langid(0x0411), Lang::En);
        assert_eq!(sv::words("Cancel"), Some("Avbryt"));
        assert_eq!(sv::words("no such words"), None);
        assert_eq!(fr::words("Cancel"), Some("Annuler"));
        set(Lang::De);
        assert_eq!(current(), Lang::De);
        assert_eq!(tr("Cancel"), "Abbrechen");
        set(Lang::En);
        assert_eq!(tr("Cancel"), "Cancel");
    }

    /// Every language's code, aliases, `LANGID` and word for Cancel lead
    /// back to it alone.
    #[test]
    fn every_language_is_told_apart() {
        for (i, l) in Lang::ALL.into_iter().enumerate() {
            let info = l.info();
            assert_eq!(Lang::ALL[l as usize], l);
            set(l);
            assert_eq!(current(), l);
            assert!(!info.name.is_empty() && formats::cp1252::holds(info.name), "{l:?}");
            assert!(
                (2..=3).contains(&info.code.len()) && info.code.bytes().all(|b| b.is_ascii_lowercase()),
                "{l:?}: an ISO 639-1 or 639-3 code"
            );
            assert_eq!(Lang::from_code(info.code), Some(l));
            assert_eq!(Lang::from_code(&info.code.to_uppercase()), Some(l));
            assert_eq!(Lang::from_code(&format!("{}-XX", info.code)), Some(l));
            assert_eq!(Lang::of_strings(|id| (id == LANG_STRING).then(|| info.code.to_owned())), Some(l));
            for a in info.aliases {
                assert_eq!(Lang::from_code(a), Some(l), "{a}");
            }
            if let Some(id) = info.langid {
                assert_eq!(Lang::from_langid(id | 0x0400), l);
            }
            // A three-letter code is no locale's prefix of a two-letter one
            // ("non" isn't "no").
            for m in &Lang::ALL[..i] {
                assert_ne!(m.info().code, info.code);
                assert!(!m.info().aliases.contains(&info.code) && !info.aliases.contains(&m.info().code));
            }
            if let Some(c) = info.cancel {
                assert_eq!(Lang::of_cancel(c), Some(l));
                assert_eq!(Lang::of_strings(|id| (id == 0xf221).then(|| c.to_owned())), Some(l));
            }
            assert!(info.experimental == (info.code.len() == 3) || l == Lang::En);
        }
        set(Lang::En);
    }
}

#[cfg(test)]
mod every_word {
    use super::*;

    /// The keys of `l`'s table of words, as written in its file.
    fn keys(l: Lang) -> Vec<String> {
        let path = format!("{}/src/lang/{}.rs", env!("CARGO_MANIFEST_DIR"), l.code());
        let src = std::fs::read_to_string(&path).unwrap();
        let body = &src[src.find("fn words(en: &str)").unwrap_or_else(|| panic!("{path}: no fn words"))..];
        let body = &body[..body.find("_ => return None").unwrap()];
        body.lines()
            .filter_map(|l| {
                l.trim()
                    .strip_prefix('"')
                    .and_then(|l| l.split_once("\" =>"))
                    .map(|(k, _)| k.replace("\\n", "\n").replace("\\t", "\t").replace("\\\"", "\""))
            })
            .collect()
    }

    /// Every language has every word Swedish has, in the same order, and
    /// no other, with the same `{}`, `&` mnemonics and line breaks, and
    /// each in Windows-1252.
    #[test]
    fn every_language_covers_the_same_words() {
        let sv_keys = keys(Lang::Sv);
        assert!(sv_keys.len() > 150);
        for l in Lang::ALL.into_iter().filter(|&l| l != Lang::En) {
            let keys = keys(l);
            for k in &sv_keys {
                assert!(keys.contains(k), "{l:?} has no {k:?}");
            }
            for k in &keys {
                assert!(sv_keys.contains(k), "{l:?} has {k:?}, which no other language has");
            }
            assert_eq!(keys, sv_keys, "{l:?}: the words in Swedish's order");
            for k in &sv_keys {
                let en: &'static str = Box::leak(k.clone().into_boxed_str());
                let t = (l.info().words)(en).unwrap_or_else(|| panic!("{l:?}: {en:?}"));
                assert!(!t.trim().is_empty(), "{l:?}: {en:?} is empty");
                for p in ["{}", "\n", "\t"] {
                    assert_eq!(t.matches(p).count(), en.matches(p).count(), "{l:?}: {p:?} in {en:?} -> {t:?}");
                }
                let amp = |s: &str| s.replace("&&", "").matches('&').count();
                assert_eq!(amp(t), amp(en), "{l:?}: & in {en:?} -> {t:?}");
                assert!(formats::cp1252::holds(t), "{l:?}: {t:?} isn't Windows-1252");
            }
        }
    }
}
