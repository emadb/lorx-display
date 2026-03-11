#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_time::{Delay, Duration, Timer};
use heapless::String;
use core::fmt::Write;

use embassy_net::{
    DhcpConfig, Runner, StackResources,
};

use esp_hal::clock::CpuClock;
use esp_hal::rng::Rng;
use esp_hal::timer::timg::TimerGroup;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};
use esp_hal::rtc_cntl::{Rtc, sleep::TimerWakeupSource};
use embedded_hal_bus::spi::ExclusiveDevice;

// SPI
use esp_hal::spi;
use esp_hal::spi::master::Spi;

// E-ink display
use epd_waveshare::epd2in13_v2::Epd2in13;
use epd_waveshare::prelude::WaveshareDisplay;

use esp_println::{self as _, println};
use esp_radio::wifi::{
    ClientConfig, ModeConfig, ScanConfig, WifiController, WifiDevice, WifiEvent, WifiStaState,
};

// Import our modules
use wifi_async_http::api;
use wifi_async_http::config;
use wifi_async_http::display;
use wifi_async_http::error;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

extern crate alloc;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

// If you are okay with using a nightly compiler, you can use the macro provided by the static_cell crate: https://docs.rs/static_cell/2.1.0/static_cell/macro.make_static.html

macro_rules! mk_static {
    ($t:ty,$val:expr) => {{
        static STATIC_CELL: static_cell::StaticCell<$t> = static_cell::StaticCell::new();
        #[deny(unused_attributes)]
        let x = STATIC_CELL.uninit().write(($val));
        x
    }};
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // generator version: 1.0.0

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[unsafe(link_section = ".dram2_uninit")] size: wifi_async_http::config::memory::HEAP_SIZE);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    info!("Embassy initialized!");

    // let radio_init = esp_radio::init().expect("Failed to initialize Wi-Fi/BLE controller");
    let rng = Rng::new();
    let radio_init = &*mk_static!(
        esp_radio::Controller<'static>,
        esp_radio::init().expect("Failed to initialize Wi-Fi/BLE controller")
    );
// --------------------

    let spi_bus = Spi::new(
        peripherals.SPI2,
        spi::master::Config::default()
            .with_frequency(config::spi::FREQUENCY)
            .with_mode(config::spi::MODE),
    )
    .expect("Failed to initialize SPI bus")
    .with_sck(peripherals.GPIO18)
    .with_mosi(peripherals.GPIO23);

    let cs = Output::new(peripherals.GPIO33, Level::Low, OutputConfig::default());
    let mut spi_dev = ExclusiveDevice::new(spi_bus, cs, Delay)
        .expect("Failed to create SPI device");

    // Initialize Display
    let busy_in = Input::new(
        peripherals.GPIO22,
        InputConfig::default().with_pull(Pull::None),
    );
    let mut led = Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());
    let dc = Output::new(peripherals.GPIO17, Level::Low, OutputConfig::default());
    let reset = Output::new(peripherals.GPIO16, Level::Low, OutputConfig::default());
    
    let mut display_buffer = display::init_display();
    let mut epd = Epd2in13::new(&mut spi_dev, busy_in, dc, reset, &mut Delay, None)
        .expect("Failed to initialize e-ink display");
    
    // Clear any existing image
    if let Err(_e) = epd.clear_frame(&mut spi_dev, &mut Delay) {
        defmt::warn!("Failed to clear display frame");
    }
    display::clear_display(&mut display_buffer);
    if let Err(_e) = epd.update_and_display_frame(&mut spi_dev, display_buffer.buffer(), &mut Delay) {
        defmt::warn!("Failed to update display during init");
    }
    
    Timer::after(Duration::from_secs(config::display::INIT_DELAY_SECS)).await;

    led.set_high();


