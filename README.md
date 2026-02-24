# AI Agents Demo (Rust + Rig)

A small Rust project that demonstrates a two-agent workflow using the [Rig framework](https://github.com/rig-ai/rig) with verbose logging:

- Agent 1 searches arXiv papers.
- Agent 2 validates/reviews those results against user-provided text.

The app exposes a simple HTTP API and includes an optional static HTML client.

## Quick Start

```bash
cargo run --release
```

Server default: `http://localhost:3000`

## Prerequisites

- Rust 1.75+
- Cargo 1.75+
- Access to an OpenAI-compatible chat/completions endpoint

## Configuration

Create a local `.env` file from the example:

```bash
cp .env.example .env
```

Then edit `.env`:

```dotenv
OPENAI_API_KEY=your-api-key
OPENAI_BASE_URL=https://api.openai.com/v1
OPENAI_MODEL=gpt-4o-mini
PORT=3000
```

Notes:
- The server automatically loads `.env` at startup.
- `OPENAI_BASE_URL` can point to any OpenAI-compatible provider.
- `OPENAI_MODEL` defaults to `gpt-4o-mini` if not set.

## Run

```bash
cargo run --release
```

Health check:

```bash
curl http://localhost:3000/healthz
```

Process endpoint:

```bash
curl -X POST http://localhost:3000/process \
  -H 'Content-Type: application/json' \
  -d '{
    "prompt": "Find arXiv papers about attention mechanisms",
    "my_text": "My draft abstract about transformer retention techniques"
  }'
```

## Web Client

Open [`add-ons/webpage.html`](add-ons/webpage.html) in a browser. It posts `{ prompt, my_text }` to `/process` and renders:

- arXiv agent output
- raw JSON/error output
- validation agent output

## Offline Fallback

If arXiv requests fail, the tool can fall back to bundled XML in:

- `add-ons/arxiv_api_response.xml`

## Development

```bash
cargo fmt
cargo clippy
cargo test
```
