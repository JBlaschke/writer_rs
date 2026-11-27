//! The syntax highlighting the formats share (design.md §0.4, T113): the
//! language names every emitter maps a code block's language through, and
//! writer's syntax theme.
//!
//! The theme is `typst/writer-doc/writer.tmTheme`, InspiredGitHub unmodified
//! with its MIT notice. The PDF reads it from the `@writer/doc` package; HTML
//! and Word load it here. `[design.code] theme` names the theme the design
//! selects: layer 0's `"InspiredGitHub"` is that file, `"none"` turns the
//! syntax colours off, and any other name is one of two-face's embedded
//! themes, matched exactly as an HTML theme's `code_theme` is. A theme the
//! design selects is normalised in memory for HTML ([`normalise`]), so that
//! plain code takes `colors.text` on `colors.code_bg` in every format, as
//! Typst draws the file (C17): a token whose full style has the theme's own
//! foreground is in the code's own colour. Word compares each token's full
//! style itself (`docx::code`).

use std::sync::LazyLock;

use syntect::highlighting::{Color, Theme, ThemeSet};
use two_face::theme::EmbeddedLazyThemeSet;

/// Where writer's syntax theme is among the embedded assets
/// ([`crate::vendor`]); the package serves the same file to the PDF.
pub const THEME_PATH: &str = "typst/writer-doc/writer.tmTheme";

/// The name that selects writer's syntax theme: layer 0's
/// `[design.code] theme`, and the built-in `code_theme` of the same name.
pub const THEME_NAME: &str = "InspiredGitHub";

/// The `[design.code] theme` that turns the syntax colours off.
pub const NO_THEME: &str = "none";

static WRITER_THEME: LazyLock<Theme> = LazyLock::new(|| {
    let text = crate::vendor::get_str(THEME_PATH)
        .expect("writer.tmTheme is an embedded asset");
    ThemeSet::load_from_reader(&mut std::io::Cursor::new(text))
        .expect("writer.tmTheme is a valid theme")
});

static THEMES: LazyLock<EmbeddedLazyThemeSet> =
    LazyLock::new(two_face::theme::extra);

/// The language a code block's language token names, after writer's aliases
/// (`console` and `shell` are Bash, and so on). HTML, Word, LaTeX and the
/// Typst source share it; tokens without an alias are returned unchanged.
pub fn alias(lang: &str) -> &str {
    match lang {
        "console" | "shell" => "bash",
        "jsx" => "js",
        "fortran" => "f90",
        "ipynb" => "json",
        other => other,
    }
}

/// Whether a language token asks for plain, unhighlighted code in HTML, Word
/// and LaTeX. The Typst source keeps these names as written.
pub fn is_plain(lang: &str) -> bool {
    matches!(
        lang,
        "text" | "plain" | "txt" | "none" | "output" | "ps1" | "powershell"
    )
}

/// A built-in code theme by its exact, case-sensitive name:
/// [`THEME_NAME`] is writer's theme file, as written; any other name is
/// two-face's embedded theme of that name. The terminal themes `ansi`,
/// `base16` and `base16-256` are unsuitable for documents.
pub fn builtin_theme(name: &str) -> Option<&'static Theme> {
    if name == THEME_NAME {
        return Some(&WRITER_THEME);
    }
    if is_terminal_theme(name) {
        return None;
    }
    EmbeddedLazyThemeSet::theme_names()
        .iter()
        .find(|theme| theme.as_name() == name)
        .map(|name| THEMES.get(*name))
}

/// The names [`builtin_theme`] accepts, for hints.
pub fn builtin_theme_names() -> impl Iterator<Item = &'static str> {
    EmbeddedLazyThemeSet::theme_names()
        .iter()
        .map(|name| name.as_name())
        .filter(|name| !is_terminal_theme(name))
}

/// Whether `name` is one of two-face's terminal themes, whose colours are
/// ANSI palette indices.
pub fn is_terminal_theme(name: &str) -> bool {
    matches!(name, "ansi" | "base16" | "base16-256")
}

/// A theme as HTML applies it ([`normalise`]): without the theme's own
/// colours, and the foreground it took.
#[derive(Debug, Clone, PartialEq)]
pub struct Normalised {
    /// The theme without its own foreground and background.
    pub theme: Theme,
    /// The theme's own foreground. A scope rule of this colour gives its
    /// token the code's own colour (`colors.text`), as Typst draws a token
    /// whose full style has the theme's foreground.
    pub own: Option<Color>,
}

