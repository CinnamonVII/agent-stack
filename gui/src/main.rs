// agent-stack-gui (gui/ dans le repo agent-stack): workflow en 3 actions.
//   1. Coller une URL GitHub -> détection auto skill/MCP + dépendances,
//      écriture locale seulement dans le repo (aucun commit/push/install).
//   2. Installer -> ./install.sh (tout, tous les harnesses) puis ./verify.sh.
//   3. Sync -> pull --ff-only ou commit (data/ + skills/ seulement) + push,
//      selon l'état par rapport à origin/main. Jamais de force ni de stash.
// Portable: binaire unique, zéro état écrit, aucun chemin en dur, repo
// auto-détecté (ancêtres de l'exécutable, puis cwd, puis ~/agent-stack).
// Logique métier indépendante de la GUI, testée via --selftest <repo>,
// --detect <dossier> <owner/repo> <sha> <repo-cible> [sous-dossier] et
// --add-url <url> <repo-cible>.
use eframe::egui;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};

// ---------- data layer (manifestes du repo) ----------

#[derive(Clone, Debug)]
pub struct PinnedSkill {
    pub id: String,
    pub repo: String,
    pub commit: String,
    pub path: String,
    pub license: String,
}

#[derive(Clone, Debug)]
pub struct LocalSkill {
    pub id: String,
    pub name: String,
    pub description: String,
}

fn lock_path(repo: &Path) -> PathBuf {
    repo.join("data").join("skills.lock.tsv")
}
fn mcp_path(repo: &Path) -> PathBuf {
    repo.join("data").join("mcp.json")
}

pub fn load_pinned(repo: &Path) -> Result<Vec<PinnedSkill>, String> {
    let text = std::fs::read_to_string(lock_path(repo))
        .map_err(|e| format!("lire {}: {e}", lock_path(repo).display()))?;
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 {
            return Err(format!("ligne skills.lock.tsv invalide: {line}"));
        }
        out.push(PinnedSkill {
            id: f[0].into(),
            repo: f[1].into(),
            commit: f[2].into(),
            path: f[3].into(),
            license: f[4].into(),
        });
    }
    Ok(out)
}

fn parse_frontmatter(text: &str) -> Vec<(String, String)> {
    // Frontmatter YAML minimal: paires clé: valeur au premier niveau,
    // listes inline [a, b] et listes en bloc (- item) aplaties en "a, b".
    let mut out: Vec<(String, String)> = Vec::new();
    let mut lines = text.lines();
    match lines.next() {
        Some(l) if l.trim() == "---" => {}
        _ => return out,
    }
    let mut current_key: Option<String> = None;
    for line in lines {
        if line.trim() == "---" {
            break;
        }
        let trimmed = line.trim();
        if let Some(item) = trimmed.strip_prefix("- ") {
            if let Some(k) = &current_key {
                let item = item.trim().trim_matches('"').trim_matches('\'');
                if let Some(pair) = out.iter_mut().find(|(key, _)| key == k) {
                    if !pair.1.is_empty() {
                        pair.1.push_str(", ");
                    }
                    pair.1.push_str(item);
                }
            }
            continue;
        }
        // Clé au premier niveau seulement (pas d'indentation).
        if line.starts_with(char::is_whitespace) {
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            let k = k.trim().to_lowercase();
            let v = v
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim_matches('"')
                .trim_matches('\'')
                .to_string();
            current_key = Some(k.clone());
            out.push((k, v));
        }
    }
    out
}

fn fm_get<'a>(fm: &'a [(String, String)], key: &str) -> Option<&'a str> {
    fm.iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .filter(|v| !v.trim().is_empty())
}

pub fn load_bundled(repo: &Path) -> Vec<LocalSkill> {
    let mut out = Vec::new();
    let dir = repo.join("skills");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return out;
    };
    for e in entries.flatten() {
        let id = e.file_name().to_string_lossy().to_string();
        let md = e.path().join("SKILL.md");
        let Ok(text) = std::fs::read_to_string(&md) else {
            continue;
        };
        let fm = parse_frontmatter(&text);
        let name = fm_get(&fm, "name").unwrap_or(&id).to_string();
        let desc = fm_get(&fm, "description").unwrap_or("").to_string();
        out.push(LocalSkill {
            id,
            name,
            description: desc,
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn check_field(name: &str, v: &str) -> Result<(), String> {
    if v.contains('\t') || v.contains('\n') {
        return Err(format!("{name} ne doit contenir ni tab ni retour ligne"));
    }
    Ok(())
}

pub fn add_pinned(repo: &Path, s: &PinnedSkill) -> Result<(), String> {
    for (n, v) in [
        ("id", &s.id),
        ("repo", &s.repo),
        ("commit", &s.commit),
        ("path", &s.path),
        ("license", &s.license),
    ] {
        check_field(n, v)?;
    }
    if s.id.trim().is_empty() || s.repo.trim().is_empty() || s.commit.trim().is_empty() {
        return Err("id, repo et commit sont requis".into());
    }
    if load_pinned(repo)?.iter().any(|p| p.id == s.id)
        || load_bundled(repo).iter().any(|l| l.id == s.id)
    {
        return Err(format!("doublon: skill id déjà présent: {}", s.id));
    }
    let path = if s.path.trim().is_empty() {
        "."
    } else {
        s.path.trim()
    };
    let mut text = std::fs::read_to_string(lock_path(repo)).map_err(|e| e.to_string())?;
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!(
        "{}\t{}\t{}\t{}\t{}\n",
        s.id.trim(),
        s.repo.trim(),
        s.commit.trim(),
        path,
        s.license.trim()
    ));
    std::fs::write(lock_path(repo), text).map_err(|e| e.to_string())
}

pub fn remove_pinned(repo: &Path, id: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(lock_path(repo)).map_err(|e| e.to_string())?;
    let mut kept = Vec::new();
    let mut removed = false;
    for line in text.lines() {
        let first = line.split('\t').next().unwrap_or("");
        if !line.starts_with('#') && first == id {
            removed = true;
            continue;
        }
        kept.push(line);
    }
    if !removed {
        return Err(format!("skill pinned introuvable: {id}"));
    }
    std::fs::write(lock_path(repo), kept.join("\n") + "\n").map_err(|e| e.to_string())
}

pub fn add_local(repo: &Path, id: &str, description: &str) -> Result<(), String> {
    let id = id.trim();
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains(char::is_whitespace) {
        return Err("id de skill local: un seul mot, sans slash".into());
    }
    if load_bundled(repo).iter().any(|l| l.id == id)
        || load_pinned(repo)
            .map(|p| p.iter().any(|x| x.id == id))
            .unwrap_or(false)
    {
        return Err(format!("doublon: skill id déjà présent: {id}"));
    }
    let dir = repo.join("skills").join(id);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let desc = description.trim().replace('\n', " ");
    let body = format!(
        "---\nname: {id}\ndescription: {desc}\n---\n\n# {id}\n\nTODO: describe when to use this skill.\n"
    );
    std::fs::write(dir.join("SKILL.md"), body).map_err(|e| e.to_string())
}

pub fn load_mcp(repo: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(mcp_path(repo))
        .map_err(|e| format!("lire {}: {e}", mcp_path(repo).display()))?;
    serde_json::from_str(&text).map_err(|e| format!("parser mcp.json: {e}"))
}

pub fn save_mcp(repo: &Path, v: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(v).map_err(|e| e.to_string())? + "\n";
    std::fs::write(mcp_path(repo), text).map_err(|e| e.to_string())
}

fn servers_mut(v: &mut Value) -> Result<&mut Vec<Value>, String> {
    v.get_mut("servers")
        .and_then(|s| s.as_array_mut())
        .ok_or_else(|| "mcp.json: tableau \"servers\" manquant".to_string())
}

pub fn mcp_add(v: &mut Value, server: Value) -> Result<(), String> {
    let name = server["name"].as_str().unwrap_or("").to_string();
    if name.trim().is_empty() {
        return Err("nom de serveur requis".into());
    }
    let servers = servers_mut(v)?;
    if servers.iter().any(|s| s["name"].as_str() == Some(name.as_str())) {
        return Err(format!("doublon: serveur MCP déjà présent: {name}"));
    }
    servers.push(server);
    Ok(())
}

pub fn mcp_remove(v: &mut Value, name: &str) -> Result<(), String> {
    let servers = servers_mut(v)?;
    let before = servers.len();
    servers.retain(|s| s["name"].as_str() != Some(name));
    if servers.len() == before {
        return Err(format!("serveur introuvable: {name}"));
    }
    Ok(())
}

pub fn mcp_toggle(v: &mut Value, name: &str, enabled: bool) -> Result<(), String> {
    for s in servers_mut(v)?.iter_mut() {
        if s["name"].as_str() == Some(name) {
            s["enabled"] = json!(enabled);
            return Ok(());
        }
    }
    Err(format!("serveur introuvable: {name}"))
}

// ---------- chemins / portabilité ----------

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn expand_home(p: &str) -> PathBuf {
    let p = p.trim();
    if p == "~" {
        if let Some(h) = home_dir() {
            return h;
        }
    }
    for prefix in ["~/", "~\\"] {
        if let Some(rest) = p.strip_prefix(prefix) {
            if let Some(h) = home_dir() {
                return h.join(rest);
            }
        }
    }
    PathBuf::from(p)
}

fn is_agent_stack_repo(p: &Path) -> bool {
    lock_path(p).is_file() && mcp_path(p).is_file()
}

/// Auto-détection du repo: ancêtres du dossier de l'exécutable, puis ancêtres
/// du cwd, sinon ~/agent-stack. Aucun état écrit, aucun chemin en dur.
fn find_repo() -> PathBuf {
    let mut starts: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            starts.push(dir.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    for start in &starts {
        let mut cur: Option<&Path> = Some(start.as_path());
        while let Some(dir) = cur {
            if is_agent_stack_repo(dir) {
                return dir.to_path_buf();
            }
            cur = dir.parent();
        }
    }
    match home_dir() {
        Some(h) => h.join("agent-stack"),
        None => PathBuf::from("agent-stack"),
    }
}

fn git_header(repo: &Path) -> String {
    let out = Command::new("git")
        .args(["status", "--porcelain=v1", "--branch"])
        .current_dir(repo)
        .output();
    match out {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            let mut lines = text.lines();
            let head = lines
                .next()
                .unwrap_or("")
                .trim_start_matches("## ")
                .to_string();
            let dirty = lines.count();
            if dirty == 0 {
                format!("{head} | propre")
            } else {
                format!("{head} | modifié ({dirty} fichiers)")
            }
        }
        Ok(o) => format!(
            "git: {}",
            String::from_utf8_lossy(&o.stderr)
                .lines()
                .next()
                .unwrap_or("erreur")
        ),
        Err(e) => format!("git introuvable: {e}"),
    }
}

// ---------- helpers détection ----------

/// "Mon Skill_2" -> "mon-skill-2"; "@scope/pkg-name" -> "pkg-name".
fn sanitize_id(raw: &str) -> String {
    let last = raw.rsplit('/').next().unwrap_or(raw);
    let mut out = String::new();
    let mut last_dash = true; // évite un tiret en tête
    for c in last.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

/// Nom de serveur MCP propre: dernier segment, scope retiré,
/// préfixe "server-"/"mcp-" et suffixe "-mcp" retirés si redondants.
fn server_name(raw: &str, fallback_repo: &str) -> String {
    // Retirer un éventuel pin de version: "pkg@1.2.3", "@scope/pkg@1.2.3", "pkg==1.2.3".
    let last = raw.rsplit('/').next().unwrap_or(raw);
    let last = last.split("==").next().unwrap_or(last);
    let last = match last.find('@') {
        Some(i) if i > 0 => &last[..i],
        _ => last,
    };
    let mut name = sanitize_id(last);
    for prefix in ["server-", "mcp-server-", "mcp-"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            if !rest.is_empty() {
                name = rest.to_string();
            }
            break;
        }
    }
    if let Some(rest) = name.strip_suffix("-mcp") {
        if !rest.is_empty() {
            name = rest.to_string();
        }
    }
    if name.is_empty() {
        name = sanitize_id(fallback_repo);
    }
    name
}

fn read_text(p: &Path) -> Option<String> {
    std::fs::read_to_string(p).ok()
}

fn detect_license(dirs: &[&Path]) -> String {
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        let mut candidates: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .map(|n| {
                        let n = n.to_string_lossy().to_lowercase();
                        n.starts_with("license")
                            || n.starts_with("licence")
                            || n.starts_with("copying")
                    })
                    .unwrap_or(false)
            })
            .collect();
        candidates.sort();
        for cand in candidates {
            let Some(text) = read_text(&cand) else {
                continue;
            };
            let head: String = text.chars().take(4000).collect::<String>().to_lowercase();
            let lic = if head.contains("apache license") && head.contains("version 2") {
                "Apache-2.0"
            } else if head.contains("gnu general public license")
                && (head.contains("version 3") || head.contains("gpl-3"))
            {
                "GPL-3.0"
            } else if head.contains("mozilla public license") && head.contains("2.0") {
                "MPL-2.0"
            } else if head.contains("mit license")
                || head.contains("permission is hereby granted, free of charge")
            {
                "MIT"
            } else if head.contains("isc license") {
                "ISC"
            } else if head.contains("redistribution and use in source and binary forms") {
                if head.contains("neither the name") {
                    "BSD-3-Clause"
                } else {
                    "BSD-2-Clause"
                }
            } else {
                continue;
            };
            return lic.to_string();
        }
    }
    "unknown".to_string()
}

