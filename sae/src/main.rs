use cap_fs_ext::{DirExt, FollowSymlinks, MetadataExt, OpenOptionsFollowExt};
use cap_std::ambient_authority;
use cap_std::fs::{Dir, OpenOptions};
use std::env;
use std::fs;
use std::io::{Read, Write};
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
    root_dir: Dir,
    detected_signals: Vec<String>,
    profiles: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TargetBase {
    Root,
    Sae,
}

struct SetupTarget {
    base: TargetBase,
    path: &'static str,
    display_path: &'static str,
    contents: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TargetStatus {
    Missing,
    MissingSaeDirectory,
    Exact,
    Conflict,
    Unavailable,
}

impl TargetStatus {
    fn blocks_apply(self) -> bool {
        matches!(self, Self::Conflict | Self::Unavailable)
    }

    fn needs_creation(self) -> bool {
        matches!(self, Self::Missing | Self::MissingSaeDirectory)
    }

    fn description(self) -> &'static str {
        match self {
            Self::Missing => "would create",
            Self::MissingSaeDirectory => "would create with .sae directory",
            Self::Exact => "already matches, no change",
            Self::Conflict => "conflict, apply will refuse",
            Self::Unavailable => "cannot safely inspect, apply will stop",
        }
    }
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
    let root_dir = Dir::open_ambient_dir(root, ambient_authority())
        .map_err(|error| format!("Cannot open project root {}: {error}", root.display()))?;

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
        Scope::Auto
            if !signals.is_empty() || marker_exists_without_following(&root.join(".git")) =>
        {
            Scope::Project
        }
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
        root_dir,
        detected_signals: signals,
        profiles,
    })
}

fn has_marker(root: &Path, names: &[&str]) -> bool {
    if names
        .iter()
        .any(|name| marker_exists_without_following(&root.join(name)))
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
            .any(|marker| marker_exists_without_following(&entry.path().join(marker)))
    })
}

fn marker_exists_without_following(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file() || metadata.is_dir())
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
    apply_scaffold_with_writer(plan, write_new_file)
}

fn apply_scaffold_with_writer<F>(plan: &Plan, mut write_file: F) -> Result<Vec<PathBuf>, String>
where
    F: FnMut(&Dir, &Path, &[u8]) -> Result<(), String>,
{
    let targets = setup_targets(plan)?;
    let root_dir = &plan.root_dir;
    ensure_root_directory_binding(&plan.root, root_dir)?;
    let statuses = targets
        .iter()
        .map(|target| inspect_target_status(root_dir, target))
        .collect::<Vec<_>>();
    if let Some((target, status)) = targets
        .iter()
        .zip(&statuses)
        .find(|(_, status)| status.blocks_apply())
    {
        return Err(format!(
            "Cannot safely apply target {}: {}",
            target.display_path,
            status.description()
        ));
    }

    let (sae_dir, created_sae_dir) = ensure_sae_directory(root_dir)?;
    if statuses.iter().all(|status| *status == TargetStatus::Exact) {
        ensure_root_directory_binding(&plan.root, root_dir)?;
        ensure_sae_directory_binding(root_dir, &sae_dir)?;
        return Ok(Vec::new());
    }

    let mut written = Vec::new();
    let mut created_paths = Vec::new();
    for (target, status) in targets.iter().zip(statuses) {
        if !status.needs_creation() {
            continue;
        }
        let target_dir = match target.base {
            TargetBase::Root => root_dir,
            TargetBase::Sae => &sae_dir,
        };
        let target_path = Path::new(target.path);
        if let Err(error) = write_file(target_dir, target_path, &target.contents) {
            return Err(describe_preserved_failure(
                error,
                Some((target.base == TargetBase::Sae, target_path.to_path_buf())),
                &written,
                created_sae_dir,
            ));
        }
        written.push((target.base == TargetBase::Sae, target_path.to_path_buf()));
        created_paths.push(plan.root.join(target.display_path));
    }
    if let Err(error) = ensure_root_directory_binding(&plan.root, root_dir)
        .and_then(|()| ensure_sae_directory_binding(root_dir, &sae_dir))
    {
        return Err(describe_preserved_failure(
            error,
            None,
            &written,
            created_sae_dir,
        ));
    }
    Ok(created_paths)
}

