use std::borrow::Cow;

use unicode_general_category::{get_general_category, GeneralCategory::*};
use crop::Rope;
use unicode_segmentation::UnicodeSegmentation;

pub const NEW_LINE: char = '\n';
pub const NEW_LINE_STR: &str = "\n";
pub const NEW_LINE_STR_WIN: &str = "\r\n";
pub const TAB_SYMBOL: &str = "";
pub const EOL_WHITESPACE: &str = "~";
pub const EOL: &str = " ";

// pub fn width(s: &str, tab_width: Option<usize>) -> usize {
//    let tab_width = tab_width.unwrap_or(0);
pub fn width(s: &str) -> usize {
    let tab_width = 4;
    let mut col = 0;
    for g in s.graphemes(true) {
        if g == "\t" {
            col += tab_width - (col % tab_width);
        } else {
            col += unicode_display_width::width(g) as usize
        }
    }

    col
}

// pub fn line_width(rope: &Rope, line: usize, tab_width: Option<usize>) -> usize {
//    rope.line(line).chunks().map(|str| width(str, tab_width)).sum()
pub fn line_width(rope: &Rope, line: usize) -> usize {
    rope.line(line).chunks().map(width).sum()
}

#[derive(PartialEq)]
pub enum GraphemeCategory {
    Whitespace,
    Word,
    Punctuation,
    Other,
}

pub fn grapheme_is_line_ending(grapheme: &str) -> bool {
    matches!(grapheme, NEW_LINE_STR | NEW_LINE_STR_WIN)
}

impl From<&Cow<'_, str>> for GraphemeCategory {
    fn from(g: &Cow<'_, str>) -> Self {
        match g.chars().next() {
            Some(c) => match c {
                ws if ws.is_whitespace() => Self::Whitespace,
                a if a.is_alphanumeric() => Self::Word,
                '-' | '_' => Self::Word,
                _ => match get_general_category(c) {
                    OtherPunctuation
                        | OpenPunctuation
                        | ClosePunctuation
                        | InitialPunctuation
                        | FinalPunctuation
                        | ConnectorPunctuation
                        | DashPunctuation
                        | MathSymbol
                        | CurrencySymbol
                        | ModifierSymbol => Self::Punctuation,
                    _ => Self::Other
                }
            },
            None => Self::Other
        }
    }
}
