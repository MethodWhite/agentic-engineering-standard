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

#[derive(Debug)]
struct CatalogEntry {
    id: String,
    category: String,
    kind: String,
    source: String,
    revision: String,
    license: String,
    status: String,
    permissions: String,
    description: String,
}

const CATALOG_SOURCE: &str = include_str!("../catalog.tsv");

fn parse_catalog(source: &str) -> Result<Vec<CatalogEntry>, String> {
    let mut rows = source.lines();
    let header = rows.next().ok_or_else(|| "Catalog is empty".to_string())?;
    if header != "id\tcategory\tkind\tsource\trevision\tlicense\tstatus\tpermissions\tdescription" {
        return Err("Catalog header does not match schema".to_string());
    }
    let mut entries = Vec::new();
    for (index, line) in rows.enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() != 9 || fields.iter().any(|field| field.trim().is_empty()) {
            return Err(format!(
                "Catalog record {} must have 9 non-empty fields",
                index + 2
            ));
        }
        if !valid_id(fields[0]) {
            return Err(format!(
                "Catalog id '{}' must use lowercase ASCII letters, digits, or hyphens",
                fields[0]
            ));
        }
        if entries
            .iter()
            .any(|entry: &CatalogEntry| entry.id == fields[0])
        {
            return Err(format!("Duplicate catalog id '{}'", fields[0]));
        }
        entries.push(CatalogEntry {
            id: fields[0].to_string(),
            category: fields[1].to_string(),
            kind: fields[2].to_string(),
            source: fields[3].to_string(),
            revision: fields[4].to_string(),
            license: fields[5].to_string(),
            status: fields[6].to_string(),
            permissions: fields[7].to_string(),
            description: fields[8].to_string(),
        });
    }
    if entries.is_empty() {
        return Err("Catalog has no entries".to_string());
    }
    Ok(entries)
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
        && value
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphanumeric())
        && value
            .chars()
            .last()
            .is_some_and(|character| character.is_ascii_alphanumeric())
}

fn load_catalog() -> Result<Vec<CatalogEntry>, String> {
    parse_catalog(CATALOG_SOURCE)
}

