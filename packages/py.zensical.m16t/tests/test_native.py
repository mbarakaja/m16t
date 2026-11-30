from __future__ import annotations

from zensical_m16t import native


def test_document_input_workspace_index_uses_core_qualified_references():
    """
    Given two documents use the same local requirement code
    When the document-input workspace API is called
    Then Core returns qualified declarations and a document-local reference target
    """
    # Arrange
    documents = [
        {
            "path": "product/order.md",
            "text": "---\nid: ORDER-PRD-001\ntype: prd\n---\n:rc:REQ-001",
        },
        {
            "path": "product/trd.md",
            "text": "---\nid: ORDER-TRD-001\ntype: trd\n---\n:rr:ORDER-PRD-001/REQ-001",
        },
    ]

    # Act
    result = native.build_workspace_index_from_documents(documents)

    # Assert
    assert [item["path"] for item in result["documents"]] == [
        "product/order.md",
        "product/trd.md",
    ]
    assert result["declarations"][0]["qualified_id"] == "ORDER-PRD-001/REQ-001"
    assert result["references"][0]["target_id"] == "ORDER-PRD-001/REQ-001"


def test_filesystem_workspace_index_uses_a_separate_configuration_root(tmp_path):
    """
    Given content and configuration roots are different directories
    When the filesystem workspace API is called
    Then discovery uses the configuration loaded from the explicit config root
    """
    # Arrange
    content_root = tmp_path / "content"
    config_root = tmp_path / "workspace"
    (content_root / "keep").mkdir(parents=True)
    (content_root / "skip").mkdir()
    config_root.mkdir()
    document = "---\nid: KEEP-PRD-001\ntype: prd\n---\n:rc:REQ-001\n"
    (content_root / "keep" / "page.md").write_text(document, encoding="utf-8")
    (content_root / "skip" / "page.md").write_text(document, encoding="utf-8")
    (config_root / "m16t.toml").write_text(
        '[workspace]\nincludes = ["."]\nexcludes = ["skip"]\n',
        encoding="utf-8",
    )

    # Act
    result = native.build_workspace_index(str(content_root), str(config_root))

    # Assert
    assert [item["path"] for item in result["documents"]] == ["keep/page.md"]
    assert [item["source"]["path"] for item in result["declarations"]] == [
        "keep/page.md"
    ]
