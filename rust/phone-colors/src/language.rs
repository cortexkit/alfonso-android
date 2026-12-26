//! From the word behind the three signs of a code block, or from the name of a file, to a language.

use rune_highlights::Lang;

/// A language whose code can be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Language(pub(crate) Lang);

/// Names that people and Fonsos write, and that Rune doesn't know. In the order of the alphabet.
const MORE_WORDS: &[(&str, &str)] = &[
    ("cplusplus", "cpp"),
    ("dash", "bash"),
    ("geojson", "json"),
    ("ipynb", "json"),
    ("ipython", "python"),
    ("javascriptreact", "jsx"),
    ("jsonld", "json"),
    ("ksh", "bash"),
    ("mariadb", "sql"),
    ("mysql", "sql"),
    ("node", "javascript"),
    ("nodejs", "javascript"),
    ("objective-c++", "objective-c"),
    ("opentofu", "terraform"),
    ("plist", "xml"),
    ("plsql", "sql"),
    ("postgres", "sql"),
    ("postgresql", "sql"),
    ("psql", "sql"),
    ("py3", "python"),
    ("pyi", "python"),
    ("python3", "python"),
    ("rss", "xml"),
    ("sqlite", "sql"),
    ("tsql", "sql"),
    ("typescriptreact", "tsx"),
    ("xhtml", "html"),
    ("xsl", "xml"),
    ("xslt", "xml"),
];

/// Files that are known by their whole name. In the order of the alphabet.
const FILES: &[(&str, &str)] = &[
    (".bash_profile", "bash"),
    (".bashrc", "bash"),
    (".profile", "bash"),
    (".zprofile", "bash"),
    (".zshenv", "bash"),
    (".zshrc", "bash"),
    ("cargo.lock", "toml"),
    ("cmakelists.txt", "cmake"),
    ("containerfile", "dockerfile"),
    ("dockerfile", "dockerfile"),
    ("gemfile", "ruby"),
    ("gnumakefile", "makefile"),
    ("jenkinsfile", "groovy"),
    ("makefile", "makefile"),
    ("podfile", "ruby"),
    ("rakefile", "ruby"),
];

impl Language {
    /// The language that a code block names. What stands behind the first word is for other programs: `rust,ignore`,
    /// `js {1,3}`, `python title="a.py"`.
    ///
    /// `None` if there's no such language, and for the words that say "only text". The code then stays as it is: a guess
    /// would put colors on a log or a table.
    pub fn of_word(word: &str) -> Option<Self> {
        let word = word.trim_start();
        // As some web pages and Pandoc write it: "language-js", "{.js}".
        let word = word.trim_start_matches(['{', '.']);
        let end = word
            .find(|sign: char| sign.is_whitespace() || matches!(sign, ',' | ';' | ':' | '{' | '}'));
        let word = &word[..end.unwrap_or(word.len())];
        let word = match word.get(..9) {
            Some(start) if start.eq_ignore_ascii_case("language-") => &word[9..],
            _ => word,
        };
        Self::named(word)
    }

    /// The language of a file, by its name or its path.
    pub fn of_file(name: &str) -> Option<Self> {
        let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
        if let Some(language) = find(FILES, name) {
            return Self::named(language);
        }
        let (before, ending) = name.rsplit_once('.')?;
        // "Dockerfile.build"
        if before.eq_ignore_ascii_case("dockerfile") {
            return Self::named("dockerfile");
        }
        // As a word it's PowerShell, but such a file is a page for a printer.
        if ending.eq_ignore_ascii_case("ps") {
            return None;
        }
        Self::named(ending)
    }

    /// Its main name, as Rune writes it: "javascript", "bash", "yaml".
    pub fn name(self) -> &'static str {
        self.0.name()
    }

    fn named(word: &str) -> Option<Self> {
        let language = Lang::from_name(find(MORE_WORDS, word).unwrap_or(word))?;
        (language != Lang::PLAIN).then_some(Self(language))
    }
}

fn find(table: &[(&'static str, &'static str)], word: &str) -> Option<&'static str> {
    let is_it = |(name, _): &&(&str, &str)| name.eq_ignore_ascii_case(word);
    table.iter().find(is_it).map(|(_, language)| *language)
}
