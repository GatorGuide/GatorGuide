use chrono::{SecondsFormat, Utc};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::Duration;
use url::Url;

use super::requirement_source_fetching::{
    SourceDiscoveryHttpResponse, SourceDownloader, SourceDownloaderOptions,
};
use super::source_discovery_html::build_discovery_page_evidence;
use super::source_discovery_report::build_discovery_report_at;
use super::source_pipeline_trigger_fixtures::analyze_discovery_owner_with_page_inspector;

const SOURCE_DISCOVERY_USER_AGENT: &str = "GatorGuideTransferPlannerPrimarySourceDiscovery/1.0";
const SOURCE_DISCOVERY_HOST_COOLDOWN_MS: u64 = 1_500;

/// Production HTTP inspector backed by the planner's shared retry, host-throttling, and curl
/// fallback infrastructure. Network access occurs only when `inspect_page` is explicitly called.
#[derive(Clone)]
pub struct SourceDiscoveryHttpInspector {
    downloader: SourceDownloader,
    timeout: Duration,
}

impl SourceDiscoveryHttpInspector {
    pub fn new(timeout: Duration) -> Result<Self, String> {
        let mut options = SourceDownloaderOptions::default();
        options.user_agent = SOURCE_DISCOVERY_USER_AGENT.to_string();
        options.scope_min_delay_ms = SOURCE_DISCOVERY_HOST_COOLDOWN_MS;
        options.max_buffer_bytes =
            super::requirement_source_fetching::SOURCE_DISCOVERY_CURL_MAX_BUFFER_BYTES;
        Ok(Self {
            downloader: SourceDownloader::new(options)?,
            timeout: timeout.max(Duration::from_millis(1)),
        })
    }

    pub fn inspect_page(&self, url: &str) -> Value {
        let normalized_url = normalize_discovery_url(url);
        if normalized_url.is_empty() {
            return discovery_page_error(&normalized_url, "Missing URL.");
        }
        let parsed_url = match Url::parse(&normalized_url) {
            Ok(parsed_url) => parsed_url,
            Err(error) => return discovery_page_error(&normalized_url, &error.to_string()),
        };
        if !matches!(parsed_url.scheme(), "http" | "https")
            || parsed_url.host_str().is_none()
            || !parsed_url.username().is_empty()
            || parsed_url.password().is_some()
        {
            return discovery_page_error(
                &normalized_url,
                "Unsupported discovery URL; expected HTTP(S) without credentials.",
            );
        }
        match self
            .downloader
            .fetch_discovery_page(&normalized_url, self.timeout)
        {
            Ok(response) => project_discovery_http_response(&normalized_url, response),
            Err(error) => discovery_page_error(&normalized_url, &error),
        }
    }
}

/// Runs production transport over already-constructed target lists and returns an in-memory report.
pub fn analyze_discovery_targets_with_http_inspector(
    owner_targets: &[Value],
    weak_existing_targets: &[Value],
    options: &Value,
    inspector: &SourceDiscoveryHttpInspector,
) -> Value {
    analyze_discovery_targets_with_page_inspector(
        owner_targets,
        weak_existing_targets,
        options,
        |url| inspector.inspect_page(url),
    )
}

/// Deterministic timestamp variant; any HTTP access is still explicit through the inspector.
pub fn analyze_discovery_targets_with_http_inspector_at(
    owner_targets: &[Value],
    weak_existing_targets: &[Value],
    options: &Value,
    generated_at: &str,
    inspector: &SourceDiscoveryHttpInspector,
) -> Value {
    analyze_discovery_targets_with_page_inspector_at(
        owner_targets,
        weak_existing_targets,
        options,
        generated_at,
        |url| inspector.inspect_page(url),
    )
}