// ---------- parsing URL GitHub ----------

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedUrl {
    pub owner: String,
    pub repo: String,
    pub git_ref: Option<String>,
    pub subpath: Option<String>,
    /// true si l'entrée était en forme SSH (git@github.com:...): clone SSH,
    /// utile pour les repos privés. Sinon clone HTTPS.
    pub ssh: bool,
}

fn valid_segment(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

pub fn parse_github_url(input: &str) -> Result<ParsedUrl, String> {
    let raw = input.trim().trim_end_matches('/');
    if raw.is_empty() {
        return Err("URL vide".into());
    }
    let raw = raw.split(['?', '#']).next().unwrap_or(raw);
    let mut ssh = false;
    let rest: &str = if let Some(r) = raw.strip_prefix("git@github.com:") {
        ssh = true;
        r
    } else if let Some(r) = raw.strip_prefix("ssh://git@github.com/") {
        ssh = true;
        r
    } else if let Some(r) = raw
        .strip_prefix("https://github.com/")
        .or_else(|| raw.strip_prefix("http://github.com/"))
        .or_else(|| raw.strip_prefix("https://www.github.com/"))
        .or_else(|| raw.strip_prefix("github.com/"))
    {
        r
    } else if raw.contains("://") || raw.contains('@') {
        return Err(format!(
            "URL non reconnue (GitHub attendu): {input} — formes acceptées: https://github.com/owner/repo, .../tree/<ref>/<chemin>, git@github.com:owner/repo.git, owner/repo"
        ));
    } else {
        raw // raccourci owner/repo
    };
    let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 {
        return Err(format!(
            "URL incomplète (owner/repo attendu): {input}"
        ));
    }
    let owner = parts[0].to_string();
    let repo = parts[1].trim_end_matches(".git").to_string();
    if !valid_segment(&owner) || !valid_segment(&repo) {
        return Err(format!("owner/repo invalide dans: {input}"));
    }
    let (git_ref, subpath) = if parts.len() > 2 {
        if parts[2] != "tree" || parts.len() < 4 {
            return Err(format!(
                "chemin non reconnu (seul /tree/<ref>/<chemin> est accepté): {input}"
            ));
        }
        let sub = parts[4..].join("/");
        (
            Some(parts[3].to_string()),
            if sub.is_empty() { None } else { Some(sub) },
        )
    } else {
        (None, None)
    };
    if let Some(sub) = &subpath {
        if sub.split('/').any(|p| p == "..") {
            return Err(format!("sous-chemin invalide: {sub}"));
        }
    }
    Ok(ParsedUrl {
        owner,
        repo,
        git_ref,
        subpath,
        ssh,
    })
}

// ---------- scan skills ----------

const SKIP_DIRS: [&str; 8] = [
    ".git",
    "node_modules",
    "target",
    "vendor",
    ".venv",
    "venv",
    "__pycache__",
    ".next",
];

fn find_skill_files(scope: &Path, max_depth: usize) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<PathBuf>) {
        if depth > max_depth {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            if p.is_dir() {
                let name = p.file_name().map(|n| n.to_string_lossy().to_string());
                if let Some(name) = name {
                    if SKIP_DIRS.contains(&name.as_str()) || name.starts_with('.') && name != "." {
                        continue;
                    }
                }
                walk(&p, depth + 1, max_depth, out);
            } else if p.file_name().map(|n| n == "SKILL.md").unwrap_or(false) {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(scope, 0, max_depth, &mut out);
    out.sort();
    out
}

/// Dépendances déclarées par un skill (rapportées, pas stockées: le lock
/// n'a pas de champ pour ça).
fn skill_dependencies(skill_dir: &Path, fm: &[(String, String)]) -> Vec<String> {
    let mut deps: BTreeSet<String> = BTreeSet::new();
    for key in ["dependencies", "requires", "dependency"] {
        if let Some(v) = fm_get(fm, key) {
            for item in v.split(',') {
                let item = item.trim().trim_matches('"').trim_matches('\'');
                if !item.is_empty() {
                    deps.insert(format!("frontmatter {key}: {item}"));
                }
            }
        }
    }
    for cand in [
        skill_dir.join("requirements.txt"),
        skill_dir.join("scripts").join("requirements.txt"),
    ] {
        if let Some(text) = read_text(&cand) {
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') || line.starts_with('-') {
                    continue;
                }
                let name: String = line
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
                    .collect();
                if !name.is_empty() {
                    deps.insert(format!("python: {name} (requirements.txt)"));
                }
            }
        }
    }
    for cand in [
        skill_dir.join("package.json"),
        skill_dir.join("scripts").join("package.json"),
    ] {
        if let Some(text) = read_text(&cand) {
            if let Ok(v) = serde_json::from_str::<Value>(&text) {
                if let Some(obj) = v["dependencies"].as_object() {
                    for k in obj.keys() {
                        deps.insert(format!("npm: {k} (package.json)"));
                    }
                }
            }
        }
    }
    let py = skill_dir.join("pyproject.toml");
    if let Some(text) = read_text(&py) {
        for dep in pyproject_dependencies(&text) {
            deps.insert(format!("python: {dep} (pyproject.toml)"));
        }
    }
    deps.into_iter().collect()
}

// ---------- parsing ciblé pyproject.toml ----------

struct PyProject {
    name: Option<String>,
    version: Option<String>,
    description: Option<String>,
    dependencies: Vec<String>,
}

fn toml_string_value(line: &str) -> Option<String> {
    let (_, v) = line.split_once('=')?;
    let v = v.trim();
    let v = v
        .strip_prefix('"')
        .and_then(|s| s.split('"').next())
        .or_else(|| v.strip_prefix('\'').and_then(|s| s.split('\'').next()))?;
    Some(v.to_string())
}

/// Noms de paquets dans une liste de dépendances PEP 508 / poetry.
fn dep_name(spec: &str) -> String {
    let spec = spec.trim().trim_matches('"').trim_matches('\'');
    spec.chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect::<String>()
        .to_lowercase()
        .replace('_', "-")
}

fn pyproject_dependencies(text: &str) -> Vec<String> {
    parse_pyproject(text).dependencies
}

