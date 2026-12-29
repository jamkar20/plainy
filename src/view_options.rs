use crate::language::SyntaxLanguage;

#[derive(Clone, Copy)]
pub struct ViewOptions {
    pub line_numbers: bool,
    pub status_bar: bool,
    pub word_wrap: bool,
    pub language: SyntaxLanguage,
}