fn project_discovery_http_response(url: &str, response: SourceDiscoveryHttpResponse) -> Value {
    let status = response.status.map(|status| json!(status));
    let body_html = response
        .content_type
        .as_deref()
        .filter(|content_type| content_type.to_ascii_lowercase().contains("text/html"))
        .map(|_| String::from_utf8_lossy(&response.body).into_owned());
    build_discovery_page_evidence(
        url,
        Some(&response.final_url),
        response.ok,
        status.as_ref(),
        response.content_type.as_deref(),
        body_html.as_deref(),
    )
}

fn discovery_page_error(url: &str, error: &str) -> Value {
    json!({
        "url":url,
        "ok":false,
        "status":null,
        "finalUrl":url,
        "contentType":null,
        "title":null,
        "headings":[],
        "contentSnippets":[],
        "anchors":[],
        "error":error
    })
}

/// Analyzes already-constructed discovery targets with one shared page cache, then assembles the
/// in-memory CJS-compatible discovery report. Target construction, transport, retries, and file
/// output remain the caller's responsibility.
pub fn analyze_discovery_targets_with_page_inspector<F>(
    owner_targets: &[Value],
    weak_existing_targets: &[Value],
    options: &Value,
    inspect_page: F,
) -> Value
where
    F: FnMut(&str) -> Value,
{
    let generated_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    analyze_discovery_targets_with_page_inspector_at(
        owner_targets,
        weak_existing_targets,
        options,
        &generated_at,
        inspect_page,
    )
}

/// Deterministic variant used by offline parity fixtures; it performs no I/O or writes.
pub fn analyze_discovery_targets_with_page_inspector_at<F>(
    owner_targets: &[Value],
    weak_existing_targets: &[Value],
    options: &Value,
    generated_at: &str,
    mut inspect_page: F,
) -> Value
where
    F: FnMut(&str) -> Value,
{
    let mut page_cache = HashMap::<String, Value>::new();
    let mut cached_inspect_page = |url: &str| {
        let normalized_url = normalize_discovery_url(url);
        if let Some(page) = page_cache.get(&normalized_url) {
            return page.clone();
        }
        let page = inspect_page(&normalized_url);
        page_cache.insert(normalized_url, page.clone());
        page
    };

    let owners = owner_targets
        .iter()
        .map(|target| {
            analyze_discovery_owner_with_page_inspector(target, |url| cached_inspect_page(url))
        })
        .collect::<Vec<_>>();
    let weak_existing_owners = weak_existing_targets
        .iter()
        .map(|target| {
            analyze_discovery_owner_with_page_inspector(target, |url| cached_inspect_page(url))
        })
        .collect::<Vec<_>>();

    build_discovery_report_at(&owners, &weak_existing_owners, options, generated_at)
}

