//! What a tool answers: content blocks for the model, and whether the call failed (MCP reports a failed tool as a
//! result with `isError`, not as a protocol error, so the model can read why and try again).

use serde_json::{Value, json};

/// One block of a tool's answer.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Block {
    Text(String),
    Image { data: String, mime_type: String },
}

/// The answer of one tool call.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ToolOutput {
    pub(crate) blocks: Vec<Block>,
    pub(crate) is_error: bool,
}

impl ToolOutput {
    pub(crate) fn text(text: impl Into<String>) -> ToolOutput {
        ToolOutput {
            blocks: vec![Block::Text(text.into())],
            is_error: false,
        }
    }

    pub(crate) fn failure(text: impl Into<String>) -> ToolOutput {
        ToolOutput {
            blocks: vec![Block::Text(text.into())],
            is_error: true,
        }
    }

    pub(crate) fn image(data: String, mime_type: &str, caption: String) -> ToolOutput {
        ToolOutput {
            blocks: vec![
                Block::Image {
                    data,
                    mime_type: mime_type.to_string(),
                },
                Block::Text(caption),
            ],
            is_error: false,
        }
    }

    /// The `result` of `tools/call`.
    pub(crate) fn to_json(&self) -> Value {
        let content: Vec<Value> = self
            .blocks
            .iter()
            .map(|block| match block {
                Block::Text(text) => json!({"type": "text", "text": text}),
                Block::Image { data, mime_type } => {
                    json!({"type": "image", "data": data, "mimeType": mime_type})
                }
            })
            .collect();
        json!({"content": content, "isError": self.is_error})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_and_image_blocks_follow_the_protocol() {
        let answer = ToolOutput::image("AAAA".into(), "image/png", "1x1".into()).to_json();
        assert_eq!(answer["content"][0]["type"], "image");
        assert_eq!(answer["content"][0]["mimeType"], "image/png");
        assert_eq!(answer["content"][1]["text"], "1x1");
        assert_eq!(answer["isError"], false);
        assert_eq!(ToolOutput::failure("no").to_json()["isError"], true);
    }
}
