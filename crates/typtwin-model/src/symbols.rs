//! Paired spellings of named mathematical symbols.

use crate::Language;

/// Functions with one math argument. The name also identifies the
/// Typst binding that could shadow the built-in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unary {
    /// Calligraphic alphabet.
    Cal,
    /// Blackboard bold alphabet.
    Blackboard,
    /// Circumflex accent.
    Hat,
    /// Tilde accent.
    Tilde,
    /// Principal square root.
    Sqrt,
    /// Absolute value.
    Abs,
    /// Double vertical bars.
    Norm,
    /// Floor brackets.
    Floor,
    /// Ceiling brackets.
    Ceil,
    /// Left floor with right ceiling.
    Round,
}

impl Unary {
    /// Supported names, used in both directions.
    pub const ALL: [Self; 10] = [
        Self::Cal,
        Self::Blackboard,
        Self::Hat,
        Self::Tilde,
        Self::Sqrt,
        Self::Abs,
        Self::Norm,
        Self::Floor,
        Self::Ceil,
        Self::Round,
    ];

    /// The built-in spelling, with no call delimiters.
    pub fn name(self) -> &'static str {
        match self {
            Self::Cal => "cal",
            Self::Blackboard => "bb",
            Self::Hat => "hat",
            Self::Tilde => "tilde",
            Self::Sqrt => "sqrt",
            Self::Abs => "abs",
            Self::Norm => "norm",
            Self::Floor => "floor",
            Self::Ceil => "ceil",
            Self::Round => "round",
        }
    }

    /// Control word for a braced argument in LaTeX.
    pub fn latex(self) -> &'static str {
        match self {
            Self::Cal => "mathcal",
            Self::Blackboard => "mathbb",
            _ => self.name(),
        }
    }

    /// Match an entire case-sensitive identifier.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == name)
    }
}

/// A built-in symbol or operator with a unique spelling in each language.
/// Its LaTeX name excludes the control word's initial backslash.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Symbol {
    /// Bare identifier in a Typst formula.
    pub typst: &'static str,
    /// Corresponding LaTeX control word.
    pub latex: &'static str,
}

impl Symbol {
    /// Match one exact name.
    pub fn named(language: Language, name: &str) -> Option<Self> {
        /// Identical bare names in Typst and LaTeX.
        const COMMON: &[&str] = &[
            "sum",
            "in",
            "alpha",
            "beta",
            "gamma",
            "delta",
            "theta",
            "lambda",
            "mu",
            "pi",
            "sigma",
            "omega",
            "tau",
            "nu",
            "rho",
            "Pi",
            "Theta",
            "kappa",
            "ell",
            "times",
            "top",
            "bot",
            "quad",
            "backslash",
            "sin",
            "cos",
            "tan",
            "log",
            "ln",
            "exp",
            "lim",
            "min",
            "max",
        ];
        /// Typst identifiers with different LaTeX control words.
        const DISTINCT: &[(&str, &str)] = &[
            ("arrow.r", "rightarrow"),
            ("arrow.l.r.double", "Leftrightarrow"),
            ("union", "cup"),
            ("union.big", "bigcup"),
            ("union.sq", "sqcup"),
            ("union.sq.big", "bigsqcup"),
            ("inter", "cap"),
            ("inter.sq", "sqcap"),
            ("subset", "subset"),
            ("subset.eq", "subseteq"),
            ("subset.eq.not", "nsubseteq"),
            ("subset.sq", "sqsubset"),
            ("subset.sq.eq", "sqsubseteq"),
            ("supset.eq", "supseteq"),
            ("emptyset", "emptyset"),
            ("dot.c", "cdot"),
            ("dot", "centerdot"),
            ("dots", "dots"),
            ("<=", "leq"),
            ("!=", "neq"),
            ("|->", "mapsto"),
            ("and", "land"),
            ("or", "lor"),
            ("not", "neg"),
            ("product", "prod"),
            ("integral", "int"),
            ("infinity", "infty"),
        ];
        if let Some(&word) = COMMON.iter().find(|&&word| word == name) {
            return Some(Self {
                typst: word,
                latex: word,
            });
        }
        DISTINCT.iter().find_map(|&(typst, latex)| {
            let spelling = match language {
                Language::Typst => typst,
                Language::Latex => latex,
            };
            (spelling == name).then_some(Self { typst, latex })
        })
    }
}

/// Protect syntax owned by the supported forms and common document commands.
pub fn reserved_latex(name: &str) -> bool {
    Symbol::named(Language::Latex, name).is_some()
        || matches!(
            name,
            "newcommand"
                | "ensuremath"
                | "section"
                | "subsection"
                | "subsubsection"
                | "begin"
                | "end"
                | "input"
                | "include"
                | "label"
                | "ref"
                | "autoref"
                | "cite"
                | "caption"
                | "centering"
                | "includegraphics"
                | "item"
                | "textit"
                | "texttt"
                | "textbf"
                | "emph"
                | "def"
                | "count"
                | "value"
                | "number"
                | "mathcal"
                | "mathbb"
                | "hat"
                | "tilde"
                | "sqrt"
                | "left"
                | "right"
                | "operatorname"
                | "text"
                | "par"
                | "let"
                | "renewcommand"
                | "documentclass"
                | "usepackage"
        )
}
