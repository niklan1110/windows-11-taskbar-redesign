//! Hand-rolled calculator: tokenizer + shunting-yard over `f64`.
//! Operators `+ - * / % ^` (power is right-associative), unary minus, and
//! parentheses. No external calc crate (scaffold constraint).

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CalcError {
    #[error("empty expression")]
    Empty,
    #[error("unexpected character '{0}'")]
    UnexpectedChar(char),
    #[error("unbalanced parentheses")]
    UnbalancedParens,
    #[error("invalid expression")]
    InvalidExpression,
    #[error("division by zero")]
    DivisionByZero,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Num(f64),
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
    Neg,
    LParen,
    RParen,
}

impl Token {
    /// Precedence: `+ -` 1, `* / %` 2, unary `-` and `^` share 4
    /// (right-associative) so `2^-3` evaluates and `-2^2 == -4`.
    fn precedence(&self) -> u8 {
        match self {
            Token::Add | Token::Sub => 1,
            Token::Mul | Token::Div | Token::Rem => 2,
            Token::Neg | Token::Pow => 4,
            _ => 0,
        }
    }

    fn is_right_assoc(&self) -> bool {
        matches!(self, Token::Pow | Token::Neg)
    }
}

fn tokenize(src: &str) -> Result<Vec<Token>, CalcError> {
    let bytes = src.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i] as char;
        match c {
            ' ' | '\t' | '\n' | '\r' => i += 1,
            '0'..='9' | '.' => {
                let start = i;
                let mut dots = 0;
                while i < bytes.len() && matches!(bytes[i] as char, '0'..='9' | '.') {
                    if bytes[i] == b'.' {
                        dots += 1;
                    }
                    i += 1;
                }
                if dots > 1 {
                    return Err(CalcError::InvalidExpression);
                }
                let text = &src[start..i];
                let n: f64 = text.parse().map_err(|_| CalcError::InvalidExpression)?;
                tokens.push(Token::Num(n));
            }
            '+' | '-' | '*' | '/' | '%' | '^' | '(' | ')' => {
                let tok = match c {
                    '+' => Token::Add,
                    '-' => Token::Sub,
                    '*' => Token::Mul,
                    '/' => Token::Div,
                    '%' => Token::Rem,
                    '^' => Token::Pow,
                    '(' => Token::LParen,
                    _ => Token::RParen,
                };
                // `+`/`-` at operand position are unary (we drop unary plus)
                let unary_pos = tokens.last().is_none_or(|t| {
                    matches!(
                        t,
                        Token::Add
                            | Token::Sub
                            | Token::Mul
                            | Token::Div
                            | Token::Rem
                            | Token::Pow
                            | Token::LParen
                    )
                });
                match tok {
                    Token::Sub if unary_pos => tokens.push(Token::Neg),
                    Token::Add if unary_pos => {}
                    _ => tokens.push(tok),
                }
                i += 1;
            }
            _ => return Err(CalcError::UnexpectedChar(c)),
        }
    }
    Ok(tokens)
}

fn apply(token: Token, out: &mut Vec<f64>) -> Result<(), CalcError> {
    let pop = |out: &mut Vec<f64>| -> Result<f64, CalcError> {
        out.pop().ok_or(CalcError::InvalidExpression)
    };
    let value = match token {
        Token::Neg => -pop(out)?,
        Token::Add => pop(out)? + pop(out)?,
        Token::Sub => {
            let b = pop(out)?;
            let a = pop(out)?;
            a - b
        }
        Token::Mul => pop(out)? * pop(out)?,
        Token::Div => {
            let b = pop(out)?;
            let a = pop(out)?;
            if b == 0.0 {
                return Err(CalcError::DivisionByZero);
            }
            a / b
        }
        Token::Rem => {
            let b = pop(out)?;
            let a = pop(out)?;
            if b == 0.0 {
                return Err(CalcError::DivisionByZero);
            }
            a % b
        }
        Token::Pow => {
            let b = pop(out)?;
            let a = pop(out)?;
            a.powf(b)
        }
        _ => return Err(CalcError::InvalidExpression),
    };
    out.push(value);
    Ok(())
}