// --------------------
    let (wifi_controller, interfaces) =
        esp_radio::wifi::new(&radio_init, peripherals.WIFI, Default::default())
            .expect("Failed to initialize Wi-Fi controller");

    let wifi_interface = interfaces.sta;

    let net_seed = rng.random() as u64 | ((rng.random() as u64) << 32);
    let tls_seed = rng.random() as u64 | ((rng.random() as u64) << 32);

    let dhcp_config = DhcpConfig::default();
    let config = embassy_net::Config::dhcpv4(dhcp_config);

    // Init network stack
    let (stack, runner) = embassy_net::new(
        wifi_interface,
        config,
        mk_static!(StackResources<3>, StackResources::<3>::new()),
        net_seed,
    );

    spawner.spawn(connection(wifi_controller)).ok();
    spawner.spawn(net_task(runner)).ok();

    // Wait for network connection
    api::wait_for_connection(stack).await;

    // Fetch data from API with error handling
    led.toggle();
    
    let fetch_result = api::fetch_room_data(stack, tls_seed).await;
    
    match fetch_result {
        Ok(rooms) => {
            info!("Successfully fetched {} rooms", rooms.len());
            
            // Update display with room data
            display::clear_display(&mut display_buffer);
            
            let mut y = config::display::TEXT_START_Y;
            for room in rooms.iter() {
                let mut text: String<64> = String::new();
                let status = if room.status == "idle" { " " } else { "*" };
                if write!(&mut text, "{} {}: {:.1}", status, room.room_name, room.temp).is_err() {
                    defmt::warn!("Failed to format room text");
                    continue;
                }
                display::draw_text(&mut display_buffer, &text, config::display::TEXT_START_X, y);
                y += config::display::LINE_HEIGHT;
            }
            
            // Update the physical display
            if let Err(_e) = epd.update_and_display_frame(&mut spi_dev, display_buffer.buffer(), &mut Delay) {
                defmt::error!("Failed to update display with room data");
                // Continue anyway - data was fetched successfully
            }
        }
        Err(e) => {
            // Log the error
            error::log_error_context(&e, "Failed to fetch room data");
            
            // Show error on display
            display::show_error(&mut display_buffer, e.message());
            
            // Try to update display with error message
            if let Err(_display_err) = epd.update_and_display_frame(&mut spi_dev, display_buffer.buffer(), &mut Delay) {
                defmt::error!("Failed to show error on display");
            }
            
            // Continue to sleep even on error - will retry on next wake
        }
    }

    led.set_low();

    info!("Going to deep sleep for {} seconds", config::power::DEEP_SLEEP_DURATION_SECS);
    
    // Configure deep sleep timer and enter sleep mode
    // Duration is configured in config::power::DEEP_SLEEP_DURATION_SECS
    let mut rtc = Rtc::new(peripherals.LPWR);
    let timer = TimerWakeupSource::new(core::time::Duration::from_secs(config::power::DEEP_SLEEP_DURATION_SECS));
    rtc.sleep_deep(&[&timer]);
}

#[embassy_executor::task]
async fn connection(mut controller: WifiController<'static>) {
    println!("start connection task");
    println!("Device capabilities: {:?}", controller.capabilities());
    loop {
        if esp_radio::wifi::sta_state() == WifiStaState::Connected {
            controller.wait_for_event(WifiEvent::StaDisconnected).await;
            Timer::after(Duration::from_millis(5000)).await
        }
        
        if !matches!(controller.is_started(), Ok(true)) {
            let client_config = ModeConfig::Client(
                ClientConfig::default()
                    .with_ssid(config::wifi::SSID.into())
                    .with_password(config::wifi::PASSWORD.into()),
            );
            
            if let Err(e) = controller.set_config(&client_config) {
                println!("Failed to set WiFi config: {:?}", e);
                Timer::after(Duration::from_millis(config::network::RETRY_DELAY_MS)).await;
                continue;
            }
            
            println!("Starting wifi");
            match controller.start_async().await {
                Ok(_) => println!("Wifi started!"),
                Err(e) => {
                    println!("Failed to start WiFi: {:?}", e);
                    Timer::after(Duration::from_millis(config::network::RETRY_DELAY_MS)).await;
                    continue;
                }
            }

            println!("Scan");
            let scan_config = ScanConfig::default().with_max(config::wifi::SCAN_MAX_AP);
            match controller.scan_with_config_async(scan_config).await {
                Ok(result) => {
                    for ap in result {
                        println!("{:?}", ap);
                    }
                }
                Err(e) => {
                    println!("WiFi scan failed: {:?}", e);
                    // Continue anyway - scan is optional
                }
            }
        }
        println!("About to connect...");

        match controller.connect_async().await {
            Ok(_) => println!("Wifi connected!"),
            Err(e) => {
                println!("Failed to connect to wifi: {:?}", e);
                Timer::after(Duration::from_millis(config::network::RETRY_DELAY_MS)).await
            }
        }
    }
}

#[embassy_executor::task]
async fn net_task(mut runner: Runner<'static, WifiDevice<'static>>) {
    runner.run().await
}