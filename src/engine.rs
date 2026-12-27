//! Expression evaluation: abaco's tokenizer and functions behind a parser of our own.
//!
//! abaco 1.1.0 is the last Rust release of the math engine, so its defects are
//! repaired here. Its parser
//!
//! - reads `10 % n` and `17 % (2 + 3)` as a percentage times the right side, and
//!   takes the `%` in `200 / 50%` for the whole quotient;
//! - recurses once per sign and per `^` without counting, so that a long pasted text
//!   overflows the stack and ends the process;
//! - returns `inf` where a number overflows.
//!
//! Its integer functions cast to `u64` and saturate: `binomial(100, 50)` and
//! `nextprime(1e30)` are wrong without an error, `binomial(1e19, 5e18)` never returns.
//!
//! It also refuses `2e` and `2exp(1)`, taking the `e` for an exponent.
//!
//! From the tightest: numbers, names, calls and parentheses; signs; `!`, `%` as percent
//! and `% of`; `^` from the right; `*`, `/`, `%` as modulo and products without a sign;
//! `+` and `-`. A sign binds tighter than `^`, as everywhere in abaco: `-2^2` is 4.

use std::collections::HashMap;
use std::f64::consts::{E, PI, TAU};

use abaco::{EvalError, Evaluator, Token, ntheory, tokenize};

use crate::error::{AbacusError, Result};

/// Values of the variables an expression may use.
pub type Variables = HashMap<String, f64>;

/// Longest expression that is read, in bytes.
pub const MAX_INPUT_LEN: usize = 4096;

/// How deep parentheses, calls and powers may be nested.
const MAX_DEPTH: usize = 256;

/// First integer whose neighbours an `f64` can no longer tell apart (2^53).
const INTEGER_LIMIT: f64 = 9_007_199_254_740_992.0;

/// Trial divisions one evaluation may spend in `totient`; about 0.2 s. The searches for a
/// prime count as well, and are short.
const MAX_STEPS: f64 = 1e8;

/// An expression ready to be evaluated, any number of times.
#[derive(Debug, Clone)]
pub struct Expression {
    tokens: Vec<Token>,
}

impl Expression {
    pub fn new(text: &str) -> Result<Self> {
        if text.len() > MAX_INPUT_LEN {
            return Err(AbacusError::TooLong { max: MAX_INPUT_LEN });
        }
        // Tokenized in parts, because abaco inserts a `*` between a `%` and a name
        // or parenthesis after it, which makes a modulo look like a percentage.
        let mut tokens = Vec::new();
        for (i, part) in separate_names(text).split('%').enumerate() {
            if i > 0 {
                tokens.push(Token::Percent);
            }
            tokens.extend(tokenize(part)?);
        }
        if tokens.is_empty() {
            return Err(EvalError::InvalidExpression.into());
        }
        // The names of functions match in any case, those of variables do not.
        for i in 1..tokens.len() {
            if tokens[i] == Token::LParen
                && let Token::Ident(name) = &mut tokens[i - 1]
            {
                name.make_ascii_lowercase();
            }
        }
        Ok(Self { tokens })
    }

    /// Evaluate to a finite number.
    pub fn eval(&self, variables: &Variables) -> Result<f64> {
        self.eval_counting(variables, &mut 0.0)
    }

    /// Evaluate, and add to `work` what it took: tokens read, trial divisions and numbers
    /// that a prime was searched among.
    pub fn eval_counting(&self, variables: &Variables, work: &mut f64) -> Result<f64> {
        let mut parser = Parser {
            tokens: &self.tokens,
            pos: 0,
            depth: 0,
            steps: 0.0,
            variables,
        };
        let value = parser.sum();
        *work += parser.pos as f64 + parser.steps;
        let value = value?;
        match parser.peek() {
            None => finite(value),
            Some(token) => Err(unexpected(token)),
        }
    }
}

/// Evaluate `text` to a finite number.
pub fn eval(variables: &Variables, text: &str) -> Result<f64> {
    Expression::new(text)?.eval(variables)
}

