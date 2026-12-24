use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Safe,
    Moderate,
    Advanced,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub risk: RiskLevel,
    pub admin: bool,
    pub default_on: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CategoryReport {
    pub id: String,
    pub name: String,
    pub bytes_found: u64,
    pub bytes_freed: u64,
    pub files_found: u64,
    pub files_deleted: u64,
    pub skipped: u64,
    pub errors: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub categories: Vec<CategoryReport>,
    pub total_bytes: u64,
    pub total_files: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub categories: Vec<CategoryReport>,
    pub total_freed: u64,
    pub total_deleted: u64,
    pub total_skipped: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub phase: String, // "scan" | "clean"
    pub current: usize,
    pub total: usize,
    pub category_id: String,
    pub category_name: String,
    pub message: String,
}
