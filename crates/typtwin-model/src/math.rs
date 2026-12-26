//! Mathematical notation retained across both surface syntaxes.

use crate::{Diagnostic, Language, MathFunction, Name, Span, Symbol, Unary};

/// Bound recursive argument parsing before building a tree that has to
/// be resolved, emitted, compared and dropped on the caller's stack.
pub const MAX_MATH_DEPTH: usize = 64;

/// Concrete Typst notation, independent of the policy that selected it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FractionNotation {
    /// A two-argument function call.
    Call,
    /// A slash with a single space on each side.
    Slash {
        /// Parentheses consumed by the parser around the numerator.
        left: bool,
        /// Parentheses consumed by the parser around the denominator.
        right: bool,
    },
}

/// Two ordered operands with their enclosing fraction.
#[derive(Debug)]
pub struct Fraction {
    /// Original spelling. Irregular slash spacing and LaTeX input
    /// cannot match any canonical Typst notation.
    pub notation: Option<FractionNotation>,
    /// The full fraction, including its argument delimiters.
    pub span: Span,
    /// First argument, without grouping syntax.
    pub numerator: Math,
    /// Second argument, without grouping syntax.
    pub denominator: Math,
}

/// One attachment to a math base, in the order the author wrote it.
#[derive(Debug)]
pub struct Script {
    /// The shared subscript or superscript marker.
    pub marker: Span,
    /// Complete argument without the enclosing braces or parentheses.
    pub value: Math,
    /// Authored Typst grouping, used to locate redundant parentheses.
    pub group: Option<Span>,
}

/// Visible math delimiters, distinct from grouping in scripts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fence {
    /// Round parentheses.
    Round,
    /// Square brackets.
    Square,
    /// Set braces, escaped in TeX.
    Set,
}

impl Fence {
    /// Opening and closing delimiters for the requested language.
    pub fn pair(self, language: Language) -> (&'static str, &'static str) {
        match self {
            Self::Round => ("(", ")"),
            Self::Square => ("[", "]"),
            Self::Set if language == Language::Latex => (r"\{", r"\}"),
            Self::Set => ("{", "}"),
        }
    }
}

/// The meaning of a formula independent of its surrounding delimiters.
#[derive(Debug)]
pub enum Math {
    /// A letter, number, punctuation symbol or internal whitespace run.
    Literal(Span),
    /// Literal math text, optionally with operator spacing.
    Quoted {
        /// Complete token or call.
        span: Span,
        /// Inert text without quotes or braces.
        text: Span,
        /// The operator form has a distinct spacing class.
        operator: bool,
    },
    /// One exact built-in, independent of its neighbors or scripts.
    Symbol {
        /// Authored identifier or complete control word.
        span: Span,
        /// Paired names for this symbol.
        symbol: Symbol,
    },
    /// Visible delimiters, optionally joined to a letter or symbol
    /// as an implicit call. Structural grouping is stored separately.
    Delimited {
        /// Both ends must belong to the same family.
        fence: Fence,
        /// One space inside each visible delimiter.
        padded: bool,
        /// The full extent, including the optional letter.
        span: Span,
        /// The adjacent letter or named symbol that owns the parentheses.
        head: Option<Box<Math>>,
        /// Contents of the visible pair.
        body: Box<Math>,
    },
    /// Multiline display or cases, with explicit row and cell boundaries.
    Grid {
        /// Full environment or call.
        span: Span,
        /// Cases have one condition column and comma-separated rows.
        cases: bool,
        /// Terms, whitespace and boundary markers in source order.
        parts: Vec<Math>,
    },
    /// A structural row separator, distinct from punctuation in a cell.
    Break(Span),
    /// One visible prime following a complete term.
    Prime {
        /// Base through the final apostrophe.
        span: Span,
        /// Only the immediately preceding atom.
        base: Box<Math>,
    },
    /// One subscript, one superscript or both on the same base.
    Scripts {
        /// Entire attachment including any braces.
        span: Span,
        /// The term before the first marker.
        base: Box<Math>,
        /// One or two scripts with distinct markers.
        scripts: Vec<Script>,
    },
    /// Siblings at one level of grouping. Symbols do not impose arity.
    Sequence {
        /// Full extent, including internal spacing.
        span: Span,
        /// At least two ordered math items.
        parts: Vec<Math>,
    },
    /// A known function with exactly one complete argument.
    Unary {
        /// Meaning independent of the delimiter spelling.
        function: Unary,
        /// Entire call, including parentheses or braces.
        span: Span,
        /// Complete input to the function.
        argument: Box<Math>,
    },
    /// Fraction with two ordered operands.
    Fraction(Box<Fraction>),
    /// A call supplied by paired external templates.
    Call {
        /// Complete call including all argument delimiters.
        span: Span,
        /// Exactly one signature applies in either language.
        function: MathFunction,
        /// Ordered arguments with their own grouping and source locations.
        arguments: Vec<Math>,
    },
    /// A formula value written without a hash inside math.
    Bare(Name),
    /// Symbolic reference to a visible declaration.
    Use {
        /// The identifier, without its introducer and grouping.
        name: Name,
        /// Typst code parentheses around the identifier, if authored.
        group: Option<Span>,
    },
}