fn normalize_discovery_url(value: &str) -> String {
    Url::parse(value)
        .map(|url| url.to_string())
        .unwrap_or_else(|_| value.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::{
        SourceDiscoveryHttpInspector, analyze_discovery_targets_with_page_inspector_at,
        project_discovery_http_response,
    };
    use crate::planner::requirement_source_fetching::SourceDiscoveryHttpResponse;
    use serde_json::json;
    use std::time::Duration;

    #[test]
    fn http_response_projection_extracts_html_against_redirected_final_url() {
        let evidence = project_discovery_http_response(
            "https://example.edu/start",
            SourceDiscoveryHttpResponse {
                ok: true,
                status: Some(200),
                final_url: "https://example.edu/degree/final".to_string(),
                content_type: Some("text/html; charset=utf-8".to_string()),
                body: br#"<html><head><title>Astronomy &amp; Plan</title></head><body><h1>Degree Requirements</h1><a href="plan">View plan</a></body></html>"#.to_vec(),
            },
        );

        assert_eq!(evidence["url"], "https://example.edu/start");
        assert_eq!(evidence["finalUrl"], "https://example.edu/degree/final");
        assert_eq!(evidence["ok"], true);
        assert_eq!(evidence["status"], 200);
        assert_eq!(evidence["title"], "Astronomy & Plan");
        assert_eq!(evidence["headings"][0], "Degree Requirements");
        assert_eq!(
            evidence["anchors"][0]["url"],
            "https://example.edu/degree/plan"
        );
    }

    #[test]
    fn http_response_projection_does_not_parse_non_html_bodies() {
        let evidence = project_discovery_http_response(
            "https://example.edu/requirements.pdf",
            SourceDiscoveryHttpResponse {
                ok: true,
                status: Some(200),
                final_url: "https://cdn.example.edu/requirements.pdf".to_string(),
                content_type: Some("application/pdf".to_string()),
                body: b"<title>not HTML</title><h1>not a heading</h1>".to_vec(),
            },
        );

        assert_eq!(evidence["title"], serde_json::Value::Null);
        assert!(evidence["headings"].as_array().unwrap().is_empty());
        assert!(evidence["anchors"].as_array().unwrap().is_empty());
    }

    #[test]
    fn http_inspector_rejects_non_http_and_credential_bearing_urls_without_fetching() {
        let inspector = SourceDiscoveryHttpInspector::new(Duration::from_secs(15)).unwrap();
        let local_file = inspector.inspect_page("file:///tmp/requirements.html");
        let credential_url = inspector.inspect_page("https://user:pass@example.edu/requirements");
        assert_eq!(local_file["ok"], false);
        assert_eq!(credential_url["ok"], false);
        assert_eq!(
            credential_url["error"],
            "Unsupported discovery URL; expected HTTP(S) without credentials."
        );
    }

    #[test]
    fn target_orchestrator_shares_canonical_page_cache_and_builds_report() {
        let target = json!({
            "analysisMode":"missing-primary",
            "ownerType":"major",
            "ownerKey":"uw-seattle-astronomy",
            "planId":"uw-seattle-astronomy",
            "campusId":"uw-seattle",
            "title":"Astronomy",
            "label":"Astronomy",
            "officialLinks":[{
                "label":"Astronomy Degree Requirements",
                "url":"https://example.edu/degree-requirements"
            }]
        });
        let mut weak_target = target.clone();
        weak_target["analysisMode"] = json!("weak-existing-primary");
        weak_target["officialLinks"][0]["url"] =
            json!("https://EXAMPLE.edu:443/degree-requirements");
        weak_target["existingPrimary"] =
            json!({"url":"https://example.edu/current","label":"Current source"});
        let mut inspected_urls = Vec::new();
        let report = analyze_discovery_targets_with_page_inspector_at(
            std::slice::from_ref(&target),
            std::slice::from_ref(&weak_target),
            &json!({"targetPlanId":"uw-seattle-astronomy"}),
            "2026-06-01T00:00:00.000Z",
            |url| {
                inspected_urls.push(url.to_string());
                json!({
                    "url":url,"ok":true,"status":200,"finalUrl":url,
                    "contentType":"text/html","title":"Astronomy Degree Requirements",
                    "headings":["Degree Requirements"],"contentSnippets":[],"anchors":[],"error":null
                })
            },
        );

        assert_eq!(
            inspected_urls,
            vec![
                "https://example.edu/degree-requirements",
                "https://example.edu/current"
            ]
        );
        assert_eq!(report["generatedAt"], "2026-06-01T00:00:00.000Z");
        assert_eq!(report["ownerCount"], 1);
        assert_eq!(report["weakExistingOwnerCount"], 1);
        assert_eq!(report["targetOwnerCount"], 1);
        assert_eq!(report["targetWeakExistingOwnerCount"], 1);
        assert_eq!(
            report["weakExistingOwners"][0]["existingPrimaryUrl"],
            "https://example.edu/current"
        );
        assert_eq!(report["owners"][0]["ownerKey"], "uw-seattle-astronomy");
        assert_eq!(
            report["weakExistingOwners"][0]["ownerKey"],
            "uw-seattle-astronomy"
        );
    }
}
