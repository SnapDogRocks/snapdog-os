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
const MAX_REPLY: usize = 8192;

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

async fn request(path: &Path, mode: Option<bool>) -> Result<Bytes, StatusCode> {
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
        let (method, uri, body) = mode.map_or((Method::GET, "/device-status", ""), |value| {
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
            .route("/programming-mode", axum::routing::put(|Json(value): Json<bool>| async move { Json(value) }));
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let bytes = request(&path, None).await.unwrap();
        let status: DeviceStatus = serde_json::from_slice(&bytes).unwrap();
        assert!(status.online && status.programmed && status.configured);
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
}
