use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};
use std::{env, process};
use std::collections::HashMap;



#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

// Example of tool structure:
/*
{
  "type": "function",
  "function": {
    "name": "Read",
    "description": "Read and return the contents of a file",
    "parameters": {
      "type": "object",
      "properties": {
        "file_path": {
          "type": "string",
          "description": "The path to the file to read"
        }
      },
      "required": ["file_path"]
    }
  }
}
*/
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
    
    let read_tool_value = read_tool.to_value();

    #[allow(unused_variables)]
    let response: Value = client
        .chat()
        .create_byot(json!({
            "messages": [
                {
                    "role": "user",
                    "content": args.prompt
                }
            ],
            "model": "anthropic/claude-haiku-4.5",
            "tools": [read_tool_value]
        }))
        .await?;

    let tool_calls = response["choices"][0]["message"]["tool_calls"].as_array();

    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    if let Some(calls) = tool_calls {
        let tool_call = ToolHandler::new(calls[0].clone());
        match tool_call.execute() {
            Ok(result) => println!("{}", result),
            Err(e) => eprintln!("Error executing tool: {}", e),
        }
    } else {
        if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
            println!("{}", content);
        }
    }

    Ok(())
}
