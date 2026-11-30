use super::*;

/// Given a guideline rule and a PRD adopting it
/// When hover, completion, definition, and rename requests run over JSON-RPC
/// Then rules retain their own kind and references update without changing code families
#[test]
fn ensure_guideline_rule_navigation_and_rename_use_rule_semantics() {
    // Arrange
    let guide = include_str!("../../../../fixtures/guidelines/web.md");
    let consumer = typed_document(
        "custom-adoption",
        "draft",
        "# Adoption\n\nFollow :rr:guide-ux-web-001/R001.",
    );
    let mut server = TestServer::start(&[("guide.md", guide), ("consumer.md", &consumer)]);
    let token = position(guide, "R001");
    // Act
    let hover = server.call(
        "textDocument/hover",
        server.position_params("guide.md", token.clone()),
    );
    let completion = server.call(
        "textDocument/completion",
        server.position_params("guide.md", token.clone()),
    );
    let definition = server.call(
        "textDocument/definition",
        server.position_params("consumer.md", position(&consumer, "guide-ux-web-001/R001")),
    );
    let mut invalid = server.position_params("guide.md", token.clone());
    invalid["newName"] = json!("REQ-002");
    let invalid = server.call("textDocument/rename", invalid);
    let mut valid = server.position_params("guide.md", token);
    valid["newName"] = json!("R002");
    let rename = server.call("textDocument/rename", valid);
    // Assert
    assert!(hover["result"]["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("**Rule**"));
    assert!(completion["result"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["label"] == "R001" && item["detail"] == "Rule"));
    assert!(!definition["result"].is_null());
    assert!(invalid.get("error").is_some());
    assert_eq!(rename["result"]["changes"].as_object().unwrap().len(), 2);
    server.shutdown();
}
