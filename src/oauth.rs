use crate::Client;
use anyhow::Result;
#[derive(Clone, Debug)]
pub struct Oauth {
    pub client: Client,
}

impl Oauth {
    #[doc(hidden)]
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    #[doc = "Perform a `GET` request to `/api/oauth/callback/`.\n\nCallback view for OAuth2 authentication. Redirects back to the frontend, with the outcome in the query string\n\n**Parameters:**\n\n- `code: &'astr`: Authorization code returned by the OAuth provider (required)\n- `scope: Option<String>`: Granted scopes, sent by Gmail but not by Outlook\n- `state: &'astr`: State value, must match the one stored in the session (required)\n\n```rust,no_run\nasync fn example_oauth_callback_retrieve() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    client\n        .oauth()\n        .callback_retrieve(\n            \"some-string\",\n            Some(\"some-string\".to_string()),\n            \"some-string\",\n        )\n        .await?;\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn callback_retrieve<'a>(
        &'a self,
        code: &'a str,
        scope: Option<String>,
        state: &'a str,
    ) -> Result<(), crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "api/oauth/callback/"),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        let mut query_params = vec![
            ("code", code.to_string()),
            ("state", state.to_string()),
        ];
        if let Some(p) = scope {
            query_params.push(("scope", p));
        }

        req = req.query(&query_params);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            Ok(())
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }
}