/// Assign a variable, refusing names that an expression would never look up.
pub fn assign(variables: &mut Variables, name: &str, value: f64) -> Result<()> {
    if constant(name).is_some() {
        return Err(AbacusError::ReservedName(name.to_string()));
    }
    variables.insert(name.to_string(), value);
    Ok(())
}

/// Format a number for display.
///
/// Whole numbers an `f64` holds exactly are written out. Everything else is rounded
/// to 15 significant digits, the most that survive a trip through an `f64`, so
/// `0.1 + 0.2` reads 0.3; very large and very small numbers use an exponent.
#[must_use]
pub fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < INTEGER_LIMIT {
        return (value as i64).to_string();
    }
    // The largest numbers would round up to infinity.
    let rounded: f64 = format!("{value:.14e}").parse().unwrap_or(value);
    let rounded = if rounded.is_finite() { rounded } else { value };
    if (1e-6..1e15).contains(&rounded.abs()) {
        rounded.to_string()
    } else {
        format!("{rounded:e}")
    }
}

/// `value`, or an error if it overflowed or is undefined.
pub fn finite(value: f64) -> Result<f64> {
    if value.is_nan() {
        Err(AbacusError::Undefined)
    } else if value.is_infinite() {
        Err(AbacusError::Overflow)
    } else {
        Ok(value)
    }
}

/// Value of a constant. Its name is not case-sensitive, unlike that of a variable.
fn constant(name: &str) -> Option<f64> {
    [("pi", PI), ("e", E), ("tau", TAU)]
        .into_iter()
        .find_map(|(n, value)| n.eq_ignore_ascii_case(name).then_some(value))
}

/// Put a space between a number and an `e` that starts a name, as in `2e` or
/// `2exp(1)`. The tokenizer takes any `e` after a digit for an exponent.
fn separate_names(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len() + 8);
    let mut in_name = false;
    let mut in_number = false;

    for (i, c) in text.char_indices() {
        let digit = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_digit);
        if in_number && matches!(c, 'e' | 'E') {
            let signed = matches!(bytes.get(i + 1), Some(b'+' | b'-'));
            if !digit(i + 1 + usize::from(signed)) {
                out.push(' ');
            }
        }
        in_number = !in_name && (c.is_ascii_digit() || c == '.');
        in_name = !in_number && (c.is_ascii_alphanumeric() || c == '_');
        out.push(c);
    }
    out
}

fn unexpected(token: &Token) -> AbacusError {
    let text = match token {
        Token::Plus => "+",
        Token::Minus => "-",
        Token::Star => "*",
        Token::Slash => "/",
        Token::Percent => "%",
        Token::Power => "^",
        Token::LParen => "(",
        Token::RParen => ")",
        Token::Comma => ",",
        Token::Bang => "!",
        Token::Number(n) => &format_number(*n),
        Token::Ident(name) => name,
        _ => "?",
    };
    EvalError::ParseError(format!("Unexpected '{text}'")).into()
}

