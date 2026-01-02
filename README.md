# Rust MCP Server Sample

- [document](https://modelcontextprotocol.io/docs/learn/server-concepts)
- [prompt](https://modelcontextprotocol.io/specification/2025-11-25/server/prompts)
- [quickstart](https://github.com/modelcontextprotocol/quickstart-resources/tree/main/weather-server-rust)
- nameやdescriptionなどすべてがLLMの判断材料の様子
  - nameはデフォルトで関数名
  - descriptionはデフォルトで関数のコメントアウト

1. Tool
    - 処理を実行
2. Resource
    - `file:://{path}` などのURI Templateをもとに実行
3. Prompt
    - 動的に生成されるpromptを提供

`convert_jsonl_to_csv` のようなシンプルな処理の場合だとtoolが呼び出されることなく、その場でpythonコードを生成して処理してしまうためあまり意味がない...
