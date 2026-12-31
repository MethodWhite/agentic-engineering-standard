use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Scope {
    Auto,
    Project,
    Pc,
}

impl Scope {
    fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Project => "project",
            Self::Pc => "pc",
        }
    }
}

#[derive(Debug)]
struct Plan {
    scope: Scope,
    root: PathBuf,
    detected_signals: Vec<String>,
    profiles: Vec<String>,
}

const PROFILES: &[&str] = &[
    "containers",
    "docs",
    "mail-dms",
    "mcp",
    "multi-agent",
    "node",
    "python",
    "react",
    "rust",
    "security",
];

fn build_plan(scope: Scope, root: &Path, requested_profiles: &[String]) -> Result<Plan, String> {
    if !root.is_dir() {
        return Err(format!("Root directory does not exist: {}", root.display()));
    }

    for profile in requested_profiles {
        if !PROFILES.contains(&profile.as_str()) {
            return Err(format!(
                "Unknown profile '{profile}'. Available: {}",
                PROFILES.join(", ")
            ));
        }
    }

    let mut signals = Vec::new();
    if has_marker(root, &["Cargo.toml"]) {
        signals.push("rust".to_string());
    }
    if has_marker(root, &["pyproject.toml", "requirements.txt", "Pipfile"]) {
        signals.push("python".to_string());
    }
    if has_marker(root, &["package.json"]) {
        signals.push("node".to_string());
    }
    if has_marker(
        root,
        &[
            "compose.yaml",
            "compose.yml",
            "docker-compose.yml",
            "Containerfile",
        ],
    ) {
        signals.push("containers".to_string());
    }
    if has_marker(root, &["mcp.json", ".mcp.json"]) {
        signals.push("mcp".to_string());
    }
    if has_marker(root, &["mailserver.env", "docker-mailserver"]) {
        signals.push("mail-dms".to_string());
    }

    let selected_scope = match scope {
        Scope::Auto if !signals.is_empty() || root.join(".git").exists() => Scope::Project,
        Scope::Auto => Scope::Pc,
        other => other,
    };
    let mut profiles = requested_profiles.to_vec();
    if scope == Scope::Auto {
        for signal in &signals {
            if !profiles.contains(signal) {
                profiles.push(signal.clone());
            }
        }
    }
    profiles.sort();
    profiles.dedup();

    Ok(Plan {
        scope: selected_scope,
        root: root.to_path_buf(),
        detected_signals: signals,
        profiles,
    })
}

fn has_marker(root: &Path, names: &[&str]) -> bool {
    if names
        .iter()
        .any(|name| root.join(name).is_file() || root.join(name).is_dir())
    {
        return true;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || matches!(name.as_ref(), "target" | "node_modules" | "vendor") {
            return false;
        }
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            return false;
        }
        names
            .iter()
            .any(|marker| entry.path().join(marker).is_file() || entry.path().join(marker).is_dir())
    })
}

fn apply_scaffold(plan: &Plan) -> Result<Vec<PathBuf>, String> {
    let (manifest_name, instruction_path) = match plan.scope {
        Scope::Project => ("project.toml", Some(plan.root.join("AGENTS.md"))),
        Scope::Pc => ("pc.toml", None),
        Scope::Auto => return Err("Resolve scope before applying a plan".to_string()),
    };
    let sae_dir = plan.root.join(".sae");
    match fs::symlink_metadata(&sae_dir) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(format!("Refusing to follow symlink {}", sae_dir.display()));
        }
        Ok(metadata) if !metadata.is_dir() => {
            return Err(format!(
                "SAE path is not a directory: {}",
                sae_dir.display()
            ));
        }
        _ => {}
    }
    let manifest_path = sae_dir.join(manifest_name);
    if path_exists_including_symlink(&manifest_path) {
        return Err(format!("Refusing to overwrite {}", manifest_path.display()));
    }
    if let Some(path) = &instruction_path
        && path_exists_including_symlink(path)
    {
        return Err(format!("Refusing to overwrite {}", path.display()));
    }

    fs::create_dir_all(&sae_dir)
        .map_err(|err| format!("Cannot create {}: {err}", sae_dir.display()))?;
    write_new_file(&manifest_path, render_manifest(plan).as_bytes())?;
    let mut written = vec![manifest_path];
    if let Some(path) = instruction_path {
        if let Err(error) = write_new_file(&path, render_project_instructions().as_bytes()) {
            let _ = fs::remove_file(&written[0]);
            return Err(error);
        }
        written.push(path);
    }
    Ok(written)
}

