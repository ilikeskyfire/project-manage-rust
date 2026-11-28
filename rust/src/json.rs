/// 多值字段（项目类型/技术栈/平台、任务标签、日志关联 id）以 JSON 文本存储在 SQLite。

pub fn encode_array(arr: &[String]) -> String {
    serde_json::to_string(arr).unwrap_or_else(|_| "[]".to_string())
}

pub fn decode_array(s: &str) -> Vec<String> {
    if s.is_empty() {
        return Vec::new();
    }
    serde_json::from_str::<Vec<String>>(s).unwrap_or_default()
}
