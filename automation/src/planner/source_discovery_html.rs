use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::OnceLock;
use url::Url;

const MAX_EXTRACTED_HEADINGS: usize = 18;
const MAX_EXTRACTED_REQUIREMENT_SNIPPETS: usize = 24;
const MAX_REQUIREMENT_SNIPPET_UTF16_UNITS: usize = 260;

/// CJS-compatible title extraction, including its intentionally small entity decoder.
pub fn extract_discovery_title(html: &str) -> Option<String> {
    static TITLE: OnceLock<Regex> = OnceLock::new();
    let capture = TITLE
        .get_or_init(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").expect("valid title pattern"))
        .captures(html)?;
    let title = strip_discovery_html(&decode_discovery_entities(&capture[1]));
    (!title.is_empty()).then_some(title)
}

/// Extracts and CJS-locale-sorts unique h1-h4 headings, then applies the CJS cap.
pub fn extract_discovery_headings(html: &str) -> Vec<String> {
    static HEADING_PATTERNS: OnceLock<[Regex; 4]> = OnceLock::new();
    let patterns = HEADING_PATTERNS.get_or_init(|| {
        std::array::from_fn(|index| {
            let level = index + 1;
            let source = format!(r"(?is)<h{level}\b[^>]*>(.*?)</h{level}>");
            Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
                &source,
            ))
            .expect("valid heading pattern")
        })
    });
    let headings = patterns
        .iter()
        .flat_map(|pattern| pattern.captures_iter(html))
        .map(|capture| strip_discovery_html(&decode_discovery_entities(&capture[1])))
        .collect();
    unique_sorted_strings(headings)
        .into_iter()
        .take(MAX_EXTRACTED_HEADINGS)
        .collect()
}

/// Extracts bounded requirement-cue sentences with JavaScript UTF-16 slicing semantics.
pub fn extract_discovery_requirement_snippets(html: &str) -> Vec<String> {
    static SENTENCE: OnceLock<Regex> = OnceLock::new();
    static REQUIREMENT_CUE: OnceLock<Regex> = OnceLock::new();
    let normalized_text = strip_discovery_html(&decode_discovery_entities(html));
    if normalized_text.is_empty() {
        return Vec::new();
    }
    let sentence_pattern =
        SENTENCE.get_or_init(|| Regex::new(r"[^.!?]+[.!?]?").expect("valid sentence pattern"));
    let requirement_cue = REQUIREMENT_CUE.get_or_init(|| {
        let source = r"(?i)\b(?:bachelor(?:\s+of)?|degree requirements?|major requirements?|graduation requirements?|program requirements?|required courses?|lower division|upper division|core courses?|prerequisites?|curriculum)\b";
        Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(source))
            .expect("valid requirement cue pattern")
    });
    let mut snippets = Vec::new();
    for sentence in sentence_pattern.find_iter(&normalized_text) {
        let snippet = super::requirement_shape::normalize_js_whitespace(sentence.as_str());
        if snippet.encode_utf16().count() < 20 || !requirement_cue.is_match(&snippet) {
            continue;
        }
        snippets.push(super::requirement_shape::js_slice_utf16_units(
            &snippet,
            MAX_REQUIREMENT_SNIPPET_UTF16_UNITS,
        ));
        if snippets.len() >= MAX_EXTRACTED_REQUIREMENT_SNIPPETS {
            break;
        }
    }
    unique_sorted_strings(snippets)
}

/// Extracts quoted-href anchors in source order and resolves them against the supplied page URL.
pub fn extract_discovery_anchors(html: &str, source_url: &str) -> Vec<Value> {
    static ANCHOR: OnceLock<Regex> = OnceLock::new();
    static HREF: OnceLock<Regex> = OnceLock::new();
    let anchor_pattern = ANCHOR.get_or_init(|| {
        let source = r"(?is)<a\b[^>]*>(.*?)</a>";
        Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
            source,
        ))
        .expect("valid anchor pattern")
    });
    let href_pattern = HREF.get_or_init(|| {
        Regex::new(r#"(?is)href\s*=\s*(?:"([^"]*)"|'([^']*)')"#)
            .expect("valid href attribute pattern")
    });
    let base_url = match Url::parse(source_url) {
        Ok(url) => url,
        Err(_) => return Vec::new(),
    };
    let mut anchors = Vec::new();
    for anchor_capture in anchor_pattern.captures_iter(html) {
        let anchor_html = anchor_capture
            .get(0)
            .map(|capture| capture.as_str())
            .unwrap_or_default();
        let Some(href_capture) = href_pattern.captures(anchor_html) else {
            continue;
        };
        let href = href_capture
            .get(1)
            .or_else(|| href_capture.get(2))
            .map(|capture| decode_discovery_entities(capture.as_str()))
            .unwrap_or_default();
        if href.is_empty() {
            continue;
        }
        let Ok(resolved_url) = base_url.join(&href) else {
            continue;
        };
        let text = anchor_capture
            .get(1)
            .map(|capture| strip_discovery_html(&decode_discovery_entities(capture.as_str())))
            .unwrap_or_default();
        anchors.push(json!({
            "url": resolved_url.to_string(),
            "text": text,
            "sourceUrl": source_url
        }));
    }
    anchors
}

