use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::{env, process};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[derive(Debug, Clone)]
struct ToolSpec {
    type_field: &'static str,
    function: ToolFunctionSpec,
}
#[derive(Debug, Clone)]
struct ToolFunctionSpec {
    name: &'static str,
    description: &'static str,
    parameters: ToolParametersSpec,
}

#[derive(Debug, Clone)]
struct ToolParametersSpec {
    type_field: &'static str,
    properties: HashMap<String, ToolPropertySpec>,
    required: Vec<&'static str>,
}

#[derive(Debug, Clone)]
struct ToolPropertySpec {
    type_field: &'static str,
    description: &'static str,
}

impl ToolSpec {
    fn to_value(&self) -> Value {
        let properties = self
            .function
            .parameters
            .properties
            .iter()
            .map(|(key, value)| {
                (
                    key.clone(),
                    json!({
                        "type": value.type_field,
                        "description": value.description,
                    }),
                )
            })
            .collect::<serde_json::Map<String, Value>>();

        json!({
            "type": self.type_field,
            "function": {
                "name": self.function.name,
                "description": self.function.description,
                "parameters": {
                    "type": self.function.parameters.type_field,
                    "properties": properties,
                    "required": self.function.parameters.required,
                }
            }
        })
    }
}

#[derive(Debug, Clone)]
struct ToolHandler {
    function_name: Option<String>,
    arguments: Option<Value>,
}

impl ToolHandler {
    fn new(call_object: Value) -> Self {
        let function_name = call_object["function"]["name"]
            .as_str()
            .map(|s| s.to_string());
        let arguments = call_object["function"]["arguments"]
            .as_str()
            .map(|s| serde_json::from_str(s).unwrap_or_else(|_| Value::Null));

        Self {
            function_name,
            arguments,
        }
    }
    fn execute(&self) -> Result<String, Box<dyn std::error::Error>> {
        let function_name = self
            .function_name
            .as_deref()
            .ok_or("function name is required")?;
        let arguments = self.arguments.as_ref().ok_or("arguments are required")?;

        match function_name {
            "Read" => {
                let file_path = arguments["file_path"]
                    .as_str()
                    .ok_or("file_path is required")?;
                let contents = std::fs::read_to_string(file_path)?;
                Ok(contents)
            }
            "Write" => {
                let file_path = arguments["file_path"]
                    .as_str()
                    .ok_or("file_path is required")?;
                let content = arguments["content"].as_str().ok_or("content is required")?;
                std::fs::write(file_path, content)?;
                Ok("Created the file".to_string())
            }
            "Bash" => {
                let command = arguments["command"]
                    .as_str()
                    .ok_or("command is required")?;
                let output = std::process::Command::new("sh")
                    .arg("-c")
                    .arg(command)
                    .output()?;
                Ok(String::from_utf8_lossy(&output.stdout).to_string())
            }
            _ => Err(format!("Unknown function: {}", function_name).into()),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);

    // Tools definition and initialization
    let read_tool = ToolSpec {
        type_field: "function",
        function: ToolFunctionSpec {
            name: "Read",
            description: "Read and return the contents of a file",
            parameters: ToolParametersSpec {
                type_field: "object",
                properties: {
                    let mut props = HashMap::new();
                    props.insert(
                        "file_path".to_string(),
                        ToolPropertySpec {
                            type_field: "string",
                            description: "The path to the file to read",
                        },
                    );
                    props
                },
                required: vec!["file_path"],
            },
        },
    };

    let write_tool = ToolSpec {
        type_field: "function",
        function: ToolFunctionSpec {
            name: "Write",
            description: "Write content to a file",
            parameters: ToolParametersSpec {
                type_field: "object",
                properties: {
                    let mut props = HashMap::new();
                    props.insert(
                        "file_path".to_string(),
                        ToolPropertySpec {
                            type_field: "string",
                            description: "The path of the file to write to",
                        },
                    );
                    props.insert(
                        "content".to_string(),
                        ToolPropertySpec {
                            type_field: "string",
                            description: "The content to write to the file",
                        },
                    );
                    props
                },
                required: vec!["file_path", "content"],
            },
        },
    };
    let bash_tool = ToolSpec {
        type_field: "function",
        function: ToolFunctionSpec {
            name: "Bash",
            description: "Execute a shell command",
            parameters: ToolParametersSpec {
                type_field: "object",
                properties: {
                    let mut props = HashMap::new();
                    props.insert(
                        "command".to_string(),
                        ToolPropertySpec {
                            type_field: "string",
                            description: "The command to execute",
                        },
                    );
                    props
                },
                required: vec!["command"],
            },
        },
    };

    let read_tool_value = read_tool.to_value();
    let write_tool_value = write_tool.to_value();
    let bash_tool_value = bash_tool.to_value();

    let mut messages = vec![json!({
        "role": "user",
        "content": args.prompt
    })];

    loop {
        let response: Value = client
            .chat()
            .create_byot(json!({
                "messages": messages,
                "model": "anthropic/claude-haiku-4.5",
                "tools": [read_tool_value, write_tool_value, bash_tool_value]
            }))
            .await?;
        let assistant_message = &response["choices"][0]["message"];

        messages.push(assistant_message.clone());

        let tool_calls = response["choices"][0]["message"]["tool_calls"].as_array();

        if tool_calls.is_none() || tool_calls.unwrap().is_empty() {
            println!("{}", assistant_message["content"].as_str().unwrap_or(""));
            break;
        }

        for call in tool_calls.unwrap() {
            let tool_call = ToolHandler::new(call.clone());
            match tool_call.execute() {
                Ok(result) => {
                    messages.push(json!({
                        "role": "tool",
                        "tool_call_id": call["id"].as_str(),
                        "content": result
                    }));
                }
                Err(e) => {
                    eprintln!("Error executing tool: {}", e);
                    continue;
                }
            }
        }
    }

    Ok(())
}
