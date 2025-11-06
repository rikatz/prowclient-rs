//! API response types for Prow <URL>/prowjobs.js
//! These types are internal implementation details for deserializing
//! ProwJob spec.
//! Gemini was used to generate the structures, and cleaned unnecessary fields
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Items {
    pub items: Vec<ProwJob>,
}

#[derive(Deserialize, Debug)]
pub struct ProwJob {
    pub spec: Spec,
    pub status: Status,
}

/// Defines the configuration and source of the job.
#[derive(Deserialize, Debug)]
pub struct Spec {
    #[serde(rename = "type")]
    pub job_type: String, // Use job_type to avoid reserved keyword
    pub job: String,
    #[serde(default)]
    pub refs: Option<Refs>, // Refs are the PRs that created this job
}

/// Defines the repository and pull request references for the job.
#[derive(Deserialize, Debug)]
pub struct Refs {
    pub org: String,
    pub repo: String,
    #[serde(default)]
    pub repo_link: Option<String>,
    #[serde(default)]
    pub base_ref: Option<String>,
    #[serde(default)]
    pub base_sha: Option<String>,
    #[serde(default)]
    pub base_link: Option<String>,
    #[serde(default)]
    pub pulls: Option<Vec<Pull>>,
}

/// Defines a specific Pull Request associated with the job.
#[derive(Deserialize, Debug)]
pub struct Pull {
    pub number: i32,
    pub author: String,
    pub sha: String,
    pub title: String,
    pub head_ref: String,
    pub link: String,
}

/// Defines the current state and results of the job.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub start_time: String,
    #[serde(default)]
    pub pending_time: Option<String>,
    #[serde(default)]
    pub completion_time: Option<String>,
    pub state: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(rename = "build_id", default)]
    pub build_id: Option<String>,
}
