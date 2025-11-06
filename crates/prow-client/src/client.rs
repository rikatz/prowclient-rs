use crate::errors::*;
use crate::types::*;
use reqwest::Client;

use std::fmt::Debug;
use std::time::Duration;

const OMIT: &str = "annotations,labels,decoration_config,pod_spec,apiVersion,metadata,kind";
const DATA: &str = "prowjobs.js";

pub struct ProwClient {
    client: Client,
    full_url: String,
    config: ClientConfig,
}

pub struct ClientConfig {
    pub username: String,
    pub organization: String,
    pub repository: String,
}

impl ProwClient {
    pub fn new(client: Client, server_url: String, config: ClientConfig) -> Self {
        let full_url = format!("{server_url}/{DATA}");
        //let mut prowjobs: vec![ProwJob] = <>;
        Self {
            client,
            full_url,
            config,
        }
    }

    fn filter_pipelines(&self, job: ProwJob) -> Option<ProwJob> {
        match &job.spec.refs {
            Some(val) => {
                // if any filter is established and we don't have the right value, early return
                if (self.config.organization != "" && val.org != self.config.organization)
                    || (self.config.repository != "" && val.repo != self.config.repository)
                {
                    return None;
                }

                // No user filter? just return
                if self.config.username == "" {
                    return Some(job);
                }

                match &val.pulls {
                    Some(pulls) => {
                        for pull in pulls {
                            if pull.author == self.config.username {
                                return Some(job);
                            }
                        }
                        return None;
                    }
                    None => {
                        return None;
                    }
                }
            }
            None => {
                return None;
            }
        }
    }

    /// Retries a request operation with exponential backoff.
    /// Copied from pipedash plugin implementation
    async fn retry_request<F, Fut, T>(&self, operation: F) -> PluginResult<T>
    where
        F: Fn() -> Fut,
        Fut: std::future::Future<Output = PluginResult<T>>,
    {
        let max_retries = 1; // FIX FOR A PROPER VALUE!
        let mut delay = Duration::from_millis(100);
        let mut last_error = None;

        for attempt in 0..max_retries {
            match operation().await {
                Ok(result) => return Ok(result),
                Err(e) if attempt < max_retries - 1 => match &e {
                    PluginError::NetworkError(_) | PluginError::ApiError(_) => {
                        last_error = Some(e);
                        tokio::time::sleep(delay).await;
                        delay *= 2;
                        continue;
                    }
                    _ => return Err(e),
                },
                Err(e) => {
                    last_error = Some(e);
                }
            }
        }

        Err(last_error
            .unwrap_or_else(|| PluginError::NetworkError("Max retries exceeded".to_string())))
    }

    /// Fetches all pipelines for a given Prow instance
    async fn fetch_pipelines(&self) -> PluginResult<Vec<ProwJob>> {
        self.retry_request(|| async {
            let wrapper: Items = self
                .client
                .get(&self.full_url)
                .query(&[("omit", OMIT)])
                .send()
                .await
                .map_err(|e| {
                    PluginError::ApiError(format!(
                        "Failed to fetch pipelines for {}: {}",
                        &self.full_url, e
                    ))
                })?
                .json()
                .await
                .map_err(|e| {
                    PluginError::ApiError(format!(
                        "Failed to parse pipelines for {}: {}",
                        &self.full_url, e
                    ))
                })?;

            let pipelines: Vec<ProwJob> = wrapper.items;

            Ok(pipelines
                .into_iter()
                .filter_map(|job| self.filter_pipelines(job))
                .collect())
        })
        .await
    }

    pub async fn get_filtered_pipelines(&self) {
        let jobs = self.fetch_pipelines().await;
        match jobs {
            Ok(data) => data.into_iter().for_each(|r| {
                println!("{:#?}", r);
            }),
            Err(e) => {
                eprintln!("Error fetching pipelines: {:?}", e);
                ()
            }
        }
    }
}
