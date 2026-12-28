use crate::{RenderedDocument, SourceDocument, ViewerError};
use comrak::adapters::{SyntaxHighlighterAdapter, SyntaxHighlightMeta};
use comrak::plugins::syntect::{SyntectAdapter, SyntectAdapterBuilder};
use comrak::{Options, markdown_to_html_with_plugins, options::Plugins};
use std::sync::OnceLock;

pub const DEFAULT_CJK_FRIENDLY_EMPHASIS: bool = true;

/// Syntect theme used for syntax highlighting in code fences.
/// Both the light and dark UI themes use a dark background for code blocks, so
/// a single dark theme is applied consistently across both viewer modes.
const SYNTAX_HIGHLIGHT_THEME: &str = "base16-ocean.dark";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkdownRenderOptions {
    pub cjk_friendly_emphasis: bool,
}

impl Default for MarkdownRenderOptions {
    fn default() -> Self {
        Self {
            cjk_friendly_emphasis: DEFAULT_CJK_FRIENDLY_EMPHASIS,
        }
    }
}

pub trait MarkdownRenderer {
    fn render(&self, source: &SourceDocument) -> Result<RenderedDocument, ViewerError> {
        self.render_with_options(source, MarkdownRenderOptions::default())
    }

    fn render_with_options(
        &self,
        source: &SourceDocument,
        options: MarkdownRenderOptions,
    ) -> Result<RenderedDocument, ViewerError>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ComrakMarkdownRenderer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FrontMatterFormat {
    Yaml,
    Toml,
}

impl FrontMatterFormat {
    fn delimiter(self) -> &'static str {
        match self {
            Self::Yaml => "---",
            Self::Toml => "+++",
        }
    }
}

fn strip_trailing_cr(line: &str) -> &str {
    line.strip_suffix('\r').unwrap_or(line)
}

/// Extracts leading YAML (`---`) or TOML (`+++`) front matter, allowing a UTF-8 BOM.
/// Returns `(format, inner_text, remaining_markdown)` with LF-normalized inner text
/// and one trailing newline removed. Unclosed or non-leading delimiters return `None`.
fn extract_front_matter(markdown: &str) -> Option<(FrontMatterFormat, String, &str)> {
    let input = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let first_newline = input.find('\n');
    let first_line_end = first_newline.unwrap_or(input.len());
    let format = match strip_trailing_cr(&input[..first_line_end]) {
        "---" => FrontMatterFormat::Yaml,
        "+++" => FrontMatterFormat::Toml,
        _ => return None,
    };

    let inner_start = first_newline.map(|pos| pos + 1)?;
    let mut cursor = inner_start;
    while cursor <= input.len() {
        let newline = input[cursor..].find('\n').map(|rel| cursor + rel);
        let line_end = newline.unwrap_or(input.len());
        if strip_trailing_cr(&input[cursor..line_end]) == format.delimiter() {
            let normalized = input[inner_start..cursor].replace("\r\n", "\n");
            let inner = normalized
                .strip_suffix('\n')
                .unwrap_or(&normalized)
                .to_string();
            let rest = newline.map_or(&input[input.len()..], |pos| &input[pos + 1..]);
            return Some((format, inner, rest));
        }
        match newline {
            Some(pos) => cursor = pos + 1,
            None => break,
        }
    }

    None
}

pub struct MarkdownOptions;

impl MarkdownOptions {
    pub fn gfm_viewer(render_options: MarkdownRenderOptions) -> Options<'static> {
        let mut options = Options::default();
        options.extension.table = true;
        options.extension.strikethrough = true;
        options.extension.autolink = true;
        options.extension.tasklist = true;
        // comrak 1.x removed the tagfilter extension; raw HTML sanitization is
        // handled downstream by html_sanitizer::sanitize_body_html().
        options.extension.alerts = true;
        options.extension.cjk_friendly_emphasis = render_options.cjk_friendly_emphasis;
        // Generate GitHub-style heading anchor IDs (empty prefix) so in-document
        // links like [x](#heading-slug) can jump to headings (see Issue #16).
        options.extension.header_id_prefix = Some(String::new());
        options.render.r#unsafe = true; // required for raw HTML in markdown; sanitized downstream by sanitize_body_html()
        options
    }
}

