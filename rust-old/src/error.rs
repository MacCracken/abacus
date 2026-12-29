//! Error types for Abacus.

/// Everything that can go wrong between what was typed and a displayed result.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum AbacusError {
    #[error(transparent)]
    Eval(#[from] abaco::EvalError),

    #[error(transparent)]
    Unit(#[from] abaco::UnitError),

    #[error("Expression too long (the limit is {max} bytes)")]
    TooLong { max: usize },

    #[error("Result is too large")]
    Overflow,

    #[error("Result is too small")]
    Underflow,

    #[error("Result is undefined")]
    Undefined,

    #[error("{0} needs whole numbers, and none past 9007199254740991")]
    NotAnInteger(&'static str),

    #[error("This would take too long to compute")]
    TooExpensive,

    #[error("'{0}' is built in and cannot be assigned")]
    ReservedName(String),

    #[error("Invalid number")]
    InvalidNumber,

    #[error("Write a conversion as: convert 5 km to miles")]
    ConversionSyntax,

    #[error("Unknown unit: {typed} ({symbol} is {name})")]
    OtherUnit {
        typed: String,
        symbol: String,
        name: String,
    },

    #[error("Below absolute zero")]
    BelowAbsoluteZero,

    #[error("Fuel economy must be greater than zero")]
    NotPositive,

    #[error("No exchange rates available for {from} to {to}")]
    NoExchangeRate { from: String, to: String },
}

pub type Result<T> = std::result::Result<T, AbacusError>;
