use crate::{Backend, CSS_LOADER_VER, Theme, default_mappings, dependency_names, extract_zip};
use reqwest::{Client, Url};
use ring::digest::{Context, SHA256};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs,
    io::{ErrorKind, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::TempDir;

const STAGING: &str = "cssloader-staging-";
const CONFIG: [&str; 2] = ["config_USER.json", "config_ROOT.json"];
pub(super) const SOURCE: &str = "cssloader_source.json";
const MAX_ENTRIES: usize = 5000;
const MAX_ZIP: usize = 128 * 1024 * 1024;
const MAX_INDEX: usize = 5 * 1024 * 1024;

pub(super) struct StagedTheme {
    dir: TempDir,
    token: String,
    path: PathBuf,
    name: String,
    id: String,
}

pub(super) fn clean_staging(root: &Path) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with(STAGING)
            || !entry.file_type().is_ok_and(|ty| ty.is_dir())
        {
            continue;
        }
        let previous = entry.path().join("previous");
        match previous.symlink_metadata() {
            Ok(_) => {
                let recovery = root.join(format!("cssloader-recovery-{}", uuid::Uuid::new_v4()));
                if let Err(error) = fs::rename(&previous, &recovery) {
                    log::warn!("Could not recover {}: {error}", previous.display());
                    continue;
                }
                log::warn!("Recovered previous theme at {}", recovery.display());
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => {
                log::warn!("Could not check {}: {error}", previous.display());
                continue;
            }
        }
        if let Err(error) = fs::remove_dir_all(entry.path()) {
            log::warn!("Could not remove old staging folder: {error}");
        }
    }
}

pub(super) fn remove_if_present(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.to_string()),
        _ => Ok(()),
    }
}

fn client() -> Result<Client, String> {
    Client::builder()
        .https_only(true)
        .user_agent(format!("SDH-CSSLoader/{CSS_LOADER_VER}"))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| e.to_string())
}

fn https(url: &str) -> Result<Url, String> {
    if url.starts_with("https://")
        && let Ok(url) = Url::parse(url)
        && url.has_host()
    {
        return Ok(url);
    }
    Err("Expected an HTTPS URL".into())
}

async fn download(
    request: reqwest::RequestBuilder,
    mut output: impl Write,
    mut remaining: usize,
    sha256: Option<&str>,
) -> Result<(), String> {
    let mut response = request
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| e.to_string())?;
    let mut digest = sha256.map(|_| Context::new(&SHA256));
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        remaining = remaining
            .checked_sub(chunk.len())
            .ok_or("Download is too large")?;
        if let Some(context) = &mut digest {
            context.update(&chunk);
        }
        output.write_all(&chunk).map_err(|e| e.to_string())?;
    }
    if let (Some(expected), Some(context)) = (sha256, digest) {
        use std::fmt::Write;
        let mut hex = String::with_capacity(64);
        for byte in context.finish().as_ref() {
            write!(hex, "{byte:02x}").unwrap();
        }
        if !hex.eq_ignore_ascii_case(expected) {
            return Err("Downloaded ZIP does not match the store's SHA-256 checksum".into());
        }
    }
    Ok(())
}

struct Link {
    url: Url,
    label: String,
    fallback: String,
}

