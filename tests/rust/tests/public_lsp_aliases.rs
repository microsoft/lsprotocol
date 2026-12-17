// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License.

use lsprotocol::{LSPArray, LSPObject};

#[test]
fn lsp_aliases_are_available_to_consumers() {
    let object: LSPObject = serde_json::from_str(r#"{"enabled":true}"#).unwrap();
    assert_eq!(object, serde_json::json!({"enabled": true}));

    let array: LSPArray = serde_json::from_str("[true, null]").unwrap();
    assert_eq!(
        serde_json::to_value(array).unwrap(),
        serde_json::json!([true, null])
    );
}
