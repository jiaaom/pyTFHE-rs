use std::convert::Infallible;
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
