//! Language of the messages the backend creates itself (errors, notices).
//! Everything else is translated in src/lib/i18n.svelte.ts.

use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

use crate::settings::Language;

static GERMAN: AtomicBool = AtomicBool::new(false);

/// Call on startup and whenever the language setting changes.
pub fn set(language: Language) {
    // SAFETY: takes no arguments and only returns the language id
    let system = unsafe { GetUserDefaultUILanguage() };
    GERMAN.store(resolve(language, system), Ordering::Relaxed);
}

pub fn is_german() -> bool {
    GERMAN.load(Ordering::Relaxed)
}

/// Like the UI: German on a German Windows, English everywhere else
fn resolve(language: Language, system: u16) -> bool {
    const LANG_GERMAN: u16 = 0x07;
    match language {
        Language::De => true,
        Language::En => false,
        // The lower 10 bits are the primary language, the rest is the region
        Language::System => system & 0x3ff == LANG_GERMAN,
    }
}

/// `tr!("German {x}", "English {x}")`: like `format!`, in the current language.
/// Both texts must use the same arguments.
macro_rules! tr {
    ($de:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::i18n::is_german() {
            format!($de $(, $arg)*)
        } else {
            format!($en $(, $arg)*)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_setting_and_windows() {
        let (de_de, de_at, en_us) = (0x0407, 0x0c07, 0x0409);
        assert!(resolve(Language::System, de_de));
        assert!(resolve(Language::System, de_at));
        assert!(!resolve(Language::System, en_us));
        assert!(resolve(Language::De, en_us));
        assert!(!resolve(Language::En, de_de));
    }
}