/// Parsing ciblé, sans crate toml: sections [project] et [tool.poetry],
/// clés name/version/description, dependencies en tableau (éventuellement
/// multi-ligne) ou en table poetry. Suffisant pour détecter un serveur MCP.
fn parse_pyproject(text: &str) -> PyProject {
    let mut out = PyProject {
        name: None,
        version: None,
        description: None,
        dependencies: Vec::new(),
    };
    let mut section = String::new();
    let mut in_deps_array = false;
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if in_deps_array {
            for part in line.split(',') {
                let name = dep_name(part.trim().trim_end_matches(']'));
                if !name.is_empty() && name != "]" {
                    out.dependencies.push(name);
                }
            }
            if line.contains(']') {
                in_deps_array = false;
            }
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line.trim_matches(['[', ']']).trim().to_string();
            continue;
        }
        let in_project = section == "project" || section == "tool.poetry";
        let in_poetry_deps = section == "tool.poetry.dependencies";
        if in_poetry_deps {
            if let Some((k, _)) = line.split_once('=') {
                let name = dep_name(k.trim());
                if !name.is_empty() && name != "python" {
                    out.dependencies.push(name);
                }
            }
            continue;
        }
        if !in_project {
            continue;
        }
        if let Some(rest) = line.strip_prefix("dependencies") {
            let rest = rest.trim_start();
            if let Some(arr) = rest.strip_prefix('=').map(|s| s.trim()) {
                if let Some(inner) = arr.strip_prefix('[') {
                    for part in inner.split(',') {
                        let name = dep_name(part.trim().trim_end_matches(']'));
                        if !name.is_empty() {
                            out.dependencies.push(name);
                        }
                    }
                    if !arr.contains(']') {
                        in_deps_array = true;
                    }
                }
            }
            continue;
        }
        for key in ["name", "version", "description"] {
            if line.starts_with(key)
                && line[key.len()..].trim_start().starts_with('=')
            {
                if let Some(v) = toml_string_value(line) {
                    match key {
                        "name" if out.name.is_none() => out.name = Some(v),
                        "version" if out.version.is_none() => out.version = Some(v),
                        "description" if out.description.is_none() => {
                            out.description = Some(v)
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    out.dependencies.sort();
    out.dependencies.dedup();
    out
}

// ---------- détection MCP ----------

struct McpDetection {
    server: Option<Value>,
    /// Explication si détecté mais non ajoutable (build local requis).
    not_added_reason: Option<String>,
    /// Signal qui a matché, pour le journal.
    signal: String,
}

fn env_example_keys(scope: &Path, root: &Path) -> Vec<String> {
    let mut keys: BTreeSet<String> = BTreeSet::new();
    for dir in [scope, root] {
        for name in [".env.example", ".env.sample", ".env.template"] {
            if let Some(text) = read_text(&dir.join(name)) {
                for line in text.lines() {
                    let line = line.trim().trim_start_matches("export ").trim();
                    if line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                    if let Some((k, _)) = line.split_once('=') {
                        let k = k.trim();
                        if !k.is_empty()
                            && k.chars()
                                .all(|c| c.is_ascii_alphanumeric() || c == '_')
                        {
                            keys.insert(k.to_string());
                        }
                    }
                }
            }
        }
    }
    keys.into_iter().collect()
}

fn make_note(description: &str, owner_repo: &str, sha: &str, env_required: &[String]) -> String {
    let mut note = String::new();
    let desc = description.trim().replace('\n', " ");
    if !desc.is_empty() {
        note.push_str(&desc);
        if !note.ends_with('.') {
            note.push('.');
        }
        note.push(' ');
    }
    let short = &sha[..8.min(sha.len())];
    note.push_str(&format!("Ajouté via gui depuis {owner_repo}@{short}."));
    if !env_required.is_empty() {
        note.push_str(&format!(
            " Variables d'env requises: {}.",
            env_required.join(", ")
        ));
    }
    note
}

fn local_server(
    name: String,
    command: &str,
    args: Vec<String>,
    mut requires: Vec<String>,
    env_defaults: &Map<String, Value>,
    note: String,
) -> Value {
    requires.sort();
    requires.dedup();
    let mut server = json!({
        "name": name,
        "type": "local",
        "command": command,
        "args": args,
        "enabled": true,
        "note": note,
    });
    if !requires.is_empty() {
        server["requires"] = json!(requires);
    }
    if !env_defaults.is_empty() {
        server["env"] = Value::Object(env_defaults.clone());
    }
    server
}

fn detect_mcp(scope: &Path, owner_repo: &str, sha: &str, repo_name: &str) -> McpDetection {
    let none = |signal: &str| McpDetection {
        server: None,
        not_added_reason: None,
        signal: signal.to_string(),
    };

    // a. server.json (manifest registry MCP)
    if let Some(text) = read_text(&scope.join("server.json")) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            let description = v["description"].as_str().unwrap_or("");
            let packages = v["packages"].as_array().cloned().unwrap_or_default();
            for pkg in &packages {
                let registry = pkg["registryType"]
                    .as_str()
                    .or_else(|| pkg["registry_type"].as_str())
                    .unwrap_or("")
                    .to_lowercase();
                let identifier = pkg["identifier"].as_str().unwrap_or("");
                if identifier.is_empty() || (registry != "npm" && registry != "pypi") {
                    continue;
                }
                let version = pkg["version"]
                    .as_str()
                    .or_else(|| v["version"].as_str())
                    .unwrap_or("");
                let mut requires: Vec<String> = Vec::new();
                let mut env_defaults = Map::new();
                let mut env_required: Vec<String> = Vec::new();
                let vars = pkg["environmentVariables"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                for var in &vars {
                    let name = var["name"].as_str().unwrap_or("");
                    if name.is_empty() {
                        continue;
                    }
                    let required = var["isRequired"].as_bool().unwrap_or(false)
                        || var["is_required"].as_bool().unwrap_or(false);
                    let secret = var["isSecret"].as_bool().unwrap_or(false)
                        || var["is_secret"].as_bool().unwrap_or(false);
                    let default = var["default"].as_str().unwrap_or("");
                    if secret {
                        requires.push(format!("env:{name}"));
                        env_required.push(name.to_string());
                    } else if !default.is_empty() {
                        env_defaults.insert(name.to_string(), json!(default));
                    } else if required {
                        requires.push(format!("env:{name}"));
                        env_required.push(name.to_string());
                    }
                }
                let (command, args, runtime) = if registry == "npm" {
                    let spec = if version.is_empty() {
                        identifier.to_string()
                    } else {
                        format!("{identifier}@{version}")
                    };
                    ("npx", vec!["-y".to_string(), spec], "node")
                } else {
                    let spec = if version.is_empty() {
                        identifier.to_string()
                    } else {
                        format!("{identifier}=={version}")
                    };
                    ("uvx", vec![spec], "uv")
                };
                requires.push(runtime.to_string());
                let note = make_note(description, owner_repo, sha, &env_required);
                return McpDetection {
                    server: Some(local_server(
                        server_name(identifier, repo_name),
                        command,
                        args,
                        requires,
                        &env_defaults,
                        note,
                    )),
                    not_added_reason: None,
                    signal: format!("server.json (package {registry} {identifier})"),
                };
            }
            let remotes = v["remotes"].as_array().cloned().unwrap_or_default();
            for remote in &remotes {
                let url = remote["url"].as_str().unwrap_or("");
                if url.starts_with("http") {
                    let raw_name = v["name"].as_str().unwrap_or(repo_name);
                    let note = make_note(description, owner_repo, sha, &[]);
                    return McpDetection {
                        server: Some(json!({
                            "name": server_name(raw_name, repo_name),
                            "type": "remote",
                            "url": url,
                            "args": [],
                            "enabled": true,
                            "note": note,
                        })),
                        not_added_reason: None,
                        signal: "server.json (remote)".to_string(),
                    };
                }
            }
            // server.json présent mais inexploitable: on continue les autres signaux.
        }
    }

    // b. package.json (npm)
    if let Some(text) = read_text(&scope.join("package.json")) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            let mut dep_names: BTreeSet<String> = BTreeSet::new();
            for section in ["dependencies", "devDependencies", "peerDependencies"] {
                if let Some(obj) = v[section].as_object() {
                    dep_names.extend(obj.keys().cloned());
                }
            }
            let name = v["name"].as_str().unwrap_or("");
            let keywords: Vec<String> = v["keywords"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|k| k.as_str().map(|s| s.to_lowercase()))
                        .collect()
                })
                .unwrap_or_default();
            let has_sdk = dep_names.contains("@modelcontextprotocol/sdk")
                || dep_names.iter().any(|d| d == "fastmcp" || d.ends_with("/fastmcp"));
            let name_says_mcp = name.to_lowercase().contains("mcp")
                || keywords.iter().any(|k| k.contains("mcp"));
            if (has_sdk || name_says_mcp) && !name.is_empty() {
                let version = v["version"].as_str().unwrap_or("");
                let spec = if version.is_empty() {
                    name.to_string()
                } else {
                    format!("{name}@{version}")
                };
                let description = v["description"].as_str().unwrap_or("");
                let note = make_note(description, owner_repo, sha, &[]);
                return McpDetection {
                    server: Some(local_server(
                        server_name(name, repo_name),
                        "npx",
                        vec!["-y".to_string(), spec],
                        vec!["node".to_string()],
                        &Map::new(),
                        note,
                    )),
                    not_added_reason: None,
                    signal: if has_sdk {
                        "package.json (dépendance SDK MCP)".to_string()
                    } else {
                        "package.json (name/keywords mcp)".to_string()
                    },
                };
            }
        }
    }

    // c. pyproject.toml (python)
    if let Some(text) = read_text(&scope.join("pyproject.toml")) {
        let py = parse_pyproject(&text);
        let has_mcp = py
            .dependencies
            .iter()
            .any(|d| d == "mcp" || d == "fastmcp" || d.starts_with("mcp-"));
        if has_mcp {
            if let Some(name) = &py.name {
                let spec = match &py.version {
                    Some(version) if !version.is_empty() => format!("{name}=={version}"),
                    _ => name.clone(),
                };
                let note = make_note(
                    py.description.as_deref().unwrap_or(""),
                    owner_repo,
                    sha,
                    &[],
                );
                return McpDetection {
                    server: Some(local_server(
                        server_name(name, repo_name),
                        "uvx",
                        vec![spec],
                        vec!["uv".to_string()],
                        &Map::new(),
                        note,
                    )),
                    not_added_reason: None,
                    signal: "pyproject.toml (dépendance mcp/fastmcp)".to_string(),
                };
            }
        }
    }

    // e. Rust (rmcp) / Go (mcp-go): détecté, build local requis, pas d'ajout.
    if let Some(text) = read_text(&scope.join("Cargo.toml")) {
        if text.contains("rmcp") {
            return McpDetection {
                server: None,
                not_added_reason: Some(
                    "serveur MCP Rust (rmcp) détecté: build local requis, pas ajouté automatiquement. Compile le binaire puis ajoute-le à la main dans data/mcp.json (command = chemin du binaire, requires path:...).".to_string(),
                ),
                signal: "Cargo.toml (rmcp)".to_string(),
            };
        }
    }
    if let Some(text) = read_text(&scope.join("go.mod")) {
        if text.contains("mcp-go") || text.contains("modelcontextprotocol/go-sdk") {
            return McpDetection {
                server: None,
                not_added_reason: Some(
                    "serveur MCP Go (mcp-go) détecté: build local requis, pas ajouté automatiquement. Compile le binaire puis ajoute-le à la main dans data/mcp.json.".to_string(),
                ),
                signal: "go.mod (mcp-go)".to_string(),
            };
        }
    }

    // d. Fallback README (seulement si aucun metadata ci-dessus n'a matché)
    for readme_name in ["README.md", "README.rst", "README.txt", "readme.md"] {
        let Some(text) = read_text(&scope.join(readme_name)) else {
            continue;
        };
        let lower = text.to_lowercase();
        let talks_mcp_server = lower.contains("mcp server")
            || lower.contains("model context protocol")
            || lower.contains("serveur mcp")
            || lower.contains("mcpservers");
        if !talks_mcp_server {
            continue;
        }
        // Snippet mcpServers: "command": "...", "args": [...]
        if lower.contains("mcpservers") {
            if let Some((command, args, env_keys)) = parse_mcpservers_snippet(&text) {
                let mut requires: Vec<String> = Vec::new();
                if command == "npx" || command == "node" {
                    requires.push("node".to_string());
                } else if command == "uvx" || command == "uv" {
                    requires.push("uv".to_string());
                }
                let mut env_required = Vec::new();
                for k in &env_keys {
                    requires.push(format!("env:{k}"));
                    env_required.push(k.clone());
                }
                let pkg_hint = args
                    .iter()
                    .find(|a| !a.starts_with('-'))
                    .cloned()
                    .unwrap_or_else(|| repo_name.to_string());
                let note = make_note("", owner_repo, sha, &env_required);
                return McpDetection {
                    server: Some(local_server(
                        server_name(&pkg_hint, repo_name),
                        &command,
                        args,
                        requires,
                        &Map::new(),
                        note,
                    )),
                    not_added_reason: None,
                    signal: "README (snippet mcpServers)".to_string(),
                };
            }
        }
        // Motifs npx -y <pkg> / uvx <pkg>
        for (cmd, runtime) in [("npx", "node"), ("uvx", "uv")] {
            if let Some(pkg) = find_runner_package(&text, cmd) {
                let args = if cmd == "npx" {
                    vec!["-y".to_string(), pkg.clone()]
                } else {
                    vec![pkg.clone()]
                };
                let note = make_note("", owner_repo, sha, &[]);
                return McpDetection {
                    server: Some(local_server(
                        server_name(&pkg, repo_name),
                        cmd,
                        args,
                        vec![runtime.to_string()],
                        &Map::new(),
                        note,
                    )),
                    not_added_reason: None,
                    signal: format!("README (motif {cmd} <package>)"),
                };
            }
        }
    }

    none("aucun signal MCP")
}