/// Recursive descent with one method to a level. Values are computed on the way.
struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    depth: usize,
    steps: f64,
    variables: &'a Variables,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.pos)
    }

    fn take(&mut self, token: &Token) -> bool {
        let found = self.peek() == Some(token);
        self.pos += usize::from(found);
        found
    }

    fn nested(&mut self, level: fn(&mut Self) -> Result<f64>) -> Result<f64> {
        if self.depth >= MAX_DEPTH {
            return Err(EvalError::ParseError("Expression too deeply nested".into()).into());
        }
        self.depth += 1;
        let value = level(self);
        self.depth -= 1;
        value
    }

    fn sum(&mut self) -> Result<f64> {
        let mut left = self.product()?;
        loop {
            if self.take(&Token::Plus) {
                left += self.product()?;
            } else if self.take(&Token::Minus) {
                left -= self.product()?;
            } else {
                return Ok(left);
            }
        }
    }

    fn product(&mut self) -> Result<f64> {
        let mut left = self.power()?;
        loop {
            if self.take(&Token::Star) {
                left *= self.power()?;
            } else if self.take(&Token::Slash) {
                left /= self.divisor()?;
            } else if self.take(&Token::Percent) {
                // A percentage was taken together with its number.
                left %= self.divisor()?;
            } else {
                return Ok(left);
            }
        }
    }

    fn divisor(&mut self) -> Result<f64> {
        match self.power()? {
            0.0 => Err(EvalError::DivisionByZero.into()),
            value => Ok(value),
        }
    }

    fn power(&mut self) -> Result<f64> {
        let mut base = self.signed()?;
        loop {
            if self.take(&Token::Bang) {
                base = self.call("factorial", &[finite(base)?])?;
            } else if self.peek() == Some(&Token::Percent) && !self.is_modulo() {
                self.pos += 1;
                if self.at_of() {
                    self.pos += 1;
                    let amount = self.nested(Self::power)?;
                    // Divided last: 15 * 230 / 100 is exact, 0.15 * 230 is not.
                    let product = base * amount;
                    return Ok(if product.is_infinite() {
                        amount / 100.0 * base
                    } else {
                        product / 100.0
                    });
                }
                base /= 100.0;
            } else {
                break;
            }
        }
        if self.take(&Token::Power) {
            return Ok(base.powf(self.nested(Self::power)?));
        }
        Ok(base)
    }

    /// Whether the `%` at the current position has a right side.
    fn is_modulo(&self) -> bool {
        match self.tokens.get(self.pos + 1) {
            Some(Token::Ident(name)) => !name.eq_ignore_ascii_case("of"),
            Some(Token::Number(_) | Token::LParen) => true,
            _ => false,
        }
    }

    fn at_of(&self) -> bool {
        matches!(self.peek(), Some(Token::Ident(name)) if name.eq_ignore_ascii_case("of"))
    }

    fn signed(&mut self) -> Result<f64> {
        let mut negative = false;
        loop {
            if self.take(&Token::Minus) {
                negative = !negative;
            } else if !self.take(&Token::Plus) {
                break;
            }
        }
        let value = self.primary()?;
        Ok(if negative { -value } else { value })
    }

    fn primary(&mut self) -> Result<f64> {
        let token = self.peek().ok_or(EvalError::InvalidExpression)?;
        self.pos += 1;
        match token {
            Token::Number(value) => Ok(*value),
            Token::LParen => {
                let value = self.nested(Self::sum)?;
                self.close()?;
                Ok(value)
            }
            Token::Ident(name) if self.take(&Token::LParen) => {
                let mut args = Vec::new();
                if self.peek() != Some(&Token::RParen) {
                    args.push(finite(self.nested(Self::sum)?)?);
                    while self.take(&Token::Comma) {
                        args.push(finite(self.nested(Self::sum)?)?);
                    }
                }
                self.close()?;
                self.call(name, &args)
            }
            Token::Ident(name) => constant(name)
                .or_else(|| self.variables.get(name).copied())
                .ok_or_else(|| EvalError::UnknownVariable(name.clone()).into()),
            token => Err(unexpected(token)),
        }
    }

    fn close(&mut self) -> Result<()> {
        if self.take(&Token::RParen) {
            return Ok(());
        }
        match self.peek() {
            Some(token) => Err(unexpected(token)),
            None => Err(EvalError::ParseError("Missing closing parenthesis".into()).into()),
        }
    }

    fn call(&mut self, name: &str, args: &[f64]) -> Result<f64> {
        if let Some(value) = real_function(name, args)
            && value.is_finite()
        {
            return Ok(value);
        }
        match (name, args) {
            ("sign" | "sgn", &[0.0]) => Ok(0.0),
            ("isprime", &[n]) if n < 0.0 || n.fract() != 0.0 => Ok(0.0),
            ("isprime", &[n]) => Ok(f64::from(ntheory::is_prime(integer("isprime", n)?))),
            ("nextprime", &[n]) => {
                let prime = ntheory::next_prime(integer("nextprime", n)?) as f64;
                self.steps += prime - n;
                Ok(integer("nextprime", prime)? as f64)
            }
            ("prevprime", &[n]) => {
                let prime = ntheory::prev_prime(integer("prevprime", n)?);
                let prime = prime.ok_or(AbacusError::Undefined)? as f64;
                self.steps += n - prime;
                Ok(prime)
            }
            ("totient", &[n]) => {
                let n = integer("totient", n)?;
                self.steps += (n as f64).sqrt();
                if self.steps > MAX_STEPS {
                    return Err(AbacusError::TooExpensive);
                }
                Ok(ntheory::totient(n) as f64)
            }
            ("gcd", &[a, b]) => Ok(gcd(integer("gcd", a.abs())?, integer("gcd", b.abs())?) as f64),
            ("lcm", &[a, b]) => {
                let (a, b) = (integer("lcm", a.abs())?, integer("lcm", b.abs())?);
                Ok(match gcd(a, b) {
                    0 => 0.0,
                    g => (u128::from(a / g) * u128::from(b)) as f64,
                })
            }
            ("binomial" | "choose", &[n, k]) => {
                finite(binomial(integer("binomial", n)?, integer("binomial", k)?))
            }
            ("factorial", &[n]) if n.fract() == 0.0 && (0.0..=170.0).contains(&n) => {
                Ok((1..=n as u64).fold(Wide::ONE, |f, i| f.times(i)).to_f64())
            }
            // Everything else, and the message where there is no value.
            _ => {
                let args: Vec<String> = args.iter().map(|a| format!("{a:?}")).collect();
                let value = Evaluator::new().eval(&format!("{name}({})", args.join(",")))?;
                value.as_f64().ok_or(AbacusError::Undefined)
            }
        }
    }
}

