//! Random expressions against two independent evaluations: of the tree they were
//! written from, and by abaco's own parser where that one is right.

use abaco::Evaluator;
use abacus::engine::{self, Variables};

const X: f64 = 2.5;
const N: f64 = 3.0;

/// xorshift64; the same expressions on every run.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u64) as usize]
    }
}

/// How tightly the outermost operator of a text binds.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Level {
    Sum,
    Product,
    Power,
    Postfix,
    Signed,
    Primary,
}

struct Text {
    text: String,
    level: Level,
    /// `None` once a division by zero or an undefined call is an error.
    value: Option<f64>,
}

impl Text {
    /// As an operand of something that binds as tightly as `level`.
    fn at(&self, level: Level) -> String {
        if self.level >= level {
            self.text.clone()
        } else {
            format!("({})", self.text)
        }
    }
}

fn generate(random: &mut Random, depth: u32, percent: bool) -> Text {
    let kind = if depth == 0 { 0 } else { random.below(12) };
    let sub = |random: &mut Random| generate(random, depth - 1, percent);
    let space = random.pick(&["", " "]);
    let two = |a: &Text, b: &Text, f: fn(f64, f64) -> f64| Some(f(a.value?, b.value?));

    match kind {
        0 | 1 => {
            let (text, value) = random.pick(&[
                ("2", 2.0),
                ("0.5", 0.5),
                ("1e1", 10.0),
                ("7", 7.0),
                ("x", X),
                ("n", N),
                ("pi", std::f64::consts::PI),
            ]);
            Text {
                text: text.into(),
                level: Level::Primary,
                value: Some(value),
            }
        }
        2 | 3 => {
            let (a, b) = (sub(random), sub(random));
            let plus = random.below(2) == 0;
            Text {
                text: format!(
                    "{}{space}{}{space}{}",
                    a.at(Level::Sum),
                    if plus { "+" } else { "-" },
                    b.at(Level::Product)
                ),
                level: Level::Sum,
                value: two(&a, &b, if plus { |a, b| a + b } else { |a, b| a - b }),
            }
        }
        4 | 5 => {
            let (a, b) = (sub(random), sub(random));
            Text {
                text: format!(
                    "{}{space}*{space}{}",
                    a.at(Level::Product),
                    b.at(Level::Power)
                ),
                level: Level::Product,
                value: two(&a, &b, |a, b| a * b),
            }
        }
        6 => {
            let (a, b) = (sub(random), sub(random));
            Text {
                text: format!(
                    "{}{space}/{space}{}",
                    a.at(Level::Product),
                    b.at(Level::Power)
                ),
                level: Level::Product,
                value: two(&a, &b, |a, b| a / b).filter(|_| b.value != Some(0.0)),
            }
        }
        7 => {
            let (a, b) = (sub(random), sub(random));
            Text {
                text: format!(
                    "{}{space}^{space}{}",
                    a.at(Level::Postfix),
                    b.at(Level::Power)
                ),
                level: Level::Power,
                value: two(&a, &b, f64::powf),
            }
        }
        8 => {
            let a = sub(random);
            Text {
                text: format!("-{}", a.at(Level::Signed)),
                level: Level::Signed,
                value: a.value.map(|a| -a),
            }
        }
        9 => {
            let (a, b) = (sub(random), sub(random));
            Text {
                text: format!("max({},{space}abs({}))", a.text, b.text),
                level: Level::Primary,
                // A number that is not finite cannot be an argument.
                value: two(&a, &b, |a, b| a.max(b.abs()))
                    .filter(|_| a.value.is_some_and(f64::is_finite))
                    .filter(|_| b.value.is_some_and(f64::is_finite)),
            }
        }
        10 if percent => {
            let (a, b) = (sub(random), sub(random));
            // A modulo needs a right side without a sign.
            let right = if b.text.starts_with(['-', '+']) {
                format!("({})", b.text)
            } else {
                b.at(Level::Power)
            };
            Text {
                text: format!("{}{space}%{space}{right}", a.at(Level::Product)),
                level: Level::Product,
                value: two(&a, &b, |a, b| a % b).filter(|_| b.value != Some(0.0)),
            }
        }
        11 if percent => {
            let a = sub(random);
            if random.below(2) == 0 {
                return Text {
                    text: format!("{}%", a.at(Level::Postfix)),
                    level: Level::Postfix,
                    value: a.value.map(|a| a / 100.0),
                };
            }
            let b = sub(random);
            Text {
                text: format!("{}% of {}", a.at(Level::Postfix), b.at(Level::Power)),
                level: Level::Power,
                value: two(&a, &b, |a, b| {
                    let product = a * b;
                    if product.is_infinite() {
                        b / 100.0 * a
                    } else {
                        product / 100.0
                    }
                }),
            }
        }
        _ => {
            let a = sub(random);
            Text {
                text: format!("({})", a.text),
                level: Level::Primary,
                value: a.value,
            }
        }
    }
}

fn variables() -> Variables {
    Variables::from([("x".to_string(), X), ("n".to_string(), N)])
}

#[test]
fn a_text_has_the_value_of_its_tree() {
    let variables = variables();
    let mut random = Random(0x5eed);
    let mut values = 0;
    for _ in 0..50_000 {
        let expected = generate(&mut random, 5, true);
        if expected.text.len() > engine::MAX_INPUT_LEN {
            continue;
        }
        let actual = engine::eval(&variables, &expected.text).ok();
        assert_eq!(
            actual,
            expected.value.filter(|v| v.is_finite()),
            "{}",
            expected.text
        );
        values += u32::from(actual.is_some());
    }
    assert!(values > 30_000, "only {values} had a value");
}

#[test]
fn abaco_agrees_where_there_is_no_percent_sign() {
    let variables = variables();
    let mut evaluator = Evaluator::new();
    for (name, value) in &variables {
        evaluator.set_variable(name, *value);
    }
    let mut random = Random(0xabac0);
    for _ in 0..50_000 {
        let text = generate(&mut random, 5, false).text;
        let Ok(actual) = engine::eval(&variables, &text) else {
            continue;
        };
        let expected = evaluator.eval(&text).ok().and_then(|v| v.as_f64());
        assert_eq!(Some(actual), expected, "{text}");
    }
}

#[test]
fn functions_have_the_values_of_abaco() {
    let evaluator = Evaluator::new();
    let mut random = Random(0xf00d);
    let names = [
        "sqrt", "abs", "exp", "ln", "log", "log10", "log2", "sin", "cos", "tan", "asin", "acos",
        "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "floor", "ceil", "round",
        "trunc", "fract", "deg", "rad", "min", "max", "pow", "atan2", "mean", "median", "stddev",
        "fib",
    ];
    for i in 0..60_000 {
        let name = names[i % names.len()];
        let mut number = || {
            let mantissa = random.below(2_000_001) as f64 / 1e6 - 1.0;
            mantissa * 10f64.powi(random.below(9) as i32 - 3)
        };
        let args = match name {
            "min" | "max" | "pow" | "atan2" => vec![number(), number()],
            "mean" | "median" | "stddev" => vec![number(), number(), number()],
            "fib" => vec![number().abs().round()],
            _ => vec![number()],
        };
        let args: Vec<String> = args.iter().map(|a| format!("{a:?}")).collect();
        let text = format!("{name}({})", args.join(", "));

        let actual = engine::eval(&Variables::new(), &text).map_err(|e| e.to_string());
        let expected = evaluator.eval(&text).map_err(|e| e.to_string());
        assert_eq!(actual, expected.map(|v| v.as_f64().unwrap()), "{text}");
    }
}
