use crate::Client;
use anyhow::Result;
#[derive(Clone, Debug)]
pub struct Tasks {
    pub client: Client,
}

impl Tasks {
    #[doc(hidden)]
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    #[doc = "Perform a `GET` request to `/api/tasks/`.\n\n**Parameters:**\n\n- `acknowledged: Option<bool>`: Acknowledged\n- `date_created_after: Option<chrono::DateTime<chrono::Utc>>`: Created After\n- `date_created_before: Option<chrono::DateTime<chrono::Utc>>`: Created Before\n- `is_complete: Option<bool>`: Is Complete\n- `name: Option<String>`: Name\n- `ordering: Option<String>`: Which field to use when ordering the results.\n- `owner: Option<i64>`\n- `page: Option<i64>`: A page number within the paginated result set.\n- `page_size: Option<i64>`: Number of results to return per page.\n- `result: Option<String>`: Result\n- `status: Option<Vec<crate::types::ListStatus>>`: Status\n\n* `pending` - Pending\n* `started` - Started\n* `success` - Success\n* `failure` - Failure\n* `revoked` - Revoked\n- `task_id: Option<String>`: Filter tasks by Celery UUID\n- `task_type: Option<Vec<crate::types::TaskType>>`: Task Type\n\n* `consume_file` - Consume File\n* `train_classifier` - Train Classifier\n* `sanity_check` - Sanity Check\n* `index_optimize` - Index Optimize\n* `mail_fetch` - Mail Fetch\n* `llm_index` - LLM Index\n* `empty_trash` - Empty Trash\n* `check_workflows` - Check Workflows\n* `bulk_update` - Bulk Update\n* `reprocess_document` - Reprocess Document\n* `build_share_link` - Build Share Link\n* `bulk_delete` - Bulk Delete\n* `apply_ai_suggestions` - Apply AI Suggestions\n- `trigger_source: Option<Vec<crate::types::TriggerSource>>`: Trigger Source\n\n* `scheduled` - Scheduled\n* `web_ui` - Web UI\n* `api_upload` - API Upload\n* `folder_consume` - Folder Consume\n* `email_consume` - Email Consume\n* `system` - System\n* `manual` - Manual\n\n```rust,no_run\nuse futures_util::TryStreamExt;\nasync fn example_tasks_list_stream() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let mut tasks = client.tasks();\n    let mut stream = tasks.list_stream(\n        Some(true),\n        Some(chrono::Utc::now()),\n        Some(chrono::Utc::now()),\n        Some(true),\n        Some(\"some-string\".to_string()),\n        Some(\"some-string\".to_string()),\n        Some(4 as i64),\n        Some(4 as i64),\n        Some(\"some-string\".to_string()),\n        Some(vec![paperless_api_client::types::ListStatus::Started]),\n        Some(\"some-string\".to_string()),\n        Some(vec![paperless_api_client::types::ListTaskType::LlmIndex]),\n        Some(vec![paperless_api_client::types::ListTriggerSource::Scheduled]),\n    );\n    loop {\n        match stream.try_next().await {\n            Ok(Some(item)) => {\n                println!(\"{:?}\", item);\n            }\n            Ok(None) => {\n                break;\n            }\n            Err(err) => {\n                return Err(err.into());\n            }\n        }\n    }\n\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn list<'a>(
        &'a self,
        acknowledged: Option<bool>,
        date_created_after: Option<chrono::DateTime<chrono::Utc>>,
        date_created_before: Option<chrono::DateTime<chrono::Utc>>,
        is_complete: Option<bool>,
        name: Option<String>,
        ordering: Option<String>,
        owner: Option<i64>,
        page: Option<i64>,
        page_size: Option<i64>,
        result: Option<String>,
        status: Option<Vec<crate::types::ListStatus>>,
        task_id: Option<String>,
        task_type: Option<Vec<crate::types::ListTaskType>>,
        trigger_source: Option<Vec<crate::types::ListTriggerSource>>,
    ) -> Result<crate::types::PaginatedTaskSerializer0List, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "api/tasks/"),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        let mut query_params = vec![];
        if let Some(p) = acknowledged {
            query_params.push(("acknowledged", format!("{p}")));
        }

        if let Some(p) = date_created_after {
            query_params.push(("date_created_after", format!("{p}")));
        }

        if let Some(p) = date_created_before {
            query_params.push(("date_created_before", format!("{p}")));
        }

        if let Some(p) = is_complete {
            query_params.push(("is_complete", format!("{p}")));
        }

        if let Some(p) = name {
            query_params.push(("name", p));
        }

        if let Some(p) = ordering {
            query_params.push(("ordering", p));
        }

        if let Some(p) = owner {
            query_params.push(("owner", format!("{p}")));
        }

        if let Some(p) = page {
            query_params.push(("page", format!("{p}")));
        }

        if let Some(p) = page_size {
            query_params.push(("page_size", format!("{p}")));
        }

        if let Some(p) = result {
            query_params.push(("result", p));
        }

        if let Some(p) = status {
            query_params.push(("status", itertools::join(p, ",")));
        }

        if let Some(p) = task_id {
            query_params.push(("task_id", p));
        }

        if let Some(p) = task_type {
            query_params.push(("task_type", itertools::join(p, ",")));
        }

        if let Some(p) = trigger_source {
            query_params.push(("trigger_source", itertools::join(p, ",")));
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

    #[doc = "Perform a `GET` request to `/api/tasks/`.\n\n**Parameters:**\n\n- `acknowledged: Option<bool>`: Acknowledged\n- `date_created_after: Option<chrono::DateTime<chrono::Utc>>`: Created After\n- `date_created_before: Option<chrono::DateTime<chrono::Utc>>`: Created Before\n- `is_complete: Option<bool>`: Is Complete\n- `name: Option<String>`: Name\n- `ordering: Option<String>`: Which field to use when ordering the results.\n- `owner: Option<i64>`\n- `page: Option<i64>`: A page number within the paginated result set.\n- `page_size: Option<i64>`: Number of results to return per page.\n- `result: Option<String>`: Result\n- `status: Option<Vec<crate::types::ListStatus>>`: Status\n\n* `pending` - Pending\n* `started` - Started\n* `success` - Success\n* `failure` - Failure\n* `revoked` - Revoked\n- `task_id: Option<String>`: Filter tasks by Celery UUID\n- `task_type: Option<Vec<crate::types::TaskType>>`: Task Type\n\n* `consume_file` - Consume File\n* `train_classifier` - Train Classifier\n* `sanity_check` - Sanity Check\n* `index_optimize` - Index Optimize\n* `mail_fetch` - Mail Fetch\n* `llm_index` - LLM Index\n* `empty_trash` - Empty Trash\n* `check_workflows` - Check Workflows\n* `bulk_update` - Bulk Update\n* `reprocess_document` - Reprocess Document\n* `build_share_link` - Build Share Link\n* `bulk_delete` - Bulk Delete\n* `apply_ai_suggestions` - Apply AI Suggestions\n- `trigger_source: Option<Vec<crate::types::TriggerSource>>`: Trigger Source\n\n* `scheduled` - Scheduled\n* `web_ui` - Web UI\n* `api_upload` - API Upload\n* `folder_consume` - Folder Consume\n* `email_consume` - Email Consume\n* `system` - System\n* `manual` - Manual\n\n```rust,no_run\nuse futures_util::TryStreamExt;\nasync fn example_tasks_list_stream() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let mut tasks = client.tasks();\n    let mut stream = tasks.list_stream(\n        Some(true),\n        Some(chrono::Utc::now()),\n        Some(chrono::Utc::now()),\n        Some(true),\n        Some(\"some-string\".to_string()),\n        Some(\"some-string\".to_string()),\n        Some(4 as i64),\n        Some(4 as i64),\n        Some(\"some-string\".to_string()),\n        Some(vec![paperless_api_client::types::ListStatus::Started]),\n        Some(\"some-string\".to_string()),\n        Some(vec![paperless_api_client::types::ListTaskType::LlmIndex]),\n        Some(vec![paperless_api_client::types::ListTriggerSource::Scheduled]),\n    );\n    loop {\n        match stream.try_next().await {\n            Ok(Some(item)) => {\n                println!(\"{:?}\", item);\n            }\n            Ok(None) => {\n                break;\n            }\n            Err(err) => {\n                return Err(err.into());\n            }\n        }\n    }\n\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[cfg(not(feature = "js"))]
    #[allow(non_snake_case)]
    pub fn list_stream<'a>(
        &'a self,
        acknowledged: Option<bool>,
        date_created_after: Option<chrono::DateTime<chrono::Utc>>,
        date_created_before: Option<chrono::DateTime<chrono::Utc>>,
        is_complete: Option<bool>,
        name: Option<String>,
        ordering: Option<String>,
        owner: Option<i64>,
        page_size: Option<i64>,
        result: Option<String>,
        status: Option<Vec<crate::types::ListStatus>>,
        task_id: Option<String>,
        task_type: Option<Vec<crate::types::ListTaskType>>,
        trigger_source: Option<Vec<crate::types::ListTriggerSource>>,
    ) -> impl futures::Stream<Item = Result<crate::types::TaskSerializer0, crate::types::error::Error>>
           + Unpin
           + '_ {
        use crate::types::paginate::Pagination;
        use futures::{StreamExt, TryFutureExt, TryStreamExt};
        self.list(
            acknowledged,
            date_created_after,
            date_created_before,
            is_complete,
            name,
            ordering,
            owner,
            None,
            page_size,
            result,
            status,
            task_id,
            task_type,
            trigger_source,
        )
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
                                format!("{}/{}", self.client.base_url, "api/tasks/"),
                            );
                            req = req
                                .header("Authorization", format!("Token {}", &self.client.token));
                            let mut request = req.build()?;
                            request = new_result.next_page(request)?;
                            let resp = self.client.client.execute(request).await?;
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
                        .map_ok(|result: crate::types::PaginatedTaskSerializer0List| {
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

    #[doc = "Perform a `GET` request to `/api/tasks/{id}/`.\n\n**Parameters:**\n\n- `id: i64`: A unique integer value identifying this Task. (required)\n\n```rust,no_run\nasync fn example_tasks_retrieve() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::TaskSerializer0 = client.tasks().retrieve(4 as i64).await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn retrieve<'a>(
        &'a self,
        id: i64,
    ) -> Result<crate::types::TaskSerializer0, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!(
                "{}/{}",
                self.client.base_url,
                "api/tasks/{id}/".replace("{id}", &format!("{id}"))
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

    #[doc = "Perform a `POST` request to `/api/tasks/acknowledge/`.\n\nAcknowledge a list of tasks, or all visible unacknowledged tasks\n\n```rust,no_run\nasync fn example_tasks_acknowledge() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::AcknowledgeTasks = client\n        .tasks()\n        .acknowledge(&paperless_api_client::types::AcknowledgeTasksViewRequest {\n            tasks: Some(vec![4 as i64]),\n            all: true,\n        })\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn acknowledge<'a>(
        &'a self,
        body: &crate::types::AcknowledgeTasksViewRequest,
    ) -> Result<crate::types::AcknowledgeTasks, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::POST,
            format!("{}/{}", self.client.base_url, "api/tasks/acknowledge/"),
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

    #[doc = "Perform a `GET` request to `/api/tasks/active/`.\n\nCurrently pending and running tasks (capped at 50).\n\n**Parameters:**\n\n- `acknowledged: Option<bool>`: Acknowledged\n- `date_created_after: Option<chrono::DateTime<chrono::Utc>>`: Created After\n- `date_created_before: Option<chrono::DateTime<chrono::Utc>>`: Created Before\n- `is_complete: Option<bool>`: Is Complete\n- `name: Option<String>`: Name\n- `ordering: Option<String>`: Which field to use when ordering the results.\n- `owner: Option<i64>`\n- `result: Option<String>`: Result\n- `status: Option<Vec<crate::types::ActiveListStatus>>`: Status\n\n* `pending` - Pending\n* `started` - Started\n* `success` - Success\n* `failure` - Failure\n* `revoked` - Revoked\n- `task_type: Option<Vec<crate::types::ActiveListTaskType>>`: Task Type\n\n* `consume_file` - Consume File\n* `train_classifier` - Train Classifier\n* `sanity_check` - Sanity Check\n* `index_optimize` - Index Optimize\n* `mail_fetch` - Mail Fetch\n* `llm_index` - LLM Index\n* `empty_trash` - Empty Trash\n* `check_workflows` - Check Workflows\n* `bulk_update` - Bulk Update\n* `reprocess_document` - Reprocess Document\n* `build_share_link` - Build Share Link\n* `bulk_delete` - Bulk Delete\n* `apply_ai_suggestions` - Apply AI Suggestions\n- `trigger_source: Option<Vec<crate::types::ActiveListTriggerSource>>`: Trigger Source\n\n* `scheduled` - Scheduled\n* `web_ui` - Web UI\n* `api_upload` - API Upload\n* `folder_consume` - Folder Consume\n* `email_consume` - Email Consume\n* `system` - System\n* `manual` - Manual\n\n```rust,no_run\nasync fn example_tasks_active_list() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: Vec<paperless_api_client::types::TaskSerializer0> = client\n        .tasks()\n        .active_list(\n            Some(true),\n            Some(chrono::Utc::now()),\n            Some(chrono::Utc::now()),\n            Some(true),\n            Some(\"some-string\".to_string()),\n            Some(\"some-string\".to_string()),\n            Some(4 as i64),\n            Some(\"some-string\".to_string()),\n            Some(vec![paperless_api_client::types::ActiveListStatus::Started]),\n            Some(vec![paperless_api_client::types::ActiveListTaskType::LlmIndex]),\n            Some(vec![paperless_api_client::types::ActiveListTriggerSource::Scheduled]),\n        )\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn active_list<'a>(
        &'a self,
        acknowledged: Option<bool>,
        date_created_after: Option<chrono::DateTime<chrono::Utc>>,
        date_created_before: Option<chrono::DateTime<chrono::Utc>>,
        is_complete: Option<bool>,
        name: Option<String>,
        ordering: Option<String>,
        owner: Option<i64>,
        result: Option<String>,
        status: Option<Vec<crate::types::ActiveListStatus>>,
        task_type: Option<Vec<crate::types::ActiveListTaskType>>,
        trigger_source: Option<Vec<crate::types::ActiveListTriggerSource>>,
    ) -> Result<Vec<crate::types::TaskSerializer0>, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "api/tasks/active/"),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        let mut query_params = vec![];
        if let Some(p) = acknowledged {
            query_params.push(("acknowledged", format!("{p}")));
        }

        if let Some(p) = date_created_after {
            query_params.push(("date_created_after", format!("{p}")));
        }

        if let Some(p) = date_created_before {
            query_params.push(("date_created_before", format!("{p}")));
        }

        if let Some(p) = is_complete {
            query_params.push(("is_complete", format!("{p}")));
        }

        if let Some(p) = name {
            query_params.push(("name", p));
        }

        if let Some(p) = ordering {
            query_params.push(("ordering", p));
        }

        if let Some(p) = owner {
            query_params.push(("owner", format!("{p}")));
        }

        if let Some(p) = result {
            query_params.push(("result", p));
        }

        if let Some(p) = status {
            query_params.push(("status", itertools::join(p, ",")));
        }

        if let Some(p) = task_type {
            query_params.push(("task_type", itertools::join(p, ",")));
        }

        if let Some(p) = trigger_source {
            query_params.push(("trigger_source", itertools::join(p, ",")));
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

    #[doc = "Perform a `POST` request to `/api/tasks/run/`.\n\nManually dispatch a background task. Superuser only.\n\n```rust,no_run\nasync fn example_tasks_run() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::RunTask = client\n        .tasks()\n        .run(&paperless_api_client::types::RunTaskRequest {\n            task_type: paperless_api_client::types::TaskTypeEnum::BulkUpdate,\n        })\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn run<'a>(
        &'a self,
        body: &crate::types::RunTaskRequest,
    ) -> Result<crate::types::RunTask, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::POST,
            format!("{}/{}", self.client.base_url, "api/tasks/run/"),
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

    #[doc = "Perform a `GET` request to `/api/tasks/status_counts/`.\n\nAggregated task counts for task UI sections.\n\n```rust,no_run\nasync fn example_tasks_status_counts_retrieve() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: paperless_api_client::types::TaskStatusCounts = client.tasks().status_counts_retrieve().await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn status_counts_retrieve<'a>(
        &'a self,
    ) -> Result<crate::types::TaskStatusCounts, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "api/tasks/status_counts/"),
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

    #[doc = "Perform a `GET` request to `/api/tasks/summary/`.\n\nAggregated task statistics per task_type over the last N days (default 30).\n\n**Parameters:**\n\n- `acknowledged: Option<bool>`: Acknowledged\n- `date_created_after: Option<chrono::DateTime<chrono::Utc>>`: Created After\n- `date_created_before: Option<chrono::DateTime<chrono::Utc>>`: Created Before\n- `days: Option<i64>`: Number of days to include in aggregation (default 30, min 1, max 365)\n- `is_complete: Option<bool>`: Is Complete\n- `name: Option<String>`: Name\n- `ordering: Option<String>`: Which field to use when ordering the results.\n- `owner: Option<i64>`\n- `result: Option<String>`: Result\n- `status: Option<Vec<crate::types::SummaryListStatus>>`: Status\n\n* `pending` - Pending\n* `started` - Started\n* `success` - Success\n* `failure` - Failure\n* `revoked` - Revoked\n- `task_type: Option<Vec<crate::types::SummaryListTaskType>>`: Task Type\n\n* `consume_file` - Consume File\n* `train_classifier` - Train Classifier\n* `sanity_check` - Sanity Check\n* `index_optimize` - Index Optimize\n* `mail_fetch` - Mail Fetch\n* `llm_index` - LLM Index\n* `empty_trash` - Empty Trash\n* `check_workflows` - Check Workflows\n* `bulk_update` - Bulk Update\n* `reprocess_document` - Reprocess Document\n* `build_share_link` - Build Share Link\n* `bulk_delete` - Bulk Delete\n* `apply_ai_suggestions` - Apply AI Suggestions\n- `trigger_source: Option<Vec<crate::types::SummaryListTriggerSource>>`: Trigger Source\n\n* `scheduled` - Scheduled\n* `web_ui` - Web UI\n* `api_upload` - API Upload\n* `folder_consume` - Folder Consume\n* `email_consume` - Email Consume\n* `system` - System\n* `manual` - Manual\n\n```rust,no_run\nasync fn example_tasks_summary_list() -> anyhow::Result<()> {\n    let client = paperless_api_client::Client::new_from_env();\n    let result: Vec<paperless_api_client::types::TaskSummary> = client\n        .tasks()\n        .summary_list(\n            Some(true),\n            Some(chrono::Utc::now()),\n            Some(chrono::Utc::now()),\n            Some(4 as i64),\n            Some(true),\n            Some(\"some-string\".to_string()),\n            Some(\"some-string\".to_string()),\n            Some(4 as i64),\n            Some(\"some-string\".to_string()),\n            Some(vec![paperless_api_client::types::SummaryListStatus::Started]),\n            Some(vec![paperless_api_client::types::SummaryListTaskType::LlmIndex]),\n            Some(vec![paperless_api_client::types::SummaryListTriggerSource::Scheduled]),\n        )\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[allow(non_snake_case)]
    pub async fn summary_list<'a>(
        &'a self,
        acknowledged: Option<bool>,
        date_created_after: Option<chrono::DateTime<chrono::Utc>>,
        date_created_before: Option<chrono::DateTime<chrono::Utc>>,
        days: Option<i64>,
        is_complete: Option<bool>,
        name: Option<String>,
        ordering: Option<String>,
        owner: Option<i64>,
        result: Option<String>,
        status: Option<Vec<crate::types::SummaryListStatus>>,
        task_type: Option<Vec<crate::types::SummaryListTaskType>>,
        trigger_source: Option<Vec<crate::types::SummaryListTriggerSource>>,
    ) -> Result<Vec<crate::types::TaskSummary>, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "api/tasks/summary/"),
        );
        req = req.header("Authorization", format!("Token {}", self.client.token));
        let mut query_params = vec![];
        if let Some(p) = acknowledged {
            query_params.push(("acknowledged", format!("{p}")));
        }

        if let Some(p) = date_created_after {
            query_params.push(("date_created_after", format!("{p}")));
        }

        if let Some(p) = date_created_before {
            query_params.push(("date_created_before", format!("{p}")));
        }

        if let Some(p) = days {
            query_params.push(("days", format!("{p}")));
        }

        if let Some(p) = is_complete {
            query_params.push(("is_complete", format!("{p}")));
        }

        if let Some(p) = name {
            query_params.push(("name", p));
        }

        if let Some(p) = ordering {
            query_params.push(("ordering", p));
        }

        if let Some(p) = owner {
            query_params.push(("owner", format!("{p}")));
        }

        if let Some(p) = result {
            query_params.push(("result", p));
        }

        if let Some(p) = status {
            query_params.push(("status", itertools::join(p, ",")));
        }

        if let Some(p) = task_type {
            query_params.push(("task_type", itertools::join(p, ",")));
        }

        if let Some(p) = trigger_source {
            query_params.push(("trigger_source", itertools::join(p, ",")));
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
