use super::{Context, Diagnostic, Expected, Kind, Node, Parsed, Token, TokenKind, lexer};

struct Parser<'a> {
    source: &'a str,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
    contexts: Vec<Context>,
    i: usize,
    field: Option<usize>,
    predicate: Option<usize>,
    hint: Option<Expected>,
}

pub(super) fn parse(source: &str) -> Parsed<'_> {
    let mut diagnostics = Vec::new();
    let tokens = lexer::tokenize(source, &mut diagnostics);
    let mut p =
        Parser { source, tokens, diagnostics, contexts: vec![], i: 0, field: None, predicate: None, hint: None };
    let mut children = Vec::new();
    if !p.end() && !p.at("ORDER") {
        children.push(p.expression(0));
    }
    if p.at("ORDER") {
        children.push(p.order());
    }
    if !p.end() {
        p.error("Unexpected trailing input");
        children.push(p.skip());
    }
    p.context(if p.i == 0 { Expected::Field } else { Expected::Connector });
    let root = Node { kind: Kind::Query, span: 0..source.len(), children };
    Parsed { source, root, tokens: p.tokens, diagnostics: p.diagnostics, contexts: p.contexts }
}

impl Parser<'_> {
    fn end(&self) -> bool {
        self.i == self.tokens.len()
    }
    fn text(&self) -> &str {
        self.tokens.get(self.i).map_or("", |t| &self.source[t.span.clone()])
    }
    fn at(&self, s: &str) -> bool {
        self.text().eq_ignore_ascii_case(s)
    }
    fn one(&self, words: &[&str]) -> bool {
        words.iter().any(|w| self.at(w))
    }
    fn boundary(&self) -> bool {
        self.end() || self.one(&["AND", "OR", "&&", "||", ")", "ORDER"])
    }
    fn name(&self) -> bool {
        !self.boundary()
            && self
                .tokens
                .get(self.i)
                .is_some_and(|t| matches!(t.kind, TokenKind::Word | TokenKind::Quoted | TokenKind::Number))
    }
    fn start(&self) -> usize {
        self.tokens.get(self.i).map_or(self.source.len(), |t| t.span.start)
    }
    fn node(&self, kind: Kind, start: usize, children: Vec<Node>) -> Node {
        let end = if self.i == 0 { start } else { self.tokens[self.i - 1].span.end.max(start) };
        Node { kind, span: start..end, children }
    }
    fn error(&mut self, message: &'static str) {
        let span = self.tokens.get(self.i).map_or(self.source.len()..self.source.len(), |t| t.span.clone());
        self.diagnostics.push(Diagnostic { span, message });
    }
    fn context(&mut self, expected: Expected) {
        self.contexts.push(Context {
            expected: self.hint.take().unwrap_or(expected),
            field: self.field,
            predicate: self.predicate,
        });
    }
    fn bump(&mut self, expected: Expected, kind: Option<TokenKind>) {
        self.context(expected);
        if let Some(kind) = kind {
            self.tokens[self.i].kind = kind;
        }
        self.i += 1;
        if expected == Expected::Connector {
            self.predicate = None;
        }
    }
    fn keyword(&mut self, expected: Expected) {
        self.bump(expected, Some(TokenKind::Keyword));
    }
    fn skip(&mut self) -> Node {
        let start = self.start();
        while !self.end() {
            self.bump(Expected::Connector, None);
        }
        self.node(Kind::Error, start, vec![])
    }
    fn expression(&mut self, depth: usize) -> Node {
        let start = self.start();
        let first = self.conjunction(depth);
        if !self.one(&["OR", "||"]) {
            return first;
        }
        let mut children = vec![first];
        while self.one(&["OR", "||"]) {
            self.keyword(Expected::Connector);
            children.push(self.conjunction(depth));
        }
        self.node(Kind::Or, start, children)
    }
    fn conjunction(&mut self, depth: usize) -> Node {
        let start = self.start();
        let mut children = vec![self.unary(depth)];
        loop {
            if self.one(&["AND", "&&"]) {
                self.keyword(Expected::Connector);
                children.push(self.unary(depth));
            } else if self.boundary() {
                break;
            } else {
                let bad = self.start();
                self.error("Expected AND, OR or ORDER BY");
                while !self.boundary() {
                    self.bump(Expected::Connector, None);
                }
                children.push(self.node(Kind::Error, bad, vec![]));
            }
        }
        if children.len() == 1 { children.pop().unwrap() } else { self.node(Kind::And, start, children) }
    }
    fn unary(&mut self, depth: usize) -> Node {
        self.field = None;
        self.predicate = None;
        let start = self.start();
        if depth >= 64 {
            self.error("Nesting limit reached");
            return self.skip();
        }
        if self.one(&["NOT", "!"]) {
            self.keyword(Expected::Field);
            let expr = self.unary(depth + 1);
            return self.node(Kind::Not, start, vec![expr]);
        }
        if self.at("(") {
            self.bump(Expected::Field, None);
            let expr = self.expression(depth + 1);
            self.close();
            return self.node(Kind::Group, start, vec![expr]);
        }
        self.comparison(depth)
    }
    fn close(&mut self) {
        if self.at(")") {
            self.bump(Expected::Separator, None);
        } else {
            self.hint.get_or_insert(Expected::Separator);
            self.error("Expected closing parenthesis");
        }
    }
    fn field(&mut self) -> Node {
        let start = self.start();
        self.field = None;
        self.predicate = None;
        if !self.name() {
            self.hint.get_or_insert(Expected::Field);
            self.error("Expected a field");
            return self.node(Kind::Error, start, vec![]);
        }
        let index = self.i;
        self.bump(Expected::Field, Some(TokenKind::Field));
        self.field = Some(index);
        self.node(Kind::Field, start, vec![])
    }
    fn comparison(&mut self, depth: usize) -> Node {
        let start = self.start();
        let field = self.field();
        if field.kind == Kind::Error {
            return field;
        }
        let mut children = vec![field];
        let op = self.start();
        let changed = self.at("CHANGED");
        let was = self.at("WAS");
        let is = self.at("IS");
        let mut list = false;
        if was || is || self.one(&["IN", "NOT"]) {
            if was || is {
                self.keyword(Expected::Operator);
            }
            let negated = self.at("NOT");
            if negated {
                self.keyword(Expected::Operator);
            }
            if !is && self.at("IN") {
                list = true;
                self.keyword(if negated { Expected::In } else { Expected::Operator });
            } else if !was && !is {
                self.hint.get_or_insert(Expected::In);
                self.error("Expected IN after NOT");
            }
        } else if changed || self.one(&["=", "!=", "<", ">", "<=", ">=", "~", "!~"]) {
            self.bump(Expected::Operator, Some(TokenKind::Operator));
        } else {
            self.hint.get_or_insert(Expected::Operator);
            self.error("Expected a comparison operator");
            return self.node(Kind::Comparison, start, children);
        }
        children.push(self.node(Kind::Operator, op, vec![]));
        if is {
            let at = self.start();
            if self.one(&["EMPTY", "NULL"]) {
                self.keyword(Expected::Empty);
                children.push(self.node(Kind::Literal, at, vec![]));
            } else {
                self.hint.get_or_insert(Expected::Empty);
                self.error("Expected EMPTY or NULL");
            }
        } else if !changed {
            let value = self.value(depth, list);
            if list && !matches!(value.kind, Kind::List | Kind::Function | Kind::Error) {
                self.diagnostics
                    .push(Diagnostic { span: value.span.clone(), message: "Expected a list or function after IN" });
            }
            children.push(value);
        }
        if changed || was {
            while self.one(&["AFTER", "BEFORE", "BY", "DURING", "ON"]) || (changed && self.one(&["FROM", "TO"])) {
                let at = self.start();
                let during = self.at("DURING");
                self.predicate = None;
                self.keyword(Expected::Predicate);
                self.predicate = Some(self.i - 1);
                let value = self.value(depth, during);
                if during && (value.kind != Kind::List || value.children.len() != 2) {
                    self.diagnostics
                        .push(Diagnostic { span: value.span.clone(), message: "Expected two dates after DURING" });
                }
                children.push(self.node(Kind::Predicate, at, vec![value]));
            }
            if self.end() || !self.boundary() {
                if self.hint.is_none() {
                    self.predicate = None;
                }
                self.hint.get_or_insert(Expected::Predicate);
            }
        }
        self.node(Kind::Comparison, start, children)
    }
    fn value(&mut self, depth: usize, list: bool) -> Node {
        let start = self.start();
        if depth >= 64 {
            self.error("Nesting limit reached");
            return self.skip();
        }
        let kind = if list && self.at("(") {
            Kind::List
        } else if self.name() {
            let index = self.i;
            self.bump(Expected::Value, None);
            if !self.at("(") {
                return self.node(Kind::Literal, start, vec![]);
            }
            self.tokens[index].kind = TokenKind::Function;
            Kind::Function
        } else {
            self.hint.get_or_insert(Expected::Value);
            self.error("Expected a value");
            return self.node(Kind::Error, start, vec![]);
        };
        self.bump(Expected::Value, None);
        let mut args = Vec::new();
        if kind == Kind::List || !self.at(")") {
            loop {
                args.push(self.value(depth + 1, false));
                if !self.at(",") {
                    break;
                }
                self.bump(Expected::Separator, None);
            }
        }
        self.close();
        self.node(kind, start, args)
    }
    fn order(&mut self) -> Node {
        let start = self.start();
        self.keyword(Expected::Connector);
        if self.at("BY") {
            self.keyword(Expected::By);
        } else {
            self.hint.get_or_insert(Expected::By);
            self.error("Expected BY after ORDER");
        }
        let mut keys = vec![];
        loop {
            let at = self.start();
            let mut key = vec![self.field()];
            if !self.at(",") {
                self.hint.get_or_insert(Expected::Direction);
            }
            if self.one(&["ASC", "DESC"]) {
                let direction = self.start();
                self.keyword(Expected::Direction);
                key.push(self.node(Kind::Direction, direction, vec![]));
            }
            keys.push(self.node(Kind::SortKey, at, key));
            if !self.at(",") {
                break;
            }
            self.bump(Expected::Separator, None);
        }
        self.node(Kind::OrderBy, start, keys)
    }
}