/// Projects one completed HTTP response into the page evidence shape returned by the CJS fetcher.
/// The caller owns transport, timeout, retry, and fallback behavior; this function performs no I/O.
pub fn build_discovery_page_evidence(
    url: &str,
    final_url: Option<&str>,
    ok: bool,
    status: Option<&Value>,
    content_type: Option<&str>,
    body_html: Option<&str>,
) -> Value {
    let final_url = final_url.filter(|value| !value.is_empty()).unwrap_or(url);
    let is_html = content_type
        .unwrap_or_default()
        .to_ascii_lowercase()
        .contains("text/html");
    let html = body_html.filter(|_| is_html);
    let headings = html.map(extract_discovery_headings).unwrap_or_default();
    let snippets = html
        .map(extract_discovery_requirement_snippets)
        .unwrap_or_default();
    let anchors = html
        .map(|html| extract_discovery_anchors(html, final_url))
        .unwrap_or_default();
    json!({
        "url": url,
        "ok": ok,
        "status": status.cloned().unwrap_or(Value::Null),
        "finalUrl": final_url,
        "contentType": content_type,
        "title": html.and_then(extract_discovery_title),
        "headings": headings,
        "contentSnippets": snippets,
        "anchors": anchors,
        "error": Value::Null
    })
}

fn strip_discovery_html(value: &str) -> String {
    static TAG: OnceLock<Regex> = OnceLock::new();
    let stripped = TAG
        .get_or_init(|| Regex::new(r"<[^>]+>").expect("valid tag pattern"))
        .replace_all(value, " ");
    super::requirement_shape::normalize_js_whitespace(&stripped)
}

fn decode_discovery_entities(value: &str) -> String {
    static ENTITY: OnceLock<Regex> = OnceLock::new();
    ENTITY
        .get_or_init(|| {
            Regex::new(r"(?i)&(amp|nbsp|#39|apos|quot|lt|gt);")
                .expect("valid limited entity pattern")
        })
        .replace_all(value, |captures: &regex::Captures<'_>| {
            match captures[1].to_ascii_lowercase().as_str() {
                "amp" => "&",
                "nbsp" => " ",
                "#39" | "apos" => "'",
                "quot" => "\"",
                "lt" => "<",
                "gt" => ">",
                _ => captures.get(0).map_or("", |capture| capture.as_str()),
            }
            .to_string()
        })
        .into_owned()
}

fn unique_sorted_strings(values: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut unique = values
        .into_iter()
        .filter(|value| !value.is_empty() && seen.insert(value.clone()))
        .collect::<Vec<_>>();
    unique.sort_by(|left, right| super::source_discovery_report::cjs_locale_compare(left, right));
    unique
}

#[cfg(test)]
mod tests {
    use super::{
        build_discovery_page_evidence, extract_discovery_anchors, extract_discovery_headings,
        extract_discovery_requirement_snippets, extract_discovery_title,
    };
    use serde_json::json;

