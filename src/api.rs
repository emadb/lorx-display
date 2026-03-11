#![allow(dead_code)]

use defmt::info;
use embassy_net::{
    Stack,
    dns::DnsSocket,
    tcp::client::{TcpClient, TcpClientState},
};
use embassy_time::{Duration, Timer};
use heapless::String;
use serde::Deserialize;
use reqwless::client::{HttpClient, TlsConfig};

use crate::config;
use crate::error::{Error, Result as AppResult};

/// Data structure representing a room's temperature and status
#[derive(Deserialize, Debug)]
pub struct RoomData {
    pub temp: f32,
    pub room_name: String<32>,
    pub status: String<32>,
}

/// Wait for the network stack to establish a connection and obtain an IP address
pub async fn wait_for_connection(stack: Stack<'_>) {
    use esp_println::println;
    println!("Waiting for link to be up");
    loop {
        if stack.is_link_up() {
            break;
        }
        Timer::after(Duration::from_millis(config::network::LINK_CHECK_INTERVAL_MS)).await;
    }

    println!("Waiting to get IP address...");
    loop {
        if let Some(config) = stack.config_v4() {
            println!("Got IP: {}", config.address);
            break;
        }
        Timer::after(Duration::from_millis(config::network::LINK_CHECK_INTERVAL_MS)).await;
    }
}

/// Fetch room data from the API endpoint
///
/// # Arguments
/// * `stack` - Network stack reference
/// * `tls_seed` - Random seed for TLS operations
///
/// # Returns
/// A Result containing a vector of up to 10 room data entries, or an Error
///
/// # Errors
/// Returns an error if:
/// - The HTTP request fails
/// - The response cannot be read
/// - The response is not valid UTF-8
/// - The JSON cannot be parsed
pub async fn fetch_room_data(
    stack: Stack<'_>,
    tls_seed: u64,
) -> AppResult<heapless::Vec<RoomData, 10>> {
    let mut rx_buffer = [0; config::api::RX_BUFFER_SIZE];
    let mut tx_buffer = [0; config::api::TX_BUFFER_SIZE];
    let dns = DnsSocket::new(stack);
    let tcp_state = TcpClientState::<1, 4096, 4096>::new();
    let tcp = TcpClient::new(stack, &tcp_state);

    let tls = TlsConfig::new(
        tls_seed,
        &mut rx_buffer,
        &mut tx_buffer,
        reqwless::client::TlsVerify::None,
    );

    let mut client = HttpClient::new_with_tls(&tcp, &dns, tls);
    let mut buffer = [0u8; config::api::BUFFER_SIZE];
    
    // Make HTTP request
    let mut http_req = client
        .request(
            reqwless::request::Method::GET,
            config::api::API_URL,
        )
        .await
        .map_err(|_| Error::HttpRequest)?;
    
    // Send request and get response
    let response = http_req.send(&mut buffer)
        .await
        .map_err(|_| Error::HttpRequest)?;

    info!("Got response");
    
    // Read response body
    let res = response.body().read_to_end()
        .await
        .map_err(|_| Error::HttpResponse)?;

    // Convert to UTF-8 string
    let content = core::str::from_utf8(res)
        .map_err(|_| Error::Utf8Error)?;
    
    use esp_println::println;
    println!("Response: {}", content);

    // Parse JSON array into Vec of RoomData
    let (rooms, _): (heapless::Vec<RoomData, 10>, _) = 
        serde_json_core::from_str(content)
            .map_err(|_| Error::JsonParse)?;
    
    info!("Parsed {} rooms", rooms.len());
    
    Ok(rooms)
}
