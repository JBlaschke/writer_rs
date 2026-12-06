//! Code in Word (T113, docx-output.md §4.6): the box a code line's paragraph
//! draws, the looks of the syntax token styles and the token runs.
//!
//! A code block is one paragraph per line (Source Code, or Cell Output for a
//! notebook output). Each line draws the box's sides in the box's colour,
//! the first line its top and the last its bottom, as direct borders, so no
//! block and its neighbour form one Word border group. Two adjacent
//! one-line boxes would have equal borders, which Word joins (ECMA-376
//! §17.3.1.24): adjacent boxes alternate how their top and bottom split
//! the padding between the border's space and its stroke ([`CodeBox::borders`]).
//! The token styles take the look of the scopes they stand for, from the
//! design's syntax theme; a run whose own scopes look different carries the
//! difference as direct formatting (C18).

use syntect::easy::ScopeRegionIterator;
use syntect::highlighting::{FontStyle, Highlighter, Style, Theme};
use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxReference};
use syntect::util::LinesWithEndings;

use std::sync::LazyLock;

use crate::design::{CONSTANTS, Color, Design, Pt, defaults};
use crate::html::highlight::SYNTAXES;

use super::design::{eighths, hex, mix, palette, twips};

/// Ordered scope prefixes mapped to pandoc's character-style vocabulary.
/// Innermost matching scopes take priority, then rows in this order.
pub const SCOPE_TOKENS: &[(&str, &str)] = &[
    ("comment.block.documentation", "DocumentationTok"),
    ("comment.line.documentation", "DocumentationTok"),
    ("comment", "CommentTok"),
    ("string.regexp", "SpecialStringTok"),
    ("constant.character.escape", "SpecialCharTok"),
    ("constant.character", "CharTok"),
    ("string", "StringTok"),
    ("constant.numeric.float", "FloatTok"),
    ("constant.numeric.integer.hexadecimal", "BaseNTok"),
    ("constant.numeric.integer.octal", "BaseNTok"),
    ("constant.numeric.integer.binary", "BaseNTok"),
    ("constant.numeric", "DecValTok"),
    ("constant", "ConstantTok"),
    ("keyword.control.import", "ImportTok"),
    ("keyword.control.include", "ImportTok"),
    ("meta.import", "ImportTok"),
    ("meta.preprocessor", "PreprocessorTok"),
    ("keyword.control.directive", "PreprocessorTok"),
    ("keyword.control", "ControlFlowTok"),
    ("keyword.operator", "OperatorTok"),
    ("keyword", "KeywordTok"),
    ("storage.modifier", "KeywordTok"),
    ("entity.name.tag", "KeywordTok"),
    ("meta.annotation", "AnnotationTok"),
    ("meta.decorator", "AnnotationTok"),
    ("storage.type.annotation", "AnnotationTok"),
    ("storage.type", "DataTypeTok"),
    ("entity.name.type", "DataTypeTok"),
    ("entity.name.class", "DataTypeTok"),
    ("support.type", "DataTypeTok"),
    ("support.class", "DataTypeTok"),
    ("support.function.builtin", "BuiltInTok"),
    ("support.function", "FunctionTok"),
    ("entity.name.function", "FunctionTok"),
    ("entity.other.attribute-name", "AttributeTok"),
    ("variable", "VariableTok"),
    ("invalid", "ErrorTok"),
];

