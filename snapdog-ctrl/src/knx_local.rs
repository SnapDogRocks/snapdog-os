// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Fabian Schmieder

//! Local-only KNX management over the server's private Unix socket.

use axum::body::Bytes;
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::{Method, Request, StatusCode};
use hyper_util::rt::TokioIo;
use serde::{Deserialize, Serialize};
use std::path::Path;

const SOCKET: &str = "/run/snapdog-knx/knx-control.sock";
const MAX_REPLY: usize = 128 * 1024;

struct AbortOnDrop(tokio::task::JoinHandle<()>);
impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[allow(clippy::struct_excessive_bools)] // Mirrors independent fields in the server's status API.
pub struct DeviceStatus {
    pub online: bool,
    pub programmed: bool,
    pub configured: bool,
    pub programming_mode: bool,
    pub individual_address: String,
    pub group_addresses: u16,
    pub associations: u16,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EffectiveConfiguration {
    pub source: ConfigurationSource,
    pub mqtt_password_ignored: bool,
    pub mqtt_configuration_invalid: bool,
    pub http_port: u16,
    pub tls_enabled: bool,
    pub sample_rate: u32,
    pub bit_depth: u16,
    pub zones: Vec<EffectiveZone>,
    pub clients: Vec<EffectiveClient>,
    pub radio_names: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigurationSource {
    Bootstrap,
    Ets,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EffectiveZone {
    pub name: String,
    pub default_volume: Option<i32>,
    pub max_volume: i32,
    pub seek_interval_secs: u8,
    pub airplay: bool,
    pub spotify: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EffectiveClient {
    pub name: String,
    pub zone_index: usize,
    pub default_volume: i32,
    pub max_volume: i32,
    pub default_latency: i32,
}

async fn request(path: &Path, mode: Option<bool>) -> Result<Bytes, StatusCode> {
    request_at(path, "/device-status", mode).await
}

async fn request_at(
    path: &Path,
    endpoint: &'static str,
    mode: Option<bool>,
) -> Result<Bytes, StatusCode> {
    let task = async {
        let stream = tokio::net::UnixStream::connect(path)
            .await
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let connection = AbortOnDrop(tokio::spawn(async move {
            let _ = connection.await;
        }));
        let (method, uri, body) = mode.map_or((Method::GET, endpoint, ""), |value| {
            (
                Method::PUT,
                "/programming-mode",
                if value { "true" } else { "false" },
            )
        });
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Full::new(Bytes::from_static(body.as_bytes())))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        let result = async {
            let response = sender
                .send_request(req)
                .await
                .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
            if !response.status().is_success() {
                return Err(if response.status() == StatusCode::CONFLICT {
                    StatusCode::CONFLICT
                } else {
                    StatusCode::SERVICE_UNAVAILABLE
                });
            }
            Limited::new(response.into_body(), MAX_REPLY)
                .collect()
                .await
                .map(http_body_util::Collected::to_bytes)
                .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
        }
        .await;
        drop(connection);
        result
    };
    tokio::time::timeout(std::time::Duration::from_secs(5), task)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
}

pub async fn status() -> Result<DeviceStatus, StatusCode> {
    let bytes = request(Path::new(SOCKET), None).await?;
    serde_json::from_slice(&bytes).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}

pub async fn effective_configuration() -> Result<EffectiveConfiguration, StatusCode> {
    let bytes = request_at(Path::new(SOCKET), "/effective-configuration", None).await?;
    serde_json::from_slice(&bytes).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}

pub async fn set_programming_mode(enabled: bool) -> Result<bool, StatusCode> {
    let bytes = request(Path::new(SOCKET), Some(enabled)).await?;
    let actual: bool =
        serde_json::from_slice(&bytes).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    if actual != enabled {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(actual)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Json, Router, routing::get};

    #[tokio::test]
    async fn private_socket_handles_status_and_mode_and_reports_unavailability() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("control.sock");
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let app = Router::new()
            .route("/device-status", get(|| async { Json(serde_json::json!({"online":true,"programmed":true,"configured":true,"programming_mode":false,"individual_address":"1.1.1","group_addresses":2,"associations":3})) }))
            .route("/effective-configuration", get(|| async { Json(serde_json::json!({"source":"bootstrap","mqtt_password_ignored":false,"mqtt_configuration_invalid":false,"http_port":5555,"tls_enabled":false,"sample_rate":48000,"bit_depth":16,"zones":[],"clients":[],"radio_names":[]})) }))
            .route("/programming-mode", axum::routing::put(|Json(value): Json<bool>| async move { Json(value) }));
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let bytes = request(&path, None).await.unwrap();
        let status: DeviceStatus = serde_json::from_slice(&bytes).unwrap();
        assert!(status.online && status.programmed && status.configured);
        let config: EffectiveConfiguration = serde_json::from_slice(
            &request_at(&path, "/effective-configuration", None)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(config.sample_rate, 48_000);
        assert_eq!(request(&path, Some(true)).await.unwrap(), "true");
        server.abort();
        server.await.unwrap_err();
        assert_eq!(
            request(&path, None).await.unwrap_err(),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[tokio::test]
    async fn private_socket_rejects_oversized_responses() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("control.sock");
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let app = Router::new().route(
            "/device-status",
            get(|| async { "x".repeat(MAX_REPLY + 1) }),
        );
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        assert_eq!(
            request(&path, None).await.unwrap_err(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        server.abort();
    }

    #[tokio::test]
    async fn private_socket_propagates_device_mode_conflict() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("control.sock");
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let app = Router::new().route("/device-status", get(|| async { StatusCode::CONFLICT }));
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        assert_eq!(
            request(&path, None).await.unwrap_err(),
            StatusCode::CONFLICT
        );
        server.abort();
    }

    /// Run explicitly with `SNAPDOG_KNX_TEST_SERVER` pointing at a freshly built
    /// `SnapDog` executable. HTTP and streaming bind to loopback, but the KNX
    /// library binds UDP 3671 on all interfaces and `AirPlay` may do likewise.
    /// Run only in an isolated environment with those ports free.
    #[tokio::test]
    #[ignore = "requires a compatible SnapDog executable and an unused KNX/IP port"]
    async fn controller_talks_to_real_snapdog_process() {
        use std::os::unix::fs::PermissionsExt as _;
        let binary = std::env::var_os("SNAPDOG_KNX_TEST_SERVER")
            .expect("set SNAPDOG_KNX_TEST_SERVER to the SnapDog executable");
        let dir = tempfile::tempdir().unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let socket = dir.path().join("knx-control.sock");
        let http_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let stream_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let http = http_listener.local_addr().unwrap().port();
        let streaming = stream_listener.local_addr().unwrap().port();
        drop((http_listener, stream_listener));
        let config = format!(
            "[system]\nstate_dir = {:?}\n[network]\nbind = '127.0.0.1'\n[http]\nport = {http}\n[snapcast]\nstreaming_port = {streaming}\n[mdns]\nenabled = false\n[knx]\nrole = 'device'\nindividual_address = '1.1.100'\nrestart_after_ets = false\n[[zone]]\nname = 'Test'\n",
            dir.path().to_str().unwrap(),
        );
        let config_path = dir.path().join("snapdog.toml");
        std::fs::write(&config_path, config).unwrap();
        let mut child = tokio::process::Command::new(binary)
            .args(["--config", config_path.to_str().unwrap()])
            .current_dir(dir.path())
            .env("SNAPDOG_KNX_LOCAL_SOCKET", &socket)
            .env_remove("SNAPDOG_KNX_LOCAL_GROUP")
            .env_remove("SNAPDOG_KNX_STATE_DIR")
            .env_remove("SNAPDOG_KNX_STATE_GROUP")
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
        let initial = loop {
            if let Some(status) = child.try_wait().unwrap() {
                panic!("SnapDog exited before KNX was ready: {status}");
            }
            if let Ok(bytes) = request(&socket, None).await {
                break bytes;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "SnapDog KNX socket never became ready"
            );
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        };
        let initial: DeviceStatus = serde_json::from_slice(&initial).unwrap();
        assert!(initial.online);
        assert!(!initial.programming_mode);
        assert_eq!(initial.individual_address, "1.1.100");
        let effective: EffectiveConfiguration = serde_json::from_slice(
            &request_at(&socket, "/effective-configuration", None)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(effective.zones[0].name, "Test");
        assert_eq!(request(&socket, Some(true)).await.unwrap(), "true");
        let updated: DeviceStatus =
            serde_json::from_slice(&request(&socket, None).await.unwrap()).unwrap();
        assert!(updated.programming_mode);
        child.kill().await.unwrap();
        child.wait().await.unwrap();
    }
}
