use ara1199::catalogo::{catalog, catalog_json, demo_json, json_str, search, ROLES, THEMES};
use ara1199::grafico::chart_svg;
use ara1199::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn catalog_covers_1100_to_1199_without_gaps() {
    let all = catalog();
    assert_eq!(all.len(), 100);
    for (i, e) in all.iter().enumerate() {
        assert_eq!(e.number, 1100 + i as u32);
        assert_eq!(e.url(), format!("https://github.com/allyxzs/ara{}", e.number));
    }
    assert_eq!(THEMES.len(), 20);
    assert_eq!(ROLES.len(), 6);
    // First aid has 4 agents; ara1199 is the hub.
    assert_eq!(search("", "first-aid", "").len(), 4);
    assert_eq!(search("", "", "hub").len(), 1);
    assert_eq!(search("", "", "plan").len(), 19);
    assert_eq!(search("", "sleep", "").len(), 5);
}

#[test]
fn names_follow_family_definition() {
    let all = catalog();
    assert_eq!(all[0].name_pt, "Companheiro de Sono Saudável");
    assert_eq!(all[51].name_pt, "Guia de Idosos");
    assert_eq!(all[98].name_pt, "Apoio de Primeiros Socorros");
    assert_eq!(all[99].name_pt, "Central Suprema Pessoas");
    assert_eq!(all[99].name_en, "People Supreme Central");
    assert_eq!(all[99].name_es, "Central Suprema de Personas");
}

#[test]
fn search_is_accent_insensitive_and_trilingual() {
    assert_eq!(search("sono", "", "").len(), 5);
    assert_eq!(search("sueno", "", "").len(), 5);
    assert_eq!(search("sleep", "", "").len(), 5);
    assert_eq!(search("1150", "", "").len(), 1);
    assert_eq!(search("", "", "guide").len(), 20);
    assert_eq!(search("cuidadores", "", "diary").len(), 1);
    assert!(search("zzz-nada", "", "").is_empty());
}

#[test]
fn json_outputs_are_consistent() {
    let demo = demo_json();
    assert!(demo.contains("\"total\":100"));
    assert!(demo.contains("\"agents\":99"));
    assert!(demo.contains("\"themes_count\":20"));
    assert!(demo.contains("https://github.com/allyxzs/ara1199"));
    let found = catalog_json("luto", "", "");
    assert!(found.contains("\"count\":5"));
    assert_eq!(json_str("{\"q\":\"sono\",\"role\":\"guide\"}", "role"), "guide");
    assert_eq!(json_str("{}", "q"), "");
}

#[test]
fn chart_is_deterministic() {
    let a = chart_svg();
    assert_eq!(a, chart_svg());
    assert!(a.contains("ara1100") && a.contains("ara1195"));
}

fn dict_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("\n{}:{{", lang)).unwrap() + lang.len() + 3;
    let block = &PAGE[start..PAGE[start..].find("},\n").map(|i| start + i).unwrap_or(PAGE.len())];
    let mut keys = BTreeSet::new();
    let mut rest = block;
    while let Some(i) = rest.find(':') {
        let before = &rest[..i];
        if let Some(k) = before.rsplit(',').next() {
            let k = k.trim().trim_matches('{');
            if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                keys.insert(k.to_string());
            }
        }
        // Skip the quoted value.
        let after = &rest[i + 1..];
        if let Some(q) = after.find('"') {
            let val = &after[q + 1..];
            let mut end = 0;
            let bytes = val.as_bytes();
            while end < bytes.len() {
                if bytes[end] == b'"' && (end == 0 || bytes[end - 1] != b'\\') {
                    break;
                }
                end += 1;
            }
            rest = &val[end.min(val.len())..];
        } else {
            break;
        }
    }
    keys
}

#[test]
fn page_is_trilingual_with_selector_and_saved_preference() {
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage.getItem(\"ara1199-lang\")", "||\"en\"",
                   "localStorage.setItem(\"ara1199-lang\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let (en, pt, es) = (dict_keys("en"), dict_keys("pt"), dict_keys("es"));
    assert!(en.len() >= 12, "en keys: {:?}", en);
    assert_eq!(en, pt);
    assert_eq!(en, es);
}

#[test]
fn readmes_exist_and_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{root}/README.md")).unwrap();
    let pt = std::fs::read_to_string(format!("{root}/README.pt-BR.md")).unwrap();
    let es = std::fs::read_to_string(format!("{root}/README.es.md")).unwrap();
    for other in ["README.pt-BR.md", "README.es.md"] {
        assert!(en.contains(other), "README.md must link {other}");
    }
    assert!(pt.contains("README.md") && pt.contains("README.es.md"));
    assert!(es.contains("README.md") && es.contains("README.pt-BR.md"));
    for doc in [&en, &pt, &es] {
        assert!(doc.contains("assets/demo.gif"));
        assert!(doc.contains("127.0.0.1:11990"));
    }
}
