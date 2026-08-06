// SPDX-License-Identifier: MIT OR Apache-2.0
//! TPT Cambium ESP32 edge firmware (Phase 2).
//!
//! Connects to WiFi, reads a sensor sample, and POSTs it to the brain's
//! gateway at `/api/organs/grid/ingest` (the Phase 3 sensor-integration
//! pattern). Runs on both ESP32-C3 (RISC-V) and ESP32-S3 (Xtensa) — the target
//! triple selects the chip; the code is identical.
//!
//! Build (after `espup install`):
//!   cargo +esp build --target riscv32imc-esp-espidf -p tpt-cambium-fw-esp32   # C3/C6
//!   cargo +esp build --target xtensa-esp32s3-espidf -p tpt-cambium-fw-esp32   # S3

use anyhow::Result;
use embedded_svc::wifi::{AuthMethod, ClientConfiguration, Configuration};
use embedded_svc::http::client::Client as HttpClient;
use embedded_svc::http::Method;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::http::client::EspHttpConnection;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{BlockingWifi, EspWifi};
use esp_idf_svc::sys::link_patches;
use log::info;
use serde_json::json;
use std::thread;
use std::time::Duration;

// Override with your site's credentials (or read from NVS/flash in production).
const WIFI_SSID: &str = match option_env!("WIFI_SSID") {
    Some(s) => s,
    None => "TPT-CAMBIUM",
};
const WIFI_PASS: &str = match option_env!("WIFI_PASS") {
    Some(s) => s,
    None => "changeme",
};
const GATEWAY_URL: &str = "http://192.168.1.10:8080/api/organs/grid/ingest";

fn main() -> Result<()> {
    link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let sys_loop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(&sys_loop, None, Some(nvs))?,
        &sys_loop,
    )?;

    wifi.set_configuration(&Configuration::Client(ClientConfiguration {
        ssid: WIFI_SSID.into(),
        password: WIFI_PASS.into(),
        auth_method: AuthMethod::WPA2Personal,
        ..Default::default()
    }))?;

    wifi.start()?;
    wifi.connect()?;
    while !wifi.is_connected().unwrap_or(false) {
        thread::sleep(Duration::from_millis(500));
    }
    info!("WiFi connected: {:?}", wifi.sta_netif().get_ip_info());

    let mut http = HttpClient::wrap(EspHttpConnection::new(&Default::default())?);

    loop {
        // Replace with a real ADC/gpio sensor read; this is a placeholder sample.
        let soc = 80.0 + (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            % 10) as f32;
        let body = json!({
            "battery_soc_pct": soc,
            "solar_w": 250.0,
            "load_w": 120.0,
        })
        .to_string();

        match http.post(GATEWAY_URL, &[("Content-Type", "application/json")], &body.into_bytes()) {
            Ok(_response) => info!("reported organ state to {GATEWAY_URL}"),
            Err(e) => log::error!("report failed: {e}"),
        }

        thread::sleep(Duration::from_secs(30));
    }
}