fn ensure_root_directory_binding(root_path: &Path, root_dir: &Dir) -> Result<(), String> {
    let opened = root_dir
        .dir_metadata()
        .map_err(|error| format!("Cannot inspect opened project root: {error}"))?;
    let current_dir = Dir::open_ambient_dir(root_path, ambient_authority())
        .map_err(|error| format!("Project root changed during scaffold: {error}"))?;
    let current = current_dir
        .dir_metadata()
        .map_err(|error| format!("Cannot inspect current project root: {error}"))?;
    if current.dev() != opened.dev() || current.ino() != opened.ino() {
        return Err("Project root changed during scaffold".to_string());
    }
    Ok(())
}

fn existing_exact_file(dir: &Dir, path: &Path, expected: &[u8]) -> Result<bool, String> {
    match dir.symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("Cannot inspect {}: {error}", path.display())),
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            Err(format!("Refusing to replace {}", path.display()))
        }
        Ok(metadata) if metadata.len() != expected.len() as u64 => {
            Err(format!("Refusing to overwrite {}", path.display()))
        }
        Ok(_) => {
            let mut options = OpenOptions::new();
            options.read(true).follow(FollowSymlinks::No);
            let mut file = dir
                .open_with(path, &options)
                .map_err(|error| format!("Cannot safely read {}: {error}", path.display()))?;
            let mut existing = Vec::new();
            file.read_to_end(&mut existing)
                .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
            if existing == expected {
                Ok(true)
            } else {
                Err(format!("Refusing to overwrite {}", path.display()))
            }
        }
    }
}

fn ensure_sae_directory(root_dir: &Dir) -> Result<(Dir, bool), String> {
    const SAE_DIR: &str = ".sae";
    match root_dir.symlink_metadata(SAE_DIR) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            Err(format!("Refusing to follow symlink {SAE_DIR}"))
        }
        Ok(metadata) if !metadata.is_dir() => {
            Err(format!("SAE path is not a directory: {}", SAE_DIR))
        }
        Ok(_) => root_dir
            .open_dir_nofollow(SAE_DIR)
            .map(|dir| (dir, false))
            .map_err(|error| format!("Cannot safely open {}: {error}", SAE_DIR)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => match root_dir
            .create_dir(SAE_DIR)
        {
            Ok(()) => root_dir
                .open_dir_nofollow(SAE_DIR)
                .map(|dir| (dir, true))
                .map_err(|error| format!("Cannot safely open newly created {}: {error}", SAE_DIR)),
            Err(create_error) if create_error.kind() == std::io::ErrorKind::AlreadyExists => {
                root_dir
                    .open_dir_nofollow(SAE_DIR)
                    .map(|dir| (dir, false))
                    .map_err(|error| format!("Refusing unsafe SAE path {}: {error}", SAE_DIR))
            }
            Err(create_error) => Err(format!("Cannot create {}: {create_error}", SAE_DIR)),
        },
        Err(error) => Err(format!("Cannot inspect {}: {error}", SAE_DIR)),
    }
}

fn ensure_sae_directory_binding(root_dir: &Dir, sae_dir: &Dir) -> Result<(), String> {
    const SAE_DIR: &str = ".sae";
    let opened = sae_dir
        .dir_metadata()
        .map_err(|error| format!("Cannot inspect opened {SAE_DIR} directory: {error}"))?;
    let current_dir = root_dir
        .open_dir_nofollow(SAE_DIR)
        .map_err(|error| format!("SAE directory changed during scaffold: {error}"))?;
    let current = current_dir
        .dir_metadata()
        .map_err(|error| format!("Cannot inspect current {SAE_DIR} directory: {error}"))?;
    if current.dev() != opened.dev() || current.ino() != opened.ino() {
        return Err("SAE directory changed during scaffold".to_string());
    }
    Ok(())
}

