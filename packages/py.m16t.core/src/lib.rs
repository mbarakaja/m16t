use m16t_engine::{
    build_workspace_index as build_workspace_index_core,
    build_workspace_index_from_documents as build_workspace_index_from_documents_core, normalize,
    parse_document, valid_code, valid_document_id, valid_term_id, WorkspaceDocumentInput,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::collections::HashMap;
use std::path::Path;

/// Parse a Markdown document using the shared Rust m16t core.
#[pyfunction]
fn parse_document_json(path: &str, text: &str) -> PyResult<String> {
    serde_json::to_string(&parse_document(path, text).document)
        .map_err(|error| PyValueError::new_err(error.to_string()))
}

/// Build a workspace index from path/text records using the shared Rust core.
#[pyfunction]
fn build_workspace_index_from_documents(
    documents: Vec<HashMap<String, String>>,
) -> PyResult<String> {
    let documents = documents
        .into_iter()
        .map(|mut document| {
            let path = document
                .remove("path")
                .ok_or_else(|| PyValueError::new_err("document input requires `path`"))?;
            let text = document
                .remove("text")
                .ok_or_else(|| PyValueError::new_err("document input requires `text`"))?;
            Ok(WorkspaceDocumentInput { path, text })
        })
        .collect::<PyResult<Vec<_>>>()?;
    let result =
        build_workspace_index_from_documents_core(&documents).map_err(PyValueError::new_err)?;
    serde_json::to_string(&result).map_err(|error| PyValueError::new_err(error.to_string()))
}

/// Build a workspace index by scanning a content root.
#[pyfunction]
fn build_workspace_index(content_root: &str, config_root: Option<&str>) -> PyResult<String> {
    let result = build_workspace_index_core(Path::new(content_root), config_root.map(Path::new))
        .map_err(PyValueError::new_err)?;
    serde_json::to_string(&result).map_err(|error| PyValueError::new_err(error.to_string()))
}

/// Normalize a traceability identifier using the shared Rust rules.
#[pyfunction]
fn normalize_identifier(value: &str) -> String {
    normalize(value)
}

/// Validate a requirement or decision code using the shared Rust rules.
#[pyfunction]
fn is_valid_code(requirement: bool, code: &str) -> bool {
    valid_code(requirement, code)
}

/// Validate a document identifier using the shared Rust rules.
#[pyfunction]
fn is_valid_document_id(value: &str) -> bool {
    valid_document_id(value)
}

/// Validate a global terminology identifier without normalizing it.
#[pyfunction]
fn is_valid_term_id(value: &str) -> bool {
    valid_term_id(value)
}

#[pymodule]
fn m16t_core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_document_json, m)?)?;
    m.add_function(wrap_pyfunction!(build_workspace_index_from_documents, m)?)?;
    m.add_function(wrap_pyfunction!(build_workspace_index, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_identifier, m)?)?;
    m.add_function(wrap_pyfunction!(is_valid_code, m)?)?;
    m.add_function(wrap_pyfunction!(is_valid_document_id, m)?)?;
    m.add_function(wrap_pyfunction!(is_valid_term_id, m)?)?;
    Ok(())
}
