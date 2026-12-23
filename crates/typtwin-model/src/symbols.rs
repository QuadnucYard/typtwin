//! Paired spellings of named mathematical symbols.

use crate::Language;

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
