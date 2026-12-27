//! Reading of typed text: "what is 15% of 230", "convert 5 km to miles".
//!
//! Follows the parser of the maintained abaco (its `src/ai.cyr`), not that of the
//! Rust 1.1.0 crate. That one lowercases the text first, which turns megawatts into
//! milliwatts and hides every variable with a capital letter. It also sits behind a
//! feature that links an HTTP and TLS stack.

use crate::engine::MAX_INPUT_LEN;
use crate::error::{AbacusError, Result};

const CURRENCIES: [&str; 24] = [
    "usd", "eur", "gbp", "jpy", "cad", "aud", "chf", "cny", "inr", "krw", "brl", "mxn", "sek",
    "nok", "dkk", "nzd", "sgd", "hkd", "try", "rub", "zar", "pln", "thb", "twd",
];

const CONVERT: &str = "convert ";

const VERBS: [&str; 6] = [
    "what is ",
    "what's ",
    "calculate ",
    "compute ",
    "eval ",
    "how much is ",
];

/// What a text asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum Query {
    /// `name = expression`
    Assignment { name: String, expr: String },
    /// An expression for the evaluator.
    Calculation(String),
    /// A unit conversion; unit names keep the case they were typed in.
    Conversion {
        value: f64,
        from: String,
        to: String,
    },
    /// A currency conversion, with upper-case codes.
    Currency { from: String, to: String },
}

/// Parse a text. Keywords match in any case; everything handed on keeps its own,
/// because unit symbols (MW and mW) and variables are case-sensitive.
pub fn parse(input: &str) -> Result<Query> {
    // Typeset and pasted text has a minus sign and an apostrophe of its own.
    let text = input.replace('\u{2212}', "-").replace('\u{2019}', "'");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text = text
        .strip_suffix(['?', '.', '='])
        .unwrap_or(&text)
        .trim_end();

    if let Some((name, expr)) = text.split_once('=')
        && is_identifier(name.trim())
    {
        return Ok(Query::Assignment {
            name: name.trim().to_string(),
            expr: expr.trim().to_string(),
        });
    }

    if let Some(body) = strip_prefix_ignore_case(text, CONVERT) {
        return conversion(body)?.ok_or(AbacusError::ConversionSyntax);
    }
    let body = VERBS
        .iter()
        .find_map(|verb| strip_prefix_ignore_case(text, verb))
        .unwrap_or(text)
        .trim();
    Ok(conversion(body)?.unwrap_or_else(|| Query::Calculation(body.to_string())))
}

fn is_identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

/// A plain finite number, which may have commas between its thousands. `f64::from_str`
/// alone also accepts "inf" and "nan", and reads 1e-400 as 0.
pub fn number(text: &str) -> Option<f64> {
    let text = text.trim();
    // A longer one may have been cut by the text field.
    if text.len() > MAX_INPUT_LEN {
        return None;
    }
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if !digits.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return None;
    }

    let whole = digits.split(['.', 'e', 'E']).next()?;
    let mut groups = whole.split(',');
    let first = groups.next()?.len();
    let grouped = whole.contains(',');
    if grouped && (!(1..=3).contains(&first) || groups.any(|g| g.len() != 3)) {
        return None;
    }
    let value: f64 = if grouped {
        // A comma after the whole part stays and fails to parse.
        text.replacen(whole, &whole.replace(',', ""), 1).parse()
    } else {
        text.parse()
    }
    .ok()?;

    let mantissa = digits.split(['e', 'E']).next()?;
    let vanished = value == 0.0 && mantissa.contains(|c| matches!(c, '1'..='9'));
    (value.is_finite() && !vanished).then_some(value)
}

/// "<number> <unit> to|in <unit>", where a unit may be several words and the first
/// may touch the number. `None` if the text has another form.
fn conversion(body: &str) -> Result<Option<Query>> {
    let Some((value, rest)) = split_number(body.trim()) else {
        return Ok(None);
    };
    let words: Vec<&str> = rest.split_whitespace().collect();
    let is_connector = |w: &&str| w.eq_ignore_ascii_case("to") || w.eq_ignore_ascii_case("in");
    let Some(at) = words.iter().skip(1).position(is_connector) else {
        return Ok(None);
    };
    let (from, to) = (words[..=at].join(" "), words[at + 2..].join(" "));
    if to.is_empty() {
        return Ok(None);
    }

    let value = number(value).ok_or(AbacusError::InvalidNumber)?;
    let is_currency = |code: &str| CURRENCIES.iter().any(|c| c.eq_ignore_ascii_case(code));
    Ok(Some(if is_currency(&from) && is_currency(&to) {
        Query::Currency {
            from: from.to_ascii_uppercase(),
            to: to.to_ascii_uppercase(),
        }
    } else {
        Query::Conversion { value, from, to }
    }))
}