fn build_plan(scope: Scope, root: &Path, requested_profiles: &[String]) -> Result<Plan, String> {
    if !root.is_dir() {
        return Err(format!("Root directory does not exist: {}", root.display()));
    }

    let catalog = load_catalog()?;
    for profile in requested_profiles {
        if !catalog.iter().any(|entry| entry.id == *profile) {
            let available = catalog
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!(
                "Unknown profile '{profile}'. Available: {available}"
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
    if has_marker(root, &["go.mod"]) {
        signals.push("go".to_string());
    }
    if has_marker(root, &["pom.xml", "build.gradle"]) {
        signals.push("java".to_string());
    }
    if has_marker(root, &["build.gradle.kts"]) {
        signals.push("kotlin".to_string());
    }
    if has_marker(root, &["build.sbt"]) {
        signals.push("scala".to_string());
    }
    if has_suffix_marker(root, &[".csproj", ".sln"]) {
        signals.push("dotnet".to_string());
    }
    if has_marker(root, &["composer.json"]) {
        signals.push("php".to_string());
    }
    if has_marker(root, &["Gemfile"]) {
        signals.push("ruby".to_string());
    }
    if has_marker(root, &["Package.swift"]) {
        signals.push("swift".to_string());
    }
    if has_marker(root, &["pubspec.yaml"]) {
        signals.push("dart".to_string());
    }
    if has_marker(root, &["CMakeLists.txt"]) {
        signals.push("c-cpp".to_string());
    }
    if has_marker(root, &["mix.exs"]) {
        signals.push("elixir".to_string());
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

fn has_suffix_marker(root: &Path, suffixes: &[&str]) -> bool {
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if suffixes.iter().any(|suffix| name.ends_with(suffix))
            && entry.file_type().is_ok_and(|kind| kind.is_file())
        {
            return true;
        }
        let child = entry.path();
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            return false;
        }
        let Ok(children) = fs::read_dir(child) else {
            return false;
        };
        children.flatten().any(|nested| {
            let name = nested.file_name();
            suffixes
                .iter()
                .any(|suffix| name.to_string_lossy().ends_with(suffix))
                && nested.file_type().is_ok_and(|kind| kind.is_file())
        })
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

fn render_catalog(entries: &[CatalogEntry]) -> String {
    let mut output = String::from(
        "ID\tCATEGORY\tTYPE\tSTATUS\tPERMISSIONS\tLICENSE\tREVISION\tSOURCE\tDESCRIPTION\n",
    );
    for entry in entries {
        output.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            entry.id,
            entry.category,
            entry.kind,
            entry.status,
            entry.permissions,
            entry.license,
            entry.revision,
            entry.source,
            entry.description
        ));
    }
    output
}

fn print_catalog() -> Result<(), String> {
    use std::io::Write;
    let output = render_catalog(&load_catalog()?);
    match std::io::stdout().lock().write_all(output.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(format!("Cannot write catalog: {error}")),
    }
}

fn main() {
    if let Err(error) = run(env::args().skip(1).collect()) {
        eprintln!("sae-bootstrap: {error}");
        std::process::exit(2);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    if args.is_empty() || args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("Usage: sae-bootstrap <list | plan> [options]");
        println!("plan [--scope auto|project|pc] [--root PATH] [--profile ID]... [--apply]");
        println!(
            "Default mode is read-only. --apply writes only SAE-owned scaffold files and refuses conflicts."
        );
        return Ok(());
    }
    if args[0] == "list" {
        return print_catalog();
    }
    if args[0] != "plan" {
        return Err("expected the 'list' or 'plan' command".to_string());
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
    let catalog = load_catalog()?;
    for profile in &plan.profiles {
        let entry = catalog
            .iter()
            .find(|entry| entry.id == *profile)
            .expect("validated profile");
        println!(
            "choice: {} [{} / {}] {} | source={}@{} | license={} | permissions={}",
            entry.id,
            entry.category,
            entry.kind,
            entry.status,
            entry.source,
            entry.revision,
            entry.license,
            entry.permissions
        );
    }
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
    fn catalog_lists_multiple_provider_types_without_requiring_one_provider() {
        let entries = load_catalog().unwrap();
        let ids = entries
            .iter()
            .map(|entry| entry.id.as_str())
            .collect::<Vec<_>>();
        assert!(ids.contains(&"engram"));
        assert!(ids.contains(&"synapsis"));
        assert!(ids.contains(&"memory-none"));
        assert!(ids.contains(&"mail-dms"));
        assert!(ids.contains(&"skill-mcp-server-review"));
        assert!(entries.iter().all(|entry| !entry.status.is_empty()));
    }

    #[test]
    fn catalog_view_exposes_provenance_license_permissions_and_provider_choices() {
        let output = render_catalog(&load_catalog().unwrap());
        assert!(output.contains("LICENSE\tREVISION\tSOURCE"));
        assert!(output.contains("engram\tmemory\tprovider"));
        assert!(output.contains("synapsis\tmemory\tprovider"));
        assert!(output.contains("review-before-adoption\tserver-specific"));
    }

    #[test]
    fn catalog_rejects_ids_that_could_escape_manifest_strings() {
        let invalid = "id\tcategory\tkind\tsource\trevision\tlicense\tstatus\tpermissions\tdescription\n\"unsafe\"\tlanguage\tprofile\tsource\trev\tlicense\tstatus\tnone\tdescription";
        assert!(parse_catalog(invalid).is_err());
    }

    #[test]
    fn catalog_rejects_records_without_exact_metadata_shape() {
        assert!(parse_catalog("id\tcategory\nonly-one-value").is_err());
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
    fn auto_scope_detects_additional_common_language_manifests() {
        for (marker, profile) in [
            ("go.mod", "go"),
            ("pom.xml", "java"),
            ("app.csproj", "dotnet"),
            ("composer.json", "php"),
            ("Gemfile", "ruby"),
            ("Package.swift", "swift"),
            ("pubspec.yaml", "dart"),
            ("CMakeLists.txt", "c-cpp"),
            ("mix.exs", "elixir"),
        ] {
            let root = temp_dir();
            fs::write(root.join(marker), "fixture").unwrap();
            let plan = build_plan(Scope::Auto, &root, &[]).unwrap();
            assert!(
                plan.detected_signals.contains(&profile.to_string()),
                "{marker}"
            );
            fs::remove_dir_all(root).unwrap();
        }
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
