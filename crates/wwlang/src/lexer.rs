use crate::{Error, Span};

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Identifier(String),
    Number(String),
    String(String),
    Keyword(&'static str),
    Symbol(&'static str),
    Eof,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

const KEYWORDS: &[&str] = &[
    "local", "const", "funct", "obj", "if", "else", "elseif", "for", "while", "repeat", "until",
    "return", "break", "continue", "true", "false", "nil", "and", "or", "not", "import", "as",
    "in", "is", "notin", "type", "enum", "switch", "case", "default", "try", "catch", "throw",
    "defer", "self", "static", "async", "await",
];
const SYMBOLS: &[&str] = &[
    "..=", "+=", "-=", "*=", "/=", "%=", "==", "!=", "<=", ">=", "..", "&&", "||", "->", "=", "+",
    "-", "*", "/", "%", "<", ">", "!", ".",…3746 tokens truncated…         return Err(self.error("expected catch after try block"));
            }
            self.expect_sym("(")?;
            let name = self.ident()?;
            self.expect_sym(")")?;
            self.expect_sym("{")?;
            let handler = self.block_until("}")?;
            return Ok(Stmt::TryCatch {
                body,
                name,
                handler,
            });
        }
        if self.eat_kw("defer") {
            let value = self.expr(0)?;
            self.expect_sym(";")?;
            return Ok(Stmt::Defer {
                value,
                id: span.start,
            });
        }
        if self.eat_kw("async") {
            if !self.eat_kw("funct") {
                return Err(self.error("expected funct after async"));
            }
            let method = self.method_tail(false)?;
            return Ok(Stmt::Function {
                name: method.name,
                params: method.params,
                body: method.body,
                is_async: true,
            });
        }
        if self.eat_kw("import") {
            let module = self.ident()?;
            let alias = if self.eat_kw("as") {
                Some(self.ident()?)
            } else {
                None
            };
            self.expect_sym(";")?;
            return Ok(Stmt::Import { module, alias });
        }
        if self.eat_kw("enum") {
            let name = self.ident()?;
            self.expect_sym("{")?;
            let mut variants = Vec::new();
            while !self.is_sym("}") && self.token().kind != TokenKind::Eof {
                variants.push(self.ident()?);
                if !self.eat_sym(",") && !self.is_sym("}") {
                    return Err(self.error("expected ',' or '}' in enum"));
                }
            }
            self.expect_sym("}")?;
            self.eat_sym(";");
            return Ok(Stmt::Enum { name, variants });
        }
        if self.eat_kw("type") {
            let name = self.ident()?;
            self.expect_sym("=")?;
            let target = self.ident()?;
            self.expect_sym(";")?;
            return Ok(Stmt::TypeAlias { name, target });
        }
        if self.eat_kw("throw") {
            let value = self.expr(0)?;
            self.expect_sym(";")?;
            return Ok(Stmt::Throw(value));
        }
        if self.eat_kw("local") || self.eat_kw("const") {
            let constant = matches!(&self.tokens[self.pos - 1].kind, TokenKind::Keyword("const"));
            let name = self.ident()?;
            self.expect_sym("=")?;
            let value = self.expr(0)?;
            self.expect_sym(";")?;
            return Ok(Stmt::Local {
                name,
                value,
                constant,
                span,
            });
        }
        if self.eat_kw("funct") {
            let method = self.method_tail(false)?;
            return Ok(Stmt::Function {
                name: method.name,
                params: method.params,
                body: method.body,
                is_async: false,
            });
        }
        if self.eat_kw("if") {
            self.expect_sym("(")?;
            let condition = self.expr(0)?;
            self.expect_sym(")")?;
            self.expect_sym("{")?;
            let yes = self.block_until("}")?;
            let no = if self.eat_kw("elseif") {
                vec![self.parse_if_tail()?]
            } else if self.eat_kw("else") {
                self.expect_sym("{")?;
                self.block_until("}")?
            } else {
                Vec::new()
            };
            return Ok(Stmt::If { condition, yes, no });
        }
        if self.eat_kw("while") {
            self.expect_sym("(")?;
            let condition = self.expr(0)?;
            self.expect_sym(")")?;
            self.expect_sym("{")?;
            return Ok(Stmt::While {
                condition,
                body: self.block_until("}")?,
            });
        }
        if self.eat_kw("repeat") {
            self.expect_sym("{")?;
            let body = self.block_until("}")?;
            if !self.eat_kw("until") {
                return Err(self.error("expected 'until' after repeat block"));
            }
            self.expect_sym("(")?;
            let condition = self.expr(0)?;
            self.expect_sym(")")?;
            self.expect_sym(";")?;
            return Ok(Stmt::Repeat { body, condition });
        }
        if self.eat_kw("for") {
            self.expect_sym("(")?;
            let name = self.ident()?;
            if !self.eat_kw("in") {
                return Err(self.error("expected 'in' in range loop"));
            }
            let start = self.expr(0)?;
            self.expect_sym("..")?;
            let end = self.expr(0)?;
            self.expect_sym(")")?;
            self.expect_sym("{")?;
            return Ok(Stmt::ForRange {
                name,
                start,
                end,
                body: self.block_until("}")?,
            });
        }
        if self.eat_kw("break") {
            self.expect_sym(";")?;
            return Ok(Stmt::Break);
        }
        if self.eat_kw("continue") {
            self.expect_sym(";")?;
            return Ok(Stmt::Continue);
        }
        if self.eat_kw("switch") {
            self.expect_sym("(")?;
            let value = self.expr(0)?;
            self.expect_sym(")")?;
            self.expect_sym("{")?;
            let mut cases = Vec::new();
            let mut default = Vec::new();
            while !self.is_sym("}") && self.token().kind != TokenKind::Eof {
                if self.eat_kw("case") {
                    let key = self.expr(0)?;
                    self.expect_sym(":")?;
                    let mut body = Vec::new();
                    while !self.is_kw("case") && !self.is_kw("default") && !self.is_sym("}") {
                        body.push(self.stmt()?);
                    }
                    cases.push((key, body));
                } else if self.eat_kw("default") {
                    self.expect_sym(":")?;
                    while !self.is_kw("case") && !self.is_sym("}") {
                        default.push(self.stmt()?);
                    }
                } else {
                    return Err(self.error("expected 'case' or 'default' in switch"));
                }
            }
            self.expect_sym("}")?;
            return Ok(Stmt::Switch {
                value,
                cases,
                default,
            });
        }
        if self.eat_kw("return") {
            let value = if self.is_sym(";") {
                None
            } else {
                Some(self.expr(0)?)
            };
            self.expect_sym(";")?;
            return Ok(Stmt::Return(value));
        }
        let e = self.expr(0)?;
        if let TokenKind::Symbol(op @ ("=" | "+=" | "-=" | "*=" | "/=" | "%=")) = &self.token().kind
        {
            let op = (*op).to_string();
            self.pos += 1;
            let value = self.expr(0)?;
            self.expect_sym(";")?;
            return Ok(Stmt::Assign {
                target: e,
                op,
                value,
            });
        }
        self.expect_sym(";")?;
        Ok(Stmt::Expr(e))
    }
    fn method_tail(&mut self, is_static: bool) -> Result<Method, Error> {
        let name = self.ident()?;
        self.expect_sym("(")?;
        let mut params = Vec::new();
        if !self.is_sym(")") {
            loop {
                params.push(self.parameter()?);
                if !self.eat_sym(",") {
                    break;
                }
            }
        }
        self.expect_sym(")")?;
        self.expect_sym("{")?;
        Ok(Method {
            name,
            params,
            body: self.block_until("}")?,
            is_static,
        })
    }
    fn parse_if_tail(&mut self) -> Result<Stmt, Error> {
        self.expect_sym("(")?;
        let condition = self.expr(0)?;
        self.expect_sym(")")?;
        self.expect_sym("{")?;
        let yes = self.block_until("}")?;
        let no = if self.eat_kw("elseif") {
            vec![self.parse_if_tail()?]
        } else if self.eat_kw("else") {
            self.expect_sym("{")?;
            self.block_until("}")?
        } else {
            Vec::new()
        };
        Ok(Stmt::If { condition, yes, no })
    }
    fn expr(&mut self, min: u8) -> Result<Expr, Error> {
        let mut left =
            if self.eat_sym("!") || self.eat_kw("not") || self.eat_kw("await") || self.eat_sym("-")
            {
                let op = match &self.tokens[self.pos - 1].kind {
                    TokenKind::Symbol(s) => s.to_string(),
                    TokenKind::Keyword(s) => s.to_string(),
                    _ => unreachable!(),
                };
                Expr::Unary {
                    op,
                    value: Box::new(self.expr(7)?),
                }
            } else {
                self.primary()?
            };
        loop {
            if self.is_sym(".") {
                self.pos += 1;
                left = Expr::Member {
                    object: Box::new(left),
                    name: self.ident()?,
                };
                continue;
            }
            if self.eat_sym("[") {
                let index = self.expr(0)?;
                self.expect_sym("]")?;
                left = Expr::Index {
                    object: Box::new(left),
                    index: Box::new(index),
                };
                continue;
            }
            if self.eat_sym("(") {
                let mut args = Vec::new();
                if !self.is_sym(")") {
                    loop {
                        args.push(self.expr(0)?);
                        if !self.eat_sym(",") {
                            break;
                        }
                    }
                }
                self.expect_sym(")")?;
                left = Expr::Call {
                    callee: Box::new(left),
                    args,
                };
                continue;
            }
            let (op, prec) = match &self.token().kind {
                TokenKind::Symbol(s) => match *s {
                    "||" => (*s, 1),
                    "&&" => (*s, 2),
                    "==" | "!=" | "<" | ">" | "<=" | ">=" => (*s, 3),
                    "+" | "-" => (*s, 4),
                    "*" | "/" | "%" => (*s, 5),
                    _ => break,
                },
                TokenKind::Keyword(s) if *s == "or" => (*s, 1),
                TokenKind::Keyword(s) if *s == "and" => (*s, 2),
                TokenKind::Keyword(s) if *s == "is" || *s == "in" || *s == "notin" => (*s, 3),
                _ => break,
            };
            if prec < min {
                break;
            }
            self.pos += 1;
            let right = self.expr(prec + 1)?;
            left = Expr::Binary {
                left: Box::new(left),
                op: op.into(),
                right: Box::new(right),
            };
        }
        Ok(left)
    }
    fn primary(&mut self) -> Result<Expr, Error> {
        let t = self.token().clone();
        self.pos += 1;
        Ok(match t.kind {
            TokenKind::Number(n) => Expr::Number(n),
            TokenKind::String(s) => Expr::String(s),
            TokenKind::Identifier(n) => Expr::Name(n),
            TokenKind::Keyword("true") => Expr::Bool(true),
            TokenKind::Keyword("false") => Expr::Bool(false),
            TokenKind::Keyword("nil") => Expr::Nil,
            TokenKind::Keyword("self") => Expr::Name("self".into()),
            TokenKind::Symbol("(") => {
                let e = self.expr(0)?;
                self.expect_sym(")")?;
                e
            }
            TokenKind::Symbol("[") => {
                let mut items = Vec::new();
                if !self.is_sym("]") {
                    loop {
                        items.push(self.expr(0)?);
                        if !self.eat_sym(",") {
                            break;
                        }
                    }
                }
                self.expect_sym("]")?;
                Expr::Array(items)
            }
            _ => {
                return Err(Error {
                    message: "expected expression".into(),
                    span: t.span,
                })
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;
    #[test]
    fn parses_declaration_function_and_condition() {
        let t = lex("local x = 1; funct f(a) { if (a > x) { print(a); } }").unwrap();
        let p = parse(&t).unwrap();
        assert_eq!(p.statements.len(), 2);
    }
    #[test]
    fn parses_range_while_and_repeat_until() {
        let t =
            lex("for (i in 0..3) { while (i < 2) { break; } } repeat { continue; } until (true);")
                .unwrap();
        let p = parse(&t).unwrap();
        assert!(matches!(p.statements[0], Stmt::ForRange { .. }));
        assert!(matches!(p.statements[1], Stmt::Repeat { .. }));
    }
    #[test]
    fn parses_elseif_chain() {
        let p = parse(&lex("if (true) {} elseif (false) {} else {}").unwrap()).unwrap();
        assert!(
            matches!(&p.statements[0], Stmt::If { no, .. } if matches!(no[0], Stmt::If { .. }))
        );
    }
    #[test]
    fn parses_import_alias_and_comparison_words() {
        let p = parse(&lex("import graphics as gfx; local ok = 4 is 4 and 4 notin 5;").unwrap())
            .unwrap();
        assert!(
            matches!(&p.statements[0], Stmt::Import { module, alias: Some(a) } if module == "graphics" && a == "gfx")
        );
    }
    #[test]
    fn parses_switch_cases_and_default() {
        let p = parse(&lex("switch (x) { case 1: print(1); break; default: print(0); }").unwrap())
            .unwrap();
        assert!(
            matches!(&p.statements[0], Stmt::Switch { cases, default, .. } if cases.len() == 1 && !default.is_empty())
        );
    }
    #[test]
    fn parses_array_literals_and_indexing() {
        let p = parse(&lex("local xs = [3, 5]; xs[0] += 1;").unwrap()).unwrap();
        assert!(
            matches!(&p.statements[0], Stmt::Local { value: Expr::Array(v), .. } if v.len() == 2)
        );
        assert!(matches!(
            &p.statements[1],
            Stmt::Assign {
                target: Expr::Index { .. },
                ..
            }
        ));
    }
    #[test]
    fn parses_enum_alias_and_throw() {
        let p = parse(&lex("enum Mode { Menu, Play }; type Score = int; throw \"bad\";").unwrap())
            .unwrap();
        assert!(matches!(&p.statements[0], Stmt::Enum { variants, .. } if variants.len() == 2));
        assert!(matches!(&p.statements[1], Stmt::TypeAlias { target, .. } if target == "int"));
        assert!(matches!(&p.statements[2], Stmt::Throw(_)));
    }
    #[test]
    fn recognizes_object_try_and_defer_constructs() {
        let p = parse(&lex("obj Player { local x = 0; funct move() { x += 1; } }; try { print(1); } catch (err) { print(err); } defer print(2);").unwrap()).unwrap();
        assert!(
            matches!(&p.statements[0], Stmt::Object { fields, methods, .. } if fields.len() == 1 && methods.len() == 1)
        );
        assert!(matches!(&p.statements[1], Stmt::TryCatch { .. }));
        assert!(matches!(&p.statements[2], Stmt::Defer { .. }));
    }
    #[test]
    fn parses_async_functions_and_await() {
        let p = parse(
            &lex("async funct answer() { return 42; } local value = await answer();").unwrap(),
        )
        .unwrap();
        assert!(matches!(
            &p.statements[0],
            Stmt::Function { is_async: true, .. }
        ));
        assert!(
            matches!(&p.statements[1], Stmt::Local { value: Expr::Unary { op, .. }, .. } if op == "await")
        );
    }
}
