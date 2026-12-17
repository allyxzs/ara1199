//! Local catalog of the ARA 11xx family (people, care & well-being):
//! agents ara1100–ara1198 in 20 themes × 5 roles, plus this hub (ara1199).
//! Names follow the family definition exactly; nothing beyond the 20 themes.

pub struct Theme {
    pub key: &'static str,
    pub start: u32,
    pub count: u32,
    pub pt: &'static str,
    pub en: &'static str,
    pub es: &'static str,
}

pub struct Role {
    pub key: &'static str,
    pub pt: &'static str,
    pub en: &'static str,
    pub es: &'static str,
}

pub const THEMES: &[Theme] = &[
    Theme { key: "sleep", start: 1100, count: 5, pt: "Sono Saudável", en: "Healthy Sleep", es: "Sueño Saludable" },
    Theme { key: "mindful-eating", start: 1105, count: 5, pt: "Alimentação Consciente", en: "Mindful Eating", es: "Alimentación Consciente" },
    Theme { key: "daily-movement", start: 1110, count: 5, pt: "Movimento Diário", en: "Daily Movement", es: "Movimiento Diario" },
    Theme { key: "mental-health", start: 1115, count: 5, pt: "Saúde Mental", en: "Mental Health", es: "Salud Mental" },
    Theme { key: "anxiety", start: 1120, count: 5, pt: "Ansiedade", en: "Anxiety", es: "Ansiedad" },
    Theme { key: "breathing", start: 1125, count: 5, pt: "Respiração", en: "Breathing", es: "Respiración" },
    Theme { key: "posture", start: 1130, count: 5, pt: "Postura", en: "Posture", es: "Postura" },
    Theme { key: "vision", start: 1135, count: 5, pt: "Visão", en: "Vision", es: "Visión" },
    Theme { key: "hearing", start: 1140, count: 5, pt: "Audição", en: "Hearing", es: "Audición" },
    Theme { key: "oral-health", start: 1145, count: 5, pt: "Saúde Bucal", en: "Oral Health", es: "Salud Bucal" },
    Theme { key: "older-adults", start: 1150, count: 5, pt: "Idosos", en: "Older Adults", es: "Personas Mayores" },
    Theme { key: "children", start: 1155, count: 5, pt: "Crianças", en: "Children", es: "Niños" },
    Theme { key: "pregnancy", start: 1160, count: 5, pt: "Gestantes", en: "Pregnancy", es: "Embarazo" },
    Theme { key: "caregivers", start: 1165, count: 5, pt: "Cuidadores", en: "Caregivers", es: "Cuidadores" },
    Theme { key: "physical-accessibility", start: 1170, count: 5, pt: "Acessibilidade Física", en: "Physical Accessibility", es: "Accesibilidad Física" },
    Theme { key: "neurodiversity", start: 1175, count: 5, pt: "Neurodiversidade", en: "Neurodiversity", es: "Neurodiversidad" },
    Theme { key: "grief", start: 1180, count: 5, pt: "Luto", en: "Grief", es: "Duelo" },
    Theme { key: "loneliness", start: 1185, count: 5, pt: "Solidão", en: "Loneliness", es: "Soledad" },
    Theme { key: "healthy-relationships", start: 1190, count: 5, pt: "Relações Saudáveis", en: "Healthy Relationships", es: "Relaciones Saludables" },
    // First aid closes the family with 4 agents: ara1199 is this hub.
    Theme { key: "first-aid", start: 1195, count: 4, pt: "Primeiros Socorros", en: "First Aid", es: "Primeros Auxilios" },
];

pub const ROLES: &[Role] = &[
    Role { key: "companion", pt: "Companheiro", en: "Companion", es: "Compañero" },
    Role { key: "guide", pt: "Guia", en: "Guide", es: "Guía" },
    Role { key: "diary", pt: "Diário", en: "Diary", es: "Diario" },
    Role { key: "support", pt: "Apoio", en: "Support", es: "Apoyo" },
    Role { key: "plan", pt: "Plano", en: "Plan", es: "Plan" },
    Role { key: "hub", pt: "Central Suprema", en: "Supreme Central", es: "Central Suprema" },
];

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub number: u32,
    pub theme: &'static str,
    pub role: &'static str,
    pub name_pt: String,
    pub name_en: String,
    pub name_es: String,
}