static TOKEN_SCOPES: LazyLock<Vec<(Scope, &'static str)>> =
    LazyLock::new(|| {
        SCOPE_TOKENS
            .iter()
            .map(|&(prefix, style)| {
                // The literal scope prefixes above are valid syntect scopes.
                (Scope::new(prefix).expect("valid built-in scope"), style)
            })
            .collect()
    });

/// The scope whose look each token style takes (C18): the look most of the
/// style's text has in writer's theme (the T113 syntax survey's majority by
/// character over its samples). The styles without a scope keep the code's
/// own look.
const TOKEN_LOOKS: &[(&str, Option<&str>)] = &[
    ("KeywordTok", Some("keyword")),
    ("ControlFlowTok", Some("keyword.control")),
    ("OperatorTok", Some("keyword.operator")),
    ("ImportTok", Some("keyword.control.import")),
    ("DataTypeTok", Some("storage.type")),
    ("FunctionTok", Some("entity.name.function")),
    ("BuiltInTok", Some("support.function.builtin")),
    ("AttributeTok", Some("entity.other.attribute-name")),
    ("ConstantTok", Some("constant.language")),
    ("DecValTok", Some("constant.numeric")),
    ("BaseNTok", Some("constant.numeric")),
    ("FloatTok", Some("constant.numeric")),
    ("CharTok", Some("constant.character")),
    ("SpecialCharTok", Some("constant.character.escape")),
    ("StringTok", Some("string")),
    ("SpecialStringTok", Some("string")),
    ("VerbatimStringTok", Some("string")),
    ("CommentTok", Some("comment")),
    ("DocumentationTok", Some("comment")),
    ("CommentVarTok", Some("comment")),
    ("InformationTok", Some("comment")),
    ("WarningTok", Some("comment")),
    ("ErrorTok", Some("invalid")),
    ("AlertTok", Some("invalid")),
    ("AnnotationTok", None),
    ("PreprocessorTok", None),
    ("VariableTok", None),
    ("OtherTok", None),
    ("ExtensionTok", None),
    ("RegionMarkerTok", None),
    ("NormalTok", None),
];

/// What a theme gives a run of code: a colour other than the code's own,
/// and the font style. Token backgrounds are dropped, as Typst drops them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Look {
    /// The run's colour; `None` is the code's own (`colors.text`).
    pub color: Option<Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl Look {
    /// The look of `style`, a theme's full style for a scope stack. A
    /// foreground equal to the theme's own is the code's own colour, as in
    /// Typst, which leaves such a token uncoloured (C17).
    fn of(style: Style, theme: &Theme) -> Self {
        let color = style.foreground;
        let own = theme.settings.foreground.is_some_and(|fg| {
            (fg.r, fg.g, fg.b) == (color.r, color.g, color.b)
        });
        Self {
            color: (!own).then_some(Color([color.r, color.g, color.b])),
            bold: style.font_style.contains(FontStyle::BOLD),
            italic: style.font_style.contains(FontStyle::ITALIC),
            underline: style.font_style.contains(FontStyle::UNDERLINE),
        }
    }
}

/// The syntax theme the design selects (`[design.code] theme`, else layer
/// 0's), as written, or `None` when it turns the colours off (`"none"`).
///
/// The theme is read whole: a token is uncoloured where its full style's
/// foreground is the theme's own ([`Look::of`]). A normalised theme
/// ([`crate::syntax::normalise`]) would let a general scope's colour show
/// through a more specific rule that sets the theme's own colour.
pub(crate) fn theme(design: &Design) -> Option<&'static Theme> {
    let name = design
        .code
        .theme
        .as_deref()
        .or(defaults::builtin().code.theme.as_deref())
        .unwrap_or(crate::syntax::THEME_NAME);
    crate::syntax::builtin_theme(name)
}

/// Whether `name` (any case) is one of the token styles.
pub(crate) fn is_token_style(name: &str) -> bool {
    TOKEN_LOOKS.iter().any(|(token, _)| token.eq_ignore_ascii_case(name))
}

/// The look of the token style `name` (any case) in `theme` (C18).
pub(crate) fn token_look(theme: &Theme, name: &str) -> Look {
    let scope = TOKEN_LOOKS
        .iter()
        .find(|(token, _)| token.eq_ignore_ascii_case(name))
        .and_then(|(_, scope)| *scope);
    let Some(scope) = scope else {
        return Look::default();
    };
    let scope = Scope::new(scope).expect("valid built-in scope");
    Look::of(Highlighter::new(theme).style_for_stack(&[scope]), theme)
}

/// One run of a highlighted line: its token style, its own look and text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub style: &'static str,
    pub look: Look,
    pub text: String,
}

/// The tokens of each line of `text`, or `None` where the grammar fails.
/// Adjacent regions of one style and look form one token; an empty line
/// has none.
pub(crate) fn highlight(
    syntax: &SyntaxReference, text: &str, theme: &Theme,
) -> Option<Vec<Vec<Token>>> {
    if text.is_empty() {
        return Some(vec![Vec::new()]);
    }
    let highlighter = Highlighter::new(theme);
    let mut parser = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut lines = Vec::new();
    // Keep newline-aware lexing active while excluding terminators from runs.
    for line in LinesWithEndings::from(&format!("{text}\n")) {
        let operations = parser.parse_line(line, &SYNTAXES).ok()?;
        let body = line.strip_suffix('\n').unwrap_or(line);
        let mut tokens: Vec<Token> = Vec::new();
        for (region, operation) in ScopeRegionIterator::new(&operations, line) {
            stack.apply(operation).ok()?;
            let region = region.strip_suffix('\n').unwrap_or(region);
            if region.is_empty() {
                continue;
            }
            let style = token_style(&stack);
            let look =
                Look::of(highlighter.style_for_stack(stack.as_slice()), theme);
            if let Some(last) = tokens.last_mut()
                && last.style == style
                && last.look == look
            {
                last.text.push_str(region);
            } else {
                tokens.push(Token { style, look, text: region.to_owned() });
            }
        }
        if body.is_empty() {
            tokens.clear();
        }
        lines.push(tokens);
    }
    Some(lines)
}

