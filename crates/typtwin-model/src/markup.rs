//! Document structure and the boundaries of editable markup.

use crate::{FloatTarget, Math, Name, Span, Template};

/// A complete document fragment, including its physical whitespace.
#[derive(Debug)]
pub struct Fragment {
    /// The entire immutable buffer.
    pub source: Span,
    /// Tokens and gaps in source order, excluding parent ranges.
    pub leaves: Vec<Span>,
    /// Exact leading Typst import and terminator, when selected by a project.
    pub header: Option<Span>,
    /// Ordered top-level markup.
    pub body: Markup,
}

/// Ordered siblings with a shared interpretation of plain text boundaries.
#[derive(Debug, Default)]
pub struct Markup(pub Vec<Item>);

impl Markup {
    /// Join adjacent prose and whitespace. The parsers split words differently,
    /// but a paragraph break remains part of the exact text between constructs.
    pub fn text(&mut self, span: Span) {
        if let Some(Item {
            span: last,
            kind: Kind::Text,
        }) = self.0.last_mut()
            && last.range().end == span.range().start
        {
            *last = last.through(&span);
        } else {
            self.0.push(Item {
                span,
                kind: Kind::Text,
            });
        }
    }
}

/// A semantic construct and its complete source location.
#[derive(Debug)]
pub struct Item {
    /// Outer extent, including owned delimiters.
    pub span: Span,
    /// Meaning established by the reader.
    pub kind: Kind,
}

/// Each flat list has a single marker family.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListKind {
    /// Unordered items.
    Bullet,
    /// Consecutively numbered items.
    Numbered,
    /// Named terms with descriptions.
    Term,
}

/// An item owns its continued lines, but keeps the separator distinct.
#[derive(Debug)]
pub struct ListItem {
    /// Separator from the preceding item, if any.
    pub gap: Option<Span>,
    /// A literal term, excluding the marker and colon.
    pub term: Option<Span>,
    /// Inline markup following the marker.
    pub body: Markup,
}

/// Preserve which inline delimiter owns each child.
#[derive(Debug, PartialEq, Eq)]
pub enum Style {
    /// Strong emphasis.
    Strong,
    /// Ordinary emphasis.
    Emphasis,
}

/// Construct boundaries retained for independent verification.
#[derive(Debug)]
pub enum Kind {
    /// A formula with its inline or display placement.
    Equation {
        /// True for a block formula.
        display: bool,
        /// Math terms without the surrounding delimiters.
        body: Math,
    },

    /// Literal prose or whitespace, preserved byte for byte.
    Text,
    /// A complete unsupported construct accepted only in explicit drop mode.
    Omitted,
    /// Prevent a break between adjacent inline items.
    NonbreakingSpace,
    /// A literal percent sign in markup, escaped in LaTeX.
    Percent,
    /// Explicit forced break, separate from physical line endings.
    Linebreak,
    /// Standalone line comment payload, excluding marker and line ending.
    Comment(Span),
    /// Whole-line block including indentation, both delimiters and internal
    /// line endings. Each span starts just after any LaTeX marker.
    Block(Vec<Span>),
    /// Exact paired declaration, never an evaluated implementation.
    Template(Template),
    /// A registered markup command with one literal argument.
    TextCall(Template, Span),
    /// A labeled figure or table wrapping an unmanaged input.
    Float(Box<Float>),
    /// A top-level declaration. Its initializer sees earlier names only.
    Define {
        /// Name introduced after the value.
        name: Name,
        /// Body without the declaration's outer delimiters.
        value: Value,
    },
    /// A zero-argument reference in prose, including a heading or initializer.
    Use(Name),
    /// A heading ending before its following paragraph or line terminator.
    Heading {
        /// Heading depth, one through three.
        level: usize,
        /// Inline title, without its line ending.
        title: Markup,
        /// Optional trailing label key without its delimiters.
        label: Option<Span>,
    },
    /// Recursively formatted inline content.
    Styled(Style, Markup),
    /// Literal inline code after decoding the source language's escapes.
    Code(String),
    /// Consecutive items of the same kind.
    List(ListKind, Vec<ListItem>),
    /// Literal relative image path and optional integer percentage width.
    Image {
        /// No traversal or TeX-active path components.
        path: Span,
        /// Percentage of the current line width.
        width: Option<u8>,
    },
    /// Literal key that can refer to an object outside the selected files.
    Reference {
        /// Identifier without its introducer or group.
        key: Span,
        /// LaTeX specifies the class. Typst uses the configured citation keys.
        citation: Option<bool>,
    },
}

/// A declaration owns its body. Uses refer to the name without expansion.
#[derive(Debug)]
pub enum Value {
    /// Registered unary helper applied in code mode to an inline equation.
    Applied(Box<Math>),
    /// Inline formula used by name in math or with a hash in prose.
    Formula(Box<Math>),
    /// Unsigned math value with its original leading zeros.
    Integer(Span),
    /// Nonempty inline markup inside a content block.
    Content(Markup),
}

/// A labeled, top-placed float with a separately maintained body.
#[derive(Debug)]
pub struct Float {
    /// Reversible path and environment choice.
    pub target: FloatTarget,
    /// Editable inline markup.
    pub caption: Markup,
    /// Literal key belonging to the wrapper.
    pub label: Span,
    /// Line ending used by the structural lines.
    pub newline: &'static str,
}
