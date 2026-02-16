use anyhow::{Context, Result};
use reqwest::blocking::Client;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use std::fs::File;
use std::path::Path;

use crate::types::{Drop, UploadResponse};

const API_BASE: &str = "https://api.droplr.com";

pub struct DroplrClient {
    http: Client,
    auth_header: String,
}

impl DroplrClient {
    pub fn new(auth_token: &str) -> Self {
        Self {
            http: Client::new(),
            auth_header: format!("Basic {auth_token}"),
        }
    }

    pub fn upload(&self, path: &Path, filename: &str) -> Result<UploadResponse> {
        let mime = mime_guess::from_path(path)
            .first_or_octet_stream()
            .to_string();

        let file = File::open(path)
            .with_context(|| format!("Failed to open '{}'", path.display()))?;
        let body = reqwest::blocking::Body::new(file);

        let encoded_name = urlencoding::encode(filename);
        let url = format!("{API_BASE}/files.json?filename={encoded_name}");

        let resp = self
            .http
            .post(&url)
            .header(AUTHORIZATION, &self.auth_header)
            .header(CONTENT_TYPE, &mime)
            .body(body)
            .send()
            .context("Upload request failed")?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().unwrap_or_default();
            anyhow::bail!("Upload failed (HTTP {status}): {text}");
        }

        resp.json::<UploadResponse>()
            .context("Failed to parse upload response")
    }

    pub fn list(
        &self,
        offset: u32,
        amount: u32,
        drop_type: &str,
    ) -> Result<Vec<Drop>> {
        let mut url = format!(
            "{API_BASE}/drops?offset={offset}&amount={amount}"
        );
        if !drop_type.eq_ignore_ascii_case("ALL") {
            url.push_str(&format!("&type={drop_type}"));
        }

        let resp = self
            .http
            .get(&url)
            .header(AUTHORIZATION, &self.auth_header)
            .send()
            .context("List request failed")?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().unwrap_or_default();
            anyhow::bail!("List failed (HTTP {status}): {text}");
        }

        resp.json::<Vec<Drop>>()
            .context("Failed to parse list response")
    }

    pub fn delete(&self, code: &str) -> Result<()> {
        let url = format!("{API_BASE}/drops/{code}");

        let resp = self
            .http
            .delete(&url)
            .header(AUTHORIZATION, &self.auth_header)
            .send()
            .context("Delete request failed")?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().unwrap_or_default();
            anyhow::bail!("Delete failed (HTTP {status}): {text}");
        }

        Ok(())
    }
}