/// Extrait command/args/env-keys d'un snippet "mcpServers" de README.
/// Les valeurs d'env ne sont jamais copiées, seuls les noms de clés.
fn parse_mcpservers_snippet(text: &str) -> Option<(String, Vec<String>, Vec<String>)> {
    fn json_string_after(text: &str, key: &str) -> Option<String> {
        let idx = text.find(key)?;
        let rest = &text[idx + key.len()..];
        let start = rest.find('"')? + 1;
        let end = rest[start..].find('"')? + start;
        Some(rest[start..end].to_string())
    }
    let command = json_string_after(text, "\"command\"")?;
    if command.is_empty() || command.contains(char::is_whitespace) {
        return None;
    }
    let mut args = Vec::new();
    if let Some(idx) = text.find("\"args\"") {
        let rest = &text[idx..];
        if let (Some(open), Some(close)) = (rest.find('['), rest.find(']')) {
            if open < close {
                let inner = &rest[open + 1..close];
                let mut chars = inner.chars().peekable();
                while let Some(c) = chars.next() {
                    if c == '"' {
                        let s: String = chars.by_ref().take_while(|&c| c != '"').collect();
                        args.push(s);
                    }
                }
            }
        }
    }
    let mut env_keys = Vec::new();
    if let Some(idx) = text.find("\"env\"") {
        let rest = &text[idx..];
        if let (Some(open), Some(close)) = (rest.find('{'), rest.find('}')) {
            if open < close {
                let inner = &rest[open + 1..close];
                for part in inner.split(',') {
                    if let Some((k, _)) = part.split_once(':') {
                        let k = k.trim().trim_matches('"');
                        if !k.is_empty()
                            && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        {
                            env_keys.push(k.to_string());
                        }
                    }
                }
            }
        }
    }
    Some((command, args, env_keys))
}

fn find_runner_package(text: &str, cmd: &str) -> Option<String> {
    for line in text.lines() {
        let tokens: Vec<&str> = line
            .split(|c: char| c.is_whitespace() || matches!(c, '`' | '"' | '\'' | '(' | ')'))
            .filter(|t| !t.is_empty())
            .collect();
        for (i, tok) in tokens.iter().enumerate() {
            if *tok != cmd {
                continue;
            }
            let mut j = i + 1;
            if cmd == "npx" {
                // exiger -y/--yes pour éviter les faux positifs ("Node / npx")
                if tokens.get(j).map(|t| *t == "-y" || *t == "--yes") != Some(true) {
                    continue;
                }
                j += 1;
            }
            let pkg = tokens.get(j)?;
            let pkg = pkg.trim_end_matches([',', ';', '.']);
            if pkg.starts_with('-')
                || pkg.contains("://")
                || !pkg
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | '@' | '='))
            {
                continue;
            }
            return Some(pkg.to_string());
        }
    }
    None
}

// ---------- ajout depuis un dossier cloné ----------

#[derive(Default)]
pub struct AddReport {
    pub lines: Vec<String>,
    pub added_skills: Vec<String>,
    pub skipped_skills: Vec<String>,
    pub added_server: Option<String>,
    pub skipped_server: Option<String>,
    pub dependencies: Vec<String>,
}

impl AddReport {
    pub fn summary(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.added_skills.is_empty() {
            parts.push(format!(
                "{} skill(s) ajouté(s): {}",
                self.added_skills.len(),
                self.added_skills.join(", ")
            ));
        }
        if let Some(s) = &self.added_server {
            parts.push(format!("serveur MCP ajouté: {s}"));
        }
        if parts.is_empty() {
            "rien ajouté (voir journal)".to_string()
        } else {
            format!(
                "{} — local seulement, Installer puis Sync quand tu veux",
                parts.join(" ; ")
            )
        }
    }
}

/// Détecte skills + MCP dans `clone_root` (limité à `subpath` si donné) et
/// écrit les entrées dans le repo cible. Écriture locale seulement.
pub fn add_from_dir(
    clone_root: &Path,
    subpath: Option<&str>,
    owner_repo: &str,
    sha: &str,
    target_repo: &Path,
) -> Result<AddReport, String> {
    let scope = match subpath {
        Some(sub) if !sub.is_empty() => clone_root.join(sub),
        _ => clone_root.to_path_buf(),
    };
    if !scope.is_dir() {
        return Err(format!(
            "sous-dossier introuvable dans le repo cloné: {}",
            subpath.unwrap_or(".")
        ));
    }
    let repo_name = owner_repo.rsplit('/').next().unwrap_or(owner_repo);
    let mut report = AddReport::default();

    // --- skills ---
    let skill_files = find_skill_files(&scope, 5);
    let license = detect_license(&[clone_root, &scope]);
    for skill_md in &skill_files {
        let skill_dir = skill_md.parent().unwrap_or(&scope);
        let text = read_text(skill_md).unwrap_or_default();
        let fm = parse_frontmatter(&text);
        let fallback = if skill_dir == scope.as_path() {
            repo_name.to_string()
        } else {
            skill_dir
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| repo_name.to_string())
        };
        let id = sanitize_id(fm_get(&fm, "name").unwrap_or(&fallback));
        if id.is_empty() {
            report
                .lines
                .push(format!("skill ignoré (id vide): {}", skill_md.display()));
            continue;
        }
        let rel = skill_dir
            .strip_prefix(clone_root)
            .unwrap_or(skill_dir)
            .to_string_lossy()
            .replace('\\', "/");
        let rel = if rel.is_empty() { ".".to_string() } else { rel };
        let deps = skill_dependencies(skill_dir, &fm);
        for d in &deps {
            report.dependencies.push(format!("skill {id}: {d}"));
        }
        let pinned = PinnedSkill {
            id: id.clone(),
            repo: owner_repo.to_string(),
            commit: sha.to_string(),
            path: rel.clone(),
            license: license.clone(),
        };
        match add_pinned(target_repo, &pinned) {
            Ok(()) => {
                report.lines.push(format!(
                    "skill ajouté: {id} ({owner_repo}@{rel}, licence {license})"
                ));
                report.added_skills.push(id);
            }
            Err(e) if e.starts_with("doublon") => {
                report.lines.push(format!("skill sauté (doublon): {id}"));
                report.skipped_skills.push(id);
            }
            Err(e) => return Err(e),
        }
    }

    // --- MCP ---
    let detection = detect_mcp(&scope, owner_repo, sha, repo_name);
    if let Some(reason) = &detection.not_added_reason {
        report.lines.push(reason.clone());
    }
    if let Some(mut server) = detection.server {
        // Dépendances env depuis .env.example (noms seulement).
        let env_keys = env_example_keys(&scope, clone_root);
        if server["type"].as_str() == Some("local") && !env_keys.is_empty() {
            let mut requires: Vec<String> = server["requires"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let mut added_env: Vec<String> = Vec::new();
            for k in &env_keys {
                let req = format!("env:{k}");
                let already_env = server["env"].get(k).is_some();
                if !already_env && !requires.contains(&req) {
                    requires.push(req);
                    added_env.push(k.clone());
                }
            }
            if !added_env.is_empty() {
                requires.sort();
                requires.dedup();
                server["requires"] = json!(requires);
                let note = server["note"].as_str().unwrap_or("").to_string();
                server["note"] = json!(format!(
                    "{note} Variables d'env requises (.env.example): {}.",
                    added_env.join(", ")
                ));
                for k in &added_env {
                    report.dependencies.push(format!("mcp: env:{k}"));
                }
            }
        }
        if let Some(reqs) = server["requires"].as_array() {
            for r in reqs.iter().filter_map(|x| x.as_str()) {
                report.dependencies.push(format!("mcp: requires {r}"));
            }
        }
        let name = server["name"].as_str().unwrap_or("").to_string();
        let mut mcp = load_mcp(target_repo)?;
        match mcp_add(&mut mcp, server) {
            Ok(()) => {
                save_mcp(target_repo, &mcp)?;
                report.lines.push(format!(
                    "serveur MCP ajouté: {name} (signal: {})",
                    detection.signal
                ));
                report.added_server = Some(name);
            }
            Err(e) if e.starts_with("doublon") => {
                report
                    .lines
                    .push(format!("serveur MCP sauté (doublon): {name}"));
                report.skipped_server = Some(name);
            }
            Err(e) => return Err(e),
        }
    }

    if report.added_skills.is_empty()
        && report.skipped_skills.is_empty()
        && report.added_server.is_none()
        && report.skipped_server.is_none()
        && detection.not_added_reason.is_none()
    {
        report.lines.push(
            "ni skill ni serveur MCP détecté, rien écrit. Signaux cherchés: SKILL.md (profondeur 5), server.json, package.json (@modelcontextprotocol/sdk, fastmcp, name/keywords mcp), pyproject.toml (mcp/fastmcp), Cargo.toml (rmcp), go.mod (mcp-go), README (snippet mcpServers, npx -y <pkg>, uvx <pkg>).".to_string(),
        );
    }
    report.dependencies.sort();
    report.dependencies.dedup();
    if !report.dependencies.is_empty() {
        report.lines.push("dépendances détectées:".to_string());
        for d in &report.dependencies {
            report.lines.push(format!("  - {d}"));
        }
    }
    report.lines.push(report.summary());
    Ok(report)
}

