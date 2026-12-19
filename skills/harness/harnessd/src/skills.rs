//! Índice das skills (nome + descrição) e busca BM25: escolhe as poucas que importam para a tarefa.
//! Roda em milissegundos, sem modelo. Embeddings entram depois como segunda etapa, se o BM25 errar.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Skill { pub name: String, pub desc: String, pub path: String }

pub fn fold(s: &str) -> String {
    s.chars().map(|c| match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
        'é' | 'ê' | 'è' | 'É' | 'Ê' => 'e',
        'í' | 'Í' => 'i',
        'ó' | 'ô' | 'õ' | 'Ó' | 'Ô' | 'Õ' => 'o',
        'ú' | 'ü' | 'Ú' => 'u',
        'ç' | 'Ç' => 'c',
        c => c.to_ascii_lowercase(),
    }).collect()
}

const STOP: &[&str] = &["a", "o", "e", "de", "da", "do", "das", "dos", "em", "um", "uma", "para", "por", "com", "que",
    "use", "the", "and", "to", "of", "for", "in", "on", "or", "when", "with", "is", "it", "as", "se", "ao", "na", "no", "os", "as"];

pub fn tokens(s: &str) -> Vec<String> {
    fold(s).split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1 && !STOP.contains(w)).map(String::from).collect()
}

/// Lê o frontmatter `name:` e `description:` de um SKILL.md.
pub fn parse(text: &str, path: &str) -> Option<Skill> {
    let body = text.strip_prefix("---")?;
    let end = body.find("\n---")?;
    let (mut name, mut desc) = (None, None);
    for l in body[..end].lines() {
        let unq = |v: &str| v.trim().trim_matches('"').trim_matches('\'').to_string();
        if let Some(v) = l.strip_prefix("name:") { name = Some(unq(v)); }
        if let Some(v) = l.strip_prefix("description:") { desc = Some(unq(v)); }
    }
    Some(Skill { name: name?, desc: desc.unwrap_or_default(), path: path.into() })
}

pub fn scan(dirs: &[String]) -> Vec<Skill> {
    let mut out = vec![];
    fn walk(p: &Path, out: &mut Vec<Skill>, depth: u32) {
        if depth > 6 { return; }
        let Ok(rd) = fs::read_dir(p) else { return };
        for e in rd.flatten() {
            let q = e.path();
            if q.is_dir() { walk(&q, out, depth + 1); }
            else if q.file_name().map(|n| n == "SKILL.md").unwrap_or(false)
                && let Ok(t) = fs::read_to_string(&q)
                && let Some(s) = parse(&t, &q.to_string_lossy()) { out.push(s); }
        }
    }
    for d in dirs { walk(Path::new(d), &mut out, 0); }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out.dedup_by(|a, b| a.name == b.name);
    out
}

pub fn top(index: &[Skill], query: &str, k: usize) -> Vec<String> {
    let docs: Vec<Vec<String>> = index.iter().map(|s| { let mut t = tokens(&s.name.replace('-', " ")); t.extend(tokens(&s.desc)); t }).collect();
    let n = docs.len() as f64;
    if n == 0.0 { return vec![]; }
    let avg = docs.iter().map(|d| d.len()).sum::<usize>() as f64 / n;
    let mut df: HashMap<&str, f64> = HashMap::new();
    for d in &docs { let mut seen: Vec<&str> = d.iter().map(|s| s.as_str()).collect(); seen.sort(); seen.dedup(); for w in seen { *df.entry(w).or_default() += 1.0; } }
    let q = tokens(query);
    let (k1, b) = (1.2, 0.75);
    let mut scored: Vec<(f64, usize)> = docs.iter().enumerate().map(|(i, d)| {
        let len = d.len() as f64;
        let s: f64 = q.iter().map(|w| {
            let f = d.iter().filter(|x| *x == w).count() as f64;
            if f == 0.0 { return 0.0; }
            let idf = ((n - df[w.as_str()] + 0.5) / (df[w.as_str()] + 0.5) + 1.0).ln();
            idf * f * (k1 + 1.0) / (f + k1 * (1.0 - b + b * len / avg.max(1.0)))
        }).sum();
        (s, i)
    }).filter(|(s, _)| *s > 0.0).collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    scored.into_iter().take(k).map(|(_, i)| index[i].name.clone()).collect()
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn picks_relevant() {
        let ix = vec![
            Skill { name: "recriar-cena-por-item".into(), desc: "Use ao recriar em código uma cena 3D de referência, item por item".into(), path: "".into() },
            Skill { name: "docx".into(), desc: "Word documents".into(), path: "".into() },
            Skill { name: "figma-use".into(), desc: "Figma plugin API".into(), path: "".into() },
        ];
        assert_eq!(top(&ix, "Recriar a cena de referência no Blender", 2), vec!["recriar-cena-por-item"]);
    }
    #[test]
    fn frontmatter() {
        let s = parse("---\nname: \"x-y\"\ndescription: \"faz z\"\n---\n# corpo", "p").unwrap();
        assert_eq!((s.name.as_str(), s.desc.as_str()), ("x-y", "faz z"));
    }
}
