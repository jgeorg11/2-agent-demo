use agents::tools::{ArxivSearchError, ArxivSearchTool, parse_paper_summaries_from_xml};
use rig::tool::Tool;

#[tokio::test]
async fn tool_definition_contains_required_query() {
    let tool = ArxivSearchTool;
    let def = tool.definition("irrelevant".to_string()).await;

    assert_eq!(def.name, ArxivSearchTool::NAME);
    assert!(
        def.parameters
            .get("required")
            .and_then(|v| v.as_array())
            .map(|v| v.iter().any(|x| x == "query"))
            .unwrap_or(false)
    );
}

#[test]
fn parse_fixture_xml_returns_entries() {
    let xml = std::fs::read_to_string("add-ons/arxiv_api_response.xml")
        .expect("fixture xml should exist in add-ons/");
    let papers = parse_paper_summaries_from_xml(&xml).expect("fixture xml should parse");

    assert!(!papers.is_empty());
    assert!(!papers[0].title.trim().is_empty());
}

#[test]
fn parse_invalid_xml_returns_error() {
    let result = parse_paper_summaries_from_xml("<not-atom>");
    assert!(matches!(
        result,
        Err(ArxivSearchError::FailedToParseResponse(_))
    ));
}