fn syntect_adapter() -> &'static SyntectAdapter {
    static SYNTECT_ADAPTER: OnceLock<SyntectAdapter> = OnceLock::new();
    SYNTECT_ADAPTER.get_or_init(|| {
        SyntectAdapterBuilder::new()
            .theme(SYNTAX_HIGHLIGHT_THEME)
            .build()
    })
}

fn escape_html_text(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

const TOML_KEY_COLOR: &str = "#81a2be";
const TOML_SECTION_COLOR: &str = "#b48ead";
const TOML_STRING_COLOR: &str = "#a3be8c";
const TOML_NUMBER_COLOR: &str = "#d08770";
const TOML_COMMENT_COLOR: &str = "#8fa1b3";

fn push_span(out: &mut String, color: &str, text: &str) {
    if text.is_empty() {
        return;
    }
    out.push_str("<span style=\"color:");
    out.push_str(color);
    out.push_str("\">");
    out.push_str(&escape_html_text(text));
    out.push_str("</span>");
}

fn push_escaped_char(out: &mut String, ch: char) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        _ => out.push(ch),
    }
}

fn find_closing_quote(s: &str, from: usize, quote: char) -> Option<usize> {
    let mut escaped = false;
    for (rel, ch) in s[from..].char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quote == '"' && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == quote {
            return Some(from + rel);
        }
    }
    None
}

fn find_triple_quote(s: &str, from: usize, quote: char) -> Option<usize> {
    let triple = match quote {
        '"' => "\"\"\"",
        _ => "'''",
    };
    let mut search_from = from;
    while let Some(rel) = s[search_from..].find(triple) {
        let pos = search_from + rel;
        if quote == '"' {
            let backslashes = s[..pos].bytes().rev().take_while(|b| *b == b'\\').count();
            if backslashes % 2 == 1 {
                search_from = pos + 3;
                continue;
            }
        }
        return Some(pos);
    }
    None
}

fn find_unquoted_equals(s: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (idx, ch) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quote == Some('"') && ch == '\\' {
            escaped = true;
            continue;
        }
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == '=' => return Some(idx),
            None => {}
        }
    }
    None
}

fn toml_token_end(s: &str, start: usize) -> usize {
    for (rel, ch) in s[start..].char_indices() {
        if ch.is_whitespace() || matches!(ch, ',' | ']' | '}' | '#') {
            return start + rel;
        }
    }
    s.len()
}

