//! Error types for Abacus.

#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum AbacusError {
    #[error("Evaluation error: {0}")]
    Eval(#[from] abaco::EvalError),

    #[error("Unit conversion error: {0}")]
    Unit(#[from] abaco::UnitError),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[allow(dead_code)]
pub type Result<T> = std::result::Result<T, AbacusError>;
