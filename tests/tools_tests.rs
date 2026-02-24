use agents::tools::{ArxivSearchError, ArxivSearchTool, parse_paper_summaries_from_xml};
use rig::tool::Tool;

const SAMPLE_ATOM_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <id>http://arxiv.org/api/12345</id>
  <title>ArXiv Query: search_query=all:test</title>
  <updated>2026-02-24T00:00:00Z</updated>
  <entry>
    <id>http://arxiv.org/abs/1111.1111v1</id>
    <updated>2026-02-24T00:00:00Z</updated>
    <published>2026-02-23T00:00:00Z</published>
    <title>  First Paper Title  </title>
    <summary>
      First paper abstract with leading and trailing spaces.
    </summary>
    <author><name>Alice Example</name></author>
    <author><name>Bob Example</name></author>
  </entry>
  <entry>
    <id>http://arxiv.org/abs/2222.2222v1</id>
    <updated>2026-02-24T00:00:00Z</updated>
    <published>2026-02-22T00:00:00Z</published>
    <title>Second Paper Title</title>
    <summary>Second paper abstract.</summary>
    <author><name>Carol Example</name></author>
  </entry>
</feed>"#;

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

#[test]
fn parse_sample_atom_xml_extracts_expected_number_of_entries() {
    let papers = parse_paper_summaries_from_xml(SAMPLE_ATOM_XML).expect("sample xml should parse");
    assert_eq!(papers.len(), 2);
}

#[test]
fn parse_sample_atom_xml_extracts_author_lists() {
    let papers = parse_paper_summaries_from_xml(SAMPLE_ATOM_XML).expect("sample xml should parse");
    assert_eq!(papers[0].authors, vec!["Alice Example", "Bob Example"]);
    assert_eq!(papers[1].authors, vec!["Carol Example"]);
}

#[test]
fn parse_sample_atom_xml_preserves_title_text() {
    let papers = parse_paper_summaries_from_xml(SAMPLE_ATOM_XML).expect("sample xml should parse");
    assert_eq!(papers[0].title, "  First Paper Title  ");
    assert_eq!(papers[1].title, "Second Paper Title");
}

#[test]
fn parse_sample_atom_xml_trims_abstract_text() {
    let papers = parse_paper_summaries_from_xml(SAMPLE_ATOM_XML).expect("sample xml should parse");
    assert_eq!(
        papers[0].abstract_text,
        "First paper abstract with leading and trailing spaces."
    );
    assert_eq!(papers[1].abstract_text, "Second paper abstract.");
}

#[test]
fn parse_entry_without_summary_returns_empty_abstract() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <id>http://arxiv.org/api/no-summary</id>
  <title>Missing Summary</title>
  <updated>2026-02-24T00:00:00Z</updated>
  <entry>
    <id>http://arxiv.org/abs/3333.3333v1</id>
    <updated>2026-02-24T00:00:00Z</updated>
    <published>2026-02-21T00:00:00Z</published>
    <title>No Summary Paper</title>
    <author><name>Delta Example</name></author>
  </entry>
</feed>"#;

    let papers = parse_paper_summaries_from_xml(xml).expect("xml without summary should parse");
    assert_eq!(papers.len(), 1);
    assert_eq!(papers[0].abstract_text, "");
}