impl Math {
    /// Only literal words and punctuation that remain inert in both a
    /// Typst string and a TeX text argument may cross this boundary.
    pub fn quoted(span: Span, group: Span, operator: bool) -> Result<Self, Diagnostic> {
        let text = group.plain_argument()?;
        Ok(Self::Quoted {
            span,
            text,
            operator,
        })
    }

    /// Validate a multiline grid after both readers have identified its
    /// structural boundaries.
    pub fn grid(span: Span, cases: bool, parts: Vec<Self>) -> Result<Self, Diagnostic> {
        let mut items = Vec::new();
        // MiTeX splits line endings from indentation. Typst combines them.
        for part in parts {
            if let Self::Literal(space) = &part
                && space.text().trim().is_empty()
                && let Some(Self::Literal(last)) = items.last_mut()
                && last.text().trim().is_empty()
            {
                *last = last.through(space);
                continue;
            }
            items.push(part);
        }
        let multiline = |item: Option<&Self>| matches!(item,Some(Self::Literal(s)) if s.text().contains(['\n','\r']));
        if !multiline(items.first()) || !multiline(items.last()) {
            return Err(span.unsupported());
        }
        let mut cell = false;
        let mut aligned = false;
        for (i, part) in items.iter().enumerate() {
            match part {
                Self::Literal(s) if s.text().trim().is_empty() => {}
                Self::Literal(s) if s.text() == "&" => {
                    if aligned || (cases && !cell) {
                        return Err(s.unsupported());
                    }
                    aligned = true;
                    cell = false;
                }
                Self::Break(at) => {
                    if !cell || (cases && !aligned) || !multiline(items.get(i + 1)) {
                        return Err(at.unsupported());
                    }
                    cell = false;
                    aligned = false;
                }
                _ => cell = true,
            }
        }
        if aligned
            && !cell
            && let Some(Self::Literal(at)) = items.iter().rev().nth(1)
        {
            return Err(at.unsupported());
        }
        let trailing = matches!(items.iter().rev().nth(1), Some(Self::Break(_)));
        if !(cell || cases && trailing) || (cases && cell && !aligned) {
            return Err(span.unsupported());
        }
        Ok(Self::Grid {
            span,
            cases,
            parts: items,
        })
    }

    /// Retain the complete contents of one nonempty math group.
    /// Delimiter padding belongs to the caller, never the sequence.
    pub fn sequence(span: Span, mut parts: Vec<Self>) -> Result<Self, Diagnostic> {
        if span.text().trim() != span.text() || parts.is_empty() {
            return Err(span.unsupported());
        }
        if parts.len() == 1 {
            return Ok(parts.pop().expect("one part"));
        }
        Ok(Self::Sequence { span, parts })
    }

    /// A script can follow a single complete atom, including punctuation.
    pub fn can_attach(&self) -> bool {
        match self {
            Self::Literal(span) => !span.text().trim().is_empty(),
            Self::Prime { .. }
            | Self::Sequence { .. }
            | Self::Scripts { .. }
            | Self::Grid { .. }
            | Self::Break(_) => false,
            _ => true,
        }
    }
    /// Locate a term within its original formula.
    pub fn span(&self) -> &Span {
        match self {
            Self::Literal(span)
            | Self::Sequence { span, .. }
            | Self::Symbol { span, .. }
            | Self::Delimited { span, .. }
            | Self::Prime { span, .. }
            | Self::Scripts { span, .. }
            | Self::Call { span, .. }
            | Self::Unary { span, .. }
            | Self::Quoted { span, .. }
            | Self::Grid { span, .. }
            | Self::Break(span) => span,
            Self::Bare(name) | Self::Use { name, .. } => &name.span,
            Self::Fraction(f) => &f.span,
        }
    }
}
