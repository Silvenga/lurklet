use crate::routes::VideoSource;
use lurklet_reddit::{Markdown as RedditMarkdown, MarkdownMedia as RedditMarkdownMedia};
use o2o::o2o;
use serde::Serialize;
use utoipa::ToSchema;

/// Untrusted Markdown with resolved, unproxied media references.
#[derive(Serialize, ToSchema, o2o)]
#[from_owned(RedditMarkdown)]
pub struct Markdown {
    content: String,
    #[from(~.into_iter().map(Into::into).collect())]
    media: Vec<MarkdownMedia>,
}

#[derive(Serialize, ToSchema, o2o)]
#[from_owned(RedditMarkdownMedia | attribute(expect(
    clippy::redundant_field_names,
    reason = "o2o generates explicit field names for enum variant constructors"
)))]
#[serde(tag = "kind", rename_all = "camelCase")]
enum MarkdownMedia {
    #[serde(rename_all = "camelCase")]
    Image {
        id: String,
        #[schema(required)]
        mime_type: Option<String>,
        url: String,
        #[schema(required)]
        width: Option<u32>,
        #[schema(required)]
        height: Option<u32>,
    },
    #[serde(rename_all = "camelCase")]
    Video {
        id: String,
        #[from(~.into_iter().map(Into::into).collect())]
        sources: Vec<VideoSource>,
        #[schema(required)]
        poster_url: Option<String>,
        #[schema(required)]
        width: Option<u32>,
        #[schema(required)]
        height: Option<u32>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn when_converting_markdown_then_the_api_should_preserve_media_metadata() {
        for (mime_type, width, height) in [
            (Some("image/gif"), Some(300), Some(200)),
            (None, None, None),
        ] {
            let markdown = RedditMarkdown {
                content: "![gif](provider|id)\n\n![video](clip)".into(),
                media: vec![
                    RedditMarkdownMedia::Image {
                        id: "provider|id".into(),
                        mime_type: mime_type.map(String::from),
                        url: "https://external-preview.redd.it/asset.gif?auto=webp&s=signature"
                            .into(),
                        width,
                        height,
                    },
                    RedditMarkdownMedia::Video {
                        id: "clip".into(),
                        sources: vec![lurklet_reddit::VideoSource {
                            url: "https://v.redd.it/clip/DASHPlaylist.mpd".into(),
                            format: lurklet_reddit::VideoFormat::Dash,
                        }],
                        poster_url: None,
                        width,
                        height,
                    },
                ],
            };

            let actual = serde_json::to_value(Markdown::from(markdown)).unwrap();

            assert_eq!(
                actual,
                json!({
                    "content": "![gif](provider|id)\n\n![video](clip)",
                    "media": [
                        {"kind": "image", "id": "provider|id", "mimeType": mime_type, "url": "https://external-preview.redd.it/asset.gif?auto=webp&s=signature", "width": width, "height": height},
                        {"kind": "video", "id": "clip", "sources": [{"format": "dash", "url": "https://v.redd.it/clip/DASHPlaylist.mpd"}], "posterUrl": null, "width": width, "height": height}
                    ]
                })
            );
        }
    }
}
