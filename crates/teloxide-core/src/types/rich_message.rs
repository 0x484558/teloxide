use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A [rich message](https://core.telegram.org/bots/api#richmessage) received from Telegram.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichMessage {
    /// Ordered [rich block] objects, including their nested text and media fields.
    ///
    /// [rich block]: https://core.telegram.org/bots/api#richblock
    pub blocks: Vec<Value>,

    /// Whether Telegram displays this message right-to-left.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_rtl: bool,
}

/// A [rich message](https://core.telegram.org/bots/api#inputrichmessage) to send.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct InputRichMessage {
    #[serde(flatten)]
    pub content: RichMessageSource,

    /// Media referenced by ID in Markdown or HTML.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media: Vec<InputRichMessageMedia>,

    /// Display the message right-to-left.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_rtl: bool,

    /// Disable automatic detection of links, mentions, and other text entities.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skip_entity_detection: bool,
}

/// Source content for an outgoing rich message.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RichMessageSource {
    Markdown(String),
    Html(String),
    /// Ordered [input rich block] objects in Telegram's JSON format.
    ///
    /// [input rich block]: https://core.telegram.org/bots/api#inputrichblock
    Blocks(Vec<Value>),
}

/// A [media reference](https://core.telegram.org/bots/api#inputrichmessagemedia)
/// embedded in rich Markdown or HTML.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichMessageMedia {
    /// Identifier used in the markup's `tg://` media link.
    pub id: String,

    /// Telegram input media object with an existing file ID or supported URL.
    pub media: Value,
}

impl InputRichMessage {
    #[must_use]
    pub fn markdown(markdown: impl Into<String>) -> Self {
        Self::new(RichMessageSource::Markdown(markdown.into()))
    }

    #[must_use]
    pub fn html(html: impl Into<String>) -> Self {
        Self::new(RichMessageSource::Html(html.into()))
    }

    #[must_use]
    pub fn blocks(blocks: Vec<Value>) -> Self {
        Self::new(RichMessageSource::Blocks(blocks))
    }

    fn new(content: RichMessageSource) -> Self {
        Self { content, media: Vec::new(), is_rtl: false, skip_entity_detection: false }
    }
}
