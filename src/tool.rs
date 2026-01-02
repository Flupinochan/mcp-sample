use anyhow::{Ok, Result};
use csv::Writer;
use indexmap::IndexMap;
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn jsonl_to_csv(jsonl_file_path: &str, csv_file_path: &str) -> Result<()> {
    let jsonl_file = File::open(jsonl_file_path)?;
    let jsonl_reader = BufReader::new(jsonl_file);
    let mut jsonl_lines = jsonl_reader.lines();
    let mut csv_writer = Writer::from_path(csv_file_path)?;

    // 1行目のjsonlを処理
    if let Some(first_jsonl_line) = jsonl_lines.next() {
        let jsonl: Value = serde_json::from_str(&first_jsonl_line?)?;
        let json = flatten_json(&jsonl, "");

        // CSVカラム名を書き込む
        let columns: Vec<_> = json.keys().cloned().collect();
        csv_writer.write_record(&columns)?;

        // レコードを書き込む
        let row: Vec<_> = json.values().cloned().collect();
        csv_writer.write_record(&row)?;
    }

    // 2行目以降はレコードのみ書き込む
    for line in jsonl_lines {
        let jsonl: Value = serde_json::from_str(&line?)?;
        let json = flatten_json(&jsonl, "");
        let row: Vec<_> = json.values().cloned().collect();
        csv_writer.write_record(&row)?;
    }

    csv_writer.flush()?;
    Ok(())
}

/// jsonlをjsonに変換
fn flatten_json(value: &Value, prefix: &str) -> IndexMap<String, String> {
    let mut result = IndexMap::new();

    match value {
        Value::Object(map) => {
            for (key, val) in map {
                let new_key = if prefix.is_empty() {
                    key.clone()
                } else {
                    // ネストしている場合は_でkey名を連結してカラム名にする
                    format!("{}_{}", prefix, key)
                };
                result.extend(flatten_json(val, &new_key));
            }
        }
        Value::Array(arr) => {
            result.insert(
                prefix.to_string(),
                serde_json::to_string(arr).unwrap_or_default(),
            );
        }
        Value::Null => {
            result.insert(prefix.to_string(), String::new());
        }
        other => {
            result.insert(
                prefix.to_string(),
                match other {
                    Value::String(s) => s.clone(),
                    _ => other.to_string(),
                },
            );
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_jsonl_to_csv() -> Result<()> {
        let jsonl_file_path = r"C:\Users\川越　鉄郎\Desktop\GitHub_LocalRepository\mcp-sample\tests\sample_file.jsonl";
        let csv_file_path = Path::new(&jsonl_file_path).with_extension("csv");
        let csv_file_path_str = csv_file_path.to_string_lossy().to_string();
        jsonl_to_csv(jsonl_file_path, &csv_file_path_str)?;
        Ok(())
    }
}
