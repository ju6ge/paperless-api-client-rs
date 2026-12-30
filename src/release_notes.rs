use crate::Client;
use anyhow::Result;
#[derive(Clone, Debug)]
pub struct ReleaseNotes {
    pub client: Client,
}

impl ReleaseNotes {
    #[doc(hidden)]
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    #[doc = "Perform a `GET` request to `/api/release_notes/`.\n\nGet release notes from GitHub for releases newer than `since`, up to and including `until` (default: the running version). Without `since`, only the `until` version's notes are returned.\n\n**Parameters:**\n\n- `since: Option<String>`\n- `until: Option<String>`\n\n```rust,no_run\nasync fn example_release_notes_retrieve() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::ReleaseNotes = client\n        .release_notes()\n        .retrieve(\n            Some(\"some-string\".to_string()),\n            Some(\"some-string\".to_string()),\n        )\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn retrieve<'a>(
        &'a self,
        since: Option<String>,
        until: Option<String>,
    ) -> Result<crate::types::ReleaseNotes, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "api/release_notes/"),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        let mut query_params = vec![];
        if let Some(p) = since {
            query_params.push(("since", p));
        }

        if let Some(p) = until {
            query_params.push(("until", p));
        }

        req = req.query(&query_params);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    format_serde_error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }
}