fn zip_stem(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn parse_link(input: &str) -> Result<Link, String> {
    let input = input.trim();
    let path = input
        .strip_prefix("https://github.com/")
        .or_else(|| input.strip_prefix("github.com/"))
        .unwrap_or(input)
        .trim_end_matches('/');
    let (repo_path, branch) = path
        .split_once("/tree/")
        .map_or((path, None), |(repo, branch)| (repo, Some(branch)));
    let valid_part = |part: &str| {
        !matches!(part, "" | "." | "..")
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
    };
    let repo_path = repo_path.strip_suffix(".git").unwrap_or(repo_path);
    if let Some((owner, repo)) = repo_path.split_once('/')
        && valid_part(owner)
        && !owner.contains('.')
        && valid_part(repo)
        && branch.is_none_or(|name| {
            !name.contains(['?', '#', '\\'])
                && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
        })
    {
        let label = format!("github.com/{owner}/{repo}");
        let archive = branch.map_or_else(|| "HEAD".to_owned(), |b| format!("refs/heads/{b}"));
        return Ok(Link {
            url: https(&format!("https://{label}/archive/{archive}.zip"))?,
            label,
            fallback: repo.to_owned(),
        });
    }
    let url = https(input).map_err(|_| "Enter a GitHub repository or an HTTPS ZIP URL")?;
    Ok(Link {
        label: format!("{}{}", url.host_str().unwrap(), url.path()),
        fallback: zip_stem(Path::new(url.path())),
        url,
    })
}

struct StoreEntry {
    theme: Value,
    download: Url,
    sha256: Option<String>,
}

struct Store {
    name: String,
    themes: Vec<StoreEntry>,
}

fn valid_text(text: &str) -> bool {
    text.chars().enumerate().all(|(i, c)| {
        i < 200
            && !c.is_control()
            && !matches!(
                c,
                '\u{061c}'
                    | '\u{200e}'
                    | '\u{200f}'
                    | '\u{202a}'..='\u{202e}'
                    | '\u{2066}'..='\u{2069}'
            )
    })
}

fn display_text(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|s| valid_text(s) && !s.trim().is_empty())
}

fn parse_entry(entry: &Value) -> Option<StoreEntry> {
    let download = https(entry["download"].as_str()?).ok()?;
    let image = match entry.get("image") {
        Some(image) => https(image.as_str()?).ok()?.to_string(),
        None => String::new(),
    };
    let sha256 = match entry.get("sha256") {
        Some(value) => {
            let hash = value.as_str()?;
            if hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
                return None;
            }
            Some(hash.to_owned())
        }
        None => None,
    };
    let manifest_version = match entry.get("manifest_version") {
        Some(value) => value.as_u64()?,
        None => 1,
    };
    Some(StoreEntry {
        theme: json!({
            "id": entry["id"].as_str().filter(|s| !s.trim().is_empty())?,
            "name": display_text(&entry["name"])?,
            "author": display_text(&entry["author"])?, "version": display_text(&entry["version"])?,
            "manifest_version": manifest_version, "image": image
        }),
        download,
        sha256,
    })
}

fn parse_store(index: &Value) -> Result<Store, String> {
    let name = display_text(&index["name"]).ok_or("Invalid store name")?;
    let entries = index["themes"].as_array().ok_or("Missing themes array")?;
    let mut ids = HashSet::new();
    let mut themes = Vec::new();
    for (i, entry) in entries.iter().enumerate() {
        if let Some(theme) = parse_entry(entry)
            && ids.insert(entry["id"].as_str().unwrap())
        {
            themes.push(theme);
        } else {
            log::warn!("Skipping invalid or duplicate theme at index {i} in {name}");
        }
    }
    Ok(Store {
        name: name.to_owned(),
        themes,
    })
}

async fn load_store(client: &Client, url: Url) -> Result<Store, String> {
    let mut bytes = Vec::new();
    let request = client.get(url).timeout(Duration::from_secs(15));
    download(request, &mut bytes, MAX_INDEX, None).await?;
    parse_store(
        &serde_json::from_slice(&bytes).map_err(|e| format!("The store file is not valid: {e}"))?,
    )
}

pub(super) async fn fetch_store(url: &str) -> Result<Value, String> {
    let store = load_store(&client()?, https(url)?).await?;
    let themes = store.themes.into_iter().map(|entry| entry.theme).collect();
    Ok(json!({"name": store.name, "themes": Value::Array(themes)}))
}

fn find_theme(root: &Path) -> Result<PathBuf, String> {
    let mut level = vec![root.to_owned()];
    for depth in 0..=3 {
        let mut candidates = level.iter().filter(|folder| {
            [
                "theme.json",
                "theme.css",
                "libraryroot.custom.css",
                "bigpicture.custom.css",
                "friends.custom.css",
                "webkit.css",
            ]
            .iter()
            .any(|file| folder.join(file).is_file())
        });
        if let Some(folder) = candidates.next() {
            if candidates.next().is_some() {
                return Err("ZIP contains more than one theme".into());
            }
            return Ok(folder.clone());
        }
        if depth == 3 {
            break;
        }
        let mut next = Vec::new();
        for folder in level {
            for entry in fs::read_dir(folder).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                let name = entry.file_name();
                if name != "__MACOSX"
                    && !name.to_string_lossy().starts_with('.')
                    && entry.file_type().map_err(|e| e.to_string())?.is_dir()
                {
                    next.push(entry.path());
                }
            }
        }
        level = next;
    }
    Err("No theme found in ZIP".into())
}

fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty()
        || name.starts_with('.')
        || name.starts_with("cssloader-")
        || name.contains(['/', '\\'])
        || !valid_text(name)
        || [
            "STORE",
            "WATCH",
            "SERVER",
            "NO_DEPS_INSTALL",
            crate::HISTORY_CACHE,
            crate::LIST_CACHE,
        ]
        .contains(&name)
    {
        return Err("Invalid theme name or folder name".into());
    }
    Ok(())
}

fn check_zip(file: &fs::File) -> Result<(), String> {
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    if size > MAX_ZIP as u64 {
        return Err("ZIP is too large".into());
    }
    // Bound the directory allocation before ZipArchive parses it. The comment
    // is at most 65535 bytes, so the end record is always in the tail.
    const END: usize = 22;
    let length = (size as usize).min(END + u16::MAX as usize);
    if length < END {
        return Ok(());
    }
    let mut tail = vec![0; length];
    file.read_exact_at(&mut tail, size - length as u64)
        .map_err(|e| e.to_string())?;
    let record = (0..=length - END).rev().find(|&i| {
        tail[i..].starts_with(b"PK\x05\x06")
            && i + END + u16::from_le_bytes([tail[i + 20], tail[i + 21]]) as usize == length
    });
    // The parser accepts trailing data, which would hide the entry count from this check.
    let i = record.ok_or("Invalid ZIP: no end record")?;
    let entries = u16::from_le_bytes([tail[i + 10], tail[i + 11]]);
    // ZIP64 stores 0xFFFF here and must not reach the parser.
    if entries == u16::MAX || usize::from(entries) > MAX_ENTRIES {
        return Err("ZIP contains too many entries".into());
    }
    Ok(())
}

fn unpack(dir: &Path, zip: &Path, fallback: &str, user: &str) -> Result<Theme, String> {
    let raw = dir.join("raw");
    let file = fs::File::open(zip).map_err(|e| e.to_string())?;
    check_zip(&file)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Invalid ZIP: {e}"))?;
    let mut folders = HashSet::new();
    let limits = (512 * 1024 * 1024, MAX_ENTRIES);
    extract_zip(&mut archive, &raw, Some(limits), &mut folders)?;
    let candidate = find_theme(&raw)?;
    let github_wrapper = candidate.parent() == Some(raw.as_path())
        && folders.len() == 1
        && archive.comment().len() == 40
        && archive.comment().iter().all(u8::is_ascii_hexdigit);
    let folder = if candidate == raw || github_wrapper {
        match fs::read(candidate.join("theme.json")) {
            Ok(bytes) => {
                serde_json::from_slice::<Value>(&bytes).map_err(|e| e.to_string())?["name"]
                    .as_str()
                    .ok_or("Missing theme name")?
                    .to_owned()
            }
            Err(e) if e.kind() == ErrorKind::NotFound => fallback.to_owned(),
            Err(e) => return Err(e.to_string()),
        }
    } else {
        candidate
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned()
    };
    check_name(&folder)?;
    for file in CONFIG {
        remove_if_present(&candidate.join(file))?;
    }
    let package = dir.join("package");
    fs::create_dir(&package).map_err(|e| e.to_string())?;
    let path = package.join(folder);
    fs::rename(candidate, &path).map_err(|e| e.to_string())?;
    let mut arena = Vec::new();
    let theme = Theme::parse(
        &path,
        &path,
        &package,
        user,
        &default_mappings(),
        &mut arena,
    )?;
    check_name(&theme.name)?;
    if !valid_text(theme.get_display_name())
        || !valid_text(&theme.author)
        || !valid_text(&theme.version)
        || dependency_names(&theme.dependencies)
            .iter()
            .any(|name| !valid_text(name))
    {
        return Err("Invalid theme display name, author, version or dependency".into());
    }
    let canonical = path.canonicalize().map_err(|e| e.to_string())?;
    for inject in arena {
        if inject.css.is_none()
            && !inject
                .path
                .canonicalize()
                .is_ok_and(|file| file.starts_with(&canonical) && file.is_file())
        {
            return Err(format!(
                "Missing file or path outside the theme: {}",
                inject
                    .path
                    .strip_prefix(&path)
                    .unwrap_or(&inject.path)
                    .display()
            ));
        }
    }
    Ok(theme)
}

