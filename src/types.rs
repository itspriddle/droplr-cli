use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResponse {
    pub shortlink: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct Drop {
    pub code: String,
    #[serde(rename = "type")]
    pub drop_type: String,
    pub title: String,
    pub size: u64,
    pub shortlink: String,
    pub created_at: u64,
}
