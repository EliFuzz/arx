use crate::blitz::Config;
use crate::blitz::browser::{Page, fetch_content as browser_fetch_content};
use crate::blitz::user_agent::resolve_profile;
use crate::parser::{extract_metadata, html2md};
use anyhow::Result;

#[derive(Debug, Default, PartialEq)]
pub enum Format {
    #[default]
    Markdown,
    Raw,
}

#[derive(Default)]
pub struct Response {
    pub success: bool,
    pub canonical_url: Option<String>,
    pub title: String,
    pub content: Vec<u8>,
}

pub fn fetch_content(url: &str, format: Format, config: Option<Config>) -> Response {
    let config = config.unwrap_or_default();
    let profile = resolve_profile(&config.user_agents);
    format_response(browser_fetch_content(url, &config, &profile), format)
}

pub(in crate::blitz) fn format_content(content: String, format: Format) -> Vec<u8> {
    match format {
        Format::Markdown => html2md(&content).into_bytes(),
        Format::Raw => content.into_bytes(),
    }
}

pub(in crate::blitz) fn format_response(page: Result<Page>, format: Format) -> Response {
    match page {
        Ok(page) => {
            let metadata = extract_metadata(&page.content, &page.url);
            Response {
                success: true,
                content: format_content(page.content, format),
                title: metadata.title,
                canonical_url: metadata.canonical_url,
            }
        }
        Err(error) => Response { content: error.to_string().into_bytes(), ..Default::default() },
    }
}
