use crate::Client;
use anyhow::Result;
#[derive(Clone, Debug)]
pub struct OcrTemplates {
    pub client: Client,
}

impl OcrTemplates {
    #[doc(hidden)]
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    #[doc = "Perform a `GET` request to `/api/ocr_templates/`.\n\nCRUD for OCR templates with zone definitions.\n\n**Parameters:**\n\n- `ordering: Option<String>`: Which field to use when ordering the results.\n- `page: Option<i64>`: A page number within the paginated result set.\n- `page_size: Option<i64>`: Number of results to return per page.\n\n```rust,no_run\nuse futures_util::TryStreamExt;\nasync fn example_ocr_templates_list_stream() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let mut ocr_templates = client.ocr_templates();\n    let mut stream = ocr_templates.list_stream(Some(\"some-string\".to_string()), Some(4 as i64));\n    loop {\n        match stream.try_next().await {\n            Ok(Some(item)) => {\n                println!(\"{:?}\", item);\n            }\n            Ok(None) => {\n                break;\n            }\n            Err(err) => {\n                return Err(err.into());\n            }\n        }\n    }\n\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn list<'a>(
        &'a self,
        ordering: Option<String>,
        page: Option<i64>,
        page_size: Option<i64>,
    ) -> Result<crate::types::PaginatedOcrTemplateList, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "api/ocr_templates/"),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        let mut query_params = vec![];
        if let Some(p) = ordering {
            query_params.push(("ordering", p));
        }

        if let Some(p) = page {
            query_params.push(("page", format!("{p}")));
        }

        if let Some(p) = page_size {
            query_params.push(("page_size", format!("{p}")));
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

    #[doc = "Perform a `GET` request to `/api/ocr_templates/`.\n\nCRUD for OCR templates with zone definitions.\n\n**Parameters:**\n\n- `ordering: Option<String>`: Which field to use when ordering the results.\n- `page: Option<i64>`: A page number within the paginated result set.\n- `page_size: Option<i64>`: Number of results to return per page.\n\n```rust,no_run\nuse futures_util::TryStreamExt;\nasync fn example_ocr_templates_list_stream() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let mut ocr_templates = client.ocr_templates();\n    let mut stream = ocr_templates.list_stream(Some(\"some-string\".to_string()), Some(4 as i64));\n    loop {\n        match stream.try_next().await {\n            Ok(Some(item)) => {\n                println!(\"{:?}\", item);\n            }\n            Ok(None) => {\n                break;\n            }\n            Err(err) => {\n                return Err(err.into());\n            }\n        }\n    }\n\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[cfg(not(feature = "js"))]
    #[allow(non_snake_case)]
    pub fn list_stream<'a>(
        &'a self,
        ordering: Option<String>,
        page_size: Option<i64>,
    ) -> impl futures::Stream<Item = Result<crate::types::OcrTemplate, crate::types::error::Error>>
           + Unpin
           + '_ {
        use crate::types::paginate::Pagination;
        use futures::{StreamExt, TryFutureExt, TryStreamExt};
        self.list(ordering, None, page_size)
            .map_ok(move |result| {
                let items = futures::stream::iter(result.items().into_iter().map(Ok));
                let next_pages = futures::stream::try_unfold(
                    (None, result),
                    move |(prev_page_token, new_result)| async move {
                        if new_result.has_more_pages()
                            && !new_result.items().is_empty()
                            && prev_page_token != new_result.next_page_token()
                        {
                            async {
                                let mut req = self.client.client.request(
                                    http::Method::GET,
                                    format!("{}/{}", self.client.base_url, "api/ocr_templates/"),
                                );
                                req = req.header(
                                    "Authorization",
                                    format!("Token {}", &self.client.token),
                                );
                                let mut request = req.build()?;
                                request = new_result.next_page(request)?;
                                let resp = self.client.client.execute(request).await?;
                                let status = resp.status();
                                if status.is_success() {
                                    let text = resp.text().await.unwrap_or_default();
                                    serde_json::from_str(&text).map_err(|err| {
                                        crate::types::error::Error::from_serde_error(
                                            format_serde_error::SerdeError::new(
                                                text.to_string(),
                                                err,
                                            ),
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
                            .map_ok(|result: crate::types::PaginatedOcrTemplateList| {
                                Some((
                                    futures::stream::iter(result.items().into_iter().map(Ok)),
                                    (new_result.next_page_token(), result),
                                ))
                            })
                            .await
                        } else {
                            Ok(None)
                        }
                    },
                )
                .try_flatten();
                items.chain(next_pages)
            })
            .try_flatten_stream()
            .boxed()
    }

    #[doc = "Perform a `POST` request to `/api/ocr_templates/`.\n\nCRUD for OCR templates with zone definitions.\n\n```rust,no_run\nasync fn example_ocr_templates_create() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::OcrTemplate = client\n        .ocr_templates()\n        .create(&paperless_api_client::types::OcrTemplateRequest {\n            name: \"some-string\".to_string(),\n            match_: Some(\"some-string\".to_string()),\n            matching_algorithm: Some(\n                paperless_api_client::types::WorkflowTriggerMatchingAlgorithmEnum::ExactMatch,\n            ),\n            is_insensitive: Some(true),\n            source_width: 4 as i64,\n            source_height: 4 as i64,\n            sample_document: Some(4 as i64),\n            enabled: Some(true),\n            combine_formats: Some(std::collections::HashMap::from([(\n                \"some-key\".to_string(),\n                \"some-string\".to_string(),\n            )])),\n            zones: Some(vec![paperless_api_client::types::OcrTemplateZoneRequest {\n                name: \"some-string\".to_string(),\n                target: Some(paperless_api_client::types::TargetEnum::Asn),\n                custom_field: Some(4 as i64),\n                page: Some(4 as i64),\n                x: 4 as i64,\n                y: 4 as i64,\n                width: 4 as i64,\n                height: 4 as i64,\n                ocr_language: Some(\"some-string\".to_string()),\n                transform: Some(paperless_api_client::types::TransformEnum::Numeric),\n                date_format: Some(\"some-string\".to_string()),\n                order: Some(4 as i64),\n                zone_source_width: Some(4 as i64),\n                zone_source_height: Some(4 as i64),\n                validation_regex: Some(\"some-string\".to_string()),\n            }]),\n            owner: Some(4 as i64),\n            set_permissions: Some(paperless_api_client::types::SetPermissionsRequest {\n                view: Some(paperless_api_client::types::PermissionSetRequest {\n                    users: Some(vec![4 as i64]),\n                    groups: Some(vec![4 as i64]),\n                }),\n                change: Some(paperless_api_client::types::PermissionSetRequest {\n                    users: Some(vec![4 as i64]),\n                    groups: Some(vec![4 as i64]),\n                }),\n            }),\n        })\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn create<'a>(
        &'a self,
        body: &crate::types::OcrTemplateRequest,
    ) -> Result<crate::types::OcrTemplate, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::POST,
            format!("{}/{}", self.client.base_url, "api/ocr_templates/"),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        req = req.json(body);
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

    #[doc = "Perform a `GET` request to `/api/ocr_templates/{id}/`.\n\nCRUD for OCR templates with zone definitions.\n\n**Parameters:**\n\n- `id: i64`: A unique integer value identifying this OCR template. (required)\n\n```rust,no_run\nasync fn example_ocr_templates_retrieve() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::OcrTemplate = client.ocr_templates().retrieve(4 as i64).await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn retrieve<'a>(
        &'a self,
        id: i64,
    ) -> Result<crate::types::OcrTemplate, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!(
                "{}/{}",
                self.client.base_url,
                "api/ocr_templates/{id}/".replace("{id}", &format!("{id}"))
            ),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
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

    #[doc = "Perform a `PUT` request to `/api/ocr_templates/{id}/`.\n\nCRUD for OCR templates with zone definitions.\n\n**Parameters:**\n\n- `id: i64`: A unique integer value identifying this OCR template. (required)\n\n```rust,no_run\nasync fn example_ocr_templates_update() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::OcrTemplate = client\n        .ocr_templates()\n        .update(\n            4 as i64,\n            &paperless_api_client::types::OcrTemplateRequest {\n                name: \"some-string\".to_string(),\n                match_: Some(\"some-string\".to_string()),\n                matching_algorithm: Some(\n                    paperless_api_client::types::WorkflowTriggerMatchingAlgorithmEnum::ExactMatch,\n                ),\n                is_insensitive: Some(true),\n                source_width: 4 as i64,\n                source_height: 4 as i64,\n                sample_document: Some(4 as i64),\n                enabled: Some(true),\n                combine_formats: Some(std::collections::HashMap::from([(\n                    \"some-key\".to_string(),\n                    \"some-string\".to_string(),\n                )])),\n                zones: Some(vec![paperless_api_client::types::OcrTemplateZoneRequest {\n                    name: \"some-string\".to_string(),\n                    target: Some(paperless_api_client::types::TargetEnum::Asn),\n                    custom_field: Some(4 as i64),\n                    page: Some(4 as i64),\n                    x: 4 as i64,\n                    y: 4 as i64,\n                    width: 4 as i64,\n                    height: 4 as i64,\n                    ocr_language: Some(\"some-string\".to_string()),\n                    transform: Some(paperless_api_client::types::TransformEnum::Numeric),\n                    date_format: Some(\"some-string\".to_string()),\n                    order: Some(4 as i64),\n                    zone_source_width: Some(4 as i64),\n                    zone_source_height: Some(4 as i64),\n                    validation_regex: Some(\"some-string\".to_string()),\n                }]),\n                owner: Some(4 as i64),\n                set_permissions: Some(paperless_api_client::types::SetPermissionsRequest {\n                    view: Some(paperless_api_client::types::PermissionSetRequest {\n                        users: Some(vec![4 as i64]),\n                        groups: Some(vec![4 as i64]),\n                    }),\n                    change: Some(paperless_api_client::types::PermissionSetRequest {\n                        users: Some(vec![4 as i64]),\n                        groups: Some(vec![4 as i64]),\n                    }),\n                }),\n            },\n        )\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn update<'a>(
        &'a self,
        id: i64,
        body: &crate::types::OcrTemplateRequest,
    ) -> Result<crate::types::OcrTemplate, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::PUT,
            format!(
                "{}/{}",
                self.client.base_url,
                "api/ocr_templates/{id}/".replace("{id}", &format!("{id}"))
            ),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        req = req.json(body);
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

    #[doc = "Perform a `DELETE` request to `/api/ocr_templates/{id}/`.\n\nCRUD for OCR templates with zone definitions.\n\n**Parameters:**\n\n- `id: i64`: A unique integer value identifying this OCR template. (required)\n\n```rust,no_run\nasync fn example_ocr_templates_destroy() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    client.ocr_templates().destroy(4 as i64).await?;\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn destroy<'a>(&'a self, id: i64) -> Result<(), crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::DELETE,
            format!(
                "{}/{}",
                self.client.base_url,
                "api/ocr_templates/{id}/".replace("{id}", &format!("{id}"))
            ),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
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

    #[doc = "Perform a `PATCH` request to `/api/ocr_templates/{id}/`.\n\nCRUD for OCR templates with zone definitions.\n\n**Parameters:**\n\n- `id: i64`: A unique integer value identifying this OCR template. (required)\n\n```rust,no_run\nasync fn example_ocr_templates_partial_update() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::OcrTemplate = client\n        .ocr_templates()\n        .partial_update(\n            4 as i64,\n            &paperless_api_client::types::PatchedOcrTemplateRequest {\n                name: Some(\"some-string\".to_string()),\n                match_: Some(\"some-string\".to_string()),\n                matching_algorithm: Some(\n                    paperless_api_client::types::WorkflowTriggerMatchingAlgorithmEnum::ExactMatch,\n                ),\n                is_insensitive: Some(true),\n                source_width: Some(4 as i64),\n                source_height: Some(4 as i64),\n                sample_document: Some(4 as i64),\n                enabled: Some(true),\n                combine_formats: Some(std::collections::HashMap::from([(\n                    \"some-key\".to_string(),\n                    \"some-string\".to_string(),\n                )])),\n                zones: Some(vec![paperless_api_client::types::OcrTemplateZoneRequest {\n                    name: \"some-string\".to_string(),\n                    target: Some(paperless_api_client::types::TargetEnum::Asn),\n                    custom_field: Some(4 as i64),\n                    page: Some(4 as i64),\n                    x: 4 as i64,\n                    y: 4 as i64,\n                    width: 4 as i64,\n                    height: 4 as i64,\n                    ocr_language: Some(\"some-string\".to_string()),\n                    transform: Some(paperless_api_client::types::TransformEnum::Numeric),\n                    date_format: Some(\"some-string\".to_string()),\n                    order: Some(4 as i64),\n                    zone_source_width: Some(4 as i64),\n                    zone_source_height: Some(4 as i64),\n                    validation_regex: Some(\"some-string\".to_string()),\n                }]),\n                owner: Some(4 as i64),\n                set_permissions: Some(paperless_api_client::types::SetPermissionsRequest {\n                    view: Some(paperless_api_client::types::PermissionSetRequest {\n                        users: Some(vec![4 as i64]),\n                        groups: Some(vec![4 as i64]),\n                    }),\n                    change: Some(paperless_api_client::types::PermissionSetRequest {\n                        users: Some(vec![4 as i64]),\n                        groups: Some(vec![4 as i64]),\n                    }),\n                }),\n            },\n        )\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn partial_update<'a>(
        &'a self,
        id: i64,
        body: &crate::types::PatchedOcrTemplateRequest,
    ) -> Result<crate::types::OcrTemplate, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::PATCH,
            format!(
                "{}/{}",
                self.client.base_url,
                "api/ocr_templates/{id}/".replace("{id}", &format!("{id}"))
            ),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        req = req.json(body);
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

    #[doc = "Perform a `GET` request to `/api/ocr_templates/document-page-image/{doc_id}/{page}/`.\n\nRender a page for the template editor's zone overlay. The page in the URL is\n1-based, like a zone's page.\n\n**Parameters:**\n\n- `doc_id: i64` (required)\n- `page: i64`: 1-based page number (required)\n\n```rust,no_run\nasync fn example_ocr_templates_document_page_image_retrieve() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: bytes::Bytes = client\n        .ocr_templates()\n        .document_page_image_retrieve(4 as i64, 4 as i64)\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn document_page_image_retrieve<'a>(
        &'a self,
        doc_id: i64,
        page: i64,
    ) -> Result<bytes::Bytes, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!(
                "{}/{}",
                self.client.base_url,
                "api/ocr_templates/document-page-image/{doc_id}/{page}/"
                    .replace("{doc_id}", &format!("{doc_id}"))
                    .replace("{page}", &format!("{page}"))
            ),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let bytes = resp.bytes().await?;
            Ok(bytes)
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "Perform a `POST` request to `/api/ocr_templates/test-zone/`.\n\nExtract an ad-hoc zone without changing the document.\n\n```rust,no_run\nasync fn example_ocr_templates_test_zone_create() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::OcrTemplateTestResult = client\n        .ocr_templates()\n        .test_zone_create(&paperless_api_client::types::OcrTemplateTestRequest {\n            document: 4 as i64,\n            zone: paperless_api_client::types::OcrTemplateZoneTestRequest {\n                name: Some(\"some-string\".to_string()),\n                x: Some(4 as i64),\n                y: Some(4 as i64),\n                width: 4 as i64,\n                height: 4 as i64,\n                page: Some(4 as i64),\n                ocr_language: Some(\"some-string\".to_string()),\n                transform: Some(paperless_api_client::types::TransformEnum::Numeric),\n                date_format: Some(\"some-string\".to_string()),\n                validation_regex: Some(\"some-string\".to_string()),\n                zone_source_width: Some(4 as i64),\n                zone_source_height: Some(4 as i64),\n            },\n        })\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn test_zone_create<'a>(
        &'a self,
        body: &crate::types::OcrTemplateTestRequest,
    ) -> Result<crate::types::OcrTemplateTestResult, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::POST,
            format!(
                "{}/{}",
                self.client.base_url, "api/ocr_templates/test-zone/"
            ),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        req = req.json(body);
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
