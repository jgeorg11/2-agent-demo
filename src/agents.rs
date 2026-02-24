use crate::tools::ArxivSearchTool;
use rig::agent::Agent;
use rig::agent::AgentBuilder;
use rig::client::CompletionClient;
use rig::completion::Prompt;
use rig::providers::openai;
use tracing::info;

fn base_agent<'a>(
    preamble: &'a str,
    tool: Option<ArxivSearchTool>,
    context: Option<&'a str>,
) -> Agent<openai::responses_api::ResponsesCompletionModel<reqwest::Client>> {
    let client = openai::Client::from_env();
    let model = std::env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".to_string());
    let comp_model = client.completion_model(&model);

    let builder = AgentBuilder::new(comp_model).preamble(preamble);

    let builder = if let Some(ctx) = context {
        builder.context(ctx)
    } else {
        builder
    };

    match tool {
        Some(t) => builder.tool(t).build(),
        None => builder.build(),
    }
}

pub async fn arxiv_agent(prompt: &str) -> anyhow::Result<String> {
    let arxiv_agent = base_agent(
        "You are a research assistant AI.
        Call `arxiv_search_tool` with the user's query,
        then return the first three results. Do not try additional searches.",
        Some(ArxivSearchTool),
        None,
    );

    info!(event = "agent_prompt", %prompt);

    let response = arxiv_agent.prompt(prompt).multi_turn(1).await?;
    info!(
        event = "agent_response",
        length = response.to_string().len()
    );
    println!("{}", response);
    Ok(response)
}

pub async fn validation_agent(prompt: &str, my_text: &str) -> anyhow::Result<String> {
    let validation_agent = base_agent(
        "You are a validation assistant AI. \
        You compare the provided context text to the current three given papers from arXiv for similarity and inspiration. \
        Similarity means how closely the paper matches the themes and topics of the provided text. \
        Inspirationality means how much useful or interesting detail the paper provides that could inspire new ideas or insights related to the provided text. \
        Give a score from 1 to 10 for each paper provided. \
        Return your results in a markdown table with the following columns: \
        **Validation Summary** \
        | # | Paper | Similarity to Provided Abstract (1 = no similarity, 10 = high similarity) | Inspirationality of the listed details (1 = poor, 10 = excellent) | Comments | \
        finally, provide a brief summary of your overall findings and explain your reasoning.",
        None,
        Some(my_text),
    );

    info!(event = "agent_prompt", %prompt);

    let response = validation_agent.prompt(prompt).multi_turn(1).await?;
    info!(
        event = "agent_response",
        length = response.to_string().len()
    );
    println!("{}", response);
    Ok(response)
}
