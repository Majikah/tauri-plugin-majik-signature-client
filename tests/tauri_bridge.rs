//! Tauri IPC bridge coverage for the registered signature plugin commands.
//!
//! This uses Tauri's MockRuntime to exercise the real plugin registration,
//! generated command handler, argument decoding and serialized IPC response.
//! It does not launch an OS-native WebView; consuming-app GUI smoke testing
//! remains a separate release-owner check.

use std::sync::{Arc, Mutex};

use majik_signature_client::SharedConnection;
use rusqlite::Connection;
use serde_json::Value;
use tauri::{
    ipc::{CallbackFn, InvokeBody},
    test::{get_ipc_response, mock_builder, mock_context, noop_assets, INVOKE_KEY},
    webview::InvokeRequest,
    WebviewWindowBuilder,
};
use tauri_plugin_majik_signature_client::init;

fn ipc_request(command: &str) -> InvokeRequest {
    InvokeRequest {
        cmd: command.to_owned(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: if cfg!(any(windows, target_os = "android")) {
            "http://tauri.localhost"
        } else {
            "tauri://localhost"
        }
        .parse()
        .expect("valid Tauri test origin"),
        body: InvokeBody::default(),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_owned(),
    }
}

fn test_app() -> tauri::App<tauri::test::MockRuntime> {
    let connection: SharedConnection = Arc::new(Mutex::new(
        Connection::open_in_memory().expect("in-memory SQLite"),
    ));
    mock_builder()
        .plugin(init(connection))
        .build(tauri::generate_context!("tests/fixtures/tauri.conf.json"))
        .expect("build plugin test app")
}

#[test]
fn exposes_the_contract_handshake_through_registered_plugin_ipc() {
    let app = test_app();
    let webview = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .expect("build mock webview");

    let response = get_ipc_response(
        &webview,
        ipc_request("plugin:majik-signature-client|get_contract_info"),
    )
    .expect("invoke get_contract_info through Tauri IPC")
    .deserialize::<Value>()
    .expect("deserialize IPC response");

    assert_eq!(response["apiVersion"], "2.3.2");
    assert_eq!(response["contractVersion"], "2.3.2");
    assert_eq!(response["commandCount"], 198);

    let features = response["features"]
        .as_array()
        .expect("contract features must be an array");
    for required in [
        "versioned-record-parse-verify",
        "v2-inspection-seal",
        "v2-chain-revision-order",
        "v2-buffered-batch-sign-verify",
        "v2-signroom-session",
        "v2-tsa-sign-verify",
        "v2-detached-mjksmap",
        "v2-detached-tsa-attachment",
        "v2-buffered-session-context",
    ] {
        assert!(
            features.iter().any(|feature| feature == required),
            "missing native contract feature: {required}"
        );
    }
}