fn describe_preserved_failure(
    error: String,
    failed_path: Option<(bool, PathBuf)>,
    written: &[(bool, PathBuf)],
    created_sae_dir: bool,
) -> String {
    let mut affected = written
        .iter()
        .map(|(in_sae_dir, path)| {
            if *in_sae_dir {
                PathBuf::from(".sae").join(path)
            } else {
                path.clone()
            }
        })
        .collect::<Vec<_>>();
    if let Some((in_sae_dir, path)) = failed_path {
        affected.push(if in_sae_dir {
            PathBuf::from(".sae").join(path)
        } else {
            path
        });
    }
    if created_sae_dir {
        affected.push(PathBuf::from(".sae/"));
    }
    affected.sort();
    affected.dedup();
    if affected.is_empty() {
        error
    } else {
        let paths = affected
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{error}; automatic cleanup was skipped to preserve concurrent changes; inspect affected paths: {paths}"
        )
    }
}

fn write_new_file(dir: &Dir, path: &Path, contents: &[u8]) -> Result<(), String> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = dir
        .open_with(path, &options)
        .map_err(|error| format!("Cannot safely create {}: {error}", path.display()))?;
    if let Err(error) = file.write_all(contents) {
        drop(file);
        return Err(format!(
            "Cannot write {}: {error}; the partial file was preserved for inspection",
            path.display()
        ));
    }
    Ok(())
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

trait SetupAdapter {
    fn build_targets(&self, plan: &Plan) -> Vec<SetupTarget>;
}

struct ProjectSetupAdapter;

impl SetupAdapter for ProjectSetupAdapter {
    fn build_targets(&self, plan: &Plan) -> Vec<SetupTarget> {
        vec![
            SetupTarget {
                base: TargetBase::Sae,
                path: "project.toml",
                display_path: ".sae/project.toml",
                contents: render_manifest(plan).into_bytes(),
            },
            SetupTarget {
                base: TargetBase::Root,
                path: "AGENTS.md",
                display_path: "AGENTS.md",
                contents: render_project_instructions().as_bytes().to_vec(),
            },
        ]
    }
}

struct PcSetupAdapter;

impl SetupAdapter for PcSetupAdapter {
    fn build_targets(&self, plan: &Plan) -> Vec<SetupTarget> {
        vec![SetupTarget {
            base: TargetBase::Sae,
            path: "pc.toml",
            display_path: ".sae/pc.toml",
            contents: render_manifest(plan).into_bytes(),
        }]
    }
}

fn setup_targets(plan: &Plan) -> Result<Vec<SetupTarget>, String> {
    match plan.scope {
        Scope::Project => Ok(ProjectSetupAdapter.build_targets(plan)),
        Scope::Pc => Ok(PcSetupAdapter.build_targets(plan)),
        Scope::Auto => Err("Resolve scope before building setup targets".to_string()),
    }
}

fn inspect_file_status(dir: &Dir, target: &SetupTarget) -> TargetStatus {
    match existing_exact_file(dir, Path::new(target.path), &target.contents) {
        Ok(true) => TargetStatus::Exact,
        Ok(false) => TargetStatus::Missing,
        Err(error) if error.starts_with("Refusing to") => TargetStatus::Conflict,
        Err(_) => TargetStatus::Unavailable,
    }
}

fn inspect_target_status(root_dir: &Dir, target: &SetupTarget) -> TargetStatus {
    if target.base == TargetBase::Root {
        return inspect_file_status(root_dir, target);
    }
    match root_dir.symlink_metadata(".sae") {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            TargetStatus::MissingSaeDirectory
        }
        Err(_) => TargetStatus::Unavailable,
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            TargetStatus::Conflict
        }
        Ok(_) => match root_dir.open_dir_nofollow(".sae") {
            Ok(sae_dir) => inspect_file_status(&sae_dir, target),
            Err(_) => TargetStatus::Unavailable,
        },
    }
}

