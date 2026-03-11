//! Configuration constants for the lorx-display application
//!
//! This module centralizes all configuration values to make them
//! easy to find and modify in one place.
//!
//! ## Environment Variables
//! Some values are loaded from environment variables at compile time:
//! - `SSID` - WiFi network name
//! - `PASSWORD` - WiFi password
//! - `API_URL` - API endpoint URL
//!
//! These should be defined in a `.env` file in the project root.

#![allow(dead_code)]

/// WiFi network configuration
pub mod wifi {
    /// WiFi network SSID (loaded from SSID environment variable)
    pub const SSID: &str = env!("SSID");
    
    /// WiFi network password (loaded from PASSWORD environment variable)
    pub const PASSWORD: &str = env!("PASSWORD");
    
    /// Maximum number of access points to scan
    pub const SCAN_MAX_AP: usize = 10;
}

/// API endpoint configuration
pub mod api {
    /// Base API URL for fetching room data (loaded from API_URL environment variable)
    pub const API_URL: &str = env!("API_URL");
    
    /// Maximum number of rooms to handle
    pub const MAX_ROOMS: usize = 10;
    
    /// Size of HTTP request/response buffers
    pub const BUFFER_SIZE: usize = 4096;
    
    /// Size of RX buffer for TLS
    pub const RX_BUFFER_SIZE: usize = 4096;
    
    /// Size of TX buffer for TLS
    pub const TX_BUFFER_SIZE: usize = 4096;
}

/// GPIO pin assignments
pub mod pins {
    /// SPI Clock pin
    pub const SPI_SCK: u8 = 18;
    
    /// SPI MOSI (Master Out Slave In) pin
    pub const SPI_MOSI: u8 = 23;
    
    /// SPI Chip Select pin
    pub const SPI_CS: u8 = 33;
    
    /// E-ink display BUSY pin
    pub const EPD_BUSY: u8 = 22;
    
    /// E-ink display Data/Command pin
    pub const EPD_DC: u8 = 17;
    
    /// E-ink display RESET pin
    pub const EPD_RESET: u8 = 16;
    
    /// Status LED pin
    pub const LED: u8 = 2;
}

/// SPI bus configuration
pub mod spi {
    use esp_hal::time::Rate;
    
    /// SPI bus frequency (4 MHz)
    pub const FREQUENCY: Rate = Rate::from_mhz(4);
    
    /// SPI mode (CPOL=0, CPHA=0)
    pub const MODE: esp_hal::spi::Mode = esp_hal::spi::Mode::_0;
}

/// Display layout configuration
pub mod display {
    /// Starting Y position for text (top margin)
    pub const TEXT_START_Y: i32 = 10;
    
    /// Starting X position for text (left margin)
    pub const TEXT_START_X: i32 = 5;
    
    /// Vertical spacing between lines of text
    pub const LINE_HEIGHT: i32 = 20;
    
    /// Initial display clear delay (seconds)
    pub const INIT_DELAY_SECS: u64 = 5;
}

/// Power management configuration
pub mod power {
    /// Deep sleep duration in seconds (10 minutes)
    pub const DEEP_SLEEP_DURATION_SECS: u64 = 600;
}

/// Memory allocation configuration
pub mod memory {
    /// Heap size for dynamic allocation
    pub const HEAP_SIZE: usize = 98767;
}

/// Network stack configuration
pub mod network {
    /// Number of sockets in the network stack
    pub const STACK_SOCKETS: usize = 3;
    
    /// Connection retry delay in milliseconds
    pub const RETRY_DELAY_MS: u64 = 5000;
    
    /// Network link check interval in milliseconds
    pub const LINK_CHECK_INTERVAL_MS: u64 = 500;
}
