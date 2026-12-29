use gpui::Context;
use gpui_component::input::EditorState;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SyntaxLanguage {
    Plain,
    C,
    Cpp,
    CSharp,
    Java,
    Go,
    Rust,
    JavaScript,
    TypeScript,
    Html,
    Css,
    Jsx,
    Tsx,
    Json,
    Yaml,
    Yml,
    Toml,
    Python,
}

impl SyntaxLanguage {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Plain => "Plain Text",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::CSharp => "C#",
            Self::Java => "Java",
            Self::Go => "Go",
            Self::Rust => "Rust",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Jsx => "JSX",
            Self::Tsx => "TSX",
            Self::Json => "JSON",
            Self::Yaml => "YAML",
            Self::Yml => "YML",
            Self::Toml => "TOML",
            Self::Python => "Python",
        }
    }

    /// شناسه رایج برای رجیستری‌های هایلایتر (مثل tree-sitter / syntect / gpui_component).
    pub const fn language_id(self) -> &'static str {
        match self {
            Self::Plain => "text",
            Self::C => "c",
            Self::Cpp => "cpp",
            Self::CSharp => "csharp",
            Self::Java => "java",
            Self::Go => "go",
            Self::Rust => "rust",
            Self::JavaScript => "javascript",
            Self::TypeScript => "typescript",
            Self::Html => "html",
            Self::Css => "css",
            Self::Jsx => "jsx",
            Self::Tsx => "tsx",
            Self::Json => "json",
            Self::Yaml | Self::Yml => "yaml",
            Self::Toml => "toml",
            Self::Python => "python",
        }
    }

    /// تشخیص خودکار زبان از روی پسوند فایل (در صورت باز کردن فایل در آینده).
    #[allow(dead_code)]
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_ascii_lowercase().as_str() {
            "c" | "h" => Self::C,
            "cpp" | "cc" | "cxx" | "hpp" | "hxx" => Self::Cpp,
            "cs" => Self::CSharp,
            "java" => Self::Java,
            "go" => Self::Go,
            "rs" => Self::Rust,
            "js" | "mjs" | "cjs" => Self::JavaScript,
            "ts" | "mts" | "cts" => Self::TypeScript,
            "html" | "htm" => Self::Html,
            "css" => Self::Css,
            "jsx" => Self::Jsx,
            "tsx" => Self::Tsx,
            "json" => Self::Json,
            "yaml" => Self::Yaml,
            "yml" => Self::Yml,
            "toml" => Self::Toml,
            "py" => Self::Python,
            _ => Self::Plain,
        }
    }
}

/// فهرست واحد زبان‌ها و اکشن متناظرشان.
/// هر جا این ماکرو استفاده شود باید `SyntaxLanguage` و `crate::actions::*` در دسترس باشند.
macro_rules! for_each_syntax_lang {
    ($macro:ident, $($arg:tt),* $(,)?) => {
        $macro!(
            $($arg,)*
            (SyntaxLanguage::Plain, SetLangPlain),
            (SyntaxLanguage::C, SetLangC),
            (SyntaxLanguage::Cpp, SetLangCpp),
            (SyntaxLanguage::CSharp, SetLangCSharp),
            (SyntaxLanguage::Java, SetLangJava),
            (SyntaxLanguage::Go, SetLangGo),
            (SyntaxLanguage::Rust, SetLangRust),
            (SyntaxLanguage::JavaScript, SetLangJavaScript),
            (SyntaxLanguage::TypeScript, SetLangTypeScript),
            (SyntaxLanguage::Html, SetLangHtml),
            (SyntaxLanguage::Css, SetLangCss),
            (SyntaxLanguage::Jsx, SetLangJsx),
            (SyntaxLanguage::Tsx, SetLangTsx),
            (SyntaxLanguage::Json, SetLangJson),
            (SyntaxLanguage::Yaml, SetLangYaml),
            (SyntaxLanguage::Yml, SetLangYml),
            (SyntaxLanguage::Toml, SetLangToml),
            (SyntaxLanguage::Python, SetLangPython),
        );
    };
}
pub(crate) use for_each_syntax_lang;

/// نقطه اتصال زبان انتخاب‌شده به `EditorState`.
/// در نسخه `gpui_component` خود متد متناظر (مثلاً `set_highlighter`) را در اینجا فراخوانی کنید.
pub fn apply_language_to_state(
    state: &mut EditorState,
    lang: SyntaxLanguage,
    cx: &mut Context<EditorState>,
) {
    state.set_highlighter(lang.language_id(), cx);
}
