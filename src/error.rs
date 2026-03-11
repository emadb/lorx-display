//! Error types and utilities for the lorx-display application

#![allow(dead_code)]

use defmt::Format;

/// Application-wide error type
#[derive(Debug, Format)]
pub enum Error {
    /// Network connection failed
    NetworkConnection,
    
    /// HTTP request failed
    HttpRequest,
    
    /// Failed to parse HTTP response
    HttpResponse,
    
    /// Failed to parse JSON data
    JsonParse,
    
    /// UTF-8 decoding error
    Utf8Error,
    
    /// Display initialization failed
    DisplayInit,
    
    /// Display update failed
    DisplayUpdate,
    
    /// SPI communication error
    SpiError,
    
    /// WiFi connection error
    WifiError,
    
    /// Generic error with message
    Other(&'static str),
}

impl Error {
    /// Get a user-friendly error message
    pub fn message(&self) -> &'static str {
        match self {
            Error::NetworkConnection => "Network connection failed",
            Error::HttpRequest => "HTTP request failed",
            Error::HttpResponse => "HTTP response error",
            Error::JsonParse => "JSON parse error",
            Error::Utf8Error => "Text encoding error",
            Error::DisplayInit => "Display init failed",
            Error::DisplayUpdate => "Display update failed",
            Error::SpiError => "SPI error",
            Error::WifiError => "WiFi error",
            Error::Other(msg) => msg,
        }
    }
}

/// Result type alias for application errors
pub type Result<T> = core::result::Result<T, Error>;

/// Log an error and continue execution
pub fn log_error(error: &Error) {
    defmt::error!("Error: {:?} - {}", error, error.message());
}

/// Log an error with context and continue execution
pub fn log_error_context(error: &Error, context: &str) {
    defmt::error!("{}: {:?} - {}", context, error, error.message());
}
