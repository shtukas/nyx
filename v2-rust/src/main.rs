use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use dialoguer::{theme::ColorfulTheme, Input, Select};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;
use walkdir::WalkDir;

const NYX_FILE: &str = "Nyx15.json";
const CACHE_FILE: &str = "/tmp/nyx-cache.json";
const CACHE_TTL_SECS: u64 = 20 * 60;

// ---------- Data models ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Nyx {
    id: String,
    description: String,
    tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    roots: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheEntry {
    id: String,
    description: String,
    tags: Vec<String>,
    path: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
struct Cache {
    // unix timestamp (secs) of creation
    created_at: u64,
    entries: Vec<CacheEntry>,
}

// ---------- CLI ----------

const CONFIG_HELP: &str = "\
CONFIGURATION:

nyx reads ~/nyx-config.json to know where to search. It never creates this
file -- if it is missing, `nyx search` fails with an error.

The file is a JSON object with a single \"roots\" key holding an array of
absolute directory paths:

    {
        \"roots\": [\"/root1\", \"/root2\"]
    }

Each root is walked recursively by `nyx search`, which scans for Nyx15.json
files and collects the directories whose description or tags match. Roots
that do not exist (e.g. an unmounted drive) are skipped with a warning rather
than causing an error, so you can list roots that are only sometimes available.

Scan results are cached at /tmp/nyx-cache.json for 20 minutes to keep searches
fast. Any edit to a Nyx15.json (via `nyx init`, `nyx description`, `nyx tag`,
`nyx node`, or `nyx tags`) invalidates that cache, so the next search rescans
and reflects your changes.

To get started, create the file with your own roots:

    cat > ~/nyx-config.json <<'EOF'
    {
        \"roots\": [\"/Users/me/Projects\", \"/Users/me/Notes\"]
    }
    EOF
";

#[derive(Parser, Debug)]
#[command(
    name = "nyx",
    version,
    about = "Tag and search directories",
    after_help = CONFIG_HELP
)]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Create a Nyx15.json in the current directory
    Init {
        /// Description for this directory
        description: String,
    },
    /// Edit the description of the local nyx file
    Description,
    /// Add a tag to the local nyx file
    Tag,
    /// List / remove / add tags interactively
    Tags,
    /// Create a new node directory on the Desktop and tag it
    Node,
    /// Search all roots for directories whose description or tags contain the
    /// substring. Requires ~/nyx-config.json; see `nyx --help`.
    Search { search_pattern: String },
}

// ---------- Helpers ----------

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn nyx_path() -> PathBuf {
    PathBuf::from(NYX_FILE)
}

fn load_nyx(dir: &Path) -> Result<Nyx> {
    let p = dir.join(NYX_FILE);
    let data = fs::read_to_string(&p)
        .with_context(|| format!("reading {}", p.display()))?;
    let n: Nyx = serde_json::from_str(&data)
        .with_context(|| format!("parsing {}", p.display()))?;
    Ok(n)
}

fn save_nyx(dir: &Path, n: &Nyx) -> Result<()> {
    let p = dir.join(NYX_FILE);
    let data = serde_json::to_string_pretty(n)?;
    fs::write(&p, data).with_context(|| format!("writing {}", p.display()))?;
    // Invalidate the search cache: any edit to a Nyx file means the
    // cached scan may be stale. Removing the file forces a re-scan on
    // the next `nyx search`.
    let _ = fs::remove_file(CACHE_FILE);
    Ok(())
}

fn config_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("cannot find home directory")?;
    Ok(home.join("nyx-config.json"))
}

fn load_config() -> Result<Config> {
    let p = config_path()?;
    let data = fs::read_to_string(&p)
        .with_context(|| format!("reading {}", p.display()))?;
    let c: Config = serde_json::from_str(&data)
        .with_context(|| format!("parsing {}", p.display()))?;
    Ok(c)
}

// Compute YYYY, YYYY-MM, YYYY-MM-DD from the current local date.
fn today_ymd() -> (String, String, String) {
    let now = chrono::Local::now();
    (
        now.format("%Y").to_string(),
        now.format("%m").to_string(),
        now.format("%d").to_string(),
    )
}

// ---------- Commands ----------

fn cmd_init(description: String) -> Result<()> {
    let p = nyx_path();
    if p.exists() {
        bail!("{} already exists", p.display());
    }
    let n = Nyx {
        id: Uuid::new_v4().to_string(),
        description,
        tags: Vec::new(),
    };
    save_nyx(Path::new("."), &n)?;
    println!("Created {}", p.display());
    Ok(())
}

