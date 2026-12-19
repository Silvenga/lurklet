use crate::backends::mobile::subreddit_feeds::feed_data::{ElementResult, ImageSize, is_post_id};
use crate::{ListedPost, Thumbnail};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde::de::IgnoredAny;

/// A feed preview carries the post ID on the component, not the nested post.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostPreviewComponent {
    id: Option<String>,
    post: Option<PreviewPost>,
    recommendation_context: Option<IgnoredAny>,
}

#[derive(Deserialize)]
#[serde(tag = "__typename")]
enum PreviewPost {
    SubredditPost(Box<PostFields>),
    AdPost,
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PostFields {
    title: Option<String>,
    author_info: Option<Author>,
    created_at: Option<DateTime<Utc>>,
    score: Option<i64>,
    comment_count: Option<u64>,
    is_score_hidden: Option<bool>,
    is_nsfw: Option<bool>,
    is_spoiler: Option<bool>,
    is_stickied: Option<bool>,
    media: Option<Media>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Author {
    display_name: Option<String>,
}

#[derive(Deserialize)]
struct Media {
    still: Option<Still>,
    obfuscated: Option<IgnoredAny>,
}

#[derive(Deserialize)]
struct Still {
    content: Option<Image>,
}

#[derive(Deserialize)]
struct Image {
    url: Option<String>,
    dimensions: Option<ImageSize>,
}

impl PostPreviewComponent {
    /// Projects organic subreddit previews without fetching post details.
    pub fn into_post(self) -> ElementResult {
        if self.recommendation_context.is_some() {
            return ElementResult::Ignored;
        }
        let post = match self.post {
            Some(PreviewPost::SubredditPost(post)) => post,
            Some(PreviewPost::AdPost) => return ElementResult::Ignored,
            Some(PreviewPost::Other) | None => return ElementResult::Unsupported,
        };
        let Some(id) = self.id else {
            return ElementResult::Unsupported;
        };
        if !is_post_id(&id) {
            return ElementResult::Ignored;
        }
        let thumbnail = post.media.and_then(|media| {
            let image = media.still?.content?;
            let dimensions = image.dimensions.unwrap_or_default();
            Some(Thumbnail {
                url: image.url?,
                obfuscated_url: None,
                is_obfuscated: media.obfuscated.map(|_| true),
                width: dimensions.width,
                height: dimensions.height,
            })
        });
        ElementResult::Post(Box::new(ListedPost {
            id: id.into(),
            title: post.title,
            flair: None,
            thumbnail,
            score: post.score.filter(|_| post.is_score_hidden != Some(true)),
            comment_count: post.comment_count,
            author_name: post.author_info.and_then(|author| author.display_name),
            created_at: post.created_at,
            is_nsfw: post.is_nsfw.unwrap_or_default(),
            is_spoiler: post.is_spoiler.unwrap_or_default(),
            is_pinned: post.is_stickied.unwrap_or_default(),
            crosspost_id: None,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn when_a_preview_has_sensitive_media_and_a_hidden_score_then_projection_should_respect_both() {
        let value = json!({
            "id": "t3_example",
            "post": {
                "__typename": "SubredditPost",
                "isNsfw": true, "isSpoiler": true, "isScoreHidden": true, "score": 10,
                "media": {
                    "obfuscated": null,
                    "still": {"content": {
                        "url": "https://example.invalid/preview.jpg",
                        "dimensions": {"width": 320, "height": 180}
                    }}
                }
            }
        });

        let ElementResult::Post(post) = PostPreviewComponent::deserialize(&value)
            .unwrap()
            .into_post()
        else {
            panic!("expected a post")
        };

        assert!(post.is_nsfw && post.is_spoiler);
        assert_eq!(post.score, None);
        assert_eq!(
            post.thumbnail,
            Some(Thumbnail {
                url: "https://example.invalid/preview.jpg".into(),
                obfuscated_url: None,
                is_obfuscated: None,
                width: Some(320),
                height: Some(180),
            })
        );
    }

    #[test]
    fn when_a_preview_is_an_ad_or_recommendation_then_projection_should_ignore_it() {
        for value in [
            json!({"id": "t3_ad", "post": {"__typename": "AdPost"}}),
            json!({"id": "t3_suggested", "recommendationContext": {}, "post": {"__typename": "SubredditPost"}}),
        ] {
            let result = PostPreviewComponent::deserialize(&value)
                .unwrap()
                .into_post();

            assert!(matches!(result, ElementResult::Ignored));
        }
    }
}