/// The functions that are one operation on an `f64`, as abaco defines them. Asking its
/// evaluator means writing and reading a text, too slow for thousands of plotted points.
fn real_function(name: &str, args: &[f64]) -> Option<f64> {
    Some(match (name, args) {
        ("sqrt", &[a]) => a.sqrt(),
        ("abs", &[a]) => a.abs(),
        ("exp", &[a]) => a.exp(),
        ("ln", &[a]) => a.ln(),
        ("log" | "log10", &[a]) => a.log10(),
        ("log2", &[a]) => a.log2(),
        ("sin", &[a]) => a.sin(),
        ("cos", &[a]) => a.cos(),
        ("tan", &[a]) => a.tan(),
        ("asin", &[a]) => a.asin(),
        ("acos", &[a]) => a.acos(),
        ("atan", &[a]) => a.atan(),
        ("sinh", &[a]) => a.sinh(),
        ("cosh", &[a]) => a.cosh(),
        ("tanh", &[a]) => a.tanh(),
        ("asinh", &[a]) => a.asinh(),
        ("acosh", &[a]) => a.acosh(),
        ("atanh", &[a]) => a.atanh(),
        ("floor", &[a]) => a.floor(),
        ("ceil", &[a]) => a.ceil(),
        ("round", &[a]) => a.round(),
        ("trunc", &[a]) => a.trunc(),
        ("fract", &[a]) => a.fract(),
        ("deg", &[a]) => a.to_degrees(),
        ("rad", &[a]) => a.to_radians(),
        ("min", &[a, b]) => a.min(b),
        ("max", &[a, b]) => a.max(b),
        ("pow", &[a, b]) => a.powf(b),
        ("atan2", &[a, b]) => a.atan2(b),
        _ => return None,
    })
}