fn token_style(stack: &ScopeStack) -> &'static str {
    stack
        .as_slice()
        .iter()
        .rev()
        .find_map(|scope| {
            TOKEN_SCOPES.iter().find_map(|(prefix, style)| {
                prefix.is_prefix_of(*scope).then_some(*style)
            })
        })
        .unwrap_or("NormalTok")
}

/// Expands tabs to spaces at stops every four columns (C25), as HTML's
/// `tab-size: 4` and Typst's `tab-size: 4` set them; `column` is where
/// `text` starts on its line, and is moved to where it ends.
pub(crate) fn expand_tabs(text: &str, column: &mut usize) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c == '\t' {
            let width = 4 - *column % 4;
            out.extend(std::iter::repeat_n(' ', width));
            *column += width;
        } else {
            out.push(c);
            *column += 1;
        }
    }
    out
}

/// How much further from the text Word draws a left or right border than
/// its `w:space` says (design.md §0.4, D26).
const BORDER_OFFSET: f64 = 1.4;

/// The width (eighths of a point) of the hair line a code box draws in its
/// fill on its left and right, Word's thinnest single line.
pub(crate) const SIDE_SIZE: u32 = 2;

/// The `w:space` (whole points, at most 31) that puts a left or right
/// border's stroke `pad` from the text, Word drawing it [`BORDER_OFFSET`]
/// further out (D26).
pub(crate) fn side_space(pad: Pt) -> u32 {
    (pad.0 - BORDER_OFFSET).round().clamp(0.0, 31.0) as u32
}

/// The advance of a digit in the code's font, in em: DejaVu Sans Mono's
/// (1233 of 2048 units), layer 0's mono font. Another monospaced family
/// gives its digits a similar advance (0.55 to 0.6 em).
const DIGIT_ADVANCE: f64 = 1233.0 / 2048.0;

/// The box a code block draws around its lines (`[design.code]`, C12):
/// the padding on each side and the fill.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CodeBox {
    pub top: Pt,
    pub right: Pt,
    pub bottom: Pt,
    pub left: Pt,
    /// The fill, as Word's hex.
    pub fill: String,
    /// An error output's left rule (C23): its width and colour.
    pub rule: Option<(Pt, String)>,
}

impl CodeBox {
    /// The design's code box (layer 0's for each key it leaves unset).
    pub(crate) fn of(design: &Design) -> Self {
        let builtin = &defaults::builtin().code;
        let padding = design.code.padding.unwrap_or_default();
        let fallback = builtin.padding.unwrap_or_default();
        let side = |own: Option<Pt>, layer: Option<Pt>| {
            own.or(layer).unwrap_or(Pt(0.0))
        };
        let fill = design
            .code
            .background
            .or(builtin.background)
            .map_or_else(|| palette(design, "code_bg"), hex);
        Self {
            top: side(padding.top, fallback.top),
            right: side(padding.right, fallback.right),
            bottom: side(padding.bottom, fallback.bottom),
            left: side(padding.left, fallback.left),
            fill,
            rule: None,
        }
    }

    /// The box of a standard error or error output (C23): a 1.5 pt left
    /// rule in `colors.error` inside the padding, on a 7 % tint of
    /// `colors.error` over `colors.background`, as HTML's `--w-error-bg`
    /// and the PDF's `color.mix` make it.
    pub(crate) fn error(design: &Design) -> Self {
        let mut code = Self::of(design);
        let error = palette(design, "error");
        let tint = f64::from(CONSTANTS.error_tint) / 100.0;
        code.fill = mix(&error, &palette(design, "background"), tint);
        code.rule = Some((CONSTANTS.error_rule, error));
        code
    }