/// Evaluate an arithmetic expression, e.g. `3*(4+2)^2` → `108`.
pub fn eval(src: &str) -> Result<f64, CalcError> {
    let tokens = tokenize(src)?;
    if tokens.is_empty() {
        return Err(CalcError::Empty);
    }

    let mut output: Vec<f64> = Vec::new();
    let mut ops: Vec<Token> = Vec::new();
    for tok in tokens {
        match tok {
            Token::Num(n) => output.push(n),
            Token::LParen => ops.push(tok),
            Token::RParen => {
                while let Some(top) = ops.last() {
                    if *top == Token::LParen {
                        break;
                    }
                    let op = ops.pop().expect("checked non-empty");
                    apply(op, &mut output)?;
                }
                if ops.pop() != Some(Token::LParen) {
                    return Err(CalcError::UnbalancedParens);
                }
            }
            op => {
                while let Some(&top) = ops.last() {
                    if top == Token::LParen {
                        break;
                    }
                    let should_pop = if op.is_right_assoc() {
                        top.precedence() > op.precedence()
                    } else {
                        top.precedence() >= op.precedence()
                    };
                    if !should_pop || top.precedence() == 0 {
                        break;
                    }
                    let popped = ops.pop().expect("checked non-empty");
                    apply(popped, &mut output)?;
                }
                ops.push(op);
            }
        }
    }
    while let Some(op) = ops.pop() {
        if op == Token::LParen {
            return Err(CalcError::UnbalancedParens);
        }
        apply(op, &mut output)?;
    }

    if output.len() != 1 {
        return Err(CalcError::InvalidExpression);
    }
    let result = output[0];
    if !result.is_finite() {
        return Err(CalcError::InvalidExpression);
    }
    Ok(result)
}

/// Cheap check used by the search pipeline to decide whether the query is an
/// expression at all.
pub fn looks_like_expression(q: &str) -> bool {
    let t = q.trim();
    !t.is_empty()
        && t.chars()
            .all(|c| c.is_ascii_digit() || ".+-*/%^() \t".contains(c))
        && t.chars().any(|c| c.is_ascii_digit())
        && t.chars().any(|c| "+-*/%^".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(expr: &str) -> f64 {
        eval(expr).unwrap_or_else(|e| panic!("{expr}: {e}"))
    }

    #[test]
    fn smoke_expression_from_the_demo() {
        assert_eq!(ok("3*(4+2)^2"), 108.0);
        assert_eq!(ok(" 3 * ( 4 + 2 ) ^ 2 "), 108.0);
    }

    #[test]
    fn precedence_and_associativity() {
        assert_eq!(ok("2+3*4"), 14.0);
        assert_eq!(ok("(2+3)*4"), 20.0);
        assert_eq!(ok("2^3^2"), 512.0, "^ is right-associative");
        assert_eq!(ok("-2^2"), -4.0, "negation binds looser than ^");
        assert_eq!(ok("(-2)^2"), 4.0);
        assert_eq!(ok("2^-3"), 0.125);
        assert_eq!(ok("10-4-3"), 3.0, "- is left-associative");
    }

    #[test]
    fn unary_minus_and_plus() {
        assert_eq!(ok("-2+3"), 1.0);
        assert_eq!(ok("+-5"), -5.0);
        assert_eq!(ok("3*-2"), -6.0);
        assert_eq!(ok("-(2+3)*2"), -10.0);
    }

    #[test]
    fn modulo_and_fractions() {
        assert_eq!(ok("10%3"), 1.0);
        assert_eq!(ok("7/2"), 3.5);
        assert!((ok("0.1+0.2") - 0.3).abs() < 1e-12);
    }

    #[test]
    fn errors() {
        assert_eq!(eval(""), Err(CalcError::Empty));
        assert_eq!(eval("10/0"), Err(CalcError::DivisionByZero));
        assert_eq!(eval("10%0"), Err(CalcError::DivisionByZero));
        assert_eq!(eval("(1+2"), Err(CalcError::UnbalancedParens));
        assert_eq!(eval("1+2)"), Err(CalcError::UnbalancedParens));
        assert_eq!(eval("1 2"), Err(CalcError::InvalidExpression));
        assert_eq!(eval("1+"), Err(CalcError::InvalidExpression));
        assert_eq!(eval("1a+2"), Err(CalcError::UnexpectedChar('a')));
        assert_eq!(eval("1..2"), Err(CalcError::InvalidExpression));
    }

    #[test]
    fn expression_detector_only_admits_calculator_queries() {
        assert!(looks_like_expression("3*(4+2)^2"));
        assert!(looks_like_expression("-2+3"));
        assert!(!looks_like_expression("chrome"));
        assert!(!looks_like_expression("10 km to mi"));
        assert!(!looks_like_expression("C:"));
    }
}