fn path_exists_including_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn write_new_file(path: &Path, contents: &[u8]) -> Result<(), String> {
    use std::fs::OpenOptions;
    use std::io::Write;

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|err| format!("Cannot safely create {}: {err}", path.display()))?;
    file.write_all(contents)
        .map_err(|err| format!("Cannot write {}: {err}", path.display()))
}

fn render_manifest(plan: &Plan) -> String {
    let profiles = plan
        .profiles
        .iter()
        .map(|p| format!("\"{p}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let signals = plan
        .detected_signals
        .iter()
        .map(|s| format!("\"{s}\""))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "schema_version = 1\nmanaged_by = \"SAE\"\nscope = \"{}\"\nprofiles = [{}]\ndetected_signals = [{}]\n\n# Profile choices are recommendations. Skills, MCPs, and services require separate review and activation.\n",
        plan.scope.as_str(),
        profiles,
        signals
    )
}

fn render_project_instructions() -> &'static str {
    "# SAE project entrypoint\n\nThis project opts into the Agentic Engineering Standard (SAE). The project selection is recorded in `.sae/project.toml`.\n\nAt the start of each task, load `README.md`, `docs/workflow.md`, `docs/not-our-workflow.md`, and `docs/security.md` from the canonical SAE checkout. For normal, high-risk, production, delegated, or debt-bearing work also load `docs/debt-management.md`. For multi-agent work load `docs/agents-and-tools.md`. For context, skill, agent-profile, or memory work load `docs/context-engineering.md`. Read this project's `CONTEXT.md` when maintained. If the canonical source cannot be loaded, do not make implementation or configuration changes.\n\nCanonical source: https://github.com/MethodWhite/agentic-engineering-standard\n\nDo not infer tool access or permission from a selected profile. Review and activate skills, MCP servers, adapters, and credentials independently.\n"
}

