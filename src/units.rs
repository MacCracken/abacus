//! Unit lookup and conversion on top of [`abaco::UnitRegistry`].
//!
//! The registry of abaco 1.1.0, its last Rust release, folds the case of every symbol
//! it does not know and drops a final "s", so that Mb is read as megabyte, mHz as
//! megahertz and ms as metre. 20 of its 103 factors are cut to six digits, which makes
//! a gallon 3.9999979 quarts. Both are repaired here.

use abaco::{Unit, UnitCategory, UnitError, UnitRegistry};

use crate::engine::{finite, format_number};
use crate::error::{AbacusError, Result};

/// Factors to the base unit, by symbol, where the registry has a truncated one. From
/// the definitions: inch 25.4 mm, pound 0.45359237 kg, gallon 231 in³, g0 9.80665 m/s²,
/// IT BTU, conventional mmHg, torr 1/760 atm, horsepower 550 ft lbf/s.
const EXACT_FACTORS: [(&str, f64); 20] = [
    ("lb", 0.45359237),
    ("oz", 0.028349523125),
    ("st", 6.35029318),
    ("kn", 1852.0 / 3600.0),
    ("ft2", 0.09290304),
    ("gal", 3.785411784),
    ("qt", 0.946352946),
    ("pt", 0.473176473),
    ("cup", 0.2365882365),
    ("tbsp", 0.01478676478125),
    ("tsp", 0.00492892159375),
    ("BTU", 1055.05585262),
    ("psi", 6894.757293168362),
    ("mmHg", 133.322387415),
    ("torr", 101325.0 / 760.0),
    ("lbf", 4.4482216152605),
    ("hp", 745.6998715822702),
    ("mpg", 1.609344 / 3.785411784),
    ("lb/ft3", 16.018463373960138),
    ("fc", 1.0 / 0.09290304),
];

/// Symbols the registry lacks, which count as they are written.
const SYMBOLS: [(&str, &str); 7] = [
    // The registry takes it for kN.
    ("kns", "kn"),
    ("h", "hour"),
    ("km/hr", "km/h"),
    ("Pa s", "Pa·s"),
    ("Pa.s", "Pa·s"),
    ("mPa s", "mPa·s"),
    ("mPa.s", "mPa·s"),
];

/// Names the registry lacks, beside its own written with spaces.
const WORDS: [(&str, &str); 5] = [
    ("metre", "meter"),
    ("kilometre", "kilometer"),
    ("centimetre", "centimeter"),
    ("millimetre", "millimeter"),
    ("tonne", "ton"),
];

/// Find the unit that `text` names.
pub fn find<'a>(registry: &'a UnitRegistry, text: &str) -> Result<&'a Unit> {
    let mut typed = text
        .trim()
        .replace("^2", "2")
        .replace("^3", "3")
        .replace('²', "2")
        .replace('³', "3");
    let lower = typed.to_lowercase();
    let scale = ["degrees ", "degree ", "deg "]
        .iter()
        .find(|prefix| lower.starts_with(*prefix))
        .and_then(|prefix| typed.get(prefix.len()..))
        .map(str::to_string);
    let is_temperature = scale.is_some();
    typed = scale.unwrap_or(typed);
    let spelling = SYMBOLS.iter().find(|(from, _)| *from == typed);
    let spelling = spelling.or_else(|| WORDS.iter().find(|(from, _)| *from == lower));
    if let Some((_, spelling)) = spelling {
        typed = (*spelling).to_string();
    }

    // Names are registered as pound_per_cubic_foot, but also meters_per_second.
    let name = typed.replace(' ', "_");
    let singular = name.to_lowercase().replace("s_per_", "_per_");
    let unit = [&typed, &name, &singular]
        .into_iter()
        .find_map(|t| registry.find_unit(t))
        .filter(|unit| !is_temperature || unit.category == UnitCategory::Temperature)
        .ok_or_else(|| UnitError::UnknownUnit(text.to_string()))?;

    if is_safe_match(&typed, &unit.symbol) {
        Ok(unit)
    } else {
        Err(AbacusError::OtherUnit {
            typed,
            symbol: unit.symbol.clone(),
            name: unit.name.replace('_', " "),
        })
    }
}

/// Whether the registry may read `typed` as the unit with this symbol. It may if it
/// went by a name or an alias, but not if it changed the meaning of a symbol by
/// folding its case or dropping an "s".
fn is_safe_match(typed: &str, symbol: &str) -> bool {
    let is_symbol = |t: &str| t.to_lowercase() == symbol.to_lowercase();
    let stem = match typed.strip_suffix(['s', 'S']) {
        _ if is_symbol(typed) => typed,
        // ms and ns are times, Pas is a viscosity.
        Some(stem) if is_symbol(stem) => {
            if symbol.len() == 1 || symbol == "Pa" {
                return false;
            }
            stem
        }
        _ => return true,
    };

    if stem == symbol {
        return true;
    }
    if stem == stem.to_lowercase() {
        // Careless, unless it is another unit: bits, millihertz, milliwatts, pico.
        let others = ["b", "kb", "mb", "gb", "tb", "pb", "mhz", "mw", "p"];
        return !others.contains(&stem);
    }
    if stem == "MM" || stem == "MG" {
        // Capitals, where megametres and megagrams are Mm and Mg
        return true;
    }
    // M is not m, and Kb are bits.
    let milli_or_mega = ["m", "mm", "mg", "mL", "mW", "MW", "MHz", "MB", "mPa·s"];
    !(milli_or_mega.contains(&symbol) && stem.as_bytes()[0] != symbol.as_bytes()[0]
        || symbol.ends_with('B') && stem.ends_with('b')
        || symbol.len() == 1
        || stem == "Cal"
        || stem == "Kn")
}