impl Entry {
    pub fn url(&self) -> String {
        format!("https://github.com/allyxzs/ara{}", self.number)
    }
    pub fn name(&self, lang: &str) -> &str {
        match lang {
            "pt" => &self.name_pt,
            "es" => &self.name_es,
            _ => &self.name_en,
        }
    }
}

/// All 100 entries: ara1100–ara1198 (99 agents) + ara1199 (this hub).
pub fn catalog() -> Vec<Entry> {
    let mut out = Vec::with_capacity(100);
    for theme in THEMES {
        for i in 0..theme.count {
            let role = &ROLES[i as usize];
            out.push(Entry {
                number: theme.start + i,
                theme: theme.key,
                role: role.key,
                name_pt: format!("{} de {}", role.pt, theme.pt),
                name_en: format!("{} {}", theme.en, role.en),
                name_es: format!("{} de {}", role.es, theme.es),
            });
        }
    }
    out.push(Entry {
        number: 1199,
        theme: "hub",
        role: "hub",
        name_pt: "Central Suprema Pessoas".into(),
        name_en: "People Supreme Central".into(),
        name_es: "Central Suprema de Personas".into(),
    });
    out
}

fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// Local search by free text (number or name in any of the 3 languages,
/// accent-insensitive), theme key and/or role key. Empty = no filter.
pub fn search(q: &str, theme: &str, role: &str) -> Vec<Entry> {
    let needle = fold(q.trim());
    catalog()
        .into_iter()
        .filter(|e| theme.is_empty() || e.theme == theme)
        .filter(|e| role.is_empty() || e.role == role)
        .filter(|e| {
            needle.is_empty()
                || e.number.to_string().contains(&needle)
                || format!("ara{}", e.number).contains(&needle)
                || fold(&e.name_pt).contains(&needle)
                || fold(&e.name_en).contains(&needle)
                || fold(&e.name_es).contains(&needle)
                || e.theme.contains(&needle)
        })
        .collect()
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn entry_json(e: &Entry) -> String {
    format!(
        "{{\"number\":{},\"repo\":\"ara{}\",\"theme\":\"{}\",\"role\":\"{}\",\"name_pt\":\"{}\",\"name_en\":\"{}\",\"name_es\":\"{}\",\"url\":\"{}\"}}",
        e.number, e.number, e.theme, e.role,
        escape(&e.name_pt), escape(&e.name_en), escape(&e.name_es), e.url()
    )
}

pub fn catalog_json(q: &str, theme: &str, role: &str) -> String {
    let found = search(q, theme, role);
    let items: Vec<String> = found.iter().map(entry_json).collect();
    format!("{{\"count\":{},\"agents\":[{}]}}", found.len(), items.join(","))
}

pub fn demo_json() -> String {
    let all = catalog();
    let themes: Vec<String> = THEMES
        .iter()
        .map(|t| format!(
            "{{\"key\":\"{}\",\"start\":{},\"count\":{},\"pt\":\"{}\",\"en\":\"{}\",\"es\":\"{}\"}}",
            t.key, t.start, t.count, escape(t.pt), escape(t.en), escape(t.es)
        ))
        .collect();
    let roles: Vec<String> = ROLES
        .iter()
        .map(|r| {
            let n = all.iter().filter(|e| e.role == r.key).count();
            format!(
                "{{\"key\":\"{}\",\"count\":{},\"pt\":\"{}\",\"en\":\"{}\",\"es\":\"{}\"}}",
                r.key, n, escape(r.pt), escape(r.en), escape(r.es)
            )
        })
        .collect();
    let items: Vec<String> = all.iter().map(entry_json).collect();
    format!(
        "{{\"agent\":\"ara1199\",\"family\":\"11xx\",\"total\":{},\"agents\":{},\"themes_count\":{},\"themes\":[{}],\"roles\":[{}],\"catalog\":[{}]}}",
        all.len(), all.len() - 1, THEMES.len(),
        themes.join(","), roles.join(","), items.join(",")
    )
}

/// Extract a string field from a flat JSON object like {"q":"sono"}.
pub fn json_str(input: &str, key: &str) -> String {
    let pat = format!("\"{}\"", key);
    if let Some(i) = input.find(&pat) {
        let rest = input[i + pat.len()..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('"') {
                if let Some(end) = rest.find('"') {
                    return rest[..end].to_string();
                }
            }
        }
    }
    String::new()
}