fn main() {
    if let Err(error) = run(env::args().skip(1).collect()) {
        eprintln!("sae-bootstrap: {error}");
        std::process::exit(2);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    if args.is_empty() || args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "Usage: sae-bootstrap plan [--scope auto|project|pc] [--root PATH] [--profile NAME]... [--apply]"
        );
        println!(
            "Default mode is read-only. --apply writes only SAE-owned scaffold files and refuses conflicts."
        );
        println!("profiles: {}", PROFILES.join(", "));
        return Ok(());
    }
    if args[0] != "plan" {
        return Err("expected the 'plan' command".to_string());
    }

    let mut scope = Scope::Auto;
    let mut root =
        env::current_dir().map_err(|err| format!("Cannot read current directory: {err}"))?;
    let mut profiles = Vec::new();
    let mut apply = false;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--scope" | "--root" | "--profile" => {
                let flag = args[index].as_str();
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("{flag} requires a value"))?;
                match flag {
                    "--scope" => {
                        scope = match value.as_str() {
                            "auto" => Scope::Auto,
                            "project" => Scope::Project,
                            "pc" => Scope::Pc,
                            _ => return Err("--scope must be auto, project, or pc".to_string()),
                        }
                    }
                    "--root" => root = PathBuf::from(value),
                    "--profile" => profiles.push(value.clone()),
                    _ => unreachable!(),
                }
            }
            "--apply" => apply = true,
            unknown => return Err(format!("unknown argument '{unknown}'")),
        }
        index += 1;
    }

    let plan = build_plan(scope, &root, &profiles)?;
    println!("SAE setup plan (read-only preview unless --apply is set)");
    println!(
        "scope: {}\nroot: {}",
        plan.scope.as_str(),
        plan.root.display()
    );
    println!(
        "detected: {}",
        if plan.detected_signals.is_empty() {
            "none".to_string()
        } else {
            plan.detected_signals.join(", ")
        }
    );
    println!(
        "profiles: {}",
        if plan.profiles.is_empty() {
            "none selected".to_string()
        } else {
            plan.profiles.join(", ")
        }
    );
    if apply {
        for path in apply_scaffold(&plan)? {
            println!("created: {}", path.display());
        }
        println!(
            "No skills, MCPs, credentials, services, or vendor-global settings were installed."
        );
    } else {
        println!(
            "No files changed. Review the selection, then rerun with --apply to scaffold SAE-owned files."
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!("sae-bootstrap-test-{nonce}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn auto_scope_detects_rust_project_without_writing() {
        let root = temp_dir();
        fs::write(root.join("Cargo.toml"), "[package]\nname='demo'\n").unwrap();
        let plan = build_plan(Scope::Auto, &root, &[]).unwrap();
        assert_eq!(plan.scope, Scope::Project);
        assert!(plan.detected_signals.contains(&"rust".to_string()));
        assert!(!root.join(".sae").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn auto_scope_detects_markers_inside_first_level_workspace_members() {
        let root = temp_dir();
        let member = root.join("sae");
        fs::create_dir_all(&member).unwrap();
        fs::write(member.join("Cargo.toml"), "[package]\nname='demo'\n").unwrap();
        let plan = build_plan(Scope::Auto, &root, &[]).unwrap();
        assert!(plan.detected_signals.contains(&"rust".to_string()));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn plan_rejects_unknown_profile() {
        let root = temp_dir();
        let error = build_plan(Scope::Project, &root, &["magic-everything".into()]).unwrap_err();
        assert!(error.contains("Unknown profile"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn project_scaffold_writes_manifest_and_only_missing_agents_file() {
        let root = temp_dir();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();
        apply_scaffold(&plan).unwrap();
        let manifest = fs::read_to_string(root.join(".sae/project.toml")).unwrap();
        assert!(manifest.contains("profiles = [\"rust\"]"));
        let instructions = fs::read_to_string(root.join("AGENTS.md")).unwrap();
        assert!(instructions.contains("docs/not-our-workflow.md"));
        assert!(instructions.contains("docs/security.md"));
        assert!(instructions.contains("docs/context-engineering.md"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn pc_scaffold_creates_only_the_sae_owned_profile() {
        let root = temp_dir();
        let plan = build_plan(Scope::Pc, &root, &["mcp".into()]).unwrap();
        let written = apply_scaffold(&plan).unwrap();
        assert_eq!(written, vec![root.join(".sae/pc.toml")]);
        assert!(!root.join("AGENTS.md").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn scaffold_refuses_to_follow_sae_directory_symlink() {
        use std::os::unix::fs::symlink;
        let root = temp_dir();
        let outside = temp_dir();
        symlink(&outside, root.join(".sae")).unwrap();
        let plan = build_plan(Scope::Pc, &root, &[]).unwrap();
        assert!(
            apply_scaffold(&plan)
                .unwrap_err()
                .contains("Refusing to follow symlink")
        );
        assert!(fs::read_dir(&outside).unwrap().next().is_none());
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn scaffold_refuses_to_overwrite_existing_agent_instructions() {
        let root = temp_dir();
        let agents = root.join("AGENTS.md");
        fs::write(&agents, "user-owned instructions\n").unwrap();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();
        assert!(apply_scaffold(&plan).unwrap_err().contains("AGENTS.md"));
        assert_eq!(
            fs::read_to_string(&agents).unwrap(),
            "user-owned instructions\n"
        );
        assert!(!root.join(".sae").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