/// Split "5 km" and "5km" after the number. That may be one that [`number`] refuses, as
/// 1e999, which is not to be read as 1 and a unit "e999".
fn split_number(text: &str) -> Option<(&str, &str)> {
    let word = text.split_whitespace().next()?;
    let is_number = |t: &str| {
        t.starts_with(|c: char| c.is_ascii_digit() || "+-.".contains(c))
            && (number(t).is_some() || t.parse::<f64>().is_ok())
    };
    if is_number(word) {
        return Some(text.split_at(word.len()));
    }
    // The longest one that a letter follows, so that 5e3m is 5e3 m.
    word.char_indices()
        .take(40)
        .filter(|&(at, c)| (c.is_alphabetic() || c == '°') && is_number(&word[..at]))
        .last()
        .map(|(at, _)| text.split_at(at))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calculation(text: &str) -> String {
        match parse(text) {
            Ok(Query::Calculation(expr)) => expr,
            other => panic!("{text}: {other:?}"),
        }
    }

    fn units(text: &str) -> (f64, String, String) {
        match parse(text) {
            Ok(Query::Conversion { value, from, to }) => (value, from, to),
            other => panic!("{text}: {other:?}"),
        }
    }

    #[test]
    fn verbs_and_punctuation_are_dropped() {
        assert_eq!(calculation("what is 2 + 3?"), "2 + 3");
        assert_eq!(calculation("Calculate  10 * 5"), "10 * 5");
        assert_eq!(calculation("what  is 2 + 3 ="), "2 + 3");
        assert_eq!(calculation("What's X + 1"), "X + 1");
        assert_eq!(calculation("evaluate"), "evaluate");
        assert_eq!(calculation("3 \u{2212} 2"), "3 - 2");
        assert_eq!(calculation("what\u{2019}s 20% of 50"), "20% of 50");
    }

    #[test]
    fn units_keep_their_case() {
        assert_eq!(units("convert 5 MW to mW"), (5.0, "MW".into(), "mW".into()));
        assert_eq!(
            units("What is 5 km In Miles?"),
            (5.0, "km".into(), "Miles".into())
        );
        assert_eq!(
            units("60 miles per hour to km/h"),
            (60.0, "miles per hour".into(), "km/h".into())
        );
        assert_eq!(units("5 in to cm"), (5.0, "in".into(), "cm".into()));
        assert_eq!(units("-40 C in F"), (-40.0, "C".into(), "F".into()));
    }

    #[test]
    fn currencies() {
        let expected = Query::Currency {
            from: "USD".into(),
            to: "EUR".into(),
        };
        assert_eq!(parse("convert 100 usd to Eur").unwrap(), expected);
    }

    #[test]
    fn number_and_unit_may_touch() {
        assert_eq!(units("5km to miles"), (5.0, "km".into(), "miles".into()));
        assert_eq!(
            units("convert -40°C to °F"),
            (-40.0, "°C".into(), "°F".into())
        );
        assert_eq!(units("2.5e3m to km"), (2500.0, "m".into(), "km".into()));
        assert_eq!(units("1,000 m to km"), (1000.0, "m".into(), "km".into()));
        assert_eq!(calculation("1/2 cup to ml"), "1/2 cup to ml");
    }

    #[test]
    fn a_number_out_of_range_is_not_split() {
        for text in ["1e999 km to m", "convert 1e-400 km to m", "1e400 C to F"] {
            assert!(
                matches!(parse(text), Err(AbacusError::InvalidNumber)),
                "{text}"
            );
        }
        assert_eq!(calculation("1e999 + 1"), "1e999 + 1");
    }

    #[test]
    fn a_failed_conversion_shows_the_form() {
        for text in ["convert 5 km", "convert km to miles", "convert 2 + 3"] {
            assert!(
                matches!(parse(text), Err(AbacusError::ConversionSyntax)),
                "{text}"
            );
        }
    }

    #[test]
    fn numbers_are_plain_and_finite() {
        for (text, value) in [
            (" -2.5e3 ", -2500.0),
            (".5", 0.5),
            ("0e5", 0.0),
            ("1,000", 1000.0),
            ("-1,234,567.25", -1_234_567.25),
        ] {
            assert_eq!(number(text), Some(value), "{text}");
        }
        for text in [
            "",
            "-",
            "inf",
            "nan",
            "-infinity",
            "1e999",
            "1e-400",
            "0x10",
            "1,5",
            "1,0000",
            ",000",
            "1.5,000",
            "1000,000",
            "1,,000",
        ] {
            assert_eq!(number(text), None, "{text}");
        }
    }

    #[test]
    fn assignments() {
        assert_eq!(
            parse("Rate_1 = 2 * 3").unwrap(),
            Query::Assignment {
                name: "Rate_1".into(),
                expr: "2 * 3".into()
            }
        );
        assert!(matches!(parse("2x = 3"), Ok(Query::Calculation(_))));
    }

    #[test]
    fn odd_text_does_not_panic() {
        for text in [
            "",
            "?",
            "é% of ü",
            "what is ",
            "\u{130}% of 5",
            "5 to",
            "convert",
        ] {
            let _ = parse(text);
        }
    }
}