    /// The left of the code's text from the left of its column, in twips:
    /// the padding, and an error output's rule.
    pub(crate) fn inset_left(&self) -> i64 {
        let rule = self.rule.as_ref().map_or(0.0, |(width, _)| width.0);
        i64::from(twips(Pt(self.left.0 + rule)))
    }

    /// The right of the code's text from the right of its column, in twips.
    pub(crate) fn inset_right(&self) -> i64 {
        i64::from(twips(self.right))
    }

    /// A side the padding draws to the left or right of the text: a hair
    /// line in the fill, `pad` from the text, which the fill reaches; an
    /// eighth of a point `wider` for an alternate box ([`CodeBox::borders`]).
    fn side(&self, tag: &str, pad: Pt, wider: bool) -> String {
        format!(
            "<{tag} w:val=\"single\" w:sz=\"{}\" w:space=\"{}\" w:color=\"{}\"/>",
            SIDE_SIZE + u32::from(wider),
            side_space(pad),
            self.fill
        )
    }

    /// The top or bottom of the box: Word adds a border's space and its
    /// width outside the text, so the space is the padding in whole points
    /// less at least a quarter point, and the stroke, in the fill, is the
    /// rest (9.5 pt: space 9, 0.5 pt). The alternate split moves one point
    /// from the space to the stroke (9.5 pt: space 8, 1.5 pt), the same
    /// distance outside the text in the same colour. None for a padding
    /// under 0.25 pt.
    fn edge(&self, tag: &str, pad: Pt, alternate: bool) -> Option<String> {
        if pad.0 < 0.25 {
            return None;
        }
        let mut space = (pad.0 - 0.25).floor().clamp(0.0, 31.0);
        if alternate && space >= 1.0 {
            space -= 1.0;
        }
        let size = eighths(Pt(pad.0 - space)).clamp(2, 96);
        Some(format!(
            "<{tag} w:val=\"single\" w:sz=\"{size}\" w:space=\"{}\" w:color=\"{}\"/>",
            space as u32, self.fill
        ))
    }

    /// Whether the top and bottom can take the alternate split: a padding
    /// of at least 1.25 pt has a whole point of space to move.
    fn edges_alternate(&self) -> bool {
        self.top.0 >= 1.25 || self.bottom.0 >= 1.25
    }

    /// The `w:pBdr` of one line: the top on the first, the bottom on the
    /// last, and both sides on every line. `bar` is the left border of a
    /// quote or callout around the code, which is drawn in place of the
    /// padding's left side (C20).
    ///
    /// `alternate` is every other box (the emitter flips it for each): its
    /// top and bottom take the alternate split ([`CodeBox::edge`]), or,
    /// where the padding is too small for it, its right side's hair line
    /// is an eighth of a point wider. Two adjacent boxes then never have
    /// equal borders, so Word does not join them into one box.
    pub(crate) fn borders(
        &self, first: bool, last: bool, bar: Option<&str>, alternate: bool,
    ) -> String {
        let split = alternate && self.edges_alternate();
        let mut xml = String::from("<w:pBdr>");
        if first && let Some(top) = self.edge("w:top", self.top, split) {
            xml.push_str(&top);
        }
        match (bar, &self.rule) {
            (Some(bar), _) => xml.push_str(bar),
            (None, Some((width, color))) => {
                xml.push_str(&format!(
                    "<w:left w:val=\"single\" w:sz=\"{}\" w:space=\"{}\" w:color=\"{color}\"/>",
                    eighths(*width).clamp(2, 96),
                    side_space(self.left)
                ));
            }
            (None, None) => {
                xml.push_str(&self.side("w:left", self.left, false))
            }
        }
        if last && let Some(bottom) = self.edge("w:bottom", self.bottom, split)
        {
            xml.push_str(&bottom);
        }
        let wider = alternate && !split;
        xml.push_str(&self.side("w:right", self.right, wider));
        xml.push_str("</w:pBdr>");
        xml
    }

    /// The fill as a paragraph's `w:shd`.
    pub(crate) fn shading(&self) -> String {
        shading(&self.fill)
    }
}

/// A clear paragraph or run shading in `fill`.
pub(crate) fn shading(fill: &str) -> String {
    format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{fill}\"/>")
}

