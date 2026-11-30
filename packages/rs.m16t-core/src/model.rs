//! Public data structures shared by the parser, workspace index, and graph APIs.

use serde::{Deserialize, Serialize};

/// A zero-based source position using UTF-8 byte columns internally.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Position {
    /// Zero-based line number.
    pub line: u32,
    /// Zero-based byte offset within the line.
    pub character: u32,
}

impl Position {
    /// Creates a source position from a line and column.
    pub const fn new(line: u32, character: u32) -> Self {
        Self { line, character }
    }
}

/// A half-open source range.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SourceRange {
    /// Inclusive start position.
    pub start: Position,
    /// Exclusive end position.
    pub end: Position,
}

impl SourceRange {
    pub(crate) fn on_line(line: usize, start: usize, end: usize) -> Self {
        Self {
            start: Position::new(line as u32, start as u32),
            end: Position::new(line as u32, end as u32),
        }
    }
}

/// Severity used when publishing a validation diagnostic.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    /// The document is invalid.
    Error,
    /// The document is usable but should be reviewed.
    Warning,
    /// Informational feedback.
    Information,
    /// Low-priority editor hint.
    Hint,
}

/// A validation problem associated with a source range.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    /// Stable machine-readable diagnostic code.
    pub code: String,
    /// Diagnostic severity.
    pub severity: DiagnosticSeverity,
    /// Human-readable explanation.
    pub message: String,
    /// Location to highlight in the editor.
    pub range: SourceRange,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MarkerKind {
    RequirementDeclaration,
    DecisionDeclaration,
    RequirementReference,
    DecisionReference,
    TermDeclaration,
    TermReference,
}

impl MarkerKind {
    pub(crate) fn is_declaration(self) -> bool {
        matches!(
            self,
            Self::RequirementDeclaration | Self::DecisionDeclaration | Self::TermDeclaration
        )
    }
    pub(crate) fn is_term(self) -> bool {
        matches!(self, Self::TermDeclaration | Self::TermReference)
    }

    pub(crate) fn is_requirement(self) -> bool {
        matches!(
            self,
            Self::RequirementDeclaration | Self::RequirementReference
        )
    }
}

/// Markdown element in which a marker was found.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ElementKind {
    /// YAML frontmatter.
    Frontmatter,
    /// Markdown heading.
    Heading,
    /// Markdown paragraph.
    Paragraph,
    /// Markdown list item.
    ListItem,
    /// Markdown table cell.
    TableCell,
}

/// Source information retained for navigation and diagnostics.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SourceMetadata {
    /// Path of the source document.
    pub path: String,
    /// Marker range in the source document.
    pub range: SourceRange,
    /// Markdown element containing the marker.
    pub element: ElementKind,
    /// Short surrounding source snippet.
    pub snippet: String,
}

/// A declared requirement or decision.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Declaration {
    /// Uppercase normalized code used for lookup.
    pub code: String,
    /// Code as authored by the document owner.
    pub display_code: String,
    /// Fully-qualified graph identity.
    pub qualified_id: String,
    /// Whether this declaration is a requirement rather than a decision.
    pub requirement: bool,
    /// Explicit requirement-section prefix, when the declaration is in a `:rcs:` section.
    pub section_prefix: Option<String>,
    /// Innermost guideline Rule Code Section, independent of the rule identity.
    #[serde(default)]
    pub rule_section: Option<String>,
    /// Requirement-table ordinal in source order, when the declaration is in a table.
    pub table_ordinal: Option<u32>,
    /// Source metadata for navigation.
    pub source: SourceMetadata,
}

/// A machine-readable requirement-code section declared by an `:rcs:` heading.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RequirementSection {
    /// Section ordinal in source order.
    pub ordinal: u32,
    /// Stable dotted numeric requirement prefix, such as `7.1`.
    pub prefix: String,
    /// Human-readable section title.
    pub title: String,
    /// Source range of the complete heading.
    pub heading_range: SourceRange,
    /// Ordinal of the requirement table owned by this section.
    pub table_ordinal: Option<u32>,
}