fn check_id(themes: &[Theme], name: &str, id: &str) -> Result<(), String> {
    if let Some(other) = themes.iter().find(|t| t.name != name && t.id == id) {
        return Err(format!("Theme ID is already used by {}", other.name));
    }
    Ok(())
}

impl Backend {
    pub(super) async fn prepare_theme(
        &self,
        kind: &str,
        location: &str,
        id: &str,
    ) -> Result<Value, String> {
        let mut pending = self.pending.lock().await;
        *pending = None;
        let (root, user) = {
            let core = self.core.lock().await;
            (core.root.clone(), core.user.clone())
        };
        let dir = tempfile::Builder::new()
            .prefix(STAGING)
            .tempdir_in(root)
            .map_err(|e| e.to_string())?;
        let location = if kind == "zip" {
            location
        } else {
            location.trim()
        };
        let mut store_version = None;
        let (zip, label, fallback) = match kind {
            "zip" => {
                let zip = PathBuf::from(location);
                if !zip.is_file() {
                    return Err("Select a ZIP file".into());
                }
                let label = zip.file_name().unwrap().to_string_lossy().into_owned();
                let fallback = zip_stem(&zip);
                (zip, label, fallback)
            }
            "link" | "store" => {
                let client = client()?;
                let (link, hash) = if kind == "store" {
                    let url = https(location)?;
                    let store = load_store(&client, url.clone()).await?;
                    let entry = store
                        .themes
                        .into_iter()
                        .find(|entry| entry.theme["id"] == id)
                        .ok_or("Theme not found in store")?;
                    store_version = Some(entry.theme["version"].as_str().unwrap().to_owned());
                    let link = Link {
                        label: format!(
                            "{} ({}{})",
                            store.name,
                            url.host_str().unwrap(),
                            url.path()
                        ),
                        fallback: zip_stem(Path::new(entry.download.path())),
                        url: entry.download,
                    };
                    (link, entry.sha256)
                } else {
                    (parse_link(location)?, None)
                };
                let zip = dir.path().join("download.zip");
                let output = fs::File::create(&zip).map_err(|e| e.to_string())?;
                download(client.get(link.url), output, MAX_ZIP, hash.as_deref()).await?;
                (zip, link.label, link.fallback)
            }
            _ => return Err("Unknown theme source".into()),
        };
        let (dir, theme) = tokio::task::spawn_blocking(move || {
            unpack(dir.path(), &zip, &fallback, &user).map(|theme| (dir, theme))
        })
        .await
        .map_err(|e| e.to_string())??;
        let core = self.core.lock().await;
        check_id(&core.themes, &theme.name, &theme.id)?;
        let replaces = core
            .themes
            .iter()
            .find(|t| t.name == theme.name)
            .map(|old| json!({"name": old.name, "version": old.version, "source": old.source}));
        let mut missing = dependency_names(&theme.dependencies);
        missing.retain(|name| !core.themes.iter().any(|t| t.name == *name));
        drop(core);
        let source = json!({
            "kind": kind, "location": location, "label": label,
            "id": if kind == "store" { id } else { "" },
            "version": store_version.as_deref().unwrap_or(&theme.version)
        });
        fs::write(theme.theme_path.join(SOURCE), source.to_string()).map_err(|e| e.to_string())?;
        let token = uuid::Uuid::new_v4().to_string();
        let result = json!({
            "token": token, "name": theme.name, "display_name": theme.get_display_name(),
            "author": theme.author, "version": theme.version, "source": source,
            "missing_dependencies": missing, "replaces": replaces
        });
        *pending = Some(StagedTheme {
            dir,
            token,
            path: theme.theme_path,
            name: theme.name,
            id: theme.id,
        });
        Ok(result)
    }

    pub(super) async fn discard_theme(&self, token: &str) {
        self.pending
            .lock()
            .await
            .take_if(|stage| stage.token == token);
    }