/// The hanging indent (twips) of a numbered code line whose last number
/// has `digits` digits, at the code's `size`: the number column, at least
/// three digits wide, and 1.5 digits to the code (as HTML's `min-width:
/// 3ch` and `margin-right: 1.5ch` and the PDF's column set them).
pub(crate) fn number_column(digits: usize, size: Pt) -> i64 {
    let fewest = usize::from(CONSTANTS.line_number_digits);
    let digits = digits.max(fewest) as f64 + CONSTANTS.line_number_gap;
    i64::from(twips(Pt(digits * DIGIT_ADVANCE * size.0)))
}

/// The size Word sets the design's Source Code style in, else layer 0's:
/// the resolved size in whole half-points (`w:sz`).
pub(crate) fn code_size(design: &Design) -> Pt {
    let size = |design: &Design| {
        design
            .styles
            .iter()
            .find(|(name, _)| {
                crate::design::normalise_style_key(name) == "sourcecode"
            })
            .and_then(|(_, style)| style.size)
    };
    let size = size(design)
        .or_else(|| size(defaults::builtin()))
        .expect("layer 0 sets Source Code's size");
    Pt(f64::from(super::design::half_points(size)) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(color: Option<&str>, bold: bool, italic: bool) -> Look {
        let color = color.map(|hex| {
            let channel =
                |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
            Color([channel(0), channel(2), channel(4)])
        });
        Look { color, bold, italic, underline: false }
    }

    #[test]
    fn token_styles_take_the_survey_majority_looks() {
        let theme = crate::syntax::builtin_theme(crate::syntax::THEME_NAME)
            .expect("writer's theme");
        let expected = [
            ("KeywordTok", look(Some("A71D5D"), true, false)),
            ("ControlFlowTok", look(Some("A71D5D"), true, false)),
            ("OperatorTok", look(Some("A71D5D"), true, false)),
            ("ImportTok", look(Some("A71D5D"), true, false)),
            ("DataTypeTok", look(Some("A71D5D"), true, false)),
            ("FunctionTok", look(Some("795DA3"), true, false)),
            ("BuiltInTok", look(Some("62A35C"), false, false)),
            ("AttributeTok", look(Some("795DA3"), false, false)),
            ("ConstantTok", look(Some("0086B3"), false, false)),
            ("DecValTok", look(Some("0086B3"), false, false)),
            ("CharTok", look(Some("0086B3"), false, false)),
            ("SpecialCharTok", look(Some("0086B3"), false, false)),
            ("StringTok", look(Some("183691"), false, false)),
            ("CommentTok", look(Some("969896"), false, true)),
            ("DocumentationTok", look(Some("969896"), false, true)),
            ("ErrorTok", look(Some("B52A1D"), true, false)),
            ("AnnotationTok", look(None, false, false)),
            ("VariableTok", look(None, false, false)),
            ("NormalTok", look(None, false, false)),
        ];
        for (name, want) in expected {
            assert_eq!(token_look(theme, name), want, "{name}");
        }
    }

    #[test]
    fn a_run_whose_scopes_look_like_the_theme_text_is_plain() {
        let theme = crate::syntax::builtin_theme(crate::syntax::THEME_NAME)
            .expect("writer's theme");
        let syntax = SYNTAXES.find_syntax_by_token("python").unwrap();
        let lines = highlight(syntax, "x = 1  # c", theme).unwrap();
        let tokens = &lines[0];
        assert_eq!(tokens[0].text, "x ");
        assert_eq!(tokens[0].look, Look::default());
        let one = tokens.iter().find(|token| token.text == "1").unwrap();
        assert_eq!(one.style, "DecValTok");
        assert_eq!(one.look, token_look(theme, "DecValTok"));
    }

    #[test]
    fn highlighting_carries_multiline_scopes_and_keeps_exact_source() {
        let theme = crate::syntax::builtin_theme(crate::syntax::THEME_NAME)
            .expect("writer's theme");
        let syntax = SYNTAXES.find_syntax_by_token("python").unwrap();
        let source =
            "def f():\n    \"\"\"Docs\n\n    continued\"\"\"\n    return 1";
        let lines = highlight(syntax, source, theme).unwrap();
        assert_eq!(lines.len(), 5);
        assert!(lines[2].is_empty());
        assert!(lines[3].iter().any(|token| {
            token.style == "DocumentationTok"
                && token.text.contains("continued")
        }));
        assert!(lines[4].iter().any(|token| {
            token.style == "ControlFlowTok" && token.text == "return"
        }));
        assert_eq!(
            lines
                .iter()
                .map(|line| {
                    line.iter()
                        .map(|token| token.text.as_str())
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n"),
            source
        );
    }

    #[test]
    fn scope_mapping_prefers_inner_scope_then_specific_prefix() {
        let mut stack = ScopeStack::from_vec(vec![
            Scope::new("source.python").unwrap(),
            Scope::new("comment.block.documentation.python").unwrap(),
        ]);
        assert_eq!(token_style(&stack), "DocumentationTok");
        stack.push(Scope::new("constant.character.escape.python").unwrap());
        assert_eq!(token_style(&stack), "SpecialCharTok");
        assert_eq!(token_style(&ScopeStack::new()), "NormalTok");
    }

    #[test]
    fn tabs_stop_every_four_columns() {
        let mut column = 0;
        assert_eq!(expand_tabs("a\tb", &mut column), "a   b");
        assert_eq!(column, 5);
        assert_eq!(expand_tabs("\tc", &mut column), "   c");
        assert_eq!(column, 9);
    }

    #[test]
    fn the_box_pads_each_side_with_borders_in_its_fill() {
        let code = CodeBox::of(defaults::builtin());
        assert_eq!(code.left, Pt(9.5));
        let first = code.borders(true, false, None, false);
        assert!(first.starts_with(
            "<w:pBdr><w:top w:val=\"single\" w:sz=\"4\" w:space=\"9\""
        ));
        assert!(first.contains(
            "<w:left w:val=\"single\" w:sz=\"2\" w:space=\"8\" w:color=\"F2F1EC\"/>"
        ));
        assert!(!first.contains("w:bottom"));
        let last = code.borders(false, true, None, false);
        assert!(last.contains("<w:bottom w:val=\"single\" w:sz=\"4\""));
        assert!(!last.contains("w:top"));
        assert_eq!(code.inset_left(), 190);
        assert_eq!(number_column(1, Pt(9.5)), 515);
        assert_eq!(number_column(4, Pt(9.5)), 629);
    }

    #[test]
    fn an_error_box_has_a_rule_on_a_tint_of_the_error_colour() {
        let code = CodeBox::error(defaults::builtin());
        let error = palette(defaults::builtin(), "error");
        assert_ne!(code.fill, CodeBox::of(defaults::builtin()).fill);
        assert_eq!(code.inset_left(), 220);
        let line = code.borders(true, true, None, false);
        assert!(line.contains(&format!(
            "<w:left w:val=\"single\" w:sz=\"12\" w:space=\"8\" w:color=\"{error}\"/>"
        )));
    }

    /// The `space` and `sz` of the `tag` border in `xml`.
    fn edge_of(xml: &str, tag: &str) -> (u32, u32) {
        let at = xml.find(&format!("<{tag} ")).unwrap();
        let border = &xml[at..at + xml[at..].find("/>").unwrap()];
        let value = |name: &str| {
            let at =
                border.find(&format!("{name}=\"")).unwrap() + name.len() + 2;
            border[at..at + border[at..].find('"').unwrap()].parse().unwrap()
        };
        (value("w:space"), value("w:sz"))
    }

    #[test]
    fn adjacent_boxes_alternate_their_borders_at_the_same_distance() {
        let code = CodeBox::of(defaults::builtin());
        let one = code.borders(true, true, None, false);
        let two = code.borders(true, true, None, true);
        assert_ne!(one, two);
        for tag in ["w:top", "w:bottom"] {
            let (space, size) = edge_of(&one, tag);
            let (other, wide) = edge_of(&two, tag);
            assert_eq!((space, size), (9, 4), "{tag}");
            assert_eq!((other, wide), (8, 12), "{tag}");
            // Word puts the space and the stroke outside the text: 9.5 pt.
            for (space, size) in [(space, size), (other, wide)] {
                assert_eq!(f64::from(space) + f64::from(size) / 8.0, 9.5);
            }
        }
        assert_eq!(edge_of(&one, "w:right"), edge_of(&two, "w:right"));
        // A padding too small to move a point widens the right hair line.
        let thin = CodeBox {
            top: Pt(1.0),
            bottom: Pt(1.0),
            ..CodeBox::of(defaults::builtin())
        };
        let (one, two) = (
            thin.borders(true, true, None, false),
            thin.borders(true, true, None, true),
        );
        assert_eq!(edge_of(&one, "w:top"), edge_of(&two, "w:top"));
        assert_eq!(edge_of(&one, "w:right").1, SIDE_SIZE);
        assert_eq!(edge_of(&two, "w:right").1, SIDE_SIZE + 1);
    }
}
