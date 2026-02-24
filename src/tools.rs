use atom_syndication::Feed;
use reqwest::header::ACCEPT;
use rig::completion::ToolDefinition;
use rig::tool::Tool;
use serde::Serialize;
use std::net::TcpStream;
use tracing::{error, info};
pub struct ArxivSearchTool;

#[derive(Debug, thiserror::Error)]
pub enum ArxivSearchError {
    #[error("HTTP request failed: {0}")]
    HttpRequestFailed(String),
    #[error("Invalid response structure")]
    InvalidResponse,
    #[error("API error: {0}")]
    ApiError(String),
    #[error("Failed to parse the returned XML: {0}")]
    FailedToParseResponse(String),
}

#[derive(Debug, Serialize)]
pub struct PaperSummary {
    pub title: String,
    pub authors: Vec<String>,
    pub abstract_text: String,
    // url: Option<String>, // include if available in your type
}

pub fn parse_paper_summaries_from_xml(xml: &str) -> Result<Vec<PaperSummary>, ArxivSearchError> {
    let feed = Feed::read_from(xml.as_bytes())
        .map_err(|e| ArxivSearchError::FailedToParseResponse(e.to_string()))?;

    let out: Vec<PaperSummary> = feed
        .entries()
        .iter()
        .map(|entry| PaperSummary {
            title: entry.title().to_string(),
            authors: entry
                .authors()
                .iter()
                .map(|a| a.name().to_string())
                .collect(),
            abstract_text: entry
                .summary()
                .map(|s| s.value.trim().to_string())
                .unwrap_or_default(),
        })
        .collect();

    Ok(out)
}

fn check_internet_connection() -> bool {
    let stream = TcpStream::connect("209.85.233.101:80"); // IP for google.com
    stream.is_ok()
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct AddArgs {
    pub query: String,
}

impl Tool for ArxivSearchTool {
    const NAME: &'static str = "arxiv_search_tool";
    type Error = ArxivSearchError;
    type Args = AddArgs;
    type Output = Vec<PaperSummary>;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description: "Get articles from Arxiv related to your research topic".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "The research topic to search for on arXiv (e.g., Transformer, \"attention is all you need\")",
                    },
                },
                "required": ["query"],
            }),
        }
    }

    async fn call(&self, args: AddArgs) -> Result<Self::Output, Self::Error> {
        use std::time::{Duration, Instant};
        use tracing::info;

        fn preview(s: &str, n: usize) -> String {
            let mut p = s.chars().take(n).collect::<String>();
            if s.len() > n {
                p.push('…');
            }
            p
        }

        if !check_internet_connection() {
            let xml = std::fs::read_to_string("add-ons/arxiv_api_response.xml")
                .map_err(|e| ArxivSearchError::FailedToParseResponse(e.to_string()))?;
            return parse_paper_summaries_from_xml(&xml);
        }

        let started = Instant::now();
        info!(
            event = "tool_start",
            tool = "arxiv_search_tool",
            query_preview = preview(&args.query, 200),
        );

        // 1) Build the client (note the `?` via map_err)
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("arxiv-rust-demo/0.1 (contact: mg8600@gmail.com)")
            .build()
            .map_err(|e| ArxivSearchError::HttpRequestFailed(e.to_string()))?;

        // 2) Call arXiv (use the incoming query; reqwest will URL-encode)
        let url = "https://export.arxiv.org/api/query";
        let resp = client
            .get(url)
            .query(&[
                ("search_query", format!(r#"ti:"{}""#, args.query)),
                ("sortBy", "relevance".to_string()),
                ("start", "0".to_string()),
                ("max_results", "3".to_string()),
            ])
            .header(ACCEPT, "application/atom+xml")
            .send()
            .await
            .map_err(|e| ArxivSearchError::ApiError(e.to_string()))?
            .error_for_status()
            .map_err(|e| ArxivSearchError::HttpRequestFailed(e.to_string()))?;

        // 3) Parse Atom XML
        let xml = resp
            .text()
            .await
            .map_err(|e| ArxivSearchError::FailedToParseResponse(e.to_string()))?;

        let out = parse_paper_summaries_from_xml(&xml)?;

        info!(
            event = "tool_end",
            tool = "arxiv_search_tool",
            duration_ms = %started.elapsed().as_millis(),
            query_preview = preview(&args.query, 200),
            output_preview = preview(&serde_json::to_string(&out).unwrap_or_default(), 200),
        );

        Ok(out)
    }
}
