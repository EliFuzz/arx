use htmd::HtmlToMarkdown;
use std::sync::LazyLock;

static CONVERTER: LazyLock<HtmlToMarkdown> = LazyLock::new(|| {
    HtmlToMarkdown::builder()
        .skip_tags(vec![
            "head", "script", "style", "template", "svg", "canvas", "iframe", "object", "embed",
        ])
        .build()
});

pub fn html2md(raw_html: &str) -> String {
    CONVERTER.convert(raw_html).expect("fail to convert HTML to Markdown")
}