fn unique_temp_dir() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "agent-stack-gui-{}-{nanos}",
        std::process::id()
    ))
}

/// Clone shallow du repo GitHub dans un temp système, détection, ajout local,
/// nettoyage du temp. Aucun commit/push/install.
pub fn clone_and_add(url_input: &str, target_repo: &Path) -> Result<AddReport, String> {
    let parsed = parse_github_url(url_input)?;
    let owner_repo = format!("{}/{}", parsed.owner, parsed.repo);
    let clone_url = if parsed.ssh {
        format!("git@github.com:{owner_repo}.git")
    } else {
        format!("https://github.com/{owner_repo}.git")
    };
    let tmp = unique_temp_dir();
    let dest = tmp.join("repo");
    std::fs::create_dir_all(&tmp).map_err(|e| format!("créer le dossier temp: {e}"))?;
    let result = (|| -> Result<AddReport, String> {
        let mut cmd = Command::new("git");
        cmd.args(["clone", "--depth", "1"]);
        if let Some(git_ref) = &parsed.git_ref {
            cmd.args(["--branch", git_ref]);
        }
        cmd.arg(&clone_url).arg(&dest);
        cmd.env("GIT_TERMINAL_PROMPT", "0");
        let out = cmd.output().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "git introuvable dans le PATH: installe git pour utiliser Ajouter/Sync"
                    .to_string()
            } else {
                format!("lancer git clone: {e}")
            }
        })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let tail: Vec<&str> = stderr.lines().rev().take(4).collect();
            return Err(format!(
                "git clone a échoué pour {owner_repo}: {}",
                tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
            ));
        }
        let head = Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&dest)
            .output()
            .map_err(|e| format!("git rev-parse: {e}"))?;
        if !head.status.success() {
            return Err("impossible de lire le commit HEAD du clone".into());
        }
        let sha = String::from_utf8_lossy(&head.stdout).trim().to_string();
        let mut report = add_from_dir(
            &dest,
            parsed.subpath.as_deref(),
            &owner_repo,
            &sha,
            target_repo,
        )?;
        report.lines.insert(
            0,
            format!(
                "cloné {owner_repo}@{}{}",
                &sha[..8.min(sha.len())],
                parsed
                    .subpath
                    .as_ref()
                    .map(|s| format!(" (sous-dossier {s})"))
                    .unwrap_or_default()
            ),
        );
        Ok(report)
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

// ---------- exécution de commandes streamée ----------

/// Lance une commande dans `cwd`, streame stdout+stderr ligne par ligne via
/// `emit`, retourne true si exit 0.
fn run_streamed(
    cwd: &Path,
    argv: &[String],
    emit: &mut dyn FnMut(String),
) -> bool {
    emit(format!("$ {}", argv.join(" ")));
    let child = Command::new(&argv[0])
        .args(&argv[1..])
        .current_dir(cwd)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            emit(format!("impossible de lancer {}: {e}", argv[0]));
            return false;
        }
    };
    let (tx, rx) = channel::<String>();
    let mut readers = Vec::new();
    if let Some(out) = child.stdout.take() {
        let tx2 = tx.clone();
        readers.push(std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                let _ = tx2.send(line);
            }
        }));
    }
    if let Some(err) = child.stderr.take() {
        let tx2 = tx.clone();
        readers.push(std::thread::spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                let _ = tx2.send(line);
            }
        }));
    }
    drop(tx);
    for line in rx {
        emit(line);
    }
    for r in readers {
        let _ = r.join();
    }
    match child.wait() {
        Ok(s) if s.success() => true,
        Ok(s) => {
            emit(format!("[exit {}]", s.code().unwrap_or(-1)));
            false
        }
        Err(e) => {
            emit(format!("attente du processus échouée: {e}"));
            false
        }
    }
}

