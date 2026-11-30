use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

use crate::commands::{CommandError, CommandRequest, DeclarationKind};

#[derive(Debug, Parser)]
#[command(
    name = "m16t",
    version,
    about = "Query, validate, and mutate m16t traceability data"
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Query graph relationships or declarations.
    Query(QueryArgs),
    /// Collect guideline rules, optionally filtered by type and device (including globals).
    Rules(RulesArgs),
    /// Validate traceability documents in a workspace or one document.
    Validate(ValidateArgs),
    /// List and mutate structured requirement tables.
    Requirements(RequirementsArgs),
    /// Perform validated specification writes.
    Write(WriteArgs),
}

#[derive(Debug, Args)]
struct RulesArgs {
    /// Guideline type: guide-eng or guide-design; omitted means both.
    #[arg(long = "type")]
    document_type: Option<String>,
    /// Device: web, phone, or tablet; omitted means all devices.
    #[arg(long)]
    device: Option<String>,
    #[arg(long, default_value = ".")]
    root: PathBuf,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct WriteArgs {
    #[command(subcommand)]
    command: WriteCommand,
}

#[derive(Debug, Subcommand)]
enum WriteCommand {
    /// Write frontmatter metadata to one or more explicit targets.
    Meta(WriteRequestArgs),
    /// Write a complete document through the Core validation boundary.
    Document(WriteRequestArgs),
    /// Write a requirement through the allocator.
    Requirement(WriteRequestArgs),
    /// Write a decision through the allocator.
    Decision(WriteRequestArgs),
    /// Append a guideline rule using document-local RNNN allocation.
    Rule(WriteRequestArgs),
}

#[derive(Debug, Args)]
struct WriteRequestArgs {
    /// JSON request payload for the selected write operation.
    #[arg(long)]
    request: String,
    /// Workspace root. Defaults to the current directory.
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Emit machine-readable JSON.
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct RequirementsArgs {
    #[command(subcommand)]
    command: RequirementsCommand,
}

#[derive(Debug, Subcommand)]
enum RequirementsCommand {
    /// List requirement rows from a document.
    List(RequirementDocumentArgs),
    /// Add a requirement row and allocate its code.
    Add(RequirementAddArgs),
}

#[derive(Debug, Args)]
struct RequirementDocumentArgs {
    /// Workspace-relative path to the document.
    #[arg(value_name = "PATH")]
    path: PathBuf,
    /// Workspace root. Defaults to the current directory.
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Emit machine-readable JSON.
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct RequirementAddArgs {
    /// Workspace-relative path to the document.
    #[arg(value_name = "PATH")]
    path: PathBuf,
    /// Requirement statement.
    #[arg(long)]
    text: String,
    /// Requirement priority.
    #[arg(long, default_value = "should")]
    priority: String,
    /// Why the requirement exists and what it justifies.
    #[arg(long)]
    reasoning: String,
    /// Acceptance criterion; repeat for multiple criteria.
    #[arg(long = "acceptance", action = ArgAction::Append)]
    acceptance: Vec<String>,
    /// Requirement lifecycle status.
    #[arg(long, default_value = "draft")]
    status: String,
    /// Expected document type (`prd`, `brd`, or `trd`).
    #[arg(long = "type")]
    document_type: Option<String>,
    /// Explicit requirement section prefix, such as `7.2`.
    #[arg(long = "section-prefix")]
    section_prefix: Option<String>,
    /// Requirement table ordinal in source order.
    #[arg(long = "table-ordinal")]
    table_ordinal: Option<u32>,
    /// Workspace root. Defaults to the current directory.
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Emit machine-readable JSON.
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct ValidateArgs {
    /// Validation scope: `workspace` (default) or `document`.
    #[arg(value_name = "SCOPE")]
    scope: Option<String>,
    /// Workspace-relative document path for document validation.
    #[arg(value_name = "PATH")]
    path: Option<PathBuf>,
    /// Read the document content from stdin instead of disk.
    #[arg(long)]
    stdin: bool,
    /// Workspace root. Defaults to the current directory.
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Emit machine-readable JSON.
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct QueryArgs {
    /// A graph ID, `document` followed by a document ID, or `documents` for type-filtered listing.
    #[arg(value_name = "TARGET_OR_MODE")]
    target_or_mode: String,
    /// Document ID when TARGET_OR_MODE is `document`, or graph ID after `graph`.
    #[arg(value_name = "TARGET_ID")]
    target_id: Option<String>,
    /// Workspace root. Defaults to the current directory.
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Graph traversal direction.
    #[arg(long, value_enum, default_value_t = Direction::Both)]
    direction: Direction,
    /// Maximum graph traversal depth. Use -1 for unbounded traversal.
    #[arg(long, allow_hyphen_values = true, default_value_t = 2)]
    depth: i32,
    /// Maximum number of graph nodes to return.
    #[arg(long, default_value_t = 100)]
    limit: usize,
    /// Declaration kind for document queries.
    #[arg(long, value_enum)]
    kind: Option<Kind>,
    /// Document type for listing document queries.
    #[arg(long = "type", value_name = "TYPE")]
    document_type: Option<String>,
    /// Case-insensitive query against document ID, title, path, or status.
    #[arg(long)]
    query: Option<String>,
    /// Exact workspace-relative source path for term listing.
    #[arg(long)]
    path: Option<PathBuf>,
    /// Owning platform or platform.module namespace for term listing.
    #[arg(long)]
    owner: Option<String>,
    /// Emit machine-readable JSON.
    #[arg(long)]
    json: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum Direction {
    Upstream,
    Downstream,
    Both,
}

impl Direction {
    fn as_str(self) -> &'static str {
        match self {
            Self::Upstream => "upstream",
            Self::Downstream => "downstream",
            Self::Both => "both",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum Kind {
    Requirement,
    Decision,
    Rule,
}

impl From<Kind> for DeclarationKind {
    fn from(value: Kind) -> Self {
        match value {
            Kind::Requirement => Self::Requirement,
            Kind::Decision => Self::Decision,
            Kind::Rule => Self::Rule,
        }
    }
}

impl Cli {
    pub(crate) fn into_request(self) -> Result<CommandRequest, CommandError> {
        match self.command {
            Command::Rules(args) => Ok(CommandRequest::Rules {
                root: args.root,
                document_type: args.document_type,
                device: args.device,
            }),
            Command::Validate(args) => {
                let _ = args.json;
                let path = match args.scope.as_deref() {
                    None | Some("workspace") if args.path.is_none() && !args.stdin => None,
                    Some("document") => Some(args.path.ok_or_else(|| {
                        CommandError::new(
                            "missing-target",
                            "validate document requires a document path",
                        )
                    })?),
                    Some("workspace") => {
                        return Err(CommandError::new(
                            "invalid-target",
                            "workspace validation does not accept a document path or --stdin",
                        ));
                    }
                    Some(scope) => {
                        return Err(CommandError::new(
                            "invalid-target",
                            format!("unknown validation scope `{scope}`"),
                        ));
                    }
                    None => {
                        return Err(CommandError::new(
                            "invalid-target",
                            "--stdin and a document path require `validate document`",
                        ));
                    }
                };
                Ok(CommandRequest::Validate {
                    root: args.root,
                    path,
                    stdin: args.stdin,
                })
            }
            Command::Query(args) => args.into_request(),
            Command::Requirements(args) => args.into_request(),
            Command::Write(args) => args.into_request(),
        }
    }
}

impl RequirementsArgs {
    fn into_request(self) -> Result<CommandRequest, CommandError> {
        match self.command {
            RequirementsCommand::List(args) => {
                let _ = args.json;
                Ok(CommandRequest::RequirementsList {
                    root: args.root,
                    path: args.path,
                })
            }
            RequirementsCommand::Add(args) => {
                let RequirementAddArgs {
                    path,
                    text,
                    priority,
                    reasoning,
                    acceptance,
                    status,
                    document_type,
                    section_prefix,
                    table_ordinal,
                    root,
                    json,
                } = args;
                let _ = json;
                if text.trim().is_empty() {
                    return Err(CommandError::new(
                        "missing-text",
                        "requirement text must not be empty",
                    ));
                }
                if reasoning.trim().is_empty() {
                    return Err(CommandError::new(
                        "missing-reasoning",
                        "requirement reasoning must not be empty",
                    ));
                }
                Ok(CommandRequest::RequirementsAdd {
                    root,
                    path,
                    text,
                    priority,
                    reasoning,
                    acceptance,
                    status,
                    document_type,
                    section_prefix,
                    table_ordinal,
                })
            }
        }
    }
}

impl QueryArgs {
    fn into_request(self) -> Result<CommandRequest, CommandError> {
        let Self {
            target_or_mode,
            target_id,
            root,
            direction,
            depth,
            limit,
            kind,
            document_type,
            query,
            path,
            owner,
            json,
        } = self;
        let _ = json;

        if target_or_mode != "terms" && (path.is_some() || owner.is_some()) {
            return Err(CommandError::new(
                "invalid-option",
                "--path and --owner are only valid for term list queries",
            ));
        }
        match target_or_mode.as_str() {
            "terms" | "term" => {
                if direction != Direction::Both
                    || depth != 2
                    || limit != 100
                    || kind.is_some()
                    || document_type.is_some()
                    || query.is_some()
                {
                    return Err(CommandError::new(
                        "invalid-option",
                        "term queries do not accept graph or specification filters",
                    ));
                }
                if target_or_mode == "term" {
                    Ok(CommandRequest::Term {
                        id: target_id.ok_or_else(|| {
                            CommandError::new(
                                "missing-target",
                                "query term requires a global term ID",
                            )
                        })?,
                        root,
                    })
                } else {
                    if target_id.is_some() {
                        return Err(CommandError::new(
                            "invalid-target",
                            "query terms accepts filters through --path and --owner",
                        ));
                    }
                    Ok(CommandRequest::Terms { root, path, owner })
                }
            }
            "documents" => {
                if target_id.is_some() {
                    return Err(CommandError::new(
                        "invalid-target",
                        "query documents accepts a document type through --type",
                    ));
                }
                if direction != Direction::Both || depth != 2 || limit != 100 || kind.is_some() {
                    return Err(CommandError::new(
                        "invalid-option",
                        "direction, depth, limit, and --kind are only valid for graph or document queries",
                    ));
                }
                Ok(CommandRequest::Documents {
                    document_type: document_type.ok_or_else(|| {
                        CommandError::new("missing-type", "query documents requires --type")
                    })?,
                    root,
                    query,
                })
            }
            "document" => {
                let document_id = target_id.ok_or_else(|| {
                    CommandError::new("missing-target", "query document requires a document ID")
                })?;
                if direction != Direction::Both || depth != 2 || limit != 100 {
                    return Err(CommandError::new(
                        "invalid-option",
                        "direction, depth, and limit are only valid for graph queries",
                    ));
                }
                if document_type.is_some() || query.is_some() {
                    return Err(CommandError::new(
                        "invalid-option",
                        "--type and --query are only valid for document list queries",
                    ));
                }
                Ok(CommandRequest::Document {
                    document_id,
                    root,
                    kind: kind.map(Into::into),
                })
            }
            "graph" => {
                if document_type.is_some() || query.is_some() {
                    return Err(CommandError::new(
                        "invalid-option",
                        "--type and --query are only valid for document list queries",
                    ));
                }
                Ok(CommandRequest::Graph {
                    target_id: target_id.ok_or_else(|| {
                        CommandError::new("missing-target", "query graph requires a graph ID")
                    })?,
                    root,
                    direction: direction.as_str().into(),
                    depth,
                    limit,
                })
            }
            graph_target => {
                if target_id.is_some() {
                    return Err(CommandError::new(
                        "invalid-target",
                        "graph queries accept one graph ID; use `query document <id>` for document queries",
                    ));
                }
                if kind.is_some() || document_type.is_some() {
                    return Err(CommandError::new(
                        "invalid-option",
                        "--kind is only valid for document queries and --type/--query are only valid for document list queries",
                    ));
                }
                Ok(CommandRequest::Graph {
                    target_id: graph_target.into(),
                    root,
                    direction: direction.as_str().into(),
                    depth,
                    limit,
                })
            }
        }
    }
}

impl WriteArgs {
    fn into_request(self) -> Result<CommandRequest, CommandError> {
        let request = match self.command {
            WriteCommand::Rule(args) => CommandRequest::WriteRule {
                root: args.root,
                request: args.request,
            },
            WriteCommand::Meta(args) => CommandRequest::WriteMeta {
                root: args.root,
                request: args.request,
            },
            WriteCommand::Document(args) => CommandRequest::WriteDocument {
                root: args.root,
                request: args.request,
            },
            WriteCommand::Requirement(args) => CommandRequest::WriteRequirement {
                root: args.root,
                request: args.request,
            },
            WriteCommand::Decision(args) => CommandRequest::WriteDecision {
                root: args.root,
                request: args.request,
            },
        };
        Ok(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    /// Given a graph query with CLI options
    /// When Clap parses and maps the arguments
    /// Then the core-facing request contains typed values
    #[test]
    fn ensure_cli_maps_graph_arguments_without_core_coupling() {
        // Arrange
        let args = [
            "m16t",
            "query",
            "ORD-PRD-001/REQ-001",
            "--direction",
            "upstream",
            "--depth",
            "-1",
            "--limit",
            "50",
            "--json",
        ];

        // Act
        let request = Cli::try_parse_from(args)
            .expect("parse CLI")
            .into_request()
            .expect("map request");

        // Assert
        assert_eq!(
            request,
            CommandRequest::Graph {
                target_id: "ORD-PRD-001/REQ-001".into(),
                root: PathBuf::from("."),
                direction: "upstream".into(),
                depth: -1,
                limit: 50,
            }
        );
    }

    /// Given a document query with a declaration kind
    /// When Clap parses and maps the arguments
    /// Then the document request keeps the typed declaration filter
    #[test]
    fn ensure_cli_maps_document_arguments_without_core_coupling() {
        // Arrange
        let args = [
            "m16t",
            "query",
            "document",
            "ORD-PRD-001",
            "--kind",
            "decision",
        ];

        // Act
        let request = Cli::try_parse_from(args)
            .expect("parse CLI")
            .into_request()
            .expect("map request");

        // Assert
        assert_eq!(
            request,
            CommandRequest::Document {
                document_id: "ORD-PRD-001".into(),
                root: PathBuf::from("."),
                kind: Some(DeclarationKind::Decision),
            }
        );
    }

    /// Given a document listing command with a type filter
    /// When Clap parses and maps the arguments
    /// Then the request preserves the requested document type
    #[test]
    fn ensure_cli_maps_document_listing_arguments_without_core_coupling() {
        // Arrange
        let args = ["m16t", "query", "documents", "--type", "prd"];

        // Act
        let request = Cli::try_parse_from(args)
            .expect("parse CLI")
            .into_request()
            .expect("map request");

        // Assert
        assert_eq!(
            request,
            CommandRequest::Documents {
                document_type: "prd".into(),
                root: PathBuf::from("."),
                query: None,
            }
        );
    }

    /// Given a document validation command with stdin input
    /// When Clap parses and maps the arguments
    /// Then the request preserves its document path and stdin mode
    #[test]
    fn ensure_cli_maps_validation_arguments_without_core_coupling() {
        // Arrange
        let args = [
            "m16t",
            "validate",
            "document",
            "docs/candidate.md",
            "--stdin",
            "--root",
            "workspace",
            "--json",
        ];

        // Act
        let request = Cli::try_parse_from(args)
            .expect("parse CLI")
            .into_request()
            .expect("map request");

        // Assert
        assert_eq!(
            request,
            CommandRequest::Validate {
                root: PathBuf::from("workspace"),
                path: Some(PathBuf::from("docs/candidate.md")),
                stdin: true,
            }
        );
    }

    /// Given a requirement add command with table fields
    /// When Clap parses and maps the arguments
    /// Then the core-facing request includes the explicit document scope
    #[test]
    fn ensure_cli_maps_requirement_add_arguments_without_core_coupling() {
        // Arrange
        let args = [
            "m16t",
            "requirements",
            "add",
            "docs/order.md",
            "--type",
            "prd",
            "--text",
            "Export orders",
            "--reasoning",
            "Admins need portability for audits",
            "--acceptance",
            "The export is downloadable",
        ];

        // Act
        let request = Cli::try_parse_from(args)
            .expect("parse CLI")
            .into_request()
            .expect("map request");

        // Assert
        assert_eq!(
            request,
            CommandRequest::RequirementsAdd {
                root: PathBuf::from("."),
                path: PathBuf::from("docs/order.md"),
                text: "Export orders".into(),
                priority: "should".into(),
                reasoning: "Admins need portability for audits".into(),
                acceptance: vec!["The export is downloadable".into()],
                status: "draft".into(),
                document_type: Some("prd".into()),
                section_prefix: None,
                table_ordinal: None,
            }
        );
    }
}
