use super::{Diagnostic, Token, TokenKind};
use winnow::{
    ModalResult, Parser,
    combinator::{alt, repeat},
    token::{any, one_of, take_while},
};

fn quoted(input: &mut &str) -> ModalResult<TokenKind> {
    let quote = one_of(['"', '\'']).parse_next(input)?;
    repeat::<_, _, (), _, _>(0.., alt((('\\', any).void(), take_while(1.., |c| c != quote && c != '\\').void())))
        .parse_next(input)?;
    if let Some(tail) = input.strip_prefix(quote) {
        *input = tail;
        Ok(TokenKind::Quoted)
    } else {
        *input = "";
        Ok(TokenKind::Invalid)
    }
}

fn next(input: &mut &str) -> ModalResult<TokenKind> {
    alt((
        quoted,
        alt(["!=", "!~", ">=", "<=", "=", "~", "<", ">", "!", "&&", "||"]).value(TokenKind::Operator),
        one_of(['(', ')', ',']).value(TokenKind::Punctuation),
        take_while(1.., |c: char| !c.is_whitespace() && !"()=,~<>!&|\"'".contains(c))
            .map(|s: &str| if s.parse::<i64>().is_ok() { TokenKind::Number } else { TokenKind::Word }),
        any.value(TokenKind::Invalid),
    ))
    .parse_next(input)
}

pub(super) fn tokenize(source: &str, diagnostics: &mut Vec<Diagnostic>) -> Vec<Token> {
    let mut input = source.trim_start();
    let mut tokens = Vec::new();
    while !input.is_empty() {
        let start = source.len() - input.len();
        let kind = next(&mut input).expect("fallback consumes any character");
        let span = start..source.len() - input.len();
        if kind == TokenKind::Invalid {
            let message =
                if source[start..].starts_with(['"', '\'']) { "Unterminated string" } else { "Unexpected character" };
            diagnostics.push(Diagnostic { span: span.clone(), message });
        }
        tokens.push(Token { kind, span });
        input = input.trim_start();
    }
    tokens
}