/// A guideline section declared by a leading `:rcs:<code> - <title>` heading.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RuleSection {
    /// Stable document-local numeric label; not a rule-code prefix.
    pub code: String,
    /// Authored section title, retaining inline Markdown.
    pub title: String,
    /// Nearest coded ancestor determined by heading structure, not code spelling.
    pub parent_code: Option<String>,
    /// Heading level, one through six.
    pub heading_level: u8,
    /// Exact heading location and owning source path.
    pub source: SourceMetadata,
    /// Exact `:rcs:<code>` marker range for source-faithful presentation.
    pub marker_range: SourceRange,
    /// Full section range, ending at the next equal-or-higher heading or EOF.
    pub section_range: SourceRange,
    /// Introductory Markdown before the first child heading or declaration.
    pub introduction: String,
}

/// Source metadata for a requirements table.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RequirementTable {
    /// Table ordinal in source order among requirement tables.
    pub ordinal: u32,
    /// Prefix of the enclosing `:rcs:` section, if any.
    pub section_prefix: Option<String>,
    /// Title of the enclosing `:rcs:` section, if any.
    pub section_title: Option<String>,
    /// Source range of the header row.
    pub header_range: SourceRange,
    /// Source range of the complete table.
    pub table_range: SourceRange,
    /// First data-row line, zero-based.
    pub first_data_line: u32,
    /// Last data-row line, zero-based.
    pub last_data_line: u32,
}

/// A typed reference to a requirement or decision.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Reference {
    /// Reference target as authored, excluding its marker.
    pub raw: String,
    /// Normalized target code.
    pub code: String,
    /// Optional declaring document for a cross-document reference.
    pub document_id: Option<String>,
    /// Fully-qualified target identity resolved by Core when the source document has an ID.
    pub target_id: Option<String>,
    /// Whether this reference targets a requirement rather than a decision.
    pub requirement: bool,
    /// Source metadata for navigation.
    pub source: SourceMetadata,
}

/// Authored Markdown heading structure for presentation of term references.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TermHeading {
    /// Heading level, from one through six.
    pub level: u8,
    /// Complete heading range, including a Setext underline when present.
    pub range: SourceRange,
    /// Original heading content, excluding delimiters and closing hashes.
    pub content_range: SourceRange,
}

/// A canonical global terminology declaration.
///
/// Local parse records retain rejected declaration occurrences so workspace
/// uniqueness checks can account for every authored declaration. Workspace
/// catalogs contain only structurally valid, unique, active declarations.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TermDeclaration {
    /// Authored lowercase global identity.
    pub id: String,
    /// Symbol family, always `term`.
    pub kind: String,
    /// Preferred label without Markdown formatting.
    pub preferred_term: String,
    /// Original heading-label Markdown, excluding the declaration marker.
    pub heading_markdown: String,
    /// Structural heading level, from one through six for valid declarations.
    pub heading_level: u8,
    /// Owning platform namespace.
    pub platform: String,
    /// Owning domain namespace.
    pub domain: String,
    /// Complete declaration-marker location.
    pub source: SourceMetadata,
    /// Location of the ID token alone.
    pub id_range: SourceRange,
    /// Location of the complete heading, excluding its line terminator.
    pub heading_range: SourceRange,
    /// Location of the original definition body.
    pub definition_range: SourceRange,
    /// Location of the heading and its complete definition section.
    pub section_range: SourceRange,
    /// Original definition-body Markdown.
    pub definition: String,
}

/// An authored terminology-reference occurrence.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TermReference {
    /// Complete authored global target, without normalization.
    pub id: String,
    /// Complete reference-marker location.
    pub source: SourceMetadata,
    /// Location of the ID token alone.
    pub id_range: SourceRange,
    /// Whether workspace resolution found a unique active canonical term.
    pub resolved: bool,
    /// Heading structure when this occurrence is in an ordinary heading.
    pub heading: Option<TermHeading>,
}

