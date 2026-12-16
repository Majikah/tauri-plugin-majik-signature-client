//! Consuming-app integration test for the Majik Signature Tauri plugin.
//!
//! This separate host crate depends on the plugin as a normal Cargo dependency
//! and runs tauri-build so the plugin's permission manifest is resolved exactly
//! as it is in an application that consumes the published crate.

use std::sync::{Arc, Mutex};

use majik_signature_client::SharedConnection;
use rusqlite::Connection;
use serde_json::Value;
use tauri::{
    ipc::{CallbackFn, InvokeBody},
    test::{get_ipc_response, mock_builder, INVOKE_KEY},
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
        .build(tauri::generate_context!())
        .expect("build consuming Tauri test app")
}

#[test]
fn exposes_the_198_command_contract_through_consuming_app_ipc() {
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
