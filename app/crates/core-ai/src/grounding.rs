//! Answer grounding (F4 "integrated search"): a read-only local-search pass
//! whose top paths are prepended to the prompt, so any model — including
//! Ollama models without tool calling — cites real local files. The search
//! panel turns cited paths into clickable citation chips.

/// Max results offered to the model as context.
pub const MAX_GROUNDING_RESULTS: usize = 5;

/// Build the prompt sent to the provider: when local results exist, list
/// their paths and instruct inline citation; otherwise pass the prompt
/// through untouched.
pub fn grounded_prompt(prompt: &str, paths: &[String]) -> String {
    if paths.is_empty() {
        return prompt.to_string();
    }
    let mut out = String::from(
        "You may reference these local files/apps. Cite paths inline when relevant.\n",
    );
    for path in paths.iter().take(MAX_GROUNDING_RESULTS) {
        out.push_str("- ");
        out.push_str(path);
        out.push('\n');
    }
    out.push_str("\nQuestion: ");
    out.push_str(prompt);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passthrough_without_results() {
        assert_eq!(grounded_prompt("hi", &[]), "hi");
    }

    #[test]
    fn lists_paths_and_question() {
        let paths = vec!["C:\\docs\\report.xlsx".to_string()];
        let p = grounded_prompt("where is my report?", &paths);
        assert!(p.contains("C:\\docs\\report.xlsx"));
        assert!(p.ends_with("Question: where is my report?"));
        assert!(p.contains("Cite paths inline"));
    }

    #[test]
    fn caps_at_max_results() {
        let paths: Vec<String> = (0..20).map(|i| format!("C:\\f{i}.txt")).collect();
        let p = grounded_prompt("q", &paths);
        assert_eq!(
            p.lines().filter(|l| l.starts_with("- ")).count(),
            MAX_GROUNDING_RESULTS
        );
        assert!(!p.contains("f19.txt"));
    }
}