/// The theme a design's `[design.code] theme` selects, normalised; `None`
/// for [`NO_THEME`] or a name [`builtin_theme`] does not know (the design's
/// validation rejects those).
pub fn design_theme(name: &str) -> Option<Normalised> {
    builtin_theme(name).map(normalise)
}

/// writer's theme as HTML applies it: [`design_theme`] of [`THEME_NAME`].
pub fn writer_theme() -> &'static Normalised {
    static NORMALISED: LazyLock<Normalised> =
        LazyLock::new(|| normalise(&WRITER_THEME));
    &NORMALISED
}

/// A copy of `theme` without its own foreground and background, and
/// without every scope's background equal to that background (C17), so
/// that no token paints the theme's page colour over `colors.code_bg`
/// (Typst ignores token backgrounds). A scope's foreground equal to the
/// theme's stays: it is [`Normalised::own`], which HTML writes as the
/// code's own colour. Dropping it would let a more general scope's colour
/// show through a more specific rule, where Typst and Word resolve the
/// full style first and leave the token in the code's own colour.
pub fn normalise(theme: &Theme) -> Normalised {
    let mut theme = theme.clone();
    let own = theme.settings.foreground.take();
    let background = theme.settings.background.take();
    for item in &mut theme.scopes {
        if background.is_some() && item.style.background == background {
            item.style.background = None;
        }
    }
    Normalised { theme, own }
}

/// Checks a `[design.code] theme` value: [`NO_THEME`] or a name
/// [`builtin_theme`] knows.
pub(crate) fn check_design_theme(name: &str) -> Result<(), String> {
    if name == NO_THEME || builtin_theme(name).is_some() {
        return Ok(());
    }
    if is_terminal_theme(name) {
        return Err(format!(
            "'{name}' is a terminal-only theme; its colours are ANSI palette indices"
        ));
    }
    let hint = crate::theme::closest_name(name, builtin_theme_names())
        .map(|name| format!("; did you mean '{name}'?"))
        .unwrap_or_default();
    Err(format!(
        "unknown code theme '{name}' (\"{NO_THEME}\" or a built-in theme name){hint}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_theme_file_is_two_faces_inspired_github() {
        let two_face =
            THEMES.get(two_face::theme::EmbeddedThemeName::InspiredGithub);
        assert_eq!(*builtin_theme(THEME_NAME).unwrap(), *two_face);
    }

    #[test]
    fn normalising_drops_the_page_colours_and_keeps_the_scopes() {
        let file = builtin_theme(THEME_NAME).unwrap();
        let normalised = writer_theme();
        let theme = &normalised.theme;
        assert!(theme.settings.foreground.is_none());
        assert!(theme.settings.background.is_none());
        let fg = file.settings.foreground;
        let bg = file.settings.background;
        assert_eq!(normalised.own, fg);
        // The scope rules of the theme's own colour stay, for HTML to give
        // them the code's own colour.
        let plain = theme
            .scopes
            .iter()
            .filter(|item| item.style.foreground == fg)
            .count();
        assert_eq!(plain, 34);
        assert_eq!(theme.scopes.len(), file.scopes.len());
        assert!(theme.scopes.iter().all(|item| item.style.background != bg));
        // Other colours stay: invalid's bold red on its grey, for one.
        let grey = Some(Color { r: 0xF5, g: 0xF5, b: 0xF5, a: 0xFF });
        assert!(theme.scopes.iter().any(|item| item.style.background == grey));
        assert_eq!(design_theme(THEME_NAME).as_ref(), Some(normalised));
    }

    #[test]
    fn aliases_and_plain_languages() {
        for (token, name) in [
            ("console", "bash"),
            ("shell", "bash"),
            ("jsx", "js"),
            ("fortran", "f90"),
            ("ipynb", "json"),
            ("python", "python"),
            ("Console", "Console"),
        ] {
            assert_eq!(alias(token), name);
        }
        assert!(is_plain("text") && is_plain("powershell"));
        assert!(!is_plain("python"));
    }

    #[test]
    fn design_theme_names() {
        assert!(check_design_theme(THEME_NAME).is_ok());
        assert!(check_design_theme(NO_THEME).is_ok());
        assert!(check_design_theme("Nord").is_ok());
        assert!(design_theme(NO_THEME).is_none());
        let unknown = check_design_theme("InspiredGithub").unwrap_err();
        assert!(
            unknown.contains("did you mean 'InspiredGitHub'?"),
            "{unknown}"
        );
        let terminal = check_design_theme("base16").unwrap_err();
        assert!(terminal.contains("terminal-only"), "{terminal}");
    }
}
