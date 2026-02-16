use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResponse {
    pub shortlink: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code, clippy::struct_field_names)]
pub struct Drop {
    pub code: String,
    #[serde(rename = "type")]
    pub drop_type: String,
    pub title: String,
    pub size: u64,
    pub shortlink: String,
    pub created_at: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_response_deserializes() {
        let json = r#"{"shortlink": "https://d.pr/abc123"}"#;
        let resp: UploadResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.shortlink, "https://d.pr/abc123");
    }

    #[test]
    fn drop_deserializes_camel_case() {
        let json = r#"{
            "code": "abc123",
            "type": "IMAGE",
            "title": "screenshot.png",
            "size": 1024,
            "shortlink": "https://d.pr/abc123",
            "createdAt": 1700000000
        }"#;
        let drop: Drop = serde_json::from_str(json).unwrap();
        assert_eq!(drop.code, "abc123");
        assert_eq!(drop.drop_type, "IMAGE");
        assert_eq!(drop.title, "screenshot.png");
        assert_eq!(drop.size, 1024);
        assert_eq!(drop.shortlink, "https://d.pr/abc123");
        assert_eq!(drop.created_at, 1_700_000_000);
    }

    #[test]
    fn drop_missing_required_field_fails() {
        let json = r#"{
            "code": "abc123",
            "type": "IMAGE",
            "title": "screenshot.png"
        }"#;
        let result = serde_json::from_str::<Drop>(json);
        assert!(result.is_err());
    }

    #[test]
    fn upload_response_missing_shortlink_fails() {
        let json = r#"{}"#;
        let result = serde_json::from_str::<UploadResponse>(json);
        assert!(result.is_err());
    }
}