fn integer(function: &'static str, value: f64) -> Result<u64> {
    if value.fract() == 0.0 && (0.0..INTEGER_LIMIT).contains(&value) {
        Ok(value as u64)
    } else {
        Err(AbacusError::NotAnInteger(function))
    }
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// C(n, k). After at most 515 factors the result has left the range of an `f64`, which
/// ends the loop for any `n`.
fn binomial(n: u64, k: u64) -> f64 {
    if k > n {
        return 0.0;
    }
    let mut value = Wide::ONE;
    for i in 0..k.min(n - k) {
        value = value.times(n - i).over(i + 1);
        if value.to_f64().is_infinite() {
            break;
        }
    }
    value.to_f64()
}

/// A whole number and a power of two, for products past the range of an integer. Keeps
/// at least 74 bits, so that the error of 1000 factors is far below that of an `f64`.
#[derive(Clone, Copy)]
struct Wide {
    bits: u128,
    power: i32,
}

impl Wide {
    const ONE: Self = Self { bits: 1, power: 0 };

    /// The factor is below 2^53, and 74 bits and 53 fit into 128.
    fn times(self, factor: u64) -> Self {
        let excess = 54u32.saturating_sub(self.bits.leading_zeros());
        Self {
            bits: (self.bits >> excess) * u128::from(factor),
            power: self.power + excess as i32,
        }
    }

    fn over(self, divisor: u64) -> Self {
        Self {
            bits: self.bits / u128::from(divisor),
            power: self.power,
        }
    }

    fn to_f64(self) -> f64 {
        if self.power > 1024 {
            f64::INFINITY
        } else {
            self.bits as f64 * 2f64.powi(self.power)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(text: &str) -> f64 {
        eval(&Variables::new(), text).unwrap_or_else(|e| panic!("{text}: {e}"))
    }

    fn error(text: &str) -> AbacusError {
        match eval(&Variables::new(), text) {
            Ok(v) => panic!("{text} = {v}, expected an error"),
            Err(e) => e,
        }
    }

    #[test]
    fn precedence() {
        for (text, expected) in [
            ("2 + 3 * 4", 14.0),
            ("2 - 3 - 4", -5.0),
            ("24 / 4 / 2", 3.0),
            ("2 ^ 3 ^ 2", 512.0),
            ("-2 ^ 2", 4.0),
            ("2 ^ -1", 0.5),
            ("- - 3", 3.0),
            ("2pi", TAU),
            ("2(3 + 4)", 14.0),
            ("(2)(3)", 6.0),
            ("3! + 3!!", 726.0),
            ("2 ** 3", 8.0),
            ("1e3 + .5", 1000.5),
            ("min(2, max(1, 5)) * 2", 4.0),
            ("mean(1, 2, 3, 6)", 3.0),
            ("sign(0) + sgn(-3)", -1.0),
        ] {
            assert_eq!(value(text), expected, "{text}");
        }
    }

    #[test]
    fn percent_belongs_to_its_own_number() {
        for (text, expected) in [
            ("15%", 0.15),
            ("200 * 15%", 30.0),
            ("200 / 50%", 400.0),
            ("1 / (50%)", 2.0),
            ("4 ^ 50%", 2.0),
            ("50% ^ 2", 0.25),
            ("50% + 0.25", 0.75),
            ("50%%", 0.005),
        ] {
            assert_eq!(value(text), expected, "{text}");
        }
    }

    #[test]
    fn percent_of() {
        for (text, expected) in [
            ("15% of 230", 34.5),
            ("10% of 50 + 5", 10.0),
            ("10% of (50 + 5)", 5.5),
            ("200 + 10% OF 50", 205.0),
            ("100 / 10% of 50", 20.0),
            ("10% of 20% of 50", 1.0),
            ("10% of 50 * 2", 10.0),
            ("10% of -50", -5.0),
            ("10% of 1e308", 1e307),
        ] {
            assert_eq!(value(text), expected, "{text}");
        }
        assert!(matches!(error("15% of"), AbacusError::Eval(_)));
    }

    #[test]
    fn modulo_with_any_right_side() {
        let variables = Variables::from([("n".to_string(), 3.0), ("m".to_string(), 10.0)]);
        for text in ["10 % 3", "10 % (3)", "10 % n", "m % n", "(10) % sqrt(9)"] {
            assert_eq!(eval(&variables, text).unwrap(), 1.0, "{text}");
        }
        assert_eq!(value("17 % (2 + 3)"), 2.0);
        assert!(matches!(
            error("5 % 0"),
            AbacusError::Eval(EvalError::DivisionByZero)
        ));
    }

    #[test]
    fn overflow_and_nan_are_errors() {
        for text in [
            "10^400",
            "1e999",
            "1e308 * 10",
            "0^-1",
            "gcd(1e999, 2)",
            "1e999!",
        ] {
            assert!(matches!(error(text), AbacusError::Overflow), "{text}");
        }
        assert!(matches!(error("(-8)^(1/3)"), AbacusError::Undefined));
        assert_eq!(value("1 / 10^400"), 0.0);
    }

    #[test]
    fn malformed_expressions() {
        for (text, message) in [
            ("", "Invalid expression"),
            ("1 +", "Invalid expression"),
            ("%", "Parse error: Unexpected '%'"),
            ("* 3", "Parse error: Unexpected '*'"),
            ("2 3", "Parse error: Unexpected '3'"),
            ("(1", "Parse error: Missing closing parenthesis"),
            ("1)", "Parse error: Unexpected ')'"),
            ("1,000", "Parse error: Unexpected ','"),
            ("max(1 2)", "Parse error: Unexpected '2'"),
            ("nope", "Unknown variable: nope"),
            ("nope(1)", "Unknown function: nope"),
            (
                "gcd(4)",
                "Parse error: Function gcd expects 2 arguments, got 1",
            ),
            ("1/0", "Division by zero"),
        ] {
            assert_eq!(error(text).to_string(), message, "{text}");
        }
    }

    #[test]
    fn long_input_is_refused() {
        assert!(matches!(
            error(&"-".repeat(200_000)),
            AbacusError::TooLong { .. }
        ));
    }

    /// In half the 8 MiB of the main thread. A debug build needs up to 2 MiB for this,
    /// a release build 256 KiB.
    #[test]
    fn deepest_accepted_input_fits_the_stack() {
        let texts = [
            "-".repeat(MAX_INPUT_LEN - 1) + "1",
            "1^".repeat(MAX_INPUT_LEN / 2 - 1) + "1",
            "1^-(".repeat(MAX_INPUT_LEN / 4),
            "(".repeat(MAX_INPUT_LEN),
            "gcd(".repeat(MAX_INPUT_LEN / 4),
            "1% of ".repeat(MAX_INPUT_LEN / 6),
        ];
        std::thread::Builder::new()
            .stack_size(4 << 20)
            .spawn(move || {
                for text in texts {
                    let _ = eval(&Variables::new(), &text);
                }
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn integer_functions() {
        for (text, expected) in [
            ("2 totient(12) + 1", 9.0),
            ("gcd(12, lcm(4, 6)) ^ 2", 144.0),
            ("gcd(-32, 48)", 16.0),
            ("lcm(0, 5)", 0.0),
            ("isprime(nextprime(100)) + isprime(100)", 1.0),
            ("prevprime(100)", 97.0),
            ("fib(10) + factorial(5)", 175.0),
            ("isprime(-7) + isprime(2.5)", 0.0),
            // Python: float(math.comb(n, k)) and float(math.factorial(n))
            ("binomial(100, 50)", 1.008913445455642e29),
            ("binomial(130, 65)", 9.50676258279607e37),
            ("binomial(200, 100)", 9.054851465610328e58),
            ("choose(1000, 500)", 2.7028824094543655e299),
            ("choose(63, 31)", 916_312_070_471_295_267.0),
            ("choose(5, 9)", 0.0),
            ("choose(1000000, 999999)", 1e6),
            // Python: float(9007199254740881 * 9007199254740847)
            (
                "lcm(9007199254740881, 9007199254740847)",
                8.112963841460438e31,
            ),
            ("20!", 2_432_902_008_176_640_000.0),
            ("100!", 9.332621544394415e157),
            ("170!", 7.257415615307999e306),
            ("0!", 1.0),
        ] {
            assert_eq!(value(text), expected, "{text}");
        }
    }

    #[test]
    fn integer_functions_refuse_what_a_float_cannot_hold() {
        for text in [
            "nextprime(1e30)",
            "nextprime(9007199254740881)",
            "prevprime(1e30)",
            "isprime(9007199254740993)",
            "totient(1e18)",
            "gcd(1e30, 3)",
            "gcd(2.5, 5)",
            "binomial(1e19, 5e18)",
        ] {
            assert!(
                matches!(error(text), AbacusError::NotAnInteger(_)),
                "{text}"
            );
        }
        assert!(matches!(
            error("binomial(9e15, 4e15)"),
            AbacusError::Overflow
        ));
    }

    /// The plotter looks at the clock by it.
    #[test]
    fn searches_count_as_work() {
        // Two primes with none between them
        for text in ["nextprime(1693182318746371)", "prevprime(1693182318747503)"] {
            let mut work = 0.0;
            let value = Expression::new(text)
                .unwrap()
                .eval_counting(&Variables::new(), &mut work);
            assert!(value.is_ok() && work > 1132.0, "{text}: {work}");
        }
    }

    #[test]
    fn totient_work_is_bounded() {
        let one = "totient(9007199254740881)";
        assert_eq!(value(one), 9_007_199_254_740_880.0);
        assert!(matches!(
            error(&format!("{one}+{one}")),
            AbacusError::TooExpensive
        ));
    }

    #[test]
    fn constants_cannot_be_assigned() {
        let mut variables = Variables::new();
        for name in ["pi", "Pi", "PI", "e", "E", "tau", "TAU"] {
            assert!(assign(&mut variables, name, 1.0).is_err(), "{name}");
        }
        assert!(variables.is_empty());
    }

    #[test]
    fn names_of_functions_and_constants_match_in_any_case() {
        assert_eq!(value("SQRT(16) + Sin(0)"), 4.0);
        assert_eq!(value("GCD(12, 18)"), 6.0);
        assert_eq!(value("2 Pi"), TAU);
        assert!(matches!(
            eval(&Variables::from([("n".to_string(), 1.0)]), "N"),
            Err(AbacusError::Eval(EvalError::UnknownVariable(_)))
        ));
    }

    #[test]
    fn names_that_start_with_e_after_a_number() {
        for (text, expected) in [
            ("2e", 2.0 * E),
            ("3e + 1", 3.0 * E + 1.0),
            ("2exp(0)", 2.0),
            ("2e3", 2000.0),
            ("2e-3", 0.002),
            ("2.5E+2", 250.0),
        ] {
            assert_eq!(value(text), expected, "{text}");
        }
        let variables = Variables::from([("x2e".to_string(), 7.0), ("a1".to_string(), 1.0)]);
        assert_eq!(eval(&variables, "x2e + a1").unwrap(), 8.0);
    }

    #[test]
    fn undefined_arguments_are_not_dropped() {
        for text in [
            "min((-8)^(1/3), 1)",
            "median((-8)^0.5, 1, 2)",
            "atan(2^10000)",
        ] {
            assert!(
                matches!(error(text), AbacusError::Undefined | AbacusError::Overflow),
                "{text}"
            );
        }
    }

    #[test]
    fn numbers_read_well() {
        for (value, text) in [
            (0.0, "0"),
            (-0.0, "0"),
            (5.0, "5"),
            (-2.5, "-2.5"),
            (0.1 + 0.2, "0.3"),
            (211.999_999_999_999_97, "212"),
            (1.0 / 3.0, "0.333333333333333"),
            (9_007_199_254_740_991.0, "9007199254740991"),
            (1e16, "1e16"),
            (1.5e300, "1.5e300"),
            (0.000_001, "0.000001"),
            (0.000_000_12, "1.2e-7"),
            (f64::MAX, "1.7976931348623157e308"),
        ] {
            assert_eq!(format_number(value), text);
        }
    }
}
