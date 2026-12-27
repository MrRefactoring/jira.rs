use std::ops::Range;

mod grammar;
mod lexer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Kind {
    Query,
    Or,
    And,
    Not,
    Group,
    Comparison,
    Field,
    Operator,
    Literal,
    Function,
    List,
    Predicate,
    OrderBy,
    SortKey,
    Direction,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub kind: Kind,
    pub span: Range<usize>,
    pub children: Vec<Node>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenKind {
    Word,
    Quoted,
    Number,
    Operator,
    Keyword,
    Field,
    Function,
    Punctuation,
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub span: Range<usize>,
    pub message: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Expected {
    Field,
    Operator,
    Value,
    Predicate,
    Connector,
    Direction,
    By,
    In,
    Empty,
    Separator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Completion<'a> {
    pub expected: Expected,
    pub field: Option<&'a str>,
    pub predicate: Option<&'a str>,
    pub replace: Range<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Copy, Debug)]
struct Context {
    expected: Expected,
    field: Option<usize>,
    predicate: Option<usize>,
}

#[derive(Debug)]
pub struct Parsed<'a> {
    source: &'a str,
    root: Node,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
    contexts: Vec<Context>,
}

pub fn parse(source: &str) -> Parsed<'_> {
    grammar::parse(source)
}

impl<'a> Parsed<'a> {
    pub fn source(&self) -> &'a str {
        self.source
    }
    pub fn root(&self) -> &Node {
        &self.root
    }
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub fn completion_context(&self, byte: usize) -> Option<Completion<'a>> {
        if !self.source.is_char_boundary(byte) {
            return None;
        }
        let mut i = self.tokens.partition_point(|t| t.span.end <= byte);
        if i > 0 {
            let prev = &self.tokens[i - 1];
            if prev.span.end == byte
                && !matches!(prev.kind, TokenKind::Punctuation | TokenKind::Operator)
                && self.tokens.get(i).is_none_or(|t| t.span.start != byte || t.kind == TokenKind::Punctuation)
            {
                i -= 1;
            }
        }
        let Context { expected, field, predicate } = self.contexts[i];
        let replace = self
            .tokens
            .get(i)
            .filter(|t| t.span.start <= byte && t.kind != TokenKind::Punctuation)
            .map_or(byte..byte, |t| t.span.clone());
        let text = |index: usize| &self.source[self.tokens[index].span.clone()];
        Some(Completion { expected, field: field.map(text), predicate: predicate.map(text), replace })
    }

    pub fn position(&self, byte: usize) -> Option<Position> {
        let prefix = self.source.get(..byte)?;
        let line = prefix.bytes().filter(|&b| b == b'\n').count();
        let column = prefix.rsplit('\n').next()?.chars().count();
        Some(Position { line, column })
    }

    pub fn byte_at(&self, position: Position) -> Option<usize> {
        let mut lines = self.source.split('\n');
        let mut start = 0;
        for _ in 0..position.line {
            start += lines.next()?.len() + 1;
        }
        offset(lines.next()?, position.column, |_| 1).map(|col| start + col)
    }

    pub fn char_offset(&self, byte: usize) -> Option<usize> {
        Some(self.source.get(..byte)?.chars().count())
    }
    pub fn byte_from_chars(&self, chars: usize) -> Option<usize> {
        offset(self.source, chars, |_| 1)
    }
    pub fn utf16_offset(&self, byte: usize) -> Option<usize> {
        Some(self.source.get(..byte)?.encode_utf16().count())
    }
    pub fn byte_from_utf16(&self, units: usize) -> Option<usize> {
        offset(self.source, units, char::len_utf16)
    }
}

fn offset(s: &str, mut units: usize, width: impl Fn(char) -> usize) -> Option<usize> {
    for (byte, c) in s.char_indices() {
        if units == 0 {
            return Some(byte);
        }
        units = units.checked_sub(width(c))?;
    }
    (units == 0).then_some(s.len())
}
