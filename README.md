[![progress-banner](https://backend.codecrafters.io/progress/claude-code/b2838701-c6d8-4cd5-9aa2-7fd9692b4c6c)](https://app.codecrafters.io/users/codecrafters-bot?r=2qF)

# English

This repository contains a Rust implementation for the CodeCrafters challenge
["Build Your own Claude Code"](https://codecrafters.io/challenges/claude-code).

Current project status:

- CLI input is implemented with a required `-p/--prompt` argument.
- The program sends OpenAI-compatible chat completion requests.
- A tool-calling agent loop is implemented.
- Implemented tools: `Read`, `Write`, and `Bash`.
- Tool calls are executed locally and fed back into the conversation loop.
- The loop ends when the model returns a regular assistant message without tool calls.

Technical details:

- Rust toolchain: `1.94` (configured in `Cargo.toml` and `codecrafters.yml`).
- Entrypoint: `src/main.rs`.
- Local runner: `your_program.sh`.
- Main dependencies:
  - `tokio`
  - `async-openai` (features: `byot`, `chat-completion`)
  - `clap`
  - `serde_json`

Environment variables:

- `OPENROUTER_API_KEY` (required)
- `OPENROUTER_BASE_URL` (optional, default: `https://openrouter.ai/api/v1`)

Run locally:

```sh
./your_program.sh -p "your prompt here"
```

Submit to CodeCrafters:

```sh
codecrafters submit
```

# Português

Este repositório contém uma implementação em Rust para o desafio da CodeCrafters
["Build Your own Claude Code"](https://codecrafters.io/challenges/claude-code).

Estado atual do projeto:

- A entrada via CLI está implementada com o argumento obrigatório `-p/--prompt`.
- O programa envia requisições de chat completion compatíveis com OpenAI.
- O loop de agente com tool calling está implementado.
- Ferramentas implementadas: `Read`, `Write` e `Bash`.
- As tool calls são executadas localmente e retornadas ao loop da conversa.
- O loop termina quando o modelo retorna uma mensagem normal do assistente sem tool calls.

Detalhes técnicos:

- Versão do Rust: `1.94` (configurada em `Cargo.toml` e `codecrafters.yml`).
- Ponto de entrada: `src/main.rs`.
- Script de execução local: `your_program.sh`.
- Dependências principais:
  - `tokio`
  - `async-openai` (features: `byot`, `chat-completion`)
  - `clap`
  - `serde_json`

Variáveis de ambiente:

- `OPENROUTER_API_KEY` (obrigatória)
- `OPENROUTER_BASE_URL` (opcional, padrão: `https://openrouter.ai/api/v1`)

Executar localmente:

```sh
./your_program.sh -p "seu prompt aqui"
```

Enviar para a CodeCrafters:

```sh
codecrafters submit
```