    #[test]
    fn response_projection_matches_cjs_html_and_non_html_page_shapes() {
        let html = "<title>Course Plan</title><h1>Degree Requirements</h1><a href=\"/requirements\">Requirements</a>";
        let status = json!(200);
        let page = build_discovery_page_evidence(
            "https://example.edu/start",
            Some("https://example.edu/final"),
            true,
            Some(&status),
            Some("Text/HTML; charset=utf-8"),
            Some(html),
        );
        assert_eq!(
            page,
            json!({
                "url":"https://example.edu/start",
                "ok":true,
                "status":200,
                "finalUrl":"https://example.edu/final",
                "contentType":"Text/HTML; charset=utf-8",
                "title":"Course Plan",
                "headings":["Degree Requirements"],
                "contentSnippets":["Course Plan Degree Requirements Requirements"],
                "anchors":[{
                    "url":"https://example.edu/requirements",
                    "text":"Requirements",
                    "sourceUrl":"https://example.edu/final"
                }],
                "error":null
            })
        );

        let non_html = build_discovery_page_evidence(
            "https://example.edu/file.pdf",
            None,
            false,
            Some(&json!(503)),
            Some("application/pdf"),
            Some("<title>must not be parsed</title>"),
        );
        assert_eq!(
            non_html,
            json!({
                "url":"https://example.edu/file.pdf",
                "ok":false,
                "status":503,
                "finalUrl":"https://example.edu/file.pdf",
                "contentType":"application/pdf",
                "title":null,
                "headings":[],
                "contentSnippets":[],
                "anchors":[],
                "error":null
            })
        );
    }

    #[test]
    fn heading_snippet_caps_and_ascii_word_boundaries_match_cjs() {
        let mut headings_html = String::new();
        for index in (0..20).rev() {
            headings_html.push_str(&format!("<h1>Heading {index:02}</h1>"));
        }
        let headings = extract_discovery_headings(&headings_html);
        assert_eq!(headings.len(), 18);
        assert_eq!(headings.first().map(String::as_str), Some("Heading 00"));
        assert_eq!(headings.last().map(String::as_str), Some("Heading 17"));

        let snippets_html = (0..30)
            .map(|index| {
                format!("<p>Program requirements include item {index:02} and required courses.</p>")
            })
            .collect::<String>();
        let snippets = extract_discovery_requirement_snippets(&snippets_html);
        assert_eq!(snippets.len(), 24);
        assert_eq!(
            snippets.first().map(String::as_str),
            Some("Program requirements include item 00 and required courses.")
        );
        assert_eq!(
            snippets.last().map(String::as_str),
            Some("Program requirements include item 23 and required courses.")
        );

        let boundary_html = "<p>édegree requirements are fulfilled through this official program route.</p><p>adegree requirements are not a requirement cue due to the word boundary.</p>";
        assert_eq!(
            extract_discovery_requirement_snippets(boundary_html),
            ["édegree requirements are fulfilled through this official program route."]
        );
        let long_html = format!("<p>Degree requirements {}.</p>", "x".repeat(300));
        let long_snippet = extract_discovery_requirement_snippets(&long_html);
        assert_eq!(long_snippet.len(), 1);
        assert_eq!(long_snippet[0].len(), 260);
    }

    #[test]
    fn html_extraction_matches_cjs_on_entities_order_and_relative_links() {
        let html = r#"<html><head><title> Astronomy &amp; Stars </title></head><body>
          <h2>Degree Requirements</h2><h1> A &amp; B </h1><h2>Degree Requirements</h2>
          <p>The Bachelor of Science curriculum includes core courses and prerequisites.</p>
          <a class="catalog" href="../plans/astronomy?year=2026&amp;level=undergrad">Astronomy &amp; degree requirements</a>
          <a href='/degree-sheet.pdf'>Degree sheet</a><a href="">Empty URL</a>
        </body></html>"#;
        assert_eq!(
            extract_discovery_title(html).as_deref(),
            Some("Astronomy & Stars")
        );
        assert_eq!(
            extract_discovery_headings(html),
            ["A & B".to_string(), "Degree Requirements".to_string()]
        );
        assert_eq!(
            extract_discovery_requirement_snippets(html),
            [
                "Astronomy & degree requirements Degree sheet Empty URL".to_string(),
                "Astronomy & Stars Degree Requirements A & B Degree Requirements The Bachelor of Science curriculum includes core courses and prerequisites.".to_string()
            ]
        );
        assert_eq!(
            extract_discovery_anchors(html, "https://astro.washington.edu/undergrad/index.html"),
            [
                json!({
                    "url":"https://astro.washington.edu/plans/astronomy?year=2026&level=undergrad",
                    "text":"Astronomy & degree requirements",
                    "sourceUrl":"https://astro.washington.edu/undergrad/index.html"
                }),
                json!({
                    "url":"https://astro.washington.edu/degree-sheet.pdf",
                    "text":"Degree sheet",
                    "sourceUrl":"https://astro.washington.edu/undergrad/index.html"
                })
            ]
        );
    }
}