    pub(super) async fn commit_theme(&self, token: &str) -> Result<(), String> {
        let stage = self
            .pending
            .lock()
            .await
            .take_if(|stage| stage.token == token)
            .ok_or("Theme preview has expired")?;
        let _mutation = self.mutations.lock().await;
        let core = self.core.lock().await;
        check_id(&core.themes, &stage.name, &stage.id)?;
        let old = core.themes.iter().find(|t| t.name == stage.name);
        let destination = core.root.join(stage.path.file_name().unwrap());
        if old.is_none_or(|t| t.theme_path != destination)
            && (destination.try_exists().map_err(|e| e.to_string())? || destination.is_symlink())
        {
            return Err("Another folder already exists at the install location".into());
        }
        let backup = stage.dir.path().join("previous");
        if let Some(old) = old {
            for file in CONFIG {
                let config = old.config_path.join(file);
                if config.try_exists().map_err(|e| e.to_string())? {
                    fs::copy(config, stage.path.join(file)).map_err(|e| e.to_string())?;
                }
            }
            fs::rename(&old.theme_path, &backup).map_err(|e| e.to_string())?;
        }
        if let Err(error) = fs::rename(stage.path, destination) {
            if let Some(old) = old
                && let Err(restore) = fs::rename(&backup, &old.theme_path)
            {
                let recovery = core.root.join(format!("cssloader-recovery-{token}"));
                if fs::rename(&backup, &recovery).is_err() {
                    let _ = stage.dir.keep();
                    return Err(format!(
                        "Restore failed ({restore}); backup: {}",
                        backup.display()
                    ));
                }
                return Err(format!(
                    "Restore failed ({restore}); backup: {}",
                    recovery.display()
                ));
            }
            return Err(error.to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dispatch;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

    fn archive(dir: &Path, files: &[(&str, &str)], github: bool) -> PathBuf {
        let path = dir.join("Example.zip");
        let mut writer = ZipWriter::new(fs::File::create(&path).unwrap());
        if github {
            writer.set_comment("a".repeat(40));
        }
        for &(name, data) in files {
            writer
                .start_file(name, SimpleFileOptions::default())
                .unwrap();
            writer.write_all(data.as_bytes()).unwrap();
        }
        writer.finish().unwrap();
        path
    }

    async fn prepare(backend: &Backend, zip: &Path) -> Result<Value, String> {
        backend
            .prepare_theme("zip", zip.to_str().unwrap(), "")
            .await
    }

    #[test]
    fn links() {
        for (input, archive) in [
            (" owner/repo ", "HEAD"),
            ("github.com/owner/repo.git/", "HEAD"),
            ("https://github.com/owner/repo/", "HEAD"),
            (
                "https://github.com/owner/repo/tree/foo/bar",
                "refs/heads/foo/bar",
            ),
        ] {
            let link = parse_link(input).unwrap();
            assert_eq!(link.label, "github.com/owner/repo");
            assert_eq!(link.fallback, "repo");
            assert_eq!(
                link.url.as_str(),
                format!("https://github.com/owner/repo/archive/{archive}.zip")
            );
        }
        let url = "https://example.org/files/theme.zip?download=1";
        let direct = parse_link(url).unwrap();
        assert_eq!(direct.url.as_str(), url);
        assert_eq!(direct.label, "example.org/files/theme.zip");
        assert_eq!(direct.fallback, "theme");
        for bad in [
            "http://example.org/t.zip",
            "github.com/user",
            "owner/",
            "../repo",
            "x/y/z",
        ] {
            assert!(parse_link(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn invalid_entries_do_not_break_a_store() {
        let good = json!({
            "id": "A", "name": "Theme", "author": "Author", "version": "v2",
            "download": "https://example.org/a.zip"
        });
        let mut entries = vec![good.clone(), good.clone()];
        for (field, value) in [
            ("download", "http://example.org/zip"),
            ("image", "http://example.org/image"),
            ("name", " "),
            ("sha256", "no"),
            ("author", ""),
            ("version", ""),
            ("id", ""),
        ] {
            let mut bad = good.clone();
            bad["id"] = json!(field);
            bad[field] = json!(value);
            entries.push(bad);
        }
        let store = parse_store(&json!({"name": "Store", "themes": entries})).unwrap();
        assert_eq!(store.themes.len(), 1);
        assert_eq!(store.themes[0].theme["id"], "A");
        assert_eq!(store.themes[0].theme["image"], "");
        assert!(store.themes[0].theme.get("download").is_none());
        assert!(parse_store(&json!({"name": "", "themes": []})).is_err());
        assert!(parse_store(&json!({"name": "Store", "themes": {}})).is_err());
    }

    #[tokio::test]
    async fn bad_checksum_rejects_download() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/file.zip", listener.local_addr().unwrap());
        assert!(https(&url).is_err());
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; 1024];
            assert!(socket.read(&mut request).await.unwrap() > 0);
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabc")
                .await
                .unwrap();
        });
        let client = Client::builder().no_proxy().build().unwrap();
        let error = download(client.get(&url), Vec::new(), MAX_ZIP, Some(&"0".repeat(64)))
            .await
            .unwrap_err();
        assert!(error.contains("SHA-256"));
        server.await.unwrap();
    }

    #[test]
    fn extraction_limits_apply_to_the_whole_archive() {
        let dir = tempfile::tempdir().unwrap();
        let path = archive(dir.path(), &[("first", "123"), ("second", "abc")], false);
        for (bytes, entries, expected) in [(5, 2, "too large"), (6, 1, "too many")] {
            let mut zip = ZipArchive::new(fs::File::open(&path).unwrap()).unwrap();
            let limits = Some((bytes, entries));
            let error = extract_zip(&mut zip, dir.path(), limits, &mut HashSet::new()).unwrap_err();
            assert!(error.contains(expected));
        }
    }

    #[tokio::test]
    async fn unsafe_or_ambiguous_packages_are_not_staged() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        for (files, expected) in [
            (vec![("../escape", "")], "escapes"),
            (
                vec![("A/theme.css", ""), ("B/theme.css", "")],
                "more than one",
            ),
            (vec![("README", "")], "No theme"),
            (vec![("cssloader-images/theme.css", "")], "Invalid theme"),
            (
                vec![("theme.json", r#"{"name":"A","inject":{"../a.css":[]}}"#)],
                "Missing file",
            ),
            (
                vec![("theme.json", r#"{"name":"A","inject":{"/etc/hosts":[]}}"#)],
                "outside",
            ),
            (
                vec![("theme.json", r#"{"name":"A","inject":{"missing.css":[]}}"#)],
                "Missing file",
            ),
            (
                vec![(
                    "theme.json",
                    r#"{"name":"A","patches":{"test":{"Yes":{"/etc/hosts":[]}}}}"#,
                )],
                "outside",
            ),
        ] {
            let zip = archive(dir.path(), &files, false);
            let error = prepare(&backend, &zip).await.unwrap_err();
            assert!(error.contains(expected), "{error}");
            assert!(backend.pending.lock().await.is_none());
            assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        }
    }

    #[tokio::test]
    async fn replacement_keeps_settings_and_tracks_source() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        let old = root.join("old");
        fs::create_dir_all(&old).unwrap();
        fs::write(
            old.join("theme.json"),
            r#"{"name":"Example","version":"1"}"#,
        )
        .unwrap();
        let config = r#"{"active":false,"Mode":"Dark"}"#;
        fs::write(old.join(CONFIG[0]), config).unwrap();
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        let zip = archive(
            dir.path(),
            &[
                (
                    "repo-main/theme.json",
                    r#"{"name":"Example","version":"2","dependencies":["Other"],"inject":{"file.css":[]}}"#,
                ),
                ("repo-main/file.css", "body {}"),
                ("repo-main/config_USER.json", "{}"),
                ("repo-main/config_ROOT.json", "{}"),
                ("repo-main/cssloader_source.json", "{}"),
            ],
            true,
        );
        let preview = prepare(&backend, &zip).await.unwrap();
        assert_eq!(preview["missing_dependencies"], json!(["Other"]));
        assert_eq!(
            preview["replaces"],
            json!({"name":"Example","version":"1","source":null})
        );
        assert!(old.is_dir());
        assert!(!root.join("Example").exists());
        assert!(backend.commit_theme("wrong").await.is_err());
        dispatch(&backend, "commit_theme", vec![preview["token"].clone()])
            .await
            .unwrap();
        let new = root.join("Example");
        assert!(!old.exists());
        assert_eq!(fs::read_to_string(new.join(CONFIG[0])).unwrap(), config);
        assert!(!new.join(CONFIG[1]).exists());
        assert!(new.join("file.css").is_file());
        backend.load(false).await.unwrap();
        let themes = dispatch(&backend, "get_themes", vec![]).await.unwrap();
        assert_eq!(themes[0]["source"], preview["source"]);
        assert_eq!(themes[0]["source"]["version"], "2");
        assert_eq!(themes[0]["source"]["label"], "Example.zip");
    }

    #[tokio::test]
    async fn prepare_and_discard_clean_up_only_the_expected_stage() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        let zip = archive(dir.path(), &[("theme.css", "body {}")], false);
        let first = prepare(&backend, &zip).await.unwrap();
        let original = fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
        let second = prepare(&backend, &zip).await.unwrap();
        assert_eq!(second["name"], "Example");
        assert!(!original.exists());
        backend
            .discard_theme(first["token"].as_str().unwrap())
            .await;
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        backend
            .discard_theme(second["token"].as_str().unwrap())
            .await;
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    }

    #[tokio::test]
    async fn unrelated_themes_cannot_be_overwritten_by_id_or_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        let existing = root.join("Existing/theme.json");
        fs::create_dir_all(existing.parent().unwrap()).unwrap();
        let manifest = r#"{"name":"Original","id":"original"}"#;
        fs::write(&existing, manifest).unwrap();
        let backend = Backend::open_for_tests(root, "test").await.unwrap();
        let zip = archive(
            dir.path(),
            &[("theme.json", r#"{"name":"Other","id":"original"}"#)],
            false,
        );
        assert!(prepare(&backend, &zip).await.unwrap_err().contains("ID"));
        let zip = archive(
            dir.path(),
            &[("Existing/theme.json", r#"{"name":"Other"}"#)],
            false,
        );
        let preview = prepare(&backend, &zip).await.unwrap();
        assert!(
            backend
                .commit_theme(preview["token"].as_str().unwrap())
                .await
                .is_err()
        );
        assert_eq!(fs::read_to_string(existing).unwrap(), manifest);
    }

    #[tokio::test]
    async fn replacement_preserves_symlink_target_and_archive_folder_name() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        let external = dir.path().join("external");
        fs::create_dir(&external).unwrap();
        fs::create_dir(&root).unwrap();
        fs::write(external.join("theme.json"), r#"{"name":"Example"}"#).unwrap();
        std::os::unix::fs::symlink(&external, root.join("Old")).unwrap();
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        let zip = archive(
            dir.path(),
            &[("wrapper/Folder/theme.json", r#"{"name":"Example"}"#)],
            true,
        );
        let preview = prepare(&backend, &zip).await.unwrap();
        backend
            .commit_theme(preview["token"].as_str().unwrap())
            .await
            .unwrap();
        assert!(external.join("theme.json").is_file());
        assert!(!root.join("Old").is_symlink());
        assert!(root.join("Folder/theme.json").is_file());
    }

    #[test]
    fn rejects_reserved_names() {
        for name in [
            "STORE",
            "WATCH",
            "SERVER",
            "NO_DEPS_INSTALL",
            "mappings.json",
            "css_translations.json",
        ] {
            assert!(check_name(name).is_err(), "{name}");
        }
        assert!(check_name("Store").is_ok());
        assert!(check_name("Mappings.json").is_ok());
    }

    #[test]
    fn store_rejects_unsafe_display_text() {
        let entry = |id: &str, name: &str, author: &str, version: &str| {
            json!({
                "id": id, "name": name, "author": author, "version": version,
                "download": "https://example.org/a.zip"
            })
        };
        let good = entry("A", "Theme", "Author", "v1");
        let too_long = "a".repeat(201);
        for bad in [
            entry("B", "The\u{202e}me", "Author", "v1"),
            entry("B", "Theme", "Au\u{200f}thor", "v1"),
            entry("B", "Theme", "Author", "v\u{0007}1"),
            entry("B", too_long.as_str(), "Author", "v1"),
            entry("B", "Theme", too_long.as_str(), "v1"),
            entry("B", "Theme", "Author", too_long.as_str()),
        ] {
            let store = parse_store(&json!({
                "name": "Store", "themes": [good.clone(), bad]
            }))
            .unwrap();
            assert_eq!(store.themes.len(), 1);
        }
        for name in ["Store\u{2066}".to_owned(), "S".repeat(201)] {
            assert!(parse_store(&json!({"name": name, "themes": []})).is_err());
        }
    }

    #[test]
    fn limits_local_zip_imports() {
        let dir = tempfile::tempdir().unwrap();
        let make = |files: Vec<(String, String)>| {
            let path = dir.path().join(format!("test{}.zip", files.len()));
            let mut writer = ZipWriter::new(fs::File::create(&path).unwrap());
            for (name, data) in files {
                writer
                    .start_file(&name, SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(data.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
            path
        };
        let deep = (0..32).map(|_| "a").collect::<Vec<_>>().join("/") + "/theme.css";
        for (files, expected) in [
            (
                vec![("Foo/../Bar/x".to_owned(), "body".to_owned())],
                "escapes",
            ),
            (
                (0..5001)
                    .map(|i| (format!("f{i}"), String::new()))
                    .collect(),
                "too many entries",
            ),
            (
                vec![(
                    "theme.json".to_owned(),
                    format!(r#"{{"name":"A","padding":"{}"}}"#, "x".repeat(1024 * 1024)),
                )],
                "too large",
            ),
        ] {
            let path = make(files);
            let dir = tempfile::tempdir().unwrap();
            let error = unpack(dir.path(), &path, "fallback", "test").err().unwrap();
            assert!(error.contains(expected), "{error}");
        }
        let path = make(vec![(deep, "body".into())]);
        let dir = tempfile::tempdir().unwrap();
        let error = unpack(dir.path(), &path, "fallback", "test").err().unwrap();
        assert!(error.contains("too deep"), "{error}");
        let file = fs::File::create(dir.path().join("huge.zip")).unwrap();
        file.set_len(MAX_ZIP as u64 + 1).unwrap();
        assert!(check_zip(&file).unwrap_err().contains("too large"));
        let mut bytes = Vec::new();
        {
            let mut writer = ZipWriter::new(std::io::Cursor::new(&mut bytes));
            writer
                .start_file("a", SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"a").unwrap();
            writer.finish().unwrap();
        }
        let end = bytes.len() - 22;
        bytes[end + 10] = 0xff;
        bytes[end + 11] = 0xff;
        let path = dir.path().join("zip64.zip");
        fs::write(&path, &bytes).unwrap();
        let error = check_zip(&fs::File::open(&path).unwrap()).unwrap_err();
        assert!(error.contains("too many entries"), "{error}");
    }

    #[tokio::test]
    async fn rejects_unsafe_theme_text() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        for manifest in [
            json!({"name": "Bad\u{202e}"}),
            json!({"name": "Theme", "display_name": "D\u{200e}"}),
            json!({"name": "Theme", "author": "A\u{0000}"}),
            json!({"name": "Theme", "version": "v".repeat(201)}),
        ] {
            let text = manifest.to_string();
            let zip = archive(dir.path(), &[("theme.json", text.as_str())], false);
            assert!(prepare(&backend, &zip).await.is_err());
            assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        }
        let zip = archive(
            dir.path(),
            &[("theme.json", r#"{"name":"Good","author":""}"#)],
            false,
        );
        let preview = prepare(&backend, &zip).await.unwrap();
        assert_eq!(preview["author"], "");
    }

    #[test]
    fn staging_recovery_moves_previous() {
        let root = tempfile::tempdir().unwrap();
        let stage = root.path().join("cssloader-staging-test");
        fs::create_dir_all(stage.join("previous")).unwrap();
        fs::write(stage.join("previous/theme.json"), "{}").unwrap();
        clean_staging(root.path());
        assert!(!stage.exists());
        let recovered: Vec<_> = fs::read_dir(root.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(recovered.len(), 1);
        assert!(
            recovered[0]
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("cssloader-recovery-")
        );
        assert!(recovered[0].join("theme.json").is_file());
    }
}