fn capture(repo: &Path, argv: &[&str]) -> Result<String, String> {
    let out = Command::new(argv[0])
        .args(&argv[1..])
        .current_dir(repo)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                format!("{} introuvable dans le PATH", argv[0])
            } else {
                format!("lancer {}: {e}", argv[0])
            }
        })?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(format!(
            "{} {} a échoué: {}",
            argv[0],
            argv[1..].join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn script_argv(script: &str) -> Vec<String> {
    // install.sh/verify.sh: exécution directe sur Unix, via bash sur Windows
    // (WSL ou Git Bash requis, documenté dans le README).
    if cfg!(windows) {
        vec!["bash".to_string(), script.to_string()]
    } else {
        vec![format!("./{script}")]
    }
}

/// Bouton Installer: ./install.sh (tout, tous les harnesses), puis
/// ./verify.sh seulement si l'install réussit.
pub fn run_install(repo: &Path, emit: &mut dyn FnMut(String)) -> String {
    if !repo.join("install.sh").is_file() {
        let msg = format!(
            "install.sh introuvable dans {}: ce dossier est-il bien le repo agent-stack?",
            repo.display()
        );
        emit(msg.clone());
        return msg;
    }
    if !run_streamed(repo, &script_argv("install.sh"), emit) {
        return "install échouée (voir journal), verify non lancé".to_string();
    }
    if repo.join("verify.sh").is_file() && !run_streamed(repo, &script_argv("verify.sh"), emit) {
        return "install OK mais verify a signalé des problèmes (voir journal)".to_string();
    }
    "install terminée dans tous les harnesses".to_string()
}

// ---------- Sync ----------

#[derive(Clone, Debug, PartialEq)]
pub enum SyncDecision {
    UpToDate,
    Pull,
    Push,
    Blocked(String),
}

/// Décision pure: que faire par rapport à origin/main.
/// - derrière seulement, fichiers gérés propres -> Pull
/// - devant, ou fichiers gérés modifiés -> Push (commit data/ + skills/)
/// - divergé, ou derrière + modifications gérées -> Blocked (rien, jamais
///   de force, jamais de stash auto)
pub fn decide_sync(ahead: u32, behind: u32, managed_dirty: bool) -> SyncDecision {
    if ahead > 0 && behind > 0 {
        SyncDecision::Blocked(format!(
            "divergé: {ahead} commit(s) devant, {behind} derrière origin/main. Rien fait: résous à la main (rebase/merge), la GUI ne force jamais."
        ))
    } else if behind > 0 && managed_dirty {
        SyncDecision::Blocked(format!(
            "{behind} commit(s) derrière origin/main mais data/ ou skills/ ont des modifications locales. Rien fait: commit ou mets de côté à la main, pas de stash auto."
        ))
    } else if behind > 0 {
        SyncDecision::Pull
    } else if ahead > 0 || managed_dirty {
        SyncDecision::Push
    } else {
        SyncDecision::UpToDate
    }
}

fn is_managed_path(path: &str) -> bool {
    path == "data"
        || path == "skills"
        || path.starts_with("data/")
        || path.starts_with("skills/")
}

/// Bouton Sync: fetch, décision, pull --ff-only ou commit géré + push.
pub fn run_sync(repo: &Path, emit: &mut dyn FnMut(String)) -> String {
    let branch = match capture(repo, &["git", "branch", "--show-current"]) {
        Ok(b) => b.trim().to_string(),
        Err(e) => {
            emit(e.clone());
            return e;
        }
    };
    if branch != "main" {
        let msg = format!(
            "branche actuelle \"{branch}\": Sync ne gère que main <-> origin/main, rien fait."
        );
        emit(msg.clone());
        return msg;
    }
    if !run_streamed(
        repo,
        &["git".into(), "fetch".into(), "origin".into()],
        emit,
    ) {
        return "git fetch origin a échoué (voir journal), rien fait".to_string();
    }
    let counts = match capture(
        repo,
        &[
            "git",
            "rev-list",
            "--left-right",
            "--count",
            "HEAD...origin/main",
        ],
    ) {
        Ok(c) => c,
        Err(e) => {
            emit(format!("origin/main introuvable? {e}"));
            return "origin/main introuvable, rien fait".to_string();
        }
    };
    let mut nums = counts.split_whitespace().filter_map(|n| n.parse::<u32>().ok());
    let ahead = nums.next().unwrap_or(0);
    let behind = nums.next().unwrap_or(0);

    let status = capture(
        repo,
        &["git", "status", "--porcelain=v1", "--untracked-files=all"],
    )
    .unwrap_or_default();
    let mut managed_dirty = false;
    let mut other_dirty: Vec<String> = Vec::new();
    for line in status.lines() {
        if line.len() < 4 {
            continue;
        }
        let mut path = line[3..].trim().trim_matches('"').to_string();
        if let Some((_, new)) = path.split_once(" -> ") {
            path = new.trim().trim_matches('"').to_string();
        }
        if is_managed_path(&path) {
            managed_dirty = true;
        } else {
            other_dirty.push(path);
        }
    }
    emit(format!(
        "état: {ahead} devant, {behind} derrière origin/main; fichiers gérés (data/, skills/) {}",
        if managed_dirty { "modifiés" } else { "propres" }
    ));
    if !other_dirty.is_empty() {
        emit(format!(
            "fichiers modifiés hors data/skills (non commités par Sync): {}",
            other_dirty.join(", ")
        ));
    }

    match decide_sync(ahead, behind, managed_dirty) {
        SyncDecision::UpToDate => {
            let msg = "déjà à jour avec origin/main, rien à faire".to_string();
            emit(msg.clone());
            msg
        }
        SyncDecision::Blocked(reason) => {
            emit(reason.clone());
            reason
        }
        SyncDecision::Pull => {
            if run_streamed(
                repo,
                &[
                    "git".into(),
                    "pull".into(),
                    "--ff-only".into(),
                    "origin".into(),
                    "main".into(),
                ],
                emit,
            ) {
                "pull --ff-only terminé: repo à jour avec origin/main".to_string()
            } else {
                "pull --ff-only a échoué (voir journal), rien d'autre tenté".to_string()
            }
        }
        SyncDecision::Push => {
            if managed_dirty {
                if !run_streamed(
                    repo,
                    &[
                        "git".into(),
                        "add".into(),
                        "--".into(),
                        "data".into(),
                        "skills".into(),
                    ],
                    emit,
                ) {
                    return "git add a échoué, rien commité".to_string();
                }
                // commit seulement s'il y a quelque chose de stagé
                let staged = Command::new("git")
                    .args(["diff", "--cached", "--quiet"])
                    .current_dir(repo)
                    .status()
                    .map(|s| !s.success())
                    .unwrap_or(false);
                if staged
                    && !run_streamed(
                        repo,
                        &[
                            "git".into(),
                            "commit".into(),
                            "-m".into(),
                            "agent-stack: sync via gui".into(),
                        ],
                        emit,
                    )
                {
                    return "git commit a échoué (voir journal), push non tenté".to_string();
                }
            }
            if run_streamed(
                repo,
                &["git".into(), "push".into(), "origin".into(), "main".into()],
                emit,
            ) {
                "push terminé: origin/main à jour".to_string()
            } else {
                "push a échoué (voir journal)".to_string()
            }
        }
    }
}

// ---------- selftest ----------

fn write_fixture(base: &Path, rel: &str, content: &str) -> Result<(), String> {
    let p = base.join(rel);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, content).map_err(|e| e.to_string())
}

fn check(cond: bool, what: &str) -> Result<(), String> {
    if cond {
        Ok(())
    } else {
        Err(format!("selftest: échec: {what}"))
    }
}

fn selftest(repo: &Path) -> i32 {
    match selftest_inner(repo) {
        Ok(()) => {
            println!("SELFTEST OK");
            0
        }
        Err(e) => {
            println!("SELFTEST FAIL: {e}");
            1
        }
    }
}

fn selftest_inner(repo: &Path) -> Result<(), String> {
    // --- tests existants sur la fixture fournie (copie, jamais le vrai repo) ---
    let pinned = load_pinned(repo)?;
    let local = load_bundled(repo);
    let mut mcp = load_mcp(repo)?;
    let n_servers = mcp["servers"].as_array().map(|a| a.len()).unwrap_or(0);
    println!(
        "pinned={} local={} mcp_servers={}",
        pinned.len(),
        local.len(),
        n_servers
    );
    if n_servers == 0 {
        return Err("la fixture doit contenir au moins un serveur MCP".into());
    }
    add_pinned(
        repo,
        &PinnedSkill {
            id: "selftest-skill".into(),
            repo: "example/skills".into(),
            commit: "0123456789abcdef0123456789abcdef01234567".into(),
            path: ".".into(),
            license: "MIT".into(),
        },
    )?;
    check(
        load_pinned(repo)?.iter().any(|p| p.id == "selftest-skill"),
        "pinned ajouté introuvable",
    )?;
    check(
        add_pinned(
            repo,
            &PinnedSkill {
                id: "selftest-skill".into(),
                repo: "example/skills".into(),
                commit: "abc".into(),
                path: ".".into(),
                license: "MIT".into(),
            },
        )
        .is_err(),
        "doublon pinned accepté",
    )?;
    remove_pinned(repo, "selftest-skill")?;
    check(
        !load_pinned(repo)?.iter().any(|p| p.id == "selftest-skill"),
        "pinned supprimé toujours présent",
    )?;
    add_local(repo, "selftest-local", "Selftest local skill")?;
    check(
        repo.join("skills/selftest-local/SKILL.md").exists(),
        "SKILL.md local non créé",
    )?;
    check(
        load_bundled(repo).iter().any(|l| l.id == "selftest-local"),
        "skill local non chargé",
    )?;
    let first = mcp["servers"][0]["name"].as_str().unwrap_or("").to_string();
    let was = mcp["servers"][0]["enabled"].as_bool().unwrap_or(true);
    mcp_toggle(&mut mcp, &first, !was)?;
    save_mcp(repo, &mcp)?;
    let reloaded = load_mcp(repo)?;
    check(
        reloaded["servers"][0]["enabled"].as_bool() == Some(!was),
        "toggle non persisté",
    )?;
    let mut mcp = reloaded;
    mcp_toggle(&mut mcp, &first, was)?;
    mcp_add(
        &mut mcp,
        json!({"name":"selftest-mcp","type":"remote","url":"https://example.invalid/mcp","note":"selftest","enabled":true}),
    )?;
    save_mcp(repo, &mcp)?;
    check(
        load_mcp(repo)?["servers"]
            .as_array()
            .map(|a| a.iter().any(|s| s["name"].as_str() == Some("selftest-mcp")))
            .unwrap_or(false),
        "serveur MCP ajouté introuvable",
    )?;
    let mut mcp = load_mcp(repo)?;
    mcp_remove(&mut mcp, "selftest-mcp")?;
    save_mcp(repo, &mcp)?;
    check(
        !load_mcp(repo)?["servers"]
            .as_array()
            .map(|a| a.iter().any(|s| s["name"].as_str() == Some("selftest-mcp")))
            .unwrap_or(false),
        "serveur MCP supprimé toujours présent",
    )?;
    println!("base add/remove/toggle: OK");

    // --- décision Sync (fonction pure) ---
    check(decide_sync(0, 0, false) == SyncDecision::UpToDate, "sync up-to-date")?;
    check(decide_sync(0, 3, false) == SyncDecision::Pull, "sync behind -> pull")?;
    check(decide_sync(2, 0, false) == SyncDecision::Push, "sync ahead -> push")?;
    check(decide_sync(0, 0, true) == SyncDecision::Push, "sync dirty géré -> push")?;
    check(
        matches!(decide_sync(1, 1, false), SyncDecision::Blocked(_)),
        "sync divergé -> bloqué",
    )?;
    check(
        matches!(decide_sync(0, 2, true), SyncDecision::Blocked(_)),
        "sync behind + dirty géré -> bloqué",
    )?;
    println!("décision sync (6 cas): OK");

    // --- parsing URL ---
    let p = parse_github_url("https://github.com/owner/repo")?;
    check(p.owner == "owner" && p.repo == "repo" && p.git_ref.is_none(), "url https")?;
    let p = parse_github_url("https://github.com/owner/repo.git")?;
    check(p.repo == "repo", "url .git")?;
    let p = parse_github_url("https://github.com/owner/repo/tree/main/skills/foo")?;
    check(
        p.git_ref.as_deref() == Some("main") && p.subpath.as_deref() == Some("skills/foo"),
        "url tree/ref/path",
    )?;
    let p = parse_github_url("git@github.com:owner/repo.git")?;
    check(p.ssh && p.repo == "repo", "url ssh")?;
    let p = parse_github_url("owner/repo")?;
    check(p.owner == "owner" && p.repo == "repo", "url raccourci")?;
    check(parse_github_url("https://example.com/owner/repo").is_err(), "url non-github refusée")?;
    check(parse_github_url("https://github.com/owner").is_err(), "url incomplète refusée")?;
    check(parse_github_url("").is_err(), "url vide refusée")?;
    println!("parsing URL: OK");

    // --- détection sur fixtures locales (sans réseau) ---
    let base = unique_temp_dir().join("selftest");
    let target = base.join("target");
    write_fixture(
        &target,
        "data/skills.lock.tsv",
        "# fixture\ndeja-la\tacme/deja\t1111111111111111111111111111111111111111\t.\tMIT\n",
    )?;
    write_fixture(
        &target,
        "data/mcp.json",
        "{\n  \"_comment\": \"fixture\",\n  \"servers\": [\n    {\"name\": \"existant\", \"type\": \"remote\", \"url\": \"https://example.invalid/mcp\", \"enabled\": true, \"note\": \"x\", \"champ_inconnu\": {\"a\": 1}, \"overrides\": {\"codex\": {\"enabled\": false}}}\n  ]\n}\n",
    )?;
    write_fixture(
        &target,
        "skills/local-existant/SKILL.md",
        "---\nname: local-existant\ndescription: local\n---\n",
    )?;
    let sha = "0123456789abcdef0123456789abcdef01234567";

    // 1. skill unique à la racine + licence MIT + dépendances
    let src = base.join("src-skill");
    write_fixture(
        &src,
        "SKILL.md",
        "---\nname: Mon Skill\ndescription: fait des trucs\ndependencies: [git, ripgrep]\n---\n# Mon Skill\n",
    )?;
    write_fixture(&src, "LICENSE", "MIT License\n\nPermission is hereby granted, free of charge, to any person\n")?;
    write_fixture(&src, "scripts/requirements.txt", "requests>=2.0\n# commentaire\npyyaml\n")?;
    let r = add_from_dir(&src, None, "acme/mon-skill", sha, &target)?;
    check(r.added_skills == vec!["mon-skill".to_string()], "skill unique ajouté")?;
    check(
        r.dependencies.iter().any(|d| d.contains("requests")),
        "dépendance requirements rapportée",
    )?;
    let pinned = load_pinned(&target)?;
    let entry = pinned.iter().find(|p| p.id == "mon-skill").ok_or("entrée mon-skill absente")?;
    check(entry.path == "." && entry.license == "MIT" && entry.commit == sha, "entrée pinned correcte")?;

    // doublon: ré-ajouter le même skill = sauté, pas d'échec
    let r = add_from_dir(&src, None, "acme/mon-skill", sha, &target)?;
    check(r.added_skills.is_empty() && r.skipped_skills.len() == 1, "doublon skill sauté")?;

    // 2. multi-skills, licence Apache, un sans frontmatter name
    let src = base.join("src-multi");
    write_fixture(&src, "skills/alpha/SKILL.md", "---\nname: alpha\ndescription: a\n---\n")?;
    write_fixture(&src, "skills/beta-thing/SKILL.md", "# Beta\npas de frontmatter\n")?;
    write_fixture(&src, "LICENSE.txt", "Apache License\nVersion 2.0, January 2004\n")?;
    write_fixture(&src, "node_modules/fake/SKILL.md", "---\nname: fake\n---\n")?;
    let r = add_from_dir(&src, None, "acme/multi", sha, &target)?;
    check(r.added_skills.len() == 2, "multi-skills: 2 ajoutés, node_modules ignoré")?;
    let pinned = load_pinned(&target)?;
    let beta = pinned.iter().find(|p| p.id == "beta-thing").ok_or("beta absent")?;
    check(beta.path == "skills/beta-thing" && beta.license == "Apache-2.0", "beta path/licence")?;

    // sous-dossier ciblé: seul alpha, déjà présent -> sauté, beta non revu
    let r = add_from_dir(&src, Some("skills/alpha"), "acme/multi", sha, &target)?;
    check(r.skipped_skills == vec!["alpha".to_string()], "sous-dossier limité")?;

    // 3. MCP npm via package.json + .env.example
    let src = base.join("src-npm");
    write_fixture(
        &src,
        "package.json",
        "{\"name\": \"@acme/cool-mcp\", \"version\": \"1.2.3\", \"description\": \"Cool server\", \"dependencies\": {\"@modelcontextprotocol/sdk\": \"^1.0.0\"}}",
    )?;
    write_fixture(&src, ".env.example", "COOL_API_KEY=\n# COOL_DEBUG=\nCOOL_REGION=eu\n")?;
    let r = add_from_dir(&src, None, "acme/cool-mcp", sha, &target)?;
    check(r.added_server.as_deref() == Some("cool"), "serveur npm ajouté, nom nettoyé")?;
    let mcp = load_mcp(&target)?;
    let srv = mcp["servers"].as_array().unwrap().iter().find(|s| s["name"] == "cool").ok_or("cool absent")?;
    check(srv["command"] == "npx" && srv["args"] == json!(["-y", "@acme/cool-mcp@1.2.3"]), "args npx épinglés")?;
    let reqs: Vec<&str> = srv["requires"].as_array().unwrap().iter().filter_map(|x| x.as_str()).collect();
    check(reqs.contains(&"node") && reqs.contains(&"env:COOL_API_KEY") && reqs.contains(&"env:COOL_REGION"), "requires node + env .env.example")?;
    // champs inconnus/overrides du serveur existant préservés
    let existant = mcp["servers"].as_array().unwrap().iter().find(|s| s["name"] == "existant").ok_or("existant absent")?;
    check(existant["champ_inconnu"]["a"] == 1 && existant["overrides"]["codex"]["enabled"] == false, "champs inconnus préservés")?;
    // doublon serveur sauté
    let r = add_from_dir(&src, None, "acme/cool-mcp", sha, &target)?;
    check(r.added_server.is_none() && r.skipped_server.as_deref() == Some("cool"), "doublon serveur sauté")?;

    // 4. MCP python via pyproject.toml
    let src = base.join("src-py");
    write_fixture(
        &src,
        "pyproject.toml",
        "[project]\nname = \"py-tools-mcp\"\nversion = \"0.4.0\"\ndescription = \"Python tools\"\ndependencies = [\n    \"fastmcp>=2.0\",\n    \"httpx\",\n]\n",
    )?;
    let r = add_from_dir(&src, None, "acme/py-tools-mcp", sha, &target)?;
    check(r.added_server.as_deref() == Some("py-tools"), "serveur python ajouté")?;
    let mcp = load_mcp(&target)?;
    let srv = mcp["servers"].as_array().unwrap().iter().find(|s| s["name"] == "py-tools").ok_or("py-tools absent")?;
    check(srv["command"] == "uvx" && srv["args"] == json!(["py-tools-mcp==0.4.0"]), "args uvx épinglés")?;

    // 5. server.json: package npm, env secret requis + défaut non secret
    let src = base.join("src-registry");
    write_fixture(
        &src,
        "server.json",
        "{\"name\": \"io.github.acme/weather\", \"description\": \"Weather\", \"version\": \"2.0.0\", \"packages\": [{\"registryType\": \"npm\", \"identifier\": \"@acme/weather-mcp\", \"version\": \"2.0.0\", \"environmentVariables\": [{\"name\": \"WEATHER_KEY\", \"isRequired\": true, \"isSecret\": true}, {\"name\": \"WEATHER_UNITS\", \"default\": \"metric\"}]}]}",
    )?;
    let r = add_from_dir(&src, None, "acme/weather-mcp", sha, &target)?;
    check(r.added_server.as_deref() == Some("weather"), "serveur server.json ajouté")?;
    let mcp = load_mcp(&target)?;
    let srv = mcp["servers"].as_array().unwrap().iter().find(|s| s["name"] == "weather").ok_or("weather absent")?;
    let reqs: Vec<&str> = srv["requires"].as_array().unwrap().iter().filter_map(|x| x.as_str()).collect();
    check(reqs.contains(&"env:WEATHER_KEY") && reqs.contains(&"node"), "server.json requires env secret")?;
    check(srv["env"]["WEATHER_UNITS"] == "metric", "server.json défaut non secret en env")?;

    // 5b. server.json remote seul
    let src = base.join("src-remote");
    write_fixture(
        &src,
        "server.json",
        "{\"name\": \"io.github.acme/hosted\", \"description\": \"Hosted\", \"remotes\": [{\"type\": \"streamable-http\", \"url\": \"https://mcp.example.com/mcp\"}]}",
    )?;
    let r = add_from_dir(&src, None, "acme/hosted", sha, &target)?;
    check(r.added_server.as_deref() == Some("hosted"), "serveur remote ajouté")?;
    let mcp = load_mcp(&target)?;
    let srv = mcp["servers"].as_array().unwrap().iter().find(|s| s["name"] == "hosted").ok_or("hosted absent")?;
    check(srv["type"] == "remote" && srv["url"] == "https://mcp.example.com/mcp", "remote url")?;

    // 6. skill + MCP dans le même repo: les deux
    let src = base.join("src-both");
    write_fixture(&src, "SKILL.md", "---\nname: both-skill\ndescription: x\n---\n")?;
    write_fixture(
        &src,
        "package.json",
        "{\"name\": \"both-mcp\", \"version\": \"0.1.0\", \"keywords\": [\"mcp\", \"tools\"]}",
    )?;
    let r = add_from_dir(&src, None, "acme/both", sha, &target)?;
    check(
        r.added_skills == vec!["both-skill".to_string()] && r.added_server.as_deref() == Some("both"),
        "skill + MCP ajoutés ensemble",
    )?;

    // 7. ni skill ni MCP: rien écrit
    let before_pinned = load_pinned(&target)?.len();
    let before_servers = load_mcp(&target)?["servers"].as_array().unwrap().len();
    let src = base.join("src-neither");
    write_fixture(&src, "README.md", "# Un projet quelconque\nRien à voir.\n")?;
    write_fixture(&src, "package.json", "{\"name\": \"plain-lib\", \"version\": \"1.0.0\"}")?;
    let r = add_from_dir(&src, None, "acme/plain", sha, &target)?;
    check(r.added_skills.is_empty() && r.added_server.is_none(), "ni l'un ni l'autre: rien ajouté")?;
    check(
        load_pinned(&target)?.len() == before_pinned
            && load_mcp(&target)?["servers"].as_array().unwrap().len() == before_servers,
        "ni l'un ni l'autre: fichiers inchangés",
    )?;
    check(
        r.lines
            .iter()
            .any(|l| l.to_lowercase().contains("signaux cherchés")),
        "ni l'un ni l'autre: explication dans le journal",
    )?;

    // 8. Rust rmcp: détecté, pas ajouté, expliqué
    let src = base.join("src-rust");
    write_fixture(
        &src,
        "Cargo.toml",
        "[package]\nname = \"rusty-mcp\"\nversion = \"0.1.0\"\n[dependencies]\nrmcp = \"0.1\"\n",
    )?;
    let r = add_from_dir(&src, None, "acme/rusty-mcp", sha, &target)?;
    check(r.added_server.is_none(), "rmcp non ajouté")?;
    check(
        r.lines.iter().any(|l| l.contains("build local requis")),
        "rmcp expliqué",
    )?;

    // 9. fallback README snippet mcpServers
    let src = base.join("src-readme");
    write_fixture(
        &src,
        "README.md",
        "# Readme MCP server\n\n```json\n{\"mcpServers\": {\"readme\": {\"command\": \"npx\", \"args\": [\"-y\", \"readme-mcp@3.0.0\"], \"env\": {\"README_TOKEN\": \"...\"}}}}\n```\n",
    )?;
    let r = add_from_dir(&src, None, "acme/readme-mcp", sha, &target)?;
    check(r.added_server.as_deref() == Some("readme"), "fallback README ajouté")?;
    let mcp = load_mcp(&target)?;
    let srv = mcp["servers"].as_array().unwrap().iter().find(|s| s["name"] == "readme").ok_or("readme absent")?;
    let reqs: Vec<&str> = srv["requires"].as_array().unwrap().iter().filter_map(|x| x.as_str()).collect();
    check(reqs.contains(&"env:README_TOKEN") && srv.get("env").is_none(), "README env: nom seulement, valeur jamais copiée")?;

    let _ = std::fs::remove_dir_all(&base);
    println!("détection fixtures (skill, multi, npm, python, server.json, remote, both, neither, rmcp, README, doublons): OK");
    Ok(())
}

// ---------- GUI ----------

enum JobMsg {
    Line(String),
    Done { summary: String, clear_url: bool },
}

enum Action {
    RemovePinned(String),
    ToggleMcp(String, bool),
    RemoveMcp(String),
}

struct App {
    repo_input: String,
    repo: PathBuf,
    pinned: Vec<PinnedSkill>,
    local: Vec<LocalSkill>,
    mcp: Value,
    load_error: Option<String>,
    git_state: String,
    status: String,
    log: String,
    rx: Option<Receiver<JobMsg>>,
    job_label: String,
    url_input: String,
    search: String,
}

impl App {
    fn new() -> Self {
        let repo = find_repo();
        let mut app = App {
            repo_input: repo.to_string_lossy().to_string(),
            repo,
            pinned: Vec::new(),
            local: Vec::new(),
            mcp: json!({"servers": []}),
            load_error: None,
            git_state: String::new(),
            status: String::new(),
            log: String::new(),
            rx: None,
            job_label: String::new(),
            url_input: String::new(),
            search: String::new(),
        };
        app.reload();
        app
    }

    fn log(&mut self, s: &str) {
        self.log.push_str(s);
        if !s.ends_with('\n') {
            self.log.push('\n');
        }
    }

    fn fail(&mut self, e: String) {
        self.status = e.clone();
        self.log(&format!("erreur: {e}"));
    }

    fn reload(&mut self) {
        self.repo = expand_home(&self.repo_input);
        self.load_error = None;
        match load_pinned(&self.repo) {
            Ok(p) => self.pinned = p,
            Err(e) => {
                self.pinned.clear();
                self.load_error = Some(e);
            }
        }
        self.local = load_bundled(&self.repo);
        match load_mcp(&self.repo) {
            Ok(v) => self.mcp = v,
            Err(e) => {
                self.mcp = json!({"servers": []});
                if self.load_error.is_none() {
                    self.load_error = Some(e);
                }
            }
        }
        self.git_state = git_header(&self.repo);
        if let Some(e) = &self.load_error {
            let e = e.clone();
            self.fail(format!(
                "repo illisible ({e}). Chemin attendu: un dossier contenant data/skills.lock.tsv et data/mcp.json."
            ));
        } else {
            self.status = format!(
                "{} skills pinned, {} bundled, {} serveurs MCP",
                self.pinned.len(),
                self.local.len(),
                self.mcp["servers"].as_array().map(|a| a.len()).unwrap_or(0)
            );
        }
    }

    fn running(&self) -> bool {
        self.rx.is_some()
    }

    fn spawn_job<F>(&mut self, label: &str, job: F)
    where
        F: FnOnce(&Sender<JobMsg>) -> (String, bool) + Send + 'static,
    {
        if self.running() {
            return;
        }
        let (tx, rx) = channel::<JobMsg>();
        self.rx = Some(rx);
        self.job_label = label.to_string();
        self.status = format!("{label} en cours...");
        self.log(&format!("=== {label} ==="));
        std::thread::spawn(move || {
            let (summary, clear_url) = job(&tx);
            let _ = tx.send(JobMsg::Done { summary, clear_url });
        });
    }

    fn start_add(&mut self) {
        let url = self.url_input.trim().to_string();
        if url.is_empty() {
            self.fail("colle une URL GitHub d'abord".into());
            return;
        }
        let repo = self.repo.clone();
        self.spawn_job("Ajouter", move |tx| {
            let send = |line: String| {
                let _ = tx.send(JobMsg::Line(line));
            };
            match clone_and_add(&url, &repo) {
                Ok(report) => {
                    for line in &report.lines {
                        send(line.clone());
                    }
                    let added =
                        !report.added_skills.is_empty() || report.added_server.is_some();
                    (report.summary(), added)
                }
                Err(e) => {
                    send(format!("erreur: {e}"));
                    (e, false)
                }
            }
        });
    }

    fn start_install(&mut self) {
        let repo = self.repo.clone();
        self.spawn_job("Installer", move |tx| {
            let mut emit = |line: String| {
                let _ = tx.send(JobMsg::Line(line));
            };
            (run_install(&repo, &mut emit), false)
        });
    }

    fn start_sync(&mut self) {
        let repo = self.repo.clone();
        self.spawn_job("Sync", move |tx| {
            let mut emit = |line: String| {
                let _ = tx.send(JobMsg::Line(line));
            };
            (run_sync(&repo, &mut emit), false)
        });
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let mut done: Option<(String, bool)> = None;
        let mut lines = Vec::new();
        if let Some(rx) = &self.rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    JobMsg::Line(l) => lines.push(l),
                    JobMsg::Done { summary, clear_url } => done = Some((summary, clear_url)),
                }
            }
            ctx.request_repaint();
        }
        for l in lines {
            self.log(&l);
        }
        if let Some((summary, clear_url)) = done {
            self.rx = None;
            if clear_url {
                self.url_input.clear();
            }
            self.reload();
            self.status = summary;
        }
    }

    fn apply(&mut self, action: Action) {
        let result = match &action {
            Action::RemovePinned(id) => {
                remove_pinned(&self.repo, id).map(|_| format!("skill pinned retiré: {id}"))
            }
            Action::ToggleMcp(name, enabled) => {
                let mut v = self.mcp.clone();
                mcp_toggle(&mut v, name, *enabled)
                    .and_then(|_| save_mcp(&self.repo, &v))
                    .map(|_| format!("{name}: enabled={enabled}"))
            }
            Action::RemoveMcp(name) => {
                let mut v = self.mcp.clone();
                mcp_remove(&mut v, name)
                    .and_then(|_| save_mcp(&self.repo, &v))
                    .map(|_| format!("serveur MCP retiré: {name}"))
            }
        };
        match result {
            Ok(msg) => {
                self.log(&msg);
                self.reload();
                self.status = msg;
            }
            Err(e) => self.fail(e),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);
        let running = self.running();
        let repo_ok = self.load_error.is_none();
        let mut actions: Vec<Action> = Vec::new();
        let mut do_add = false;
        let mut do_install = false;
        let mut do_sync = false;

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("agent-stack");
                ui.label("repo:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.repo_input).desired_width(380.0),
                );
                if ui.button("Recharger").clicked() {
                    self.reload();
                }
                ui.label(&self.git_state);
            });
            ui.add_space(6.0);
            // Les 3 actions du workflow.
            ui.horizontal(|ui| {
                ui.label("URL GitHub:");
                let resp = ui.add_enabled(
                    !running && repo_ok,
                    egui::TextEdit::singleline(&mut self.url_input)
                        .desired_width(430.0)
                        .hint_text("https://github.com/owner/repo"),
                );
                if resp.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    do_add = true;
                }
                if ui
                    .add_enabled(!running && repo_ok, egui::Button::new("Ajouter"))
                    .clicked()
                {
                    do_add = true;
                }
                ui.separator();
                if ui
                    .add_enabled(!running && repo_ok, egui::Button::new("Installer"))
                    .on_hover_text("./install.sh: skills + MCP dans Codex, OpenCode et Antigravity, puis verify")
                    .clicked()
                {
                    do_install = true;
                }
                if ui
                    .add_enabled(!running && repo_ok, egui::Button::new("Sync"))
                    .on_hover_text("pull --ff-only si derrière, commit (data/ + skills/) + push si devant/modifié, sinon rien")
                    .clicked()
                {
                    do_sync = true;
                }
                if running {
                    ui.spinner();
                    ui.label(format!("{}...", self.job_label));
                }
            });
            ui.label(
                egui::RichText::new(
                    "Ajouter détecte skill ou serveur MCP (+ dépendances) et écrit en local seulement. Installer déploie dans tous les harnesses. Sync pousse ou tire origin/main.",
                )
                .small()
                .weak(),
            );
            if !self.status.is_empty() {
                ui.label(egui::RichText::new(&self.status).strong());
            }
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::bottom("journal").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("journal");
                if ui.button("Effacer").clicked() {
                    self.log.clear();
                }
            });
            egui::ScrollArea::vertical()
                .max_height(190.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(&self.log).monospace().small());
                });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("recherche:");
                ui.text_edit_singleline(&mut self.search);
            });
            let q = self.search.to_lowercase();
            ui.columns(2, |cols| {
                cols[0].heading(format!(
                    "Skills ({} pinned, {} bundled)",
                    self.pinned.len(),
                    self.local.len()
                ));
                egui::ScrollArea::vertical()
                    .id_salt("skills_list")
                    .show(&mut cols[0], |ui| {
                        for p in &self.pinned {
                            if !q.is_empty()
                                && !format!("{} {} {}", p.id, p.repo, p.path)
                                    .to_lowercase()
                                    .contains(&q)
                            {
                                continue;
                            }
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&p.id).strong());
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} {} [{}]",
                                        p.repo, p.path, p.license
                                    ))
                                    .small()
                                    .weak(),
                                );
                                if ui.small_button("retirer").clicked() {
                                    actions.push(Action::RemovePinned(p.id.clone()));
                                }
                            });
                        }
                        for l in &self.local {
                            if !q.is_empty()
                                && !format!("{} {}", l.id, l.description)
                                    .to_lowercase()
                                    .contains(&q)
                            {
                                continue;
                            }
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&l.name).strong());
                                ui.label(egui::RichText::new("bundled").small().weak());
                                if !l.description.is_empty() {
                                    ui.label(
                                        egui::RichText::new(&l.description).small().weak(),
                                    );
                                }
                            });
                        }
                    });

                let servers: Vec<Value> =
                    self.mcp["servers"].as_array().cloned().unwrap_or_default();
                cols[1].heading(format!("Serveurs MCP ({})", servers.len()));
                egui::ScrollArea::vertical()
                    .id_salt("mcp_list")
                    .show(&mut cols[1], |ui| {
                        for s in &servers {
                            let name = s["name"].as_str().unwrap_or("").to_string();
                            let kind = s["type"].as_str().unwrap_or("");
                            let summary = if kind == "remote" {
                                s["url"].as_str().unwrap_or("").to_string()
                            } else {
                                let args: Vec<String> = s["args"]
                                    .as_array()
                                    .map(|a| {
                                        a.iter()
                                            .filter_map(|x| {
                                                x.as_str().map(|t| t.to_string())
                                            })
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                format!(
                                    "{} {}",
                                    s["command"].as_str().unwrap_or(""),
                                    args.join(" ")
                                )
                            };
                            if !q.is_empty()
                                && !format!("{name} {kind} {summary}")
                                    .to_lowercase()
                                    .contains(&q)
                            {
                                continue;
                            }
                            ui.horizontal(|ui| {
                                let mut enabled = s["enabled"].as_bool().unwrap_or(true);
                                if ui.checkbox(&mut enabled, "").changed() {
                                    actions.push(Action::ToggleMcp(name.clone(), enabled));
                                }
                                ui.label(egui::RichText::new(&name).strong());
                                ui.label(
                                    egui::RichText::new(format!("{kind} {summary}"))
                                        .small()
                                        .weak(),
                                );
                                if ui.small_button("retirer").clicked() {
                                    actions.push(Action::RemoveMcp(name.clone()));
                                }
                            });
                        }
                    });
            });
        });

        for a in actions {
            self.apply(a);
        }
        if do_add {
            self.start_add();
        }
        if do_install {
            self.start_install();
        }
        if do_sync {
            self.start_sync();
        }
    }
}

