use std::fmt::Display;
use std::str::Utf8Error;

#[derive(Debug)]
pub struct TraversalError {
    message: String,
    location: usize,
}

impl TraversalError {
    pub fn new(message: String, location: usize) -> Self {
        Self { message, location }
    }

    pub fn fmt(&self) -> String {
        format!("{} at {}", self.message, self.location)
    }
}

impl From<Utf8Error> for TraversalError {
    fn from(error: Utf8Error) -> Self {
        Self::new(format!("Error converting to utf8: {}", error), 0)
    }
}

#[derive(Debug)]
pub struct TranslateError {
    message: String,
}

impl TranslateError {
    pub fn new(message: String) -> Self {
        Self { message }
    }

    pub fn fmt(&self) -> String {
        format!("{}", self.message)
    }
}

impl Display for TranslateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

#[derive(Debug)]
pub struct ProcessError {
    message: String,
    signal: String,
}

impl ProcessError {
    pub fn new(message: String, signal: String) -> Self {
        Self { message, signal }
    }

    pub fn fmt(&self) -> String {
        format!("{}: {}", self.message, self.signal)
    }
}

impl Display for ProcessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.message, self.signal)
    }
}

#[derive(Debug)]
pub struct MapError {
    message: String,
    signal: String,
}

impl MapError {
    pub fn new(message: String, signal: String) -> Self {
        Self { message, signal }
    }

    pub fn fmt(&self) -> String {
        format!("{}: {}", self.message, self.signal)
    }

    pub fn message(&self) -> String {
        self.message.clone()
    }
}

#[derive(Debug)]
pub struct SimulationError {
    message: String,
}

impl SimulationError {
    pub fn new(message: String) -> Self {
        Self { message }
    }

    pub fn fmt(&self) -> String {
        format!("{}", self.message)
    }
}

#[derive(Debug)]
pub struct CheckError {
    message: String,
}

impl CheckError {
    pub fn new(message: String) -> Self {
        Self { message }
    }

    pub fn fmt(&self) -> String {
        format!("{}", self.message)
    }
}
