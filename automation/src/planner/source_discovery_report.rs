use chrono::{SecondsFormat, Utc};
use serde_json::{Value, json};
use std::cmp::Ordering;
use std::collections::HashSet;

/// Builds the aggregated discovery report while preserving CJS merge and count semantics.
pub fn build_discovery_report(
    owners: &[Value],
    weak_existing_owners: &[Value],
    options: &Value,
) -> Value {
    let generated_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    build_discovery_report_at(owners, weak_existing_owners, options, &generated_at)
}

/// Deterministic timestamp-injected variant for parity tests and reproducible report construction.
pub fn build_discovery_report_at(
    owners: &[Value],
    weak_existing_owners: &[Value],
    options: &Value,
    generated_at: &str,
) -> Value {
    let requested_ids = options
        .get("targetPlanIds")
        .filter(|value| !value.is_null())
        .cloned()
        .unwrap_or_else(|| {
            options
                .get("targetPlanId")
                .filter(|value| is_truthy(value))
                .map(|value| json!([value]))
                .unwrap_or_else(|| json!([]))
        });
    let target_plan_ids = unique_sorted_ids(&requested_ids);
    let target_plan_id_set = (!target_plan_ids.is_empty()).then(|| {
        target_plan_ids
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect::<HashSet<_>>()
    });
    let merged_owners = merge_discovery_owners(
        value_array(options.get("previousOwners")),
        owners,
        target_plan_id_set.as_ref(),
    );
    let merged_weak_existing_owners = merge_discovery_owners(
        value_array(options.get("previousWeakExistingOwners")),
        weak_existing_owners,
        target_plan_id_set.as_ref(),
    );
    let scoped_owners = scoped_count(&merged_owners, target_plan_id_set.as_ref());
    let scoped_weak_existing_owners =
        scoped_count(&merged_weak_existing_owners, target_plan_id_set.as_ref());

    let missing_primary_owner_count = merged_owners
        .iter()
        .filter(|owner| !is_truthy(owner.get("existingPrimaryUrl").unwrap_or(&Value::Null)))
        .count();
    let high_confidence_suggestion_count = merged_owners
        .iter()
        .filter(|owner| owner.pointer("/suggestedPrimary/confidence") == Some(&json!("high")))
        .count();
    let medium_confidence_suggestion_count = merged_owners
        .iter()
        .filter(|owner| owner.pointer("/suggestedPrimary/confidence") == Some(&json!("medium")))
        .count();
    let no_suggestion_count = merged_owners
        .iter()
        .filter(|owner| !is_truthy(owner.get("suggestedPrimary").unwrap_or(&Value::Null)))
        .count();
    let high_confidence_replacement_count = merged_weak_existing_owners
        .iter()
        .filter(|owner| owner.get("suggestedAction") == Some(&json!("replace-existing-primary")))
        .count();
    let review_replacement_count = merged_weak_existing_owners
        .iter()
        .filter(|owner| {
            is_truthy(owner.get("reviewCandidate").unwrap_or(&Value::Null))
                && owner.get("suggestedAction") != Some(&json!("replace-existing-primary"))
        })
        .count();
    let keep_existing_primary_count = merged_weak_existing_owners
        .iter()
        .filter(|owner| owner.get("suggestedAction") == Some(&json!("keep-existing-primary")))
        .count();
    let target_plan_id = (target_plan_ids.len() == 1)
        .then(|| target_plan_ids[0].clone())
        .unwrap_or(Value::Null);

    json!({
        "generatedAt": generated_at,
        "ownerCount": merged_owners.len(),
        "missingPrimaryOwnerCount": missing_primary_owner_count,
        "highConfidenceSuggestionCount": high_confidence_suggestion_count,
        "mediumConfidenceSuggestionCount": medium_confidence_suggestion_count,
        "noSuggestionCount": no_suggestion_count,
        "weakExistingOwnerCount": merged_weak_existing_owners.len(),
        "highConfidenceReplacementCount": high_confidence_replacement_count,
        "reviewReplacementCount": review_replacement_count,
        "keepExistingPrimaryCount": keep_existing_primary_count,
        "targetPlanId": target_plan_id,
        "targetPlanIds": target_plan_ids,
        "targetOwnerCount": scoped_owners,
        "targetWeakExistingOwnerCount": scoped_weak_existing_owners,
        "owners": merged_owners,
        "weakExistingOwners": merged_weak_existing_owners,
    })
}

