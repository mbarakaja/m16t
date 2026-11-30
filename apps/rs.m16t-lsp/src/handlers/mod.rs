//! LSP request and notification handlers.
//!
//! A handler is the function responsible for responding to one LSP request or
//! notification, such as `hover`, `didOpen`, or `executeCommand`. These modules
//! group handlers by protocol responsibility: commands, documents, editing,
//! lifecycle, and navigation. They are not special Rust handle types. The
//! [`crate::lsp`] adapter delegates each trait method here.

pub(crate) mod commands;
pub(crate) mod documents;
pub(crate) mod editing;
pub(crate) mod lifecycle;
pub(crate) mod navigation;
