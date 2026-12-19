use crate::VideoSource;
use serde::Serialize;

/// Untrusted Markdown and the media referenced by its image destinations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Markdown {
    pub content: String,
    pub media: Vec<MarkdownMedia>,
}

/// A resolved media reference with dimensions for the selected rendition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MarkdownMedia {
    Image {
        id: String,
        mime_type: Option<String>,
        url: String,
        width: Option<u32>,
        height: Option<u32>,
    },
    Video {
        id: String,
        sources: Vec<VideoSource>,
        poster_url: Option<String>,
        width: Option<u32>,
        height: Option<u32>,
    },
}

impl From<&str> for Markdown {
    fn from(content: &str) -> Self {
        Self {
            content: content.into(),
            media: Vec::new(),
        }
    }
}