fn unique_sorted_ids(value: &Value) -> Vec<Value> {
    let values = match value {
        Value::Array(values) => values.as_slice(),
        Value::Null => &[],
        other => std::slice::from_ref(other),
    };
    let mut seen = HashSet::<String>::new();
    let mut unique = values
        .iter()
        .filter(|value| is_truthy(value))
        .filter_map(|value| {
            let key = super::publish_readiness::js_string(value);
            seen.insert(key).then(|| value.clone())
        })
        .collect::<Vec<_>>();
    unique.sort_by(|left, right| {
        cjs_locale_compare(
            &super::publish_readiness::js_string(left),
            &super::publish_readiness::js_string(right),
        )
    });
    unique
}

fn merge_discovery_owners(
    previous_owners: &[Value],
    next_owners: &[Value],
    target_plan_ids: Option<&HashSet<String>>,
) -> Vec<Value> {
    let mut merged = if let Some(target_ids) = target_plan_ids {
        previous_owners
            .iter()
            .filter(|owner| {
                !owner
                    .get("planId")
                    .and_then(Value::as_str)
                    .is_some_and(|plan_id| target_ids.contains(plan_id))
            })
            .cloned()
            .chain(next_owners.iter().cloned())
            .collect::<Vec<_>>()
    } else {
        next_owners.to_vec()
    };
    merged.sort_by(|left, right| {
        let title_order = cjs_locale_compare(
            &super::publish_readiness::js_string_nullish(left.get("title")),
            &super::publish_readiness::js_string_nullish(right.get("title")),
        );
        if title_order != Ordering::Equal {
            return title_order;
        }
        cjs_locale_compare(
            &super::publish_readiness::js_string_or(left.get("ownerKey"), ""),
            &super::publish_readiness::js_string_or(right.get("ownerKey"), ""),
        )
    });
    merged
}

fn scoped_count(owners: &[Value], target_plan_ids: Option<&HashSet<String>>) -> usize {
    match target_plan_ids {
        None => owners.len(),
        Some(target_ids) => owners
            .iter()
            .filter(|owner| {
                owner
                    .get("planId")
                    .and_then(Value::as_str)
                    .is_some_and(|plan_id| target_ids.contains(plan_id))
            })
            .count(),
    }
}

