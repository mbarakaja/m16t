use crate::parse_document;

const FRONTMATTER: &str = "---\nid: ENG-TRD-001\ntype: trd\n---\n";

/// Given ordinary, collapsed and expanded admonitions with typed references
/// When Core parses their bodies
/// Then local and qualified references retain their authored source locations
#[test]
fn ensure_admonition_references_preserve_source_locations() {
    // Arrange
    for opening in [
        "!!! note",
        "!!!note",
        "!!! warning inline \"Title\"",
        "??? note",
        "???+ warning",
        "??? \"Title only\"",
    ] {
        let text = format!("{FRONTMATTER}{opening}\n    See :rr:REQ-001 and :dr:ENG-ADR-001/D1.\n");

        // Act
        let document = parse_document("trd/spec.md", &text).document;

        // Assert
        assert_eq!(document.references.len(), 2, "{opening}");
        let requirement = &document.references[0];
        assert_eq!(
            requirement.target_id.as_deref(),
            Some("ENG-TRD-001/REQ-001")
        );
        assert_eq!(requirement.source.range.start.line, 5);
        assert_eq!(requirement.source.range.start.character, 8);
        assert_eq!(requirement.source.range.end.character, 19);
        assert_eq!(
            document.references[1].target_id.as_deref(),
            Some("ENG-ADR-001/D1")
        );
    }
}

/// Given nested admonitions containing list and table references
/// When Core parses the document
/// Then references are found in source order without promoting nested declarations
#[test]
fn ensure_nested_admonition_references_do_not_widen_declarations() {
    // Arrange
    let text = format!(
        "{FRONTMATTER}{}",
        concat!(
            "!!! note\n",
            "    - See :rr:REQ-001.\n\n",
            "    ???+ tip\n",
            "        Follow :dr:ENG-ADR-001/D1.\n\n",
            "    | Reference | Meaning |\n",
            "    |---|---|\n",
            "    | :rr:REQ-002 | Export |\n\n",
            "    Nested :rc:REQ-003 and :dc:D2 are not declarations.\n\n",
            "Top-level :rc:REQ-004 and :rr:REQ-004.\n",
        )
    );

    // Act
    let document = parse_document("trd/spec.md", &text).document;

    // Assert
    assert_eq!(
        document
            .references
            .iter()
            .map(|r| r.raw.as_str())
            .collect::<Vec<_>>(),
        ["REQ-001", "ENG-ADR-001/D1", "REQ-002", "REQ-004"]
    );
    assert_eq!(document.declarations.len(), 1);
    assert_eq!(document.declarations[0].code, "REQ-004");
}

/// Given protected examples inside and outside admonitions
/// When Core scans references
/// Then code, quotes, HTML and existing links remain excluded
#[test]
fn ensure_admonition_examples_remain_protected() {
    // Arrange
    let text = format!(
        "{FRONTMATTER}{}",
        concat!(
            "!!! note\n",
            "    Inline `:rr:REQ-901` and [link :rr:REQ-902](https://example.com).\n\n",
            "    ```markdown\n",
            "    :rr:REQ-903\n",
            "    !!! warning\n",
            "        :rr:REQ-904\n",
            "    ```\n\n",
            "        :rr:REQ-905\n\n",
            "    > :rr:REQ-906\n\n",
            "    <!-- :rr:REQ-907 -->\n\n",
            "    Live :rr:REQ-001.\n\n",
            "Outside the admonition.\n\n",
            "    :rr:REQ-908\n",
        )
    );

    // Act
    let document = parse_document("trd/spec.md", &text).document;

    // Assert
    assert_eq!(
        document
            .references
            .iter()
            .map(|r| r.raw.as_str())
            .collect::<Vec<_>>(),
        ["REQ-001"]
    );
}