/// Convert `value` and describe the result, as in "5 km = 3.10685596118667 mi".
pub fn convert(registry: &UnitRegistry, value: f64, from: &str, to: &str) -> Result<String> {
    let (from, to) = (find(registry, from)?, find(registry, to)?);
    if from.category != to.category {
        return Err(UnitError::IncompatibleUnits(from.name.clone(), to.name.clone()).into());
    }
    let result = convert_value(value, from, to)?;
    Ok(format!(
        "{} {} = {} {}",
        format_number(value),
        display_symbol(from),
        format_number(result),
        display_symbol(to)
    ))
}

fn convert_value(value: f64, from: &Unit, to: &Unit) -> Result<f64> {
    let inverse = from.to_base_inverse || to.to_base_inverse;
    if from.category == UnitCategory::FuelEconomy && (value < 0.0 || value == 0.0 && inverse) {
        return Err(AbacusError::NotPositive);
    }

    if from.category == UnitCategory::Temperature {
        let celsius = (value + from.to_base_offset) * factor(from);
        if celsius < -273.15 - 1e-10 {
            return Err(AbacusError::BelowAbsoluteZero);
        }
        if from.symbol == to.symbol {
            return finite(value);
        }
        // With offsets near 300, what is left past 1e-10 is rounding.
        let result = celsius / factor(to) - to.to_base_offset;
        return finite(if result.abs() < 1e5 {
            (result * 1e10).round() / 1e10
        } else {
            result
        });
    }

    let result = if from.symbol == to.symbol {
        value
    } else if from.to_base_inverse {
        factor(from) / value / factor(to)
    } else if to.to_base_inverse {
        factor(to) / (value * factor(from))
    } else {
        let base = value * factor(from);
        if base.is_finite() {
            base / factor(to)
        } else {
            value * (factor(from) / factor(to))
        }
    };
    if result == 0.0 && value != 0.0 {
        return Err(AbacusError::Underflow);
    }
    finite(result)
}

fn factor(unit: &Unit) -> f64 {
    EXACT_FACTORS
        .iter()
        .find(|(symbol, _)| *symbol == unit.symbol)
        .map_or(unit.to_base_factor, |(_, factor)| *factor)
}