fn highlight_toml_value(s: &str, multi_line: &mut Option<char>, out: &mut String) {
    let mut i = 0;
    while i < s.len() {
        if let Some(q) = *multi_line {
            match find_triple_quote(s, i, q) {
                Some(close) => {
                    let end = close + 3;
                    push_span(out, TOML_STRING_COLOR, &s[i..end]);
                    *multi_line = None;
                    i = end;
                }
                None => {
                    push_span(out, TOML_STRING_COLOR, &s[i..]);
                    return;
                }
            }
            continue;
        }

        let ch = s[i..].chars().next().expect("i is within s");
        if ch == '#' {
            push_span(out, TOML_COMMENT_COLOR, &s[i..]);
            return;
        }
        if s[i..].starts_with("\"\"\"") || s[i..].starts_with("'''") {
            let q = ch;
            match find_triple_quote(s, i + 3, q) {
                Some(close) => {
                    let end = close + 3;
                    push_span(out, TOML_STRING_COLOR, &s[i..end]);
                    i = end;
                }
                None => {
                    push_span(out, TOML_STRING_COLOR, &s[i..]);
                    *multi_line = Some(q);
                    return;
                }
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            match find_closing_quote(s, i + 1, ch) {
                Some(close) => {
                    let end = close + 1;
                    push_span(out, TOML_STRING_COLOR, &s[i..end]);
                    i = end;
                }
                None => {
                    push_span(out, TOML_STRING_COLOR, &s[i..]);
                    return;
                }
            }
            continue;
        }

        let is_number_start = ch.is_ascii_digit()
            || ((ch == '+' || ch == '-') && s[i + 1..].chars().next().is_some_and(|c| c.is_ascii_digit()));
        if is_number_start || ch == 't' || ch == 'f' {
            let end = toml_token_end(s, i);
            let token = &s[i..end];
            if is_number_start || token == "true" || token == "false" {
                push_span(out, TOML_NUMBER_COLOR, token);
            } else {
                out.push_str(&escape_html_text(token));
            }
            i = end;
            continue;
        }

        push_escaped_char(out, ch);
        i += ch.len_utf8();
    }
}

fn highlight_toml_line(line: &str, multi_line: &mut Option<char>, out: &mut String) {
    if multi_line.is_some() {
        highlight_toml_value(line, multi_line, out);
        return;
    }

    let trimmed_start = line.trim_start_matches([' ', '\t']);
    let leading_ws = &line[..line.len() - trimmed_start.len()];
    out.push_str(leading_ws);
    if trimmed_start.is_empty() {
        return;
    }
    if trimmed_start.starts_with('#') {
        push_span(out, TOML_COMMENT_COLOR, trimmed_start);
        return;
    }

    if trimmed_start.starts_with("[[") {
        if let Some(rel) = trimmed_start[2..].find("]]") {
            let end = 2 + rel + 2;
            push_span(out, TOML_SECTION_COLOR, &trimmed_start[..end]);
            highlight_toml_value(&trimmed_start[end..], multi_line, out);
        } else {
            out.push_str(&escape_html_text(trimmed_start));
        }
        return;
    }
    if trimmed_start.starts_with('[') {
        if let Some(rel) = trimmed_start[1..].find(']') {
            let end = 1 + rel + 1;
            push_span(out, TOML_SECTION_COLOR, &trimmed_start[..end]);
            highlight_toml_value(&trimmed_start[end..], multi_line, out);
        } else {
            out.push_str(&escape_html_text(trimmed_start));
        }
        return;
    }

    if let Some(eq) = find_unquoted_equals(trimmed_start) {
        let key_part = &trimmed_start[..eq];
        let key_trimmed = key_part.trim();
        let key_lead_ws = key_part.len() - key_part.trim_start().len();
        let key_end = key_lead_ws + key_trimmed.len();
        out.push_str(&key_part[..key_lead_ws]);
        push_span(out, TOML_KEY_COLOR, key_trimmed);
        out.push_str(&key_part[key_end..]);
        out.push('=');
        highlight_toml_value(&trimmed_start[eq + 1..], multi_line, out);
    } else {
        out.push_str(&escape_html_text(trimmed_start));
    }
}

fn highlight_toml(source: &str) -> String {
    let mut out = String::with_capacity(source.len() + source.len() / 2);
    let mut multi_line: Option<char> = None;
    let mut cursor = 0;
    while cursor < source.len() {
        let newline = source[cursor..].find('\n').map(|rel| cursor + rel);
        let line_end = newline.unwrap_or(source.len());
        highlight_toml_line(&source[cursor..line_end], &mut multi_line, &mut out);
        if let Some(pos) = newline {
            out.push('\n');
            cursor = pos + 1;
        } else {
            cursor = source.len();
        }
    }
    out
}

fn render_front_matter_card(format: FrontMatterFormat, inner: &str) -> String {
    let highlighted = match format {
        FrontMatterFormat::Yaml => {
            let mut highlighted = String::new();
            let meta = SyntaxHighlightMeta::new("yaml", "", inner);
            let _ = syntect_adapter().write_highlighted(&mut highlighted, &meta);
            highlighted
        }
        FrontMatterFormat::Toml => highlight_toml(inner),
    };
    let (modifier, label, lang) = match format {
        FrontMatterFormat::Yaml => ("markdown-front-matter-yaml", "YAML", "yaml"),
        FrontMatterFormat::Toml => ("markdown-front-matter-toml", "TOML", "toml"),
    };

    format!(
        "<div class=\"markdown-front-matter {modifier}\"><div class=\"markdown-front-matter-label\">{label}</div><pre><code class=\"language-{lang}\">{highlighted}</code></pre></div>"
    )
}

impl MarkdownRenderer for ComrakMarkdownRenderer {
    fn render_with_options(
        &self,
        source: &SourceDocument,
        options: MarkdownRenderOptions,
    ) -> Result<RenderedDocument, ViewerError> {
        let adapter = syntect_adapter();

        let mut plugins = Plugins::default();
        plugins.render.codefence_syntax_highlighter = Some(adapter);

        let (front_matter, markdown_body) = match extract_front_matter(&source.markdown) {
            Some((format, inner, rest)) => (Some(render_front_matter_card(format, &inner)), rest),
            None => (None, source.markdown.as_str()),
        };

        let mut html_body = markdown_to_html_with_plugins(
            markdown_body,
            &MarkdownOptions::gfm_viewer(options),
            &plugins,
        );

        // Remove trailing newlines in code blocks that cause visual gaps in Sciter.
        // Without syntax highlighting, comrak emits \n directly before </code></pre>.
        // With syntect highlighting, the trailing newline is inside the last token span.
        html_body = html_body.replace("\n</code></pre>", "</code></pre>");
        html_body = html_body.replace("\n</span></code></pre>", "</span></code></pre>");

        if let Some(card) = front_matter {
            html_body = format!("{card}{html_body}");
        }

        Ok(RenderedDocument {
            path: source.path.clone(),
            file_name: source.file_name.clone(),
            base_dir: source.base_dir.clone(),
            html_body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ComrakMarkdownRenderer, FrontMatterFormat, MarkdownOptions, MarkdownRenderOptions,
        MarkdownRenderer, extract_front_matter,
    };
    use crate::SourceDocument;
    use std::path::PathBuf;

    #[test]
    fn gfm_viewer_options_enable_only_required_gfm_extensions() {
        let options = MarkdownOptions::gfm_viewer(MarkdownRenderOptions::default());

        assert!(options.extension.table);
        assert!(options.extension.strikethrough);
        assert!(options.extension.autolink);
        assert!(options.extension.tasklist);
        assert!(options.extension.alerts);
        assert!(options.extension.cjk_friendly_emphasis);
        assert!(!options.extension.footnotes);
        assert!(!options.extension.description_lists);
    }

    #[test]
    fn gfm_viewer_options_can_disable_cjk_friendly_emphasis() {
        let options = MarkdownOptions::gfm_viewer(MarkdownRenderOptions {
            cjk_friendly_emphasis: false,
        });

        assert!(!options.extension.cjk_friendly_emphasis);
    }

    #[test]
    fn gfm_viewer_options_enable_heading_anchor_ids() {
        let options = MarkdownOptions::gfm_viewer(MarkdownRenderOptions::default());

        assert_eq!(options.extension.header_id_prefix, Some(String::new()));
    }

    #[test]
    fn renders_github_compatible_heading_anchor_ids() {
        let source = source_document(
            "anchors.md",
            "## Developer Resources\n\n[Developer Resources](#developer-resources) links work.\n",
        );

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render heading anchors");

        // comrak emits the heading with the GitHub-slug id plus an (empty)
        // inline anchor element, mirroring GitHub's own markup.
        assert!(
            rendered
                .html_body
                .contains("<h2 id=\"developer-resources\">Developer Resources"),
            "{}",
            rendered.html_body
        );
        assert!(
            rendered
                .html_body
                .contains("<a href=\"#developer-resources\""),
            "{}",
            rendered.html_body
        );
    }

    #[test]
    fn renders_cjk_heading_anchor_ids() {
        let source = source_document("anchors-ja.md", "## 使い方\n");

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render CJK heading anchor");

        println!("CJK HEADING OUTPUT: {}", rendered.html_body);
        assert!(
            rendered.html_body.contains("<h2 id=\"使い方\">使い方"),
            "{}",
            rendered.html_body
        );
    }

    #[test]
    fn renders_cjk_fragment_links_percent_encoded_matching_gfm() {
        let source = source_document("cjk-link.md", "[link](#使い方)\n\n## 使い方\n");

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render cjk fragment link");

        // comrak percent-encodes non-ASCII in hrefs (as GitHub does); the JS
        // navigation layer decodes before matching heading ids.
        assert!(
            rendered
                .html_body
                .contains("<a href=\"#%E4%BD%BF%E3%81%84%E6%96%B9\">link</a>"),
            "{}",
            rendered.html_body
        );
        assert!(
            rendered.html_body.contains("<h2 id=\"使い方\">"),
            "{}",
            rendered.html_body
        );
    }

    #[test]
    fn renders_duplicate_heading_anchor_ids_with_numeric_suffix() {
        let source = source_document("anchors-dup.md", "## Notes\n\nfirst\n\n## Notes\n\nsecond\n");

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render duplicate heading anchors");

        assert!(
            rendered.html_body.contains("<h2 id=\"notes\">Notes"),
            "{}",
            rendered.html_body
        );
        assert!(
            rendered.html_body.contains("<h2 id=\"notes-1\">Notes"),
            "{}",
            rendered.html_body
        );
    }

    #[test]
    fn renders_punctuation_free_heading_anchor_ids() {
        let source = source_document("anchors-punct.md", "## Ticks aren't \"quoted\"?\n");

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render punctuation heading anchor");

        assert!(
            rendered
                .html_body
                .contains("<h2 id=\"ticks-arent-quoted\">Ticks aren't &quot;quoted&quot;?"),
            "{}",
            rendered.html_body
        );
    }

    #[test]
    fn renders_gfm_markdown_as_html_body_fragment() {
        let source = source_document(
            "guide.md",
            "# Guide\n\n| Feature | Status |\n| --- | --- |\n| Table | Works |\n\n~~removed~~\n\nVisit www.example.com.\n\n- [x] Done\n- [ ] Todo\n",
        );

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render GFM markdown");

        assert_eq!(rendered.file_name, "guide.md");
        assert_eq!(rendered.base_dir, PathBuf::from(r"C:\\docs"));
        assert!(rendered.html_body.contains("<h1 id=\"guide\">Guide"));
        assert!(rendered.html_body.contains("<table>"));
        assert!(rendered.html_body.contains("<del>removed</del>"));
        assert!(
            rendered
                .html_body
                .contains("<a href=\"http://www.example.com\">www.example.com</a>")
        );
        assert!(rendered.html_body.contains("type=\"checkbox\""));
        assert!(!rendered.html_body.contains("<html"));
        assert!(!rendered.html_body.contains("<body"));
    }

    #[test]
    fn raw_html_is_sanitized_before_display() {
        // comrak 1.x removed the tagfilter extension, so raw HTML passes through
        // rendering; the downstream sanitizer must escape disallowed tags.
        let source = source_document("unsafe.md", "before <script>alert(1)</script> after");

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render raw HTML");

        let sanitized = crate::html_sanitizer::sanitize_body_html(&rendered.html_body, None);

        assert!(sanitized.contains("&lt;script&gt;"));
        assert!(!sanitized.contains("<script>"));
    }

    #[test]
    fn rendered_document_preserves_source_path_identity() {
        let source = source_document("notes.md", "# Notes");
        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render preserves path");

        assert_eq!(rendered.path, source.path);
        assert_eq!(rendered.path, PathBuf::from(r"C:\\docs\\notes.md"));
        assert_eq!(rendered.file_name, "notes.md");
    }

    #[test]
    fn rendered_document_preserves_base_dir_through_rendering() {
        let source = source_document("index.md", "# Home");
        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render preserves base_dir");

        assert_eq!(rendered.base_dir, source.base_dir);
        assert_eq!(rendered.base_dir, PathBuf::from(r"C:\\docs"));
    }

    #[test]
    fn malformed_markdown_returns_best_effort_output_without_panic() {
        let source = source_document(
            "broken.md",
            "# Broken\n\n[unterminated link\n\n| missing | separator\n\n```rust\nfn main() {",
        );

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("malformed markdown should render best-effort HTML");

        assert_eq!(rendered.file_name, "broken.md");
        assert!(rendered.html_body.contains("Broken"));
        assert!(!rendered.html_body.is_empty());
    }

    #[test]
    fn unsupported_non_gfm_syntax_degrades_to_readable_output() {
        let source = source_document(
            "unsupported.md",
            "Paragraph with a footnote[^1].\n\n[^1]: Footnotes stay readable even when unsupported.",
        );

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("unsupported syntax should still render");

        assert!(rendered.html_body.contains("Paragraph with a footnote"));
        assert!(rendered.html_body.contains("[^1]"));
        assert!(
            rendered
                .html_body
                .contains("Footnotes stay readable even when unsupported.")
        );
    }

    #[test]
    fn renders_cjk_underscore_emphasis_by_default() {
        let source = source_document("ja.md", "“︁Git”︁__Hub__\n\n简体字 / 新字体。︀_Simplified._");

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render CJK underscore emphasis");

        assert!(
            rendered
                .html_body
                .contains("<p>“︁Git”︁<strong>Hub</strong></p>"),
            "{}",
            rendered.html_body
        );
        assert!(
            rendered
                .html_body
                .contains("<p>简体字 / 新字体。︀<em>Simplified.</em></p>"),
            "{}",
            rendered.html_body
        );
    }

    #[test]
    fn can_disable_cjk_underscore_emphasis_per_render() {
        let source = source_document("ja.md", "“︁Git”︁__Hub__\n\n简体字 / 新字体。︀_Simplified._");

        let rendered = ComrakMarkdownRenderer
            .render_with_options(
                &source,
                MarkdownRenderOptions {
                    cjk_friendly_emphasis: false,
                },
            )
            .expect("render without CJK underscore emphasis");

        assert!(rendered.html_body.contains("“︁Git”︁__Hub__"));
        assert!(
            rendered
                .html_body
                .contains("简体字 / 新字体。︀_Simplified._")
        );
    }

    #[test]
    fn fenced_code_block_with_language_produces_syntax_highlighted_spans() {
        let source = source_document("code.md", "```rust\nfn main() {}\n```");

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render fenced code block with language");

        // Syntect highlighting wraps tokens in spans with inline color styles
        assert!(
            rendered.html_body.contains("<span style="),
            "highlighted code should contain styled spans, got: {}",
            rendered.html_body
        );
        assert!(
            rendered.html_body.contains("fn") && rendered.html_body.contains("main"),
            "code content should be preserved"
        );
    }

    #[test]
    fn fenced_code_block_without_language_renders_plain_code() {
        let source = source_document("code.md", "```\nplain text block\n```");

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render fenced code block without language");

        assert!(
            rendered.html_body.contains("plain text block"),
            "plain code content should be preserved"
        );
        assert!(
            rendered.html_body.contains("<pre>") || rendered.html_body.contains("<pre "),
            "code should be wrapped in pre element"
        );
    }

    #[test]
    fn extract_front_matter_parses_yaml_toml_crlf_bom_and_eof() {
        let yaml = extract_front_matter("---\ntitle: Sample\ntags:\n  - a\n---\n# Body\n")
            .expect("extract yaml");
        assert_eq!(yaml.0, FrontMatterFormat::Yaml);
        assert_eq!(yaml.1, "title: Sample\ntags:\n  - a");
        assert_eq!(yaml.2, "# Body\n");

        let toml = extract_front_matter("\u{feff}+++\r\ntitle = \"Sample\"\r\n+++\r\nBody")
            .expect("extract toml with bom and crlf");
        assert_eq!(toml.0, FrontMatterFormat::Toml);
        assert_eq!(toml.1, "title = \"Sample\"");
        assert_eq!(toml.2, "Body");

        let eof = extract_front_matter("---\nkey: value\n---")
            .expect("extract closing delimiter at eof without newline");
        assert_eq!(eof.1, "key: value");
        assert_eq!(eof.2, "");

        let empty = extract_front_matter("---\n---\nBody").expect("extract empty block");
        assert_eq!(empty.1, "");

        let blank = extract_front_matter("---\r\n\r\n---\r\nBody").expect("extract blank block");
        assert_eq!(blank.1, "");
        assert_eq!(blank.2, "Body");
    }

    #[test]
    fn extract_front_matter_rejects_unclosed_nonleading_and_partial_delimiters() {
        assert!(extract_front_matter("---\ntitle: Never closed\n").is_none());
        assert!(extract_front_matter("---").is_none());
        assert!(extract_front_matter("# Heading\n---\na: b\n---\n").is_none());
        assert!(extract_front_matter("\n---\na: b\n---\n").is_none());
        assert!(extract_front_matter(" ---\na: b\n---\n").is_none());
        assert!(extract_front_matter("----\na: b\n----\n").is_none());
        assert!(extract_front_matter("---extra\na: b\n---extra\n").is_none());
        assert!(extract_front_matter("+++\ntitle = 1\n---\n").is_none());

        // A later exact delimiter closes the block; `---extra` inside is just content.
        let (format, inner, rest) =
            extract_front_matter("---\na: b\n---extra\n---\nrest").expect("exact closer");
        assert_eq!(format, FrontMatterFormat::Yaml);
        assert_eq!(inner, "a: b\n---extra");
        assert_eq!(rest, "rest");
    }

    #[test]
    fn yaml_front_matter_renders_highlighted_card_before_body() {
        let source = source_document(
            "yaml.md",
            "---\ntitle: Sample\ntags:\n  - one\n  - two\n# note\n---\n\n# 本文\n\ntext\n",
        );

        let rendered = ComrakMarkdownRenderer.render(&source).expect("render yaml");
        let html = &rendered.html_body;

        assert!(html.contains(
            "<div class=\"markdown-front-matter markdown-front-matter-yaml\"><div class=\"markdown-front-matter-label\">YAML</div><pre><code class=\"language-yaml\">"
        ));
        assert!(html.contains("<span style="), "yaml spans: {html}");
        assert!(!html.contains("<hr"), "no hr from front matter: {html}");
        assert!(!html.contains("<h2"), "no accidental heading: {html}");
        assert!(html.contains("<h1 id=\"本文\">本文"), "body heading id: {html}");
        assert!(!html.contains("\n</code></pre>"));

        let card_end = html.find("</code></pre></div>").expect("card end") + "</code></pre></div>".len();
        let code_html = card_code_inner(html, "yaml");
        let text_only = strip_spans(code_html);
        assert!(text_only.contains("title:") && text_only.contains("Sample"));
        assert!(text_only.contains("- one") && text_only.contains("# note"));
        assert!(!text_only.trim_start().starts_with("---"));
        assert!(html[card_end..].starts_with("<h1 id=\"本文\">"));
    }

    #[test]
    fn front_matter_fallbacks_render_markdown_without_card() {
        for md in [
            "---\ntitle: Never closed\n",
            "# Top\n---\nkey: value\n---\n",
            "---extra\nkey: value\n---extra\n",
        ] {
            let rendered = ComrakMarkdownRenderer
                .render(&source_document("plain.md", md))
                .expect("render fallback");
            assert!(!rendered.html_body.contains("markdown-front-matter"), "{md}");
        }
    }

    fn strip_spans(html: &str) -> String {
        let mut plain = String::new();
        let mut rest = html;
        while let Some(start) = rest.find("<span") {
            plain.push_str(&rest[..start]);
            let tag_end = rest[start..].find('>').unwrap() + start + 1;
            rest = &rest[tag_end..];
        }
        plain.push_str(rest);
        plain.replace("</span>", "")
    }

    fn card_code_inner<'a>(html: &'a str, lang: &str) -> &'a str {
        let open = format!("<code class=\"language-{lang}\">");
        html.split(&open)
            .nth(1)
            .expect("card code element")
            .split("</code></pre></div>")
            .next()
            .expect("card code end")
    }

    #[test]
    fn toml_front_matter_highlights_tokens_and_preserves_text() {
        let inner = concat!(
            "# header comment\n",
            "title = \"Sample \\\"quoted\\\"\" # inline\n",
            "count = 42\n",
            "ratio = -3.5\n",
            "enabled = true\n",
            "disabled = false\n",
            "tags = [\"a\", 'b', 3]\n",
            "[server]\n",
            "[[items]]\n",
            "host = 'localhost'\n",
            "desc = \"\"\"multi\nline \"text\" \"\"\"\n",
            "raw = '''literal\nblock'''\n",
            "日本語 = \"値😀\""
        );
        let md = format!("+++\n{inner}\n+++\n\n# Body\n");
        let rendered = ComrakMarkdownRenderer
            .render(&source_document("toml.md", &md))
            .expect("render toml");

        let html = &rendered.html_body;
        assert!(html.contains(
            "<div class=\"markdown-front-matter markdown-front-matter-toml\"><div class=\"markdown-front-matter-label\">TOML</div><pre><code class=\"language-toml\">"
        ));
        assert!(!html.contains("\n</code></pre>"));

        let code = card_code_inner(html, "toml");
        for color in [
            "#81a2be", // key
            "#b48ead", // section
            "#a3be8c", // string
            "#d08770", // number / bool
            "#8fa1b3", // comment
        ] {
            assert!(code.contains(&format!("<span style=\"color:{color}\">")), "missing {color}: {code}");
        }

        // Removing spans and unescaping HTML must yield the exact original inner text.
        let plain_escaped = strip_spans(code);
        let unescaped = plain_escaped
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&amp;", "&");
        assert_eq!(unescaped, inner);
        assert!(html.contains("<h1 id=\"body\">"));
    }

    #[test]
    fn toml_front_matter_escapes_html_and_handles_broken_syntax_without_loss() {
        let inner = concat!(
            "html = \"<script>alert(1)</script><img src=x onerror=alert(1)>\"\n",
            "broken = \"unterminated\n",
            "also_broken = [1, {a = 2\n",
            "[unclosed_section\n",
            "broken = \"unterminated\n",
            "broken = \"unterminated" // duplicate key is fine for best-effort display
        );
        let md = format!("+++\n{inner}\n+++\n");
        let rendered = ComrakMarkdownRenderer
            .render(&source_document("broken.md", &md))
            .expect("render broken toml");

        let html = &rendered.html_body;
        assert!(!html.contains("<script"), "no raw script tag: {html}");
        assert!(!html.contains("<img"), "no raw img tag: {html}");
        assert!(!html.contains(" onerror=\""), "no raw event handler attribute: {html}");
        assert!(html.contains("&lt;script&gt;"));

        let code = card_code_inner(html, "toml");
        let plain_escaped = strip_spans(code);
        let unescaped = plain_escaped
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&amp;", "&");
        assert_eq!(unescaped, inner);
    }

    #[test]
    fn front_matter_cards_survive_html_sanitizer_with_colors_and_no_scripts() {
        let yaml = source_document(
            "fm-yaml.md",
            "---\ntitle: \"<script>alert(1)</script>\"\nicon: \"<img src=x onerror=alert(1)>\"\n---\n# 本文\n",
        );
        let toml = source_document(
            "fm-toml.md",
            "+++\nname = \"<script>alert(2)</script>\"\npic = \"<img src=x onerror=alert(2)>\"\n+++\n# Body\n",
        );

        for (source, format_class, label, lang) in [
            (&yaml, "markdown-front-matter-yaml", "YAML", "yaml"),
            (&toml, "markdown-front-matter-toml", "TOML", "toml"),
        ] {
            let rendered = ComrakMarkdownRenderer.render(source).expect("render card");
            let sanitized = crate::html_sanitizer::sanitize_body_html(&rendered.html_body, None);

            assert!(sanitized.contains("class=\"markdown-front-matter "), "class kept: {sanitized}");
            assert!(sanitized.contains(format_class), "modifier kept: {sanitized}");
            assert!(
                sanitized.contains(&format!(
                    "<div class=\"markdown-front-matter-label\">{label}</div>"
                )),
                "label kept: {sanitized}"
            );
            assert!(sanitized.contains(&format!("class=\"language-{lang}\"")));
            assert!(
                sanitized.contains("<span style=\"color:#"),
                "highlight color kept: {sanitized}"
            );
            assert!(!sanitized.contains("<script"), "no raw script element: {sanitized}");
            assert!(!sanitized.contains("<img"), "no raw img element: {sanitized}");
            assert!(sanitized.contains("&lt;script&gt;"), "script shown as text: {sanitized}");
            assert!(!sanitized.contains("\n</code></pre>"));
        }

        let yaml_sanitized = crate::html_sanitizer::sanitize_body_html(
            &ComrakMarkdownRenderer.render(&yaml).unwrap().html_body,
            None,
        );
        assert!(yaml_sanitized.contains("<h1 id=\"本文\">"), "heading id kept: {yaml_sanitized}");
    }

    fn source_document(file_name: &str, markdown: &str) -> SourceDocument {
        SourceDocument {
            path: PathBuf::from(r"C:\\docs").join(file_name),
            file_name: file_name.to_string(),
            base_dir: PathBuf::from(r"C:\\docs"),
            markdown: markdown.to_string(),
        }
    }

    #[test]
    fn renders_gfm_alert_types_with_alert_classes() {
        let md = "> [!NOTE]\n> Note content.\n\n> [!TIP]\n> Tip content.\n\n> [!IMPORTANT]\n> Important content.\n\n> [!WARNING]\n> Warning content.\n\n> [!CAUTION]\n> Caution content.\n";
        let source = source_document("alerts.md", md);

        let rendered = ComrakMarkdownRenderer
            .render(&source)
            .expect("render GFM alerts");

        assert!(rendered.html_body.contains("markdown-alert-note"));
        assert!(rendered.html_body.contains("markdown-alert-tip"));
        assert!(rendered.html_body.contains("markdown-alert-important"));
        assert!(rendered.html_body.contains("markdown-alert-warning"));
        assert!(rendered.html_body.contains("markdown-alert-caution"));
        assert!(rendered.html_body.contains("markdown-alert-title"));
    }
}