fn print_usage() {
    println!(
        "agent-stack-gui\n\nSans argument: lance la GUI (repo auto-détecté).\n  --selftest <repo>                                   tests headless sur une copie fixture\n  --detect <dossier> <owner/repo> <sha> <repo-cible> [sous-dossier]\n                                                      détection + ajout local sans clone\n  --add-url <url> <repo-cible>                        clone shallow + détection + ajout local"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--selftest") {
        match args.get(i + 1) {
            Some(p) => std::process::exit(selftest(&expand_home(p))),
            None => {
                println!("SELFTEST FAIL: --selftest demande un chemin de repo");
                std::process::exit(1);
            }
        }
    }
    if let Some(i) = args.iter().position(|a| a == "--detect") {
        let rest = &args[i + 1..];
        if rest.len() < 4 {
            print_usage();
            std::process::exit(2);
        }
        let report = add_from_dir(
            &expand_home(&rest[0]),
            rest.get(4).map(|s| s.as_str()),
            &rest[1],
            &rest[2],
            &expand_home(&rest[3]),
        );
        match report {
            Ok(r) => {
                for line in &r.lines {
                    println!("{line}");
                }
            }
            Err(e) => {
                println!("erreur: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--add-url") {
        let rest = &args[i + 1..];
        if rest.len() < 2 {
            print_usage();
            std::process::exit(2);
        }
        match clone_and_add(&rest[0], &expand_home(&rest[1])) {
            Ok(r) => {
                for line in &r.lines {
                    println!("{line}");
                }
            }
            Err(e) => {
                println!("erreur: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_usage();
        return;
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1150.0, 800.0])
            .with_title("agent-stack-gui"),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "agent-stack-gui",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(App::new()))
        }),
    );
}
