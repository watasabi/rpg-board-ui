//! Motor de expressões: fórmulas como `"4d6kh3"`, `"@abl.for.mod + @prof"`.
//!
//! Gramática:
//! ```text
//! expr   := term (('+'|'-') term)*
//! term   := dice (('*'|'/') dice)*
//! dice   := unary ('d' unary ('kh' int | 'kl' int)?)?
//! unary  := '-' unary | atom
//! atom   := int | '@' path | ident '(' expr (',' expr)* ')' | '(' expr ')'
//! ```
//! `path` usa `[a-z0-9_.-]+`. Funções: `min`, `max`, `divup`. `/` é divisão inteira para baixo.

use std::fmt;

use rand::Rng;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Uma fórmula não avaliada, como `"1d8+@abl.for.mod"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, type = "string")]
pub struct Formula(pub String);

impl Formula {
    pub fn new(s: impl Into<String>) -> Self {
        Formula(s.into())
    }

    pub fn parse(&self) -> Result<Expr, ExprError> {
        parse(&self.0)
    }

    pub fn eval_int(&self, ctx: &dyn ExprCtx) -> Result<i64, ExprError> {
        self.parse()?.eval_int(ctx)
    }

    pub fn eval_roll(
        &self,
        ctx: &dyn ExprCtx,
        rng: &mut dyn RngCore,
        crit: bool,
    ) -> Result<RollResult, ExprError> {
        let expr = self.parse()?;
        let mut terms = Vec::new();
        let total = expr.eval_roll(ctx, rng, crit, &mut terms)?;
        Ok(RollResult {
            formula: self.0.clone(),
            total,
            terms,
        })
    }
}

impl fmt::Display for Formula {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Object-safe wrapper around `rand::Rng` so `Formula` methods can stay non-generic.
pub trait RngCore {
    fn gen_die(&mut self, sides: u32) -> u32;
}

impl<T: Rng> RngCore for T {
    fn gen_die(&mut self, sides: u32) -> u32 {
        self.gen_range(1..=sides)
    }
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum ExprError {
    #[error("erro de sintaxe em '{0}'")]
    Syntax(String),
    #[error("referência desconhecida: @{0}")]
    UnknownRef(String),
    #[error("dados não são permitidos neste contexto: {0}")]
    DiceInNumericContext(String),
    #[error("divisão por zero")]
    DivByZero,
}

/// Valor resolvido de uma referência `@path`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefValue {
    Int(i64),
    /// Um termo de dado simples, ex.: coluna de progressão `kind=dice` (`"3d6"`).
    Dice(u32, u32),
}

pub trait ExprCtx {
    fn get(&self, path: &str) -> Result<RefValue, ExprError>;
}

// ---------------------------------------------------------------- AST

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Int(i64),
    Ref(String),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Dice {
        count: Box<Expr>,
        sides: Box<Expr>,
        keep: Option<Keep>,
    },
    Call(String, Vec<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    High(u32),
    Low(u32),
}

impl Expr {
    pub fn eval_int(&self, ctx: &dyn ExprCtx) -> Result<i64, ExprError> {
        match self {
            Expr::Int(n) => Ok(*n),
            Expr::Ref(path) => match ctx.get(path)? {
                RefValue::Int(n) => Ok(n),
                RefValue::Dice(c, s) => Err(ExprError::DiceInNumericContext(format!(
                    "@{path} = {c}d{s}"
                ))),
            },
            Expr::Neg(e) => Ok(-e.eval_int(ctx)?),
            Expr::Add(a, b) => Ok(a.eval_int(ctx)? + b.eval_int(ctx)?),
            Expr::Sub(a, b) => Ok(a.eval_int(ctx)? - b.eval_int(ctx)?),
            Expr::Mul(a, b) => Ok(a.eval_int(ctx)? * b.eval_int(ctx)?),
            Expr::Div(a, b) => {
                let bv = b.eval_int(ctx)?;
                if bv == 0 {
                    return Err(ExprError::DivByZero);
                }
                Ok(a.eval_int(ctx)?.div_euclid(bv))
            }
            Expr::Dice { .. } => Err(ExprError::DiceInNumericContext(
                "termo de dado usado em contexto numérico".into(),
            )),
            Expr::Call(name, args) => {
                let vals = args
                    .iter()
                    .map(|a| a.eval_int(ctx))
                    .collect::<Result<Vec<_>, _>>()?;
                call_int(name, &vals)
            }
        }
    }

    pub fn eval_roll(
        &self,
        ctx: &dyn ExprCtx,
        rng: &mut dyn RngCore,
        crit: bool,
        terms: &mut Vec<RollTerm>,
    ) -> Result<i64, ExprError> {
        match self {
            Expr::Int(n) => Ok(*n),
            Expr::Ref(path) => match ctx.get(path)? {
                RefValue::Int(n) => Ok(n),
                RefValue::Dice(c, s) => Ok(roll_dice(rng, c, s, None, crit, terms)),
            },
            Expr::Neg(e) => Ok(-e.eval_roll(ctx, rng, crit, terms)?),
            Expr::Add(a, b) => {
                Ok(a.eval_roll(ctx, rng, crit, terms)? + b.eval_roll(ctx, rng, crit, terms)?)
            }
            Expr::Sub(a, b) => {
                Ok(a.eval_roll(ctx, rng, crit, terms)? - b.eval_roll(ctx, rng, crit, terms)?)
            }
            Expr::Mul(a, b) => Ok(a.eval_int_or_roll(ctx, rng, crit, terms)?
                * b.eval_int_or_roll(ctx, rng, crit, terms)?),
            Expr::Div(a, b) => {
                let bv = b.eval_int_or_roll(ctx, rng, crit, terms)?;
                if bv == 0 {
                    return Err(ExprError::DivByZero);
                }
                Ok(a.eval_int_or_roll(ctx, rng, crit, terms)?.div_euclid(bv))
            }
            Expr::Dice { count, sides, keep } => {
                let c = count.eval_int(ctx)? as u32;
                let s = sides.eval_int(ctx)? as u32;
                Ok(roll_dice(rng, c, s, *keep, crit, terms))
            }
            Expr::Call(name, args) => {
                // funções operam sobre valores já resolvidos (podem envolver rolagem)
                let vals = args
                    .iter()
                    .map(|a| a.eval_roll(ctx, rng, crit, terms))
                    .collect::<Result<Vec<_>, _>>()?;
                call_int(name, &vals)
            }
        }
    }

    /// Como `eval_roll`, mas usado para operandos de `*`/`/` que não deveriam
    /// normalmente ser dados (multiplicação por dado não é suportada pela gramática,
    /// mas refs numéricas e constantes precisam funcionar).
    fn eval_int_or_roll(
        &self,
        ctx: &dyn ExprCtx,
        rng: &mut dyn RngCore,
        crit: bool,
        terms: &mut Vec<RollTerm>,
    ) -> Result<i64, ExprError> {
        self.eval_roll(ctx, rng, crit, terms)
    }
}

fn call_int(name: &str, vals: &[i64]) -> Result<i64, ExprError> {
    match name {
        "min" => vals
            .iter()
            .copied()
            .min()
            .ok_or_else(|| ExprError::Syntax("min() sem argumentos".into())),
        "max" => vals
            .iter()
            .copied()
            .max()
            .ok_or_else(|| ExprError::Syntax("max() sem argumentos".into())),
        "divup" => {
            if vals.len() != 2 {
                return Err(ExprError::Syntax("divup() espera 2 argumentos".into()));
            }
            if vals[1] == 0 {
                return Err(ExprError::DivByZero);
            }
            Ok((vals[0] + vals[1] - 1).div_euclid(vals[1]))
        }
        other => Err(ExprError::Syntax(format!("função desconhecida: {other}"))),
    }
}

fn roll_dice(
    rng: &mut dyn RngCore,
    count: u32,
    sides: u32,
    keep: Option<Keep>,
    crit: bool,
    terms: &mut Vec<RollTerm>,
) -> i64 {
    let effective_count = if crit { count * 2 } else { count };
    let mut results: Vec<u8> = (0..effective_count)
        .map(|_| rng.gen_die(sides) as u8)
        .collect();
    let mut dropped: Vec<u8> = Vec::new();
    let total: i64 = match keep {
        None => results.iter().map(|&r| r as i64).sum(),
        Some(Keep::High(n)) => {
            let mut idx: Vec<usize> = (0..results.len()).collect();
            idx.sort_by_key(|&i| std::cmp::Reverse(results[i]));
            let n = n as usize;
            let kept_idx: std::collections::HashSet<usize> = idx.iter().take(n).copied().collect();
            let mut kept = Vec::new();
            let mut drop = Vec::new();
            for (i, &r) in results.iter().enumerate() {
                if kept_idx.contains(&i) {
                    kept.push(r);
                } else {
                    drop.push(r);
                }
            }
            dropped = drop;
            let sum: i64 = kept.iter().map(|&r| r as i64).sum();
            results = kept;
            sum
        }
        Some(Keep::Low(n)) => {
            let mut idx: Vec<usize> = (0..results.len()).collect();
            idx.sort_by_key(|&i| results[i]);
            let n = n as usize;
            let kept_idx: std::collections::HashSet<usize> = idx.iter().take(n).copied().collect();
            let mut kept = Vec::new();
            let mut drop = Vec::new();
            for (i, &r) in results.iter().enumerate() {
                if kept_idx.contains(&i) {
                    kept.push(r);
                } else {
                    drop.push(r);
                }
            }
            dropped = drop;
            let sum: i64 = kept.iter().map(|&r| r as i64).sum();
            results = kept;
            sum
        }
    };
    terms.push(RollTerm::Dice {
        count: effective_count,
        sides,
        results,
        dropped,
    });
    total
}

// ---------------------------------------------------------------- Roll results

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RollResult {
    pub formula: String,
    pub total: i64,
    pub terms: Vec<RollTerm>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RollTerm {
    Dice {
        count: u32,
        sides: u32,
        results: Vec<u8>,
        dropped: Vec<u8>,
    },
    Const {
        value: i64,
        label: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum D20Mode {
    Normal,
    Advantage,
    Disadvantage,
}

impl D20Mode {
    /// Vantagem e desvantagem juntas resultam em Normal.
    pub fn combine(adv: bool, dis: bool) -> D20Mode {
        if adv == dis {
            D20Mode::Normal
        } else if adv {
            D20Mode::Advantage
        } else {
            D20Mode::Disadvantage
        }
    }

    /// Rola um d20 neste modo; devolve (resultado_usado, descartado_se_houver).
    pub fn roll_d20(self, rng: &mut dyn RngCore) -> (u8, Option<u8>) {
        match self {
            D20Mode::Normal => (rng.gen_die(20) as u8, None),
            D20Mode::Advantage => {
                let a = rng.gen_die(20) as u8;
                let b = rng.gen_die(20) as u8;
                if a >= b { (a, Some(b)) } else { (b, Some(a)) }
            }
            D20Mode::Disadvantage => {
                let a = rng.gen_die(20) as u8;
                let b = rng.gen_die(20) as u8;
                if a <= b { (a, Some(b)) } else { (b, Some(a)) }
            }
        }
    }
}

// ---------------------------------------------------------------- Parser

struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    src: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Num(i64),
    Path(String),
    Plus,
    Minus,
    Star,
    Slash,
    D,
    Kh,
    Kl,
    LParen,
    RParen,
    Comma,
    Ident(String),
}

fn lex(src: &str) -> Result<Vec<Token>, ExprError> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                out.push(Token::Plus);
                i += 1;
            }
            '-' => {
                out.push(Token::Minus);
                i += 1;
            }
            '*' => {
                out.push(Token::Star);
                i += 1;
            }
            '/' => {
                out.push(Token::Slash);
                i += 1;
            }
            '(' => {
                out.push(Token::LParen);
                i += 1;
            }
            ')' => {
                out.push(Token::RParen);
                i += 1;
            }
            ',' => {
                out.push(Token::Comma);
                i += 1;
            }
            '@' => {
                i += 1;
                let start = i;
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric()
                        || chars[i] == '_'
                        || chars[i] == '.'
                        || chars[i] == '-')
                {
                    i += 1;
                }
                if start == i {
                    return Err(ExprError::Syntax(format!("'@' sem caminho em '{src}'")));
                }
                out.push(Token::Path(chars[start..i].iter().collect()));
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                let n: i64 = chars[start..i]
                    .iter()
                    .collect::<String>()
                    .parse()
                    .map_err(|_| ExprError::Syntax(format!("número inválido em '{src}'")))?;
                out.push(Token::Num(n));
            }
            c if c.is_ascii_alphabetic() => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                match word.as_str() {
                    "d" => out.push(Token::D),
                    "kh" => out.push(Token::Kh),
                    "kl" => out.push(Token::Kl),
                    _ => out.push(Token::Ident(word)),
                }
            }
            other => {
                return Err(ExprError::Syntax(format!(
                    "caractere inesperado '{other}' em '{src}'"
                )));
            }
        }
    }
    Ok(out)
}

pub fn parse(src: &str) -> Result<Expr, ExprError> {
    let tokens = lex(src)?;
    let mut p = Parser {
        tokens,
        pos: 0,
        src,
    };
    let e = p.parse_expr()?;
    if p.pos != p.tokens.len() {
        return Err(ExprError::Syntax(format!("tokens sobrando em '{src}'")));
    }
    Ok(e)
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    fn err(&self) -> ExprError {
        ExprError::Syntax(format!("erro de sintaxe em '{}'", self.src))
    }

    fn parse_expr(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.parse_term()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.bump();
                    let rhs = self.parse_term()?;
                    lhs = Expr::Add(Box::new(lhs), Box::new(rhs));
                }
                Some(Token::Minus) => {
                    self.bump();
                    let rhs = self.parse_term()?;
                    lhs = Expr::Sub(Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<Expr, ExprError> {
        let mut lhs = self.parse_dice()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.bump();
                    let rhs = self.parse_dice()?;
                    lhs = Expr::Mul(Box::new(lhs), Box::new(rhs));
                }
                Some(Token::Slash) => {
                    self.bump();
                    let rhs = self.parse_dice()?;
                    lhs = Expr::Div(Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_dice(&mut self) -> Result<Expr, ExprError> {
        let lhs = self.parse_unary()?;
        if matches!(self.peek(), Some(Token::D)) {
            self.bump();
            let rhs = self.parse_unary()?;
            let keep = match self.peek() {
                Some(Token::Kh) => {
                    self.bump();
                    match self.bump() {
                        Some(Token::Num(n)) => Some(Keep::High(n as u32)),
                        _ => return Err(self.err()),
                    }
                }
                Some(Token::Kl) => {
                    self.bump();
                    match self.bump() {
                        Some(Token::Num(n)) => Some(Keep::Low(n as u32)),
                        _ => return Err(self.err()),
                    }
                }
                _ => None,
            };
            Ok(Expr::Dice {
                count: Box::new(lhs),
                sides: Box::new(rhs),
                keep,
            })
        } else {
            Ok(lhs)
        }
    }

    fn parse_unary(&mut self) -> Result<Expr, ExprError> {
        if matches!(self.peek(), Some(Token::Minus)) {
            self.bump();
            let e = self.parse_unary()?;
            return Ok(Expr::Neg(Box::new(e)));
        }
        self.parse_atom()
    }

    fn parse_atom(&mut self) -> Result<Expr, ExprError> {
        match self.bump() {
            Some(Token::Num(n)) => Ok(Expr::Int(n)),
            Some(Token::Path(p)) => Ok(Expr::Ref(p)),
            Some(Token::LParen) => {
                let e = self.parse_expr()?;
                match self.bump() {
                    Some(Token::RParen) => Ok(e),
                    _ => Err(self.err()),
                }
            }
            Some(Token::Ident(name)) => {
                match self.bump() {
                    Some(Token::LParen) => {}
                    _ => return Err(self.err()),
                }
                let mut args = Vec::new();
                if !matches!(self.peek(), Some(Token::RParen)) {
                    args.push(self.parse_expr()?);
                    while matches!(self.peek(), Some(Token::Comma)) {
                        self.bump();
                        args.push(self.parse_expr()?);
                    }
                }
                match self.bump() {
                    Some(Token::RParen) => {}
                    _ => return Err(self.err()),
                }
                Ok(Expr::Call(name, args))
            }
            _ => Err(self.err()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct TestCtx(BTreeMap<String, RefValue>);
    impl ExprCtx for TestCtx {
        fn get(&self, path: &str) -> Result<RefValue, ExprError> {
            self.0
                .get(path)
                .copied()
                .ok_or_else(|| ExprError::UnknownRef(path.to_string()))
        }
    }

    struct FixedRng(Vec<u32>, usize);
    impl RngCore for FixedRng {
        fn gen_die(&mut self, _sides: u32) -> u32 {
            let v = self.0[self.1 % self.0.len()];
            self.1 += 1;
            v
        }
    }

    #[test]
    fn max_with_negative_mod() {
        let mut ctx = BTreeMap::new();
        ctx.insert("abl.car.mod".to_string(), RefValue::Int(-1));
        let ctx = TestCtx(ctx);
        let f = Formula::new("max(1, @abl.car.mod)");
        assert_eq!(f.eval_int(&ctx).unwrap(), 1);
    }

    #[test]
    fn crit_doubles_dice_count() {
        let ctx = TestCtx(BTreeMap::new());
        let mut rng = FixedRng(vec![3], 0);
        let f = Formula::new("2d6+3");
        let r = f.eval_roll(&ctx, &mut rng, true).unwrap();
        let dice_count: u32 = r
            .terms
            .iter()
            .map(|t| match t {
                RollTerm::Dice { count, .. } => *count,
                _ => 0,
            })
            .sum();
        assert_eq!(dice_count, 4);
        assert_eq!(r.total, 4 * 3 + 3);
    }

    #[test]
    fn kh_keeps_highest() {
        let ctx = TestCtx(BTreeMap::new());
        let mut rng = FixedRng(vec![6, 5, 4, 1], 0);
        let f = Formula::new("4d6kh3");
        let r = f.eval_roll(&ctx, &mut rng, false).unwrap();
        assert_eq!(r.total, 15);
        match &r.terms[0] {
            RollTerm::Dice {
                results, dropped, ..
            } => {
                assert_eq!(results.len(), 3);
                assert_eq!(dropped, &vec![1]);
            }
            _ => panic!("expected dice term"),
        }
    }
}