fn value_array(value: Option<&Value>) -> &[Value] {
    value
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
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

/// Renders the CJS discovery Markdown report without writing any files.
pub fn render_discovery_markdown(report: &Value) -> String {
    let mut lines = vec![
        "# Transfer Planner Primary Source Discovery".to_string(),
        String::new(),
        format!("Generated: {}", js_interpolation(report.get("generatedAt"))),
        String::new(),
        format!(
            "- Owners analyzed: {}",
            js_interpolation(report.get("ownerCount"))
        ),
        format!(
            "- Missing-primary owners analyzed: {}",
            js_interpolation(report.get("missingPrimaryOwnerCount"))
        ),
        format!(
            "- High-confidence suggestions: {}",
            js_interpolation(report.get("highConfidenceSuggestionCount"))
        ),
        format!(
            "- Medium-confidence suggestions: {}",
            js_interpolation(report.get("mediumConfidenceSuggestionCount"))
        ),
        format!(
            "- No usable suggestion yet: {}",
            js_interpolation(report.get("noSuggestionCount"))
        ),
        format!(
            "- Weak existing primaries re-evaluated: {}",
            js_nullish_or(report.get("weakExistingOwnerCount"), "0")
        ),
        format!(
            "- High-confidence replacements: {}",
            js_nullish_or(report.get("highConfidenceReplacementCount"), "0")
        ),
        format!(
            "- Replacement review candidates: {}",
            js_nullish_or(report.get("reviewReplacementCount"), "0")
        ),
        format!(
            "- Existing primaries kept after re-evaluation: {}",
            js_nullish_or(report.get("keepExistingPrimaryCount"), "0")
        ),
        String::new(),
    ];
    let owners = value_array(report.get("owners"));
    for campus_id in ["uw-seattle", "uw-bothell", "uw-tacoma"] {
        let campus_owners = owners
            .iter()
            .filter(|owner| owner.get("campusId").and_then(Value::as_str) == Some(campus_id))
            .take(80);
        let campus_owners = campus_owners.collect::<Vec<_>>();
        if campus_owners.is_empty() {
            continue;
        }
        lines.push(format!("## {campus_id}"));
        lines.push(String::new());
        for owner in campus_owners {
            let suggestion = owner.get("suggestedPrimary");
            lines.push(format!("### {}", js_interpolation(owner.get("title"))));
            lines.push(String::new());
            if suggestion.is_some_and(is_truthy) {
                let suggestion = suggestion.unwrap();
                lines.push(format!(
                    "- Suggested primary source: {}",
                    js_interpolation(suggestion.get("url"))
                ));
                lines.push(format!(
                    "- Confidence: {}",
                    js_interpolation(suggestion.get("confidence"))
                ));
                lines.push(format!(
                    "- Score: {}",
                    js_interpolation(suggestion.get("score"))
                ));
                if is_truthy(suggestion.get("latestDetectedYear").unwrap_or(&Value::Null)) {
                    lines.push(format!(
                        "- Detected year signal: {}",
                        js_interpolation(suggestion.get("latestDetectedYear"))
                    ));
                }
                lines.push(format!("- Why: {}", js_join(suggestion.get("reasons"))));
            } else {
                lines.push("- Suggested primary source: none above threshold yet".to_string());
            }
            lines.push(format!(
                "- Official links scanned: {}",
                js_array_length(owner.get("officialLinks"))
            ));
            lines.push(format!(
                "- Candidate URLs inspected: {}",
                js_interpolation(owner.get("candidateCount"))
            ));
            lines.push(String::new());
            for candidate in value_array(owner.get("topCandidates")).iter().take(3) {
                lines.push(format!("  - {}", js_interpolation(candidate.get("url"))));
                lines.push(format!(
                    "    - source role: {}",
                    js_nullish_or(candidate.get("sourceRole"), "ignored")
                ));
                lines.push(format!(
                    "    - support-only: {}",
                    if is_truthy(candidate.get("supportOnly").unwrap_or(&Value::Null)) {
                        "yes"
                    } else {
                        "no"
                    }
                ));
                if is_truthy(candidate.get("discoveredFromUrl").unwrap_or(&Value::Null)) {
                    lines.push(format!(
                        "    - discovered from: {}",
                        js_interpolation(candidate.get("discoveredFromUrl"))
                    ));
                }
                if is_truthy(candidate.get("sectionAnchor").unwrap_or(&Value::Null)) {
                    lines.push(format!(
                        "    - section anchor: {}",
                        js_interpolation(candidate.get("sectionAnchor"))
                    ));
                }
                lines.push(format!(
                    "    - discovery depth: {}",
                    js_nullish_or(candidate.get("discoveryDepth"), "0")
                ));
                lines.push(format!(
                    "    - confidence: {}",
                    js_interpolation(candidate.get("confidence"))
                ));
                lines.push(format!(
                    "    - score: {}",
                    js_interpolation(candidate.get("score"))
                ));
                if is_truthy(candidate.get("latestDetectedYear").unwrap_or(&Value::Null)) {
                    lines.push(format!(
                        "    - detected year: {}",
                        js_interpolation(candidate.get("latestDetectedYear"))
                    ));
                }
                lines.push(format!(
                    "    - reasons: {}",
                    js_join(candidate.get("reasons"))
                ));
            }
            lines.push(String::new());
            let audit_lines = value_array(owner.get("sourceDiscoveryAuditLines"));
            for audit_line in audit_lines {
                lines.push(format!("  - {}", js_interpolation(Some(audit_line))));
            }
            if !audit_lines.is_empty() {
                lines.push(String::new());
            }
            let support_candidates = value_array(owner.get("supportCandidates"));
            if !support_candidates.is_empty() {
                lines.push("  - Supplemental support candidates:".to_string());
                for candidate in support_candidates.iter().take(5) {
                    lines.push(format!("    - {}", js_interpolation(candidate.get("url"))));
                    lines.push(format!(
                        "      - source role: {}",
                        js_nullish_or(candidate.get("sourceRole"), "ignored")
                    ));
                    let link_text = candidate
                        .get("linkText")
                        .filter(|value| !value.is_null())
                        .or_else(|| candidate.get("anchorText").filter(|value| !value.is_null()))
                        .or_else(|| candidate.get("label").filter(|value| !value.is_null()));
                    lines.push(format!(
                        "      - link text: {}",
                        link_text
                            .map(|value| js_interpolation(Some(value)))
                            .unwrap_or_else(|| "n/a".to_string())
                    ));
                    lines.push(format!(
                        "      - discovered from: {}",
                        js_nullish_or(candidate.get("discoveredFromUrl"), "n/a")
                    ));
                    lines.push(format!(
                        "      - score: {}",
                        js_interpolation(candidate.get("score"))
                    ));
                }
                lines.push(String::new());
            }
        }
    }

    let weak_owners = value_array(report.get("weakExistingOwners"));
    if !weak_owners.is_empty() {
        lines.push("## Weak Existing Primaries".to_string());
        lines.push(String::new());
        for owner in weak_owners {
            lines.push(format!("### {}", js_interpolation(owner.get("title"))));
            lines.push(String::new());
            lines.push(format!(
                "- Current primary: {}",
                js_interpolation(owner.get("existingPrimaryUrl"))
            ));
            lines.push(format!(
                "- Current primary label: {}",
                js_nullish_or(owner.get("existingPrimaryLabel"), "unknown")
            ));
            lines.push(format!(
                "- Suggested action: {}",
                js_interpolation(owner.get("suggestedAction"))
            ));
            if owner.get("suggestedPrimary").is_some_and(is_truthy) {
                let suggestion = owner.get("suggestedPrimary").unwrap();
                lines.push(format!(
                    "- Suggested replacement: {}",
                    js_interpolation(suggestion.get("url"))
                ));
                lines.push(format!(
                    "- Replacement confidence: {}",
                    js_interpolation(suggestion.get("confidence"))
                ));
                lines.push(format!(
                    "- Replacement source role: {}",
                    js_nullish_or(suggestion.get("sourceRole"), "ignored")
                ));
                lines.push(format!(
                    "- Replacement score: {}",
                    js_interpolation(suggestion.get("score"))
                ));
                if is_truthy(suggestion.get("latestDetectedYear").unwrap_or(&Value::Null)) {
                    lines.push(format!(
                        "- Replacement detected year: {}",
                        js_interpolation(suggestion.get("latestDetectedYear"))
                    ));
                }
            } else if owner.get("reviewCandidate").is_some_and(is_truthy) {
                let candidate = owner.get("reviewCandidate").unwrap();
                lines.push(format!(
                    "- Review candidate: {}",
                    js_interpolation(candidate.get("url"))
                ));
                lines.push(format!(
                    "- Review candidate source role: {}",
                    js_nullish_or(candidate.get("sourceRole"), "ignored")
                ));
                lines.push(format!(
                    "- Review candidate score: {}",
                    js_interpolation(candidate.get("score"))
                ));
                if is_truthy(candidate.get("latestDetectedYear").unwrap_or(&Value::Null)) {
                    lines.push(format!(
                        "- Review candidate detected year: {}",
                        js_interpolation(candidate.get("latestDetectedYear"))
                    ));
                }
            } else {
                lines.push("- Suggested replacement: none above replacement threshold".to_string());
            }
            let reevaluation_signals = value_array(owner.get("reevaluationSignals"));
            if !reevaluation_signals.is_empty() {
                let signals = reevaluation_signals
                    .iter()
                    .map(|signal| {
                        signal
                            .get("reason")
                            .filter(|value| !value.is_null())
                            .or_else(|| signal.get("code").filter(|value| !value.is_null()))
                            .map(|value| js_interpolation(Some(value)))
                            .unwrap_or_default()
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                lines.push(format!("- Re-evaluation triggers: {signals}"));
            }
            if owner.get("currentPrimary").is_some_and(is_truthy) {
                let current = owner.get("currentPrimary").unwrap();
                lines.push(format!(
                    "- Current primary score: {}",
                    js_interpolation(current.get("score"))
                ));
                if is_truthy(current.get("latestDetectedYear").unwrap_or(&Value::Null)) {
                    lines.push(format!(
                        "- Current primary detected year: {}",
                        js_interpolation(current.get("latestDetectedYear"))
                    ));
                }
                lines.push(format!(
                    "- Current primary reasons: {}",
                    js_join(current.get("reasons"))
                ));
            }
            lines.push(format!(
                "- Official links scanned: {}",
                js_array_length(owner.get("officialLinks"))
            ));
            lines.push(format!(
                "- Candidate URLs inspected: {}",
                js_interpolation(owner.get("candidateCount"))
            ));
            lines.push(format!(
                "- Deeper discovery enabled: {}",
                if is_truthy(owner.get("deeperDiscoveryEnabled").unwrap_or(&Value::Null)) {
                    "yes"
                } else {
                    "no"
                }
            ));
            for audit_line in value_array(owner.get("sourceDiscoveryAuditLines")) {
                lines.push(format!("- {}", js_interpolation(Some(audit_line))));
            }
            lines.push(String::new());
        }
    }
    super::planner_reporting::serialize_markdown_lines(&lines)
}

fn js_interpolation(value: Option<&Value>) -> String {
    value
        .map(super::publish_readiness::js_string)
        .unwrap_or_else(|| "undefined".to_string())
}

fn js_nullish_or(value: Option<&Value>, fallback: &str) -> String {
    value
        .filter(|value| !value.is_null())
        .map(super::publish_readiness::js_string)
        .unwrap_or_else(|| fallback.to_string())
}

fn js_array_length(value: Option<&Value>) -> String {
    match value {
        Some(Value::Array(values)) => values.len().to_string(),
        Some(Value::String(value)) => value.encode_utf16().count().to_string(),
        Some(value) => super::publish_readiness::js_string(value),
        None => "undefined".to_string(),
    }
}

fn js_join(value: Option<&Value>) -> String {
    match value {
        Some(Value::Array(values)) => values
            .iter()
            .map(|value| {
                if value.is_null() {
                    String::new()
                } else {
                    super::publish_readiness::js_string(value)
                }
            })
            .collect::<Vec<_>>()
            .join("; "),
        Some(value) => super::publish_readiness::js_string(value),
        None => String::new(),
    }
}

pub(super) fn cjs_locale_compare(left: &str, right: &str) -> Ordering {
    const ASCII_PUNCTUATION_ORDER: &str = "\t\n _-,;:!?.'\"()[]{}@*/&#%`^+<=>|~$";
    let collation_key = |value: &str| {
        let mut primary = Vec::new();
        let mut case = Vec::new();
        for character in value.chars() {
            let lowercase = character.to_lowercase().next().unwrap_or(character);
            let weight = if let Some(rank) = ASCII_PUNCTUATION_ORDER
                .chars()
                .position(|candidate| candidate == character)
            {
                rank as u32
            } else if lowercase.is_ascii_digit() {
                ASCII_PUNCTUATION_ORDER.len() as u32 + lowercase as u32 - '0' as u32
            } else if lowercase.is_ascii_alphabetic() {
                ASCII_PUNCTUATION_ORDER.len() as u32 + 10 + lowercase as u32 - 'a' as u32
            } else {
                ASCII_PUNCTUATION_ORDER.len() as u32 + 36 + lowercase as u32
            };
            primary.push(weight);
            case.push(u8::from(character.is_ascii_uppercase()));
        }
        (primary, case)
    };
    collation_key(left).cmp(&collation_key(right))
}

#[cfg(test)]
mod tests {
    use super::{build_discovery_report_at, render_discovery_markdown};
    use serde_json::json;

    #[test]
    fn discovery_markdown_matches_cjs_report_contract() {
        let report = json!({
            "generatedAt":"2026-11-10T01:36:57.211Z",
            "ownerCount":1,
            "missingPrimaryOwnerCount":0,
            "highConfidenceSuggestionCount":1,
            "mediumConfidenceSuggestionCount":0,
            "noSuggestionCount":0,
            "weakExistingOwnerCount":1,
            "highConfidenceReplacementCount":1,
            "reviewReplacementCount":0,
            "keepExistingPrimaryCount":0,
            "owners":[{
                "campusId":"uw-seattle",
                "title":"Astronomy",
                "suggestedPrimary":{
                    "url":"https://astro.washington.edu/degree-requirements",
                    "confidence":"high","score":73,"latestDetectedYear":2026,
                    "reasons":["official","requirements"]
                },
                "officialLinks":[{},{}],"candidateCount":3,
                "topCandidates":[{
                    "url":"https://astro.washington.edu/degree-requirements",
                    "sourceRole":"primary-degree-requirements","supportOnly":false,
                    "discoveredFromUrl":"https://astro.washington.edu/undergrad",
                    "sectionAnchor":"#requirements","discoveryDepth":1,
                    "confidence":"high","score":73,"latestDetectedYear":2026,
                    "reasons":["official","requirements"]
                }],
                "sourceDiscoveryAuditLines":["candidate kept"],
                "supportCandidates":[{
                    "url":"https://astro.washington.edu/advising","sourceRole":"support-source",
                    "linkText":"","anchorText":"Support anchor","label":"Support label",
                    "discoveredFromUrl":null,"score":8
                }]
            }],
            "weakExistingOwners":[{
                "title":"Chemistry","existingPrimaryUrl":"https://chem.washington.edu/old",
                "existingPrimaryLabel":null,"suggestedAction":"replace-existing-primary",
                "suggestedPrimary":{
                    "url":"https://chem.washington.edu/new","confidence":"high",
                    "sourceRole":null,"score":80,"latestDetectedYear":2025
                },
                "reevaluationSignals":[{"reason":"stale year","code":"year"}],
                "currentPrimary":{"score":30,"latestDetectedYear":2018,"reasons":["old primary"]},
                "officialLinks":[{}],"candidateCount":2,"deeperDiscoveryEnabled":true,
                "sourceDiscoveryAuditLines":["reviewed"]
            }]
        });
        let expected = concat!(
            "# Transfer Planner Primary Source Discovery\n\n",
            "Generated: 2026-11-10T01:36:57.211Z\n\n",
            "- Owners analyzed: 1\n",
            "- Missing-primary owners analyzed: 0\n",
            "- High-confidence suggestions: 1\n",
            "- Medium-confidence suggestions: 0\n",
            "- No usable suggestion yet: 0\n",
            "- Weak existing primaries re-evaluated: 1\n",
            "- High-confidence replacements: 1\n",
            "- Replacement review candidates: 0\n",
            "- Existing primaries kept after re-evaluation: 0\n\n",
            "## uw-seattle\n\n### Astronomy\n\n",
            "- Suggested primary source: https://astro.washington.edu/degree-requirements\n",
            "- Confidence: high\n- Score: 73\n- Detected year signal: 2026\n",
            "- Why: official; requirements\n- Official links scanned: 2\n",
            "- Candidate URLs inspected: 3\n\n",
            "  - https://astro.washington.edu/degree-requirements\n",
            "    - source role: primary-degree-requirements\n    - support-only: no\n",
            "    - discovered from: https://astro.washington.edu/undergrad\n",
            "    - section anchor: #requirements\n    - discovery depth: 1\n",
            "    - confidence: high\n    - score: 73\n    - detected year: 2026\n",
            "    - reasons: official; requirements\n\n  - candidate kept\n\n",
            "  - Supplemental support candidates:\n",
            "    - https://astro.washington.edu/advising\n",
            "      - source role: support-source\n      - link text: \n",
            "      - discovered from: n/a\n      - score: 8\n\n",
            "## Weak Existing Primaries\n\n### Chemistry\n\n",
            "- Current primary: https://chem.washington.edu/old\n",
            "- Current primary label: unknown\n- Suggested action: replace-existing-primary\n",
            "- Suggested replacement: https://chem.washington.edu/new\n",
            "- Replacement confidence: high\n- Replacement source role: ignored\n",
            "- Replacement score: 80\n- Replacement detected year: 2025\n",
            "- Re-evaluation triggers: stale year\n- Current primary score: 30\n",
            "- Current primary detected year: 2018\n",
            "- Current primary reasons: old primary\n- Official links scanned: 1\n",
            "- Candidate URLs inspected: 2\n- Deeper discovery enabled: yes\n",
            "- reviewed\n\n"
        );
        assert_eq!(render_discovery_markdown(&report), expected);
    }

    #[test]
    fn targeted_report_merge_matches_cjs_counts_scope_and_order() {
        let owners = json!([
            {"planId":"plan-b","title":"Beta","ownerKey":"b","existingPrimaryUrl":"u","suggestedPrimary":{"confidence":"high"}},
            {"planId":"plan-a","title":"Alpha","ownerKey":"a","existingPrimaryUrl":null,"suggestedPrimary":{"confidence":"medium"}},
            {"planId":"plan-c","title":"Gamma","ownerKey":"c","suggestedPrimary":null}
        ]);
        let previous_owners = json!([
            {"planId":"plan-a","title":"Old Alpha","ownerKey":"old","existingPrimaryUrl":"old"}
        ]);
        let weak_existing_owners = json!([
            {"planId":"plan-a","title":"Alpha","suggestedAction":"keep-existing-primary","reviewCandidate":{"url":"u"}},
            {"planId":"plan-b","title":"Beta","suggestedAction":"replace-existing-primary"},
            {"planId":"plan-c","title":"Gamma","suggestedAction":"review","reviewCandidate":{"url":"u"}}
        ]);
        let previous_weak_existing_owners = json!([
            {"planId":"plan-a","title":"Old Alpha","suggestedAction":"keep-existing-primary","reviewCandidate":{"url":"old"}},
            {"planId":"plan-c","title":"Old Gamma","suggestedAction":"keep-existing-primary"}
        ]);
        let options = json!({
            "targetPlanIds":["plan-a"],
            "previousOwners":previous_owners,
            "previousWeakExistingOwners":previous_weak_existing_owners
        });
        let report = build_discovery_report_at(
            owners.as_array().unwrap(),
            weak_existing_owners.as_array().unwrap(),
            &options,
            "2026-11-10T01:36:57.211Z",
        );
        let expected = json!({
            "generatedAt":"2026-11-10T01:36:57.211Z",
            "ownerCount":3,
            "missingPrimaryOwnerCount":2,
            "highConfidenceSuggestionCount":1,
            "mediumConfidenceSuggestionCount":1,
            "noSuggestionCount":1,
            "weakExistingOwnerCount":4,
            "highConfidenceReplacementCount":1,
            "reviewReplacementCount":2,
            "keepExistingPrimaryCount":2,
            "targetPlanId":"plan-a",
            "targetPlanIds":["plan-a"],
            "targetOwnerCount":1,
            "targetWeakExistingOwnerCount":1,
            "owners":[
                {"planId":"plan-a","title":"Alpha","ownerKey":"a","existingPrimaryUrl":null,"suggestedPrimary":{"confidence":"medium"}},
                {"planId":"plan-b","title":"Beta","ownerKey":"b","existingPrimaryUrl":"u","suggestedPrimary":{"confidence":"high"}},
                {"planId":"plan-c","title":"Gamma","ownerKey":"c","suggestedPrimary":null}
            ],
            "weakExistingOwners":[
                {"planId":"plan-a","title":"Alpha","suggestedAction":"keep-existing-primary","reviewCandidate":{"url":"u"}},
                {"planId":"plan-b","title":"Beta","suggestedAction":"replace-existing-primary"},
                {"planId":"plan-c","title":"Gamma","suggestedAction":"review","reviewCandidate":{"url":"u"}},
                {"planId":"plan-c","title":"Old Gamma","suggestedAction":"keep-existing-primary"}
            ]
        });
        assert_eq!(report, expected);
    }
}