fn display_symbol(unit: &Unit) -> &str {
    match unit.symbol.as_str() {
        "C" => "°C",
        "F" => "°F",
        symbol => symbol,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn converted(value: f64, from: &str, to: &str) -> String {
        convert(&UnitRegistry::new(), value, from, to)
            .unwrap_or_else(|e| panic!("{value} {from} to {to}: {e}"))
    }

    fn symbol(text: &str) -> String {
        find(&UnitRegistry::new(), text)
            .unwrap_or_else(|e| panic!("{text}: {e}"))
            .symbol
            .clone()
    }

    /// The converter hands over names, the calculator what was typed.
    #[test]
    fn every_unit_is_found_by_name_and_symbol() {
        let registry = UnitRegistry::new();
        let mut count = 0;
        for category in UnitCategory::all_categories() {
            for unit in registry.list_units(*category) {
                count += 1;
                for text in [
                    unit.name.clone(),
                    unit.name.to_uppercase(),
                    unit.name.replace('_', " "),
                    unit.symbol.clone(),
                    display_symbol(unit).to_string(),
                ] {
                    assert_eq!(find(&registry, &text).unwrap(), unit, "{text}");
                }
            }
        }
        assert_eq!(count, 103);
    }

    #[test]
    fn symbols_of_other_units_are_refused() {
        for text in [
            "kb",
            "mb",
            "gb",
            "mhz",
            "p",
            "Pas",
            "MPa·s",
            "Kn",
            "degrees km",
            "deg s",
            "Mb",
            "Gb",
            "Kb",
            "b",
            "mHz",
            "mB",
            "Mm",
            "Mg",
            "ML",
            "ms",
            "ns",
            "Ms",
            "mw",
            "Mw",
            "M",
            "G",
            "Cal",
            "mpa",
            "xyz",
            "",
        ] {
            assert!(find(&UnitRegistry::new(), text).is_err(), "{text}");
        }
        assert_eq!(
            find(&UnitRegistry::new(), "Mb").unwrap_err().to_string(),
            "Unknown unit: Mb (MB is megabyte)"
        );
    }

    #[test]
    fn common_spellings_are_accepted() {
        for (text, expected) in [
            ("KM", "km"),
            ("KB", "kB"),
            ("KHz", "kHz"),
            ("KWh", "kWh"),
            ("KN", "kN"),
            ("kn", "kn"),
            ("kns", "kn"),
            ("MM", "mm"),
            ("MG", "mg"),
            ("MPH", "mph"),
            ("M/S", "m/s"),
            ("kgs", "kg"),
            ("mls", "mL"),
            ("degrees C", "C"),
            ("deg", "deg"),
            ("degrees", "deg"),
            ("km/hr", "km/h"),
            ("Pa s", "Pa·s"),
            ("pounds per cubic foot", "lb/ft3"),
            ("kms", "km"),
            ("lbs", "lb"),
            ("LBS", "lb"),
            ("hrs", "hr"),
            ("h", "hr"),
            ("yrs", "yr"),
            ("mins", "min"),
            ("khz", "kHz"),
            ("Tonne", "t"),
            ("METRE", "m"),
            ("Degrees Celsius", "C"),
            ("Pounds Per Cubic Foot", "lb/ft3"),
            ("kw", "kW"),
            ("f", "F"),
            ("°C", "C"),
            ("Miles", "mi"),
            ("feet", "ft"),
            ("metre", "m"),
            ("metres", "m"),
            ("tonne", "t"),
            ("nautical miles", "nmi"),
            ("kilowatt hours", "kWh"),
            ("m^2", "m2"),
            ("ft²", "ft2"),
            ("miles per hour", "mph"),
        ] {
            assert_eq!(symbol(text), expected, "{text}");
        }
    }

    #[test]
    fn relations_between_units_are_exact() {
        for (value, from, to, expected) in [
            (1.0, "gal", "qt", "1 gal = 4 qt"),
            (1.0, "cup", "tbsp", "1 cup = 16 tbsp"),
            (1.0, "tbsp", "tsp", "1 tbsp = 3 tsp"),
            (1.0, "st", "lb", "1 st = 14 lb"),
            (1.0, "lb", "oz", "1 lb = 16 oz"),
            (1.0, "atm", "torr", "1 atm = 760 torr"),
            (1.0, "qt", "pt", "1 qt = 2 pt"),
            (1.0, "BTU", "J", "1 BTU = 1055.05585262 J"),
            (1.0, "psi", "Pa", "1 psi = 6894.75729316836 Pa"),
            (1.0, "mmHg", "Pa", "1 mmHg = 133.322387415 Pa"),
            (1.0, "lbf", "N", "1 lbf = 4.4482216152605 N"),
            (1.0, "hp", "W", "1 hp = 745.69987158227 W"),
            (1.0, "mpg", "km/L", "1 mpg = 0.425143707430272 km/L"),
            (1.0, "lb/ft3", "kg/m3", "1 lb/ft3 = 16.0184633739601 kg/m3"),
            (1.0, "fc", "lx", "1 fc = 10.7639104167097 lx"),
            (1.0, "ac", "ft2", "1 ac = 43560 ft2"),
            (10.0, "kn", "km/h", "10 kn = 18.52 km/h"),
            (1.0, "ft", "in", "1 ft = 12 in"),
            (1.0, "GiB", "MiB", "1 GiB = 1024 MiB"),
            (5.0, "MW", "kW", "5 MW = 5000 kW"),
            (100.0, "km/L", "L/100km", "100 km/L = 1 L/100km"),
            (5.0, "L/100km", "km/L", "5 L/100km = 20 km/L"),
            (1.0, "PiB", "B", "1 PiB = 1125899906842624 B"),
            (1e308, "km", "mi", "1e308 km = 6.21371192237334e307 mi"),
            (0.0, "mpg", "km/L", "0 mpg = 0 km/L"),
        ] {
            assert_eq!(converted(value, from, to), expected);
        }
    }

    #[test]
    fn temperatures() {
        for (value, from, to, expected) in [
            (100.0, "C", "F", "100 °C = 212 °F"),
            (-40.0, "F", "C", "-40 °F = -40 °C"),
            (-459.67, "F", "K", "-459.67 °F = 0 K"),
            (300.0, "K", "C", "300 K = 26.85 °C"),
            (273.16, "K", "C", "273.16 K = 0.01 °C"),
            (3.8e-11, "K", "K", "3.8e-11 K = 3.8e-11 K"),
        ] {
            assert_eq!(converted(value, from, to), expected);
        }
    }

    #[test]
    fn impossible_quantities_are_errors() {
        let registry = UnitRegistry::new();
        for (value, from, to) in [
            (-300.0, "C", "K"),
            (-1.0, "K", "K"),
            (-5.0, "L/100km", "mpg"),
            (-5.0, "mpg", "km/L"),
            (1e-320, "eV", "J"),
            (0.0, "mpg", "L/100km"),
            (1e308, "km", "mm"),
            (5.0, "km", "kg"),
        ] {
            assert!(
                convert(&registry, value, from, to).is_err(),
                "{value} {from}"
            );
        }
    }
}