fn render_plan(plan: &Plan, catalog: &[CatalogEntry]) -> String {
    let detected = if plan.detected_signals.is_empty() {
        "none".to_string()
    } else {
        plan.detected_signals.join(", ")
    };
    let profiles = if plan.profiles.is_empty() {
        "none selected".to_string()
    } else {
        plan.profiles.join(", ")
    };
    let mut output = format!(
        "SAE setup plan (read-only preview unless --apply is set)\nscope: {}\nroot: {}\ndetected: {}\nprofiles: {}\n",
        plan.scope.as_str(),
        plan.root.display(),
        detected,
        profiles
    );
    let targets = setup_targets(plan).expect("build_plan resolves scope before rendering");
    let target_statuses = targets
        .iter()
        .map(|target| inspect_target_status(&plan.root_dir, target))
        .collect::<Vec<_>>();
    for (target, status) in targets.iter().zip(&target_statuses) {
        output.push_str(&format!(
            "target: create {} only when absent\n",
            target.display_path
        ));
        output.push_str(&format!(
            "preview: {} -> {}\n",
            target.display_path,
            status.description()
        ));
    }
    if target_statuses.is_empty() || target_statuses.iter().any(|status| status.blocks_apply()) {
        output.push_str("overall: blocked in this snapshot; resolve targets and rerun preview\n");
    } else {
        output.push_str(
            "overall: applicable snapshot; apply will preserve matching targets and create only missing ones\n",
        );
    }
    output.push_str("state: snapshot only; apply rechecks every filesystem target\n");
    output.push_str(
        "preservation: exact generated files are no-ops; changed, non-regular, or symlinked targets are refused and preserved\n",
    );
    output.push_str(
        "failure: file-write errors preserve affected paths for inspection instead of automatic deletion\n",
    );
    for profile in &plan.profiles {
        let entry = catalog
            .iter()
            .find(|entry| entry.id == *profile)
            .expect("validated profile");
        output.push_str(&format!(
            "choice: {} [{} / {}] {} | source={}@{} | license={} | permissions={}\n",
            entry.id,
            entry.category,
            entry.kind,
            entry.status,
            entry.source,
            entry.revision,
            entry.license,
            entry.permissions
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
    let catalog = load_catalog()?;
    print!("{}", render_plan(&plan, &catalog));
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
    fn setup_adapters_keep_project_and_pc_targets_separate() {
        let root = temp_dir();
        let project = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();
        let project_targets = setup_targets(&project).unwrap();
        assert_eq!(
            project_targets
                .iter()
                .map(|target| target.display_path)
                .collect::<Vec<_>>(),
            vec![".sae/project.toml", "AGENTS.md"]
        );
        assert!(
            String::from_utf8_lossy(&project_targets[0].contents).contains("scope = \"project\"")
        );

        let pc = build_plan(Scope::Pc, &root, &[]).unwrap();
        let pc_targets = setup_targets(&pc).unwrap();
        assert_eq!(pc_targets.len(), 1);
        assert_eq!(pc_targets[0].display_path, ".sae/pc.toml");
        assert!(String::from_utf8_lossy(&pc_targets[0].contents).contains("scope = \"pc\""));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn project_preview_lists_owned_targets_and_preservation_behavior() {
        let root = temp_dir();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();

        let preview = render_plan(&plan, &load_catalog().unwrap());

        assert!(preview.contains("target: create .sae/project.toml only when absent"));
        assert!(preview.contains("target: create AGENTS.md only when absent"));
        assert!(preview.contains("preview: .sae/project.toml -> would create"));
        assert!(preview.contains("preview: AGENTS.md -> would create"));
        assert!(preview.contains("overall: applicable snapshot"));
        assert!(preview.contains("exact generated files are no-ops"));
        assert!(preview.contains("preserve affected paths for inspection"));
        assert!(!root.join(".sae").exists());
        assert!(!root.join("AGENTS.md").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn pc_preview_lists_only_the_pc_manifest_target() {
        let root = temp_dir();
        let plan = build_plan(Scope::Pc, &root, &[]).unwrap();

        let preview = render_plan(&plan, &load_catalog().unwrap());

        assert!(preview.contains("target: create .sae/pc.toml only when absent"));
        assert!(preview.contains("preview: .sae/pc.toml -> would create"));
        assert!(preview.contains("overall: applicable snapshot"));
        assert!(!preview.contains("target: create AGENTS.md"));
        assert!(!root.join(".sae").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn project_preview_reports_exact_existing_files_as_noops() {
        let root = temp_dir();
        let initial_plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();
        apply_scaffold(&initial_plan).unwrap();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();

        let preview = render_plan(&plan, &load_catalog().unwrap());

        assert!(preview.contains("preview: .sae/project.toml -> already matches, no change"));
        assert!(preview.contains("preview: AGENTS.md -> already matches, no change"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn project_preview_reports_user_owned_conflicts_without_changing_them() {
        let root = temp_dir();
        let user_instructions = "# User-owned instructions\n";
        fs::write(root.join("AGENTS.md"), user_instructions).unwrap();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();

        let preview = render_plan(&plan, &load_catalog().unwrap());

        assert!(preview.contains("preview: AGENTS.md -> conflict, apply will refuse"));
        assert!(preview.contains("overall: blocked in this snapshot"));
        assert_eq!(
            fs::read_to_string(root.join("AGENTS.md")).unwrap(),
            user_instructions
        );
        assert!(!root.join(".sae").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn project_preview_blocks_all_creations_when_manifest_conflicts() {
        let root = temp_dir();
        let sae_dir = root.join(".sae");
        fs::create_dir(&sae_dir).unwrap();
        let user_manifest = "user-owned manifest\n";
        fs::write(sae_dir.join("project.toml"), user_manifest).unwrap();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();

        let preview = render_plan(&plan, &load_catalog().unwrap());

        assert!(preview.contains("preview: .sae/project.toml -> conflict, apply will refuse"));
        assert!(preview.contains("preview: AGENTS.md -> would create"));
        assert!(preview.contains("overall: blocked in this snapshot"));
        assert!(
            apply_scaffold(&plan)
                .unwrap_err()
                .contains("Cannot safely apply target .sae/project.toml: conflict")
        );
        assert!(!root.join("AGENTS.md").exists());
        assert_eq!(
            fs::read_to_string(sae_dir.join("project.toml")).unwrap(),
            user_manifest
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn pc_preview_reports_sae_symlink_conflict_without_touching_its_target() {
        use std::os::unix::fs::symlink;

        let root = temp_dir();
        let outside = temp_dir();
        let outside_manifest = outside.join("pc.toml");
        fs::write(&outside_manifest, "user-owned file\n").unwrap();
        symlink(&outside, root.join(".sae")).unwrap();
        let plan = build_plan(Scope::Pc, &root, &[]).unwrap();

        let preview = render_plan(&plan, &load_catalog().unwrap());

        assert!(preview.contains("preview: .sae/pc.toml -> conflict, apply will refuse"));
        assert_eq!(
            fs::read_to_string(outside_manifest).unwrap(),
            "user-owned file\n"
        );
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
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

    #[cfg(unix)]
    #[test]
    fn auto_scope_ignores_a_symlinked_project_marker() {
        use std::os::unix::fs::symlink;

        let root = temp_dir();
        let outside = temp_dir();
        fs::write(outside.join("Cargo.toml"), "[package]\nname='outside'\n").unwrap();
        symlink(outside.join("Cargo.toml"), root.join("Cargo.toml")).unwrap();

        let plan = build_plan(Scope::Auto, &root, &[]).unwrap();

        assert!(!plan.detected_signals.contains(&"rust".to_string()));
        assert_eq!(plan.scope, Scope::Pc);
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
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
    fn applying_the_same_project_scaffold_twice_is_a_noop_and_preserves_files() {
        let root = temp_dir();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();
        let first_created = apply_scaffold(&plan).unwrap();
        let manifest_path = root.join(".sae/project.toml");
        let instructions_path = root.join("AGENTS.md");
        let manifest_before = fs::read(&manifest_path).unwrap();
        let instructions_before = fs::read(&instructions_path).unwrap();

        let second_created = apply_scaffold(&plan).unwrap();

        assert_eq!(first_created.len(), 2);
        assert!(second_created.is_empty());
        assert_eq!(fs::read(manifest_path).unwrap(), manifest_before);
        assert_eq!(fs::read(instructions_path).unwrap(), instructions_before);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn project_scaffold_resumes_when_the_exact_manifest_exists_and_agents_file_is_missing() {
        let root = temp_dir();
        let sae_dir = root.join(".sae");
        fs::create_dir(&sae_dir).unwrap();
        fs::write(
            sae_dir.join("project.toml"),
            "schema_version = 1\nmanaged_by = \"SAE\"\nscope = \"project\"\nprofiles = [\"rust\"]\ndetected_signals = []\n\n# Profile choices are recommendations. Skills, MCPs, and services require separate review and activation.\n",
        )
        .unwrap();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();

        let created = apply_scaffold(&plan).unwrap();

        assert_eq!(created, vec![root.join("AGENTS.md")]);
        assert!(root.join("AGENTS.md").is_file());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_second_scaffold_write_preserves_exact_files_for_safe_retry() {
        let root = temp_dir();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();
        let instructions_path = Path::new("AGENTS.md");

        let result = apply_scaffold_with_writer(&plan, |dir, path, contents| {
            if path == instructions_path {
                Err("fixture write failure".into())
            } else {
                write_new_file(dir, path, contents)
            }
        });

        let error = result.unwrap_err();
        assert!(error.contains("fixture write failure"));
        assert!(error.contains("automatic cleanup was skipped"));
        assert!(root.join(".sae/project.toml").is_file());
        assert!(!root.join("AGENTS.md").exists());
        assert_eq!(apply_scaffold(&plan).unwrap(), vec![root.join("AGENTS.md")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_second_scaffold_write_preserves_a_replacement_of_an_earlier_file() {
        let root = temp_dir();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();
        let manifest_path = root.join(".sae/project.toml");

        let result = apply_scaffold_with_writer(&plan, |dir, path, contents| {
            if path == Path::new("AGENTS.md") {
                fs::remove_file(&manifest_path).unwrap();
                fs::write(&manifest_path, "replacement owned by another writer\n").unwrap();
                Err("fixture write failure".into())
            } else {
                write_new_file(dir, path, contents)
            }
        });

        assert!(result.unwrap_err().contains("fixture write failure"));
        assert_eq!(
            fs::read_to_string(&manifest_path).unwrap(),
            "replacement owned by another writer\n"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn scaffold_does_not_follow_sae_symlink_and_preserves_created_file_for_inspection() {
        use std::os::unix::fs::symlink;

        let root = temp_dir();
        let outside = temp_dir();
        let plan = build_plan(Scope::Pc, &root, &[]).unwrap();
        let sae_path = root.join(".sae");
        let moved_sae_path = root.join(".sae-original");
        let outside_manifest = outside.join("pc.toml");

        let result = apply_scaffold_with_writer(&plan, |dir, path, contents| {
            fs::rename(&sae_path, &moved_sae_path).unwrap();
            symlink(&outside, &sae_path).unwrap();
            write_new_file(dir, path, contents)
        });

        assert!(result.is_err());
        assert!(!outside_manifest.exists());
        assert!(moved_sae_path.join("pc.toml").is_file());
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn scaffold_does_not_follow_agents_symlink_and_preserves_manifest_for_inspection() {
        use std::os::unix::fs::symlink;

        let root = temp_dir();
        let outside = temp_dir();
        let plan = build_plan(Scope::Project, &root, &["rust".into()]).unwrap();
        let outside_agents = outside.join("AGENTS.md");

        let result = apply_scaffold_with_writer(&plan, |dir, path, contents| {
            if path == Path::new("project.toml") {
                symlink(&outside_agents, root.join("AGENTS.md")).unwrap();
            }
            write_new_file(dir, path, contents)
        });

        assert!(result.is_err());
        assert!(!outside_agents.exists());
        assert!(root.join(".sae/project.toml").is_file());
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn apply_uses_the_root_directory_opened_when_the_plan_was_built() {
        use std::os::unix::fs::symlink;

        let root = temp_dir();
        let outside = temp_dir();
        let moved_root = root.with_file_name(format!(
            "{}-moved",
            root.file_name().unwrap().to_string_lossy()
        ));
        let plan = build_plan(Scope::Pc, &root, &[]).unwrap();

        fs::rename(&root, &moved_root).unwrap();
        symlink(&outside, &root).unwrap();

        assert!(apply_scaffold(&plan).is_err());

        assert!(!outside.join(".sae").exists());
        assert!(!moved_root.join(".sae").exists());
        fs::remove_file(&root).unwrap();
        fs::remove_dir_all(&moved_root).unwrap();
        fs::remove_dir_all(outside).unwrap();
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
        fs::write(outside.join("pc.toml"), render_manifest(&plan)).unwrap();
        assert!(
            apply_scaffold(&plan)
                .unwrap_err()
                .contains("Cannot safely apply target .sae/pc.toml: conflict")
        );
        assert_eq!(
            fs::read_to_string(outside.join("pc.toml")).unwrap(),
            render_manifest(&plan)
        );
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
