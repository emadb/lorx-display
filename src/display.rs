#![allow(dead_code)]

use epd_waveshare::color::Color;
use epd_waveshare::epd2in13_v2::Display2in13;
use epd_waveshare::graphics::DisplayRotation;

use embedded_graphics::mono_font::iso_8859_16::FONT_9X18_BOLD;
use embedded_graphics::mono_font::MonoTextStyleBuilder;
use embedded_graphics::prelude::*;
use embedded_graphics::text::{Baseline, Text};

use crate::config;

/// Initialize a new display with default rotation settings  
pub fn init_display() -> Display2in13 {
    let mut display = Display2in13::default();
    display.set_rotation(DisplayRotation::Rotate90);
    display
}

/// Draw text at the specified position on the display
pub fn draw_text(display: &mut Display2in13, text: &str, x: i32, y: i32) {
    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_9X18_BOLD)
        .text_color(Color::Black)
        .build();

    Text::with_baseline(text, Point::new(x, y), text_style, Baseline::Top)
        .draw(display)
        .ok();
}

/// Clear the display to white
pub fn clear_display(display: &mut Display2in13) {
    display.clear(Color::White).ok();
}

/// Display an error message centered on the screen
///
/// This is useful for showing error states before going to sleep
pub fn show_error(display: &mut Display2in13, error_msg: &str) {
    clear_display(display);
    
    // Draw "ERROR:" header
    draw_text(display, "ERROR:", config::display::TEXT_START_X, config::display::TEXT_START_Y);
    
    // Draw error message on next line
    draw_text(
        display, 
        error_msg, 
        config::display::TEXT_START_X, 
        config::display::TEXT_START_Y + config::display::LINE_HEIGHT
    );
}
