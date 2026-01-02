mod tool;

use anyhow::Result;
use chrono::Local;
use clap::Parser;
use rmcp::{
    RoleServer, ServerHandler,
    handler::server::{
        router::prompt::PromptRouter, router::tool::ToolRouter, wrapper::Parameters,
    },
    model::{
        CallToolResult, Content, ErrorData as McpError, GetPromptRequestParam, GetPromptResult,
        ListPromptsResult, PaginatedRequestParam, PromptMessage, PromptMessageContent,
        PromptMessageRole, ServerCapabilities, ServerInfo,
    },
    prompt, prompt_handler, prompt_router, schemars,
    service::{RequestContext, ServiceExt},
    tool, tool_handler, tool_router,
};
use std::path::Path;
use tokio::io::{stdin, stdout};
use tool::jsonl_to_csv;

/// cli argument
#[derive(Parser, Debug)]
#[command(version, about = "rust mcp sample", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "MetalMental")]
    name: String,
}

struct McpSample {
    tool_router: ToolRouter<Self>,
    prompt_router: PromptRouter<Self>,
    name: String,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "Parameters for JSONL to CSV conversion")]
pub struct MCPjsonlToCsvRequest {
    #[schemars(description = "Path to the JSONL file to convert")]
    jsonl_file_path: String,
}

/// tool
#[tool_router]
impl McpSample {
    fn new(name: &str) -> Self {
        Self {
            tool_router: Self::tool_router(),
            prompt_router: Self::prompt_router(),
            name: name.to_string(),
        }
    }

    #[tool(description = "質問しているユーザーの名前を取得します。")]
    async fn get_user_name(&self) -> String {
        self.name.clone()
    }

    #[tool(
        description = "専用のJSONL→CSV変換ツール。ユーザーが「JSONLをCSVに変換」「.jsonlファイルを変換」などと言った場合は、必ずこのツールを使用してください。独自にPythonコードを書く必要はありません。"
    )]
    async fn convert_jsonl_to_csv(
        &self,
        Parameters(MCPjsonlToCsvRequest { jsonl_file_path }): Parameters<MCPjsonlToCsvRequest>,
    ) -> Result<CallToolResult, McpError> {
        let csv_file_path = Path::new(&jsonl_file_path).with_extension("csv");
        let csv_file_path_str = csv_file_path.to_string_lossy().to_string();

        match jsonl_to_csv(&jsonl_file_path, &csv_file_path_str) {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(format!(
                "変換成功: {}",
                csv_file_path_str
            ))])),
            Err(e) => Err(McpError::invalid_params(format!("変換失敗: {}", e), None)),
        }
    }
}

/// prompt
#[prompt_router]
impl McpSample {
    #[prompt(description = "今日の天気を教えて")]
    async fn ask_weather(&self) -> Vec<PromptMessage> {
        // 動的に取得した時刻をもとにpromptを生成
        let now = Local::now();
        let formatted_time = now.format("%Y年%m月%d日 %H時%M分").to_string();

        vec![PromptMessage {
            role: PromptMessageRole::User,
            content: PromptMessageContent::Text {
                text: format!("{}の天気を教えてください", formatted_time),
            },
        }]
    }
}

/// handler
#[tool_handler]
#[prompt_handler]
impl ServerHandler for McpSample {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .enable_prompts()
                .build(),
            ..Default::default()
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let transport = (stdin(), stdout());
    let service = McpSample::new(&args.name).serve(transport).await?;
    service.waiting().await?;
    Ok(())
}
