use regex::Regex;
use serde_json::{Value, json};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use url::Url;

use super::source_pipeline_validation::SourcePipelineValidationCheck;

fn patterns() -> &'static HashMap<&'static str, Regex> {
    static PATTERNS: OnceLock<HashMap<&'static str, Regex>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        [
            (
                "requirement-cue",
                r"(?i)\b(degree requirements?|major requirements?|graduation requirements?|major admissions requirements?|program requirements?|curriculum|worksheet|checklist|prerequisites?|bachelor(?:\s+of)?|undergraduate major admission|undergraduate program)\b",
            ),
            (
                "primary-requirement-cue",
                r"(?i)\bdegree requirements?\b|\bmajor requirements?\b|\bgraduation requirements?\b|\bprogram requirements?\b|\bstudent requirements?\b|\brequired courses?\b|\bcourse overview\b|\bcredit structure\b|\bcredits?\s*&\s*grade requirements?\b|\bdegree structure\b|\brequirements packet\b|\bdegreq\b",
            ),
            (
                "dedicated-requirement-cue",
                r"(?i)\bdegree sheet\b|\brequirement sheet\b|\bchecklist\b|\brequirements packet\b|\bdegreq\b",
            ),
            (
                "weak-primary-url",
                r"(?i)(?:/|^)(timeline(?:-and-requirements)?|graduate(?:-program|-admissions)?|phd|research|faculty|news|about)(?:[-/?#]|$)",
            ),
            (
                "weak-primary-heading",
                r"(?i)\b(timeline(?:\s*&\s*requirements)?|graduate program|graduate admissions|ms requirements?|phd requirements?|research|faculty|news)\b",
            ),
            ("overview-only", r"(?i)\boverview\b"),
            (
                "year-specific-requirement-source",
                r"(?i)\b(worksheet|checklist|degree requirements?|major requirements?|graduation requirements?|program requirements?|curriculum|degree sheet|requirement sheet)\b",
            ),
            ("singular-route", r"(?i)\b(?:option|concentration|track)\b"),
            ("plural-route", r"(?i)\b(?:options|concentrations|tracks)\b"),
            (
                "shared-tacoma-catalog",
                r"(?i)//(?:www\.)?washington\.edu/students/gencat/program/",
            ),
            ("linked-document", r"(?i)\.(?:pdf|docx)(?:$|[?#])"),
            ("degree-bsce", r"(?i)\bbsce\b|\bb\.?\s*s\.?\s*c\.?\s*e\.?\b"),
            ("degree-bsn", r"(?i)\bbsn\b|\bb\.?\s*s\.?\s*n\.?\b"),
            ("degree-bm", r"(?i)\bbm\b|\bb\.?\s*m\.?\b|\bbachelor\s+of\s+music\b"),
            ("degree-bs", r"(?i)\bbs\b|\bb\.?\s*s\.?\b|\bbachelor\s+of\s+science\b"),
            ("degree-ba", r"(?i)\bba\b|\bb\.?\s*a\.?\b|\bbachelor\s+of\s+arts\b"),
            (
                "graduate-route",
                r"(?i)\b(?:graduate|masters?|master(?:'s)?|m\.?\s*s\.?|m\.?\s*a\.?|ph\.?\s*d\.?|doctoral|doctor(?:\s+of\s+philosophy)?)\b",
            ),
            (
                "graduate-path",
                r"(?i)/(?:student/)?(?:applied-masters|masters?|graduate|amp)(?:[-/?#]|$)",
            ),
            (
                "undergraduate-route",
                r"(?i)\b(?:undergrad(?:uate)?|bachelor|b\.?\s*s\.?|b\.?\s*a\.?)\b|/undergrad(?:uate)?(?:[-/?#]|$)",
            ),
            ("year", r"(?:^|[^0-9])(20[0-9]{2})(?:$|[^0-9])"),
            (
                "official-pathway-sheet",
                r"(?i)\b(degree sheet|requirement sheet|requirements packet|checklist|worksheet|plan of study|study plan)\b|degreq",
            ),
            ("official-pathway-cue", r"(?i)\b(track|option|route|pathway|concentration|specialization)\b"),
            ("targeted-follow-cue", r"(?i)(?-u:\b)(?:degree sheets?|requirements?|curriculum|worksheets?|checklists?|plans? of study|study plans?|approved courses?|approved electives?|course lists?|tracks?|options?|pathways?|concentrations?|specializations?|catalog|admissions? prerequisites?|prerequisite courses?)(?-u:\b)"),
            ("unrelated-follow-cue", r"(?i)(?-u:\b)(?:faculty|people|staff|directory|news|events?|alumni|donat(?:e|ion|ions)?|giving|research|jobs?|careers?|calendar|parking|transportation|housing|visit|map|library|privacy|accessibility)(?-u:\b)|/(?:faculty|people|staff|directory|news|events?|alumni|donate|giving|research|jobs?|careers?|calendar|parking|transportation|housing|visit|maps?|privacy|accessibility)(?:[/?#]|$)"),
            ("targeted-follow-priority-negative", r"(?i)(?-u:\b)(?:email protection|cdn-cgi|executive|scholarships?)(?-u:\b)"),
            (
                "pathway-hub-cue",
                r"(?i)\b(curriculum|degree requirements?|major requirements?|program requirements?|tracks?|options?|routes?|pathways?|concentrations?|specializations?)\b|/(?:curriculum|requirements?|degree-requirements?|major-requirements?|tracks?|options?|routes?|pathways?|concentrations?|specializations?)(?:[/?#-]|$)",
            ),
            (
                "pathway-hub-terminal-segment",
                r"(?i)^(?:curriculum|requirements?|degree-requirements?|major-requirements?|tracks?|options?|routes?|pathways?|concentrations?|specializations?)$",
            ),
            (
                "pathway-hub-strict-terminal-segment",
                r"(?i)^(?:curriculum|tracks|options|routes|pathways|concentrations|specializations)$",
            ),
            (
                "pathway-hub-strict-label",
                r"(?i)(?-u:\b)(curriculum|tracks|options|routes|pathways|concentrations|specializations)(?-u:\b)",
            ),
            ("pathway-parenthetical", r"\(([^)]+)\)"),
            ("official-pathway-option", r"(?i)(?-u:\b)option(?-u:\b)"),
            (
                "official-pathway-concentration",
                r"(?i)(?-u:\b)concentration(?-u:\b)",
            ),
            ("official-pathway-track", r"(?i)(?-u:\b)track(?-u:\b)"),
            (
                "pathway-hub-document-extension",
                r"(?i)\.(?:html?|php|aspx?|pdf|docx?)$",
            ),
            (
                "pathway-hub-anchor-segment",
                r"(?i)^(?:curriculum|requirements?|degree-requirements?|major-requirements?|tracks?|options?|routes?|pathways?|concentrations?|specializations?)$",
            ),
            (
                "same-program-credential-segment",
                r"(?i)^(?:bachelor|bachelors?|ba|bs|bba|b-a|b-s|major)[-_]",
            ),
            (
                "same-program-terminal-path",
                r"(?i)(?:^|/)(?:admissions?|overview|curriculum|degree-requirements?|major-requirements?|requirements?|prerequisites?|checklist|worksheet|tracks?|options?|routes?|pathways?|concentrations?|specializations?)$",
            ),
            (
                "same-program-replacement-text",
                r"(?i)\b(?:curriculum|worksheet|checklist|degree sheet|requirement sheet|requirements packet|major planning worksheet|program of study|plan of study|study plan)\b",
            ),
            (
                "same-program-replacement-path",
                r"(?i)/(?:requirements?|curriculum|degree-requirements?|major-requirements?|worksheets?|checklists?)(?:[-/?#]|$)",
            ),
            (
                "same-program-document",
                r"(?i)\.(?:pdf|docx)(?:\b|[?#])",
            ),
            (
                "same-program-schedule-exclusion",
                r"(?i)\b(?:sample schedule|four[-\s]?year plan|degree map)\b",
            ),
            (
                "auto-promotion-authority-cue",
                r"(?i)\b(degree requirements?|major requirements?|graduation requirements?|program requirements?|student requirements?|course overview|credit structure|credits?\s*&\s*grade requirements?|curriculum|worksheet|checklist|degree sheet|requirement sheet|requirements packet|major planning worksheet|program of study|plan of study|study plan|degreq)\b|/set/programs/undergrad/|(?:/|#)(?:requirements?|curriculum|degree-requirements?|major-requirements?|worksheets?|checklists?)(?:$|[\s/?#-])|\.(?:pdf|docx)(?:[?#]|$)",
            ),
            (
                "official-approved-course-list",
                r"(?i)\bapproved\b.{0,60}\b(courses?|course list|list)\b|\b(courses?|course list|list)\b.{0,60}\bapproved\b",
            ),
            (
                "official-elective-list",
                r"(?i)\b(?:engineering|technical|departmental|major|science|natural science|approved)?\s*electives?\b.{0,50}\b(courses?|list|options?|page)\b|\b(courses?|list|options?)\b.{0,50}\belectives?\b|/electives?(?:[-/]|$)",
            ),
            (
                "official-upper-division-prerequisite",
                r"(?i)\b(?:upper[-\s]?division|[34]00[-\s]?level|[34]00\s+level)\b.{0,80}\bprereq(?:uisites?)?\b|\bprereq(?:uisites?)?\b.{0,80}\b(?:upper[-\s]?division|[34]00[-\s]?level|[34]00\s+level)\b",
            ),
            (
                "official-non-schedulable-course-list",
                r"(?i)\b(course lists?|list of courses|courses by track|course descriptions?|all courses|course catalog|print courses?|suggested course pathways?|computing specializations?|capstones?)\b|/(?:courses?|course-list|course-lists|print/courses|capstones?|computing-specializations)(?:[-/?#]|$)",
            ),
            (
                "official-admission-prerequisite",
                r"(?i)\b(?:admissions?|admission|apply|application)\b.{0,80}\bprereq(?:uisites?|uisite courses?)\b|\bprereq(?:uisites?|uisite courses?)\b.{0,80}\b(?:admissions?|admission|apply|application)\b",
            ),
            (
                "official-support-cue",
                r"(?i)\b(advising|adviser|advisor|study abroad|support sources?|student resources?|student support|forms?|petitions?|policies|policy[-\s]*(?:procedures?|resources?|forms?)|faq|frequently asked questions)\b",
            ),
            ("official-degree-requirements", r"degree requirements|major requirements|graduation requirements|degree structure|degree sheet|requirement sheet|checklist|requirements packet|degreq"),
            ("official-equivalency", r"equivalency"),
            ("official-availability", r"annual schedule|schedule-and-catalog"),
            ("official-worksheet", r"worksheet"),
            ("official-worksheet-document", r"(?i)(?-u:\b)(?:worksheet|check\s*list|checklist)(?-u:\b)"),
            ("official-catalog", r"catalog"),
            ("official-admissions", r"admission|admissions|apply|application|prerequisite"),
            ("official-curriculum", r"curriculum"),
            ("official-overview", r"overview|undergraduate|program|major"),
            ("official-pdf", r"(?i)\.pdf(?:$|[?#])"),
            ("official-docx", r"(?i)\.docx(?:$|[?#])"),
            (
                "classify-uw-catalog-program",
                r"(?i)//(?:www\.)?washington\.edu/students/gencat/program/",
            ),
            (
                "classify-tacoma-set-undergrad-url",
                r"(?i)//(?:www\.)?tacoma\.uw\.edu/set/programs/undergrad/[^/?#]+/?(?:[?#].*)?$",
            ),
            (
                "classify-contact-url",
                r"(?i)/contact/?(?:[?#].*)?$",
            ),
            (
                "classify-archival",
                r"(?i)(?-u:\b)(?:archive|archived|retired|old requirements?|prior to|pre-20[0-9]{2})(?-u:\b)",
            ),
            (
                "classify-transfer-equivalency",
                r"(?i)(?-u:\b)equivalenc(?:y|ies)(?-u:\b)|/apply/transfer/equivalency-guide/",
            ),
            (
                "classify-grc-source-identity",
                r"(?i)(?-u:\b)(?:green river|grc|associate|ast-?2|mrp)(?-u:\b)",
            ),
            (
                "classify-sample-schedule",
                r"(?i)(?-u:\b)sample (?:schedule|plan)|(?-u:\b)(?:study plan|plan of study)(?-u:\b)",
            ),
            (
                "classify-degree-map",
                r"(?i)(?-u:\b)(?:curriculum map|degree map|four[-\s]?year plan|schedule planning grid|schedule grid|planning grid)(?-u:\b)",
            ),
            (
                "classify-tacoma-requirement",
                r"(?i)(?-u:\b)(?:courses?|curriculum details?|schedule planning|prerequisites?|admission requirements?)(?-u:\b)",
            ),
            (
                "classify-primary-requirement-url",
                r"(?i)(?:/|#)(?:requirements?|degree-requirements?|major-requirements?)(?:$|[\s/?#-])",
            ),
            (
                "classify-admissions-preparation",
                r"(?i)(?-u:\b)(?:admissions?|apply|application|preparation|prerequisites?)(?-u:\b)",
            ),
            (
                "classify-curriculum-fallback",
                r"(?i)(?-u:\b)curriculum(?: map)?(?-u:\b)|(?-u:\b)(?:degree map|four-year plan)(?-u:\b)",
            ),
            (
                "classify-department-fallback",
                r"(?i)(?-u:\b)(?:requirements?|undergraduate|major|program)(?-u:\b)",
            ),
        ]
        .into_iter()
        .map(|(key, pattern)| {
            (
                key,
                Regex::new(pattern).expect("weak-existing-primary regex must compile"),
            )
        })
        .collect()
    })
}

fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64().is_some_and(|number| number != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn array<'a>(value: Option<&'a Value>) -> &'a [Value] {
    value
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn js_string(value: &Value) -> String {
    super::publish_readiness::js_string(value)
}

fn is_ecmascript_whitespace(character: char) -> bool {
    character.is_whitespace() || character == '\u{feff}'
}

fn trim_ecmascript_whitespace(value: &str) -> &str {
    let start = value
        .char_indices()
        .find(|(_, character)| !is_ecmascript_whitespace(*character))
        .map_or(value.len(), |(index, _)| index);
    let end = value
        .char_indices()
        .rev()
        .find(|(_, character)| !is_ecmascript_whitespace(*character))
        .map_or(start, |(index, character)| index + character.len_utf8());
    &value[start..end]
}

fn normalize_discovery_whitespace(value: &str) -> String {
    value
        .split(is_ecmascript_whitespace)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// CJS search slug: stringify nullish values as empty, normalize whitespace, lowercase, then
/// replace every non-ASCII alphanumeric run with one space.
pub fn slugify_for_search(value: Option<&Value>) -> String {
    let text = value
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    normalize_discovery_whitespace(&text)
        .to_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn matches_delimited_slug(text: &str, value: &str, delimiter: char) -> bool {
    let text = trim_ecmascript_whitespace(text);
    let value = trim_ecmascript_whitespace(value);
    if text.is_empty() || value.is_empty() {
        return false;
    }
    let padded_text = format!("{delimiter}{text}{delimiter}");
    let padded_value = format!("{delimiter}{value}{delimiter}");
    padded_text.contains(&padded_value)
}

pub fn matches_space_delimited_slug(text: &str, value: &str) -> bool {
    matches_delimited_slug(text, value, ' ')
}

pub fn matches_hyphen_delimited_slug(text: &str, value: &str) -> bool {
    matches_delimited_slug(text, value, '-')
}

fn texts(values: impl IntoIterator<Item = Value>) -> Vec<String> {
    values
        .into_iter()
        .filter(is_truthy)
        .map(|value| js_string(&value))
        .collect()
}

fn degree_tokens(text: &str) -> HashSet<&'static str> {
    [
        ("bsce", "degree-bsce"),
        ("bsn", "degree-bsn"),
        ("bm", "degree-bm"),
        ("bs", "degree-bs"),
        ("ba", "degree-ba"),
    ]
    .into_iter()
    .filter_map(|(token, pattern)| patterns()[pattern].is_match(text).then_some(token))
    .collect()
}

/// Mirrors the CJS scoring gate: a candidate must expose a degree route and every detected route
/// must be selected by the target.
pub fn has_matching_degree_route(target_text: &str, candidate_text: &str) -> bool {
    let target_degrees = degree_tokens(target_text);
    let candidate_degrees = degree_tokens(candidate_text);
    !target_degrees.is_empty()
        && !candidate_degrees.is_empty()
        && candidate_degrees
            .iter()
            .all(|degree| target_degrees.contains(degree))
}

/// Mirrors discovery's guard against replacing a multi-pathway major with a single-degree page.
pub fn is_single_degree_route_candidate_for_multi_pathway_major(
    target: &Value,
    candidate: &Value,
    candidate_text: &str,
) -> bool {
    if target.get("ownerType").and_then(Value::as_str) != Some("major")
        || target
            .get("pathwayCount")
            .and_then(Value::as_f64)
            .unwrap_or_default()
            < 1.0
    {
        return false;
    }
    let focused_text = texts(
        ["url", "label", "anchorText", "pageTitle"]
            .into_iter()
            .filter_map(|key| candidate.get(key).cloned()),
    )
    .join(" ");
    if degree_tokens(&focused_text).len() == 1 {
        return true;
    }
    degree_tokens(candidate_text).len() == 1
}

/// Mirrors the missing-primary branch of CJS `buildReplacementDecision`.
pub fn build_missing_primary_discovery_decision(
    target: &Value,
    candidates: &[Value],
) -> Option<Value> {
    if target.get("existingPrimaryUrl").is_some_and(is_truthy) {
        return None;
    }
    let mut primary_candidates = candidates
        .iter()
        .filter(|candidate| is_primary_discovery_candidate_eligible_for_target(candidate, target))
        .collect::<Vec<_>>();
    primary_candidates.sort_by(|left, right| compare_scored_discovery_candidates(left, right));
    let top_candidate = primary_candidates.first().copied();
    let suggested = top_candidate.filter(|candidate| {
        candidate
            .get("score")
            .and_then(Value::as_f64)
            .is_some_and(|score| score >= 12.0)
    });
    Some(json!({
        "suggestedPrimary": suggested.cloned().unwrap_or(Value::Null),
        "currentPrimary": null,
        "action": if suggested.is_some() { "add-missing-primary" } else { "no-suggestion" },
        "scoreDelta": null
    }))
}

/// Builds the guarded review outcome used when a higher-scoring single-route page cannot replace a major primary.
pub fn build_multi_pathway_single_route_review_decision(
    target: &Value,
    candidates: &[Value],
) -> Option<Value> {
    let existing_url = target.get("existingPrimaryUrl")?.as_str()?;
    let mut primary_candidates = candidates
        .iter()
        .filter(|candidate| is_primary_discovery_candidate_eligible_for_target(candidate, target))
        .collect::<Vec<_>>();
    primary_candidates.sort_by(|left, right| compare_scored_discovery_candidates(left, right));
    let current_primary = primary_candidates
        .iter()
        .find(|candidate| candidate.get("url").and_then(Value::as_str) == Some(existing_url))
        .copied();
    let best_alternative = primary_candidates
        .iter()
        .find(|candidate| candidate.get("url").and_then(Value::as_str) != Some(existing_url))
        .copied()?;
    let alternative_text = texts(
        ["url", "label", "anchorText", "pageTitle"]
            .into_iter()
            .filter_map(|key| best_alternative.get(key).cloned()),
    )
    .join(" ");
    if !is_single_degree_route_candidate_for_multi_pathway_major(
        target,
        best_alternative,
        &alternative_text,
    ) {
        return None;
    }
    let score_delta = match (
        best_alternative.get("score").and_then(Value::as_f64),
        current_primary.and_then(|candidate| candidate.get("score").and_then(Value::as_f64)),
    ) {
        (Some(alternative), Some(current)) => json!(alternative - current),
        _ => Value::Null,
    };
    let review_candidate = if best_alternative
        .get("score")
        .and_then(Value::as_f64)
        .is_some_and(|score| score >= 12.0)
    {
        best_alternative.clone()
    } else {
        Value::Null
    };
    Some(json!({
        "suggestedPrimary": null,
        "currentPrimary": current_primary.cloned().unwrap_or(Value::Null),
        "action": "keep-existing-primary",
        "scoreDelta": score_delta,
        "reviewCandidate": review_candidate
    }))
}

fn candidate_has_source_kind(candidate: &Value, kind: &str) -> bool {
    array(candidate.get("sourceKinds"))
        .iter()
        .any(|source_kind| source_kind.as_str() == Some(kind))
}

fn search_slug_tokens(value: &str) -> Vec<String> {
    let mut slug = String::new();
    let mut previous_space = true;
    for character in value.to_lowercase().chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
            previous_space = false;
        } else if !previous_space {
            slug.push(' ');
            previous_space = true;
        }
    }
    slug.split_whitespace().map(str::to_string).collect()
}

fn bachelor_route_tokens_from_value(value: &str) -> Vec<HashSet<String>> {
    const DESCRIPTORS: &[&str] = &["arts", "science", "sciences", "music"];
    const BOUNDARIES: &[&str] = &[
        "admission",
        "admissions",
        "application",
        "apply",
        "career",
        "careers",
        "catalog",
        "course",
        "courses",
        "curriculum",
        "degree",
        "degrees",
        "department",
        "faq",
        "home",
        "major",
        "majors",
        "minor",
        "minors",
        "option",
        "options",
        "overview",
        "pathway",
        "prerequisite",
        "program",
        "programs",
        "requirement",
        "requirements",
        "school",
        "students",
        "undergraduate",
        "worksheet",
    ];
    const IGNORED: &[&str] = &[
        "and",
        "the",
        "of",
        "in",
        "for",
        "major",
        "minor",
        "program",
        "degree",
        "degrees",
        "route",
        "option",
        "track",
        "path",
        "pathway",
        "concentration",
        "arts",
        "science",
        "sciences",
        "music",
        "bachelor",
        "bothell",
        "campus",
        "seattle",
        "tacoma",
        "uw",
        "uwb",
        "uwt",
        "washington",
    ];
    let words = search_slug_tokens(value);
    let mut route_sets = Vec::new();
    for (index, word) in words.iter().enumerate() {
        if word.as_str() != "bachelor" {
            continue;
        }
        let mut cursor = index + 1;
        if words.get(cursor).is_some_and(|word| word == "of") {
            cursor += 1;
        }
        if words
            .get(cursor)
            .is_some_and(|word| DESCRIPTORS.contains(&word.as_str()))
        {
            cursor += 1;
            if words.get(cursor).is_some_and(|word| word == "in") {
                cursor += 1;
            }
        }
        for optional in ["degree", "with"] {
            if words.get(cursor).is_some_and(|word| word == optional) {
                cursor += 1;
            }
        }
        if words
            .get(cursor)
            .is_some_and(|word| word == "a" || word == "an")
        {
            cursor += 1;
        }
        for optional in ["major", "in"] {
            if words.get(cursor).is_some_and(|word| word == optional) {
                cursor += 1;
            }
        }
        let mut route_tokens = Vec::new();
        while cursor < words.len() && route_tokens.len() < 6 {
            let token = &words[cursor];
            if BOUNDARIES.contains(&token.as_str()) {
                break;
            }
            if !IGNORED.contains(&token.as_str()) {
                route_tokens.push(token.clone());
            }
            cursor += 1;
        }
        let route_tokens = route_tokens
            .into_iter()
            .filter(|token| token.len() >= 3)
            .collect::<HashSet<_>>();
        if !route_tokens.is_empty() {
            route_sets.push(route_tokens);
        }
    }
    route_sets
}

fn candidate_bachelor_route_token_sets(candidate: &Value) -> Vec<HashSet<String>> {
    let anchor = candidate
        .get("sectionAnchor")
        .filter(|value| !value.is_null())
        .or_else(|| candidate.get("url"))
        .map(js_string)
        .unwrap_or_default();
    let credential_anchor = anchor.to_lowercase().contains("#credential-");
    let mut values = ["url", "label", "anchorText", "linkText", "pageTitle"]
        .into_iter()
        .filter_map(|key| candidate.get(key).cloned())
        .collect::<Vec<_>>();
    if !credential_anchor {
        values.extend(array(candidate.get("pageHeadings")).iter().cloned());
    }
    let mut route_sets = Vec::new();
    let url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    if let Ok(parsed) = url::Url::parse(&url) {
        if let Some(segments) = parsed.path_segments() {
            for segment in segments {
                let normalized = segment.replace(['-', '_'], " ");
                if search_slug_tokens(&normalized)
                    .iter()
                    .any(|token| token == "bachelor")
                {
                    route_sets.extend(bachelor_route_tokens_from_value(&normalized));
                }
            }
        }
    }
    for value in texts(values) {
        route_sets.extend(bachelor_route_tokens_from_value(&value));
    }
    route_sets
}

/// Mirrors CJS's veto when a labeled bachelor's route names a different major identity.
pub fn has_conflicting_bachelor_program_route(target: &Value, candidate: &Value) -> bool {
    const IGNORED: &[&str] = &[
        "and",
        "the",
        "of",
        "in",
        "for",
        "major",
        "minor",
        "program",
        "degree",
        "degrees",
        "route",
        "option",
        "track",
        "path",
        "pathway",
        "concentration",
        "arts",
        "science",
        "sciences",
        "music",
        "bachelor",
        "bothell",
        "campus",
        "seattle",
        "tacoma",
        "uw",
        "uwb",
        "uwt",
        "washington",
    ];
    let target_tokens = texts(
        ["title", "label"]
            .into_iter()
            .filter_map(|key| target.get(key).cloned()),
    )
    .join(" ");
    let target_tokens = search_slug_tokens(&target_tokens)
        .into_iter()
        .filter(|token| token.len() >= 3 && !IGNORED.contains(&token.as_str()))
        .collect::<HashSet<_>>();
    if target_tokens.is_empty() {
        return false;
    }
    candidate_bachelor_route_token_sets(candidate)
        .iter()
        .any(|route| route.iter().all(|token| !target_tokens.contains(token)))
}

fn is_catalog_credential_anchor_candidate(candidate: &Value) -> bool {
    let anchor = candidate
        .get("sectionAnchor")
        .filter(|value| !value.is_null())
        .or_else(|| candidate.get("url"))
        .map(js_string)
        .unwrap_or_default();
    anchor.to_lowercase().contains("#credential-")
}

fn is_catalog_section_anchor_candidate(candidate: &Value) -> bool {
    static GENERAL_CATALOG_ANCHOR: OnceLock<Regex> = OnceLock::new();
    let anchor = candidate
        .get("sectionAnchor")
        .filter(|value| !value.is_null())
        .or_else(|| candidate.get("url"))
        .map(js_string)
        .unwrap_or_default();
    is_catalog_credential_anchor_candidate(candidate)
        || GENERAL_CATALOG_ANCHOR
            .get_or_init(|| {
                Regex::new(r"(?i)#(?:program|credential)-UG-[A-Z0-9-]+")
                    .expect("valid general catalog anchor pattern")
            })
            .is_match(&anchor)
}

/// CJS-local scoring text excludes falsey fields and joins retained values with spaces/newlines.
pub fn build_candidate_local_scoring_text(candidate: &Value) -> String {
    ["url", "label", "anchorText", "linkText", "pageTitle"]
        .into_iter()
        .filter_map(|key| candidate.get(key))
        .filter(|value| is_truthy(value))
        .map(js_string)
        .collect::<Vec<_>>()
        .join(" \n")
}

/// Uses only local candidate fields for catalog anchors; otherwise preserves a non-null supplied
/// combined text, including an explicitly empty string.
pub fn build_candidate_scoring_text(candidate: &Value, combined_text: Option<&str>) -> String {
    let local_text = build_candidate_local_scoring_text(candidate);
    if is_catalog_section_anchor_candidate(candidate) {
        local_text
    } else {
        combined_text.unwrap_or(&local_text).to_string()
    }
}

struct DiscoveryTextScoreRule {
    pattern: Regex,
    score: i32,
    reason: &'static str,
}

fn discovery_text_score_rules()
-> &'static (Vec<DiscoveryTextScoreRule>, Vec<DiscoveryTextScoreRule>) {
    static RULES: OnceLock<(Vec<DiscoveryTextScoreRule>, Vec<DiscoveryTextScoreRule>)> =
        OnceLock::new();
    RULES.get_or_init(|| {
        let build = |rules: &[(&'static str, i32, &'static str)]| {
            rules
                .iter()
                .map(|(pattern, score, reason)| DiscoveryTextScoreRule {
                    pattern: Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
                        pattern,
                    ))
                    .expect("valid CJS discovery score rule"),
                    score: *score,
                    reason,
                })
                .collect()
        };
        let positive = build(&[
            (
                r"\bdegree requirements?\b",
                28,
                "explicit degree-requirements wording",
            ),
            (
                r"\bmajor requirements?\b",
                26,
                "explicit major-requirements wording",
            ),
            (
                r"\bgraduation requirements?\b",
                24,
                "graduation requirements wording",
            ),
            (
                r"\bprogram requirements?\b",
                20,
                "program-requirements wording",
            ),
            (
                r"\bstudent requirements?\b",
                20,
                "student-requirements wording",
            ),
            (
                r"\brequired courses?\b|\blower division courses?\b|\bupper division core\b",
                20,
                "required-courses wording",
            ),
            (
                r"\bcourse overview\b|\bcredit structure\b|\bcredits?(?:[\s\x{FEFF}])*&(?:[\s\x{FEFF}])*grade requirements?\b",
                18,
                "credit-structure wording",
            ),
            (
                r"\bmajor admissions requirements?\b",
                18,
                "major-admissions-requirements wording",
            ),
            (
                r"\bundergraduate program\b",
                16,
                "undergraduate-program wording",
            ),
            (
                r"\bundergraduate major admission\b",
                16,
                "undergraduate-major-admission wording",
            ),
            (r"\bcurriculum\b", 18, "curriculum wording"),
            (
                r"\brequirement sheet\b|\bdegree sheet\b",
                20,
                "requirement-sheet wording",
            ),
            (
                r"\bprogram of study\b|\bchecklist\b",
                16,
                "checklist-style wording",
            ),
            (
                r"\bbachelor of arts\b|\bbachelor of science\b|\bb\.a\.\b|\bb\.s\.\b",
                10,
                "specific bachelor route wording",
            ),
            (
                r"/undergraduate(?:[-/]|$)",
                10,
                "undergraduate path segment",
            ),
            (
                r"(?:/|#)(?:requirements?|degree-requirements?|major-requirements?)(?:$|[\s/?#-\x{FEFF}])",
                10,
                "requirements path segment",
            ),
            (
                r"\.(?:pdf|docx)(?:[?#]|$)",
                6,
                "document degree-sheet candidate",
            ),
        ]);
        let negative = build(&[
            (
                r"\badmissions?\b|\bapply\b|\bapplication\b|\bincoming\b|\bfreshmen\b",
                -26,
                "admissions wording",
            ),
            (
                r"\bequivalency\b|\btransfer\b",
                -24,
                "transfer-equivalency wording",
            ),
            (
                r"\bgraduate\b|\bmasters?\b|\bphd\b|\bdoctoral\b",
                -26,
                "graduate-program wording",
            ),
            (r"\btimeline\b", -24, "timeline wording"),
            (r"\badvising\b|\badvisor\b", -10, "advising wording"),
            (
                r"\bregistrar\b|\bgeneral education\b",
                -18,
                "generic campus requirements wording",
            ),
            (r"\boverview\b", -8, "overview wording"),
            (
                r"\bfaculty\b|\bpeople\b|\bnews\b|\bresearch\b",
                -20,
                "non-degree content wording",
            ),
            (
                r"\bfaq\b|\bevent\b|\bregister\b|\bworkshop\b",
                -20,
                "event or FAQ wording",
            ),
            (r"\bcapstone\b|\bproject\b", -8, "capstone-only wording"),
            (
                r"directory\.tacoma\.uw\.edu",
                -30,
                "campus directory page is not a degree-requirements source",
            ),
            (r"\bpage not found\b", -40, "page-not-found response"),
        ]);
        (positive, negative)
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryTextScore {
    pub score: i32,
    pub reasons: Vec<String>,
}

/// Scores CJS positive and negative wording rules in their original order, deduplicating reasons.
pub fn score_discovery_text_cues(text: &str) -> DiscoveryTextScore {
    let (positive, negative) = discovery_text_score_rules();
    let mut result = DiscoveryTextScore {
        score: 0,
        reasons: Vec::new(),
    };
    let lowercase_text = text.to_lowercase();
    for rule in positive.iter().chain(negative) {
        if rule.pattern.is_match(&lowercase_text) {
            result.score += rule.score;
            if !result.reasons.iter().any(|reason| reason == rule.reason) {
                result.reasons.push(rule.reason.to_string());
            }
        }
    }
    result
}

fn strip_discovery_degree_markers(value: &str) -> String {
    static PARENTHETICAL_MARKER: OnceLock<Regex> = OnceLock::new();
    static STANDALONE_MARKER: OnceLock<Regex> = OnceLock::new();
    let parenthetical = PARENTHETICAL_MARKER.get_or_init(|| {
        Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
            r"(?i)\([^)]*\b(?:b\.?\s*a\.?|b\.?\s*s\.?|b\.?\s*m\.?|bsn|bsce)\b[^)]*\)",
        ))
        .expect("valid degree-marker parenthetical")
    });
    let standalone = STANDALONE_MARKER.get_or_init(|| {
        Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
            r"(?i)\b(?:b\.?\s*a\.?|b\.?\s*s\.?|b\.?\s*m\.?|bsn|bsce)\b",
        ))
        .expect("valid degree-marker pattern")
    });
    let without_parenthetical = parenthetical.replace_all(value, " ");
    normalize_discovery_whitespace(&standalone.replace_all(&without_parenthetical, " "))
}

fn build_discovery_identity_tokens(value: &str) -> Vec<String> {
    const STOP_TOKENS: &[&str] = &[
        "and",
        "the",
        "of",
        "in",
        "for",
        "major",
        "minor",
        "program",
        "degree",
        "degrees",
        "route",
        "option",
        "track",
        "path",
        "pathway",
        "concentration",
    ];
    let slug = slugify_for_search(Some(&Value::String(strip_discovery_degree_markers(value))));
    let mut tokens = slug
        .split(' ')
        .filter(|token| token.len() >= 2 && !STOP_TOKENS.contains(token))
        .map(str::to_string)
        .collect::<Vec<_>>();
    tokens.sort();
    tokens.dedup();
    tokens
}

fn identity_token_variants(token: &str) -> Vec<String> {
    let mut variants = vec![token.to_string()];
    let variants_by_token: &[(&str, &[&str])] = &[
        ("africa", &["african"]),
        ("african", &["africa"]),
        ("america", &["american"]),
        ("american", &["america"]),
        ("asia", &["asian"]),
        ("asian", &["asia"]),
        ("canada", &["canadian"]),
        ("canadian", &["canada"]),
        ("china", &["chinese"]),
        ("chinese", &["china"]),
        ("europe", &["european"]),
        ("european", &["europe"]),
        ("japan", &["japanese"]),
        ("japanese", &["japan"]),
        ("korea", &["korean"]),
        ("korean", &["korea"]),
    ];
    if let Some((_, values)) = variants_by_token.iter().find(|(key, _)| *key == token) {
        variants.extend(values.iter().map(|value| value.to_string()));
    }
    if token.ends_with("ies") && token.len() > 4 {
        variants.push(format!("{}y", &token[..token.len() - 3]));
    }
    if token.ends_with('s') && token.len() > 3 {
        variants.push(token[..token.len() - 1].to_string());
    }
    variants.sort();
    variants.dedup();
    variants
}

fn url_identity_path_slug(url: &str) -> String {
    Url::parse(url)
        .ok()
        .map(|parsed| {
            parsed
                .path_segments()
                .into_iter()
                .flatten()
                .filter(|segment| !segment.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .map(|path| build_discovery_identity_tokens(&path).join("-"))
        .unwrap_or_default()
}

fn identity_overlap_score(
    identity_value: &str,
    candidate: &Value,
    combined_text: Option<&str>,
) -> i32 {
    let tokens = build_discovery_identity_tokens(identity_value);
    if tokens.is_empty() {
        return 0;
    }
    let identity_slug = tokens.join("-");
    let url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let path_slug = url_identity_path_slug(&url);
    let candidate_identity_text = slugify_for_search(Some(&Value::String(
        build_candidate_scoring_text(candidate, combined_text),
    )));
    let matched_token_count = tokens
        .iter()
        .filter(|token| {
            identity_token_variants(token)
                .iter()
                .any(|variant| matches_space_delimited_slug(&candidate_identity_text, variant))
        })
        .count();
    let mut score = ((matched_token_count * 70) as f64 / tokens.len() as f64).round() as i32;
    if !identity_slug.is_empty() && matches_hyphen_delimited_slug(&path_slug, &identity_slug) {
        score += 30;
    } else if tokens.len() == 1 && path_slug.split('-').any(|part| part == tokens[0]) {
        score += 20;
    }
    let acronym = tokens
        .iter()
        .filter_map(|token| token.chars().next())
        .collect::<String>();
    if acronym.len() >= 3
        && candidate_identity_text
            .split(' ')
            .any(|part| part == acronym)
    {
        score += 20;
    }
    score.min(100)
}

/// CJS pathway identity score is the maximum of whole-page, local-link, and catalog-route evidence.
pub fn score_discovery_pathway_identity(
    target: &Value,
    candidate: &Value,
    combined_text: Option<&str>,
) -> i32 {
    let major_title = target
        .get("title")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let pathway_label = target
        .get("label")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let pathway_label = normalize_discovery_whitespace(&pathway_label);
    if pathway_label.is_empty() || pathway_label == normalize_discovery_whitespace(&major_title) {
        return 0;
    }
    let whole_page_score = identity_overlap_score(&pathway_label, candidate, combined_text);
    let local_text = ["url", "label", "anchorText", "linkText"]
        .into_iter()
        .filter_map(|key| candidate.get(key))
        .filter(|value| is_truthy(value))
        .map(js_string)
        .collect::<Vec<_>>()
        .join(" ");
    let local_score = identity_overlap_score(&pathway_label, candidate, Some(&local_text));
    let pathway_tokens = build_discovery_identity_tokens(&pathway_label)
        .into_iter()
        .filter(|token| {
            token.len() >= 3
                && ![
                    "arts",
                    "science",
                    "sciences",
                    "music",
                    "bachelor",
                    "bothell",
                    "campus",
                    "seattle",
                    "tacoma",
                    "uw",
                    "uwb",
                    "uwt",
                    "washington",
                ]
                .contains(&token.as_str())
        })
        .collect::<Vec<_>>();
    let credential_text = ["label", "anchorText", "linkText"]
        .into_iter()
        .filter_map(|key| candidate.get(key))
        .filter(|value| is_truthy(value))
        .map(js_string)
        .collect::<Vec<_>>()
        .join(" ");
    let credential_route_score = if Regex::new(
        &super::requirement_shape::js_regex_compatibility_pattern(r"(?i)\bbachelor\b"),
    )
    .expect("valid bachelor credential cue")
    .is_match(&credential_text)
    {
        let route_suffix = credential_text
            .rsplit_once(':')
            .map(|(_, route)| route)
            .unwrap_or("");
        let route_tokens = build_discovery_identity_tokens(route_suffix)
            .into_iter()
            .collect::<HashSet<_>>();
        if !pathway_tokens.is_empty()
            && pathway_tokens
                .iter()
                .all(|token| route_tokens.contains(token))
        {
            100
        } else {
            0
        }
    } else {
        0
    };
    whole_page_score
        .max(local_score)
        .max(credential_route_score)
}

fn build_qualified_route_identity_slug(value: &str) -> String {
    let normalized = strip_discovery_degree_markers(value);
    let route_parts = normalized.split(':').skip(1).collect::<Vec<_>>();
    build_discovery_identity_tokens(&route_parts.join(" ")).join("-")
}

fn url_path_identity_slugs(url: &str) -> (String, String) {
    let Ok(parsed) = Url::parse(url) else {
        return (String::new(), String::new());
    };
    let segments = parsed
        .path_segments()
        .into_iter()
        .flatten()
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();
    let full = build_discovery_identity_tokens(&segments.join(" ")).join("-");
    let last = segments
        .last()
        .map(|segment| build_discovery_identity_tokens(segment).join("-"))
        .unwrap_or_default();
    (full, last)
}

fn identity_tokens_match_text(tokens: &[String], text: &str) -> bool {
    !tokens.is_empty()
        && tokens.iter().all(|token| {
            identity_token_variants(token)
                .iter()
                .any(|variant| matches_space_delimited_slug(text, variant))
        })
}

fn identity_acronym_matches_text(tokens: &[String], text: &str) -> bool {
    let acronym = tokens
        .iter()
        .filter_map(|token| token.chars().next())
        .collect::<String>();
    acronym.len() >= 3 && text.split(' ').any(|part| part == acronym)
}

fn catalog_credential_route_tokens(candidate: &Value) -> HashSet<String> {
    let credential_text = ["label", "anchorText", "linkText"]
        .into_iter()
        .filter_map(|key| candidate.get(key))
        .filter(|value| is_truthy(value))
        .map(js_string)
        .collect::<Vec<_>>()
        .join(" ");
    if !Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
        r"(?i)\bbachelor\b",
    ))
    .expect("valid bachelor-route cue")
    .is_match(&credential_text)
    {
        return HashSet::new();
    }
    credential_text
        .rsplit_once(':')
        .map(|(_, route)| build_discovery_identity_tokens(route).into_iter().collect())
        .unwrap_or_default()
}

fn has_conflicting_catalog_credential_route(pathway_label: &str, candidate: &Value) -> bool {
    let pathway_tokens = build_discovery_identity_tokens(pathway_label)
        .into_iter()
        .filter(|token| {
            token.len() >= 3
                && ![
                    "arts",
                    "science",
                    "sciences",
                    "music",
                    "bachelor",
                    "bothell",
                    "campus",
                    "seattle",
                    "tacoma",
                    "uw",
                    "uwb",
                    "uwt",
                    "washington",
                ]
                .contains(&token.as_str())
        })
        .collect::<Vec<_>>();
    let route_tokens = catalog_credential_route_tokens(candidate);
    !pathway_tokens.is_empty()
        && !route_tokens.is_empty()
        && !pathway_tokens
            .iter()
            .all(|token| route_tokens.contains(token))
}

/// CJS durable identity threshold used to calibrate high confidence.
pub fn has_durable_high_confidence_owner_identity(
    target: &Value,
    matched_keyword_count: usize,
    identity_match_score: i32,
    has_pathway_specific_evidence: bool,
) -> bool {
    const STOP_TOKENS: &[&str] = &[
        "and",
        "the",
        "of",
        "in",
        "for",
        "major",
        "minor",
        "program",
        "degree",
        "degrees",
        "route",
        "option",
        "track",
        "path",
        "pathway",
        "concentration",
    ];
    let meaningful_tokens = array(target.get("keywordTokens"))
        .iter()
        .filter_map(Value::as_str)
        .filter(|token| token.len() >= 4 && !STOP_TOKENS.contains(token))
        .count();
    if meaningful_tokens <= 1 {
        return matched_keyword_count >= meaningful_tokens || identity_match_score >= 24;
    }
    has_pathway_specific_evidence
        || identity_match_score >= 24
        || matched_keyword_count >= 3.min(meaningful_tokens)
}

/// CJS confidence calibration preserves score thresholds and the pathway-specific dampening rule.
pub fn calibrate_discovery_confidence(
    target: &Value,
    source_role: &str,
    score: i32,
    broad_department_misses_selected_pathway: bool,
    has_pathway_specific_evidence: bool,
    has_durable_owner_identity: Option<bool>,
) -> &'static str {
    let base_confidence = if score >= 28 {
        "high"
    } else if score >= 12 {
        "medium"
    } else {
        "low"
    };
    if base_confidence != "high" {
        return base_confidence;
    }
    if has_durable_owner_identity == Some(false) {
        return "medium";
    }
    if target.get("ownerType").and_then(Value::as_str) == Some("pathway")
        && target.get("pathwayId").is_some_and(is_truthy)
        && source_role == "department-requirements"
        && broad_department_misses_selected_pathway
        && !has_pathway_specific_evidence
    {
        return "medium";
    }
    base_confidence
}

/// CJS catalog-credential boost requires an undergraduate catalog URL and both degree and major cues.
pub fn has_selected_undergraduate_catalog_major_credential(
    target: &Value,
    candidate: &Value,
    candidate_identity_text: &str,
) -> bool {
    if target.get("ownerType").and_then(Value::as_str) != Some("major")
        || !patterns()["classify-uw-catalog-program"].is_match(
            &candidate
                .get("url")
                .filter(|value| !value.is_null())
                .map(js_string)
                .unwrap_or_default(),
        )
        || !Regex::new(r"(?i)\bbachelor (?:of )?(?:arts|science|music)\b")
            .expect("valid bachelor credential cue")
            .is_match(candidate_identity_text)
        || !Regex::new(r"(?i)\bmajor\b")
            .expect("valid major cue")
            .is_match(candidate_identity_text)
    {
        return false;
    }
    let keywords = array(target.get("keywordTokens"));
    keywords.iter().any(|keyword| {
        let Some(keyword) = keyword.as_str() else {
            return false;
        };
        if keyword.len() < 4
            || [
                "and",
                "the",
                "of",
                "in",
                "for",
                "major",
                "minor",
                "program",
                "degree",
                "degrees",
                "route",
                "option",
                "track",
                "path",
                "pathway",
                "concentration",
            ]
            .contains(&keyword)
        {
            return false;
        }
        identity_token_variants(keyword)
            .iter()
            .any(|variant| matches_space_delimited_slug(candidate_identity_text, variant))
    })
}

/// Full Rust port of the CJS candidate scorer used by source replacement selection.
pub fn score_discovery_candidate(target: &Value, candidate: &Value) -> Value {
    if let Some(veto) = build_discovery_candidate_veto(target, candidate) {
        return veto;
    }
    let combined_text = candidate_combined_scoring_text(candidate);
    let candidate_scoring_text =
        build_candidate_scoring_text(candidate, Some(&combined_text)).to_lowercase();
    let mut source_role = classify_source_discovery_role(candidate);
    let tacoma_override =
        is_uw_tacoma_set_program_requirement_candidate(target, candidate, &combined_text);
    if tacoma_override {
        source_role = "primary-degree-requirements";
    }
    let zero_course_replacement = is_same_program_zero_course_replacement_candidate(
        target,
        candidate,
        source_role,
        &combined_text,
    );
    let pathway_hub_child = is_same_program_pathway_hub_child_source_candidate(
        target,
        candidate,
        source_role,
        &combined_text,
    );
    if zero_course_replacement || pathway_hub_child {
        source_role = "primary-degree-requirements";
    }
    let pathway_identity_primary =
        is_pathway_identity_primary_page(target, candidate, source_role, &combined_text);
    if pathway_identity_primary {
        source_role = "primary-degree-requirements";
    }

    let role_score = score_discovery_source_role(source_role);
    let text_score = score_discovery_text_cues(&candidate_scoring_text);
    let identity_match = score_discovery_identity_match(target, candidate, &candidate_scoring_text);
    let identity_score = identity_match
        .get("score")
        .and_then(Value::as_i64)
        .unwrap_or_default() as i32;
    let identity_pathway_match = identity_match
        .get("pathwayIdentityMatched")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let identity_reasons = identity_match
        .get("reasons")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect::<Vec<_>>();
    let route_score =
        score_discovery_route_cues(target, candidate, source_role, &candidate_scoring_text);
    let candidate_identity_slug =
        slugify_for_search(Some(&Value::String(candidate_scoring_text.clone())));
    let selected_catalog_major = has_selected_undergraduate_catalog_major_credential(
        target,
        candidate,
        &candidate_identity_slug,
    );
    let provenance_score = score_discovery_candidate_provenance(target, candidate);
    let year_info = build_candidate_year_info(candidate);
    let latest_candidate_year = year_info.get("latestDetectedYear").and_then(Value::as_f64);
    let title = target
        .get("title")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let label = target
        .get("label")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let target_identity_text = format!("{title} {label}");
    let selected_degree_route_matches =
        has_matching_degree_route(&target_identity_text, &candidate_scoring_text);
    let mut score = role_score.score as f64
        + text_score.score as f64
        + identity_score as f64
        + route_score.score as f64
        + if selected_catalog_major { 16.0 } else { 0.0 }
        + provenance_score.score as f64;
    let mut reasons = Vec::new();
    reasons.extend(role_score.reasons);
    reasons.extend(text_score.reasons);
    reasons.extend(identity_reasons);
    reasons.extend(route_score.reasons);
    reasons.extend(provenance_score.reasons);
    if tacoma_override {
        score += 120.0;
        reasons.push(
            "UW Tacoma SET undergraduate program page matches the selected major".to_string(),
        );
    }
    let mut has_pathway_specific_evidence =
        route_score.has_pathway_specific_evidence || identity_pathway_match;
    if pathway_identity_primary {
        score += 18.0;
        has_pathway_specific_evidence = true;
        reasons
            .push("pathway-specific official child page matches the selected pathway".to_string());
    }
    if zero_course_replacement {
        score += 22.0;
        reasons
            .push("same-program requirement source can replace a zero-course primary".to_string());
        if Regex::new(r"(?i)\bcurriculum\b|/curriculum(?:[/?#]|$)")
            .expect("valid curriculum-child cue")
            .is_match(&combined_text)
        {
            reasons.push(
                "same-program curriculum child can replace a zero-course overview primary"
                    .to_string(),
            );
        }
    }
    if pathway_hub_child {
        score += 20.0;
        has_pathway_specific_evidence = true;
        reasons.push(
            "same-program option/concentration child source matches the selected pathway"
                .to_string(),
        );
    }
    if selected_catalog_major {
        reasons
            .push("official catalog credential names the selected undergraduate major".to_string());
    }

    let reevaluation_context = target.get("reevaluationContext").unwrap_or(&Value::Null);
    let current_source_latest_year = reevaluation_context
        .get("currentSourceLatestYear")
        .and_then(Value::as_f64)
        .filter(|year| year.is_finite());
    let candidate_url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let existing_primary_url = target
        .get("existingPrimaryUrl")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let existing_primary_host = hostname_or_empty(&existing_primary_url);
    let candidate_host = hostname_or_empty(&candidate_url);
    if let (Some(current_year), Some(candidate_year)) =
        (current_source_latest_year, latest_candidate_year)
    {
        if candidate.get("url") != target.get("existingPrimaryUrl")
            && !existing_primary_host.is_empty()
            && !candidate_host.is_empty()
            && existing_primary_host == candidate_host
            && !has_conflicting_degree_route_text(target, &combined_text)
            && !has_conflicting_bachelor_program_route(target, candidate)
        {
            let year_delta = candidate_year - current_year;
            if year_delta > 0.0 {
                score += (6.0 + year_delta * 2.0).min(12.0);
                reasons.push(format!(
                    "more current year signal than current primary ({} vs {})",
                    candidate_year, current_year
                ));
            } else if year_delta < 0.0 {
                score -= (year_delta.abs() * 2.0).min(6.0);
                reasons.push(format!(
                    "older year signal than current primary ({} vs {})",
                    candidate_year, current_year
                ));
            }
        }
    }

    let major_phrase = slugify_for_search(target.get("title"));
    let scoring_identity_text =
        slugify_for_search(Some(&Value::String(candidate_scoring_text.clone())));
    if !major_phrase.is_empty()
        && matches_space_delimited_slug(&scoring_identity_text, &major_phrase)
    {
        score += 10.0;
        reasons.push("explicitly names the selected major".to_string());
    }
    let label_phrase = slugify_for_search(target.get("label"));
    if !label_phrase.is_empty()
        && label_phrase != major_phrase
        && matches_space_delimited_slug(&scoring_identity_text, &label_phrase)
    {
        score += 6.0;
        has_pathway_specific_evidence = true;
        reasons.push("explicitly names the selected pathway or route".to_string());
    }
    let broad_department_misses_selected_pathway =
        route_score.broad_department_misses_selected_pathway;
    let keywords = array(target.get("keywordTokens"));
    let mut matched_keyword_count = 0usize;
    for keyword in keywords.iter().filter_map(Value::as_str) {
        if identity_token_variants(keyword)
            .iter()
            .any(|variant| matches_space_delimited_slug(&scoring_identity_text, variant))
        {
            matched_keyword_count += 1;
            score += 2.0;
            reasons.push(format!("matches major keyword \"{keyword}\""));
        }
    }
    if matched_keyword_count == 0 {
        score -= 14.0;
        reasons.push("does not clearly mention the selected major".to_string());
    } else if matched_keyword_count >= 2 {
        score += 4.0;
        reasons.push("matches multiple major keywords".to_string());
    }
    if candidate.get("pageTitle").is_some_and(is_truthy)
        && candidate.get("pageTitle") != candidate.get("label")
    {
        score += 1.0;
        reasons.push("page title fetched successfully".to_string());
    }

    let page_heading_text = array(candidate.get("pageHeadings"))
        .iter()
        .filter(|value| is_truthy(value))
        .map(js_string)
        .collect::<Vec<_>>()
        .join(" \n");
    let durable_owner_identity = has_durable_high_confidence_owner_identity(
        target,
        matched_keyword_count,
        identity_score,
        has_pathway_specific_evidence,
    ) || (source_role == "primary-degree-requirements"
        && selected_degree_route_matches
        && (matched_keyword_count >= 2
            || (matched_keyword_count >= 1
                && patterns()["classify-primary-requirement-url"].is_match(&candidate_url)
                && is_same_department_url(
                    &candidate
                        .get("sourcePageUrl")
                        .filter(|value| !value.is_null())
                        .map(js_string)
                        .unwrap_or_default(),
                    &candidate_url,
                )))
        && (patterns()["auto-promotion-authority-cue"].is_match(&candidate_scoring_text)
            || patterns()["auto-promotion-authority-cue"].is_match(&page_heading_text)));
    let confidence = calibrate_discovery_confidence(
        target,
        source_role,
        score as i32,
        broad_department_misses_selected_pathway,
        has_pathway_specific_evidence,
        Some(durable_owner_identity),
    );
    reasons.sort_by(|left, right| {
        left.to_lowercase()
            .cmp(&right.to_lowercase())
            .then_with(|| right.cmp(left))
    });
    reasons.dedup();
    let score_value = if score.fract() == 0.0 {
        json!(score as i64)
    } else {
        json!(score)
    };
    let metadata = discovery_source_role_metadata(source_role);
    json!({
        "score":score_value,
        "confidence":confidence,
        "sourceRole":source_role,
        "sourceRoleStatus":metadata["status"],
        "parserType":discovery_parser_type(candidate, source_role),
        "canCreateSchedulableRows":metadata["canCreateSchedulableRows"],
        "reasons":reasons,
        "detectedYears":year_info["detectedYears"],
        "latestDetectedYear":year_info["latestDetectedYear"]
    })
}

/// Ports CJS scoreIdentityMatch, including route conflicts, URL identities, acronym matches, and verification weight.
pub fn score_discovery_identity_match(
    target: &Value,
    candidate: &Value,
    combined_text: &str,
) -> Value {
    let comparison_text = build_candidate_scoring_text(candidate, Some(combined_text));
    let candidate_identity_text = slugify_for_search(Some(&Value::String(comparison_text.clone())));
    let title = target
        .get("title")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let label = target
        .get("label")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let owner_tokens = build_discovery_identity_tokens(&title);
    let label_tokens = build_discovery_identity_tokens(&label);
    let owner_slug = owner_tokens.join("-");
    let label_slug = label_tokens.join("-");
    let owner_route_slug = build_qualified_route_identity_slug(&title);
    let label_route_slug = build_qualified_route_identity_slug(&label);
    let (full_path_slug, last_path_slug) = url_path_identity_slugs(
        &candidate
            .get("url")
            .filter(|value| !value.is_null())
            .map(js_string)
            .unwrap_or_default(),
    );
    let owner_slug_in_path =
        !owner_slug.is_empty() && matches_hyphen_delimited_slug(&full_path_slug, &owner_slug);
    let label_slug_in_path =
        !label_slug.is_empty() && matches_hyphen_delimited_slug(&full_path_slug, &label_slug);
    let route_slug_in_path = (!owner_route_slug.is_empty()
        && matches_hyphen_delimited_slug(&full_path_slug, &owner_route_slug))
        || (!label_route_slug.is_empty()
            && matches_hyphen_delimited_slug(&full_path_slug, &label_route_slug));
    let single_owner_token_exact_path =
        owner_tokens.len() == 1 && last_path_slug == owner_tokens[0];
    let single_label_token_exact_path =
        label_tokens.len() == 1 && last_path_slug == label_tokens[0];
    let owner_tokens_matched = identity_tokens_match_text(&owner_tokens, &candidate_identity_text);
    let label_tokens_matched = identity_tokens_match_text(&label_tokens, &candidate_identity_text);
    let owner_acronym_matched =
        identity_acronym_matches_text(&owner_tokens, &candidate_identity_text);
    let label_acronym_matched =
        identity_acronym_matches_text(&label_tokens, &candidate_identity_text);
    let owner_type = target
        .get("ownerType")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let target_text = ["title", "label"]
        .into_iter()
        .filter_map(|key| target.get(key))
        .filter(|value| is_truthy(value))
        .map(js_string)
        .collect::<Vec<_>>()
        .join(" ");
    let target_degrees = degree_tokens(&target_text);
    let candidate_degrees = degree_tokens(&comparison_text);
    let conflicting_route = !target_degrees.is_empty()
        && !candidate_degrees.is_empty()
        && candidate_degrees
            .iter()
            .any(|degree| !target_degrees.contains(degree));
    let conflicting_route = conflicting_route
        || has_conflicting_bachelor_program_route(target, candidate)
        || (owner_type == "pathway" && has_conflicting_catalog_credential_route(&label, candidate));
    let mut score = 0;
    let mut reasons = Vec::new();
    let mut pathway_identity_matched = false;
    if conflicting_route {
        score -= 18;
        reasons.push("candidate appears to describe a different degree route".to_string());
    }
    let credential_route_tokens = if owner_type == "pathway" {
        catalog_credential_route_tokens(candidate)
    } else {
        HashSet::new()
    };
    let credential_pathway_tokens = build_discovery_identity_tokens(&label)
        .into_iter()
        .filter(|token| {
            token.len() >= 3
                && ![
                    "arts",
                    "science",
                    "sciences",
                    "music",
                    "bachelor",
                    "bothell",
                    "campus",
                    "seattle",
                    "tacoma",
                    "uw",
                    "uwb",
                    "uwt",
                    "washington",
                ]
                .contains(&token.as_str())
        })
        .collect::<Vec<_>>();
    let credential_route_score = if !credential_pathway_tokens.is_empty()
        && !credential_route_tokens.is_empty()
        && credential_pathway_tokens
            .iter()
            .all(|token| credential_route_tokens.contains(token))
    {
        100
    } else {
        0
    };
    if credential_route_score >= 100 {
        score += 64;
        pathway_identity_matched = true;
        reasons.push("official catalog credential names the selected pathway".to_string());
    } else if owner_type == "pathway" && (label_slug_in_path || single_label_token_exact_path) {
        score += 34;
        pathway_identity_matched = true;
        reasons.push("official source path matches the selected pathway".to_string());
    } else if owner_type == "major" && route_slug_in_path {
        score += 32;
        reasons.push("official source path matches the selected major".to_string());
    } else if owner_slug_in_path || single_owner_token_exact_path {
        score += 32;
        reasons.push("official source path matches the selected major".to_string());
    } else if owner_type == "pathway" && label_tokens.len() >= 2 && label_tokens_matched {
        score += 26;
        pathway_identity_matched = true;
        reasons.push("official source text matches the selected pathway".to_string());
    } else if owner_type == "pathway" && label_acronym_matched {
        score += 32;
        pathway_identity_matched = true;
        reasons.push("official source acronym matches the selected pathway".to_string());
    } else if owner_tokens.len() >= 2 && owner_tokens_matched {
        score += 32;
        reasons.push("official source text matches the selected major".to_string());
    } else if owner_acronym_matched {
        score += 32;
        reasons.push("official source acronym matches the selected major".to_string());
    }
    if score >= 24
        && matches!(
            candidate.get("sourceKind").and_then(Value::as_str),
            Some("official-link" | "targeted-official-candidate")
        )
    {
        score += 6;
        reasons.push("verified against an official source candidate".to_string());
    }
    json!({"score":score, "reasons":reasons, "pathwayIdentityMatched":pathway_identity_matched})
}

fn same_program_discovery_path_prefix(url: &str) -> String {
    let Ok(parsed) = Url::parse(url) else {
        return String::new();
    };
    let segments = parsed
        .path_segments()
        .into_iter()
        .flatten()
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();
    if let Some(index) = segments
        .iter()
        .position(|segment| patterns()["same-program-credential-segment"].is_match(segment))
    {
        return format!("/{}", segments[..=index].join("/"));
    }
    let pathname = parsed.path().trim_end_matches('/');
    if patterns()["same-program-terminal-path"].is_match(pathname) {
        return pathname
            .rsplit_once('/')
            .map(|(prefix, _)| prefix.to_string())
            .unwrap_or_default();
    }
    pathname.to_string()
}

/// Mirrors CJS child/sibling matching after reducing credential and terminal route URLs to a program prefix.
pub fn is_same_program_child_or_sibling_page(base_url: &str, candidate_url: &str) -> bool {
    let (Ok(base), Ok(candidate)) = (Url::parse(base_url), Url::parse(candidate_url)) else {
        return false;
    };
    if base.origin() != candidate.origin() {
        return false;
    }
    let base_prefix = same_program_discovery_path_prefix(base.as_str())
        .trim_end_matches('/')
        .to_string();
    let candidate_path = candidate.path().trim_end_matches('/');
    if !base_prefix.is_empty()
        && base_prefix != "/"
        && candidate_path != base_prefix
        && candidate_path.starts_with(&format!("{base_prefix}/"))
    {
        return true;
    }
    let candidate_prefix = same_program_discovery_path_prefix(candidate.as_str())
        .trim_end_matches('/')
        .to_string();
    !base_prefix.is_empty()
        && !candidate_prefix.is_empty()
        && base_prefix != "/"
        && base_prefix == candidate_prefix
        && base.path().trim_end_matches('/') != candidate.path().trim_end_matches('/')
}

fn has_zero_parsed_course_reevaluation_signal(target: &Value) -> bool {
    if let Some(value) = target
        .pointer("/reevaluationContext/parsedUwCourseCodeCount")
        .and_then(Value::as_f64)
    {
        return value == 0.0;
    }
    array(target.get("reevaluationSignals"))
        .iter()
        .any(|signal| {
            signal
                .get("code")
                .filter(|value| !value.is_null())
                .map(js_string)
                .as_deref()
                == Some("no-parsed-uw-course-codes")
        })
}

fn is_zero_course_primary_with_requirement_cues(target: &Value) -> bool {
    target.get("analysisMode").and_then(Value::as_str) == Some("weak-existing-primary")
        && target.get("existingPrimaryUrl").is_some_and(is_truthy)
        && has_zero_parsed_course_reevaluation_signal(target)
        && (target
            .pointer("/reevaluationContext/hasStrongRequirementCue")
            .and_then(Value::as_bool)
            == Some(true)
            || array(target.get("reevaluationSignals"))
                .iter()
                .any(|signal| {
                    signal
                        .get("code")
                        .filter(|value| !value.is_null())
                        .map(js_string)
                        .as_deref()
                        == Some("no-parsed-uw-course-codes")
                }))
}

fn has_conflicting_degree_route_text(target: &Value, candidate_text: &str) -> bool {
    let target_text = ["title", "label"]
        .into_iter()
        .filter_map(|key| target.get(key))
        .filter(|value| is_truthy(value))
        .map(js_string)
        .collect::<Vec<_>>()
        .join(" ");
    let target_degrees = degree_tokens(&target_text);
    let candidate_degrees = degree_tokens(candidate_text);
    !target_degrees.is_empty()
        && !candidate_degrees.is_empty()
        && candidate_degrees
            .iter()
            .any(|degree| !target_degrees.contains(degree))
}

fn has_same_program_replacement_requirement_cue(combined_text: &str) -> bool {
    patterns()["primary-requirement-cue"].is_match(combined_text)
        || patterns()["official-pathway-sheet"].is_match(combined_text)
        || patterns()["same-program-replacement-text"].is_match(combined_text)
        || patterns()["same-program-replacement-path"].is_match(combined_text)
        || patterns()["same-program-document"].is_match(combined_text)
}

/// CJS pathways may promote a scoped child/sibling found through an official pathway hub.
pub fn is_same_program_pathway_hub_child_source_candidate(
    target: &Value,
    candidate: &Value,
    source_role: &str,
    combined_text: &str,
) -> bool {
    if target.get("ownerType").and_then(Value::as_str) != Some("pathway")
        || !target.get("pathwayId").is_some_and(is_truthy)
        || ![
            "primary-degree-requirements",
            "department-requirements",
            "pathway-degree-sheet",
            "curriculum-map",
            "ignored",
        ]
        .contains(&source_role)
        || patterns()["official-admission-prerequisite"].is_match(combined_text)
        || patterns()["official-support-cue"].is_match(combined_text)
        || patterns()["official-approved-course-list"].is_match(combined_text)
        || patterns()["official-elective-list"].is_match(combined_text)
        || patterns()["same-program-schedule-exclusion"].is_match(combined_text)
    {
        return false;
    }
    let candidate_url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let same_program_hub_path = ["sourcePageUrl", "discoveredFromUrl"]
        .into_iter()
        .filter_map(|key| candidate.get(key))
        .chain(std::iter::once(
            target.get("existingPrimaryUrl").unwrap_or(&Value::Null),
        ))
        .filter(|value| is_truthy(value))
        .map(js_string)
        .any(|base_url| {
            patterns()["pathway-hub-cue"].is_match(&base_url)
                && is_same_program_child_or_sibling_page(&base_url, &candidate_url)
        });
    if !same_program_hub_path {
        return false;
    }
    let identity_score = score_discovery_pathway_identity(target, candidate, Some(combined_text));
    if identity_score <= 0
        || has_conflicting_degree_route_text(target, combined_text)
        || has_conflicting_bachelor_program_route(target, candidate)
    {
        return false;
    }
    patterns()["official-pathway-cue"].is_match(combined_text) || identity_score >= 50
}

/// CJS zero-course-primary override allows only a same-program, requirement-bearing replacement.
pub fn is_same_program_zero_course_replacement_candidate(
    target: &Value,
    candidate: &Value,
    source_role: &str,
    combined_text: &str,
) -> bool {
    if !is_zero_course_primary_with_requirement_cues(target)
        || ![
            "primary-degree-requirements",
            "department-requirements",
            "pathway-degree-sheet",
            "curriculum-map",
            "admissions-preparation",
            "ignored",
        ]
        .contains(&source_role)
        || !has_same_program_replacement_requirement_cue(combined_text)
        || patterns()["official-admission-prerequisite"].is_match(combined_text)
        || patterns()["official-support-cue"].is_match(combined_text)
        || patterns()["same-program-schedule-exclusion"].is_match(combined_text)
    {
        return false;
    }
    let existing_primary_url = target
        .get("existingPrimaryUrl")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let candidate_url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let same_program_path =
        is_same_program_child_or_sibling_page(&existing_primary_url, &candidate_url);
    let title = target
        .get("title")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let same_major_identity_score = identity_overlap_score(&title, candidate, Some(combined_text));
    let pathway_identity_score =
        score_discovery_pathway_identity(target, candidate, Some(combined_text));
    let worksheet_or_document_cue = patterns()["official-pathway-sheet"].is_match(combined_text)
        || Regex::new(
            r"(?i)\b(?:worksheet|checklist|degree sheet|requirement sheet|requirements packet)\b",
        )
        .expect("valid requirement-sheet cue")
        .is_match(combined_text)
        || Regex::new(r"(?i)\.(?:pdf|docx)(?:\b|[?#])")
            .expect("valid worksheet document cue")
            .is_match(combined_text);
    if !same_program_path && !(worksheet_or_document_cue && same_major_identity_score > 0) {
        return false;
    }
    if has_conflicting_degree_route_text(target, combined_text)
        || has_conflicting_bachelor_program_route(target, candidate)
    {
        return false;
    }
    if target.get("ownerType").and_then(Value::as_str) == Some("pathway")
        && patterns()["official-pathway-cue"].is_match(combined_text)
        && pathway_identity_score <= 0
    {
        return false;
    }
    same_program_path || same_major_identity_score > 0 || pathway_identity_score > 0
}

/// CJS pathway-identity role override requires a high identity score, a pathway cue, and trusted
/// official provenance while excluding support and admissions-only pages.
pub fn is_pathway_identity_primary_page(
    target: &Value,
    candidate: &Value,
    source_role: &str,
    combined_text: &str,
) -> bool {
    if target.get("ownerType").and_then(Value::as_str) != Some("pathway")
        || !target.get("pathwayId").is_some_and(is_truthy)
        || !matches!(source_role, "ignored" | "department-requirements")
        || !patterns()["official-pathway-cue"].is_match(combined_text)
        || patterns()["official-support-cue"].is_match(combined_text)
        || patterns()["official-admission-prerequisite"].is_match(combined_text)
        || score_discovery_pathway_identity(target, candidate, Some(combined_text)) < 70
    {
        return false;
    }
    let source_kind = candidate
        .get("sourceKind")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    matches!(
        source_kind.as_str(),
        "official-link" | "campus-major-index" | "official-site-root"
    ) || ["sourcePageUrl", "discoveredFromUrl"]
        .into_iter()
        .filter_map(|key| candidate.get(key))
        .filter(|value| !value.is_null())
        .map(js_string)
        .any(|source_url| {
            let candidate_url = candidate
                .get("url")
                .filter(|value| !value.is_null())
                .map(js_string)
                .unwrap_or_default();
            is_same_department_url(&source_url, &candidate_url)
        })
}

fn candidate_combined_scoring_text(candidate: &Value) -> String {
    let mut values = ["url", "label", "anchorText", "linkText", "pageTitle"]
        .into_iter()
        .filter_map(|key| candidate.get(key).cloned())
        .collect::<Vec<_>>();
    for key in ["pageHeadings", "contentSnippets"] {
        match candidate.get(key) {
            None | Some(Value::Null) => {}
            Some(Value::Array(entries)) => values.extend(entries.iter().cloned()),
            Some(Value::String(value)) => values.extend(
                value
                    .chars()
                    .map(|character| Value::String(character.to_string())),
            ),
            Some(_) => {}
        }
    }
    texts(values).join(" \n").to_lowercase()
}

fn candidate_url_pathname(candidate: &Value) -> String {
    let raw = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    if raw.is_empty() {
        return String::new();
    }
    let normalized = trim_ecmascript_whitespace(&raw);
    let base = Url::parse("https://example.invalid/").expect("valid URL base");
    Url::parse(normalized)
        .or_else(|_| base.join(normalized))
        .map(|url| url.path().to_string())
        .unwrap_or(raw)
}

fn target_text_names_pattern(target: &Value, keys: &[&str], pattern: &Regex) -> bool {
    let text = keys
        .iter()
        .filter_map(|key| target.get(*key))
        .filter(|value| is_truthy(value))
        .map(js_string)
        .collect::<Vec<_>>()
        .join(" ");
    pattern.is_match(&text)
}

fn is_discovery_candidate_veto(target: &Value, candidate: &Value) -> Option<&'static str> {
    static BLOCKED_CONTACT: OnceLock<Regex> = OnceLock::new();
    static MINOR_WORD: OnceLock<Regex> = OnceLock::new();
    static MINOR_PATH: OnceLock<Regex> = OnceLock::new();
    static HONORS_WORD: OnceLock<Regex> = OnceLock::new();
    let url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default()
        .to_lowercase();
    let blocked_contact = BLOCKED_CONTACT.get_or_init(|| {
        Regex::new(r"/contact/?(?:[?#].*)?$").expect("valid blocked contact URL pattern")
    });
    if url.contains("/saml/login")
        || url.contains("shibboleth.sso/login")
        || url.contains("/wp-login")
        || blocked_contact.is_match(&url)
    {
        return Some("authentication URL is not a primary degree-requirements source");
    }

    let combined_text = if is_catalog_credential_anchor_candidate(candidate) {
        build_candidate_local_scoring_text(candidate)
    } else {
        candidate_combined_scoring_text(candidate)
    };
    if is_graduate_only_candidate_for_undergraduate_target(target, &combined_text) {
        return Some("graduate-only source does not match undergraduate owner");
    }

    let minor_word = MINOR_WORD.get_or_init(|| {
        Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
            r"(?i)\bminor\b",
        ))
        .expect("valid minor identity pattern")
    });
    let credential_anchor = candidate
        .get("sectionAnchor")
        .filter(|value| !value.is_null())
        .or_else(|| candidate.get("url"))
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let is_credential_anchor = credential_anchor.to_lowercase().contains("#credential-");
    if target.get("ownerType").and_then(Value::as_str) == Some("major")
        && !target.get("pathwayId").is_some_and(is_truthy)
        && is_credential_anchor
        && minor_word.is_match(&build_candidate_local_scoring_text(candidate))
    {
        return Some("minor catalog credential does not cover the major-level owner");
    }

    let minor_path = MINOR_PATH.get_or_init(|| {
        Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
            r"(?i)(?:^|/)minors?(?:/|$)",
        ))
        .expect("valid minor pathname pattern")
    });
    let relevant_owner = matches!(
        target.get("ownerType").and_then(Value::as_str),
        Some("major" | "pathway")
    );
    let owner_names_minor = target_text_names_pattern(
        target,
        &["ownerKey", "planId", "pathwayId", "title", "label"],
        minor_word,
    );
    if relevant_owner
        && !owner_names_minor
        && minor_path.is_match(&candidate_url_pathname(candidate))
    {
        return Some("minor page does not cover the major-level owner");
    }

    let honors_word = HONORS_WORD.get_or_init(|| {
        Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
            r"(?i)\bhonou?rs?\b",
        ))
        .expect("valid honors identity pattern")
    });
    let owner_names_honors = target_text_names_pattern(
        target,
        &["ownerKey", "planId", "pathwayId", "title", "label"],
        honors_word,
    );
    if relevant_owner
        && !owner_names_honors
        && ["url", "label", "anchorText", "linkText", "pageTitle"]
            .into_iter()
            .filter_map(|key| candidate.get(key))
            .filter(|value| is_truthy(value))
            .map(js_string)
            .any(|text| honors_word.is_match(&text))
    {
        return Some("honors-only page does not cover the non-honors owner");
    }
    None
}

fn candidate_local_identity_slug(candidate: &Value) -> String {
    let mut values = ["url", "label", "anchorText", "linkText", "pageTitle"]
        .into_iter()
        .filter_map(|key| candidate.get(key).cloned())
        .collect::<Vec<_>>();
    values.extend(array(candidate.get("pageHeadings")).iter().cloned());
    let text = texts(values).join(" ");
    slugify_for_search(Some(&Value::String(text)))
}

/// Returns whether two absolute URLs belong to the same department under the CJS hostname/path
/// heuristic.
pub fn is_same_department_url(source_url: &str, candidate_url: &str) -> bool {
    if source_url.is_empty() || candidate_url.is_empty() {
        return false;
    }
    let (Ok(source), Ok(candidate)) = (Url::parse(source_url), Url::parse(candidate_url)) else {
        return false;
    };
    let source_host = source.host_str().unwrap_or_default().to_lowercase();
    let candidate_host = candidate.host_str().unwrap_or_default().to_lowercase();
    if source_host == candidate_host {
        return true;
    }
    let base_domain = |hostname: &str| {
        let parts = hostname
            .split('.')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>();
        if parts.len() >= 2 {
            format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1])
        } else {
            hostname.to_string()
        }
    };
    if source_host.is_empty() || base_domain(&source_host) != base_domain(&candidate_host) {
        return false;
    }
    let generic_segments = [
        "academics",
        "academic",
        "undergraduate",
        "students",
        "student",
        "programs",
        "degrees",
    ];
    let department_segment = |url: &Url| {
        url.path_segments()?
            .filter(|segment| !segment.is_empty())
            .find(|segment| !generic_segments.contains(&segment.to_lowercase().as_str()))
            .map(str::to_lowercase)
    };
    matches!(
        (department_segment(&source), department_segment(&candidate)),
        (Some(left), Some(right)) if left == right
    )
}

fn hostname_or_empty(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_lowercase))
        .unwrap_or_default()
}

fn url_matches_official_uw_domain(url: &str) -> bool {
    let hostname = hostname_or_empty(url);
    ["uw.edu", "uwb.edu", "washington.edu"]
        .iter()
        .any(|base| hostname == *base || hostname.ends_with(&format!(".{base}")))
}

/// Scoring contribution from degree-route alignment and pathway/catalog scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryRouteScore {
    pub score: i32,
    pub reasons: Vec<String>,
    pub broad_department_misses_selected_pathway: bool,
    pub has_pathway_specific_evidence: bool,
}

pub fn score_discovery_route_cues(
    target: &Value,
    candidate: &Value,
    source_role: &str,
    candidate_scoring_text: &str,
) -> DiscoveryRouteScore {
    static CATALOG_MAJOR_ANCHOR: OnceLock<Regex> = OnceLock::new();
    static CATALOG_PROGRAM_ANCHOR: OnceLock<Regex> = OnceLock::new();
    let mut result = DiscoveryRouteScore {
        score: 0,
        reasons: Vec::new(),
        broad_department_misses_selected_pathway: false,
        has_pathway_specific_evidence: false,
    };
    let target_text = texts(
        ["title", "label"]
            .into_iter()
            .filter_map(|key| target.get(key).cloned()),
    )
    .join(" ");
    if has_matching_degree_route(&target_text, candidate_scoring_text) {
        result.score += 8;
        result
            .reasons
            .push("matches the selected degree route".to_string());
    }

    if is_single_degree_route_candidate_for_multi_pathway_major(
        target,
        candidate,
        candidate_scoring_text,
    ) {
        result.score -= 10;
        result.reasons.push(
            "route-specific page may not cover every pathway in the selected major".to_string(),
        );
    }

    let candidate_url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let major_anchor = CATALOG_MAJOR_ANCHOR.get_or_init(|| {
        Regex::new(r"(?i)#(?:program|credential)-UG-[A-Z0-9-]+")
            .expect("valid UW catalog major anchor")
    });
    let program_anchor = CATALOG_PROGRAM_ANCHOR
        .get_or_init(|| Regex::new(r"(?i)#program-").expect("valid UW catalog program anchor"));
    if source_role == "official-catalog" && major_anchor.is_match(&candidate_url) {
        result.score += 14;
        result
            .reasons
            .push("official catalog URL includes a major-specific anchor".to_string());
    }
    if source_role == "official-catalog"
        && target.get("ownerType").and_then(Value::as_str) == Some("pathway")
        && program_anchor.is_match(&candidate_url)
    {
        result.score -= 16;
        result
            .reasons
            .push("major-level catalog anchor may not isolate the selected pathway".to_string());
    }

    let major_phrase = target
        .get("title")
        .filter(|value| !value.is_null())
        .map(js_string)
        .map(|value| slugify_for_search(Some(&Value::String(value))))
        .unwrap_or_default();
    let label_phrase = target
        .get("label")
        .filter(|value| !value.is_null())
        .map(js_string)
        .map(|value| slugify_for_search(Some(&Value::String(value))))
        .unwrap_or_default();
    let scoring_identity_text =
        slugify_for_search(Some(&Value::String(candidate_scoring_text.to_string())));
    if source_role == "pathway-degree-sheet" && target.get("pathwayId").is_some_and(is_truthy) {
        result.score += 34;
        result.has_pathway_specific_evidence = true;
        result
            .reasons
            .push("pathway degree sheet is scoped to the selected pathway".to_string());
    }
    if source_role == "department-requirements"
        && target.get("pathwayId").is_some_and(is_truthy)
        && !label_phrase.is_empty()
        && label_phrase != major_phrase
        && !matches_space_delimited_slug(&scoring_identity_text, &label_phrase)
    {
        result.score -= 14;
        result.broad_department_misses_selected_pathway = true;
        result
            .reasons
            .push("broad department page does not name the selected pathway".to_string());
    }
    result
}

/// Scoring contribution for candidate provenance, local department affinity, and official UW host.
pub fn score_discovery_candidate_provenance(
    target: &Value,
    candidate: &Value,
) -> DiscoveryTextScore {
    let mut result = DiscoveryTextScore {
        score: 0,
        reasons: Vec::new(),
    };
    let source_kind = candidate
        .get("sourceKind")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (source_score, source_reason) = match source_kind {
        "official-link" => (4, "already stored as an official source"),
        "discovered-anchor" => (2, "discovered from an official source page"),
        "campus-major-index" => (3, "discovered from an official campus major index"),
        "official-site-root" => (
            3,
            "discovered from the current official department site root",
        ),
        "targeted-official-candidate" => (
            4,
            "hardcoded official source candidate for source-gap resolution",
        ),
        "inferred-hub-child-candidate" => (4, "inferred from an official option/concentration hub"),
        _ => (0, ""),
    };
    result.score += source_score;
    if !source_reason.is_empty() {
        result.reasons.push(source_reason.to_string());
    }

    let source_page_url = candidate
        .get("sourcePageUrl")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let candidate_url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    if is_same_department_url(&source_page_url, &candidate_url) {
        result.score += 4;
        result
            .reasons
            .push("stays on the same department or school page".to_string());
    }

    let existing_primary_host = target
        .get("existingPrimaryUrl")
        .filter(|value| !value.is_null())
        .map(js_string)
        .map(|url| hostname_or_empty(&url))
        .unwrap_or_default();
    let candidate_host = hostname_or_empty(&candidate_url);
    if !existing_primary_host.is_empty() && existing_primary_host == candidate_host {
        result.score += 8;
        result
            .reasons
            .push("stays on the current official department host".to_string());
    }
    if url_matches_official_uw_domain(&candidate_url) {
        result.score += 1;
        result
            .reasons
            .push("stays on an official UW domain".to_string());
    }
    result
}

/// Tacoma SET program pages receive the CJS major-specific override only when requirement evidence
/// and the selected major identity are both present.
pub fn is_uw_tacoma_set_program_requirement_candidate(
    target: &Value,
    candidate: &Value,
    combined_text: &str,
) -> bool {
    if target.get("campusId").and_then(Value::as_str) != Some("uw-tacoma")
        || !patterns()["classify-tacoma-set-undergrad-url"].is_match(
            &candidate
                .get("url")
                .filter(|value| !value.is_null())
                .map(js_string)
                .unwrap_or_default(),
        )
    {
        return false;
    }
    static EXTRA_REQUIREMENT_CUE: OnceLock<Regex> = OnceLock::new();
    let extra_requirement_cue = EXTRA_REQUIREMENT_CUE.get_or_init(|| {
        Regex::new(&super::requirement_shape::js_regex_compatibility_pattern(
            r"(?i)\b(?:courses?|curriculum details?|schedule planning|prerequisites?|admission requirements?)\b",
        ))
        .expect("valid Tacoma requirement cue")
    });
    let requirement_cue = patterns()["requirement-cue"].is_match(combined_text)
        || patterns()["primary-requirement-cue"].is_match(combined_text)
        || patterns()["official-admission-prerequisite"].is_match(combined_text)
        || extra_requirement_cue.is_match(combined_text);
    if !requirement_cue {
        return false;
    }
    let major_slug = target
        .get("title")
        .filter(|value| !value.is_null())
        .map(js_string)
        .map(|title| slugify_for_search(Some(&Value::String(title))))
        .unwrap_or_default();
    !major_slug.is_empty()
        && matches_space_delimited_slug(&candidate_local_identity_slug(candidate), &major_slug)
}

/// Returns the exact early rejection result emitted by CJS scoring for authentication,
/// graduate-only, minor, and honors-only candidates.
pub fn build_discovery_candidate_veto(target: &Value, candidate: &Value) -> Option<Value> {
    let reason = is_discovery_candidate_veto(target, candidate)?;
    Some(json!({
        "score": -100,
        "confidence": "low",
        "sourceRole": "ignored",
        "sourceRoleStatus": "ignored",
        "parserType": discovery_parser_type(candidate, "ignored"),
        "canCreateSchedulableRows": false,
        "reasons": [reason]
    }))
}

/// Checks the CJS candidate/target degree-token conflict rule, separate from bachelor-program slug matching.
pub fn has_conflicting_degree_route_tokens(target: &Value, candidate: &Value) -> bool {
    let target_text = texts(
        ["title", "label"]
            .into_iter()
            .filter_map(|key| target.get(key).cloned()),
    )
    .join(" ");
    let catalog_section_anchor = is_catalog_section_anchor_candidate(candidate);
    let mut candidate_values = ["url", "label", "anchorText", "linkText", "pageTitle"]
        .into_iter()
        .filter_map(|key| candidate.get(key).cloned())
        .collect::<Vec<_>>();
    if !catalog_section_anchor {
        candidate_values.extend(array(candidate.get("pageHeadings")).iter().cloned());
    }
    let candidate_text = texts(candidate_values).join(" ");
    let target_degrees = degree_tokens(&target_text);
    let candidate_degrees = degree_tokens(&candidate_text);
    !target_degrees.is_empty()
        && !candidate_degrees.is_empty()
        && candidate_degrees
            .iter()
            .any(|degree| !target_degrees.contains(degree))
}

/// Mirrors the base eligibility and campus-index identity gates used before primary selection.
pub fn is_primary_discovery_candidate_shape_eligible(candidate: &Value, target: &Value) -> bool {
    if candidate.is_null()
        || is_skip_navigation_discovery_candidate(candidate)
        || (candidate.get("requiresVerification") == Some(&Value::Bool(true))
            && candidate.get("verified") != Some(&Value::Bool(true)))
        || candidate.get("canCreateSchedulableRows") == Some(&Value::Bool(false))
        || candidate.get("canBePrimary") == Some(&Value::Bool(false))
        || candidate.get("sourceRoleStatus").and_then(Value::as_str) != Some("primary")
    {
        return false;
    }
    if !candidate_has_source_kind(candidate, "campus-major-index")
        || candidate_has_source_kind(candidate, "official-link")
    {
        return true;
    }
    let matches_major = candidate_number_or_zero(candidate.get("sameMajorIdentityScore")) > 0.0;
    if target.get("ownerType").and_then(Value::as_str) != Some("pathway") {
        return matches_major;
    }
    matches_major && candidate_number_or_zero(candidate.get("pathwayIdentityScore")) > 0.0
}

/// Mirrors primary eligibility with the target-specific degree and bachelor's-major conflict vetoes.
pub fn is_primary_discovery_candidate_eligible_for_target(
    candidate: &Value,
    target: &Value,
) -> bool {
    is_primary_discovery_candidate_shape_eligible(candidate, target)
        && !has_conflicting_degree_route_tokens(target, candidate)
        && !has_conflicting_bachelor_program_route(target, candidate)
}

fn candidate_reason_set(candidate: &Value) -> HashSet<String> {
    array(candidate.get("reasons"))
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

fn durable_promotion_authority_text(candidate: &Value) -> String {
    texts(
        ["url", "label", "anchorText", "linkText", "pageTitle"]
            .into_iter()
            .filter_map(|key| candidate.get(key).cloned()),
    )
    .join(" \n")
}

fn has_durable_promotion_authority_cue(candidate: &Value) -> bool {
    patterns()["auto-promotion-authority-cue"]
        .is_match(&durable_promotion_authority_text(candidate))
}

fn has_pathway_child_promotion_authority_cue(candidate: &Value) -> bool {
    let durable_text = durable_promotion_authority_text(candidate);
    let headings = texts(array(candidate.get("pageHeadings")).to_vec()).join(" \n");
    patterns()["official-pathway-cue"].is_match(&durable_text)
        && patterns()["auto-promotion-authority-cue"].is_match(&headings)
}

fn has_pathway_specific_primary_child_promotion_cue(candidate: &Value) -> bool {
    let reasons = candidate_reason_set(candidate);
    let durable_text = durable_promotion_authority_text(candidate);
    candidate.get("sourceRole").and_then(Value::as_str) == Some("primary-degree-requirements")
        && reasons.contains("pathway-specific official child page matches the selected pathway")
        && (patterns()["official-pathway-cue"].is_match(&durable_text)
            || reasons.contains("official source path matches the selected pathway")
            || reasons.contains("official source text matches the selected pathway"))
        && !patterns()["official-support-cue"].is_match(&durable_text)
}

fn has_verified_requirement_heading_authority_cue(candidate: &Value) -> bool {
    let headings = texts(array(candidate.get("pageHeadings")).to_vec()).join(" \n");
    patterns()["auto-promotion-authority-cue"].is_match(&headings)
}

fn has_strong_promotion_identity(candidate: &Value) -> bool {
    let reasons = candidate_reason_set(candidate);
    let authority = has_durable_promotion_authority_cue(candidate);
    let role_status = candidate.get("sourceRoleStatus").and_then(Value::as_str);
    let strong_keyword_identity = role_status == Some("primary")
        && authority
        && reasons.contains("matches multiple major keywords")
        && reasons.contains("matches the selected degree route");
    let same_department_alias_identity = role_status == Some("primary")
        && authority
        && reasons.contains("requirements path segment")
        && reasons.contains("stays on the same department or school page")
        && reasons.contains("matches the selected degree route")
        && reasons
            .iter()
            .any(|reason| reason.starts_with("matches major keyword "));
    [
        "official source path matches the selected pathway",
        "official source path matches the selected major",
        "official source text matches the selected pathway",
        "official source acronym matches the selected pathway",
        "official catalog credential names the selected pathway",
        "official source text matches the selected major",
        "official source acronym matches the selected major",
        "explicitly names the selected major",
        "explicitly names the selected pathway or route",
        "UW Tacoma SET undergraduate program page matches the selected major",
        "same-program requirement source can replace a zero-course primary",
        "same-program curriculum child can replace a zero-course overview primary",
        "same-program option/concentration child source matches the selected pathway",
        "pathway-specific official child page matches the selected pathway",
    ]
    .iter()
    .any(|reason| reasons.contains(*reason))
        || strong_keyword_identity
        || same_department_alias_identity
}

/// Mirrors CJS's final high-confidence auto-promotion safety gate for one candidate.
pub fn is_auto_promotable_primary_candidate(candidate: &Value) -> bool {
    if candidate.is_null() {
        return false;
    }
    let source_role = candidate
        .get("sourceRole")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_else(|| classify_source_discovery_role(candidate).to_string());
    let metadata = discovery_source_role_metadata(&source_role);
    let source_role_status = candidate
        .get("sourceRoleStatus")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_else(|| metadata["status"].as_str().unwrap_or("ignored").to_string());
    let parser_type = candidate
        .get("parserType")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_else(|| discovery_parser_type(candidate, &source_role));
    let can_create_rows = candidate
        .get("canCreateSchedulableRows")
        .filter(|value| !value.is_null())
        .cloned()
        .unwrap_or_else(|| metadata["canCreateSchedulableRows"].clone());
    let score = candidate
        .get("score")
        .and_then(Value::as_f64)
        .filter(|score| score.is_finite())
        .unwrap_or(f64::NEG_INFINITY);
    let confidence = candidate
        .get("confidence")
        .filter(|value| !value.is_null())
        .cloned()
        .unwrap_or_else(|| {
            json!(if score >= 28.0 {
                "high"
            } else if score >= 12.0 {
                "medium"
            } else {
                "low"
            })
        });
    if score < 50.0 {
        return false;
    }
    let mut normalized = candidate.clone();
    let Some(normalized) = normalized.as_object_mut() else {
        return false;
    };
    normalized.insert("score".to_string(), json!(score));
    normalized.insert("confidence".to_string(), confidence.clone());
    normalized.insert("sourceRole".to_string(), Value::String(source_role.clone()));
    normalized.insert(
        "sourceRoleStatus".to_string(),
        Value::String(source_role_status.clone()),
    );
    normalized.insert("parserType".to_string(), Value::String(parser_type.clone()));
    normalized.insert(
        "canCreateSchedulableRows".to_string(),
        can_create_rows.clone(),
    );
    if normalized.get("reasons").is_none_or(Value::is_null) {
        normalized.insert("reasons".to_string(), json!([]));
    }
    let normalized = Value::Object(normalized.clone());

    let primary_eligible = !is_skip_navigation_discovery_candidate(&normalized)
        && (normalized.get("requiresVerification") != Some(&Value::Bool(true))
            || normalized.get("verified") == Some(&Value::Bool(true)))
        && can_create_rows != Value::Bool(false)
        && normalized.get("canBePrimary") != Some(&Value::Bool(false))
        && source_role_status == "primary";
    if !primary_eligible
        || confidence != Value::String("high".to_string())
        || score < 50.0
        || !matches!(
            source_role.as_str(),
            "official-catalog" | "primary-degree-requirements" | "pathway-degree-sheet"
        )
        || !matches!(
            parser_type.as_str(),
            "catalog-page"
                | "html-degree-page"
                | "html-curriculum-page"
                | "pdf-degree-sheet"
                | "pdf-worksheet"
        )
        || has_conflicting_auto_promotion_program_title(&normalized)
        || has_unscoped_acs_primary_identity(&normalized)
    {
        return false;
    }

    let owner_type = normalized.get("ownerType").and_then(Value::as_str);
    if matches!(owner_type, Some("major" | "pathway")) {
        static MINOR_OWNER: OnceLock<Regex> = OnceLock::new();
        static MINOR_PATH: OnceLock<Regex> = OnceLock::new();
        let owner_text = texts(
            [
                "ownerId",
                "ownerKey",
                "planId",
                "pathwayId",
                "ownerTitle",
                "title",
            ]
            .into_iter()
            .filter_map(|key| normalized.get(key).cloned()),
        )
        .join(" ");
        let owner_names_minor = MINOR_OWNER
            .get_or_init(|| Regex::new(r"(?i)\bminor\b").expect("valid minor owner-name pattern"))
            .is_match(&owner_text);
        let minor_source_path = MINOR_PATH
            .get_or_init(|| {
                Regex::new(r"(?i)(?:^|/)minors?(?:/|$)").expect("valid minor source-path pattern")
            })
            .is_match(&candidate_url_pathname(&normalized));
        if !owner_names_minor && minor_source_path {
            return false;
        }
    }

    if source_role == "official-catalog" {
        return has_strong_promotion_identity(&normalized);
    }
    let requirement_authority = has_durable_promotion_authority_cue(&normalized)
        || has_verified_discovered_requirement_authority_cue(&normalized)
        || has_pathway_child_promotion_authority_cue(&normalized)
        || has_pathway_specific_primary_child_promotion_cue(&normalized);
    if matches!(parser_type.as_str(), "generic-html" | "html-overview-page")
        || !requirement_authority
    {
        return false;
    }
    has_strong_promotion_identity(&normalized)
}

fn has_verified_discovered_requirement_authority_cue(candidate: &Value) -> bool {
    if !has_verified_requirement_heading_authority_cue(candidate) {
        return false;
    }
    let source_kind_values = array(candidate.get("sourceKinds"));
    source_kind_values
        .iter()
        .filter_map(Value::as_str)
        .chain(candidate.get("sourceKind").and_then(Value::as_str))
        .any(|kind| {
            matches!(
                kind,
                "campus-major-index" | "discovered-anchor" | "targeted-official-candidate"
            )
        })
}

fn auto_promotion_title_tokens(value: &Value) -> HashSet<String> {
    const STOPWORDS: &[&str] = &[
        "and",
        "arts",
        "b",
        "ba",
        "bachelor",
        "bs",
        "concentration",
        "degree",
        "major",
        "of",
        "option",
        "pathway",
        "program",
        "route",
        "science",
        "sciences",
        "study",
        "the",
        "track",
        "uw",
        "washington",
    ];
    slugify_for_search(Some(value))
        .split_whitespace()
        .filter(|token| token.len() >= 3 && !STOPWORDS.contains(token))
        .map(str::to_string)
        .collect()
}

fn has_conflicting_auto_promotion_program_title(candidate: &Value) -> bool {
    static TITLE_PATTERN: OnceLock<Regex> = OnceLock::new();
    static OWNER_SUFFIX: OnceLock<Regex> = OnceLock::new();
    let owner_title = ["ownerTitle", "title", "label"]
        .into_iter()
        .find_map(|key| candidate.get(key).filter(|value| !value.is_null()))
        .map(js_string)
        .unwrap_or_default();
    let owner_base = OWNER_SUFFIX
        .get_or_init(|| Regex::new(r"\s+-\s+.+$").expect("owner suffix regex"))
        .replace(&owner_title, "");
    let owner_base = Regex::new(r"\s*\([^)]*\)\s*$")
        .expect("owner parenthetical regex")
        .replace(&owner_base, "");
    let owner_tokens = auto_promotion_title_tokens(&Value::String(owner_base.into_owned()));
    if owner_tokens.is_empty() {
        return false;
    }
    let text = texts(
        ["label", "anchorText", "linkText", "pageTitle"]
            .into_iter()
            .filter_map(|key| candidate.get(key).cloned())
            .chain(array(candidate.get("pageHeadings")).iter().cloned()),
    )
    .join("\n");
    let pattern = TITLE_PATTERN.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:program\s+of\s+study\s*:\s*)?(?:major|degree|program)\s*:\s*([^\n|;]+)",
        )
        .expect("explicit program-title pattern")
    });
    pattern.captures_iter(&text).any(|capture| {
        let mut title = normalize_discovery_whitespace(capture.get(1).map_or("", |m| m.as_str()));
        title = Regex::new(r"\s+-\s+.+$")
            .expect("program title suffix regex")
            .replace(&title, "")
            .into_owned();
        title = Regex::new(r"\s*\([^)]*\)\s*$")
            .expect("program title parenthetical regex")
            .replace(&title, "")
            .into_owned();
        let candidate_tokens = auto_promotion_title_tokens(&Value::String(title));
        candidate_tokens.len() >= 2
            && !candidate_tokens.is_subset(&owner_tokens)
            && !owner_tokens.is_subset(&candidate_tokens)
    })
}

fn has_unscoped_acs_primary_identity(candidate: &Value) -> bool {
    static ACS_PATTERN: OnceLock<Regex> = OnceLock::new();
    let pattern = ACS_PATTERN.get_or_init(|| {
        Regex::new(r"(?i)\bacs(?:[-_\s]?(?:certified|[0-9]{2,4}))?\b|\bamerican chemical society\b")
            .expect("ACS identity regex")
    });
    let source_text = durable_promotion_authority_text(candidate);
    if !pattern.is_match(&source_text) {
        return false;
    }
    let owner_text = texts(
        [
            "ownerId",
            "ownerKey",
            "planId",
            "pathwayId",
            "ownerTitle",
            "title",
        ]
        .into_iter()
        .filter_map(|key| candidate.get(key).cloned()),
    )
    .join(" ");
    !pattern.is_match(&owner_text)
}

fn identity_token_search_variants(token: &str) -> Vec<String> {
    let normalized = trim_ecmascript_whitespace(token);
    if normalized.is_empty() {
        return Vec::new();
    }
    let mut variants = vec![normalized.to_string()];
    for (left, right) in [
        ("africa", "african"),
        ("america", "american"),
        ("asia", "asian"),
        ("canada", "canadian"),
        ("china", "chinese"),
        ("europe", "european"),
        ("japan", "japanese"),
        ("korea", "korean"),
    ] {
        if normalized == left {
            variants.push(right.to_string());
        } else if normalized == right {
            variants.push(left.to_string());
        }
    }
    if normalized.ends_with("ies") && normalized.len() > 4 {
        variants.push(format!("{}y", &normalized[..normalized.len() - 3]));
    }
    if normalized.ends_with('s') && normalized.len() > 3 {
        variants.push(normalized[..normalized.len() - 1].to_string());
    }
    variants.sort();
    variants.dedup();
    variants
}

fn token_matches_candidate_text(token: &str, text: &str) -> bool {
    identity_token_search_variants(token)
        .iter()
        .any(|variant| matches_space_delimited_slug(text, variant))
}

fn has_durable_target_identity_cue(target: &Value, candidate: &Value) -> bool {
    const STOPWORDS: &[&str] = &[
        "and",
        "the",
        "of",
        "in",
        "for",
        "major",
        "minor",
        "program",
        "degree",
        "degrees",
        "route",
        "option",
        "track",
        "path",
        "pathway",
        "concentration",
    ];
    let durable_values = ["label", "anchorText", "linkText", "pageTitle"]
        .into_iter()
        .filter_map(|key| candidate.get(key).cloned());
    let durable_text = Value::String(texts(durable_values).join(" "));
    let durable_slug = slugify_for_search(Some(&durable_text));
    let meaningful = array(target.get("keywordTokens"))
        .iter()
        .filter_map(Value::as_str)
        .filter(|token| token.len() >= 4 && !STOPWORDS.contains(token))
        .collect::<Vec<_>>();
    let matched = meaningful
        .iter()
        .filter(|token| token_matches_candidate_text(token, &durable_slug))
        .count();
    if meaningful.len() <= 1 {
        matched == meaningful.len()
    } else {
        matched >= 3.min(meaningful.len())
    }
}

/// CJS safety gate for candidates replacing an existing weak primary.
pub fn is_safe_weak_existing_replacement_candidate(candidate: &Value, target: &Value) -> bool {
    if candidate.is_null() {
        return false;
    }
    let source_role = candidate
        .get("sourceRole")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| classify_source_discovery_role(candidate).to_string());
    let metadata = discovery_source_role_metadata(&source_role);
    let source_role_status = candidate
        .get("sourceRoleStatus")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| metadata["status"].as_str().unwrap_or("ignored").to_string());
    let parser_type = candidate
        .get("parserType")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| discovery_parser_type(candidate, &source_role));
    let can_create_rows = candidate
        .get("canCreateSchedulableRows")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| metadata["canCreateSchedulableRows"] == Value::Bool(true));
    let score = candidate
        .get("score")
        .and_then(Value::as_f64)
        .filter(|score| score.is_finite())
        .unwrap_or(f64::NEG_INFINITY);
    let confidence = candidate
        .get("confidence")
        .and_then(Value::as_str)
        .unwrap_or(if score >= 28.0 {
            "high"
        } else if score >= 12.0 {
            "medium"
        } else {
            "low"
        });
    let reasons = candidate_reason_set(candidate);
    let mut normalized_candidate = candidate.clone();
    if let Some(normalized) = normalized_candidate.as_object_mut() {
        normalized.insert("sourceRole".to_string(), Value::String(source_role.clone()));
        normalized.insert(
            "sourceRoleStatus".to_string(),
            Value::String(source_role_status.clone()),
        );
        normalized.insert("parserType".to_string(), Value::String(parser_type.clone()));
        normalized.insert(
            "canCreateSchedulableRows".to_string(),
            Value::Bool(can_create_rows),
        );
        normalized.insert(
            "confidence".to_string(),
            Value::String(confidence.to_string()),
        );
        normalized
            .entry("reasons".to_string())
            .or_insert_with(|| json!([]));
    }
    let strong_role = matches!(
        source_role.as_str(),
        "official-catalog" | "primary-degree-requirements" | "pathway-degree-sheet"
    );
    let strong_parser = matches!(
        parser_type.as_str(),
        "catalog-page"
            | "html-degree-page"
            | "html-curriculum-page"
            | "pdf-degree-sheet"
            | "pdf-worksheet"
    );
    let is_primary = !is_skip_navigation_discovery_candidate(candidate)
        && (candidate.get("requiresVerification") != Some(&Value::Bool(true))
            || candidate.get("verified") == Some(&Value::Bool(true)))
        && candidate.get("canBePrimary") != Some(&Value::Bool(false))
        && source_role_status == "primary";
    if !is_primary
        || confidence != "high"
        || score < 50.0
        || !can_create_rows
        || !strong_role
        || !strong_parser
        || has_conflicting_auto_promotion_program_title(candidate)
        || has_unscoped_acs_primary_identity(candidate)
        || reasons.contains("graduate-program wording")
        || reasons.contains("candidate appears to describe a different degree route")
    {
        return false;
    }
    if source_role == "official-catalog" {
        return has_strong_promotion_identity(&normalized_candidate);
    }
    if matches!(parser_type.as_str(), "generic-html" | "html-overview-page") {
        return false;
    }
    let durable_cue = has_durable_promotion_authority_cue(candidate);
    let pathway_child_cue = has_pathway_child_promotion_authority_cue(candidate);
    let pathway_specific_cue =
        has_pathway_specific_primary_child_promotion_cue(&normalized_candidate);
    let verified_heading_cue = !durable_cue
        && !pathway_child_cue
        && has_verified_requirement_heading_authority_cue(candidate);
    let requirement_authority = durable_cue
        || pathway_child_cue
        || pathway_specific_cue
        || (verified_heading_cue && has_durable_target_identity_cue(target, candidate));
    requirement_authority && has_strong_promotion_identity(&normalized_candidate)
}

/// Mirrors CJS `buildReplacementDecision`, including review-only and replacement safety gates.
pub fn build_replacement_decision(target: &Value, candidates: &[Value]) -> Value {
    let mut sorted_candidates = candidates.iter().collect::<Vec<_>>();
    sorted_candidates.sort_by(|left, right| compare_scored_discovery_candidates(left, right));
    let primary_candidates = sorted_candidates
        .iter()
        .copied()
        .filter(|candidate| is_primary_discovery_candidate_eligible_for_target(candidate, target))
        .collect::<Vec<_>>();
    let top_candidate = primary_candidates.first().copied();
    if !target.get("existingPrimaryUrl").is_some_and(is_truthy) {
        let suggested = top_candidate.filter(|candidate| {
            candidate
                .get("score")
                .and_then(Value::as_f64)
                .is_some_and(|score| score >= 12.0)
        });
        return json!({
            "suggestedPrimary": suggested.cloned().unwrap_or(Value::Null),
            "currentPrimary": null,
            "action": if suggested.is_some() { "add-missing-primary" } else { "no-suggestion" },
            "scoreDelta": null
        });
    }

    let existing_url = target
        .get("existingPrimaryUrl")
        .map(js_string)
        .unwrap_or_default();
    let current_primary = sorted_candidates
        .iter()
        .find(|candidate| candidate.get("url").and_then(Value::as_str) == Some(&existing_url))
        .copied();
    let replacement_alternatives = primary_candidates
        .iter()
        .copied()
        .filter(|candidate| candidate.get("url").and_then(Value::as_str) != Some(&existing_url))
        .collect::<Vec<_>>();
    let best_alternative = replacement_alternatives
        .iter()
        .copied()
        .find(|candidate| is_safe_weak_existing_replacement_candidate(candidate, target))
        .or_else(|| replacement_alternatives.first().copied());
    let Some(best_alternative) = best_alternative else {
        return json!({
            "suggestedPrimary": null,
            "currentPrimary": current_primary.cloned().unwrap_or(Value::Null),
            "action":"keep-existing-primary",
            "scoreDelta":null
        });
    };
    let current_score = current_primary
        .and_then(|candidate| candidate.get("score"))
        .and_then(Value::as_f64)
        .unwrap_or(f64::NEG_INFINITY);
    let alternative_score = best_alternative
        .get("score")
        .and_then(Value::as_f64)
        .unwrap_or(f64::NAN);
    let score_delta = alternative_score - current_score;
    let score_delta_json = if score_delta.is_finite() {
        json!(score_delta)
    } else {
        Value::Null
    };
    let signal_codes = array(target.get("reevaluationSignals"))
        .iter()
        .map(|signal| {
            signal
                .get("code")
                .filter(|code| !code.is_null())
                .map(js_string)
                .unwrap_or_default()
                .trim_matches(is_ecmascript_whitespace)
                .to_string()
        })
        .collect::<HashSet<_>>();
    let replacement_reasons = candidate_reason_set(best_alternative);
    let current_misses_selected_pathway =
        signal_codes.contains("primary-source-misses-selected-pathway");
    let current_looks_non_primary = current_primary.is_some_and(|current| {
        current.get("sourceRoleStatus").and_then(Value::as_str) != Some("primary")
            || current.get("canCreateSchedulableRows") == Some(&Value::Bool(false))
            || current.get("canBePrimary") == Some(&Value::Bool(false))
    });
    let current_is_major_level_catalog_for_pathway =
        target.get("ownerType").and_then(Value::as_str) == Some("pathway")
            && current_primary.is_some_and(|current| {
                current.get("sourceRole").and_then(Value::as_str) == Some("official-catalog")
                    && (candidate_reason_set(current).contains(
                        "major-level catalog anchor may not isolate the selected pathway",
                    ) || !current
                        .get("sectionAnchor")
                        .filter(|value| !value.is_null())
                        .map(js_string)
                        .unwrap_or_default()
                        .starts_with("#credential-"))
            });
    let current_clearly_wrong = [
        "primary-url-looks-graduate-or-timeline",
        "page-headings-look-graduate-or-timeline-heavy",
        "no-parsed-uw-course-codes",
        "shared-uw-tacoma-catalog-primary-with-empty-grc-runtime",
    ]
    .iter()
    .any(|code| signal_codes.contains(*code))
        || current_looks_non_primary
        || current_is_major_level_catalog_for_pathway;
    let current_looks_year_specific = signal_codes.contains("primary-source-appears-year-specific");
    let has_undergraduate_requirement_evidence = [
        "checklist-style wording",
        "explicit degree-requirements wording",
        "explicit major-requirements wording",
        "graduation requirements wording",
        "program-requirements wording",
        "student-requirements wording",
        "required-courses wording",
        "credit-structure wording",
        "major-admissions-requirements wording",
        "undergraduate-program wording",
        "undergraduate-major-admission wording",
        "undergraduate path segment",
        "requirements path segment",
        "specific bachelor route wording",
        "same-program requirement source can replace a zero-course primary",
        "same-program curriculum child can replace a zero-course overview primary",
        "same-program option/concentration child source matches the selected pathway",
        "pathway-specific official child page matches the selected pathway",
        "UW Tacoma SET undergraduate program page matches the selected major",
    ]
    .iter()
    .any(|reason| replacement_reasons.contains(*reason));
    let has_structured_requirement_page_evidence = [
        "checklist-style wording",
        "explicit degree-requirements wording",
        "explicit major-requirements wording",
        "graduation requirements wording",
        "program-requirements wording",
        "student-requirements wording",
        "required-courses wording",
        "credit-structure wording",
        "specific bachelor route wording",
        "same-program requirement source can replace a zero-course primary",
        "same-program curriculum child can replace a zero-course overview primary",
        "same-program option/concentration child source matches the selected pathway",
        "pathway-specific official child page matches the selected pathway",
        "UW Tacoma SET undergraduate program page matches the selected major",
    ]
    .iter()
    .any(|reason| replacement_reasons.contains(*reason));
    let has_explicit_requirement_evidence = [
        "explicit degree-requirements wording",
        "explicit major-requirements wording",
        "graduation requirements wording",
        "program-requirements wording",
        "student-requirements wording",
        "required-courses wording",
        "credit-structure wording",
        "major-admissions-requirements wording",
        "same-program requirement source can replace a zero-course primary",
        "same-program curriculum child can replace a zero-course overview primary",
        "same-program option/concentration child source matches the selected pathway",
    ]
    .iter()
    .any(|reason| replacement_reasons.contains(*reason));
    let has_strong_program_match = !replacement_reasons
        .contains("candidate appears to describe a different degree route")
        && [
            "official source path matches the selected pathway",
            "official source path matches the selected major",
            "official source text matches the selected pathway",
            "official source acronym matches the selected pathway",
            "official catalog credential names the selected pathway",
            "official source text matches the selected major",
            "official source acronym matches the selected major",
            "explicitly names the selected major",
            "explicitly names the selected pathway or route",
            "UW Tacoma SET undergraduate program page matches the selected major",
            "same-program requirement source can replace a zero-course primary",
            "same-program option/concentration child source matches the selected pathway",
        ]
        .iter()
        .any(|reason| replacement_reasons.contains(*reason));
    let stays_on_department_host =
        replacement_reasons.contains("stays on the current official department host");
    let stays_in_trusted_replacement_scope = stays_on_department_host
        || replacement_reasons
            .contains("same-program requirement source can replace a zero-course primary")
        || replacement_reasons
            .contains("UW Tacoma SET undergraduate program page matches the selected major")
        || replacement_reasons.contains(
            "same-program option/concentration child source matches the selected pathway",
        );
    let current_source_latest_year = target
        .get("reevaluationContext")
        .and_then(|context| context.get("currentSourceLatestYear"))
        .and_then(Value::as_f64)
        .filter(|year| year.is_finite())
        .or_else(|| {
            current_primary
                .and_then(|current| current.get("latestDetectedYear"))
                .and_then(Value::as_f64)
                .filter(|year| year.is_finite())
        });
    let alternative_latest_year = best_alternative
        .get("latestDetectedYear")
        .and_then(Value::as_f64)
        .filter(|year| year.is_finite());
    let better_sibling_by_year = current_looks_year_specific
        && current_source_latest_year
            .zip(alternative_latest_year)
            .is_some_and(|(current_year, alternative_year)| {
                alternative_year > current_year
                    && has_strong_program_match
                    && has_undergraduate_requirement_evidence
                    && stays_on_department_host
            });
    let alternative_url = best_alternative
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let stronger_current_degree_page_replacement = current_looks_year_specific
        && has_strong_program_match
        && has_structured_requirement_page_evidence
        && stays_on_department_host
        && !patterns()["linked-document"].is_match(&alternative_url)
        && !replacement_reasons.contains("overview wording")
        && !replacement_reasons.contains("graduate-program wording")
        && !replacement_reasons.contains("timeline wording");
    let combined_text = texts(
        ["url", "label", "anchorText", "pageTitle"]
            .into_iter()
            .filter_map(|key| best_alternative.get(key).cloned())
            .chain(array(best_alternative.get("pageHeadings")).iter().cloned())
            .chain(
                array(best_alternative.get("contentSnippets"))
                    .iter()
                    .cloned(),
            ),
    )
    .join(" \n");
    let pathway_specific_replacement_can_fix_miss = (current_misses_selected_pathway
        || current_is_major_level_catalog_for_pathway)
        && has_explicit_requirement_evidence
        && (best_alternative.get("sourceRole").and_then(Value::as_str) != Some("official-catalog")
            || replacement_reasons
                .contains("official catalog credential names the selected pathway"))
        && !Regex::new(r"(?i)\bminor\b")
            .expect("minor cue regex")
            .is_match(&combined_text);
    let single_route_replacement = is_single_degree_route_candidate_for_multi_pathway_major(
        target,
        best_alternative,
        &combined_text,
    );
    let minimum_score_delta = if better_sibling_by_year || stronger_current_degree_page_replacement
    {
        4.0
    } else {
        10.0
    };
    let should_replace = target.get("analysisMode").and_then(Value::as_str)
        == Some("weak-existing-primary")
        && (current_clearly_wrong
            || better_sibling_by_year
            || stronger_current_degree_page_replacement
            || pathway_specific_replacement_can_fix_miss)
        && has_undergraduate_requirement_evidence
        && has_strong_program_match
        && stays_in_trusted_replacement_scope
        && (!single_route_replacement
            || target.get("ownerType").and_then(Value::as_str) == Some("pathway"))
        && best_alternative.get("confidence").and_then(Value::as_str) == Some("high")
        && alternative_score >= 50.0
        && is_safe_weak_existing_replacement_candidate(best_alternative, target)
        && score_delta >= minimum_score_delta;
    if should_replace {
        return json!({
            "suggestedPrimary":best_alternative,
            "currentPrimary":current_primary.cloned().unwrap_or(Value::Null),
            "action":"replace-existing-primary",
            "scoreDelta":score_delta_json
        });
    }
    let review_candidate = if alternative_score >= 12.0 {
        best_alternative.clone()
    } else {
        Value::Null
    };
    json!({
        "suggestedPrimary":null,
        "currentPrimary":current_primary.cloned().unwrap_or(Value::Null),
        "action":"keep-existing-primary",
        "scoreDelta":score_delta_json,
        "reviewCandidate":review_candidate
    })
}

/// CJS ordering: score, official/targeted provenance, detected year, then locale-like URL.
pub fn compare_scored_discovery_candidates(left: &Value, right: &Value) -> Ordering {
    let left_score = left.get("score").and_then(Value::as_f64);
    let right_score = right.get("score").and_then(Value::as_f64);
    if let (Some(left_score), Some(right_score)) = (left_score, right_score) {
        let score_delta = right_score - left_score;
        if score_delta != 0.0 {
            return score_delta.partial_cmp(&0.0).unwrap_or(Ordering::Equal);
        }
    }
    let provenance_count = |candidate: &Value| {
        usize::from(candidate_has_source_kind(candidate, "official-link"))
            + usize::from(candidate_has_source_kind(
                candidate,
                "targeted-official-candidate",
            ))
    };
    let provenance_order = provenance_count(right).cmp(&provenance_count(left));
    if provenance_order != Ordering::Equal {
        return provenance_order;
    }
    let year = |candidate: &Value| {
        candidate
            .get("latestDetectedYear")
            .and_then(Value::as_i64)
            .unwrap_or(i64::MIN)
    };
    let year_order = year(right).cmp(&year(left));
    if year_order != Ordering::Equal {
        return year_order;
    }
    let left_url = left.get("url").and_then(Value::as_str).unwrap_or_default();
    let right_url = right.get("url").and_then(Value::as_str).unwrap_or_default();
    left_url
        .to_lowercase()
        .cmp(&right_url.to_lowercase())
        .then_with(|| left_url.cmp(right_url))
}

fn has_positive_js_length(value: &Value) -> bool {
    match value {
        Value::Array(values) => !values.is_empty(),
        Value::String(value) => !value.is_empty(),
        Value::Object(value) => value
            .get("length")
            .map(|length| candidate_number_or_zero(Some(length)) > 0.0)
            .unwrap_or(false),
        _ => false,
    }
}

/// Rust port of discovery's bounded deeper-fetch decision for existing candidate maps.
pub fn should_run_deeper_discovery(target: &Value, candidates: &[Value]) -> bool {
    if !target.get("existingPrimaryUrl").is_some_and(is_truthy)
        || target.get("analysisMode").and_then(Value::as_str) == Some("weak-existing-primary")
    {
        return true;
    }
    let mut sorted_candidates = candidates.iter().collect::<Vec<_>>();
    sorted_candidates.sort_by(|left, right| compare_scored_discovery_candidates(left, right));
    let existing_url = target.get("existingPrimaryUrl");
    let current_primary = sorted_candidates
        .iter()
        .find(|candidate| candidate.get("url") == existing_url)
        .copied();
    let top_candidate = sorted_candidates.first().copied();
    if current_primary.is_none() && top_candidate.is_none() {
        return true;
    }
    if target
        .get("reevaluationSignals")
        .filter(|signals| !signals.is_null())
        .is_some_and(has_positive_js_length)
    {
        return true;
    }
    let current_score = candidate_score_or_negative_infinity(
        current_primary.and_then(|candidate| candidate.get("score")),
    );
    if current_score < 28.0 {
        return true;
    }
    top_candidate.is_some_and(|candidate| {
        candidate.get("confidence").and_then(Value::as_str) != Some("high")
    })
}

/// Seeds a weak-primary discovery run with the source's official origin unless already tracked.
pub fn build_official_site_root_seed_pages(target: &Value) -> Vec<Value> {
    if target.get("analysisMode").and_then(Value::as_str) != Some("weak-existing-primary")
        || !target.get("existingPrimaryUrl").is_some_and(is_truthy)
    {
        return Vec::new();
    }
    let existing_url = js_string(target.get("existingPrimaryUrl").expect("truthy URL field"));
    let Ok(parsed) = url::Url::parse(&existing_url) else {
        return Vec::new();
    };
    let origin = parsed.origin().ascii_serialization();
    let normalized_origin = url::Url::parse(&origin)
        .map(|parsed_origin| parsed_origin.to_string())
        .unwrap_or_else(|_| origin.trim().to_string());
    if normalized_origin.is_empty()
        || array(target.get("officialLinks"))
            .iter()
            .any(|link| link.get("url") == Some(&Value::String(normalized_origin.clone())))
    {
        return Vec::new();
    }
    vec![json!({
        "url": normalized_origin,
        "sourceKind": "official-site-root"
    })]
}

fn clean_pathway_slug_variant(value: &str) -> String {
    let mut slug = value.to_lowercase();
    for suffix in ["-and", "-or"] {
        if let Some(prefix) = slug.strip_suffix(suffix) {
            slug = prefix.to_string();
            break;
        }
    }
    slug.split('-')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn add_pathway_slug_variant(variants: &mut Vec<String>, value: Option<&Value>) {
    let slug = clean_pathway_slug_variant(&slugify_for_search(value).replace(' ', "-"));
    if slug.len() < 2 {
        return;
    }
    let compound_suffix = ["-option-and-concentration", "-concentration-and-option"]
        .iter()
        .any(|suffix| slug.ends_with(suffix));
    if !compound_suffix {
        variants.push(slug.clone());
    }
    let mut reductions = Vec::new();
    if let Some(prefix) = slug.strip_suffix("-option-and-concentration") {
        reductions.push(format!("{prefix}-option"));
    }
    if let Some(prefix) = slug.strip_suffix("-concentration-and-option") {
        reductions.push(format!("{prefix}-option"));
    }
    for suffix in [
        "-option",
        "-concentration",
        "-track",
        "-pathway",
        "-route",
        "-specialization",
    ] {
        if let Some(prefix) = slug.strip_suffix(suffix) {
            reductions.push(prefix.to_string());
            break;
        }
    }
    variants.extend(
        reductions
            .into_iter()
            .map(|reduction| clean_pathway_slug_variant(&reduction))
            .filter(|reduction| !reduction.is_empty() && reduction != &slug),
    );
}

fn build_pathway_slug_variants(target: &Value) -> Vec<String> {
    let mut variants = Vec::new();
    add_pathway_slug_variant(&mut variants, target.get("pathwayId"));
    add_pathway_slug_variant(&mut variants, target.get("label"));
    let label = target
        .get("label")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    for captures in patterns()["pathway-parenthetical"].captures_iter(&label) {
        let Some(acronym) = captures.get(1).map(|value| {
            clean_pathway_slug_variant(
                &slugify_for_search(Some(&Value::String(value.as_str().to_string())))
                    .replace(' ', "-"),
            )
        }) else {
            continue;
        };
        if acronym.len() < 2 || acronym.len() > 8 {
            continue;
        }
        variants.push(acronym.clone());
        if patterns()["official-pathway-option"].is_match(&label) {
            variants.push(format!("{acronym}-option"));
        }
        if patterns()["official-pathway-concentration"].is_match(&label) {
            variants.push(format!("{acronym}-concentration"));
        }
        if patterns()["official-pathway-track"].is_match(&label) {
            variants.push(format!("{acronym}-track"));
        }
    }
    variants.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    variants.dedup();
    variants.truncate(8);
    variants
}

fn build_hub_child_candidate_urls(hub_url: &str, slugs: &[String]) -> Vec<String> {
    let Ok(parsed) = Url::parse(hub_url) else {
        return Vec::new();
    };
    let path_segments = parsed
        .path_segments()
        .into_iter()
        .flatten()
        .filter(|segment| !segment.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    if path_segments
        .iter()
        .any(|segment| patterns()["pathway-hub-document-extension"].is_match(segment))
    {
        return Vec::new();
    }
    let last_segment = path_segments.last().map(String::as_str).unwrap_or_default();
    let is_hub = patterns()["pathway-hub-strict-terminal-segment"].is_match(last_segment)
        || patterns()["pathway-hub-strict-label"].is_match(hub_url);
    if !is_hub || path_segments.is_empty() {
        return Vec::new();
    }
    let child_base_segments = if patterns()["pathway-hub-terminal-segment"].is_match(last_segment) {
        &path_segments[..path_segments.len() - 1]
    } else {
        &path_segments[..]
    };
    if child_base_segments.is_empty() {
        return Vec::new();
    }
    let mut urls = Vec::new();
    for slug in slugs {
        if let Ok(mut child) = Url::parse(hub_url) {
            let path_updated = match child.path_segments_mut() {
                Ok(mut segments) => {
                    segments
                        .clear()
                        .extend(child_base_segments.iter())
                        .push(slug);
                    true
                }
                Err(()) => false,
            };
            if path_updated {
                child.set_query(None);
                child.set_fragment(None);
                urls.push(child.to_string());
            }
        }
        if patterns()["pathway-hub-anchor-segment"].is_match(last_segment)
            && let Ok(mut anchor) = Url::parse(hub_url)
        {
            anchor.set_query(None);
            anchor.set_fragment(Some(slug));
            urls.push(anchor.to_string());
        }
    }
    urls.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    urls.dedup();
    urls
}

/// Mirrors CJS inference of selected pathway child URLs from official option/concentration hubs.
pub fn build_inferred_pathway_hub_child_source_candidates(
    target: &Value,
    links: &[Value],
) -> Vec<Value> {
    if target.get("ownerType").and_then(Value::as_str) != Some("pathway")
        || !target.get("pathwayId").is_some_and(is_truthy)
    {
        return Vec::new();
    }
    let slugs = build_pathway_slug_variants(target);
    if slugs.is_empty() {
        return Vec::new();
    }
    let target_label = target
        .get("label")
        .map(js_string)
        .unwrap_or_else(|| "undefined".to_string());
    let mut seen_urls = HashSet::new();
    let mut candidates = Vec::new();
    for link in links {
        let Some(hub_url) = normalize_candidate_url(link.get("url")) else {
            continue;
        };
        let label = link
            .get("label")
            .filter(|value| !value.is_null())
            .map(js_string)
            .unwrap_or_default();
        let searchable = format!("{label} {hub_url}");
        let terminal = Url::parse(&hub_url)
            .ok()
            .and_then(|url| {
                url.path_segments().and_then(|segments| {
                    segments
                        .filter(|segment| !segment.is_empty())
                        .last()
                        .map(str::to_string)
                })
            })
            .unwrap_or_default();
        if !patterns()["pathway-hub-strict-label"].is_match(&searchable)
            && !patterns()["pathway-hub-strict-terminal-segment"].is_match(&terminal)
        {
            continue;
        }
        for url in build_hub_child_candidate_urls(&hub_url, &slugs) {
            if url == hub_url || !seen_urls.insert(url.clone()) {
                continue;
            }
            candidates.push(json!({
                "url":url,
                "label":format!("{target_label} inferred option/concentration requirements"),
                "anchorText":target.get("label").cloned().unwrap_or(Value::Null),
                "linkText":target.get("label").cloned().unwrap_or(Value::Null),
                "sourcePageUrl":hub_url,
                "discoveredFromUrl":hub_url,
                "sourceKind":"inferred-hub-child-candidate",
                "discoveryDepth":1,
                "requiresVerification":true
            }));
            if candidates.len() == 12 {
                return candidates;
            }
        }
    }
    candidates
}

fn first_truthy_candidate_value(values: &[Option<&Value>]) -> Value {
    values
        .iter()
        .flatten()
        .find(|value| is_truthy(value))
        .map(|value| (**value).clone())
        .unwrap_or(Value::Null)
}

fn first_non_nullish_candidate_value(values: &[Option<&Value>]) -> Option<Value> {
    values
        .iter()
        .flatten()
        .find(|value| !value.is_null())
        .map(|value| (**value).clone())
}

fn candidate_string_list(values: &[Value], max_items: Option<usize>) -> Value {
    let mut unique = Vec::<String>::new();
    for value in values {
        if let Some(value) = value.as_array() {
            for item in value {
                if is_truthy(item) {
                    let item = js_string(item);
                    if !unique.contains(&item) {
                        unique.push(item);
                    }
                }
            }
        }
    }
    unique.sort_by(|left, right| {
        left.to_lowercase()
            .cmp(&right.to_lowercase())
            .then_with(|| left.cmp(right))
    });
    if let Some(max_items) = max_items {
        unique.truncate(max_items);
    }
    Value::Array(unique.into_iter().map(Value::String).collect())
}

fn candidate_number_or_zero(value: Option<&Value>) -> f64 {
    match value {
        None | Some(Value::Null) => 0.0,
        Some(Value::Number(value)) => value.as_f64().unwrap_or(f64::NAN),
        Some(Value::Bool(value)) => f64::from(u8::from(*value)),
        Some(Value::String(value)) if value.trim().is_empty() => 0.0,
        Some(Value::String(value)) => value.parse().unwrap_or(f64::NAN),
        Some(Value::Array(values)) if values.is_empty() => 0.0,
        Some(Value::Array(values)) if values.len() == 1 => candidate_number_or_zero(values.first()),
        Some(Value::Array(_)) | Some(Value::Object(_)) => f64::NAN,
    }
}

fn candidate_score_or_negative_infinity(value: Option<&Value>) -> f64 {
    match value {
        None | Some(Value::Null) => f64::NEG_INFINITY,
        Some(value) => candidate_number_or_zero(Some(value)),
    }
}

fn candidate_json_number(value: f64) -> Value {
    serde_json::Number::from_f64(value)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

/// Rust port of discovery's candidate merge, including verification precedence and metadata unions.
pub fn merge_scored_discovery_candidates(existing: &Value, incoming: &Value) -> Value {
    let incoming_verifies_existing = existing.get("requiresVerification")
        == Some(&Value::Bool(true))
        && incoming.get("verified") == Some(&Value::Bool(true));
    let existing_verifies_incoming = incoming.get("requiresVerification")
        == Some(&Value::Bool(true))
        && existing.get("verified") == Some(&Value::Bool(true));
    let existing_score = candidate_score_or_negative_infinity(existing.get("score"));
    let incoming_score = candidate_score_or_negative_infinity(incoming.get("score"));
    let use_incoming = if incoming_verifies_existing {
        true
    } else if existing_verifies_incoming {
        false
    } else {
        incoming_score > existing_score
    };
    let winning = if use_incoming { incoming } else { existing };
    let losing = if use_incoming { existing } else { incoming };
    let mut merged = losing.as_object().cloned().unwrap_or_default();
    if let Some(winner_fields) = winning.as_object() {
        merged.extend(winner_fields.clone());
    }

    for field in [
        "label",
        "anchorText",
        "linkText",
        "pageTitle",
        "sourcePageUrl",
        "discoveredFromUrl",
        "sectionAnchor",
    ] {
        let value = first_truthy_candidate_value(&[
            winning.get(field),
            existing.get(field),
            incoming.get(field),
        ]);
        merged.insert(field.to_string(), value);
    }
    for field in ["sourceRole", "sourceRoleStatus", "parserType"] {
        let value = first_truthy_candidate_value(&[
            winning.get(field),
            existing.get(field),
            incoming.get(field),
        ]);
        merged.insert(
            field.to_string(),
            if value.is_null() {
                Value::String(
                    if field == "parserType" {
                        "unknown"
                    } else {
                        "ignored"
                    }
                    .to_string(),
                )
            } else {
                value
            },
        );
    }
    merged.insert(
        "pageHeadings".to_string(),
        candidate_string_list(
            &[
                existing
                    .get("pageHeadings")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
                incoming
                    .get("pageHeadings")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
            ],
            None,
        ),
    );
    merged.insert(
        "contentSnippets".to_string(),
        candidate_string_list(
            &[
                existing
                    .get("contentSnippets")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
                incoming
                    .get("contentSnippets")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
            ],
            Some(24),
        ),
    );
    merged.insert(
        "sourceKinds".to_string(),
        candidate_string_list(
            &[
                existing
                    .get("sourceKinds")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
                incoming
                    .get("sourceKinds")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
            ],
            None,
        ),
    );
    for field in [
        "supportOnly",
        "canBePrimary",
        "canCreateSchedulableRows",
        "requiresVerification",
    ] {
        let value = first_non_nullish_candidate_value(&[
            winning.get(field),
            existing.get(field),
            incoming.get(field),
        ]);
        merged.insert(
            field.to_string(),
            Value::Bool(value.as_ref().is_some_and(is_truthy)),
        );
    }
    merged.insert(
        "verified".to_string(),
        Value::Bool(
            [
                winning.get("verified"),
                existing.get("verified"),
                incoming.get("verified"),
            ]
            .iter()
            .any(|value| value.is_some_and(|value| is_truthy(value))),
        ),
    );
    merged.insert(
        "sameDepartment".to_string(),
        Value::Bool(
            [
                winning.get("sameDepartment"),
                existing.get("sameDepartment"),
                incoming.get("sameDepartment"),
            ]
            .iter()
            .any(|value| value.is_some_and(|value| is_truthy(value))),
        ),
    );
    for field in ["sameMajorIdentityScore", "pathwayIdentityScore"] {
        let existing_value = candidate_number_or_zero(existing.get(field));
        let incoming_value = candidate_number_or_zero(incoming.get(field));
        let maximum = if existing_value.is_nan() || incoming_value.is_nan() {
            f64::NAN
        } else {
            existing_value.max(incoming_value)
        };
        merged.insert(field.to_string(), candidate_json_number(maximum));
    }
    let existing_depth = match existing.get("discoveryDepth") {
        None | Some(Value::Null) => f64::INFINITY,
        Some(value) => candidate_number_or_zero(Some(value)),
    };
    let incoming_depth = match incoming.get("discoveryDepth") {
        None | Some(Value::Null) => f64::INFINITY,
        Some(value) => candidate_number_or_zero(Some(value)),
    };
    let minimum_depth = if existing_depth.is_nan() || incoming_depth.is_nan() {
        f64::NAN
    } else {
        existing_depth.min(incoming_depth)
    };
    merged.insert(
        "discoveryDepth".to_string(),
        candidate_json_number(minimum_depth),
    );
    let years = collect_years([
        existing
            .get("detectedYears")
            .cloned()
            .unwrap_or_else(|| json!([])),
        incoming
            .get("detectedYears")
            .cloned()
            .unwrap_or_else(|| json!([])),
    ]);
    let latest_year = years.last().copied();
    merged.insert(
        "detectedYears".to_string(),
        Value::Array(years.iter().map(|year| json!(year)).collect()),
    );
    merged.insert(
        "latestDetectedYear".to_string(),
        latest_year.map_or(Value::Null, |year| json!(year)),
    );
    merged.insert(
        "reasons".to_string(),
        first_non_nullish_candidate_value(&[winning.get("reasons")]).unwrap_or_else(|| json!([])),
    );
    for field in ["score", "confidence"] {
        if let Some(value) = winning.get(field) {
            merged.insert(field.to_string(), value.clone());
        } else {
            merged.remove(field);
        }
    }
    Value::Object(merged)
}

/// CJS parser-family projection for a candidate/source-role pair.
pub fn discovery_parser_type(candidate: &Value, source_role: &str) -> String {
    static DOCUMENT_URL: OnceLock<Regex> = OnceLock::new();
    static WORKSHEET_CUE: OnceLock<Regex> = OnceLock::new();
    static CURRICULUM_HTML: OnceLock<Regex> = OnceLock::new();
    let url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default()
        .to_lowercase();
    let is_document = DOCUMENT_URL
        .get_or_init(|| {
            Regex::new(r"(?i)\.(?:pdf|docx)(?:$|[?#])").expect("valid document URL pattern")
        })
        .is_match(&url);
    let candidate_text = texts(
        ["label", "anchorText", "linkText", "pageTitle", "url"]
            .into_iter()
            .filter_map(|key| candidate.get(key).cloned()),
    )
    .join(" ");
    let is_worksheet_document = is_document
        && WORKSHEET_CUE
            .get_or_init(|| {
                Regex::new(r"(?i)(?-u:\b)(?:worksheet|check\s*list|checklist)(?-u:\b)")
                    .expect("valid worksheet cue pattern")
            })
            .is_match(&candidate_text);
    let is_curriculum_html = CURRICULUM_HTML
        .get_or_init(|| {
            Regex::new(r"(?i)/curriculum(?:[/?#]|$)|(?-u:\b)curriculum(?-u:\b)")
                .expect("valid curriculum URL pattern")
        })
        .is_match(&url);
    match source_role {
        "official-catalog" => "catalog-page",
        "primary-degree-requirements" | "pathway-degree-sheet" => {
            if is_worksheet_document {
                "pdf-worksheet"
            } else if is_document {
                "pdf-degree-sheet"
            } else if is_curriculum_html {
                "html-curriculum-page"
            } else {
                "html-degree-page"
            }
        }
        "department-requirements" => {
            if is_document {
                "generic-pdf"
            } else {
                "html-overview-page"
            }
        }
        "admission-prerequisite-source" | "admissions-preparation" => {
            if is_document {
                "generic-pdf"
            } else {
                "html-admissions-page"
            }
        }
        "curriculum-map" => {
            if is_worksheet_document {
                "pdf-worksheet"
            } else if is_document {
                "pdf-degree-sheet"
            } else {
                "html-curriculum-page"
            }
        }
        "sample-schedule"
        | "approved-course-list"
        | "elective-list"
        | "upper-division-prerequisite-table"
        | "non-schedulable-course-list"
        | "support-source" => {
            if is_document {
                "generic-pdf"
            } else {
                "generic-html"
            }
        }
        _ => {
            if is_document {
                "generic-pdf"
            } else {
                "generic-html"
            }
        }
    }
    .to_string()
}

/// CJS source-role classifier for a manually linked official source.
pub fn official_link_role(link: &Value) -> &'static str {
    let label = link
        .get("label")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let url = link
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let searchable = format!("{label} {url}").to_lowercase();
    let matches = |key: &str| patterns()[key].is_match(&searchable);
    if matches("official-pathway-sheet") && matches("official-pathway-cue") {
        return "pathway-degree-sheet";
    }
    if matches("official-approved-course-list") {
        return "approved-course-list";
    }
    if matches("official-elective-list") {
        return "elective-list";
    }
    if matches("official-upper-division-prerequisite") {
        return "upper-division-prerequisite-table";
    }
    if matches("official-non-schedulable-course-list") {
        return "non-schedulable-course-list";
    }
    if matches("official-admission-prerequisite") {
        return "admission-prerequisite-source";
    }
    if matches("official-support-cue") {
        return "support-source";
    }
    if matches("official-degree-requirements") {
        return "degree-requirements";
    }
    if matches("official-equivalency") {
        return "equivalency";
    }
    if matches("official-availability") {
        return "availability";
    }
    if matches("official-worksheet") {
        return "worksheet";
    }
    if matches("official-catalog") {
        return "catalog";
    }
    if matches("official-admissions") {
        return "admissions";
    }
    if matches("official-curriculum") {
        return "curriculum";
    }
    if matches("official-overview") {
        return "overview";
    }
    "other"
}

/// CJS parser-family projection for a manually linked official source and its classified role.
pub fn official_link_parser_type(link: &Value, role: &str) -> String {
    let url = link
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default()
        .to_lowercase();
    let is_pdf = patterns()["official-pdf"].is_match(&url);
    let is_docx = patterns()["official-docx"].is_match(&url);
    let is_document = is_pdf || is_docx;
    let searchable = texts(
        ["label", "anchorText", "linkText", "pageTitle", "url"]
            .into_iter()
            .filter_map(|key| link.get(key).cloned()),
    )
    .join(" ");
    let worksheet_document =
        is_document && patterns()["official-worksheet-document"].is_match(&searchable);
    if role == "availability" {
        return "annual-schedule-pdf".to_string();
    }
    if role == "equivalency" {
        return "equivalency-guide".to_string();
    }
    if role == "catalog" {
        return "catalog-page".to_string();
    }
    if is_document && (role == "worksheet" || worksheet_document) {
        return "pdf-worksheet".to_string();
    }
    if is_document && ["degree-requirements", "curriculum", "pathway-degree-sheet"].contains(&role)
    {
        return "pdf-degree-sheet".to_string();
    }
    if is_document {
        return "generic-pdf".to_string();
    }
    match role {
        "degree-requirements" | "pathway-degree-sheet" => "html-degree-page".to_string(),
        "admissions" | "admission-prerequisite-source" => "html-admissions-page".to_string(),
        "curriculum" => "html-curriculum-page".to_string(),
        "overview" => "html-overview-page".to_string(),
        _ if url.starts_with("http://") || url.starts_with("https://") => {
            "generic-html".to_string()
        }
        _ => "unknown".to_string(),
    }
}

fn discovery_source_identity_text(candidate: &Value) -> String {
    texts(
        ["url", "label", "anchorText", "linkText", "pageTitle"]
            .into_iter()
            .filter_map(|key| candidate.get(key).cloned()),
    )
    .join(" ")
    .to_lowercase()
}

fn source_role_metadata(source_role: &str) -> (&'static str, bool, &'static str) {
    match source_role {
        "official-catalog" => ("primary", true, "official UW General Catalog program page"),
        "primary-degree-requirements" => {
            ("primary", true, "primary degree requirements source role")
        }
        "department-requirements" => ("primary", true, "department requirements source role"),
        "pathway-degree-sheet" => ("primary", true, "pathway degree sheet source role"),
        "approved-course-list" => ("support", false, "approved course list support source role"),
        "elective-list" => ("support", false, "elective list support source role"),
        "upper-division-prerequisite-table" => (
            "non-schedulable",
            false,
            "upper-division prerequisite table source role",
        ),
        "non-schedulable-course-list" => (
            "non-schedulable",
            false,
            "non-schedulable course list source role",
        ),
        "support-source" => ("support", false, "official support source role"),
        "admission-prerequisite-source" => (
            "support",
            false,
            "admission prerequisite support source role",
        ),
        "admissions-preparation" => ("support", false, "admissions or preparation source role"),
        "sample-schedule" => (
            "support",
            false,
            "sample schedule supports planning but is not requirement authority",
        ),
        "curriculum-map" => ("support", false, "curriculum map source role"),
        "transfer-equivalency" => (
            "support",
            false,
            "transfer equivalency is not degree-requirement authority",
        ),
        "matched-grc-track" => (
            "support",
            false,
            "matched Green River track is not UW requirement authority",
        ),
        "old-archival" => ("ignored", false, "old or archival source role"),
        _ => ("ignored", false, "ignored source role"),
    }
}

/// CJS role metadata, including the safe ignored-role fallback for unknown keys.
pub fn discovery_source_role_metadata(source_role: &str) -> Value {
    let (status, can_create_schedulable_rows, reason) = source_role_metadata(source_role);
    json!({
        "status": status,
        "canCreateSchedulableRows": can_create_schedulable_rows,
        "reason": reason
    })
}

/// Returns the CJS role-specific base score and its initial reason.
pub fn score_discovery_source_role(source_role: &str) -> DiscoveryTextScore {
    let score = match source_role {
        "official-catalog" => 32,
        "primary-degree-requirements" => 34,
        "department-requirements" => 22,
        "pathway-degree-sheet" => 28,
        "approved-course-list" | "elective-list" => 8,
        "upper-division-prerequisite-table" => 5,
        "non-schedulable-course-list" => 4,
        "support-source" | "admission-prerequisite-source" => 6,
        "admissions-preparation" => 4,
        "sample-schedule" => 2,
        "curriculum-map" => 8,
        "transfer-equivalency" => -30,
        "matched-grc-track" => -34,
        "old-archival" => -80,
        _ => -60,
    };
    let metadata = discovery_source_role_metadata(source_role);
    DiscoveryTextScore {
        score,
        reasons: vec![metadata["reason"].as_str().unwrap_or_default().to_string()],
    }
}

/// Builds the role-derived subset of a scored discovery candidate.
pub fn build_discovery_candidate_role_fields(candidate: &Value, source_role: &str) -> Value {
    let metadata = discovery_source_role_metadata(source_role);
    json!({
        "sourceRole": source_role,
        "sourceRoleStatus": metadata["status"],
        "parserType": discovery_parser_type(candidate, source_role),
        "canCreateSchedulableRows": metadata["canCreateSchedulableRows"],
        "reasons": [metadata["reason"]]
    })
}

/// CJS source-role classification priority for a discovered candidate.
pub fn classify_source_discovery_role(candidate: &Value) -> &'static str {
    let mut searchable_values = ["url", "label", "anchorText", "pageTitle"]
        .into_iter()
        .filter_map(|key| candidate.get(key).cloned())
        .collect::<Vec<_>>();
    searchable_values.extend(array(candidate.get("pageHeadings")).iter().cloned());
    searchable_values.extend(array(candidate.get("contentSnippets")).iter().cloned());
    let searchable = texts(searchable_values).join(" \n ").to_lowercase();
    if searchable.trim().is_empty() {
        return "ignored";
    }
    if searchable.contains("/saml/login")
        || searchable.contains("shibboleth.sso/login")
        || searchable.contains("/wp-login")
        || patterns()["classify-contact-url"].is_match(&searchable)
    {
        return "ignored";
    }
    if patterns()["classify-uw-catalog-program"].is_match(&searchable) {
        return "official-catalog";
    }
    let url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    if patterns()["classify-tacoma-set-undergrad-url"].is_match(&url) {
        if patterns()["requirement-cue"].is_match(&searchable)
            || patterns()["primary-requirement-cue"].is_match(&searchable)
            || patterns()["official-admission-prerequisite"].is_match(&searchable)
            || patterns()["classify-tacoma-requirement"].is_match(&searchable)
        {
            return "primary-degree-requirements";
        }
        return "department-requirements";
    }
    if patterns()["classify-archival"].is_match(&searchable) {
        return "old-archival";
    }
    if patterns()["classify-transfer-equivalency"].is_match(&searchable) {
        return "transfer-equivalency";
    }
    let source_identity = discovery_source_identity_text(candidate);
    if patterns()["classify-grc-source-identity"].is_match(&source_identity) {
        return "matched-grc-track";
    }
    if patterns()["official-support-cue"].is_match(&source_identity) {
        return "support-source";
    }
    if patterns()["classify-sample-schedule"].is_match(&searchable) {
        return "sample-schedule";
    }
    if patterns()["classify-degree-map"].is_match(&searchable) {
        return "curriculum-map";
    }
    if patterns()["official-pathway-sheet"].is_match(&searchable)
        && patterns()["official-pathway-cue"].is_match(&searchable)
    {
        return "pathway-degree-sheet";
    }
    if patterns()["official-approved-course-list"].is_match(&searchable) {
        return "approved-course-list";
    }
    if patterns()["official-elective-list"].is_match(&searchable) {
        return "elective-list";
    }
    if patterns()["official-upper-division-prerequisite"].is_match(&searchable) {
        return "upper-division-prerequisite-table";
    }
    if patterns()["official-non-schedulable-course-list"].is_match(&searchable) {
        return "non-schedulable-course-list";
    }
    if patterns()["official-admission-prerequisite"].is_match(&searchable) {
        return "admission-prerequisite-source";
    }
    if patterns()["primary-requirement-cue"].is_match(&searchable)
        || patterns()["official-pathway-sheet"].is_match(&searchable)
        || patterns()["dedicated-requirement-cue"].is_match(&searchable)
        || patterns()["classify-primary-requirement-url"].is_match(&url)
    {
        return "primary-degree-requirements";
    }
    if patterns()["official-support-cue"].is_match(&searchable) {
        return "support-source";
    }
    if patterns()["classify-admissions-preparation"].is_match(&searchable) {
        return "admissions-preparation";
    }
    if patterns()["classify-curriculum-fallback"].is_match(&searchable) {
        return "curriculum-map";
    }
    if patterns()["classify-department-fallback"].is_match(&searchable) {
        return "department-requirements";
    }
    "ignored"
}

fn candidate_link_text(candidate: &Value) -> String {
    let value = ["linkText", "anchorText", "label", "pageTitle"]
        .into_iter()
        .filter_map(|key| candidate.get(key))
        .find(|value| !value.is_null());
    let text = value.map(js_string).unwrap_or_default();
    super::requirement_shape::normalize_js_whitespace(&text)
}

fn candidate_section_anchor(url: &str) -> Option<String> {
    if let Ok(parsed) = url::Url::parse(url) {
        return parsed.fragment().map(|fragment| format!("#{fragment}"));
    }
    static FALLBACK: OnceLock<Regex> = OnceLock::new();
    FALLBACK
        .get_or_init(|| Regex::new(r"#.+$").expect("valid section-anchor fallback regex"))
        .find(url)
        .map(|matched| matched.as_str().to_string())
}

fn normalize_candidate_url(value: Option<&Value>) -> Option<String> {
    let raw = value
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let normalized = url::Url::parse(&raw)
        .map(|parsed| parsed.to_string())
        .unwrap_or_else(|_| trim_ecmascript_whitespace(&raw).to_string());
    (!normalized.is_empty()).then_some(normalized)
}

fn candidate_discovery_metadata(
    target: &Value,
    candidate: &Value,
    source_role: &str,
    source_role_status: &str,
) -> Value {
    let discovered_from_url = ["discoveredFromUrl", "sourcePageUrl", "parentUrl"]
        .into_iter()
        .filter_map(|key| candidate.get(key))
        .find(|value| !value.is_null())
        .cloned()
        .unwrap_or(Value::Null);
    let link_text = candidate_link_text(candidate);
    let combined_text = [
        candidate.get("url"),
        candidate.get("label"),
        candidate.get("anchorText"),
        candidate.get("linkText"),
        candidate.get("pageTitle"),
    ]
    .into_iter()
    .flatten()
    .filter(|value| is_truthy(value))
    .map(js_string)
    .chain(
        ["pageHeadings", "contentSnippets"]
            .into_iter()
            .filter_map(|key| candidate.get(key).and_then(Value::as_array))
            .flatten()
            .filter(|value| is_truthy(value))
            .map(js_string),
    )
    .collect::<Vec<_>>()
    .join(" \\n")
    .to_lowercase();
    let identity_text =
        build_candidate_scoring_text(candidate, Some(&combined_text)).to_lowercase();
    let same_major_identity_score = identity_overlap_score(
        &target
            .get("title")
            .filter(|value| !value.is_null())
            .map(js_string)
            .unwrap_or_default(),
        candidate,
        Some(&identity_text),
    );
    let pathway_identity_score =
        score_discovery_pathway_identity(target, candidate, Some(&identity_text));
    let source_url = if discovered_from_url.is_null() {
        String::new()
    } else {
        js_string(&discovered_from_url)
    };
    let candidate_url = candidate
        .get("url")
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_default();
    let same_department = is_same_department_url(&source_url, &candidate_url);
    json!({
        "discoveredFromUrl":discovered_from_url,
        "linkText":if link_text.is_empty() { Value::Null } else { Value::String(link_text) },
        "supportOnly":source_role_status == "support",
        "canBePrimary":discovery_source_role_metadata(source_role)["canCreateSchedulableRows"],
        "sectionAnchor":candidate_section_anchor(&candidate_url),
        "sameDepartment":same_department,
        "sameMajorIdentityScore":same_major_identity_score,
        "pathwayIdentityScore":pathway_identity_score
    })
}

/// Add one candidate using CJS discovery normalization, scoring, metadata, and duplicate merge behavior.
pub fn add_scored_discovery_candidate(
    candidate_map: &mut HashMap<String, Value>,
    target: &Value,
    raw_candidate: &Value,
) {
    let Some(normalized_url) = normalize_candidate_url(raw_candidate.get("url")) else {
        return;
    };
    let mut candidate = raw_candidate.clone();
    candidate["url"] = Value::String(normalized_url.clone());
    let scored = score_discovery_candidate(target, &candidate);
    let has_page_evidence = candidate.get("pageTitle").is_some_and(is_truthy)
        || ["pageHeadings", "contentSnippets"]
            .into_iter()
            .filter_map(|key| candidate.get(key).and_then(Value::as_array))
            .any(|items| !items.is_empty());
    let requires_verification = candidate.get("requiresVerification") == Some(&Value::Bool(true))
        || (candidate.get("sourceKind").and_then(Value::as_str) == Some("discovered-anchor")
            && !has_page_evidence);
    let verified = candidate.get("verified") == Some(&Value::Bool(true))
        || (candidate.get("verified") != Some(&Value::Bool(false)) && has_page_evidence);
    let source_role = scored["sourceRole"].as_str().unwrap_or("ignored");
    let source_role_status = scored["sourceRoleStatus"].as_str().unwrap_or("ignored");
    candidate["sourceRole"] = Value::String(source_role.to_string());
    candidate["sourceRoleStatus"] = Value::String(source_role_status.to_string());
    let metadata =
        candidate_discovery_metadata(target, &candidate, source_role, source_role_status);
    let source_kind = candidate.get("sourceKind").cloned().unwrap_or(Value::Null);
    let source_kinds = if is_truthy(&source_kind) {
        vec![source_kind]
    } else {
        Vec::new()
    };
    let discovery_depth = candidate
        .get("discoveryDepth")
        .and_then(Value::as_f64)
        .filter(|depth| depth.is_finite())
        .unwrap_or(0.0);
    let merged_candidate = json!({
        "url":normalized_url,
        "label":candidate.get("label").filter(|value| !value.is_null()).cloned().unwrap_or(Value::Null),
        "anchorText":candidate.get("anchorText").filter(|value| !value.is_null()).cloned().unwrap_or(Value::Null),
        "linkText":metadata["linkText"],
        "pageTitle":candidate.get("pageTitle").filter(|value| !value.is_null()).cloned().unwrap_or(Value::Null),
        "pageHeadings":candidate.get("pageHeadings").filter(|value| !value.is_null()).cloned().unwrap_or_else(|| json!([])),
        "contentSnippets":candidate.get("contentSnippets").filter(|value| !value.is_null()).cloned().unwrap_or_else(|| json!([])),
        "sourcePageUrl":candidate.get("sourcePageUrl").filter(|value| !value.is_null()).cloned().unwrap_or(Value::Null),
        "discoveredFromUrl":metadata["discoveredFromUrl"],
        "sourceKinds":source_kinds,
        "sourceRole":source_role,
        "sourceRoleStatus":source_role_status,
        "supportOnly":metadata["supportOnly"],
        "canBePrimary":metadata["canBePrimary"],
        "parserType":scored["parserType"],
        "canCreateSchedulableRows":scored["canCreateSchedulableRows"],
        "requiresVerification":requires_verification,
        "verified":verified,
        "sectionAnchor":metadata["sectionAnchor"],
        "sameDepartment":metadata["sameDepartment"],
        "sameMajorIdentityScore":metadata["sameMajorIdentityScore"],
        "pathwayIdentityScore":metadata["pathwayIdentityScore"],
        "discoveryDepth":discovery_depth,
        "score":scored["score"],
        "confidence":scored["confidence"],
        "reasons":scored["reasons"],
        "detectedYears":scored.get("detectedYears").filter(|value| !value.is_null()).cloned().unwrap_or_else(|| json!([])),
        "latestDetectedYear":scored.get("latestDetectedYear").filter(|value| !value.is_null()).cloned().unwrap_or(Value::Null)
    });
    let merged = match candidate_map.remove(&normalized_url) {
        Some(current) => merge_scored_discovery_candidates(&current, &merged_candidate),
        None => merged_candidate,
    };
    candidate_map.insert(normalized_url, merged);
}

pub fn is_primary_candidate_eligible_for_retention(candidate: &Value) -> bool {
    !candidate.is_null()
        && !is_skip_navigation_discovery_candidate(candidate)
        && !(candidate.get("requiresVerification") == Some(&Value::Bool(true))
            && candidate.get("verified") != Some(&Value::Bool(true)))
        && candidate.get("canCreateSchedulableRows") != Some(&Value::Bool(false))
        && candidate.get("canBePrimary") != Some(&Value::Bool(false))
        && candidate.get("sourceRoleStatus").and_then(Value::as_str) == Some("primary")
}

pub fn is_support_discovery_candidate(candidate: &Value) -> bool {
    candidate.get("supportOnly") == Some(&Value::Bool(true))
        || candidate.get("sourceRoleStatus").and_then(Value::as_str) == Some("support")
}

pub fn is_non_schedulable_discovery_candidate(candidate: &Value) -> bool {
    candidate.get("sourceRoleStatus").and_then(Value::as_str) == Some("non-schedulable")
}

/// Mirrors CJS buildRetainedDiscoveryCandidates, including category caps, replacement-in-place,
/// fallback behavior, and final score ordering.
pub fn build_retained_discovery_candidates(sorted_candidates: &[Value]) -> Vec<Value> {
    fn add_candidates(
        retained: &mut Vec<Value>,
        positions: &mut HashMap<String, usize>,
        candidates: Vec<&Value>,
        limit: usize,
    ) {
        for candidate in candidates.into_iter().take(limit) {
            let key = candidate
                .get("url")
                .filter(|value| !value.is_null())
                .map(js_string)
                .unwrap_or_default();
            if let Some(index) = positions.get(&key).copied() {
                retained[index] = candidate.clone();
            } else {
                positions.insert(key, retained.len());
                retained.push(candidate.clone());
            }
        }
    }

    let mut retained = Vec::new();
    let mut positions = HashMap::new();
    add_candidates(
        &mut retained,
        &mut positions,
        sorted_candidates
            .iter()
            .filter(|candidate| is_primary_candidate_eligible_for_retention(candidate))
            .collect(),
        8,
    );
    add_candidates(
        &mut retained,
        &mut positions,
        sorted_candidates
            .iter()
            .filter(|candidate| is_support_discovery_candidate(candidate))
            .collect(),
        12,
    );
    add_candidates(
        &mut retained,
        &mut positions,
        sorted_candidates
            .iter()
            .filter(|candidate| is_non_schedulable_discovery_candidate(candidate))
            .collect(),
        6,
    );
    if retained.is_empty() {
        add_candidates(
            &mut retained,
            &mut positions,
            sorted_candidates.iter().collect(),
            8,
        );
    }
    retained.sort_by(compare_scored_discovery_candidates);
    retained
}

fn is_targeted_official_follow_role(source_role: &str) -> bool {
    matches!(
        source_role,
        "official-catalog"
            | "primary-degree-requirements"
            | "department-requirements"
            | "pathway-degree-sheet"
            | "approved-course-list"
            | "elective-list"
            | "admission-prerequisite-source"
            | "admissions-preparation"
            | "curriculum-map"
    )
}

fn targeted_follow_searchable(candidate: &Value) -> String {
    ["linkText", "anchorText", "label", "url"]
        .into_iter()
        .map(|key| nullish_display(candidate.get(key), ""))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn should_follow_targeted_official_candidate(
    candidate: &Value,
    target: Option<&Value>,
) -> bool {
    if candidate.is_null() || candidate_number_or_zero(candidate.get("discoveryDepth")) >= 2.0 {
        return false;
    }
    if candidate.get("pageTitle").is_some_and(is_truthy) {
        return false;
    }
    if ![
        "discovered-anchor",
        "campus-major-index",
        "official-site-root",
        "targeted-official-candidate",
        "inferred-hub-child-candidate",
    ]
    .iter()
    .any(|kind| candidate_has_source_kind(candidate, kind))
    {
        return false;
    }
    if candidate.get("sourceRole").and_then(Value::as_str) == Some("sample-schedule") {
        return false;
    }
    let searchable = targeted_follow_searchable(candidate);
    let same_department = candidate.get("sameDepartment").is_some_and(is_truthy);
    let pathway_track_identity = same_department
        && target
            .and_then(|target| target.get("ownerType"))
            .and_then(Value::as_str)
            == Some("pathway")
        && candidate_number_or_zero(candidate.get("pathwayIdentityScore")) > 0.0
        && patterns()["official-pathway-cue"].is_match(&searchable);
    if patterns()["unrelated-follow-cue"].is_match(&searchable)
        && !patterns()["official-approved-course-list"].is_match(&searchable)
        && !patterns()["official-elective-list"].is_match(&searchable)
        && !pathway_track_identity
    {
        return false;
    }
    let matches_major = candidate_number_or_zero(candidate.get("sameMajorIdentityScore")) > 0.0;
    let matches_pathway = candidate_number_or_zero(candidate.get("pathwayIdentityScore")) > 0.0;
    if same_department && matches_major && matches_pathway {
        return true;
    }
    if pathway_track_identity {
        return true;
    }
    let target_text = target
        .map(|target| {
            ["title", "label"]
                .into_iter()
                .filter_map(|key| target.get(key))
                .filter(|value| is_truthy(value))
                .map(js_string)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    if same_department && matches_major && has_matching_degree_route(&target_text, &searchable) {
        return true;
    }
    if candidate
        .get("sourceRole")
        .and_then(Value::as_str)
        .is_some_and(is_targeted_official_follow_role)
    {
        return true;
    }
    patterns()["targeted-follow-cue"].is_match(&searchable)
}

pub fn is_high_value_requirement_verification_candidate(candidate: &Value) -> bool {
    candidate.get("sourceRole").and_then(Value::as_str) == Some("primary-degree-requirements")
        && patterns()["auto-promotion-authority-cue"]
            .is_match(&targeted_follow_searchable(candidate))
}

fn targeted_official_follow_priority(candidate: &Value) -> i32 {
    let text = ["anchorText", "linkText", "url"]
        .into_iter()
        .map(|key| nullish_display(candidate.get(key), ""))
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let mut priority = 0;
    if let Some(url) = candidate
        .get("url")
        .and_then(Value::as_str)
        .and_then(|url| Url::parse(url).ok())
    {
        let terminal = url
            .path_segments()
            .and_then(Iterator::last)
            .unwrap_or_default();
        if Regex::new(
            r"(?i)^(?:curriculum|requirements?|degree-requirements?|major-requirements?)$",
        )
        .expect("valid targeted path priority regex")
        .is_match(terminal)
        {
            priority += 24;
        }
        if url.fragment().is_none() {
            priority += 8;
        }
    }
    let anchor = candidate
        .get("anchorText")
        .filter(|value| !value.is_null())
        .or_else(|| candidate.get("linkText"))
        .map(js_string)
        .unwrap_or_default();
    let normalized_anchor = super::requirement_shape::normalize_js_whitespace(&anchor);
    if Regex::new(r"(?i)^(?:curriculum|requirements?|degree requirements?|major requirements?)$")
        .expect("valid targeted anchor priority regex")
        .is_match(&normalized_anchor)
    {
        priority += 12;
    }
    if patterns()["targeted-follow-priority-negative"].is_match(&text) {
        priority -= 20;
    }
    priority
}

pub fn compare_targeted_official_follow_candidates(left: &Value, right: &Value) -> Ordering {
    targeted_official_follow_priority(right)
        .cmp(&targeted_official_follow_priority(left))
        .then_with(|| {
            right
                .get("sameDepartment")
                .is_some_and(is_truthy)
                .cmp(&left.get("sameDepartment").is_some_and(is_truthy))
        })
        .then_with(|| {
            is_primary_candidate_eligible_for_retention(right)
                .cmp(&is_primary_candidate_eligible_for_retention(left))
        })
        .then_with(|| {
            is_support_discovery_candidate(right).cmp(&is_support_discovery_candidate(left))
        })
        .then_with(|| {
            candidate_number_or_zero(right.get("pathwayIdentityScore"))
                .total_cmp(&candidate_number_or_zero(left.get("pathwayIdentityScore")))
        })
        .then_with(|| {
            candidate_number_or_zero(right.get("sameMajorIdentityScore")).total_cmp(
                &candidate_number_or_zero(left.get("sameMajorIdentityScore")),
            )
        })
        .then_with(|| compare_scored_discovery_candidates(left, right))
}

fn nullish_display(value: Option<&Value>, fallback: &str) -> String {
    value
        .filter(|value| !value.is_null())
        .map(js_string)
        .unwrap_or_else(|| fallback.to_string())
}

fn truthy_display(candidate: &Value, keys: &[&str], fallback: &str) -> String {
    keys.iter()
        .filter_map(|key| candidate.get(*key))
        .find(|value| is_truthy(value))
        .map(js_string)
        .unwrap_or_else(|| fallback.to_string())
}

pub fn build_source_discovery_audit_lines(
    target: &Value,
    candidates: &[Value],
    suggestion: &Value,
) -> Vec<String> {
    let used_url = suggestion
        .get("suggestedPrimary")
        .and_then(|primary| primary.get("url"))
        .filter(|value| !value.is_null())
        .cloned()
        .or_else(|| {
            (suggestion.get("action").and_then(Value::as_str) == Some("keep-existing-primary"))
                .then(|| target.get("existingPrimaryUrl"))
                .flatten()
                .filter(|value| !value.is_null())
                .cloned()
        });
    candidates
        .iter()
        .map(|candidate| {
            let role = nullish_display(candidate.get("sourceRole"), "ignored");
            let role_metadata = discovery_source_role_metadata(&role);
            let role_status = nullish_display(
                candidate.get("sourceRoleStatus"),
                role_metadata["status"].as_str().unwrap_or("ignored"),
            );
            let parser_type = nullish_display(
                candidate.get("parserType"),
                &discovery_parser_type(candidate, &role),
            );
            let can_create_rows = candidate
                .get("canCreateSchedulableRows")
                .filter(|value| !value.is_null())
                .map(is_truthy)
                .unwrap_or_else(|| {
                    role_metadata["canCreateSchedulableRows"]
                        .as_bool()
                        .unwrap_or(false)
                });
            let used_for_parsing = used_url.as_ref().is_some_and(|url| {
                candidate
                    .get("url")
                    .is_some_and(|candidate_url| candidate_url == url)
            });
            let reasons = candidate
                .get("reasons")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|item| {
                            if item.is_null() {
                                String::new()
                            } else {
                                js_string(item)
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("; ")
                })
                .unwrap_or_default();
            let reasons = if reasons.is_empty() {
                "no scoring reason recorded"
            } else {
                &reasons
            };
            [
                "[source discovery audit]".to_string(),
                format!(
                    "Major id: {}",
                    nullish_display(target.get("planId"), "unknown")
                ),
                format!(
                    "Owner id: {}",
                    nullish_display(
                        target
                            .get("ownerKey")
                            .filter(|value| !value.is_null())
                            .or_else(|| target.get("planId")),
                        "unknown"
                    )
                ),
                format!(
                    "Seed URL: {}",
                    nullish_display(
                        candidate
                            .get("sourcePageUrl")
                            .filter(|value| !value.is_null())
                            .or_else(|| target.get("existingPrimaryUrl")),
                        "n/a"
                    )
                ),
                format!(
                    "Discovered from: {}",
                    nullish_display(
                        candidate
                            .get("discoveredFromUrl")
                            .filter(|value| !value.is_null())
                            .or_else(|| candidate.get("sourcePageUrl")),
                        "n/a"
                    )
                ),
                format!(
                    "Source URL: {}",
                    nullish_display(candidate.get("url"), "undefined")
                ),
                format!(
                    "Candidate URL: {}",
                    nullish_display(candidate.get("url"), "undefined")
                ),
                format!(
                    "Link text: {}",
                    truthy_display(
                        candidate,
                        &["linkText", "anchorText", "label", "pageTitle"],
                        "n/a"
                    )
                ),
                format!("Detected source role: {role}"),
                format!("Detected role: {role}"),
                format!("Source role: {role}"),
                format!("Primary/support/non-schedulable status: {role_status}"),
                format!(
                    "Support-only: {}",
                    if candidate.get("supportOnly").is_some_and(is_truthy) {
                        "yes"
                    } else {
                        "no"
                    }
                ),
                format!(
                    "Can be primary: {}",
                    if candidate.get("canBePrimary").is_some_and(is_truthy) {
                        "yes"
                    } else {
                        "no"
                    }
                ),
                format!(
                    "Anchor preserved: {}",
                    if candidate.get("sectionAnchor").is_some_and(is_truthy) {
                        "yes"
                    } else {
                        "no"
                    }
                ),
                format!(
                    "Section anchor: {}",
                    nullish_display(candidate.get("sectionAnchor"), "n/a")
                ),
                format!(
                    "Same department: {}",
                    if candidate.get("sameDepartment").is_some_and(is_truthy) {
                        "yes"
                    } else {
                        "no"
                    }
                ),
                format!(
                    "Same major identity score: {}",
                    nullish_display(candidate.get("sameMajorIdentityScore"), "0")
                ),
                format!(
                    "Pathway identity score: {}",
                    nullish_display(candidate.get("pathwayIdentityScore"), "0")
                ),
                format!("Parser type: {parser_type}"),
                format!(
                    "Discovery depth: {}",
                    nullish_display(candidate.get("discoveryDepth"), "0")
                ),
                format!(
                    "Ranking score: {}",
                    nullish_display(candidate.get("score"), "undefined")
                ),
                format!(
                    "Score: {}",
                    nullish_display(candidate.get("score"), "undefined")
                ),
                format!(
                    "Reason for role: {}",
                    role_metadata["reason"]
                        .as_str()
                        .unwrap_or("ignored source role")
                ),
                format!(
                    "Can create schedulable rows: {}",
                    if can_create_rows { "yes" } else { "no" }
                ),
                format!(
                    "Used for parsing: {}",
                    if used_for_parsing { "yes" } else { "no" }
                ),
                format!("Reason: {reasons}"),
            ]
            .join(" ")
        })
        .collect()
}

/// Assembles the full CJS-compatible analyzeOwner projection from scored candidates.
pub fn project_discovery_candidates(
    target: &Value,
    candidate_map: &HashMap<String, Value>,
) -> Value {
    let mut sorted_candidates = candidate_map.values().cloned().collect::<Vec<_>>();
    sorted_candidates.sort_by(compare_scored_discovery_candidates);
    let retained = build_retained_discovery_candidates(&sorted_candidates);
    let suggestion = build_replacement_decision(target, &sorted_candidates);
    let primary_candidates = sorted_candidates
        .iter()
        .filter(|candidate| is_primary_discovery_candidate_eligible_for_target(candidate, target))
        .take(8)
        .cloned()
        .collect::<Vec<_>>();
    let support_candidates = sorted_candidates
        .iter()
        .filter(|candidate| is_support_discovery_candidate(candidate))
        .take(12)
        .cloned()
        .collect::<Vec<_>>();
    let non_schedulable_candidates = sorted_candidates
        .iter()
        .filter(|candidate| is_non_schedulable_discovery_candidate(candidate))
        .take(6)
        .cloned()
        .collect::<Vec<_>>();
    let audit_lines = build_source_discovery_audit_lines(target, &retained, &suggestion);
    let mut projection = serde_json::Map::new();
    for key in [
        "analysisMode",
        "ownerType",
        "ownerKey",
        "planId",
        "pathwayId",
        "title",
        "label",
        "campusId",
    ] {
        if let Some(value) = target.get(key) {
            projection.insert(key.to_string(), value.clone());
        }
    }
    let existing_primary = target
        .get("existingPrimary")
        .filter(|value| !value.is_null());
    projection.insert(
        "existingPrimaryUrl".to_string(),
        existing_primary
            .and_then(|primary| primary.get("url"))
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or(Value::Null),
    );
    projection.insert(
        "existingPrimaryLabel".to_string(),
        existing_primary
            .and_then(|primary| primary.get("label"))
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or(Value::Null),
    );
    if let Some(official_links) = target.get("officialLinks") {
        projection.insert("officialLinks".to_string(), official_links.clone());
    }
    projection.insert(
        "reevaluationSignals".to_string(),
        target
            .get("reevaluationSignals")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| json!([])),
    );
    projection.insert(
        "reevaluationContext".to_string(),
        target
            .get("reevaluationContext")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or(Value::Null),
    );
    projection.insert("sourcePages".to_string(), json!([]));
    projection.insert("candidateCount".to_string(), json!(candidate_map.len()));
    projection.insert(
        "currentPrimary".to_string(),
        suggestion
            .get("currentPrimary")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or(Value::Null),
    );
    projection.insert(
        "reviewCandidate".to_string(),
        suggestion
            .get("reviewCandidate")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or(Value::Null),
    );
    projection.insert(
        "suggestedPrimary".to_string(),
        suggestion
            .get("suggestedPrimary")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or(Value::Null),
    );
    projection.insert(
        "suggestedAction".to_string(),
        suggestion.get("action").cloned().unwrap_or(Value::Null),
    );
    projection.insert(
        "suggestedScoreDelta".to_string(),
        suggestion
            .get("scoreDelta")
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or(Value::Null),
    );
    projection.insert("deeperDiscoveryEnabled".to_string(), Value::Bool(false));
    projection.insert("targetedOfficialFollowCount".to_string(), json!(0));
    projection.insert("sourceDiscoveryAuditLines".to_string(), json!(audit_lines));
    projection.insert("topCandidates".to_string(), json!(retained));
    projection.insert("primaryCandidates".to_string(), json!(primary_candidates));
    projection.insert(
        "supportCandidates".to_string(),
        json!(support_candidates.clone()),
    );
    projection.insert(
        "supplementalCandidates".to_string(),
        json!(support_candidates),
    );
    projection.insert(
        "nonSchedulableCandidates".to_string(),
        json!(non_schedulable_candidates),
    );
    Value::Object(projection)
}

fn mock_discovery_page(pages: &HashMap<String, Value>, url: &str) -> Value {
    let normalized_url = trim_ecmascript_whitespace(url).to_string();
    pages.get(&normalized_url).cloned().unwrap_or_else(|| {
        json!({
            "url":normalized_url,
            "ok":false,
            "status":404,
            "finalUrl":normalized_url,
            "contentType":"text/html",
            "title":null,
            "headings":[],
            "contentSnippets":[],
            "anchors":[],
            "error":format!("No mock page registered for {normalized_url}")
        })
    })
}

fn allowed_mock_discovery_url(url: &str, base_domains: &HashSet<String>) -> bool {
    let Ok(parsed) = Url::parse(url) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    let lower = parsed.as_str().to_lowercase();
    if lower.contains("/search?")
        || lower.contains("/wp-login")
        || lower.contains("/feed")
        || [
            "facebook.com",
            "instagram.com",
            "linkedin.com",
            "twitter.com",
            "x.com",
            "youtube.com",
        ]
        .iter()
        .any(|domain| lower.contains(domain))
        || patterns()["unrelated-follow-cue"].is_match(parsed.path())
        || patterns()["classify-contact-url"].is_match(&lower)
    {
        return false;
    }
    let Some(hostname) = parsed.host_str().map(str::to_lowercase) else {
        return false;
    };
    base_domains
        .iter()
        .any(|base| hostname == *base || hostname.ends_with(&format!(".{base}")))
}

fn preserve_mock_page_anchor(candidate_url: &str, final_url: &str) -> String {
    let candidate = normalize_candidate_url(Some(&Value::String(candidate_url.to_string())))
        .unwrap_or_else(|| trim_ecmascript_whitespace(candidate_url).to_string());
    let final_url = normalize_candidate_url(Some(&Value::String(final_url.to_string())))
        .unwrap_or_else(|| candidate.clone());
    let Some(anchor) = candidate_section_anchor(&candidate) else {
        return final_url;
    };
    if candidate_section_anchor(&final_url).is_some() {
        return final_url;
    }
    if let Ok(mut parsed) = Url::parse(&final_url) {
        parsed.set_fragment(Some(anchor.trim_start_matches('#')));
        parsed.to_string()
    } else {
        format!("{final_url}{anchor}")
    }
}

fn mock_source_page_record(url: &str, page: &Value, source_kind: Option<&str>) -> Value {
    let mut record = json!({
        "url":url,
        "finalUrl":page.get("finalUrl").cloned().unwrap_or(Value::Null),
        "ok":page.get("ok").cloned().unwrap_or(Value::Bool(false)),
        "status":page.get("status").cloned().unwrap_or(Value::Null),
        "contentType":page.get("contentType").cloned().unwrap_or(Value::Null),
        "title":page.get("title").cloned().unwrap_or(Value::Null),
        "headingCount":page.get("headings").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
        "contentSnippetCount":page.get("contentSnippets").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
        "error":page.get("error").cloned().unwrap_or(Value::Null),
        "anchorCount":page.get("anchors").and_then(Value::as_array).map(Vec::len).unwrap_or(0)
    });
    if let Some(source_kind) = source_kind {
        record["sourceKind"] = json!(source_kind);
    }
    record
}

fn select_mock_deep_verification_targets(
    candidate_map: &HashMap<String, Value>,
    verified_urls: &HashSet<String>,
) -> Vec<Value> {
    let mut candidates = candidate_map.values().collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        is_high_value_requirement_verification_candidate(right)
            .cmp(&is_high_value_requirement_verification_candidate(left))
            .then_with(|| compare_scored_discovery_candidates(left, right))
    });
    candidates
        .into_iter()
        .filter(|candidate| {
            let Some(url) = candidate.get("url").and_then(Value::as_str) else {
                return false;
            };
            let depth = candidate
                .get("discoveryDepth")
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let high_value = is_high_value_requirement_verification_candidate(candidate);
            !verified_urls.contains(url)
                && !is_skip_navigation_discovery_candidate(candidate)
                && !candidate.get("pageTitle").is_some_and(is_truthy)
                && !patterns()["linked-document"].is_match(url)
                && (depth < 2.0 || (depth == 2.0 && high_value))
                && candidate
                    .get("score")
                    .and_then(Value::as_f64)
                    .is_some_and(|score| score >= 8.0)
        })
        .take(6)
        .cloned()
        .collect()
}

fn add_mock_page_anchors<F>(
    target: &Value,
    candidate_map: &mut HashMap<String, Value>,
    page: &Value,
    page_url: &str,
    base_domains: &HashSet<String>,
    targeted_follow: bool,
    depth: u64,
    inspect_page: &mut F,
    source_pages: &mut Vec<Value>,
) where
    F: FnMut(&str) -> Value,
{
    for anchor in array(page.get("anchors")) {
        let Some(anchor_url) = anchor.get("url").and_then(Value::as_str) else {
            continue;
        };
        if !allowed_mock_discovery_url(anchor_url, base_domains) {
            continue;
        }
        let text = anchor.get("text").cloned().unwrap_or(Value::Null);
        let raw = json!({
            "url":anchor_url,
            "anchorText":text,
            "linkText":text,
            "sourcePageUrl":page_url,
            "discoveredFromUrl":page_url,
            "sourceKind":"discovered-anchor",
            "discoveryDepth":depth
        });
        if targeted_follow {
            let role = classify_source_discovery_role(&raw);
            let searchable = format!("{} {}", nullish_display(anchor.get("text"), ""), anchor_url);
            if role == "sample-schedule"
                || (!is_targeted_official_follow_role(&role)
                    && !patterns()["targeted-follow-cue"].is_match(&searchable))
                || (patterns()["unrelated-follow-cue"].is_match(&searchable)
                    && !patterns()["official-approved-course-list"].is_match(&searchable)
                    && !patterns()["official-elective-list"].is_match(&searchable))
            {
                continue;
            }
        }
        if patterns()["linked-document"].is_match(anchor_url) && targeted_follow {
            let document = inspect_page(anchor_url);
            source_pages.push(mock_source_page_record(
                anchor_url,
                &document,
                Some("targeted-linked-document-follow"),
            ));
            let final_url = document
                .get("finalUrl")
                .and_then(Value::as_str)
                .filter(|url| !url.is_empty())
                .unwrap_or(anchor_url);
            let mut candidate = raw;
            candidate["url"] = Value::String(preserve_mock_page_anchor(anchor_url, final_url));
            candidate["pageTitle"] = document.get("title").cloned().unwrap_or(Value::Null);
            candidate["pageHeadings"] = document
                .get("headings")
                .cloned()
                .unwrap_or_else(|| json!([]));
            candidate["contentSnippets"] = document
                .get("contentSnippets")
                .cloned()
                .unwrap_or_else(|| json!([]));
            candidate["requiresVerification"] = Value::Bool(true);
            candidate["verified"] =
                Value::Bool(document.get("ok").and_then(Value::as_bool) == Some(true));
            add_scored_discovery_candidate(candidate_map, target, &candidate);
        } else {
            add_scored_discovery_candidate(candidate_map, target, &raw);
        }
    }
}

fn add_mock_inferred_pathway_hub_children(
    target: &Value,
    candidate_map: &mut HashMap<String, Value>,
    links: &[Value],
) {
    for candidate in build_inferred_pathway_hub_child_source_candidates(target, links) {
        add_scored_discovery_candidate(candidate_map, target, &candidate);
    }
}

/// Runs the bounded discovery core with a caller-supplied page inspector.
/// Transport, retries, and source access remain the caller's responsibility.
pub fn analyze_discovery_owner_with_page_inspector<F>(
    target: &Value,
    mut inspect_page_callback: F,
) -> Value
where
    F: FnMut(&str) -> Value,
{
    let mut page_cache = HashMap::<String, Value>::new();
    let mut inspect_page = |url: &str| {
        let raw_url = Value::String(url.to_string());
        let normalized_url = normalize_candidate_url(Some(&raw_url))
            .unwrap_or_else(|| trim_ecmascript_whitespace(url).to_string());
        if normalized_url.is_empty() {
            return json!({
                "url":"",
                "ok":false,
                "status":null,
                "finalUrl":"",
                "contentType":null,
                "title":null,
                "headings":[],
                "contentSnippets":[],
                "anchors":[],
                "error":"Missing URL."
            });
        }
        if let Some(page) = page_cache.get(&normalized_url) {
            return page.clone();
        }
        let page = inspect_page_callback(&normalized_url);
        page_cache.insert(normalized_url, page.clone());
        page
    };
    let mut discovery_links = array(target.get("officialLinks")).to_vec();
    if let Some(primary) = target
        .get("existingPrimary")
        .filter(|value| !value.is_null())
    {
        if let Some(url) = primary.get("url").filter(|value| !value.is_null())
            && !discovery_links
                .iter()
                .any(|link| link.get("url") == Some(url))
        {
            discovery_links.push(json!({
                "label":primary.get("label").filter(|value| !value.is_null()).cloned().unwrap_or_else(|| target.get("label").cloned().unwrap_or(Value::Null)),
                "url":url
            }));
        }
    }
    let mut base_domains = discovery_links
        .iter()
        .filter_map(|link| link.get("url").and_then(Value::as_str))
        .filter_map(|url| Url::parse(url).ok())
        .filter_map(|url| url.host_str().map(str::to_lowercase))
        .filter_map(|host| {
            let parts = host
                .split('.')
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>();
            (parts.len() >= 2)
                .then(|| format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1]))
        })
        .collect::<HashSet<_>>();
    let fallback: &[&str] = match target.get("campusId").and_then(Value::as_str) {
        Some("uw-seattle") => &["washington.edu", "uw.edu"],
        Some("uw-bothell") => &["uwb.edu"],
        Some("uw-tacoma") => &["uw.edu"],
        _ => &[],
    };
    base_domains.extend(fallback.iter().map(|domain| domain.to_string()));

    let mut candidate_map = HashMap::new();
    for link in &discovery_links {
        let Some(url) = link.get("url").filter(|value| !value.is_null()) else {
            continue;
        };
        add_scored_discovery_candidate(
            &mut candidate_map,
            target,
            &json!({
                "url":url,
                "label":link.get("label").filter(|value| !value.is_null()).cloned().unwrap_or(Value::Null),
                "sourceKind":"official-link",
                "discoveryDepth":0
            }),
        );
    }
    add_mock_inferred_pathway_hub_children(target, &mut candidate_map, &discovery_links);
    let mut source_pages = Vec::new();
    for link in &discovery_links {
        let Some(url) = link.get("url").and_then(Value::as_str) else {
            continue;
        };
        let page = inspect_page(url);
        let final_url = page
            .get("finalUrl")
            .and_then(Value::as_str)
            .filter(|url| !url.is_empty())
            .unwrap_or(url);
        let page_url = preserve_mock_page_anchor(url, final_url);
        source_pages.push(mock_source_page_record(url, &page, None));
        add_scored_discovery_candidate(
            &mut candidate_map,
            target,
            &json!({
                "url":page_url,
                "label":link.get("label").cloned().unwrap_or(Value::Null),
                "pageTitle":page.get("title").cloned().unwrap_or(Value::Null),
                "pageHeadings":page.get("headings").cloned().unwrap_or_else(|| json!([])),
                "contentSnippets":page.get("contentSnippets").cloned().unwrap_or_else(|| json!([])),
                "sourceKind":"official-link",
                "discoveryDepth":0,
                "requiresVerification":true,
                "verified":page.get("ok").and_then(Value::as_bool) == Some(true)
            }),
        );
        let inferred_label = first_non_nullish_candidate_value(&[
            link.get("label"),
            page.get("title"),
            target.get("label"),
        ])
        .unwrap_or(Value::Null);
        add_mock_inferred_pathway_hub_children(
            target,
            &mut candidate_map,
            &[json!({"url":page_url,"label":inferred_label})],
        );
        add_mock_page_anchors(
            target,
            &mut candidate_map,
            &page,
            &page_url,
            &base_domains,
            false,
            1,
            &mut inspect_page,
            &mut source_pages,
        );
    }
    let seed_pages = build_official_site_root_seed_pages(target);
    for seed in &seed_pages {
        let Some(url) = seed.get("url").and_then(Value::as_str) else {
            continue;
        };
        let page = inspect_page(url);
        let final_url = page
            .get("finalUrl")
            .and_then(Value::as_str)
            .filter(|url| !url.is_empty())
            .unwrap_or(url);
        let page_url = preserve_mock_page_anchor(url, final_url);
        source_pages.push(mock_source_page_record(
            url,
            &page,
            Some("official-site-root"),
        ));
        add_mock_page_anchors(
            target,
            &mut candidate_map,
            &page,
            &page_url,
            &base_domains,
            false,
            1,
            &mut inspect_page,
            &mut source_pages,
        );
    }
    let mut targeted = candidate_map
        .values()
        .filter(|candidate| {
            !is_skip_navigation_discovery_candidate(candidate)
                && should_follow_targeted_official_candidate(candidate, Some(target))
        })
        .cloned()
        .collect::<Vec<_>>();
    targeted.sort_by(compare_targeted_official_follow_candidates);
    targeted.truncate(8);
    let mut verified_urls = HashSet::new();
    for candidate in &targeted {
        let Some(url) = candidate.get("url").and_then(Value::as_str) else {
            continue;
        };
        if !verified_urls.insert(url.to_string()) {
            continue;
        }
        let page = inspect_page(url);
        let final_url = page
            .get("finalUrl")
            .and_then(Value::as_str)
            .filter(|url| !url.is_empty())
            .unwrap_or(url);
        let page_url = preserve_mock_page_anchor(url, final_url);
        source_pages.push(mock_source_page_record(
            url,
            &page,
            Some("targeted-official-follow"),
        ));
        let source_kind = candidate
            .get("sourceKinds")
            .and_then(Value::as_array)
            .and_then(|kinds| kinds.first())
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| json!("discovered-anchor"));
        add_scored_discovery_candidate(
            &mut candidate_map,
            target,
            &json!({
                "url":page_url,
                "label":candidate.get("label").cloned().unwrap_or(Value::Null),
                "anchorText":candidate.get("anchorText").cloned().unwrap_or(Value::Null),
                "linkText":candidate.get("linkText").cloned().unwrap_or(Value::Null),
                "pageTitle":page.get("title").cloned().unwrap_or(Value::Null),
                "pageHeadings":page.get("headings").cloned().unwrap_or_else(|| json!([])),
                "contentSnippets":page.get("contentSnippets").cloned().unwrap_or_else(|| json!([])),
                "sourcePageUrl":candidate.get("sourcePageUrl").cloned().unwrap_or(Value::Null),
                "discoveredFromUrl":candidate.get("discoveredFromUrl").filter(|value| !value.is_null()).cloned().or_else(|| candidate.get("sourcePageUrl").cloned()).unwrap_or(Value::Null),
                "sourceKind":source_kind,
                "discoveryDepth":candidate.get("discoveryDepth").cloned().unwrap_or(json!(1)),
                "requiresVerification":true,
                "verified":page.get("ok").and_then(Value::as_bool) == Some(true)
            }),
        );
        let inferred_label = first_non_nullish_candidate_value(&[
            candidate.get("linkText"),
            candidate.get("anchorText"),
            candidate.get("label"),
            page.get("title"),
            target.get("label"),
        ])
        .unwrap_or(Value::Null);
        add_mock_inferred_pathway_hub_children(
            target,
            &mut candidate_map,
            &[json!({"url":page_url,"label":inferred_label})],
        );
        add_mock_page_anchors(
            target,
            &mut candidate_map,
            &page,
            &page_url,
            &base_domains,
            true,
            2,
            &mut inspect_page,
            &mut source_pages,
        );
    }
    for source_page in &source_pages {
        if source_page.get("sourceKind").and_then(Value::as_str)
            == Some("targeted-linked-document-follow")
            && let Some(url) = source_page.get("url").and_then(Value::as_str)
        {
            verified_urls.insert(url.to_string());
        }
    }
    let sorted = candidate_map.values().cloned().collect::<Vec<_>>();
    let allow_deeper_discovery = should_run_deeper_discovery(target, &sorted);
    for _ in 0..2 {
        if !allow_deeper_discovery {
            break;
        }
        let verify_targets = select_mock_deep_verification_targets(&candidate_map, &verified_urls);
        if verify_targets.is_empty() {
            break;
        }
        for candidate in verify_targets {
            let Some(url) = candidate.get("url").and_then(Value::as_str) else {
                continue;
            };
            verified_urls.insert(url.to_string());
            let page = inspect_page(url);
            let final_url = page
                .get("finalUrl")
                .and_then(Value::as_str)
                .filter(|url| !url.is_empty())
                .unwrap_or(url);
            let page_url = preserve_mock_page_anchor(url, final_url);
            let source_kind = candidate
                .get("sourceKinds")
                .and_then(Value::as_array)
                .and_then(|kinds| kinds.first())
                .filter(|value| !value.is_null())
                .cloned()
                .unwrap_or_else(|| json!("discovered-anchor"));
            add_scored_discovery_candidate(
                &mut candidate_map,
                target,
                &json!({
                    "url":page_url,
                    "label":candidate.get("label").cloned().unwrap_or(Value::Null),
                    "anchorText":candidate.get("anchorText").cloned().unwrap_or(Value::Null),
                    "linkText":candidate.get("linkText").cloned().unwrap_or(Value::Null),
                    "pageTitle":page.get("title").cloned().unwrap_or(Value::Null),
                    "pageHeadings":page.get("headings").cloned().unwrap_or_else(|| json!([])),
                    "contentSnippets":page.get("contentSnippets").cloned().unwrap_or_else(|| json!([])),
                    "sourcePageUrl":candidate.get("sourcePageUrl").cloned().unwrap_or(Value::Null),
                    "discoveredFromUrl":candidate.get("discoveredFromUrl").filter(|value| !value.is_null()).cloned().or_else(|| candidate.get("sourcePageUrl").cloned()).unwrap_or(Value::Null),
                    "sourceKind":source_kind,
                    "discoveryDepth":candidate.get("discoveryDepth").cloned().unwrap_or(json!(1)),
                    "requiresVerification":true,
                    "verified":page.get("ok").and_then(Value::as_bool) == Some(true)
                }),
            );
            let inferred_label = first_non_nullish_candidate_value(&[
                candidate.get("linkText"),
                candidate.get("anchorText"),
                candidate.get("label"),
                page.get("title"),
                target.get("label"),
            ])
            .unwrap_or(Value::Null);
            add_mock_inferred_pathway_hub_children(
                target,
                &mut candidate_map,
                &[json!({"url":page_url,"label":inferred_label})],
            );
            let next_depth = candidate
                .get("discoveryDepth")
                .and_then(Value::as_u64)
                .unwrap_or(1)
                .saturating_add(1)
                .min(2);
            add_mock_page_anchors(
                target,
                &mut candidate_map,
                &page,
                &page_url,
                &base_domains,
                false,
                next_depth,
                &mut inspect_page,
                &mut source_pages,
            );
        }
    }
    let mut projection = project_discovery_candidates(target, &candidate_map);
    projection["sourcePages"] = Value::Array(source_pages);
    projection["targetedOfficialFollowCount"] = json!(targeted.len());
    projection["deeperDiscoveryEnabled"] = Value::Bool(allow_deeper_discovery);
    projection
}

/// Fixture adapter for the page-inspector discovery core.
pub fn analyze_mock_discovery_owner(target: &Value, pages: &HashMap<String, Value>) -> Value {
    analyze_discovery_owner_with_page_inspector(target, |url| mock_discovery_page(pages, url))
}

/// Mirrors discovery's exact skip-navigation candidate exclusion set.
pub fn is_skip_navigation_discovery_candidate(candidate: &Value) -> bool {
    const SKIP_LINK_TEXTS: &[&str] = &[
        "close menu",
        "contact us",
        "search",
        "site map",
        "skip to content",
        "skip to main content",
        "user account menu",
    ];
    let link_text = candidate_link_text(candidate).to_lowercase();
    let section_anchor = candidate
        .get("url")
        .filter(|url| !url.is_null())
        .map(js_string)
        .and_then(|url| candidate_section_anchor(&url))
        .unwrap_or_default()
        .to_lowercase();
    SKIP_LINK_TEXTS.contains(&link_text.as_str()) || section_anchor == "#content"
}

/// Mirrors discovery's graduate-only veto for an undergraduate owner.
pub fn is_graduate_only_candidate_for_undergraduate_target(
    target: &Value,
    combined_text: &str,
) -> bool {
    let target_text = texts(
        ["title", "label"]
            .into_iter()
            .filter_map(|key| target.get(key).cloned()),
    )
    .join(" ")
    .to_lowercase();
    if patterns()["graduate-route"].is_match(&target_text) {
        return false;
    }
    let candidate_is_graduate = patterns()["graduate-route"].is_match(combined_text)
        || patterns()["graduate-path"].is_match(combined_text);
    candidate_is_graduate && !patterns()["undergraduate-route"].is_match(combined_text)
}

fn collect_years(values: impl IntoIterator<Item = Value>) -> Vec<i32> {
    let mut years = HashSet::new();
    let matcher = &patterns()["year"];
    for value in values {
        let text = js_string(&value);
        for captures in matcher.captures_iter(&text) {
            if let Some(year) = captures
                .get(1)
                .and_then(|matched| matched.as_str().parse().ok())
            {
                years.insert(year);
            }
        }
    }
    let mut years = years.into_iter().collect::<Vec<_>>();
    years.sort_unstable();
    years
}

fn flatten_candidate_year_value(value: Option<&Value>, output: &mut Vec<String>) {
    match value {
        None | Some(Value::Null) => {}
        Some(Value::Array(values)) => {
            for value in values {
                flatten_candidate_year_value(Some(value), output);
            }
        }
        Some(value) => output.push(js_string(value)),
    }
}

/// Extracts candidate year signals with the CJS recursive flattening and ASCII digit boundaries.
pub fn build_candidate_year_info(candidate: &Value) -> Value {
    let mut text_values = Vec::new();
    for key in ["url", "label", "anchorText", "pageTitle", "pageHeadings"] {
        flatten_candidate_year_value(candidate.get(key), &mut text_values);
    }
    let detected_years = collect_years(text_values.into_iter().map(Value::String));
    let latest_detected_year = detected_years.last().copied();
    json!({
        "detectedYears": detected_years,
        "latestDetectedYear": latest_detected_year
    })
}

/// Rust port of the discovery module's weak-existing-primary trigger conditions used by the
/// validator's fixed year-specific and weak-source fixtures.
pub fn build_weak_existing_primary_signal_codes(input: &Value) -> (bool, Vec<String>) {
    let primary = input.get("primarySource").unwrap_or(&Value::Null);
    let block = input.get("parsedBlock").unwrap_or(&Value::Null);
    let headings = array(block.get("extractedHeadings"));
    let cues = array(block.get("requirementCueLines"));
    let choices = array(block.get("chooseStatements"));
    let mut source_text = texts(
        [
            primary.get("label"),
            primary.get("url"),
            block.get("primarySourceLabel"),
            block.get("sourceLabel"),
        ]
        .into_iter()
        .flatten()
        .cloned(),
    )
    .join(" \n");
    let heading_parts = headings
        .iter()
        .filter(|heading| is_truthy(heading))
        .map(js_string)
        .collect::<Vec<_>>();
    if !heading_parts.is_empty() {
        if !source_text.is_empty() {
            source_text.push_str(" ");
        }
        source_text.push_str(&heading_parts.join(" "));
    }
    let heading_text = headings
        .iter()
        .map(js_string)
        .collect::<Vec<_>>()
        .join(" \n");
    let primary_url = match primary.get("url") {
        Some(url) if !url.is_null() => js_string(url),
        _ => String::new(),
    };
    let has_strong_requirement_cue = patterns()["requirement-cue"].is_match(&source_text);
    let has_dedicated_requirement_cue = patterns()["primary-requirement-cue"]
        .is_match(&source_text)
        || patterns()["dedicated-requirement-cue"].is_match(&source_text);
    let weak_url = patterns()["weak-primary-url"].is_match(&primary_url);
    let weak_headings = patterns()["weak-primary-heading"].is_match(&heading_text);
    let overview_only =
        patterns()["overview-only"].is_match(&source_text) && !has_dedicated_requirement_cue;
    let quality_warnings = array(block.get("qualitySignals"))
        .iter()
        .filter(|signal| signal.get("severity").and_then(Value::as_str) == Some("warning"))
        .filter(|signal| signal.get("code").is_some_and(is_truthy))
        .collect::<Vec<_>>();
    let runtime_course_count = input
        .get("runtimeGrcCourseCount")
        .and_then(Value::as_f64)
        .unwrap_or_default();
    let no_tracks = !input.get("bestTrackId").is_some_and(is_truthy)
        && !input.get("trackRecommendationId").is_some_and(is_truthy);
    let safe_intentional_empty =
        block.get("ok").is_some_and(is_truthy) && runtime_course_count == 0.0 && no_tracks;
    let course_code_count = array(block.get("parsedUwCourseCodes")).len();
    let identity_years = collect_years(
        [
            primary.get("url"),
            primary.get("label"),
            block.get("primarySourceLabel"),
            block.get("sourceLabel"),
            block.get("extractedTitle"),
        ]
        .into_iter()
        .flatten()
        .cloned(),
    );
    let mut document_year_values = vec![json!(identity_years)];
    document_year_values.extend(headings.iter().cloned());
    document_year_values.extend(cues.iter().take(16).cloned());
    document_year_values.extend(choices.iter().take(8).cloned());
    let document_years = collect_years(document_year_values);
    let current_years = if patterns()["linked-document"].is_match(&primary_url) {
        document_years
    } else {
        identity_years
    };
    let year_specific = current_years.last().is_some()
        && (patterns()["linked-document"].is_match(&primary_url)
            || patterns()["year-specific-requirement-source"].is_match(&source_text));
    let identity_text = super::requirement_shape::normalize_js_whitespace(
        &texts(
            [
                primary.get("label"),
                block.get("primarySourceLabel"),
                block.get("sourceLabel"),
                block.get("extractedTitle"),
            ]
            .into_iter()
            .flatten()
            .cloned(),
        )
        .join(" "),
    );
    let major_pathway_scoped = input.get("ownerType").and_then(Value::as_str) == Some("major")
        && patterns()["singular-route"].is_match(&identity_text)
        && !patterns()["plural-route"].is_match(&identity_text);
    let shared_tacoma_catalog = input.get("campusId").and_then(Value::as_str) == Some("uw-tacoma")
        && patterns()["shared-tacoma-catalog"].is_match(&primary_url)
        && runtime_course_count == 0.0;

    let mut codes = Vec::new();
    if safe_intentional_empty {
        codes.push("safe-intentional-empty-state".to_string());
    }
    if !quality_warnings.is_empty() {
        codes.push("parser-quality-warning".to_string());
    }
    if course_code_count == 0 {
        codes.push("no-parsed-uw-course-codes".to_string());
    }
    if weak_url {
        codes.push("primary-url-looks-graduate-or-timeline".to_string());
    }
    if weak_headings && !has_strong_requirement_cue {
        codes.push("page-headings-look-graduate-or-timeline-heavy".to_string());
    }
    if overview_only {
        codes.push("primary-looks-overview-only".to_string());
    }
    if year_specific {
        codes.push("primary-source-appears-year-specific".to_string());
    }
    if major_pathway_scoped {
        codes.push("major-primary-looks-pathway-scoped".to_string());
    }
    if shared_tacoma_catalog {
        codes.push("shared-uw-tacoma-catalog-primary-with-empty-grc-runtime".to_string());
    }

    let downstream_weak =
        safe_intentional_empty || !quality_warnings.is_empty() || course_code_count == 0;
    let source_weak = weak_url || (weak_headings && !has_strong_requirement_cue) || overview_only;
    let triggered = (downstream_weak && source_weak)
        || (course_code_count == 0 && has_strong_requirement_cue)
        || year_specific
        || major_pathway_scoped
        || shared_tacoma_catalog;
    (triggered, codes)
}

fn mock_biochemistry_pages() -> HashMap<String, Value> {
    let ba_pdf =
        "https://chem.washington.edu/sites/chem/files/documents/undergrad/babioccheck2017_001.pdf";
    let bs_pdf = "https://chem.washington.edu/sites/chem/files/documents/undergrad/biochem2018.pdf";
    let ba_page = "https://chem.washington.edu/ba-biochemistry";
    let bs_page = "https://chem.washington.edu/bs-biochemistry";
    HashMap::from([
        (
            ba_pdf.to_string(),
            json!({"url":ba_pdf, "ok":true, "status":200, "finalUrl":ba_pdf, "contentType":"application/pdf", "title":null, "headings":[], "anchors":[], "error":null}),
        ),
        (
            bs_pdf.to_string(),
            json!({"url":bs_pdf, "ok":true, "status":200, "finalUrl":bs_pdf, "contentType":"application/pdf", "title":null, "headings":[], "anchors":[], "error":null}),
        ),
        (
            ba_page.to_string(),
            json!({
                "url":ba_page, "ok":true, "status":200, "finalUrl":ba_page, "contentType":"text/html",
                "title":"BA in Biochemistry | Department of Chemistry | University of Washington",
                "headings":["BA in Biochemistry", "Degree Requirements", "Admissions"],
                "anchors":[{"url":ba_pdf,"text":"BA Biochemistry Checklist (PDF)"},{"url":bs_page,"text":"BS in Biochemistry"}], "error":null
            }),
        ),
        (
            bs_page.to_string(),
            json!({
                "url":bs_page, "ok":true, "status":200, "finalUrl":bs_page, "contentType":"text/html",
                "title":"BS in Biochemistry | Department of Chemistry | University of Washington",
                "headings":["BS in Biochemistry", "Degree Requirements", "Admissions"],
                "anchors":[{"url":bs_pdf,"text":"BS Biochemistry Checklist (PDF)"},{"url":ba_page,"text":"BA in Biochemistry"}], "error":null
            }),
        ),
    ])
}

fn mock_biochemistry_target(route_id: &str) -> Value {
    let route_label = if route_id == "bs-route" {
        "B.S. route"
    } else {
        "B.A. route"
    };
    let track = "grc-associate-stem-chemistry-associate-in-science-transfer-track-1-chemistry";
    let ba_pdf =
        "https://chem.washington.edu/sites/chem/files/documents/undergrad/babioccheck2017_001.pdf";
    let ba_page = "https://chem.washington.edu/ba-biochemistry";
    json!({
        "analysisMode":"weak-existing-primary",
        "ownerType":"pathway",
        "ownerKey":format!("uw-seattle-biochemistry:pathway:{route_id}"),
        "planId":"uw-seattle-biochemistry",
        "pathwayId":route_id,
        "campusId":"uw-seattle",
        "title":format!("Biochemistry - {route_label}"),
        "label":route_label,
        "keywordTokens":["biochemistry"],
        "pathwayCount":0,
        "officialLinks":[{"label":"BA Biochemistry Checklist (PDF)","url":ba_pdf},{"label":"UW BA in Biochemistry requirements","url":ba_page}],
        "existingPrimary":{"label":"BA Biochemistry Checklist (PDF)","url":ba_pdf},
        "existingPrimaryUrl":ba_pdf,
        "reevaluationSignals":[{"code":"primary-source-appears-year-specific"}],
        "reevaluationContext":{
            "runtimeGrcCourseCount":10,"bestTrackId":track,"trackRecommendationId":track,
            "noPublicClassificationCount":0,"parsedUwCourseCodeCount":12,"qualityWarningCodes":[],
            "hasStrongRequirementCue":true,"currentSourceYears":[2017],"currentSourceLatestYear":2017,
            "yearSpecificRequirementSource":true
        },
        "parsedBlock":{"ok":true,"extractedTitle":null,"extractedHeadings":[],
            "parsedUwCourseCodes":["CHEM 237","CHEM 242","MATH 124","PHYS 114"],"qualitySignals":[]}
    })
}

fn mock_astronomy_target() -> Value {
    let timeline = "https://astro.washington.edu/timeline-and-requirements";
    json!({
        "analysisMode":"weak-existing-primary","ownerType":"major","ownerKey":"uw-seattle-astronomy",
        "planId":"uw-seattle-astronomy","pathwayId":null,"campusId":"uw-seattle",
        "title":"Astronomy","label":"Astronomy","keywordTokens":["astronomy"],"pathwayCount":0,
        "officialLinks":[{"label":"Timeline and Requirements","url":timeline}],
        "existingPrimary":{"label":"Timeline and Requirements","url":timeline},"existingPrimaryUrl":timeline,
        "reevaluationSignals":[{"code":"safe-intentional-empty-state"},{"code":"primary-url-looks-graduate-or-timeline"}],
        "reevaluationContext":{"runtimeGrcCourseCount":0,"bestTrackId":null,"trackRecommendationId":null,
            "noPublicClassificationCount":0,"parsedUwCourseCodeCount":6,"qualityWarningCodes":[],"hasStrongRequirementCue":false},
        "parsedBlock":{"ok":true,"extractedTitle":"Timeline and Requirements | Department of Astronomy | University of Washington",
            "extractedHeadings":["Timeline & Requirements","Overview","Graduate Program"],
            "parsedUwCourseCodes":["PHYS 121","PHYS 122","MATH 124"],"qualitySignals":[]}
    })
}

fn mock_astronomy_pages() -> HashMap<String, Value> {
    let timeline = "https://astro.washington.edu/timeline-and-requirements";
    let undergraduate = "https://astro.washington.edu/undergraduate-program";
    let graduate = "https://astro.washington.edu/graduate-program";
    let root = "https://astro.washington.edu/";
    HashMap::from([
        (
            timeline.to_string(),
            json!({"url":timeline,"ok":true,"status":200,"finalUrl":timeline,"contentType":"text/html",
            "title":"Timeline and Requirements | Department of Astronomy | University of Washington",
            "headings":["Timeline & Requirements","Overview","Graduate Program"],
            "anchors":[{"url":undergraduate,"text":"Undergraduate Program"},{"url":graduate,"text":"Graduate Program"}],"error":null}),
        ),
        (
            root.to_string(),
            json!({"url":root,"ok":true,"status":200,"finalUrl":root,"contentType":"text/html",
            "title":"Department of Astronomy | University of Washington",
            "headings":["Department of Astronomy","Undergraduate Program","Graduate Program"],
            "anchors":[{"url":undergraduate,"text":"Undergraduate Program"},{"url":graduate,"text":"Graduate Program"}],"error":null}),
        ),
        (
            undergraduate.to_string(),
            json!({"url":undergraduate,"ok":true,"status":200,"finalUrl":undergraduate,"contentType":"text/html",
            "title":"Undergraduate Program | Department of Astronomy | University of Washington",
            "headings":["Undergraduate Program","Major Admissions Requirements","Degree Requirements"],"anchors":[],"error":null}),
        ),
        (
            graduate.to_string(),
            json!({"url":graduate,"ok":true,"status":200,"finalUrl":graduate,"contentType":"text/html",
            "title":"Graduate Program | Department of Astronomy | University of Washington",
            "headings":["Graduate Program","Timeline & Requirements","PhD Requirements"],"anchors":[],"error":null}),
        ),
    ])
}

fn source_pipeline_fixture_check(
    id: &str,
    label: &str,
    passed: bool,
    success_details: Vec<String>,
    failure_detail: &str,
) -> SourcePipelineValidationCheck {
    SourcePipelineValidationCheck {
        id: id.to_string(),
        label: label.to_string(),
        status: if passed { "passed" } else { "failed" }.to_string(),
        details: if passed {
            success_details
        } else {
            vec![failure_detail.to_string()]
        },
    }
}

pub fn build_source_pipeline_trigger_fixture_checks() -> Vec<SourcePipelineValidationCheck> {
    let stale = json!({
        "primarySource":{"label":"BA Biochemistry Checklist (PDF)","url":"https://chem.washington.edu/sites/chem/files/documents/undergrad/babioccheck2017_001.pdf"},
        "parsedBlock":{"ok":true,"extractedTitle":"Bachelor of Arts in Biochemistry","extractedHeadings":["Degree Requirements","Biochemistry"],
            "parsedUwCourseCodes":["CHEM 237","CHEM 242","MATH 124","PHYS 114"],"qualitySignals":[],
            "requirementCueLines":["Bachelor of Arts in Biochemistry"],"chooseStatements":[]},
        "runtimeGrcCourseCount":10,
        "bestTrackId":"grc-associate-stem-chemistry-associate-in-science-transfer-track-1-chemistry",
        "trackRecommendationId":"grc-associate-stem-chemistry-associate-in-science-transfer-track-1-chemistry",
        "noPublicClassificationCount":0
    });
    let (stale_triggered, stale_codes) = build_weak_existing_primary_signal_codes(&stale);
    let weak = json!({
        "primarySource":{"label":"Timeline and Requirements","url":"https://astro.washington.edu/timeline-and-requirements"},
        "parsedBlock":{"ok":true,"extractedHeadings":["Timeline & Requirements","Overview","Graduate Program"],
            "parsedUwCourseCodes":["PHYS 121","PHYS 122","MATH 124"],"qualitySignals":[]},
        "runtimeGrcCourseCount":0,"bestTrackId":null,"trackRecommendationId":null,"noPublicClassificationCount":0
    });
    let (weak_triggered, weak_codes) = build_weak_existing_primary_signal_codes(&weak);
    let mut checks = vec![
        source_pipeline_fixture_check(
            "stale-year-replacement-trigger",
            "Year-tied primary degree sheets can trigger re-evaluation even when parsing still succeeds",
            stale_triggered
                && stale_codes
                    .iter()
                    .any(|code| code == "primary-source-appears-year-specific"),
            vec![stale_codes.join(", ")],
            "Expected the stale year trigger to re-evaluate the current primary.",
        ),
        source_pipeline_fixture_check(
            "weak-existing-primary-replacement-trigger",
            "Weak-source replacement can trigger for an owner that already has an official primary source",
            weak_triggered
                && weak_codes
                    .iter()
                    .any(|code| code == "safe-intentional-empty-state")
                && weak_codes
                    .iter()
                    .any(|code| code == "primary-url-looks-graduate-or-timeline"),
            vec![weak_codes.join(", ")],
            "Expected the weak-source trigger and timeline/graduate source-shape signals.",
        ),
    ];

    let biochemistry_pages = mock_biochemistry_pages();
    let bs_result =
        analyze_mock_discovery_owner(&mock_biochemistry_target("bs-route"), &biochemistry_pages);
    let ba_result =
        analyze_mock_discovery_owner(&mock_biochemistry_target("ba-route"), &biochemistry_pages);
    let ba_pdf =
        "https://chem.washington.edu/sites/chem/files/documents/undergrad/babioccheck2017_001.pdf";
    let bs_pdf = "https://chem.washington.edu/sites/chem/files/documents/undergrad/biochem2018.pdf";
    let ba_page = "https://chem.washington.edu/ba-biochemistry";
    let bs_page = "https://chem.washington.edu/bs-biochemistry";
    let find_candidate = |result: &Value, url: &str| -> Option<Value> {
        array(result.get("topCandidates"))
            .iter()
            .find(|candidate| candidate.get("url").and_then(Value::as_str) == Some(url))
            .cloned()
    };
    let bs_pdf_candidate = find_candidate(&bs_result, bs_pdf);
    let old_pdf_candidate = find_candidate(&bs_result, ba_pdf);
    let bs_discovery_passed = bs_result["suggestedAction"] == "replace-existing-primary"
        && bs_result["suggestedPrimary"]["url"] == bs_page
        && bs_pdf_candidate.is_some();
    checks.push(source_pipeline_fixture_check(
        "biochemistry-sibling-discovery-finds-current-route-pages",
        "Biochemistry stale-year re-evaluation discovers current sibling route pages and checklist PDFs",
        bs_discovery_passed,
        vec![
            format!("Suggested replacement: {}", js_string(&bs_result["suggestedPrimary"]["url"])),
            format!("Discovered newer sibling PDF: {bs_pdf}"),
            format!("Newer sibling PDF score: {}", bs_pdf_candidate.as_ref().map(|candidate| js_string(&candidate["score"])).unwrap_or_else(|| "undefined".to_string())),
        ],
        "Expected the stale BS-route fixture to discover its current page and sibling checklist PDF.",
    ));
    let old_score = old_pdf_candidate
        .as_ref()
        .map(|candidate| candidate_number_or_zero(candidate.get("score")))
        .unwrap_or(f64::NEG_INFINITY);
    let new_score = bs_pdf_candidate
        .as_ref()
        .map(|candidate| candidate_number_or_zero(candidate.get("score")))
        .unwrap_or(f64::NEG_INFINITY);
    let newer_docs_passed =
        old_pdf_candidate.is_some() && bs_pdf_candidate.is_some() && new_score > old_score;
    checks.push(source_pipeline_fixture_check(
        "newer-sibling-docs-outrank-older-pdfs-when-route-matches",
        "Newer official sibling requirement docs outrank older equivalent PDFs when the program route still matches",
        newer_docs_passed,
        vec![format!("Current PDF score: {}", old_pdf_candidate.as_ref().map(|candidate| js_string(&candidate["score"])).unwrap_or_else(|| "undefined".to_string())),
             format!("Newer sibling PDF score: {}", bs_pdf_candidate.as_ref().map(|candidate| js_string(&candidate["score"])).unwrap_or_else(|| "undefined".to_string()))],
        "Expected the newer sibling PDF to outrank the current PDF.",
    ));
    let ba_passed = ba_result["suggestedPrimary"]["url"] == ba_page
        && ba_result["suggestedPrimary"]["url"] != bs_pdf;
    checks.push(source_pipeline_fixture_check(
        "year-signal-does-not-override-route-match",
        "Year recency does not override a stronger same-route major-program match",
        ba_passed,
        vec![
            format!(
                "Suggested BA-route replacement: {}",
                js_string(&ba_result["suggestedPrimary"]["url"])
            ),
            format!(
                "Top BA-route candidate: {}",
                array(ba_result.get("topCandidates"))
                    .first()
                    .and_then(|candidate| candidate.get("url"))
                    .map(js_string)
                    .unwrap_or_else(|| "none".to_string())
            ),
        ],
        "A newer BS checklist PDF should not override the BA route match by year alone.",
    ));

    let multi_target = json!({
        "analysisMode":"weak-existing-primary","ownerType":"major","ownerKey":"uw-seattle-chemistry",
        "planId":"uw-seattle-chemistry","pathwayId":null,"campusId":"uw-seattle",
        "title":"Chemistry","label":"Chemistry","keywordTokens":["chemistry"],"pathwayCount":3,
        "officialLinks":[
            {"label":"BS Chemistry Checklist - ACS Certified (PDF)","url":"https://chem.washington.edu/sites/chem/files/documents/undergrad/acs2018.pdf"},
            {"label":"UW BA in Chemistry requirements","url":"https://chem.washington.edu/ba-chemistry"}
        ],
        "existingPrimaryUrl":"https://chem.washington.edu/sites/chem/files/documents/undergrad/acs2018.pdf",
        "existingPrimaryLabel":"BS Chemistry Checklist - ACS Certified (PDF)",
        "reevaluationSignals":[{"code":"primary-source-appears-year-specific"}],
        "reevaluationContext":{"currentSourceLatestYear":2018}
    });
    let multi_decision = build_replacement_decision(
        &multi_target,
        &[
            json!({"url":"https://chem.washington.edu/ba-chemistry","label":"UW BA in Chemistry requirements","pageTitle":"BA Chemistry Degree Requirements",
            "pageHeadings":["Bachelor of Arts in Chemistry","Degree Requirements"],"sourceRole":"primary-degree-requirements","sourceRoleStatus":"primary",
            "supportOnly":false,"canBePrimary":true,"canCreateSchedulableRows":true,"score":64,"confidence":"high","latestDetectedYear":null,
            "reasons":["explicit degree-requirements wording","explicitly names the selected major","matches major keyword \"chemistry\"","official source path matches the selected major","stays on the current official department host","stays on an official UW domain","specific bachelor route wording"]}),
            json!({"url":"https://chem.washington.edu/sites/chem/files/documents/undergrad/acs2018.pdf","label":"BS Chemistry Checklist - ACS Certified (PDF)",
            "sourceRole":"primary-degree-requirements","sourceRoleStatus":"primary","supportOnly":false,"canBePrimary":true,"canCreateSchedulableRows":true,
            "score":28,"confidence":"high","latestDetectedYear":2018,"reasons":["already stored as an official source","checklist-style wording","explicitly names the selected major","route-specific page may not cover every pathway in the selected major","stays on the current official department host"]}),
        ],
    );
    let multi_passed = multi_decision["action"] == "keep-existing-primary"
        && multi_decision["reviewCandidate"]["url"] == "https://chem.washington.edu/ba-chemistry";
    checks.push(source_pipeline_fixture_check(
        "multi-pathway-majors-do-not-auto-swap-to-single-route-pages",
        "Multi-pathway major owners keep review candidates instead of auto-replacing with a single-route page",
        multi_passed,
        vec![format!("Action: {}", js_string(&multi_decision["action"])),format!("Review candidate: {}", js_string(&multi_decision["reviewCandidate"]["url"]))],
        "Expected the multi-pathway chemistry major to retain its current primary and keep the BA page review-only.",
    ));

    let astronomy_target = mock_astronomy_target();
    let astronomy_result = analyze_mock_discovery_owner(&astronomy_target, &mock_astronomy_pages());
    let astronomy_url = "https://astro.washington.edu/undergraduate-program";
    let timeline_url = "https://astro.washington.edu/timeline-and-requirements";
    let astronomy_kinds = array(astronomy_result["suggestedPrimary"].get("sourceKinds"))
        .iter()
        .map(js_string)
        .collect::<Vec<_>>()
        .join(", ");
    let real_link_passed = astronomy_result["suggestedPrimary"]["url"] == astronomy_url
        && array(astronomy_result["suggestedPrimary"].get("sourceKinds"))
            .iter()
            .any(|kind| kind == "discovered-anchor")
        && astronomy_result["suggestedPrimary"]["sourcePageUrl"] == timeline_url;
    checks.push(source_pipeline_fixture_check(
        "replacement-candidates-come-from-real-official-links",
        "Replacement candidates come from real official links and discovered anchors, not guessed URLs",
        real_link_passed,
        vec![format!("Suggested replacement: {astronomy_url}"),format!("Source kind: {astronomy_kinds}"),format!("Discovered from: {timeline_url}")],
        "Expected the Astronomy replacement to retain its discovered official-link provenance.",
    ));

    let undergrad_score = score_discovery_candidate(&astronomy_target, &json!({
        "url":astronomy_url,"label":"Undergraduate Program","sourceKind":"discovered-anchor","anchorText":"Undergraduate Program",
        "pageTitle":"Undergraduate Program | Department of Astronomy | University of Washington",
        "pageHeadings":["Undergraduate Program","Major Admissions Requirements","Degree Requirements"]
    }))["score"].clone();
    let timeline_score = score_discovery_candidate(&astronomy_target, &json!({
        "url":timeline_url,"label":"Timeline and Requirements","sourceKind":"official-link",
        "pageTitle":"Timeline and Requirements | Department of Astronomy | University of Washington",
        "pageHeadings":["Timeline & Requirements","Overview","Graduate Program"]
    }))["score"].clone();
    let graduate_score = score_discovery_candidate(&astronomy_target, &json!({
        "url":"https://astro.washington.edu/graduate-program","label":"Graduate Program","sourceKind":"discovered-anchor",
        "pageTitle":"Graduate Program | Department of Astronomy | University of Washington",
        "pageHeadings":["Graduate Program","Timeline & Requirements","PhD Requirements"]
    }))["score"].clone();
    let undergrad_numeric = candidate_number_or_zero(Some(&undergrad_score));
    let timeline_numeric = candidate_number_or_zero(Some(&timeline_score));
    let graduate_numeric = candidate_number_or_zero(Some(&graduate_score));
    checks.push(source_pipeline_fixture_check(
        "undergraduate-pages-outrank-timeline-and-graduate-pages",
        "Undergraduate degree pages outrank timeline and graduate pages when all are official",
        undergrad_numeric > timeline_numeric && undergrad_numeric > graduate_numeric,
        vec![
            format!("Undergraduate score: {}", js_string(&undergrad_score)),
            format!("Timeline score: {}", js_string(&timeline_score)),
            format!("Graduate score: {}", js_string(&graduate_score)),
        ],
        "Expected the undergraduate page to outscore both timeline and graduate candidates.",
    ));

    let strong = json!({
        "primarySource":{"label":"Degree requirements","url":astronomy_url},
        "parsedBlock":{"ok":true,"extractedHeadings":["Undergraduate Program","Major Admissions Requirements","Degree Requirements"],
            "parsedUwCourseCodes":["PHYS 121","PHYS 122","MATH 124","ASTR 300"],"qualitySignals":[]},
        "runtimeGrcCourseCount":8,
        "bestTrackId":"grc-associate-stem-physics-associate-in-science-transfer-track-2-physics",
        "trackRecommendationId":"grc-associate-stem-physics-associate-in-science-transfer-track-2-physics",
        "noPublicClassificationCount":0
    });
    let (strong_triggered, _) = build_weak_existing_primary_signal_codes(&strong);
    checks.push(source_pipeline_fixture_check(
        "strong-existing-primaries-do-not-churn",
        "Strong existing primaries are not replaced without a clearly better candidate",
        !strong_triggered,
        vec!["Strong undergraduate primary left in place.".to_string()],
        "A strong undergraduate primary should not be flagged for replacement.",
    ));
    let delta = candidate_number_or_zero(astronomy_result.get("suggestedScoreDelta"));
    let astronomy_passed = astronomy_result["suggestedAction"] == "replace-existing-primary"
        && astronomy_result["suggestedPrimary"]["url"] == astronomy_url
        && delta >= 10.0;
    checks.push(source_pipeline_fixture_check(
        "astronomy-fixture-prefers-undergraduate-program",
        "Focused Astronomy fixture prefers the undergraduate-program page over timeline-and-requirements",
        astronomy_passed,
        vec![format!("Suggested action: {}", js_string(&astronomy_result["suggestedAction"])),format!("Replacement: {astronomy_url}"),format!("Score delta: {}", js_string(&astronomy_result["suggestedScoreDelta"]))],
        "Expected the focused Astronomy fixture to recommend the undergraduate page with a clear score delta.",
    ));
    checks
}

#[cfg(test)]
mod tests {
    use super::{
        add_scored_discovery_candidate, analyze_discovery_owner_with_page_inspector,
        analyze_mock_discovery_owner, build_candidate_local_scoring_text,
        build_candidate_scoring_text, build_candidate_year_info,
        build_discovery_candidate_role_fields, build_discovery_candidate_veto,
        build_inferred_pathway_hub_child_source_candidates,
        build_missing_primary_discovery_decision, build_multi_pathway_single_route_review_decision,
        build_official_site_root_seed_pages, build_replacement_decision,
        build_retained_discovery_candidates, build_source_pipeline_trigger_fixture_checks,
        calibrate_discovery_confidence, classify_source_discovery_role,
        compare_scored_discovery_candidates, compare_targeted_official_follow_candidates,
        discovery_parser_type, discovery_source_role_metadata,
        has_conflicting_bachelor_program_route, has_conflicting_degree_route_tokens,
        has_durable_high_confidence_owner_identity, has_matching_degree_route,
        has_selected_undergraduate_catalog_major_credential, is_auto_promotable_primary_candidate,
        is_graduate_only_candidate_for_undergraduate_target,
        is_high_value_requirement_verification_candidate, is_pathway_identity_primary_page,
        is_primary_discovery_candidate_eligible_for_target,
        is_primary_discovery_candidate_shape_eligible, is_safe_weak_existing_replacement_candidate,
        is_same_department_url, is_same_program_child_or_sibling_page,
        is_same_program_pathway_hub_child_source_candidate,
        is_same_program_zero_course_replacement_candidate,
        is_single_degree_route_candidate_for_multi_pathway_major,
        is_skip_navigation_discovery_candidate, is_uw_tacoma_set_program_requirement_candidate,
        matches_hyphen_delimited_slug, matches_space_delimited_slug,
        merge_scored_discovery_candidates, mock_discovery_page, official_link_parser_type,
        official_link_role, project_discovery_candidates, score_discovery_candidate,
        score_discovery_candidate_provenance, score_discovery_identity_match,
        score_discovery_pathway_identity, score_discovery_route_cues, score_discovery_source_role,
        score_discovery_text_cues, select_mock_deep_verification_targets,
        should_follow_targeted_official_candidate, should_run_deeper_discovery, slugify_for_search,
    };
    use serde_json::json;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn inferred_pathway_hub_children_match_cjs_slug_and_url_generation() {
        let hub_url = "https://www.uwb.edu/business/undergraduate/bachelor-of-business-administration/options";
        let target = json!({
            "ownerType":"pathway",
            "pathwayId":"finance-option-and-concentration",
            "label":"Finance option and concentration"
        });
        let candidates = build_inferred_pathway_hub_child_source_candidates(
            &target,
            &[json!({"url":hub_url,"label":"BBA options hub"})],
        );
        let urls = candidates
            .iter()
            .map(|candidate| candidate["url"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            urls,
            vec![
                "https://www.uwb.edu/business/undergraduate/bachelor-of-business-administration/finance-option",
                "https://www.uwb.edu/business/undergraduate/bachelor-of-business-administration/options#finance-option",
            ]
        );
        assert!(candidates.iter().all(|candidate| {
            candidate["sourceKind"] == "inferred-hub-child-candidate"
                && candidate["requiresVerification"] == true
                && candidate["discoveryDepth"] == 1
        }));
        assert!(
            build_inferred_pathway_hub_child_source_candidates(
                &json!({"ownerType":"major","pathwayId":"finance-option","label":"Finance"}),
                &[json!({"url":hub_url,"label":"BBA options hub"})],
            )
            .is_empty()
        );
        assert!(build_inferred_pathway_hub_child_source_candidates(
            &target,
            &[json!({"url":"https://www.uwb.edu/business/options.pdf","label":"Business options"})],
        )
        .is_empty());
        let trailing_slash_hub = format!("{hub_url}/");
        assert_eq!(
            build_inferred_pathway_hub_child_source_candidates(
                &target,
                &[json!({"url":trailing_slash_hub,"label":"Business hub"})],
            )
            .len(),
            2
        );
        let unicode_boundary_target = json!({
            "ownerType":"pathway",
            "pathwayId":"computer-science-option",
            "label":"Åoption (CS)"
        });
        let acronym_urls = build_inferred_pathway_hub_child_source_candidates(
            &unicode_boundary_target,
            &[json!({"url":"https://example.edu/program/options","label":"Program options"})],
        );
        assert!(
            acronym_urls
                .iter()
                .any(|candidate| candidate["url"] == "https://example.edu/program/cs-option")
        );
    }

    #[test]
    fn mock_discovery_verifies_inferred_pathway_hub_child_when_anchors_are_missing() {
        let hub_url = "https://www.uwb.edu/business/undergraduate/bachelor-of-business-administration/options";
        let finance_url = "https://www.uwb.edu/business/undergraduate/bachelor-of-business-administration/finance-option";
        let target = json!({
            "analysisMode":"weak-existing-primary",
            "ownerType":"pathway",
            "ownerKey":"uw-bothell-business-administration:pathway:finance-option-and-concentration",
            "planId":"uw-bothell-business-administration",
            "pathwayId":"finance-option-and-concentration",
            "campusId":"uw-bothell",
            "title":"Business Administration - Finance option and concentration",
            "label":"Finance option and concentration",
            "officialLinks":[{"label":"BBA options hub","url":hub_url}],
            "existingPrimary":{"label":"BBA options hub","url":hub_url},
            "existingPrimaryUrl":hub_url,
            "reevaluationSignals":[{"code":"primary-source-misses-selected-pathway"}],
            "reevaluationContext":{"parsedUwCourseCodeCount":0,"hasStrongRequirementCue":true}
        });
        let pages = HashMap::from([
            (
                hub_url.to_string(),
                json!({
                    "url":hub_url,"ok":true,"status":200,"finalUrl":hub_url,
                    "contentType":"text/html","title":"Business Administration options and concentrations",
                    "headings":["Options and Concentrations"],"anchors":[],"error":null
                }),
            ),
            (
                finance_url.to_string(),
                json!({
                    "url":finance_url,"ok":true,"status":200,"finalUrl":finance_url,
                    "contentType":"text/html","title":"Finance Option and Concentration",
                    "headings":["Finance Option and Concentration","Major Requirements"],
                    "anchors":[],"error":null
                }),
            ),
        ]);
        let mut inspected_urls = Vec::new();
        let result = analyze_discovery_owner_with_page_inspector(&target, |url| {
            inspected_urls.push(url.to_string());
            mock_discovery_page(&pages, url)
        });
        assert!(inspected_urls.iter().any(|url| url == finance_url));
        assert_eq!(result["suggestedAction"], "replace-existing-primary");
        assert_eq!(result["suggestedPrimary"]["url"], finance_url);
        assert_eq!(result["suggestedPrimary"]["verified"], true);
        assert!(
            result["suggestedPrimary"]["reasons"]
                .as_array()
                .unwrap()
                .iter()
                .any(|reason| reason == "inferred from an official option/concentration hub")
        );
        assert!(
            result["sourcePages"]
                .as_array()
                .unwrap()
                .iter()
                .any(|page| page["url"] == finance_url)
        );
    }

    #[test]
    fn injected_page_inspector_caches_canonical_urls_like_cjs() {
        let target = json!({
            "analysisMode":"missing-primary",
            "ownerType":"major",
            "ownerKey":"uw-seattle-astronomy",
            "planId":"uw-seattle-astronomy",
            "campusId":"uw-seattle",
            "title":"Astronomy",
            "label":"Astronomy",
            "officialLinks":[
                {"label":"Astronomy Degree Requirements","url":"https://example.edu/degree-requirements"},
                {"label":"Astronomy Degree Requirements","url":"https://EXAMPLE.edu:443/degree-requirements"}
            ]
        });
        let mut inspected_urls = Vec::new();
        let _result = analyze_discovery_owner_with_page_inspector(&target, |url| {
            inspected_urls.push(url.to_string());
            json!({
                "url":url,"ok":true,"status":200,"finalUrl":url,
                "contentType":"text/html","title":"Astronomy Degree Requirements",
                "headings":["Degree Requirements"],"contentSnippets":[],"anchors":[],"error":null
            })
        });
        assert_eq!(
            inspected_urls,
            vec!["https://example.edu/degree-requirements"]
        );
    }

    #[test]
    fn auto_promotable_primary_candidates_match_cjs_safety_gates() {
        let candidate = json!({
            "ownerType": "major",
            "ownerId": "uw-seattle-astronomy",
            "ownerKey": "uw-seattle-astronomy",
            "ownerTitle": "Astronomy",
            "title": "Astronomy",
            "planId": "uw-seattle-astronomy",
            "url": "https://astro.washington.edu/undergrad/degree-requirements",
            "label": "Astronomy Degree Requirements",
            "sourceRole": "primary-degree-requirements",
            "sourceRoleStatus": "primary",
            "parserType": "html-degree-page",
            "canCreateSchedulableRows": true,
            "score": 70,
            "confidence": "high",
            "sourceKinds": ["discovered-anchor"],
            "pageHeadings": ["Degree Requirements"],
            "reasons": ["official source path matches the selected major"]
        });
        assert!(is_auto_promotable_primary_candidate(&candidate));

        let mut inferred_role = candidate.clone();
        let inferred_fields = inferred_role.as_object_mut().unwrap();
        for field in [
            "sourceRole",
            "sourceRoleStatus",
            "parserType",
            "canCreateSchedulableRows",
        ] {
            inferred_fields.remove(field);
        }
        assert!(is_auto_promotable_primary_candidate(&inferred_role));

        let mut below_threshold = candidate.clone();
        below_threshold["score"] = json!(49);
        assert!(!is_auto_promotable_primary_candidate(&below_threshold));

        let mut minor_page = candidate.clone();
        minor_page["url"] = json!("https://astro.washington.edu/minors/degree-requirements");
        assert!(!is_auto_promotable_primary_candidate(&minor_page));

        let mut weak_identity = candidate.clone();
        weak_identity["reasons"] = json!([]);
        assert!(!is_auto_promotable_primary_candidate(&weak_identity));

        let mut overview = candidate.clone();
        overview["parserType"] = json!("html-overview-page");
        assert!(!is_auto_promotable_primary_candidate(&overview));

        let mut unverified = candidate.clone();
        unverified["requiresVerification"] = json!(true);
        unverified["verified"] = json!(false);
        assert!(!is_auto_promotable_primary_candidate(&unverified));

        let mut unscoped_acs = candidate.clone();
        unscoped_acs["url"] =
            json!("https://astro.washington.edu/undergrad/acs-certified-degree-requirements");
        assert!(!is_auto_promotable_primary_candidate(&unscoped_acs));
    }

    #[test]
    fn replacement_trigger_fixture_checks_match_cjs_codes_and_order() {
        let checks = build_source_pipeline_trigger_fixture_checks();
        assert_eq!(
            checks
                .iter()
                .map(|check| check.id.as_str())
                .collect::<Vec<_>>(),
            [
                "stale-year-replacement-trigger",
                "weak-existing-primary-replacement-trigger",
                "biochemistry-sibling-discovery-finds-current-route-pages",
                "newer-sibling-docs-outrank-older-pdfs-when-route-matches",
                "year-signal-does-not-override-route-match",
                "multi-pathway-majors-do-not-auto-swap-to-single-route-pages",
                "replacement-candidates-come-from-real-official-links",
                "undergraduate-pages-outrank-timeline-and-graduate-pages",
                "strong-existing-primaries-do-not-churn",
                "astronomy-fixture-prefers-undergraduate-program",
            ]
        );
        assert!(checks.iter().all(|check| check.status == "passed"));
        assert_eq!(checks[0].details, ["primary-source-appears-year-specific"]);
        assert_eq!(
            checks[1].details,
            [
                "safe-intentional-empty-state, primary-url-looks-graduate-or-timeline, page-headings-look-graduate-or-timeline-heavy, primary-looks-overview-only"
            ]
        );
        assert_eq!(
            checks[2].details,
            [
                "Suggested replacement: https://chem.washington.edu/bs-biochemistry",
                "Discovered newer sibling PDF: https://chem.washington.edu/sites/chem/files/documents/undergrad/biochem2018.pdf",
                "Newer sibling PDF score: 83"
            ]
        );
        assert_eq!(
            checks[3].details,
            ["Current PDF score: 47", "Newer sibling PDF score: 83"]
        );
        assert_eq!(
            checks[4].details,
            [
                "Suggested BA-route replacement: https://chem.washington.edu/ba-biochemistry",
                "Top BA-route candidate: https://chem.washington.edu/ba-biochemistry"
            ]
        );
        assert_eq!(
            checks[5].details,
            [
                "Action: keep-existing-primary",
                "Review candidate: https://chem.washington.edu/ba-chemistry"
            ]
        );
        assert_eq!(
            checks[6].details,
            [
                "Suggested replacement: https://astro.washington.edu/undergraduate-program",
                "Source kind: discovered-anchor",
                "Discovered from: https://astro.washington.edu/timeline-and-requirements"
            ]
        );
        assert_eq!(
            checks[7].details,
            [
                "Undergraduate score: 104",
                "Timeline score: -100",
                "Graduate score: -100"
            ]
        );
        assert_eq!(
            checks[8].details,
            ["Strong undergraduate primary left in place."]
        );
        assert_eq!(
            checks[9].details,
            [
                "Suggested action: replace-existing-primary",
                "Replacement: https://astro.washington.edu/undergraduate-program",
                "Score delta: 111"
            ]
        );
    }

    #[test]
    fn pathway_signal_identity_uses_ecmascript_whitespace_normalization() {
        let input = serde_json::json!({
            "primarySource": {
                "label": "Option\u{FEFF}A",
                "url": "https://chem.washington.edu/requirements"
            },
            "parsedBlock": {
                "ok": true,
                "parsedUwCourseCodes": ["CHEM 142"],
                "qualitySignals": []
            },
            "runtimeGrcCourseCount": 1,
            "bestTrackId": "track",
            "trackRecommendationId": "track",
            "ownerType": "major"
        });
        let (triggered, codes) = super::build_weak_existing_primary_signal_codes(&input);
        assert!(triggered);
        assert!(
            codes
                .iter()
                .any(|code| code == "major-primary-looks-pathway-scoped")
        );
    }

    #[test]
    fn undergraduate_discovery_candidate_outranks_timeline_and_graduate_sources() {
        let target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "ownerType":"major",
            "ownerKey":"uw-seattle-astronomy",
            "planId":"uw-seattle-astronomy",
            "pathwayId":null,
            "campusId":"uw-seattle",
            "title":"Astronomy",
            "label":"Astronomy",
            "officialLinks":[{"label":"Timeline and Requirements","url":"https://astro.washington.edu/timeline-and-requirements"}],
            "keywordTokens":["astronomy"],
            "pathwayCount":0,
            "existingPrimaryUrl":"https://astro.washington.edu/timeline-and-requirements",
            "reevaluationSignals":[]
        });
        let undergraduate = score_discovery_candidate(
            &target,
            &serde_json::json!({
                "url":"https://astro.washington.edu/undergraduate-program",
                "label":"Undergraduate Program",
                "sourceKind":"discovered-anchor",
                "anchorText":"Undergraduate Program",
                "pageTitle":"Undergraduate Program | Department of Astronomy | University of Washington",
                "pageHeadings":["Undergraduate Program", "Major Admissions Requirements", "Degree Requirements"]
            }),
        );
        let timeline = score_discovery_candidate(
            &target,
            &serde_json::json!({
                "url":"https://astro.washington.edu/timeline-and-requirements",
                "label":"Timeline and Requirements",
                "sourceKind":"official-link",
                "pageTitle":"Timeline and Requirements | Department of Astronomy | University of Washington",
                "pageHeadings":["Timeline & Requirements", "Overview", "Graduate Program"]
            }),
        );
        let graduate = score_discovery_candidate(
            &target,
            &serde_json::json!({
                "url":"https://astro.washington.edu/graduate-program",
                "label":"Graduate Program",
                "sourceKind":"discovered-anchor",
                "pageTitle":"Graduate Program | Department of Astronomy | University of Washington",
                "pageHeadings":["Graduate Program", "Timeline & Requirements", "PhD Requirements"]
            }),
        );
        assert_eq!(undergraduate["score"], 104.0);
        assert_eq!(timeline["score"], -100.0);
        assert_eq!(graduate["score"], -100.0);
        assert!(undergraduate["score"].as_f64() > timeline["score"].as_f64());
        assert!(undergraduate["score"].as_f64() > graduate["score"].as_f64());
    }

    #[test]
    fn strong_existing_primary_has_no_replacement_trigger_signals() {
        let strong = serde_json::json!({
            "primarySource": {
                "label": "Degree requirements",
                "url": "https://astro.washington.edu/undergraduate-program"
            },
            "parsedBlock": {
                "ok": true,
                "extractedHeadings": [
                    "Undergraduate Program",
                    "Major Admissions Requirements",
                    "Degree Requirements"
                ],
                "parsedUwCourseCodes": ["PHYS 121", "PHYS 122", "MATH 124", "ASTR 300"],
                "qualitySignals": []
            },
            "runtimeGrcCourseCount": 8,
            "bestTrackId": "grc-associate-stem-physics-associate-in-science-transfer-track-2-physics",
            "trackRecommendationId": "grc-associate-stem-physics-associate-in-science-transfer-track-2-physics",
            "noPublicClassificationCount": 0
        });
        let (triggered, codes) = super::build_weak_existing_primary_signal_codes(&strong);
        assert!(!triggered);
        assert!(codes.is_empty());
    }

    #[test]
    fn bachelor_program_route_conflict_matches_major_identity_and_url_routes() {
        let chemistry = serde_json::json!({"title":"Chemistry"});
        let other_major = serde_json::json!({
            "label":"Bachelor of Science in Biology Degree Requirements"
        });
        let same_major = serde_json::json!({
            "label":"Bachelor of Science in Chemistry Degree Requirements"
        });
        assert!(has_conflicting_bachelor_program_route(
            &chemistry,
            &other_major
        ));
        assert!(!has_conflicting_bachelor_program_route(
            &chemistry,
            &same_major
        ));
        let route_in_path = serde_json::json!({
            "url":"https://example.test/bachelor-of-arts-in-biology"
        });
        assert!(has_conflicting_bachelor_program_route(
            &chemistry,
            &route_in_path
        ));
        let target_arts = serde_json::json!({"title":"American Indian Studies"});
        let named_route = serde_json::json!({
            "pageTitle":"Bachelor of Arts in American Indian Studies Degree Requirements"
        });
        assert!(!has_conflicting_bachelor_program_route(
            &target_arts,
            &named_route
        ));
    }

    #[test]
    fn candidate_degree_route_conflicts_match_target_tokens_and_page_headings() {
        let ba_target = serde_json::json!({"title":"BA Biochemistry"});
        let bs_candidate = serde_json::json!({
            "url":"https://chem.washington.edu/bs-biochemistry",
            "pageHeadings":["Bachelor of Science in Biochemistry"]
        });
        assert!(has_conflicting_degree_route_tokens(
            &ba_target,
            &bs_candidate
        ));
        let ba_candidate = serde_json::json!({
            "url":"https://chem.washington.edu/ba-biochemistry",
            "pageHeadings":["Bachelor of Arts in Biochemistry"]
        });
        assert!(!has_conflicting_degree_route_tokens(
            &ba_target,
            &ba_candidate
        ));
        assert!(!has_conflicting_degree_route_tokens(
            &serde_json::json!({"title":"Biochemistry"}),
            &bs_candidate
        ));
        let catalog_anchor = serde_json::json!({
            "url":"https://catalog.washington.edu/college/arts-sciences/chemistry/#credential-ba",
            "sectionAnchor":"#credential-ba",
            "label":"Chemistry program",
            "pageHeadings":["Bachelor of Science"]
        });
        assert!(!has_conflicting_degree_route_tokens(
            &ba_target,
            &catalog_anchor
        ));
        let general_catalog_anchor = serde_json::json!({
            "url":"https://www.washington.edu/students/gencat/program/C/Chemistry-1010.html#program-UG-CHEM-MAJOR",
            "sectionAnchor":"#program-UG-CHEM-MAJOR",
            "label":"Chemistry program",
            "pageHeadings":["Bachelor of Science"]
        });
        assert!(!has_conflicting_degree_route_tokens(
            &ba_target,
            &general_catalog_anchor
        ));
    }

    #[test]
    fn primary_candidate_target_eligibility_applies_degree_and_major_route_vetoes() {
        let chemistry = serde_json::json!({
            "ownerType":"major",
            "title":"Chemistry"
        });
        let primary = |url: &str, label: &str| {
            serde_json::json!({
                "url":url,
                "label":label,
                "sourceRoleStatus":"primary",
                "canCreateSchedulableRows":true,
                "canBePrimary":true
            })
        };
        assert!(!is_primary_discovery_candidate_eligible_for_target(
            &primary(
                "https://chem.washington.edu/biology",
                "Bachelor of Science in Biology Degree Requirements"
            ),
            &chemistry
        ));
        assert!(is_primary_discovery_candidate_eligible_for_target(
            &primary(
                "https://chem.washington.edu/chemistry",
                "Bachelor of Science in Chemistry Degree Requirements"
            ),
            &chemistry
        ));
        let ba_target = serde_json::json!({"ownerType":"pathway", "title":"BA Biochemistry"});
        assert!(!is_primary_discovery_candidate_eligible_for_target(
            &primary(
                "https://chem.washington.edu/bs-biochemistry",
                "Bachelor of Science in Biochemistry"
            ),
            &ba_target
        ));
    }

    #[test]
    fn primary_discovery_shape_eligibility_matches_verification_and_identity_gates() {
        let target = serde_json::json!({"ownerType":"major"});
        let primary = serde_json::json!({
            "sourceRoleStatus":"primary",
            "canCreateSchedulableRows":true,
            "canBePrimary":true
        });
        assert!(is_primary_discovery_candidate_shape_eligible(
            &primary, &target
        ));
        assert!(!is_primary_discovery_candidate_shape_eligible(
            &serde_json::json!({"sourceRoleStatus":"primary", "requiresVerification":true}),
            &target
        ));
        assert!(is_primary_discovery_candidate_shape_eligible(
            &serde_json::json!({"sourceRoleStatus":"primary", "requiresVerification":true, "verified":true}),
            &target
        ));
        assert!(!is_primary_discovery_candidate_shape_eligible(
            &serde_json::json!({"sourceRoleStatus":"primary", "canBePrimary":false}),
            &target
        ));
        assert!(!is_primary_discovery_candidate_shape_eligible(
            &serde_json::json!({"sourceRoleStatus":"primary", "label":"Search"}),
            &target
        ));
        let campus_index = serde_json::json!({
            "sourceRoleStatus":"primary",
            "sourceKinds":["campus-major-index"],
            "sameMajorIdentityScore":0
        });
        assert!(!is_primary_discovery_candidate_shape_eligible(
            &campus_index,
            &target
        ));
        let matching_index = serde_json::json!({
            "sourceRoleStatus":"primary",
            "sourceKinds":["campus-major-index"],
            "sameMajorIdentityScore":1
        });
        assert!(is_primary_discovery_candidate_shape_eligible(
            &matching_index,
            &target
        ));
        assert!(!is_primary_discovery_candidate_shape_eligible(
            &matching_index,
            &serde_json::json!({"ownerType":"pathway"})
        ));
        let matching_pathway_index = serde_json::json!({
            "sourceRoleStatus":"primary",
            "sourceKinds":["campus-major-index"],
            "sameMajorIdentityScore":1,
            "pathwayIdentityScore":1
        });
        assert!(is_primary_discovery_candidate_shape_eligible(
            &matching_pathway_index,
            &serde_json::json!({"ownerType":"pathway"})
        ));
    }

    #[test]
    fn skip_navigation_discovery_filter_matches_link_text_fallback_and_fragment_rules() {
        for label in [
            "Close menu",
            "Contact us",
            "Search",
            "Site map",
            "Skip to content",
            "Skip to main content",
            "User account menu",
        ] {
            assert!(is_skip_navigation_discovery_candidate(
                &serde_json::json!({"label": label})
            ));
        }
        assert!(!is_skip_navigation_discovery_candidate(
            &serde_json::json!({"label": "Skip to footer"})
        ));
        assert!(!is_skip_navigation_discovery_candidate(
            &serde_json::json!({"linkText":"","anchorText":"Skip to content"})
        ));
        assert!(is_skip_navigation_discovery_candidate(
            &serde_json::json!({"url":"https://example.test/page#content"})
        ));
        assert!(!is_skip_navigation_discovery_candidate(
            &serde_json::json!({"url":"https://example.test/page#section"})
        ));
    }

    #[test]
    fn same_program_child_sibling_and_zero_course_rules_match_cjs_results() {
        let path_cases = [
            (
                "https://dept.edu/biology/overview",
                "https://dept.edu/biology/requirements",
                true,
            ),
            (
                "https://dept.edu/biology/options",
                "https://dept.edu/biology/options/acs",
                true,
            ),
            (
                "https://dept.edu/biology/options",
                "https://dept.edu/biology/curriculum",
                true,
            ),
            (
                "https://dept.edu/biology/requirements",
                "https://other.edu/biology/requirements",
                false,
            ),
            (
                "https://dept.edu/biology/requirements",
                "https://dept.edu/biology/requirements",
                true,
            ),
        ];
        for (base, candidate, expected) in path_cases {
            assert_eq!(
                is_same_program_child_or_sibling_page(base, candidate),
                expected,
                "{base} => {candidate}"
            );
        }

        let target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "existingPrimaryUrl":"https://dept.edu/biology/overview",
            "reevaluationContext":{"parsedUwCourseCodeCount":0,"hasStrongRequirementCue":true},
            "ownerType":"major",
            "title":"Biology",
            "label":"Biology",
            "keywordTokens":["biology"]
        });
        let candidate = serde_json::json!({
            "url":"https://dept.edu/biology/requirements",
            "label":"Biology Degree Requirements",
            "sourcePageUrl":"https://dept.edu/biology/overview"
        });
        assert!(is_same_program_zero_course_replacement_candidate(
            &target,
            &candidate,
            "primary-degree-requirements",
            "Biology degree requirements and curriculum"
        ));
        assert!(!is_same_program_zero_course_replacement_candidate(
            &target,
            &candidate,
            "primary-degree-requirements",
            "Sample schedule and degree map"
        ));
        let nonzero_target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "existingPrimaryUrl":"https://dept.edu/biology/overview",
            "reevaluationContext":{"parsedUwCourseCodeCount":1,"hasStrongRequirementCue":true},
            "ownerType":"major",
            "title":"Biology",
            "label":"Biology",
            "keywordTokens":["biology"]
        });
        assert!(!is_same_program_zero_course_replacement_candidate(
            &nonzero_target,
            &candidate,
            "primary-degree-requirements",
            "Biology degree requirements and curriculum"
        ));
        let route_conflict_target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "existingPrimaryUrl":"https://dept.edu/chemistry/overview",
            "reevaluationContext":{"parsedUwCourseCodeCount":0,"hasStrongRequirementCue":true},
            "ownerType":"major",
            "title":"Chemistry BA",
            "label":"Chemistry BA",
            "keywordTokens":["chemistry"]
        });
        let candidate_without_route_metadata = serde_json::json!({
            "url":"https://dept.edu/chemistry/requirements",
            "label":"Chemistry requirements"
        });
        assert!(!is_same_program_zero_course_replacement_candidate(
            &route_conflict_target,
            &candidate_without_route_metadata,
            "primary-degree-requirements",
            "BS Chemistry degree requirements"
        ));
    }

    #[test]
    fn pathway_hub_child_candidate_requires_identity_same_program_and_non_support_source() {
        let target = serde_json::json!({
            "ownerType":"pathway",
            "pathwayId":"acs-option",
            "title":"Biology",
            "label":"ACS Option",
            "existingPrimaryUrl":"https://dept.edu/biology/options"
        });
        let candidate = serde_json::json!({
            "url":"https://dept.edu/biology/options/acs-option",
            "label":"ACS Option requirements",
            "sourcePageUrl":"https://dept.edu/biology/options",
            "sourceKind":"discovered-anchor"
        });
        assert!(is_same_program_pathway_hub_child_source_candidate(
            &target,
            &candidate,
            "department-requirements",
            "ACS Option degree requirements"
        ));
        assert!(!is_same_program_pathway_hub_child_source_candidate(
            &target,
            &serde_json::json!({
                "url":"https://dept.edu/biology/options/acs-option",
                "label":"Advising ACS option curriculum",
                "sourcePageUrl":"https://dept.edu/biology/options"
            }),
            "department-requirements",
            "Advising ACS option curriculum"
        ));
        assert!(!is_same_program_pathway_hub_child_source_candidate(
            &target,
            &serde_json::json!({
                "url":"https://other.edu/biology/options/acs-option",
                "label":"ACS Option requirements",
                "sourcePageUrl":"https://dept.edu/biology/options"
            }),
            "department-requirements",
            "ACS Option degree requirements"
        ));
    }

    #[test]
    fn pathway_identity_role_override_obeys_identity_cues_and_source_provenance() {
        let target = serde_json::json!({
            "ownerType":"pathway",
            "title":"Chemistry",
            "label":"ACS Option",
            "pathwayId":"acs-option"
        });
        let official = serde_json::json!({
            "url":"https://chem.washington.edu/chemistry/acs-option",
            "label":"ACS Option",
            "sourceKind":"official-link"
        });
        assert!(is_pathway_identity_primary_page(
            &target,
            &official,
            "department-requirements",
            "Chemistry ACS Option degree requirements"
        ));
        assert!(!is_pathway_identity_primary_page(
            &target,
            &official,
            "primary-degree-requirements",
            "Chemistry ACS Option degree requirements"
        ));
        assert!(!is_pathway_identity_primary_page(
            &target,
            &official,
            "ignored",
            "Advising ACS option curriculum"
        ));
        assert!(!is_pathway_identity_primary_page(
            &target,
            &official,
            "ignored",
            "Admission prerequisites for ACS option"
        ));
        assert!(is_pathway_identity_primary_page(
            &target,
            &serde_json::json!({
                "url":"https://chem.washington.edu/chemistry/acs-option",
                "label":"ACS Option",
                "sourcePageUrl":"https://chem.washington.edu/programs"
            }),
            "ignored",
            "Chemistry ACS Option degree requirements"
        ));
        assert!(!is_pathway_identity_primary_page(
            &target,
            &serde_json::json!({
                "url":"https://chem.washington.edu/chemistry/acs-option",
                "label":"Geology",
                "sourceKind":"official-link"
            }),
            "ignored",
            "Geology program"
        ));
        assert!(!is_pathway_identity_primary_page(
            &serde_json::json!({"ownerType":"major", "title":"Chemistry", "label":"ACS Option", "pathwayId":"acs-option"}),
            &official,
            "ignored",
            "Chemistry ACS Option degree requirements"
        ));
        assert!(!is_pathway_identity_primary_page(
            &serde_json::json!({"ownerType":"pathway", "title":"Chemistry", "label":"ACS Option", "pathwayId":""}),
            &official,
            "ignored",
            "Chemistry ACS Option degree requirements"
        ));
    }

    #[test]
    fn full_discovery_candidate_score_matches_cjs_astronomy_fixtures() {
        let target = serde_json::json!({
            "ownerType":"major",
            "title":"Astronomy",
            "label":"Astronomy",
            "keywordTokens":["astronomy"],
            "campusId":"uw-seattle",
            "existingPrimaryUrl":"https://astro.washington.edu/timeline-and-requirements",
            "pathwayCount":1,
            "reevaluationContext":{}
        });
        let undergraduate = serde_json::json!({
            "url":"https://astro.washington.edu/undergraduate/program",
            "label":"Undergraduate Program",
            "sourceKind":"discovered-anchor",
            "anchorText":"Undergraduate Program",
            "pageTitle":"Undergraduate Program | Department of Astronomy | University of Washington",
            "pageHeadings":["Undergraduate Program", "Major Admissions Requirements", "Degree Requirements"]
        });
        assert_eq!(
            score_discovery_candidate(&target, &undergraduate),
            serde_json::json!({
                "score":104,
                "confidence":"high",
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "parserType":"html-degree-page",
                "canCreateSchedulableRows":true,
                "reasons":[
                    "admissions wording",
                    "discovered from an official source page",
                    "explicit degree-requirements wording",
                    "explicitly names the selected major",
                    "major-admissions-requirements wording",
                    "matches major keyword \"astronomy\"",
                    "page title fetched successfully",
                    "primary degree requirements source role",
                    "stays on an official UW domain",
                    "stays on the current official department host",
                    "undergraduate path segment",
                    "undergraduate-program wording"
                ],
                "detectedYears":[],
                "latestDetectedYear":null
            })
        );
        for (candidate, expected_reason) in [
            (
                serde_json::json!({
                    "url":"https://astro.washington.edu/timeline-and-requirements",
                    "label":"Timeline and Requirements",
                    "sourceKind":"official-link",
                    "pageTitle":"Timeline and Requirements | Department of Astronomy | University of Washington",
                    "pageHeadings":["Timeline & Requirements", "Overview", "Graduate Program"]
                }),
                "graduate-only source does not match undergraduate owner",
            ),
            (
                serde_json::json!({
                    "url":"https://astro.washington.edu/graduate-program",
                    "label":"Graduate Program",
                    "sourceKind":"discovered-anchor",
                    "pageTitle":"Graduate Program | Department of Astronomy | University of Washington",
                    "pageHeadings":["Graduate Program", "Timeline & Requirements", "PhD Requirements"]
                }),
                "graduate-only source does not match undergraduate owner",
            ),
        ] {
            assert_eq!(
                score_discovery_candidate(&target, &candidate),
                serde_json::json!({
                    "score":-100,
                    "confidence":"low",
                    "sourceRole":"ignored",
                    "sourceRoleStatus":"ignored",
                    "parserType":"generic-html",
                    "canCreateSchedulableRows":false,
                    "reasons":[expected_reason]
                })
            );
        }

        let pathway_target = serde_json::json!({
            "ownerType":"pathway",
            "pathwayId":"acs-option",
            "title":"Biology",
            "label":"ACS Option",
            "keywordTokens":["biology"],
            "campusId":"uw-seattle",
            "existingPrimaryUrl":"https://dept.edu/biology/options",
            "pathwayCount":3,
            "reevaluationContext":{}
        });
        let pathway_candidate = serde_json::json!({
            "url":"https://dept.edu/biology/options/acs-option",
            "label":"ACS Option requirements",
            "sourceKind":"discovered-anchor",
            "sourcePageUrl":"https://dept.edu/biology/options",
            "pageTitle":"ACS Option Degree Requirements",
            "pageHeadings":["ACS Option", "Degree Requirements", "Biology"]
        });
        assert_eq!(
            score_discovery_candidate(&pathway_target, &pathway_candidate),
            serde_json::json!({
                "score":149,
                "confidence":"high",
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "parserType":"html-degree-page",
                "canCreateSchedulableRows":true,
                "reasons":[
                    "discovered from an official source page",
                    "explicit degree-requirements wording",
                    "explicitly names the selected major",
                    "explicitly names the selected pathway or route",
                    "matches major keyword \"biology\"",
                    "official source path matches the selected pathway",
                    "page title fetched successfully",
                    "primary degree requirements source role",
                    "same-program option/concentration child source matches the selected pathway",
                    "stays on the current official department host",
                    "stays on the same department or school page"
                ],
                "detectedYears":[],
                "latestDetectedYear":null
            })
        );

        let zero_course_target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "existingPrimaryUrl":"https://dept.edu/biology/overview",
            "reevaluationContext":{"parsedUwCourseCodeCount":0,"hasStrongRequirementCue":true},
            "ownerType":"major",
            "title":"Biology",
            "label":"Biology",
            "keywordTokens":["biology"],
            "campusId":"uw-seattle",
            "pathwayCount":1
        });
        let zero_course_candidate = serde_json::json!({
            "url":"https://dept.edu/biology/requirements",
            "label":"Biology degree requirements and curriculum",
            "sourcePageUrl":"https://dept.edu/biology/overview",
            "sourceKind":"discovered-anchor",
            "pageTitle":"Biology Degree Requirements",
            "pageHeadings":["Biology Degree Requirements", "Curriculum"]
        });
        assert_eq!(
            score_discovery_candidate(&zero_course_target, &zero_course_candidate),
            serde_json::json!({
                "score":171,
                "confidence":"high",
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "parserType":"html-degree-page",
                "canCreateSchedulableRows":true,
                "reasons":[
                    "curriculum wording",
                    "discovered from an official source page",
                    "explicit degree-requirements wording",
                    "explicitly names the selected major",
                    "matches major keyword \"biology\"",
                    "official source path matches the selected major",
                    "page title fetched successfully",
                    "primary degree requirements source role",
                    "requirements path segment",
                    "same-program curriculum child can replace a zero-course overview primary",
                    "same-program requirement source can replace a zero-course primary",
                    "stays on the current official department host",
                    "stays on the same department or school page"
                ],
                "detectedYears":[],
                "latestDetectedYear":null
            })
        );
    }

    #[test]
    fn candidate_scoring_keeps_year_recency_behind_degree_route_safety() {
        let target = serde_json::json!({
            "ownerType":"major",
            "title":"Biochemistry",
            "label":"Biochemistry BA",
            "keywordTokens":["biochemistry"],
            "campusId":"uw-seattle",
            "existingPrimaryUrl":"https://chem.washington.edu/ba-biochemistry-2017.pdf",
            "pathwayCount":3,
            "reevaluationContext":{"currentSourceLatestYear":2017}
        });
        let ba_candidate = serde_json::json!({
            "url":"https://chem.washington.edu/ba-biochemistry-2024.pdf",
            "label":"BA Biochemistry Degree Requirements",
            "sourceKind":"official-link",
            "pageTitle":"BA Biochemistry Degree Requirements",
            "pageHeadings":["BA Biochemistry", "Degree Requirements", "2024"]
        });
        assert_eq!(
            score_discovery_candidate(&target, &ba_candidate),
            serde_json::json!({
                "score":135,
                "confidence":"high",
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "parserType":"pdf-degree-sheet",
                "canCreateSchedulableRows":true,
                "reasons":[
                    "already stored as an official source",
                    "explicit degree-requirements wording",
                    "explicitly names the selected major",
                    "matches major keyword \"biochemistry\"",
                    "matches the selected degree route",
                    "more current year signal than current primary (2024 vs 2017)",
                    "official source path matches the selected major",
                    "primary degree requirements source role",
                    "route-specific page may not cover every pathway in the selected major",
                    "stays on an official UW domain",
                    "stays on the current official department host",
                    "verified against an official source candidate"
                ],
                "detectedYears":[2024],
                "latestDetectedYear":2024
            })
        );

        let bs_candidate = serde_json::json!({
            "url":"https://chem.washington.edu/bs-biochemistry-2024.pdf",
            "label":"BS Biochemistry Checklist",
            "sourceKind":"official-link",
            "pageTitle":"BS Biochemistry Checklist",
            "pageHeadings":["BS Biochemistry", "Degree Requirements", "2024"]
        });
        let score = score_discovery_candidate(&target, &bs_candidate);
        assert_eq!(score["score"], 107);
        assert_eq!(score["confidence"], "high");
        assert!(score["reasons"].as_array().unwrap().iter().any(|reason| {
            reason.as_str() == Some("candidate appears to describe a different degree route")
        }));
        assert!(!score["reasons"].as_array().unwrap().iter().any(|reason| {
            reason
                .as_str()
                .is_some_and(|reason| reason.contains("year signal than current primary"))
        }));
    }

    #[test]
    fn discovery_confidence_and_catalog_credential_gates_match_cjs() {
        let durable_cases = [
            (
                serde_json::json!({"keywordTokens":["biology"]}),
                0,
                23,
                false,
                false,
            ),
            (
                serde_json::json!({"keywordTokens":["biology"]}),
                0,
                24,
                false,
                true,
            ),
            (
                serde_json::json!({"keywordTokens":["computer", "science", "engineering"]}),
                2,
                0,
                false,
                false,
            ),
            (
                serde_json::json!({"keywordTokens":["computer", "science", "engineering"]}),
                3,
                0,
                false,
                true,
            ),
            (
                serde_json::json!({"keywordTokens":["computer", "science", "engineering"]}),
                0,
                0,
                true,
                true,
            ),
            (serde_json::json!({"keywordTokens":[]}), 0, 0, false, true),
        ];
        for (target, keywords, identity_score, pathway_evidence, expected) in durable_cases {
            assert_eq!(
                has_durable_high_confidence_owner_identity(
                    &target,
                    keywords,
                    identity_score,
                    pathway_evidence
                ),
                expected,
                "{target}"
            );
        }
        let calibration_cases = [
            (
                serde_json::json!({"ownerType":"major"}),
                "primary-degree-requirements",
                28,
                false,
                false,
                None,
                "high",
            ),
            (
                serde_json::json!({"ownerType":"major"}),
                "primary-degree-requirements",
                12,
                false,
                false,
                None,
                "medium",
            ),
            (
                serde_json::json!({"ownerType":"major"}),
                "primary-degree-requirements",
                11,
                false,
                false,
                None,
                "low",
            ),
            (
                serde_json::json!({"ownerType":"major"}),
                "primary-degree-requirements",
                28,
                false,
                false,
                Some(false),
                "medium",
            ),
            (
                serde_json::json!({"ownerType":"pathway", "pathwayId":"acs"}),
                "department-requirements",
                28,
                true,
                false,
                None,
                "medium",
            ),
            (
                serde_json::json!({"ownerType":"pathway", "pathwayId":"acs"}),
                "department-requirements",
                28,
                true,
                true,
                None,
                "high",
            ),
        ];
        for (target, role, score, broad_miss, pathway_evidence, durable, expected) in
            calibration_cases
        {
            assert_eq!(
                calibrate_discovery_confidence(
                    &target,
                    role,
                    score,
                    broad_miss,
                    pathway_evidence,
                    durable
                ),
                expected,
                "{target}"
            );
        }
        let catalog_url = serde_json::json!({
            "url":"https://www.washington.edu/students/gencat/program/S/Chemistry.html"
        });
        assert!(has_selected_undergraduate_catalog_major_credential(
            &serde_json::json!({"ownerType":"major", "keywordTokens":["chemistry"]}),
            &catalog_url,
            "bachelor of science chemistry major"
        ));
        assert!(!has_selected_undergraduate_catalog_major_credential(
            &serde_json::json!({"ownerType":"major", "keywordTokens":["chemistry"]}),
            &serde_json::json!({"url":"https://dept.edu/chemistry"}),
            "bachelor of science chemistry major"
        ));
        assert!(!has_selected_undergraduate_catalog_major_credential(
            &serde_json::json!({"ownerType":"major", "keywordTokens":["chemistry"]}),
            &catalog_url,
            "bachelor of science chemistry"
        ));
    }

    #[test]
    fn identity_match_scores_and_reasons_match_cjs_route_fixtures() {
        let cases = [
            (
                serde_json::json!({"ownerType":"pathway", "title":"Biology", "label":"ACS Option", "pathwayId":"acs-option"}),
                serde_json::json!({"url":"https://chem.washington.edu/biology/acs-option", "label":"ACS Option", "sourceKind":"official-link"}),
                "ACS Option requirements",
                serde_json::json!({
                    "score":40,
                    "reasons":["official source path matches the selected pathway", "verified against an official source candidate"],
                    "pathwayIdentityMatched":true
                }),
            ),
            (
                serde_json::json!({"ownerType":"pathway", "title":"Environmental Sustainability", "label":"Business and Nonprofit Leadership Option", "pathwayId":"business-option"}),
                serde_json::json!({"url":"https://www.washington.edu/students/gencat/program/T/B.html#credential-UG-123", "label":"Bachelor of Arts: Business and Nonprofit Leadership", "sourceKind":"targeted-official-candidate"}),
                "Bachelor of Arts: Business and Nonprofit Leadership",
                serde_json::json!({
                    "score":70,
                    "reasons":["official catalog credential names the selected pathway", "verified against an official source candidate"],
                    "pathwayIdentityMatched":true
                }),
            ),
            (
                serde_json::json!({"ownerType":"major", "title":"American Indian Studies", "label":"American Indian Studies", "keywordTokens":["american", "indian", "studies"]}),
                serde_json::json!({"url":"https://ais.washington.edu/ba-american-indian-studies", "sourceKind":"official-link"}),
                "BA American Indian Studies requirements",
                serde_json::json!({
                    "score":38,
                    "reasons":["official source path matches the selected major", "verified against an official source candidate"],
                    "pathwayIdentityMatched":false
                }),
            ),
            (
                serde_json::json!({"ownerType":"major", "title":"Chemistry BA", "label":"Chemistry BA", "keywordTokens":["chemistry"]}),
                serde_json::json!({"url":"https://chem.washington.edu/bs-chemistry", "label":"BS Chemistry degree requirements", "sourceKind":"official-link"}),
                "BS Chemistry degree requirements",
                serde_json::json!({
                    "score":14,
                    "reasons":["candidate appears to describe a different degree route", "official source path matches the selected major"],
                    "pathwayIdentityMatched":false
                }),
            ),
            (
                serde_json::json!({"ownerType":"pathway", "title":"Biology", "label":"ACS Option", "pathwayId":"acs-option"}),
                serde_json::json!({"url":"https://chem.washington.edu/biology/acs-option", "label":"Bachelor of Arts: Geology", "sourceKind":"official-link"}),
                "Bachelor of Arts: Geology",
                serde_json::json!({
                    "score":16,
                    "reasons":["candidate appears to describe a different degree route", "official source path matches the selected pathway"],
                    "pathwayIdentityMatched":true
                }),
            ),
        ];
        for (target, candidate, combined_text, expected) in cases {
            assert_eq!(
                score_discovery_identity_match(&target, &candidate, combined_text),
                expected,
                "{target} {candidate}"
            );
        }
    }

    #[test]
    fn pathway_identity_score_matches_whole_page_local_path_and_catalog_route_signals() {
        let cases = [
            (
                serde_json::json!({"title":"Biology", "label":"ACS Option", "pathwayId":"acs-option"}),
                serde_json::json!({"url":"https://chem.washington.edu/biology/acs-option", "label":"ACS Option", "pageTitle":"Biology degree requirements"}),
                "Biology ACS Option degree requirements",
                100,
            ),
            (
                serde_json::json!({"title":"Chemistry", "label":"Environmental Policy and Law Option", "pathwayId":"environmental-policy-and-law-option"}),
                serde_json::json!({"url":"https://envstudies.uw.edu/programs/environmental-policy-and-law", "label":"Environmental Policy and Law", "pageTitle":"Environmental Policy and Law"}),
                "Environmental Policy and Law undergraduate requirements",
                100,
            ),
            (
                serde_json::json!({"title":"Chemistry", "label":"Environmental Policy and Law Option", "pathwayId":"environmental-policy-and-law-option"}),
                serde_json::json!({"url":"https://envstudies.uw.edu/major", "label":"Environmental Policy", "pageTitle":"Program"}),
                "Environmental Policy",
                47,
            ),
            (
                serde_json::json!({"title":"Chemistry", "label":"Environmental Policy and Law Option", "pathwayId":"environmental-policy-and-law-option"}),
                serde_json::json!({"url":"https://envstudies.uw.edu/major", "label":"Geology", "pageTitle":"Program"}),
                "Geology",
                0,
            ),
            (
                serde_json::json!({"title":"Environmental Sustainability", "label":"Business and Nonprofit Leadership Option", "pathwayId":"business-nonprofit-leadership-option"}),
                serde_json::json!({"url":"https://www.washington.edu/students/gencat/program/T/B.html#credential-UG-123", "label":"Bachelor of Arts: Business and Nonprofit Leadership"}),
                "Business and Nonprofit Leadership",
                100,
            ),
        ];
        for (target, candidate, combined_text, expected) in cases {
            assert_eq!(
                score_discovery_pathway_identity(&target, &candidate, Some(combined_text)),
                expected,
                "{target} {candidate}"
            );
        }
        assert_eq!(
            score_discovery_pathway_identity(
                &serde_json::json!({"title":"Biology", "label":"Biology", "pathwayId":"biology"}),
                &serde_json::json!({"label":"Biology requirements"}),
                Some("Biology requirements"),
            ),
            0
        );
    }

    #[test]
    fn route_cue_scores_preserve_degree_catalog_and_pathway_rules() {
        let matching = score_discovery_route_cues(
            &serde_json::json!({"title":"Biology BA", "label":"Biology BA"}),
            &serde_json::json!({}),
            "primary-degree-requirements",
            "Bachelor of Arts in Biology",
        );
        assert_eq!(matching.score, 8);
        assert_eq!(matching.reasons, ["matches the selected degree route"]);

        let single_route = score_discovery_route_cues(
            &serde_json::json!({"ownerType":"major", "pathwayCount":3, "title":"Biology", "label":"Biology"}),
            &serde_json::json!({"label":"BS Biology requirements"}),
            "primary-degree-requirements",
            "BS Biology requirements",
        );
        assert_eq!(single_route.score, -10);
        assert_eq!(
            single_route.reasons,
            ["route-specific page may not cover every pathway in the selected major"]
        );

        let major_anchor = score_discovery_route_cues(
            &serde_json::json!({"ownerType":"major", "title":"Biology"}),
            &serde_json::json!({"url":"https://www.washington.edu/#credential-UG-BIO"}),
            "official-catalog",
            "Biology program",
        );
        assert_eq!(major_anchor.score, 14);
        assert_eq!(
            major_anchor.reasons,
            ["official catalog URL includes a major-specific anchor"]
        );

        let pathway_anchor = score_discovery_route_cues(
            &serde_json::json!({"ownerType":"pathway", "pathwayId":"biology-acs", "title":"Biology", "label":"ACS Certification"}),
            &serde_json::json!({"url":"https://www.washington.edu/#program-UG-BIO"}),
            "official-catalog",
            "Biology program",
        );
        assert_eq!(pathway_anchor.score, -2);
        assert_eq!(
            pathway_anchor.reasons,
            [
                "official catalog URL includes a major-specific anchor",
                "major-level catalog anchor may not isolate the selected pathway"
            ]
        );

        let pathway_sheet = score_discovery_route_cues(
            &serde_json::json!({"pathwayId":"biology-acs", "title":"Biology", "label":"ACS Certification"}),
            &serde_json::json!({}),
            "pathway-degree-sheet",
            "Biology pathway degree sheet",
        );
        assert_eq!(pathway_sheet.score, 34);
        assert!(pathway_sheet.has_pathway_specific_evidence);

        let broad_department = score_discovery_route_cues(
            &serde_json::json!({"pathwayId":"biology-acs", "title":"Biology", "label":"ACS Certification"}),
            &serde_json::json!({}),
            "department-requirements",
            "Biology degree requirements",
        );
        assert_eq!(broad_department.score, -14);
        assert!(broad_department.broad_department_misses_selected_pathway);
        assert_eq!(
            broad_department.reasons,
            ["broad department page does not name the selected pathway"]
        );
    }

    #[test]
    fn candidate_provenance_score_matches_cjs_sources_and_host_affinity() {
        let target = serde_json::json!({
            "existingPrimaryUrl":"https://chem.washington.edu/timeline"
        });
        let candidate = serde_json::json!({
            "url":"https://chem.washington.edu/ba-chemistry",
            "sourcePageUrl":"https://chem.washington.edu/undergraduate/programs",
            "sourceKind":"official-link"
        });
        let result = score_discovery_candidate_provenance(&target, &candidate);
        assert_eq!(result.score, 17);
        assert_eq!(
            result.reasons,
            [
                "already stored as an official source",
                "stays on the same department or school page",
                "stays on the current official department host",
                "stays on an official UW domain",
            ]
        );

        let weights = [
            ("discovered-anchor", 2),
            ("campus-major-index", 3),
            ("official-site-root", 3),
            ("targeted-official-candidate", 4),
            ("inferred-hub-child-candidate", 4),
            ("unknown", 0),
        ];
        for (source_kind, expected) in weights {
            let score = score_discovery_candidate_provenance(
                &serde_json::json!({}),
                &serde_json::json!({"sourceKind":source_kind, "url":"https://example.org/page"}),
            );
            assert_eq!(score.score, expected, "{source_kind}");
            assert_eq!(
                score.reasons.len(),
                usize::from(expected != 0),
                "{source_kind}"
            );
        }
    }

    #[test]
    fn add_scored_candidate_matches_cjs_normalization_metadata_and_evidence() {
        let target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "ownerType":"major",
            "ownerKey":"uw-seattle-astronomy",
            "planId":"uw-seattle-astronomy",
            "campusId":"uw-seattle",
            "title":"Astronomy",
            "label":"Astronomy",
            "keywordTokens":["astronomy"],
            "existingPrimaryUrl":"https://astro.washington.edu/timeline-and-requirements",
            "pathwayCount":0
        });
        let raw_candidate = serde_json::json!({
            "url":"https://ASTRO.WASHINGTON.EDU/undergraduate-program#requirements",
            "label":"Undergraduate Program",
            "anchorText":"Undergraduate Program",
            "pageTitle":"Undergraduate Program | Department of Astronomy | University of Washington",
            "pageHeadings":["Undergraduate Program", "Degree Requirements"],
            "contentSnippets":["Astronomy students complete required courses."],
            "sourcePageUrl":"https://astro.washington.edu/",
            "discoveredFromUrl":"https://astro.washington.edu/",
            "sourceKind":"discovered-anchor",
            "discoveryDepth":1
        });
        let mut candidates = HashMap::new();
        add_scored_discovery_candidate(&mut candidates, &target, &raw_candidate);
        assert_eq!(
            candidates.get("https://astro.washington.edu/undergraduate-program#requirements"),
            Some(&serde_json::json!({
                "url":"https://astro.washington.edu/undergraduate-program#requirements",
                "label":"Undergraduate Program",
                "anchorText":"Undergraduate Program",
                "linkText":"Undergraduate Program",
                "pageTitle":"Undergraduate Program | Department of Astronomy | University of Washington",
                "pageHeadings":["Undergraduate Program", "Degree Requirements"],
                "contentSnippets":["Astronomy students complete required courses."],
                "sourcePageUrl":"https://astro.washington.edu/",
                "discoveredFromUrl":"https://astro.washington.edu/",
                "sourceKinds":["discovered-anchor"],
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "supportOnly":false,
                "canBePrimary":true,
                "parserType":"html-degree-page",
                "canCreateSchedulableRows":true,
                "requiresVerification":false,
                "verified":true,
                "sectionAnchor":"#requirements",
                "sameDepartment":true,
                "sameMajorIdentityScore":70,
                "pathwayIdentityScore":0,
                "discoveryDepth":1.0,
                "score":146,
                "confidence":"high",
                "reasons":[
                    "discovered from an official source page",
                    "explicit degree-requirements wording",
                    "explicitly names the selected major",
                    r#"matches major keyword "astronomy""#,
                    "page title fetched successfully",
                    "primary degree requirements source role",
                    "required-courses wording",
                    "requirements path segment",
                    "stays on an official UW domain",
                    "stays on the current official department host",
                    "stays on the same department or school page",
                    "undergraduate path segment",
                    "undergraduate-program wording"
                ],
                "detectedYears":[],
                "latestDetectedYear":null
            }))
        );
    }

    #[test]
    fn add_scored_candidate_verification_resolves_anchor_inference_and_merges_provenance() {
        let target = serde_json::json!({
            "ownerType":"major",
            "campusId":"uw-seattle",
            "title":"Astronomy",
            "label":"Astronomy",
            "keywordTokens":["astronomy"]
        });
        let url = "https://astro.washington.edu/degree-requirements";
        let inferred_anchor = serde_json::json!({
            "url":url,
            "anchorText":"Astronomy degree requirements",
            "sourcePageUrl":"https://astro.washington.edu/",
            "sourceKind":"discovered-anchor",
            "discoveryDepth":1
        });
        let verified_page = serde_json::json!({
            "url":url,
            "label":"Astronomy degree requirements",
            "pageTitle":"Astronomy Degree Requirements",
            "pageHeadings":["Degree Requirements"],
            "sourceKind":"official-link",
            "discoveryDepth":0,
            "verified":true
        });
        let mut candidates = HashMap::new();
        add_scored_discovery_candidate(&mut candidates, &target, &inferred_anchor);
        let initial = candidates.get(url).expect("anchor candidate is retained");
        assert_eq!(initial["requiresVerification"], true);
        assert_eq!(initial["verified"], false);
        add_scored_discovery_candidate(&mut candidates, &target, &verified_page);
        let merged = candidates.get(url).expect("candidate remains keyed by URL");
        assert_eq!(merged["requiresVerification"], false);
        assert_eq!(merged["verified"], true);
        assert_eq!(
            merged["sourceKinds"],
            serde_json::json!(["discovered-anchor", "official-link"])
        );
        assert_eq!(merged["pageTitle"], "Astronomy Degree Requirements");
    }

    #[test]
    fn candidate_projection_matches_cjs_suggestion_categories_and_audit_contract() {
        let target = serde_json::json!({
            "analysisMode":"missing-primary",
            "ownerType":"major",
            "ownerKey":"uw-seattle-astronomy",
            "planId":"uw-seattle-astronomy",
            "campusId":"uw-seattle",
            "title":"Astronomy",
            "label":"Astronomy",
            "keywordTokens":["astronomy"],
            "pathwayCount":0,
            "existingPrimaryUrl":null
        });
        let raw_candidate = serde_json::json!({
            "url":"https://ASTRO.WASHINGTON.EDU/undergraduate-program#requirements",
            "label":"Undergraduate Program",
            "anchorText":"Undergraduate Program",
            "pageTitle":"Undergraduate Program | Department of Astronomy | University of Washington",
            "pageHeadings":["Undergraduate Program", "Degree Requirements"],
            "contentSnippets":["Astronomy students complete required courses."],
            "sourcePageUrl":"https://astro.washington.edu/",
            "discoveredFromUrl":"https://astro.washington.edu/",
            "sourceKind":"discovered-anchor",
            "discoveryDepth":1
        });
        let mut candidates = HashMap::new();
        add_scored_discovery_candidate(&mut candidates, &target, &raw_candidate);
        let projection = project_discovery_candidates(&target, &candidates);
        assert_eq!(projection["candidateCount"], 1);
        assert_eq!(projection["suggestedAction"], "add-missing-primary");
        assert_eq!(projection["suggestedScoreDelta"], serde_json::Value::Null);
        assert_eq!(projection["suggestedPrimary"]["score"], 138);
        assert_eq!(projection["primaryCandidates"].as_array().unwrap().len(), 1);
        assert_eq!(projection["supportCandidates"].as_array().unwrap().len(), 0);
        assert_eq!(
            projection["supplementalCandidates"],
            projection["supportCandidates"]
        );
        assert_eq!(
            projection["nonSchedulableCandidates"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
        assert_eq!(
            projection["sourceDiscoveryAuditLines"],
            serde_json::json!([
                r#"[source discovery audit] Major id: uw-seattle-astronomy Owner id: uw-seattle-astronomy Seed URL: https://astro.washington.edu/ Discovered from: https://astro.washington.edu/ Source URL: https://astro.washington.edu/undergraduate-program#requirements Candidate URL: https://astro.washington.edu/undergraduate-program#requirements Link text: Undergraduate Program Detected source role: primary-degree-requirements Detected role: primary-degree-requirements Source role: primary-degree-requirements Primary/support/non-schedulable status: primary Support-only: no Can be primary: yes Anchor preserved: yes Section anchor: #requirements Same department: yes Same major identity score: 70 Pathway identity score: 0 Parser type: html-degree-page Discovery depth: 1 Ranking score: 138 Score: 138 Reason for role: primary degree requirements source role Can create schedulable rows: yes Used for parsing: yes Reason: discovered from an official source page; explicit degree-requirements wording; explicitly names the selected major; matches major keyword "astronomy"; page title fetched successfully; primary degree requirements source role; required-courses wording; requirements path segment; stays on an official UW domain; stays on the same department or school page; undergraduate path segment; undergraduate-program wording"#
            ])
        );
    }

    #[test]
    fn targeted_official_follow_gates_and_priority_match_cjs() {
        let target =
            serde_json::json!({"ownerType":"pathway", "title":"Biology", "label":"Biology ACS"});
        let candidates = [
            (
                "identity",
                serde_json::json!({"sourceKinds":["discovered-anchor"], "sourceRole":"support-source", "sameDepartment":true, "sameMajorIdentityScore":70, "pathwayIdentityScore":20, "linkText":"Biology ACS track", "url":"https://biology.example.edu/biology/acs"}),
                Some(&target),
                true,
            ),
            (
                "unrelated",
                serde_json::json!({"sourceKinds":["discovered-anchor"], "sourceRole":"support-source", "sameDepartment":true, "sameMajorIdentityScore":70, "pathwayIdentityScore":20, "linkText":"Faculty", "url":"https://biology.example.edu/faculty"}),
                Some(&target),
                false,
            ),
            (
                "javascript-ascii-word-boundary",
                serde_json::json!({"sourceKinds":["discovered-anchor"], "sourceRole":"support-source", "linkText":"éfaculty", "url":"https://biology.example.edu/page"}),
                Some(&target),
                false,
            ),
            (
                "approved-override",
                serde_json::json!({"sourceKinds":["discovered-anchor"], "sourceRole":"support-source", "sameDepartment":false, "linkText":"Approved Courses", "url":"https://biology.example.edu/faculty-approved-courses"}),
                None,
                true,
            ),
            (
                "has-title",
                serde_json::json!({"sourceKinds":["discovered-anchor"], "sourceRole":"support-source", "pageTitle":"Page", "linkText":"Requirements", "url":"https://biology.example.edu/requirements"}),
                Some(&target),
                false,
            ),
            (
                "depth-two",
                serde_json::json!({"sourceKinds":["discovered-anchor"], "sourceRole":"support-source", "discoveryDepth":2, "linkText":"Requirements", "url":"https://biology.example.edu/requirements"}),
                Some(&target),
                false,
            ),
            (
                "targeted-role",
                serde_json::json!({"sourceKinds":["discovered-anchor"], "sourceRole":"primary-degree-requirements", "url":"https://biology.example.edu/page"}),
                Some(&target),
                true,
            ),
            (
                "sample",
                serde_json::json!({"sourceKinds":["discovered-anchor"], "sourceRole":"sample-schedule", "linkText":"Requirements", "url":"https://biology.example.edu/requirements"}),
                Some(&target),
                false,
            ),
            (
                "pathway-cue",
                serde_json::json!({"sourceKinds":["discovered-anchor"], "sourceRole":"support-source", "sameDepartment":true, "sameMajorIdentityScore":70, "pathwayIdentityScore":20, "linkText":"ACS track", "url":"https://biology.example.edu/biology/acs"}),
                Some(&target),
                true,
            ),
        ];
        for (label, candidate, candidate_target, expected) in candidates {
            assert_eq!(
                should_follow_targeted_official_candidate(&candidate, candidate_target),
                expected,
                "{label}"
            );
        }
        assert!(is_high_value_requirement_verification_candidate(
            &serde_json::json!({
                "sourceRole":"primary-degree-requirements",
                "url":"https://biology.example.edu/requirements"
            })
        ));
        assert!(!is_high_value_requirement_verification_candidate(
            &serde_json::json!({
                "sourceRole":"support-source",
                "url":"https://biology.example.edu/requirements"
            })
        ));

        let candidates = [
            serde_json::json!({"url":"https://x.edu/requirements", "anchorText":"Requirements", "discoveryDepth":0, "score":10}),
            serde_json::json!({"url":"https://x.edu/requirements/scholarships", "anchorText":"Scholarships", "discoveryDepth":1, "score":20}),
            serde_json::json!({"url":"https://x.edu/biology", "anchorText":"Biology", "discoveryDepth":1, "score":5}),
        ];
        let mut ordered = candidates.iter().collect::<Vec<_>>();
        ordered.sort_by(|left, right| compare_targeted_official_follow_candidates(left, right));
        assert_eq!(
            ordered
                .iter()
                .map(|candidate| candidate["url"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "https://x.edu/requirements",
                "https://x.edu/biology",
                "https://x.edu/requirements/scholarships"
            ]
        );
    }

    #[test]
    fn deep_verification_targets_obey_cjs_priority_depth_and_veto_rules() {
        let mut candidates = HashMap::new();
        candidates.insert(
            "https://x.edu/requirements".to_string(),
            json!({
                "url":"https://x.edu/requirements",
                "sourceRole":"primary-degree-requirements",
                "anchorText":"Degree Requirements",
                "linkText":"Degree Requirements",
                "discoveryDepth":2,
                "score":8
            }),
        );
        for (index, score) in [(0, 30), (1, 29), (2, 28), (3, 27), (4, 26), (5, 25)] {
            let url = format!("https://x.edu/eligible-{index}");
            candidates.insert(
                url.clone(),
                json!({"url":url,"discoveryDepth":1,"score":score}),
            );
        }
        candidates.insert(
            "https://x.edu/depth-two".to_string(),
            json!({"url":"https://x.edu/depth-two","discoveryDepth":2,"score":99}),
        );
        candidates.insert(
            "https://x.edu/file.pdf".to_string(),
            json!({"url":"https://x.edu/file.pdf","discoveryDepth":1,"score":99}),
        );
        candidates.insert(
            "https://x.edu/titled".to_string(),
            json!({"url":"https://x.edu/titled","pageTitle":"Already verified","discoveryDepth":1,"score":99}),
        );
        candidates.insert(
            "https://x.edu/skip".to_string(),
            json!({"url":"https://x.edu/skip","linkText":"Search","discoveryDepth":1,"score":99}),
        );
        candidates.insert(
            "https://x.edu/verified".to_string(),
            json!({"url":"https://x.edu/verified","discoveryDepth":1,"score":99}),
        );
        candidates.insert(
            "https://x.edu/low-score".to_string(),
            json!({"url":"https://x.edu/low-score","discoveryDepth":1,"score":7}),
        );
        let verified = HashSet::from(["https://x.edu/verified".to_string()]);

        let selected = select_mock_deep_verification_targets(&candidates, &verified);

        assert_eq!(
            selected
                .iter()
                .map(|candidate| candidate["url"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "https://x.edu/requirements",
                "https://x.edu/eligible-0",
                "https://x.edu/eligible-1",
                "https://x.edu/eligible-2",
                "https://x.edu/eligible-3",
                "https://x.edu/eligible-4"
            ]
        );
    }

    #[test]
    fn mock_discovery_owner_performs_deep_requirement_verification() {
        let timeline = "https://astro.washington.edu/timeline-and-requirements";
        let undergraduate = "https://astro.washington.edu/undergraduate-program";
        let requirements = "https://astro.washington.edu/degree-requirements";
        let root = "https://astro.washington.edu/";
        let target = json!({
            "analysisMode":"weak-existing-primary",
            "ownerType":"major",
            "ownerKey":"uw-seattle-astronomy",
            "planId":"uw-seattle-astronomy",
            "pathwayId":null,
            "campusId":"uw-seattle",
            "title":"Astronomy",
            "label":"Astronomy",
            "keywordTokens":["astronomy"],
            "pathwayCount":0,
            "officialLinks":[{"label":"Timeline and Requirements", "url":timeline}],
            "existingPrimary":{"label":"Timeline and Requirements", "url":timeline},
            "existingPrimaryUrl":timeline,
            "reevaluationSignals":[{"code":"primary-source-appears-year-specific"}]
        });
        let pages = HashMap::from([
            (
                timeline.to_string(),
                json!({
                    "url":timeline,"ok":true,"status":200,"finalUrl":timeline,
                    "contentType":"text/html","title":"Timeline and Requirements",
                    "headings":["Timeline and Requirements"],
                    "anchors":[{"url":undergraduate,"text":"Undergraduate Program"}],"error":null
                }),
            ),
            (
                root.to_string(),
                json!({
                    "url":root,"ok":true,"status":200,"finalUrl":root,
                    "contentType":"text/html","title":"Astronomy",
                    "headings":["Astronomy"],"anchors":[],"error":null
                }),
            ),
            (
                undergraduate.to_string(),
                json!({
                    "url":undergraduate,"ok":true,"status":200,"finalUrl":undergraduate,
                    "contentType":"text/html","title":"Astronomy Undergraduate Program",
                    "headings":["Undergraduate Program"],
                    "anchors":[{"url":requirements,"text":"Degree Requirements"}],"error":null
                }),
            ),
            (
                requirements.to_string(),
                json!({
                    "url":requirements,"ok":true,"status":200,"finalUrl":requirements,
                    "contentType":"text/html","title":"Astronomy Degree Requirements",
                    "headings":["Astronomy Degree Requirements","Required Courses"],
                    "anchors":[],"error":null
                }),
            ),
        ]);

        let result = analyze_mock_discovery_owner(&target, &pages);
        let verified = result["topCandidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|candidate| candidate["url"] == requirements)
            .expect("deep requirements candidate remains in the projection");

        assert_eq!(verified["pageTitle"], "Astronomy Degree Requirements");
        assert_eq!(verified["verified"], true);
        assert_eq!(verified["discoveryDepth"].as_f64(), Some(2.0));
        assert_eq!(result["targetedOfficialFollowCount"], 1);
        assert_eq!(result["sourcePages"].as_array().unwrap().len(), 3);
        assert_eq!(result["deeperDiscoveryEnabled"], true);
    }

    #[test]
    fn mock_discovery_owner_follows_official_links_and_selects_undergraduate_page() {
        let timeline = "https://astro.washington.edu/timeline-and-requirements";
        let undergraduate = "https://astro.washington.edu/undergraduate-program";
        let graduate = "https://astro.washington.edu/graduate-program";
        let root = "https://astro.washington.edu/";
        let target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "ownerType":"major",
            "ownerKey":"uw-seattle-astronomy",
            "planId":"uw-seattle-astronomy",
            "pathwayId":null,
            "campusId":"uw-seattle",
            "title":"Astronomy",
            "label":"Astronomy",
            "keywordTokens":["astronomy"],
            "pathwayCount":0,
            "officialLinks":[{"label":"Timeline and Requirements", "url":timeline}],
            "existingPrimary":{"label":"Timeline and Requirements", "url":timeline},
            "existingPrimaryUrl":timeline,
            "reevaluationSignals":[
                {"code":"safe-intentional-empty-state"},
                {"code":"primary-url-looks-graduate-or-timeline"}
            ],
            "reevaluationContext":{
                "runtimeGrcCourseCount":0,
                "bestTrackId":null,
                "trackRecommendationId":null,
                "noPublicClassificationCount":0,
                "parsedUwCourseCodeCount":6,
                "qualityWarningCodes":[],
                "hasStrongRequirementCue":false
            },
            "parsedBlock":{
                "ok":true,
                "extractedTitle":"Timeline and Requirements | Department of Astronomy | University of Washington",
                "extractedHeadings":["Timeline & Requirements", "Overview", "Graduate Program"],
                "parsedUwCourseCodes":["PHYS 121", "PHYS 122", "MATH 124"],
                "qualitySignals":[]
            }
        });
        let pages = HashMap::from([
            (
                timeline.to_string(),
                serde_json::json!({
                    "url":timeline, "ok":true, "status":200, "finalUrl":timeline,
                    "contentType":"text/html",
                    "title":"Timeline and Requirements | Department of Astronomy | University of Washington",
                    "headings":["Timeline & Requirements", "Overview", "Graduate Program"],
                    "anchors":[
                        {"url":undergraduate, "text":"Undergraduate Program"},
                        {"url":graduate, "text":"Graduate Program"}
                    ],
                    "error":null
                }),
            ),
            (
                root.to_string(),
                serde_json::json!({
                    "url":root, "ok":true, "status":200, "finalUrl":root,
                    "contentType":"text/html",
                    "title":"Department of Astronomy | University of Washington",
                    "headings":["Department of Astronomy", "Undergraduate Program", "Graduate Program"],
                    "anchors":[
                        {"url":undergraduate, "text":"Undergraduate Program"},
                        {"url":graduate, "text":"Graduate Program"}
                    ],
                    "error":null
                }),
            ),
            (
                undergraduate.to_string(),
                serde_json::json!({
                    "url":undergraduate, "ok":true, "status":200, "finalUrl":undergraduate,
                    "contentType":"text/html",
                    "title":"Undergraduate Program | Department of Astronomy | University of Washington",
                    "headings":["Undergraduate Program", "Major Admissions Requirements", "Degree Requirements"],
                    "anchors":[], "error":null
                }),
            ),
            (
                graduate.to_string(),
                serde_json::json!({
                    "url":graduate, "ok":true, "status":200, "finalUrl":graduate,
                    "contentType":"text/html",
                    "title":"Graduate Program | Department of Astronomy | University of Washington",
                    "headings":["Graduate Program", "Timeline & Requirements", "PhD Requirements"],
                    "anchors":[], "error":null
                }),
            ),
        ]);
        let result = analyze_mock_discovery_owner(&target, &pages);
        assert_eq!(result["suggestedAction"], "replace-existing-primary");
        assert_eq!(result["suggestedPrimary"]["url"], undergraduate);
        assert_eq!(result["suggestedPrimary"]["sourcePageUrl"], timeline);
        assert_eq!(result["suggestedPrimary"]["score"], 108);
        assert_eq!(result["targetedOfficialFollowCount"], 1);
        assert_eq!(result["sourcePages"].as_array().unwrap().len(), 3);
        assert_eq!(
            result["topCandidates"]
                .as_array()
                .unwrap()
                .iter()
                .map(|candidate| candidate["url"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [undergraduate, timeline]
        );
        assert!(
            result["suggestedPrimary"]["sourceKinds"]
                .as_array()
                .unwrap()
                .iter()
                .any(|kind| kind == "discovered-anchor")
        );
        assert!(
            result["sourcePages"]
                .as_array()
                .unwrap()
                .iter()
                .any(|page| {
                    page["url"] == undergraduate && page["sourceKind"] == "targeted-official-follow"
                })
        );
    }

    #[test]
    fn mock_biochemistry_discovery_respects_route_and_current_sibling_documents() {
        let ba_pdf = "https://chem.washington.edu/sites/chem/files/documents/undergrad/babioccheck2017_001.pdf";
        let bs_pdf =
            "https://chem.washington.edu/sites/chem/files/documents/undergrad/biochem2018.pdf";
        let ba_page = "https://chem.washington.edu/ba-biochemistry";
        let bs_page = "https://chem.washington.edu/bs-biochemistry";
        let pages = HashMap::from([
            (
                ba_pdf.to_string(),
                serde_json::json!({
                    "url":ba_pdf, "ok":true, "status":200, "finalUrl":ba_pdf,
                    "contentType":"application/pdf", "title":null, "headings":[], "anchors":[], "error":null
                }),
            ),
            (
                bs_pdf.to_string(),
                serde_json::json!({
                    "url":bs_pdf, "ok":true, "status":200, "finalUrl":bs_pdf,
                    "contentType":"application/pdf", "title":null, "headings":[], "anchors":[], "error":null
                }),
            ),
            (
                ba_page.to_string(),
                serde_json::json!({
                    "url":ba_page, "ok":true, "status":200, "finalUrl":ba_page,
                    "contentType":"text/html",
                    "title":"BA in Biochemistry | Department of Chemistry | University of Washington",
                    "headings":["BA in Biochemistry", "Degree Requirements", "Admissions"],
                    "anchors":[
                        {"url":ba_pdf, "text":"BA Biochemistry Checklist (PDF)"},
                        {"url":bs_page, "text":"BS in Biochemistry"}
                    ], "error":null
                }),
            ),
            (
                bs_page.to_string(),
                serde_json::json!({
                    "url":bs_page, "ok":true, "status":200, "finalUrl":bs_page,
                    "contentType":"text/html",
                    "title":"BS in Biochemistry | Department of Chemistry | University of Washington",
                    "headings":["BS in Biochemistry", "Degree Requirements", "Admissions"],
                    "anchors":[
                        {"url":bs_pdf, "text":"BS Biochemistry Checklist (PDF)"},
                        {"url":ba_page, "text":"BA in Biochemistry"}
                    ], "error":null
                }),
            ),
        ]);
        let track = "grc-associate-stem-chemistry-associate-in-science-transfer-track-1-chemistry";
        for (route_id, route_label, expected_url, expected_score) in [
            ("bs-route", "B.S. route", bs_page, 94),
            ("ba-route", "B.A. route", ba_page, 98),
        ] {
            let target = serde_json::json!({
                "analysisMode":"weak-existing-primary",
                "ownerType":"pathway",
                "ownerKey":format!("uw-seattle-biochemistry:pathway:{route_id}"),
                "planId":"uw-seattle-biochemistry",
                "pathwayId":route_id,
                "campusId":"uw-seattle",
                "title":format!("Biochemistry - {route_label}"),
                "label":route_label,
                "keywordTokens":["biochemistry"],
                "pathwayCount":0,
                "officialLinks":[
                    {"label":"BA Biochemistry Checklist (PDF)", "url":ba_pdf},
                    {"label":"UW BA in Biochemistry requirements", "url":ba_page}
                ],
                "existingPrimary":{"label":"BA Biochemistry Checklist (PDF)", "url":ba_pdf},
                "existingPrimaryUrl":ba_pdf,
                "reevaluationSignals":[{"code":"primary-source-appears-year-specific"}],
                "reevaluationContext":{
                    "runtimeGrcCourseCount":10,
                    "bestTrackId":track,
                    "trackRecommendationId":track,
                    "noPublicClassificationCount":0,
                    "parsedUwCourseCodeCount":12,
                    "qualityWarningCodes":[],
                    "hasStrongRequirementCue":true,
                    "currentSourceYears":[2017],
                    "currentSourceLatestYear":2017,
                    "yearSpecificRequirementSource":true
                },
                "parsedBlock":{
                    "ok":true,
                    "extractedTitle":null,
                    "extractedHeadings":[],
                    "parsedUwCourseCodes":["CHEM 237", "CHEM 242", "MATH 124", "PHYS 114"],
                    "qualitySignals":[]
                }
            });
            let result = analyze_mock_discovery_owner(&target, &pages);
            assert_eq!(
                result["suggestedAction"], "replace-existing-primary",
                "{route_id}"
            );
            assert_eq!(
                result["suggestedPrimary"]["url"], expected_url,
                "{route_id}"
            );
            assert_eq!(
                result["suggestedPrimary"]["score"], expected_score,
                "{route_id}"
            );
            if route_id == "bs-route" {
                let current_pdf = result["topCandidates"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|candidate| candidate["url"] == ba_pdf)
                    .unwrap();
                let newer_pdf = result["topCandidates"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|candidate| candidate["url"] == bs_pdf)
                    .unwrap();
                assert!(
                    newer_pdf["score"].as_i64().unwrap() > current_pdf["score"].as_i64().unwrap()
                );
                assert!(
                    result["sourcePages"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|page| {
                            page["url"] == bs_pdf
                                && page["sourceKind"] == "targeted-linked-document-follow"
                        })
                );
            } else {
                assert_ne!(result["suggestedPrimary"]["url"], bs_pdf);
            }
        }
    }

    #[test]
    fn retained_candidates_apply_primary_safety_and_category_fallback_order() {
        let candidates = vec![
            serde_json::json!({"url":"https://astro.example/p1", "score":100, "sourceRoleStatus":"primary", "canCreateSchedulableRows":true, "canBePrimary":true}),
            serde_json::json!({"url":"https://astro.example/skip", "score":99, "sourceRoleStatus":"primary", "canCreateSchedulableRows":true, "canBePrimary":true, "linkText":"Skip to content"}),
            serde_json::json!({"url":"https://astro.example/unverified", "score":98, "sourceRoleStatus":"primary", "canCreateSchedulableRows":true, "canBePrimary":true, "requiresVerification":true, "verified":false}),
            serde_json::json!({"url":"https://astro.example/support", "score":90, "sourceRoleStatus":"support", "supportOnly":true}),
            serde_json::json!({"url":"https://astro.example/non-schedulable", "score":80, "sourceRoleStatus":"non-schedulable"}),
        ];
        let retained = build_retained_discovery_candidates(&candidates);
        assert_eq!(
            retained
                .iter()
                .map(|candidate| candidate["url"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "https://astro.example/p1",
                "https://astro.example/support",
                "https://astro.example/non-schedulable"
            ]
        );

        let fallback = vec![
            serde_json::json!({"url":"https://astro.example/fallback-skip", "score":2, "linkText":"Skip to content"}),
            serde_json::json!({"url":"https://astro.example/fallback-two", "score":1}),
        ];
        let fallback_retained = build_retained_discovery_candidates(&fallback);
        assert_eq!(fallback_retained.len(), 2);
        assert_eq!(
            fallback_retained[0]["url"],
            "https://astro.example/fallback-skip"
        );
    }

    #[test]
    fn same_department_url_uses_host_then_base_domain_and_path_segments() {
        assert!(is_same_department_url(
            "https://Chem.Example.edu/biology/requirements",
            "https://chem.example.edu/other/path"
        ));
        assert!(is_same_department_url(
            "https://www.example.edu/academics/biology",
            "https://biology.example.edu/programs/biology/"
        ));
        assert!(!is_same_department_url(
            "https://www.example.edu/academics/biology",
            "https://chemistry.example.edu/programs/chemistry"
        ));
        assert!(!is_same_department_url(
            "https://biology.example.edu/programs/biology",
            "https://biology.other.edu/programs/biology"
        ));
        assert!(!is_same_department_url(
            "https://example.edu/academics/",
            "https://sub.example.edu/degrees/"
        ));
        assert!(!is_same_department_url(
            "/biology",
            "https://example.edu/biology"
        ));
        assert!(!is_same_department_url("", "https://example.edu/biology"));
    }

    #[test]
    fn tacoma_set_major_override_requires_matching_campus_url_cue_and_identity() {
        let target = serde_json::json!({"campusId":"uw-tacoma", "title":"Biology"});
        let candidate = serde_json::json!({
            "url":"https://www.tacoma.uw.edu/set/programs/undergrad/biology",
            "label":"Biology program",
            "pageHeadings":["Degree Requirements"]
        });
        assert!(is_uw_tacoma_set_program_requirement_candidate(
            &target,
            &candidate,
            "Biology degree requirements"
        ));
        assert!(is_uw_tacoma_set_program_requirement_candidate(
            &target,
            &candidate,
            "Courses and curriculum details"
        ));
        assert!(!is_uw_tacoma_set_program_requirement_candidate(
            &target,
            &candidate,
            "Faculty and research overview"
        ));
        assert!(!is_uw_tacoma_set_program_requirement_candidate(
            &serde_json::json!({"campusId":"uw-seattle", "title":"Biology"}),
            &candidate,
            "Biology degree requirements"
        ));
        assert!(!is_uw_tacoma_set_program_requirement_candidate(
            &serde_json::json!({"campusId":"uw-tacoma", "title":"Chemistry"}),
            &candidate,
            "Biology degree requirements"
        ));
        assert!(!is_uw_tacoma_set_program_requirement_candidate(
            &target,
            &serde_json::json!({"url":"https://www.tacoma.uw.edu/set/programs/graduate/biology", "label":"Biology"}),
            "Biology degree requirements"
        ));
    }

    #[test]
    fn graduate_veto_localizes_only_credential_anchors_not_program_anchors() {
        let target = serde_json::json!({
            "ownerType":"major",
            "title":"Astronomy",
            "label":"Astronomy",
            "keywordTokens":["astronomy"]
        });
        let program_anchor = serde_json::json!({
            "url":"https://www.washington.edu/students/gencat/program/A/Astronomy.html#program-UG-ASTR",
            "label":"Astronomy Program",
            "pageTitle":"Astronomy Program",
            "pageHeadings":["Graduate Program"]
        });
        assert_eq!(
            build_discovery_candidate_veto(&target, &program_anchor).unwrap()["reasons"][0],
            "graduate-only source does not match undergraduate owner"
        );
        let program_score = score_discovery_candidate(&target, &program_anchor);
        assert_eq!(program_score["score"], -100.0);
        assert_eq!(
            program_score["reasons"],
            serde_json::json!(["graduate-only source does not match undergraduate owner"])
        );
        let credential_anchor = serde_json::json!({
            "url":"https://www.washington.edu/students/gencat/program/A/Astronomy.html#credential-UG-ASTR",
            "label":"Astronomy Program",
            "pageTitle":"Astronomy Program",
            "pageHeadings":["Graduate Program"]
        });
        assert!(build_discovery_candidate_veto(&target, &credential_anchor).is_none());
        let credential_score = score_discovery_candidate(&target, &credential_anchor);
        assert_eq!(credential_score["score"], 91.0);
        assert_eq!(credential_score["confidence"], "high");
        assert_eq!(
            credential_score["reasons"],
            serde_json::json!([
                "explicitly names the selected major",
                "matches major keyword \"astronomy\"",
                "official catalog URL includes a major-specific anchor",
                "official source path matches the selected major",
                "official UW General Catalog program page",
                "stays on an official UW domain"
            ])
        );
    }

    #[test]
    fn candidate_vetoes_preserve_cjs_priority_reasons_and_owner_exceptions() {
        let undergraduate_major = serde_json::json!({
            "ownerType":"major",
            "ownerKey":"uw-seattle-astronomy",
            "planId":"uw-seattle-astronomy",
            "title":"Astronomy",
            "label":"Astronomy"
        });
        let cases = [
            (
                serde_json::json!({"url":"https://example.test/SAML/Login"}),
                "authentication URL is not a primary degree-requirements source",
            ),
            (
                serde_json::json!({"url":"https://example.test/graduate/astronomy", "pageTitle":"Graduate Program"}),
                "graduate-only source does not match undergraduate owner",
            ),
            (
                serde_json::json!({"url":"https://www.washington.edu/students/gencat/program/S/Biology.html#credential-UG-MINOR", "label":"Minor in Biology"}),
                "minor catalog credential does not cover the major-level owner",
            ),
            (
                serde_json::json!({"url":"https://example.test/minors/biology"}),
                "minor page does not cover the major-level owner",
            ),
            (
                serde_json::json!({"url":"https://example.test/astronomy/honors", "label":"Honors Program"}),
                "honors-only page does not cover the non-honors owner",
            ),
        ];
        for (candidate, reason) in cases {
            let veto = build_discovery_candidate_veto(&undergraduate_major, &candidate).unwrap();
            assert_eq!(
                veto,
                serde_json::json!({
                    "score":-100,
                    "confidence":"low",
                    "sourceRole":"ignored",
                    "sourceRoleStatus":"ignored",
                    "parserType":"generic-html",
                    "canCreateSchedulableRows":false,
                    "reasons":[reason]
                })
            );
        }

        assert!(
            build_discovery_candidate_veto(
                &undergraduate_major,
                &serde_json::json!({"url":"https://example.test/contact?from=advising"})
            )
            .is_some()
        );
        assert!(
            build_discovery_candidate_veto(
                &undergraduate_major,
                &serde_json::json!({"url":"https://example.test/contact-us"})
            )
            .is_none()
        );
        assert!(build_discovery_candidate_veto(
            &serde_json::json!({"ownerType":"major", "title":"Honors Astronomy"}),
            &serde_json::json!({"url":"https://example.test/astronomy/honors", "label":"Honors Program"})
        )
        .is_none());
        assert!(build_discovery_candidate_veto(
            &undergraduate_major,
            &serde_json::json!({"url":"https://example.test/graduate/astronomy", "contentSnippets":["Undergraduate degree requirements"]})
        )
        .is_none());
    }

    #[test]
    fn discovery_text_cue_score_matches_cjs_weights_and_reason_order() {
        let positive_text = "degree requirements; major requirements; graduation requirements; program requirements; student requirements; required courses; course overview; major admissions requirements; undergraduate program; undergraduate major admission; curriculum; requirement sheet; program of study; Bachelor of Science; /undergraduate/requirements/degree.pdf";
        let positive = score_discovery_text_cues(positive_text);
        assert_eq!(positive.score, 262, "{positive:?}");
        assert_eq!(
            positive.reasons,
            [
                "explicit degree-requirements wording",
                "explicit major-requirements wording",
                "graduation requirements wording",
                "program-requirements wording",
                "student-requirements wording",
                "required-courses wording",
                "credit-structure wording",
                "major-admissions-requirements wording",
                "undergraduate-program wording",
                "undergraduate-major-admission wording",
                "curriculum wording",
                "requirement-sheet wording",
                "checklist-style wording",
                "specific bachelor route wording",
                "undergraduate path segment",
                "requirements path segment",
                "document degree-sheet candidate",
                "admissions wording",
                "overview wording",
            ]
        );

        let negative_text = "admissions application transfer graduate timeline advising registrar general education overview faculty FAQ capstone project directory.tacoma.uw.edu page not found";
        let negative = score_discovery_text_cues(negative_text);
        assert_eq!(negative.score, -254);
        assert_eq!(
            negative.reasons,
            [
                "admissions wording",
                "transfer-equivalency wording",
                "graduate-program wording",
                "timeline wording",
                "advising wording",
                "generic campus requirements wording",
                "overview wording",
                "non-degree content wording",
                "event or FAQ wording",
                "capstone-only wording",
                "campus directory page is not a degree-requirements source",
                "page-not-found response",
            ]
        );
        let repeated = score_discovery_text_cues("degree requirements; degree requirements");
        assert_eq!(repeated.score, 28);
        assert_eq!(repeated.reasons, ["explicit degree-requirements wording"]);
        assert_eq!(score_discovery_text_cues("").score, 0);
    }

    #[test]
    fn candidate_scoring_text_preserves_cjs_truthiness_and_catalog_scope() {
        let candidate = serde_json::json!({
            "url":"https://example.test/biology",
            "label":null,
            "anchorText":"",
            "linkText":0,
            "pageTitle":"Biology requirements",
            "pageHeadings":["Ignored heading"]
        });
        let local = "https://example.test/biology \nBiology requirements";
        assert_eq!(build_candidate_local_scoring_text(&candidate), local);
        assert_eq!(
            build_candidate_scoring_text(&candidate, Some("combined evidence")),
            "combined evidence"
        );
        assert_eq!(build_candidate_scoring_text(&candidate, Some("")), "");
        assert_eq!(build_candidate_scoring_text(&candidate, None), local);

        let catalog_anchor = serde_json::json!({
            "url":"https://www.washington.edu/students/gencat/program/S/Biology.html",
            "sectionAnchor":"#program-UG-BIO",
            "label":"Biology credential",
            "pageTitle":"Biology requirements",
            "pageHeadings":["Shared catalog heading"]
        });
        assert_eq!(
            build_candidate_scoring_text(&catalog_anchor, Some("combined with unrelated page")),
            "https://www.washington.edu/students/gencat/program/S/Biology.html \nBiology credential \nBiology requirements"
        );
        let explicit_empty_anchor = serde_json::json!({
            "url":"https://example.test/#program-UG-BIO",
            "sectionAnchor":"",
            "label":"Biology"
        });
        assert_eq!(
            build_candidate_scoring_text(&explicit_empty_anchor, Some("combined")),
            "combined"
        );
    }

    #[test]
    fn discovery_slug_and_delimited_matching_preserve_cjs_ascii_and_literal_rules() {
        let value = serde_json::json!("  Molecular & Cell Biology  ");
        assert_eq!(slugify_for_search(Some(&value)), "molecular cell biology");
        let accented = serde_json::json!("École—ABC 123");
        assert_eq!(slugify_for_search(Some(&accented)), "cole abc 123");
        let null_value = serde_json::Value::Null;
        assert_eq!(slugify_for_search(Some(&null_value)), "");
        assert_eq!(slugify_for_search(None), "");
        assert_eq!(
            slugify_for_search(Some(&serde_json::json!("\u{feff}  BA+BS\u{feff}"))),
            "ba bs"
        );

        assert!(matches_space_delimited_slug(
            "biology chemistry",
            "chemistry"
        ));
        assert!(matches_space_delimited_slug("BA+BS requirements", "BA+BS"));
        assert!(!matches_space_delimited_slug(
            "biological chemistry",
            "biology"
        ));
        assert!(!matches_space_delimited_slug(
            "biology  chemistry",
            "biology chemistry"
        ));
        assert!(matches_hyphen_delimited_slug("uw-tacoma-set", "tacoma"));
        assert!(matches_hyphen_delimited_slug("ba+-bs-route", "ba+"));
        assert!(!matches_hyphen_delimited_slug("biology-bs-route", "bio"));
    }

    #[test]
    fn matching_degree_route_requires_target_and_candidate_routes() {
        assert!(has_matching_degree_route(
            "Bachelor of Arts and Bachelor of Science",
            "Bachelor of Science in Biology"
        ));
        assert!(has_matching_degree_route(
            "BA Biology",
            "Bachelor of Arts in Biology"
        ));
        assert!(!has_matching_degree_route("BA Biology", "BS Biology"));
        assert!(!has_matching_degree_route("Biology", "BS Biology"));
        assert!(!has_matching_degree_route(
            "BS Biology",
            "Biology requirements"
        ));
    }

    #[test]
    fn candidate_year_info_recursively_flattens_and_uses_ascii_digit_boundaries() {
        let candidate = serde_json::json!({
            "url":"https://example.test/degree2022.pdf/12024",
            "label":"Autumn 2023-24",
            "anchorText":"Updated 2019 and 2024X, but not 20240",
            "pageTitle":"2018",
            "pageHeadings":[["2017"], null, {"year":2025}, "FY 2020"]
        });
        assert_eq!(
            build_candidate_year_info(&candidate),
            serde_json::json!({
                "detectedYears":[2017, 2018, 2019, 2020, 2022, 2023, 2024],
                "latestDetectedYear":2024
            })
        );
        assert_eq!(
            build_candidate_year_info(&serde_json::json!({})),
            serde_json::json!({"detectedYears":[], "latestDetectedYear":null})
        );
    }

    #[test]
    fn source_role_base_scores_and_reasons_match_cjs_rules() {
        let cases = [
            ("official-catalog", 32),
            ("primary-degree-requirements", 34),
            ("department-requirements", 22),
            ("pathway-degree-sheet", 28),
            ("approved-course-list", 8),
            ("elective-list", 8),
            ("upper-division-prerequisite-table", 5),
            ("non-schedulable-course-list", 4),
            ("support-source", 6),
            ("admission-prerequisite-source", 6),
            ("admissions-preparation", 4),
            ("sample-schedule", 2),
            ("curriculum-map", 8),
            ("transfer-equivalency", -30),
            ("matched-grc-track", -34),
            ("old-archival", -80),
            ("ignored", -60),
            ("unknown-role", -60),
        ];
        for (role, expected_score) in cases {
            let result = score_discovery_source_role(role);
            assert_eq!(result.score, expected_score, "{role}");
            assert_eq!(result.reasons.len(), 1, "{role}");
            assert_eq!(
                result.reasons[0],
                discovery_source_role_metadata(role)["reason"]
                    .as_str()
                    .unwrap()
            );
        }
    }

    #[test]
    fn scored_candidate_role_fields_match_metadata_status_and_parser_mapping() {
        assert_eq!(
            build_discovery_candidate_role_fields(
                &serde_json::json!({"url":"https://chem.example.test/curriculum/"}),
                "primary-degree-requirements"
            ),
            serde_json::json!({
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "parserType":"html-curriculum-page",
                "canCreateSchedulableRows":true,
                "reasons":["primary degree requirements source role"]
            })
        );
        let support = build_discovery_candidate_role_fields(
            &serde_json::json!({"url":"https://example.test/advising"}),
            "support-source",
        );
        assert_eq!(support["sourceRoleStatus"], "support");
        assert_eq!(support["canCreateSchedulableRows"], false);
        assert_eq!(
            support["reasons"],
            serde_json::json!(["official support source role"])
        );
        let unknown = build_discovery_candidate_role_fields(
            &serde_json::json!({"url":"https://example.test/requirements.pdf"}),
            "unrecognized-role",
        );
        assert_eq!(unknown["sourceRole"], "unrecognized-role");
        assert_eq!(unknown["sourceRoleStatus"], "ignored");
        assert_eq!(unknown["parserType"], "generic-pdf");
        assert_eq!(unknown["canCreateSchedulableRows"], false);
        assert_eq!(
            discovery_source_role_metadata("upper-division-prerequisite-table"),
            serde_json::json!({
                "status":"non-schedulable",
                "canCreateSchedulableRows":false,
                "reason":"upper-division prerequisite table source role"
            })
        );
    }

    #[test]
    fn discovered_source_role_classifier_preserves_cjs_priority() {
        let cases = [
            (serde_json::json!({}), "ignored"),
            (
                serde_json::json!({"url":"https://example.test/SAML/Login"}),
                "ignored",
            ),
            (
                serde_json::json!({"url":"https://www.washington.edu/students/gencat/program/S/Foo-1.html", "label":"Graduate"}),
                "official-catalog",
            ),
            (
                serde_json::json!({"url":"https://www.tacoma.uw.edu/set/programs/undergrad/biology"}),
                "department-requirements",
            ),
            (
                serde_json::json!({"url":"https://www.tacoma.uw.edu/set/programs/undergrad/biology", "label":"Degree Requirements"}),
                "primary-degree-requirements",
            ),
            (
                serde_json::json!({"label":"Archived requirements"}),
                "old-archival",
            ),
            (
                serde_json::json!({"label":"Transfer equivalencies"}),
                "transfer-equivalency",
            ),
            (
                serde_json::json!({"label":"Green River Associate in Science"}),
                "matched-grc-track",
            ),
            (
                serde_json::json!({"label":"Advising resources"}),
                "support-source",
            ),
            (
                serde_json::json!({"label":"Sample schedule"}),
                "sample-schedule",
            ),
            (
                serde_json::json!({"label":"Four-year plan"}),
                "curriculum-map",
            ),
            (
                serde_json::json!({"label":"Chemistry track checklist"}),
                "pathway-degree-sheet",
            ),
            (
                serde_json::json!({"label":"Approved courses"}),
                "approved-course-list",
            ),
            (
                serde_json::json!({"label":"Engineering electives courses"}),
                "elective-list",
            ),
            (
                serde_json::json!({"label":"Upper division prerequisites"}),
                "upper-division-prerequisite-table",
            ),
            (
                serde_json::json!({"label":"Course descriptions"}),
                "non-schedulable-course-list",
            ),
            (
                serde_json::json!({"label":"Admission prerequisites"}),
                "admission-prerequisite-source",
            ),
            (
                serde_json::json!({"label":"Chemistry degree requirements"}),
                "primary-degree-requirements",
            ),
            (
                serde_json::json!({"label":"Frequently asked questions"}),
                "support-source",
            ),
            (
                serde_json::json!({"label":"Application preparation"}),
                "admissions-preparation",
            ),
            (
                serde_json::json!({"label":"Curriculum overview"}),
                "curriculum-map",
            ),
            (
                serde_json::json!({"label":"Undergraduate program"}),
                "department-requirements",
            ),
            (serde_json::json!({"label":"About our building"}), "ignored"),
        ];
        for (candidate, expected) in cases {
            assert_eq!(
                classify_source_discovery_role(&candidate),
                expected,
                "{candidate}"
            );
        }
    }

    #[test]
    fn official_link_role_priority_and_parser_projection_match_cjs_rules() {
        let cases = [
            (
                "Chemistry checklist for pathway track",
                "pathway-degree-sheet",
            ),
            ("Approved courses and elective list", "approved-course-list"),
            (
                "Upper division prerequisites",
                "upper-division-prerequisite-table",
            ),
            ("Admission prerequisites", "admission-prerequisite-source"),
            ("Advising resources", "support-source"),
            ("Chemistry degree requirements", "degree-requirements"),
            ("Equivalency guide", "equivalency"),
            ("Annual schedule", "availability"),
            ("Worksheet", "worksheet"),
            ("Catalog page", "catalog"),
            ("Admissions", "admissions"),
            ("Curriculum", "curriculum"),
            ("Undergraduate program", "overview"),
            ("Miscellaneous", "other"),
        ];
        for (label, expected) in cases {
            assert_eq!(
                official_link_role(&serde_json::json!({"label":label})),
                expected,
                "role for {label}"
            );
        }
        let degree_pdf = serde_json::json!({
            "label":"Degree requirements",
            "url":"https://example.test/requirements.pdf?download=1"
        });
        assert_eq!(
            official_link_parser_type(&degree_pdf, "degree-requirements"),
            "pdf-degree-sheet"
        );
        let worksheet = serde_json::json!({
            "label":"Course checklist",
            "url":"https://example.test/plan.docx"
        });
        assert_eq!(
            official_link_parser_type(&worksheet, "degree-requirements"),
            "pdf-worksheet"
        );
        assert_eq!(
            official_link_parser_type(&degree_pdf, "availability"),
            "annual-schedule-pdf"
        );
        assert_eq!(
            official_link_parser_type(&serde_json::json!({"url":"/relative/path"}), "other"),
            "unknown"
        );
    }

    #[test]
    fn parser_type_projection_matches_role_document_and_curriculum_rules() {
        assert_eq!(
            discovery_parser_type(
                &serde_json::json!({"url":"https://example.test/worksheet.docx?download=1", "label":"Check list"}),
                "primary-degree-requirements"
            ),
            "pdf-worksheet"
        );
        assert_eq!(
            discovery_parser_type(
                &serde_json::json!({"url":"https://example.test/degree.PDF#page=2"}),
                "pathway-degree-sheet"
            ),
            "pdf-degree-sheet"
        );
        assert_eq!(
            discovery_parser_type(
                &serde_json::json!({"url":"https://example.test/chemistry/curriculum/"}),
                "primary-degree-requirements"
            ),
            "html-curriculum-page"
        );
        assert_eq!(
            discovery_parser_type(
                &serde_json::json!({"url":"https://catalog.example.test/chemistry.pdf"}),
                "official-catalog"
            ),
            "catalog-page"
        );
        assert_eq!(
            discovery_parser_type(
                &serde_json::json!({"url":"https://example.test/admissions"}),
                "admission-prerequisite-source"
            ),
            "html-admissions-page"
        );
    }

    #[test]
    fn official_site_root_seed_matches_weak_primary_origin_and_existing_link_rules() {
        let target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "existingPrimaryUrl":"https://chem.washington.edu/requirements/ba?year=2024#degree"
        });
        assert_eq!(
            build_official_site_root_seed_pages(&target),
            [serde_json::json!({
                "url":"https://chem.washington.edu/",
                "sourceKind":"official-site-root"
            })]
        );
        let already_tracked = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "existingPrimaryUrl":"https://chem.washington.edu/requirements",
            "officialLinks":[{"url":"https://chem.washington.edu/"}]
        });
        assert!(build_official_site_root_seed_pages(&already_tracked).is_empty());
        assert!(
            build_official_site_root_seed_pages(&serde_json::json!({
                "analysisMode":"missing-primary",
                "existingPrimaryUrl":"https://chem.washington.edu/requirements"
            }))
            .is_empty()
        );
        assert!(
            build_official_site_root_seed_pages(&serde_json::json!({
                "analysisMode":"weak-existing-primary",
                "existingPrimaryUrl":"relative/path"
            }))
            .is_empty()
        );
    }

    #[test]
    fn deeper_discovery_decision_preserves_cjs_threshold_and_signal_gates() {
        assert!(should_run_deeper_discovery(
            &serde_json::json!({"analysisMode":"missing-primary"}),
            &[]
        ));
        assert!(should_run_deeper_discovery(
            &serde_json::json!({
                "analysisMode":"weak-existing-primary",
                "existingPrimaryUrl":"https://example.test/current"
            }),
            &[]
        ));
        let target = serde_json::json!({
            "analysisMode":"existing-primary",
            "existingPrimaryUrl":"https://example.test/current"
        });
        assert!(should_run_deeper_discovery(&target, &[]));
        let weak_current = [serde_json::json!({
            "url":"https://example.test/current",
            "score":27,
            "confidence":"high"
        })];
        assert!(should_run_deeper_discovery(&target, &weak_current));
        let strong_current = [serde_json::json!({
            "url":"https://example.test/current",
            "score":28,
            "confidence":"high"
        })];
        assert!(!should_run_deeper_discovery(&target, &strong_current));
        let not_high_confidence = [
            serde_json::json!({
                "url":"https://example.test/current",
                "score":30,
                "confidence":"high"
            }),
            serde_json::json!({
                "url":"https://example.test/other",
                "score":31,
                "confidence":"medium"
            }),
        ];
        assert!(should_run_deeper_discovery(&target, &not_high_confidence));
        let signaled_target = serde_json::json!({
            "analysisMode":"existing-primary",
            "existingPrimaryUrl":"https://example.test/current",
            "reevaluationSignals":[{"code":"primary-source-appears-year-specific"}]
        });
        assert!(should_run_deeper_discovery(
            &signaled_target,
            &strong_current
        ));
        assert!(should_run_deeper_discovery(
            &serde_json::json!({
                "analysisMode":"existing-primary",
                "existingPrimaryUrl":"https://example.test/current",
                "reevaluationSignals":"signal"
            }),
            &strong_current
        ));
    }

    #[test]
    fn candidate_merge_preserves_cjs_verification_winner_and_metadata_unions() {
        let existing = serde_json::json!({
            "url": "https://example.test/requirement",
            "score": 80,
            "requiresVerification": true,
            "verified": false,
            "label": "Existing degree page",
            "sourceKinds": ["official-link"],
            "pageHeadings": ["Zeta", "Alpha"],
            "contentSnippets": ["existing excerpt"],
            "detectedYears": [2017],
            "sameMajorIdentityScore": 1,
            "pathwayIdentityScore": 2,
            "discoveryDepth": 2,
            "canCreateSchedulableRows": true,
            "canBePrimary": true,
            "sourceRole": "primary-degree-requirements",
            "sourceRoleStatus": "primary",
            "parserType": "html-degree-page",
            "confidence": "medium",
            "reasons": ["existing reason"]
        });
        let incoming = serde_json::json!({
            "url": "https://example.test/requirement",
            "score": 10,
            "verified": true,
            "label": "",
            "anchorText": "New checklist anchor",
            "sourceKinds": ["discovered-anchor"],
            "pageHeadings": ["Alpha", "Beta"],
            "contentSnippets": ["incoming excerpt"],
            "detectedYears": [2018],
            "sameMajorIdentityScore": 3,
            "pathwayIdentityScore": 1,
            "discoveryDepth": 4,
            "confidence": "high",
            "reasons": ["incoming reason"]
        });
        let merged = merge_scored_discovery_candidates(&existing, &incoming);
        assert_eq!(merged["score"], 10);
        assert_eq!(merged["label"], "Existing degree page");
        assert_eq!(merged["anchorText"], "New checklist anchor");
        assert_eq!(
            merged["sourceKinds"],
            serde_json::json!(["discovered-anchor", "official-link"])
        );
        assert_eq!(
            merged["pageHeadings"],
            serde_json::json!(["Alpha", "Beta", "Zeta"])
        );
        assert_eq!(
            merged["contentSnippets"],
            serde_json::json!(["existing excerpt", "incoming excerpt"])
        );
        assert_eq!(merged["detectedYears"], serde_json::json!([2017, 2018]));
        assert_eq!(merged["latestDetectedYear"], 2018);
        assert_eq!(merged["sameMajorIdentityScore"], 3.0);
        assert_eq!(merged["pathwayIdentityScore"], 2.0);
        assert_eq!(merged["discoveryDepth"], 2.0);
        assert_eq!(merged["requiresVerification"], true);
        assert_eq!(merged["verified"], true);
        assert_eq!(merged["reasons"], serde_json::json!(["incoming reason"]));

        let verified_existing = serde_json::json!({"score": 40, "verified": true});
        let inferred_incoming = serde_json::json!({"score": 80, "requiresVerification": true});
        let merge = merge_scored_discovery_candidates(&verified_existing, &inferred_incoming);
        assert_eq!(merge["score"], 40);
        assert_eq!(merge["verified"], true);

        let lower_score = serde_json::json!({"score": 20, "label": "old"});
        let higher_score = serde_json::json!({"score": 30, "label": "new"});
        let score_winner = merge_scored_discovery_candidates(&lower_score, &higher_score);
        assert_eq!(score_winner["score"], 30);
        assert_eq!(score_winner["label"], "new");
    }

    #[test]
    fn scored_candidate_comparator_matches_cjs_provenance_year_and_url_ties() {
        let mut candidates = vec![
            serde_json::json!({"url":"https://example.test/z","score":64,"sourceKinds":["discovered-anchor"],"latestDetectedYear":2020}),
            serde_json::json!({"url":"https://example.test/b","score":64,"sourceKinds":["official-link"],"latestDetectedYear":2017}),
            serde_json::json!({"url":"https://example.test/a","score":64,"sourceKinds":["official-link"],"latestDetectedYear":2020}),
            serde_json::json!({"url":"https://example.test/c","score":70,"sourceKinds":[],"latestDetectedYear":null}),
        ];
        candidates.sort_by(compare_scored_discovery_candidates);
        assert_eq!(
            candidates
                .iter()
                .map(|candidate| candidate["url"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "https://example.test/c",
                "https://example.test/a",
                "https://example.test/b",
                "https://example.test/z",
            ]
        );
    }

    #[test]
    fn weak_existing_replacement_safety_matches_cjs_authority_and_identity_gates() {
        let candidate = serde_json::json!({
            "ownerType":"pathway",
            "ownerTitle":"Chemistry",
            "url":"https://chem.washington.edu/ba-chemistry",
            "label":"UW BA in Chemistry requirements",
            "pageTitle":"BA Chemistry Degree Requirements",
            "pageHeadings":["Bachelor of Arts in Chemistry", "Degree Requirements"],
            "sourceRole":"primary-degree-requirements",
            "sourceRoleStatus":"primary",
            "canCreateSchedulableRows":true,
            "canBePrimary":true,
            "score":64,
            "confidence":"high",
            "reasons":[
                "explicit degree-requirements wording",
                "explicitly names the selected major",
                "matches major keyword \"chemistry\"",
                "official source path matches the selected major",
                "stays on the current official department host",
                "stays on an official UW domain",
                "specific bachelor route wording"
            ]
        });
        let target = serde_json::json!({"keywordTokens":["chemistry"]});
        let with_override = |key: &str, value: serde_json::Value| {
            let mut variant = candidate.clone();
            variant
                .as_object_mut()
                .expect("fixture candidate is an object")
                .insert(key.to_string(), value);
            variant
        };
        assert!(is_safe_weak_existing_replacement_candidate(
            &candidate, &target
        ));
        assert!(!is_safe_weak_existing_replacement_candidate(
            &with_override("score", serde_json::json!(49)),
            &target
        ));
        assert!(!is_safe_weak_existing_replacement_candidate(
            &with_override("parserType", serde_json::json!("html-overview-page")),
            &target
        ));
        assert!(!is_safe_weak_existing_replacement_candidate(
            &with_override("reasons", serde_json::json!(["graduate-program wording"])),
            &target
        ));
        assert!(!is_safe_weak_existing_replacement_candidate(
            &with_override("label", serde_json::json!("Program: Biology requirements")),
            &target
        ));
        assert!(!is_safe_weak_existing_replacement_candidate(
            &with_override(
                "label",
                serde_json::json!("ACS Certified Chemistry Requirements")
            ),
            &target
        ));
        let heading_authority_candidate = serde_json::json!({
            "ownerTitle":"Africa",
            "url":"https://example.edu/african-studies",
            "label":"African Studies",
            "pageTitle":"African Studies",
            "pageHeadings":["Degree Requirements"],
            "sourceRole":"primary-degree-requirements",
            "sourceRoleStatus":"primary",
            "parserType":"html-degree-page",
            "canCreateSchedulableRows":true,
            "canBePrimary":true,
            "score":60,
            "confidence":"high",
            "reasons":["official source path matches the selected major"]
        });
        assert!(is_safe_weak_existing_replacement_candidate(
            &heading_authority_candidate,
            &serde_json::json!({"keywordTokens":["africa"]})
        ));
    }

    #[test]
    fn missing_primary_decision_filters_ineligible_candidates_and_uses_cjs_threshold() {
        let target = serde_json::json!({
            "ownerType":"major",
            "title":"Astronomy",
            "label":"Astronomy",
            "existingPrimaryUrl":null
        });
        let candidate = serde_json::json!({
            "url":"https://astro.washington.edu/astronomy-degree-requirements",
            "label":"Astronomy degree requirements",
            "sourceRoleStatus":"primary",
            "canCreateSchedulableRows":true,
            "canBePrimary":true,
            "score":20,
            "confidence":"medium"
        });
        let ineligible = serde_json::json!({
            "url":"https://astro.washington.edu/astronomy-course-list",
            "label":"Astronomy course list",
            "sourceRoleStatus":"support",
            "canCreateSchedulableRows":false,
            "canBePrimary":false,
            "score":99,
            "confidence":"high"
        });
        let decision = build_missing_primary_discovery_decision(
            &target,
            &[ineligible.clone(), candidate.clone()],
        )
        .expect("a missing-primary target should have a decision");
        assert_eq!(decision["action"], "add-missing-primary");
        assert_eq!(decision["suggestedPrimary"]["url"], candidate["url"]);
        assert_eq!(decision["currentPrimary"], serde_json::Value::Null);
        assert_eq!(decision["scoreDelta"], serde_json::Value::Null);

        let below_threshold = build_missing_primary_discovery_decision(
            &target,
            &[serde_json::json!({
                "url":"https://astro.washington.edu/astronomy-degree-requirements",
                "label":"Astronomy degree requirements",
                "sourceRoleStatus":"primary",
                "canCreateSchedulableRows":true,
                "canBePrimary":true,
                "score":11,
                "confidence":"low"
            })],
        )
        .expect("a missing-primary target should still have a decision");
        assert_eq!(below_threshold["action"], "no-suggestion");
        assert_eq!(below_threshold["suggestedPrimary"], serde_json::Value::Null);
    }

    #[test]
    fn multi_pathway_single_route_candidate_stays_review_only() {
        let target = serde_json::json!({
            "analysisMode": "weak-existing-primary",
            "ownerType": "major",
            "ownerKey": "uw-seattle-chemistry",
            "planId": "uw-seattle-chemistry",
            "pathwayId": null,
            "campusId": "uw-seattle",
            "title": "Chemistry",
            "label": "Chemistry",
            "existingPrimaryUrl": "https://chem.washington.edu/sites/chem/files/documents/undergrad/acs2018.pdf",
            "pathwayCount": 3,
            "reevaluationSignals": [{"code":"primary-source-appears-year-specific"}],
            "reevaluationContext": {"currentSourceLatestYear": 2018}
        });
        let candidates = vec![
            serde_json::json!({
                "url":"https://chem.washington.edu/ba-chemistry",
                "label":"UW BA in Chemistry requirements",
                "pageTitle":"BA Chemistry Degree Requirements",
                "pageHeadings":["Bachelor of Arts in Chemistry", "Degree Requirements"],
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "supportOnly":false,
                "canBePrimary":true,
                "canCreateSchedulableRows":true,
                "score":64,
                "confidence":"high",
                "latestDetectedYear":null,
                "reasons":[
                    "explicit degree-requirements wording",
                    "explicitly names the selected major",
                    "matches major keyword \"chemistry\"",
                    "official source path matches the selected major",
                    "stays on the current official department host",
                    "stays on an official UW domain",
                    "specific bachelor route wording"
                ]
            }),
            serde_json::json!({
                "url":"https://chem.washington.edu/sites/chem/files/documents/undergrad/acs2018.pdf",
                "label":"BS Chemistry Checklist - ACS Certified (PDF)",
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "supportOnly":false,
                "canBePrimary":true,
                "canCreateSchedulableRows":true,
                "score":28,
                "confidence":"high",
                "latestDetectedYear":2018,
                "reasons":[
                    "already stored as an official source",
                    "checklist-style wording",
                    "explicitly names the selected major",
                    "route-specific page may not cover every pathway in the selected major",
                    "stays on the current official department host"
                ]
            }),
        ];
        let decision = build_multi_pathway_single_route_review_decision(&target, &candidates)
            .expect("the single BA route should be retained for human review");
        assert_eq!(decision["action"], "keep-existing-primary");
        assert_eq!(
            decision["reviewCandidate"]["url"],
            "https://chem.washington.edu/ba-chemistry"
        );
        assert_eq!(
            decision["currentPrimary"]["url"],
            target["existingPrimaryUrl"]
        );
        assert_eq!(decision["scoreDelta"], 36.0);
        let full_decision = build_replacement_decision(&target, &candidates);
        assert_eq!(full_decision["action"], "keep-existing-primary");
        assert_eq!(full_decision["scoreDelta"], 36.0);
        assert_eq!(
            full_decision["reviewCandidate"]["url"],
            "https://chem.washington.edu/ba-chemistry"
        );
        assert_eq!(
            full_decision["currentPrimary"]["url"],
            target["existingPrimaryUrl"]
        );
    }

    #[test]
    fn clearly_wrong_primary_requires_ten_point_delta_or_stays_review_only() {
        let target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "ownerType":"major",
            "title":"Astronomy",
            "label":"Astronomy",
            "keywordTokens":["astronomy"],
            "pathwayCount":0,
            "existingPrimaryUrl":"https://astro.washington.edu/graduate-program",
            "reevaluationSignals":[{"code":"primary-url-looks-graduate-or-timeline"}]
        });
        let current = serde_json::json!({
            "url":"https://astro.washington.edu/graduate-program",
            "label":"Graduate Program",
            "sourceRole":"primary-degree-requirements",
            "sourceRoleStatus":"primary",
            "parserType":"html-overview-page",
            "canCreateSchedulableRows":true,
            "canBePrimary":true,
            "score":41,
            "confidence":"high",
            "reasons":["graduate-program wording"]
        });
        let alternative = serde_json::json!({
            "url":"https://astro.washington.edu/astronomy-degree-requirements",
            "label":"Astronomy degree requirements",
            "pageTitle":"Astronomy Degree Requirements",
            "sourceRole":"primary-degree-requirements",
            "sourceRoleStatus":"primary",
            "parserType":"html-degree-page",
            "canCreateSchedulableRows":true,
            "canBePrimary":true,
            "score":50,
            "confidence":"high",
            "reasons":[
                "explicit degree-requirements wording",
                "explicitly names the selected major",
                "official source path matches the selected major",
                "stays on the current official department host"
            ]
        });
        let near_miss =
            build_replacement_decision(&target, &[alternative.clone(), current.clone()]);
        assert_eq!(near_miss["action"], "keep-existing-primary");
        assert_eq!(near_miss["scoreDelta"], 9.0);
        assert_eq!(
            near_miss["reviewCandidate"]["url"],
            "https://astro.washington.edu/astronomy-degree-requirements"
        );
        let mut threshold_current = current;
        threshold_current["score"] = serde_json::json!(40);
        let threshold = build_replacement_decision(&target, &[alternative, threshold_current]);
        assert_eq!(threshold["action"], "replace-existing-primary");
        assert_eq!(threshold["scoreDelta"], 10.0);
    }

    #[test]
    fn stale_year_replacement_uses_four_point_delta_and_keeps_near_miss_for_review() {
        let target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "ownerType":"major",
            "title":"Astronomy",
            "label":"Astronomy",
            "keywordTokens":["astronomy"],
            "pathwayCount":0,
            "existingPrimaryUrl":"https://astro.washington.edu/old-degree-checklist-2018.pdf",
            "reevaluationSignals":[{"code":"primary-source-appears-year-specific"}],
            "reevaluationContext":{"currentSourceLatestYear":2018}
        });
        let current = serde_json::json!({
            "url":"https://astro.washington.edu/old-degree-checklist-2018.pdf",
            "label":"Astronomy checklist PDF",
            "sourceRole":"primary-degree-requirements",
            "sourceRoleStatus":"primary",
            "parserType":"pdf-degree-sheet",
            "canCreateSchedulableRows":true,
            "canBePrimary":true,
            "score":50,
            "confidence":"high",
            "latestDetectedYear":2018,
            "reasons":[
                "already stored as an official source",
                "checklist-style wording",
                "explicitly names the selected major"
            ]
        });
        let alternative = serde_json::json!({
            "url":"https://astro.washington.edu/degree-requirements",
            "label":"Astronomy degree requirements",
            "pageTitle":"Astronomy Degree Requirements",
            "pageHeadings":["Astronomy", "Degree Requirements"],
            "sourceRole":"primary-degree-requirements",
            "sourceRoleStatus":"primary",
            "parserType":"html-degree-page",
            "canCreateSchedulableRows":true,
            "canBePrimary":true,
            "score":54,
            "confidence":"high",
            "latestDetectedYear":2024,
            "reasons":[
                "explicit degree-requirements wording",
                "official source path matches the selected major",
                "stays on the current official department host"
            ]
        });
        let replaced = build_replacement_decision(&target, &[alternative.clone(), current.clone()]);
        assert_eq!(replaced["action"], "replace-existing-primary");
        assert_eq!(replaced["scoreDelta"], 4.0);
        assert_eq!(
            replaced["suggestedPrimary"]["url"],
            "https://astro.washington.edu/degree-requirements"
        );
        let mut near_miss = alternative;
        near_miss["score"] = serde_json::json!(53);
        let review = build_replacement_decision(&target, &[near_miss, current]);
        assert_eq!(review["action"], "keep-existing-primary");
        assert_eq!(review["scoreDelta"], 3.0);
        assert_eq!(
            review["reviewCandidate"]["url"],
            "https://astro.washington.edu/degree-requirements"
        );
    }

    #[test]
    fn stale_biochemistry_pathway_primary_replaces_with_strong_same_route_page() {
        let target = serde_json::json!({
            "analysisMode":"weak-existing-primary",
            "ownerType":"pathway",
            "ownerKey":"uw-seattle-biochemistry:pathway:bs-route",
            "planId":"uw-seattle-biochemistry",
            "pathwayId":"bs-route",
            "campusId":"uw-seattle",
            "title":"Biochemistry - B.S. route",
            "label":"B.S. route",
            "existingPrimaryUrl":"https://chem.washington.edu/sites/chem/files/documents/undergrad/babioccheck2017_001.pdf",
            "pathwayCount":1,
            "reevaluationSignals":[{"code":"primary-source-appears-year-specific"}],
            "reevaluationContext":{"currentSourceLatestYear":2017},
            "keywordTokens":["biochemistry", "route"]
        });
        let candidates = vec![
            serde_json::json!({
                "url":"https://chem.washington.edu/bs-biochemistry",
                "label":"BS in Biochemistry requirements",
                "pageTitle":"BS in Biochemistry | Department of Chemistry | University of Washington",
                "pageHeadings":["BS in Biochemistry", "Degree Requirements", "Admissions"],
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "parserType":"html-degree-page",
                "canCreateSchedulableRows":true,
                "canBePrimary":true,
                "score":94,
                "confidence":"high",
                "latestDetectedYear":null,
                "reasons":[
                    "explicit degree-requirements wording",
                    "explicitly names the selected pathway",
                    "official source path matches the selected pathway",
                    "stays on the current official department host",
                    "stays on an official UW domain",
                    "specific bachelor route wording"
                ]
            }),
            serde_json::json!({
                "url":"https://chem.washington.edu/sites/chem/files/documents/undergrad/babioccheck2017_001.pdf",
                "label":"BA Biochemistry Checklist (PDF)",
                "sourceRole":"primary-degree-requirements",
                "sourceRoleStatus":"primary",
                "parserType":"pdf-degree-sheet",
                "canCreateSchedulableRows":true,
                "canBePrimary":true,
                "score":47,
                "confidence":"high",
                "latestDetectedYear":2017,
                "reasons":[
                    "already stored as an official source",
                    "checklist-style wording",
                    "explicitly names the selected pathway",
                    "stays on the current official department host"
                ]
            }),
        ];
        let decision = build_replacement_decision(&target, &candidates);
        assert_eq!(decision["action"], "replace-existing-primary");
        assert_eq!(
            decision["suggestedPrimary"]["url"],
            "https://chem.washington.edu/bs-biochemistry"
        );
        assert_eq!(
            decision["currentPrimary"]["url"],
            target["existingPrimaryUrl"]
        );
        assert_eq!(decision["scoreDelta"], 47.0);
        assert!(decision.get("reviewCandidate").is_none());
    }

    #[test]
    fn biochemistry_mock_fixture_candidate_order_matches_cjs_scores() {
        let mut candidates = vec![
            serde_json::json!({"url":"https://chem.washington.edu/sites/chem/files/documents/undergrad/babioccheck2017_001.pdf","score":47,"sourceKinds":["discovered-anchor","official-link"],"latestDetectedYear":2017}),
            serde_json::json!({"url":"https://chem.washington.edu/sites/chem/files/documents/undergrad/biochem2018.pdf","score":83,"sourceKinds":["discovered-anchor"],"latestDetectedYear":2018}),
            serde_json::json!({"url":"https://chem.washington.edu/ba-biochemistry","score":66,"sourceKinds":["official-link"],"latestDetectedYear":null}),
            serde_json::json!({"url":"https://chem.washington.edu/bs-biochemistry","score":94,"sourceKinds":["discovered-anchor"],"latestDetectedYear":null}),
        ];
        candidates.sort_by(compare_scored_discovery_candidates);
        assert_eq!(
            candidates
                .iter()
                .map(|candidate| candidate["url"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "https://chem.washington.edu/bs-biochemistry",
                "https://chem.washington.edu/sites/chem/files/documents/undergrad/biochem2018.pdf",
                "https://chem.washington.edu/ba-biochemistry",
                "https://chem.washington.edu/sites/chem/files/documents/undergrad/babioccheck2017_001.pdf",
            ]
        );
    }

    #[test]
    fn graduate_only_candidate_veto_preserves_undergraduate_exception_and_target_scope() {
        let undergraduate_target = serde_json::json!({
            "title": "Astronomy",
            "label": "Astronomy"
        });
        assert!(is_graduate_only_candidate_for_undergraduate_target(
            &undergraduate_target,
            "https://astro.washington.edu/graduate-program Graduate Program PhD Requirements"
        ));
        assert!(!is_graduate_only_candidate_for_undergraduate_target(
            &undergraduate_target,
            "https://astro.washington.edu/graduate-program Graduate Program Undergraduate Program"
        ));
        let graduate_target = serde_json::json!({
            "title": "Graduate Astronomy",
            "label": "Graduate Astronomy"
        });
        assert!(!is_graduate_only_candidate_for_undergraduate_target(
            &graduate_target,
            "https://astro.washington.edu/graduate-program Graduate Program"
        ));
    }

    #[test]
    fn multi_pathway_major_guard_detects_single_bachelor_route_candidates() {
        let target = serde_json::json!({
            "ownerType": "major",
            "pathwayCount": 3
        });
        let ba_candidate = serde_json::json!({
            "url": "https://chem.washington.edu/ba-chemistry",
            "label": "UW BA in Chemistry requirements",
            "pageTitle": "BA Chemistry Degree Requirements"
        });
        assert!(is_single_degree_route_candidate_for_multi_pathway_major(
            &target,
            &ba_candidate,
            "https://chem.washington.edu/ba-chemistry UW BA in Chemistry requirements BA Chemistry Degree Requirements"
        ));

        let two_route_candidate = serde_json::json!({
            "label": "BA and BS Chemistry Requirements",
            "pageTitle": "BA / BS Degree Requirements"
        });
        assert!(!is_single_degree_route_candidate_for_multi_pathway_major(
            &target,
            &two_route_candidate,
            "BA and BS Chemistry Requirements BA / BS Degree Requirements"
        ));
        let single_pathway_target = serde_json::json!({
            "ownerType": "major",
            "pathwayCount": 0
        });
        assert!(!is_single_degree_route_candidate_for_multi_pathway_major(
            &single_pathway_target,
            &ba_candidate,
            "BA Chemistry"
        ));
    }
}
