// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

use lsprotocol::{LSPNotificationMethods, LSPRequestMethods};

#[test]
fn displays_lsp_method_names() {
    let request = LSPRequestMethods::Initialize;
    assert_eq!(request.to_string(), "initialize");
    assert_eq!(serde_json::to_value(request).unwrap(), "initialize");

    for (notification, name) in [
        (
            LSPNotificationMethods::TextDocumentDidOpen,
            "textDocument/didOpen",
        ),
        (LSPNotificationMethods::CancelRequest, "$/cancelRequest"),
    ] {
        assert_eq!(notification.to_string(), name);
        assert_eq!(serde_json::to_value(notification).unwrap(), name);
    }
}
