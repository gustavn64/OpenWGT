//! English (`en`): the language the code writes the port's words in, so
//! it has no table of its own.

/// English needs no table: [`super::tr`] gives the English as it is.
pub(super) fn words(_en: &str) -> Option<&'static str> {
    None
}