fn cmd_set_description() -> Result<()> {
    let mut n = load_nyx(Path::new("."))?;
    let new_desc: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Description")
        .with_initial_text(&n.description)
        .interact_text()?;
    n.description = new_desc;
    save_nyx(Path::new("."), &n)?;
    println!("Description updated.");
    Ok(())
}

fn cmd_add_tag() -> Result<()> {
    let mut n = load_nyx(Path::new("."))?;
    let tag: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Tag")
        .interact_text()?;
    let tag = tag.trim().to_string();
    if tag.is_empty() {
        bail!("empty tag");
    }
    if n.tags.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
        println!("Tag already exists.");
        return Ok(());
    }
    n.tags.push(tag.clone());
    save_nyx(Path::new("."), &n)?;
    println!("Added tag '{}'.", tag);
    Ok(())
}

fn cmd_tags() -> Result<()> {
    loop {
        let mut n = load_nyx(Path::new("."))?;

        if n.tags.is_empty() {
            println!("No tags.");
        } else {
            // Items = existing tags, plus a sentinel "Add tag" entry.
            let mut items: Vec<String> = n.tags.clone();
            items.push("➕ Add tag…".to_string());

            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Select a tag to remove, or add a new one")
                .items(&items)
                .default(0)
                .interact_opt()?;

            match selection {
                None => return Ok(()), // Ctrl-C / Esc
                Some(idx) if idx == items.len() - 1 => {
                    // Add tag
                    let tag: String = Input::with_theme(&ColorfulTheme::default())
                        .with_prompt("New tag")
                        .interact_text()?;
                    let tag = tag.trim().to_string();
                    if tag.is_empty() {
                        continue;
                    }
                    if !n.tags.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
                        n.tags.push(tag.clone());
                        save_nyx(Path::new("."), &n)?;
                        println!("Added '{}'.", tag);
                    } else {
                        println!("Tag already exists.");
                    }
                    continue;
                }
                Some(idx) => {
                    // Remove selected tag
                    let removed = n.tags.remove(idx);
                    save_nyx(Path::new("."), &n)?;
                    println!("Removed '{}'.", removed);
                    continue;
                }
            }
        }

        // If there were no tags, offer to add one or quit
        let choice = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("What next?")
            .items(&["Add tag", "Done"])
            .default(1)
            .interact_opt()?;
        match choice {
            None | Some(1) => return Ok(()),
            Some(0) => {
                let tag: String = Input::with_theme(&ColorfulTheme::default())
                    .with_prompt("New tag")
                    .interact_text()?;
                let tag = tag.trim().to_string();
                if !tag.is_empty() && !n.tags.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
                    n.tags.push(tag);
                    save_nyx(Path::new("."), &n)?;
                }
            }
            _ => return Ok(()),
        }
    }
}

fn prompt_yes_no(prompt: &str) -> Result<bool> {
    loop {
        let input: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt(prompt)
            .interact_text()?;
        let s = input.trim().to_lowercase();
        match s.as_str() {
            "yes" | "y" => return Ok(true),
            "no" | "n" => return Ok(false),
            _ => println!("Please answer 'yes' or 'no'."),
        }
    }
}

fn cmd_node() -> Result<()> {
    // 1. Ask for the directory name.
    let name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Directory name")
        .interact_text()?;
    let name = name.trim().to_string();
    if name.is_empty() {
        bail!("empty name");
    }
    if name.contains('/') {
        bail!("name must not contain '/'");
    }

    // 2. Create ~/Desktop/<name>.
    let home = dirs::home_dir().context("cannot find home directory")?;
    let desktop = home.join("Desktop");
    if !desktop.is_dir() {
        bail!("{} does not exist", desktop.display());
    }
    let node_dir = desktop.join(&name);
    if node_dir.exists() {
        bail!("{} already exists", node_dir.display());
    }
    fs::create_dir(&node_dir)
        .with_context(|| format!("creating {}", node_dir.display()))?;

    // 3. Ask for a description and write Nyx15.json inside it.
    let description: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Description")
        .interact_text()?;
    let mut n = Nyx {
        id: Uuid::new_v4().to_string(),
        description: description.trim().to_string(),
        tags: Vec::new(),
    };
    save_nyx(&node_dir, &n)?;
    println!("Created {}", node_dir.join(NYX_FILE).display());

    // 4. Prompt for tags until an empty line is entered.
    loop {
        let tag: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("tag")
            .allow_empty(true)
            .interact_text()?;
        let tag = tag.trim().to_string();
        if tag.is_empty() {
            break;
        }
        if n.tags.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
            println!("Tag already exists.");
            continue;
        }
        n.tags.push(tag.clone());
        save_nyx(&node_dir, &n)?;
        println!("Added tag '{}'.", tag);
    }

    // 5. Conditionally offer to move to the timeline.
    let timeline_root = home.join("Galaxy").join("Timeline");
    if !timeline_root.is_dir() {
        return Ok(());
    }

    if !prompt_yes_no("Move the directory to the timeline? (yes/no)")? {
        return Ok(());
    }

    // Compute YYYY, YYYY-MM, YYYY-MM-DD from the current UTC date.
    let (year, month, day) = today_ymd();
    let month_dir_name = format!("{}-{} Nyx Nodes", year, month);
    let dest_dir = timeline_root.join(&year).join(&month_dir_name);
    fs::create_dir_all(&dest_dir)
        .with_context(|| format!("creating {}", dest_dir.display()))?;

    // Rename to "YYYY-MM-DD <name>" and move.
    let new_name = format!("{}-{}-{} {}", year, month, day, name);
    let dest = dest_dir.join(&new_name);
    if dest.exists() {
        bail!("{} already exists", dest.display());
    }
    fs::rename(&node_dir, &dest)
        .with_context(|| format!("moving {} to {}", node_dir.display(), dest.display()))?;
    println!("Moved to {}", dest.display());

    Ok(())
}