/// Validated YAML metadata and document relationships.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
pub struct DocumentMetadata {
    /// Globally unique document identifier.
    pub id: Option<String>,
    /// Supported specification or guideline type, canonicalized to lowercase by parsing.
    pub document_type: Option<String>,
    /// Human-readable document title.
    pub title: Option<String>,
    /// Strict semantic version.
    pub version: Option<String>,
    /// Document owner.
    pub owner: Option<String>,
    /// Author-provided update timestamp.
    pub updated_at: Option<String>,
    /// Lifecycle status.
    pub status: Option<String>,
    /// Optional guideline device applicability. Omission means all devices.
    #[serde(default)]
    pub device: Option<Vec<String>>,
    /// Directed document dependencies.
    pub depends_on: Vec<String>,
    /// Related document identifiers.
    pub related_to: Vec<String>,
    /// Documents superseded by this document.
    pub supersedes: Vec<String>,
}

/// Parsed Markdown document and document-local validation results.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Document {
    /// Workspace path of the document.
    pub path: String,
    /// Parsed YAML metadata.
    pub metadata: DocumentMetadata,
    /// Guideline Rule Code Sections in source order.
    #[serde(default)]
    pub rule_sections: Vec<RuleSection>,
    /// Explicit requirement-code sections in source order.
    pub requirement_sections: Vec<RequirementSection>,
    /// Requirement tables in source order.
    pub requirement_tables: Vec<RequirementTable>,
    /// Requirements and decisions declared in the document.
    pub declarations: Vec<Declaration>,
    /// Typed references found in the document.
    pub references: Vec<Reference>,
    /// Terminology declaration occurrences in authored source order.
    #[serde(default)]
    pub term_declarations: Vec<TermDeclaration>,
    /// Terminology references in authored source order.
    #[serde(default)]
    pub term_references: Vec<TermReference>,
    /// Diagnostics found while parsing this document.
    pub diagnostics: Vec<Diagnostic>,
    /// Original source text.
    pub text: String,
}

impl DocumentMetadata {
    /// Whether `:rc:` declares Rule Codes rather than Requirement Codes.
    pub fn is_guideline(&self) -> bool {
        self.document_type.as_deref().is_some_and(|kind| {
            kind.eq_ignore_ascii_case("guide-eng") || kind.eq_ignore_ascii_case("guide-design")
        })
    }
}

impl Document {
    /// Returns whether this document opts into traceability parsing and validation.
    pub fn is_traceability_document(&self) -> bool {
        self.metadata.document_type.is_some()
    }

    /// Returns whether this document is no longer an active semantic source.
    pub fn is_terminal(&self) -> bool {
        matches!(
            self.metadata
                .status
                .as_deref()
                .map(|status| status.to_ascii_lowercase())
                .as_deref(),
            Some("superseded") | Some("deprecated") | Some("rejected")
        )
    }
}

/// Kind of node in the traceability graph.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum NodeType {
    /// A Markdown document.
    Document,
    /// A requirement declaration.
    Requirement,
    /// A guideline rule declaration.
    Rule,
    /// A decision declaration.
    Decision,
    /// A canonical terminology declaration.
    Term,
    /// An ordinary Markdown source without specification identity.
    SourceFile,
}

/// A graph node and its source location.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    /// Fully-qualified graph identity.
    pub id: String,
    /// Node kind.
    pub node_type: NodeType,
    /// Source document path or URI.
    pub uri: String,
    /// Source range for the node.
    pub range: SourceRange,
}

/// A directed relationship between graph nodes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GraphEdge {
    /// Source node identity.
    pub source: String,
    /// Target node identity.
    pub target: String,
    /// Relationship name, such as `contains` or `references`.
    pub edge_type: String,
    /// Source document or URI for the relationship when available.
    pub uri: Option<String>,
    /// Source range for the relationship when available.
    pub range: Option<SourceRange>,
}

/// Result returned by a bounded graph traversal.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GraphQueryResult {
    /// Nodes visited by the traversal.
    pub nodes: Vec<GraphNode>,
    /// Edges whose endpoints are both in `nodes`.
    pub edges: Vec<GraphEdge>,
}

/// Result of parsing one Markdown document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseResult {
    /// Parsed document, including document-local diagnostics.
    pub document: Document,
}