// ---------- Search + cache ----------

fn cache_is_fresh(c: &Cache) -> bool {
    now_secs().saturating_sub(c.created_at) < CACHE_TTL_SECS
}

fn read_cache() -> Option<Cache> {
    let data = fs::read_to_string(CACHE_FILE).ok()?;
    let c: Cache = serde_json::from_str(&data).ok()?;
    if cache_is_fresh(&c) {
        Some(c)
    } else {
        None
    }
}

fn write_cache(c: &Cache) -> Result<()> {
    let data = serde_json::to_string(c)?;
    fs::write(CACHE_FILE, data)?;
    Ok(())
}

fn scan_roots(roots: &[String]) -> Vec<CacheEntry> {
    let mut out = Vec::new();
    for root in roots {
        let root_path = Path::new(root);
        if !root_path.exists() {
            eprintln!("(skipping unavailable root {})", root);
            continue;
        }
        for entry in WalkDir::new(root_path).follow_links(false) {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            if !entry.file_type().is_dir() {
                continue;
            }
            let nyx_file = entry.path().join(NYX_FILE);
            if !nyx_file.is_file() {
                continue;
            }
            let data = match fs::read_to_string(&nyx_file) {
                Ok(d) => d,
                Err(_) => continue,
            };
            let n: Nyx = match serde_json::from_str(&data) {
                Ok(n) => n,
                Err(_) => continue,
            };
            out.push(CacheEntry {
                id: n.id,
                description: n.description,
                tags: n.tags,
                path: entry.path().to_path_buf(),
            });
        }
    }
    out
}

fn get_cache() -> Result<Cache> {
    if let Some(c) = read_cache() {
        return Ok(c);
    }
    let cfg = load_config()?;
    let entries = scan_roots(&cfg.roots);
    let cache = Cache {
        created_at: now_secs(),
        entries,
    };
    let _ = write_cache(&cache); // best-effort
    Ok(cache)
}

fn cmd_search(search_pattern: String) -> Result<()> {
    let needle = search_pattern.to_lowercase();
    let cache = get_cache()?;

    let matches: Vec<&CacheEntry> = cache
        .entries
        .iter()
        .filter(|e| {
            e.description.to_lowercase().contains(&needle)
                || e.tags
                    .iter()
                    .any(|t| t.to_lowercase().contains(&needle))
        })
        .collect();

    if matches.is_empty() {
        println!("No directories match '{}'.", search_pattern);
        return Ok(());
    }

    let labels: Vec<String> = matches
        .iter()
        .map(|e| {
            if e.description.is_empty() {
                "(no description)".to_string()
            } else {
                e.description.clone()
            }
        })
        .collect();

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a directory to open in Finder")
        .items(&labels)
        .default(0)
        .interact_opt()?;

    if let Some(idx) = selection {
        let chosen = matches[idx];
        // The `id` unambiguously identifies the directory; we use the
        // cached path here (which is what Finder needs), and print the id
        // for traceability.
        println!("id={} path={}", chosen.id, chosen.path.display());
        Command::new("open")
            .arg(&chosen.path)
            .status()
            .context("running `open`")?;
    }

    Ok(())
}

// ---------- main ----------

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::Init { description } => cmd_init(description),
        Commands::Description => cmd_set_description(),
        Commands::Tag => cmd_add_tag(),
        Commands::Tags => cmd_tags(),
        Commands::Node => cmd_node(),
        Commands::Search { search_pattern } => cmd_search(search_pattern),
    }
}
