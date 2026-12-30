mod browser;
mod images;
mod install;
pub mod model;
mod server;

use browser::Browser;
use decky_plugin::{Context, Env, serde_json::Value};
use model::{
    CSS_LOADER_VER, ClassMappings, FLAG_KEEP_DEPENDENCIES, FLAG_PRESET, Inject, Theme,
    default_mappings, dependency_names, load_class_mappings, parse_class_mappings,
    readable_class_names,
};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::{Map, json};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{Read, Seek, Write},
    path::{Component, Path, PathBuf},
    sync::{Arc, OnceLock, Weak},
    time::{Duration, Instant, SystemTime},
};
use tokio::sync::{Mutex, watch};

static BACKEND: OnceLock<Arc<Backend>> = OnceLock::new();
const SERVER_PORT: u16 = 35821;
const MAX_MANIFEST_VERSION: u64 = 9;
const MAPPING_REFRESH_INTERVAL: Duration = Duration::from_secs(60 * 60);
const HISTORY_URL: &str = "https://beallio.github.io/steamui-watch/mappings.json";
const HISTORY_CACHE: &str = "mappings.json";
const LIST_CACHE: &str = "css_translations.json";

#[derive(PartialEq, Eq)]
struct MappingTarget {
    version: String,
    branch: &'static str,
}

impl MappingTarget {
    fn key(&self) -> (&str, &str) {
        (&self.version, self.branch)
    }
}

struct MappingSource {
    version: Option<String>,
    cached: bool,
}

struct Core {
    root: PathBuf,
    user: String,
    steam: PathBuf,
    themes: Vec<Theme>,
    injects: Vec<Inject>,
    ordered_injects: Vec<usize>,
    errors: Vec<Value>,
    class_mappings: HashMap<String, String>,
    mapping_source: Option<MappingSource>,
    last_mapping_fetch: Option<SystemTime>,
    /// URL and ETag of the mappings now in `class_mappings`.
    mapping_etag: Option<(&'static str, String)>,
    observed_version: Option<String>,
    /// Last requested 2.2 client, including attempts that needed the 2.1 fallback.
    mapping_target: Option<MappingTarget>,
    busy: bool,
    server: Option<tokio::task::JoinHandle<()>>,
    watcher: Option<RecommendedWatcher>,
}

pub struct Backend {
    core: Mutex<Core>,
    mutations: Mutex<()>,
    pending: Mutex<Option<install::StagedTheme>>,
    mapping_fetch: Mutex<()>,
    browser: Arc<Browser>,
    ready: watch::Sender<bool>,
}

impl Backend {
    fn from_env(env: &Env) -> Result<Arc<Self>, String> {
        let home = env.home.clone().into_os_string();
        let home = if home.is_empty() {
            dirs_home()
        } else {
            PathBuf::from(home)
        };
        let decky_home = if env.decky_home.as_os_str().is_empty() {
            home.join("homebrew")
        } else {
            env.decky_home.clone()
        };
        let root = decky_home.join("themes");
        fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let steam = home.join(".steam/steam");
        let (ready, _) = watch::channel(false);
        Ok(Arc::new(Self {
            core: Mutex::new(Core {
                root,
                user: if env.user.is_empty() {
                    "user".into()
                } else {
                    env.user.clone()
                },
                steam,
                themes: Vec::new(),
                injects: Vec::new(),
                ordered_injects: Vec::new(),
                errors: Vec::new(),
                class_mappings: HashMap::new(),
                mapping_source: None,
                last_mapping_fetch: None,
                mapping_etag: None,
                observed_version: None,
                mapping_target: None,
                busy: false,
                server: None,
                watcher: None,
            }),
            mutations: Mutex::new(()),
            pending: Mutex::new(None),
            mapping_fetch: Mutex::new(()),
            browser: Browser::new(),
            ready,
        }))
    }

    pub async fn open_for_tests(root: PathBuf, user: &str) -> Result<Arc<Self>, String> {
        fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let (ready, _) = watch::channel(true);
        let home = root.parent().unwrap_or(&root).to_path_buf();
        let backend = Arc::new(Self {
            core: Mutex::new(Core {
                root,
                user: user.to_owned(),
                steam: home.join(".steam/steam"),
                themes: Vec::new(),
                injects: Vec::new(),
                ordered_injects: Vec::new(),
                errors: Vec::new(),
                class_mappings: HashMap::new(),
                mapping_source: None,
                last_mapping_fetch: None,
                mapping_etag: None,
                observed_version: None,
                mapping_target: None,
                busy: false,
                server: None,
                watcher: None,
            }),
            mutations: Mutex::new(()),
            pending: Mutex::new(None),
            mapping_fetch: Mutex::new(()),
            browser: Browser::new(),
            ready,
        });
        backend.core.lock().await.load_cached_mappings();
        backend.load(false).await?;
        Ok(backend)
    }

    async fn wait_ready(&self) {
        let mut receiver = self.ready.subscribe();
        while !*receiver.borrow() {
            if receiver.changed().await.is_err() {
                break;
            }
        }
    }

    async fn initialize(self: &Arc<Self>) -> Result<(), String> {
        {
            let mut core = self.core.lock().await;
            install::clean_staging(&core.root);
            core.load_cached_mappings();
        }
        log::info!("Initializing css loader; max manifest version: {CSS_LOADER_VER}");
        self.create_steam_symlink().await;
        self.load(false).await?;
        self.core.lock().await.remove_unused_images();
        let settings = {
            let core = self.core.lock().await;
            (
                store_or_file_config(&core.root, "watch"),
                store_or_file_config(&core.root, "server"),
                core.themes.len(),
                core.injects.iter().filter(|x| x.enabled).count(),
            )
        };
        if settings.0 {
            let _ = self.toggle_watch_state(true, false).await;
        } else {
            log::info!("Not observing themes folder for file changes");
        }
        log::info!(
            "Initialized css loader. Found {} themes. Total {} injects, {} injected",
            settings.2,
            self.core.lock().await.injects.len(),
            settings.3
        );
        if settings.1
            && let Err(error) = self.enable_server(SERVER_PORT).await
        {
            log::error!("CSS_Loader server failed to start: {error}");
        }
        let backend = Arc::downgrade(self);
        tokio::spawn(async move {
            fetch_mappings_periodically(backend).await;
        });
        self.browser.start(Arc::downgrade(self));
        Ok(())
    }

    async fn create_steam_symlink(&self) {
        let core = self.core.lock().await;
        let destination = core.steam.join("steamui/themes_custom");
        if !destination.exists()
            && let Err(error) = std::os::unix::fs::symlink(&core.root, &destination)
        {
            log::warn!("Failed to create Steam theme symlink: {error}");
        }
    }

    async fn load(&self, inject_now: bool) -> Result<(), String> {
        let mut core = self.core.lock().await;
        load_core(&mut core, &self.browser, inject_now).await
    }

    async fn reset(&self) -> Value {
        let _mutation = self.mutations.lock().await;
        self.core.lock().await.busy = true;
        self.browser.clear_pending().await;
        if let Err(error) = self.load(true).await {
            log::error!("Reset failed: {error}");
        }
        self.browser.commit_all(true).await;
        let errors = {
            let mut core = self.core.lock().await;
            core.busy = false;
            core.errors.clone()
        };
        json!({"fails": errors})
    }

    async fn enable_server(self: &Arc<Self>, port: u16) -> Result<u16, String> {
        let mut core = self.core.lock().await;
        if core.server.is_some() {
            return Err("Nothing to do!".into());
        }
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
            .await
            .map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let cef_flag = core.steam.join(".cef-enable-remote-debugging");
        if !cef_flag.exists()
            && let Err(error) = fs::write(cef_flag, [])
        {
            log::warn!("Failed to create steam cef flag. {error}");
        }
        core.server = Some(server::start(Arc::downgrade(self), listener));
        log::info!("Started CSS_Loader server on port {port}");
        Ok(port)
    }

    async fn disable_server(&self) -> Value {
        let mut core = self.core.lock().await;
        let Some(task) = core.server.take() else {
            return result(false, "Nothing to do!");
        };
        // Wait for the listener to drop before another enable can bind the port.
        task.abort();
        let _ = task.await;
        result(true, "Success")
    }

    async fn toggle_watch_state(self: &Arc<Self>, enable: bool, only_this_session: bool) -> Value {
        let mut core = self.core.lock().await;
        if enable && core.watcher.is_none() {
            let (sender, mut receiver) =
                tokio::sync::mpsc::unbounded_channel::<notify::Result<notify::Event>>();
            let mut watcher = match notify::recommended_watcher(move |event| {
                let _ = sender.send(event);
            }) {
                Ok(watcher) => watcher,
                Err(error) => return result(false, error.to_string()),
            };
            if let Err(error) = watcher.watch(&core.root, RecursiveMode::Recursive) {
                return result(false, error.to_string());
            }
            core.watcher = Some(watcher);
            if !only_this_session {
                let _ = store_write(&core.root, "watch", "1");
            }
            log::info!("Observing themes folder for file changes");
            let root = core.root.clone();
            let weak = Arc::downgrade(self);
            tokio::spawn(async move {
                let mut last = Instant::now() - Duration::from_secs(2);
                while let Some(event) = receiver.recv().await {
                    let Ok(event) = event else {
                        continue;
                    };
                    if !event.kind.is_modify()
                        || event.paths.iter().all(|path| {
                            path.strip_prefix(&root)
                                .ok()
                                .and_then(|path| path.iter().next())
                                .is_some_and(|name| {
                                    name.to_string_lossy().starts_with("cssloader-")
                                })
                        })
                        || event.paths.iter().any(|path| path.is_dir())
                    {
                        continue;
                    }
                    if !event.paths.iter().any(|path| {
                        path.to_string_lossy().ends_with(".css")
                            || path.to_string_lossy().ends_with("theme.json")
                    }) {
                        continue;
                    }
                    let now = Instant::now();
                    if now.duration_since(last) <= Duration::from_secs(1) {
                        continue;
                    }
                    if let Some(backend) = weak.upgrade() {
                        if backend.core.lock().await.busy {
                            continue;
                        }
                        last = now;
                        log::info!("Reloading themes due to FS event");
                        let _ = backend.reset().await;
                    } else {
                        break;
                    }
                }
            });
            result(true, "Success")
        } else if core.watcher.is_some() && !enable {
            log::info!("Stopping observer");
            core.watcher.take();
            if !only_this_session {
                let _ = store_write(&core.root, "watch", "0");
            }
            result(true, "Success")
        } else {
            result(false, "Nothing to do!")
        }
    }

    async fn set_theme_state(
        &self,
        name: &str,
        state: bool,
        set_deps: bool,
        set_deps_value: bool,
    ) -> Value {
        let _mutation = self.mutations.lock().await;
        let mut core = self.core.lock().await;
        let Some(index) = core.themes.iter().position(|x| x.name == name) else {
            return result(false, format!("Did not find theme {name}"));
        };
        let outcome = if state {
            enable_theme(
                &mut core,
                &self.browser,
                index,
                set_deps,
                set_deps_value,
                &[],
                0,
            )
            .await
        } else {
            let keep_dependencies = core.themes[index]
                .flags
                .iter()
                .any(|x| x == FLAG_KEEP_DEPENDENCIES);
            disable_theme(&mut core, &self.browser, index, keep_dependencies, 0).await
        };
        drop(core);
        self.browser.commit_all(false).await;
        result(outcome.0, &outcome.1)
    }

    async fn set_patch(&self, theme_name: &str, patch_name: &str, value: &str) -> Value {
        let _mutation = self.mutations.lock().await;
        let mut core = self.core.lock().await;
        let Some(theme_index) = core.themes.iter().position(|x| x.name == theme_name) else {
            return result(false, format!("Did not find theme '{theme_name}'"));
        };
        let Some(patch_index) = core.themes[theme_index]
            .patches
            .iter()
            .position(|x| x.name == patch_name)
        else {
            return result(
                false,
                format!("Did not find patch '{patch_name}' for theme '{theme_name}'"),
            );
        };
        if core.themes[theme_index].patches[patch_index].value == value {
            return result(true, "Already injected");
        }
        if core.themes[theme_index].patches[patch_index]
            .options
            .contains_key(value)
        {
            core.themes[theme_index].patches[patch_index].value = value.to_owned();
        }
        if core.themes[theme_index].enabled {
            remove_patch(&mut core, &self.browser, theme_index, patch_index).await;
            let _ = inject_patch(&mut core, &self.browser, theme_index, patch_index, true).await;
        }
        let user = core.user.clone();
        let _ = core.themes[theme_index].save(&user);
        drop(core);
        self.browser.commit_all(false).await;
        result(true, "Success")
    }

    async fn set_component(
        &self,
        theme_name: &str,
        patch_name: &str,
        component_name: &str,
        value: &str,
    ) -> Value {
        let _mutation = self.mutations.lock().await;
        let mut core = self.core.lock().await;
        let Some(theme_index) = core.themes.iter().position(|x| x.name == theme_name) else {
            return result(false, format!("Did not find theme '{theme_name}'"));
        };
        let Some(patch_index) = core.themes[theme_index]
            .patches
            .iter()
            .position(|x| x.name == patch_name)
        else {
            return result(
                false,
                format!("Did not find patch '{patch_name}' for theme '{theme_name}'"),
            );
        };
        let Some(component_index) = core.themes[theme_index].patches[patch_index]
            .components
            .iter()
            .position(|x| x.name == component_name)
        else {
            return result(
                false,
                format!("Failed to find component '{component_name}'"),
            );
        };
        let component = &core.themes[theme_index].patches[patch_index].components[component_index];
        let inject_id = component.inject_id;
        let is_image = component.kind == "image-picker";
        core.themes[theme_index].patches[patch_index].components[component_index].value =
            value.to_owned();
        if let Err(error) = update_component(&mut core, theme_index, patch_index, component_index) {
            return result(false, &error);
        }
        if core.injects[inject_id].enabled
            && let Err(error) = inject_one(&mut core, &self.browser, inject_id, true).await
        {
            return result(false, &error);
        }
        let user = core.user.clone();
        let _ = core.themes[theme_index].save(&user);
        if is_image {
            core.remove_unused_images();
        }
        drop(core);
        self.browser.commit_all(false).await;
        result(true, "Success")
    }

    async fn delete_theme(&self, name: &str) -> Value {
        let _mutation = self.mutations.lock().await;
        let mut core = self.core.lock().await;
        let Some(index) = core.themes.iter().position(|x| x.name == name) else {
            return result(false, format!("Could not find theme {name}"));
        };
        if core.themes[index].bundled {
            return result(false, "Can't delete a bundled theme");
        }
        remove_theme(&mut core, &self.browser, index).await;
        let outcome = match fs::remove_dir_all(&core.themes[index].theme_path) {
            Ok(()) => {
                core.themes.remove(index);
                rebuild_inject_indices(&mut core);
                core.remove_unused_images();
                result(true, "Success")
            }
            Err(error) => result(false, error),
        };
        drop(core);
        // The theme is disabled even if its directory could not be deleted.
        self.browser.commit_all(false).await;
        outcome
    }

    async fn generate_preset(&self, name: &str, selected: Option<&[String]>) -> Value {
        let mut core = self.core.lock().await;
        let mut dependencies = Map::new();
        for theme in &core.themes {
            let include = selected.map_or(theme.enabled, |names| names.contains(&theme.name));
            if include && !theme.flags.iter().any(|x| x == FLAG_PRESET) {
                let mut patches = Map::new();
                for patch in &theme.patches {
                    patches.insert(patch.name.clone(), patch.get_value());
                }
                dependencies.insert(theme.name.clone(), Value::Object(patches));
            }
        }
        generate_preset_core(&mut core, name, dependencies)
    }

    async fn download_theme(&self, id: &str, base_url: &str) -> Result<Value, String> {
        let (root, local, no_deps) = {
            let core = self.core.lock().await;
            (
                core.root.clone(),
                core.themes
                    .iter()
                    .map(|x| x.name.clone())
                    .collect::<Vec<_>>(),
                store_or_file_config(&core.root, "no_deps_install"),
            )
        };
        match install_theme(id, base_url, &root, &local, no_deps).await {
            Ok(()) => Ok(result(true, "Success")),
            Err(error)
                if error
                    == "Manifest version of themedb entry is unsupported by this version of CSS_Loader" =>
            {
                Err(error)
            }
            Err(error) => Ok(result(false, error)),
        }
    }

    async fn fetch_mappings(&self) -> Value {
        match fetch_class_mappings(self, true).await {
            Ok(message) => result(true, message),
            Err(error) => result(false, error),
        }
    }

    // A Steam restart replaces the CEF connection, not this backend. Do not wait for
    // an in-flight download to apply the local history to the new client.
    async fn observe_steam_client(&self, package_cl: Option<String>) -> bool {
        let changed = {
            let mut core = self.core.lock().await;
            // Keep the fallback with this observation instead of rereading it on refresh ticks.
            core.observed_version = package_cl.or_else(|| steam_log_version(&core.steam));
            core.refresh_cached_target()
        };
        if changed {
            self.reset().await;
        }
        changed
    }

    async fn force_reinject(&self, target_id: &str) {
        let _mutation = self.mutations.lock().await;
        let mut core = self.core.lock().await;
        let active: Vec<(usize, Vec<String>)> = core
            .ordered_injects
            .iter()
            .copied()
            .filter_map(|i| {
                core.injects
                    .get(i)
                    .filter(|inject| inject.enabled)
                    .map(|inject| (i, inject.selectors.clone()))
            })
            .collect();
        for (inject_id, selectors) in active {
            let css = match ensure_css(&mut core, inject_id) {
                Ok(css) => css,
                Err(error) => {
                    log::warn!("{error}");
                    continue;
                }
            };
            for selector in selectors {
                if self.browser.tab_matches(target_id, &selector).await {
                    let uuid = uuid::Uuid::new_v4().to_string();
                    let order = core.injects[inject_id].order;
                    self.browser
                        .inject_on_tab(target_id, &selector, &css, &uuid, order)
                        .await;
                    core.injects[inject_id]
                        .uuids
                        .entry(selector)
                        .or_default()
                        .push(uuid);
                }
            }
        }
        drop(core);
        self.browser.commit_target(target_id, true).await;
    }
}

pub async fn run(context: Context) -> Result<(), String> {
    let backend = Backend::from_env(context.env())?;
    let _ = BACKEND.set(Arc::clone(&backend));
    let initialized = backend.initialize().await;
    backend.ready.send_replace(true);
    initialized
}

pub async fn rpc(
    _context: Context,
    args: Vec<Value>,
    method: &'static str,
) -> Result<Value, String> {
    let backend = BACKEND
        .get()
        .cloned()
        .ok_or_else(|| "Plugin is still initializing".to_owned())?;
    backend.wait_ready().await;
    dispatch(&backend, method, args).await
}

async fn dispatch(backend: &Arc<Backend>, method: &str, args: Vec<Value>) -> Result<Value, String> {
    match method {
        "get_home_path" => {
            require_count(method, &args, 0, 0)?;
            let core = backend.core.lock().await;
            let home = core.steam.ancestors().nth(2).ok_or("Missing home folder")?;
            Ok(json!(home))
        }
        "prepare_theme" => {
            require_count(method, &args, 3, 3)?;
            backend
                .prepare_theme(
                    string_arg(method, &args, 0, "kind")?,
                    string_arg(method, &args, 1, "location")?,
                    string_arg(method, &args, 2, "id")?,
                )
                .await
        }
        "commit_theme" | "discard_theme" => {
            require_count(method, &args, 1, 1)?;
            let token = string_arg(method, &args, 0, "token")?;
            if method == "commit_theme" {
                backend.commit_theme(token).await?;
            } else {
                backend.discard_theme(token).await;
            }
            Ok(Value::Null)
        }
        "fetch_store" => {
            require_count(method, &args, 1, 1)?;
            install::fetch_store(string_arg(method, &args, 0, "url")?).await
        }
        "fetch_theme_path" => {
            require_count(method, &args, 0, 0)?;
            Ok(Value::String(
                backend
                    .core
                    .lock()
                    .await
                    .root
                    .to_string_lossy()
                    .into_owned(),
            ))
        }
        "get_last_load_errors" => {
            require_count(method, &args, 0, 0)?;
            Ok(json!({"fails": backend.core.lock().await.errors.clone()}))
        }
        "get_themes" => {
            require_count(method, &args, 0, 0)?;
            let core = backend.core.lock().await;
            Ok(Value::Array(
                core.themes.iter().map(|x| x.to_dict()).collect(),
            ))
        }
        "reset" => {
            require_count(method, &args, 0, 0)?;
            Ok(backend.reset().await)
        }
        "enable_server" => {
            require_count(method, &args, 0, 0)?;
            Ok(match backend.enable_server(SERVER_PORT).await {
                Ok(_) => result(true, "Success"),
                Err(error) => result(false, error),
            })
        }
        "disable_server" => {
            require_count(method, &args, 0, 0)?;
            Ok(backend.disable_server().await)
        }
        "get_server_state" => {
            require_count(method, &args, 0, 0)?;
            Ok(Value::Bool(backend.core.lock().await.server.is_some()))
        }
        "get_watch_state" => {
            require_count(method, &args, 0, 0)?;
            Ok(Value::Bool(backend.core.lock().await.watcher.is_some()))
        }
        "get_backend_version" => {
            require_count(method, &args, 0, 0)?;
            Ok(json!(CSS_LOADER_VER))
        }
        "dummy_function" => {
            require_count(method, &args, 0, 0)?;
            Ok(Value::Bool(true))
        }
        "fetch_class_mappings" => {
            require_count(method, &args, 0, 0)?;
            Ok(backend.fetch_mappings().await)
        }
        "get_mapping_status" => {
            require_count(method, &args, 0, 0)?;
            Ok(backend.core.lock().await.mapping_status())
        }
        "get_class_names" => {
            require_count(method, &args, 0, 0)?;
            Ok(json!(readable_class_names(
                &backend.core.lock().await.class_mappings
            )))
        }
        "is_standalone" => {
            require_count(method, &args, 0, 0)?;
            Ok(Value::Bool(false))
        }
        "set_theme_state" => {
            require_count(method, &args, 2, 4)?;
            let name = string_arg(method, &args, 0, "name")?;
            let state = bool_arg(method, &args, 1, "state")?;
            let deps = args.get(2).map_or(Ok(true), |x| as_bool(x, "set_deps"))?;
            let value = args
                .get(3)
                .map_or(Ok(true), |x| as_bool(x, "set_deps_value"))?;
            Ok(backend.set_theme_state(name, state, deps, value).await)
        }
        "set_patch_of_theme" => {
            require_count(method, &args, 3, 3)?;
            Ok(backend
                .set_patch(
                    string_arg(method, &args, 0, "themeName")?,
                    string_arg(method, &args, 1, "patchName")?,
                    string_arg(method, &args, 2, "value")?,
                )
                .await)
        }
        "set_component_of_theme_patch" => {
            require_count(method, &args, 4, 4)?;
            Ok(backend
                .set_component(
                    string_arg(method, &args, 0, "themeName")?,
                    string_arg(method, &args, 1, "patchName")?,
                    string_arg(method, &args, 2, "componentName")?,
                    string_arg(method, &args, 3, "value")?,
                )
                .await)
        }
        "download_theme_from_url" => {
            require_count(method, &args, 2, 2)?;
            backend
                .download_theme(
                    string_arg(method, &args, 0, "id")?,
                    string_arg(method, &args, 1, "url")?,
                )
                .await
        }
        "import_image" => {
            require_count(method, &args, 1, 1)?;
            let source = PathBuf::from(string_arg(method, &args, 0, "path")?);
            let root = backend.core.lock().await.root.clone();
            tokio::task::spawn_blocking(move || images::import_image(&root, &source))
                .await
                .map_err(|e| e.to_string())?
                .map(Value::String)
        }
        "delete_theme" => {
            require_count(method, &args, 1, 1)?;
            Ok(backend
                .delete_theme(string_arg(method, &args, 0, "themeName")?)
                .await)
        }
        "store_read" => {
            require_count(method, &args, 1, 1)?;
            let core = backend.core.lock().await;
            Ok(Value::String(
                store_read(&core.root, string_arg(method, &args, 0, "key")?)
                    .map_err(|e| e.to_string())?,
            ))
        }
        "store_write" => {
            require_count(method, &args, 2, 2)?;
            let core = backend.core.lock().await;
            store_write(
                &core.root,
                string_arg(method, &args, 0, "key")?,
                string_arg(method, &args, 1, "val")?,
            )
            .map_err(|e| e.to_string())?;
            Ok(result(true, "Success"))
        }
        "toggle_watch_state" => {
            require_count(method, &args, 0, 2)?;
            let enable = args.first().map_or(Ok(true), |x| as_bool(x, "enable"))?;
            let only = args
                .get(1)
                .map_or(Ok(false), |x| as_bool(x, "only_this_session"))?;
            Ok(backend.toggle_watch_state(enable, only).await)
        }
        "generate_preset_theme" => {
            require_count(method, &args, 1, 1)?;
            Ok(backend
                .generate_preset(string_arg(method, &args, 0, "name")?, None)
                .await)
        }
        "generate_preset_theme_from_theme_names" => {
            require_count(method, &args, 2, 2)?;
            let selected = args[1]
                .as_array()
                .ok_or_else(|| "themeNames must be a list".to_owned())?
                .iter()
                .map(|x| {
                    x.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| "themeNames must contain strings".to_owned())
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(backend
                .generate_preset(string_arg(method, &args, 0, "name")?, Some(&selected))
                .await)
        }
        _ => Err(format!("Plugin has no method {method}")),
    }
}

pub async fn dispatch_http(
    backend: &Arc<Backend>,
    method: &str,
    kwargs: &Map<String, Value>,
) -> Result<Value, String> {
    let definitions: &[(&str, Value, bool)] = match method {
        "fetch_theme_path"
        | "get_last_load_errors"
        | "get_themes"
        | "reset"
        | "enable_server"
        | "disable_server"
        | "get_server_state"
        | "get_watch_state"
        | "get_backend_version"
        | "dummy_function"
        | "fetch_class_mappings"
        | "get_mapping_status"
        | "get_class_names"
        | "is_standalone" => &[],
        "set_theme_state" => &[
            ("name", Value::Null, true),
            ("state", Value::Null, true),
            ("set_deps", Value::Bool(true), false),
            ("set_deps_value", Value::Bool(true), false),
        ],
        "set_patch_of_theme" => &[
            ("themeName", Value::Null, true),
            ("patchName", Value::Null, true),
            ("value", Value::Null, true),
        ],
        "set_component_of_theme_patch" => &[
            ("themeName", Value::Null, true),
            ("patchName", Value::Null, true),
            ("componentName", Value::Null, true),
            ("value", Value::Null, true),
        ],
        "download_theme_from_url" => &[("id", Value::Null, true), ("url", Value::Null, true)],
        "delete_theme" => &[("themeName", Value::Null, true)],
        "store_read" => &[("key", Value::Null, true)],
        "store_write" => &[("key", Value::Null, true), ("val", Value::Null, true)],
        "toggle_watch_state" => &[
            ("enable", Value::Bool(true), false),
            ("only_this_session", Value::Bool(false), false),
        ],
        "generate_preset_theme" => &[("name", Value::Null, true)],
        "generate_preset_theme_from_theme_names" => &[
            ("name", Value::Null, true),
            ("themeNames", Value::Null, true),
        ],
        _ => return Err(format!("Plugin has no method {method}")),
    };
    if let Some(name) = kwargs
        .keys()
        .find(|key| !definitions.iter().any(|(known, _, _)| key == known))
    {
        return Err(format!(
            "{method}() got an unexpected keyword argument '{name}'"
        ));
    }
    let mut args = Vec::with_capacity(definitions.len());
    for (name, default, required) in definitions {
        match kwargs.get(*name) {
            Some(value) => args.push(value.clone()),
            None if *required => return Err(format!("missing required argument: '{name}'")),
            None => args.push(default.clone()),
        }
    }
    dispatch(backend, method, args).await
}

pub(crate) fn result(success: bool, message: impl std::fmt::Display) -> Value {
    json!({"success": success, "message": message.to_string()})
}

fn require_count(method: &str, args: &[Value], min: usize, max: usize) -> Result<(), String> {
    if args.len() < min {
        return Err(format!("{method}() missing required positional arguments"));
    }
    if args.len() > max {
        return Err(format!(
            "{method}() takes {max} positional arguments but {} were given",
            args.len()
        ));
    }
    Ok(())
}
fn string_arg<'a>(
    method: &str,
    args: &'a [Value],
    index: usize,
    name: &str,
) -> Result<&'a str, String> {
    args.get(index)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{method}() argument '{name}' must be str"))
}
fn bool_arg(method: &str, args: &[Value], index: usize, name: &str) -> Result<bool, String> {
    args.get(index)
        .ok_or_else(|| format!("{method}() missing argument '{name}'"))
        .and_then(|x| as_bool(x, name))
}
fn as_bool(value: &Value, name: &str) -> Result<bool, String> {
    value
        .as_bool()
        .ok_or_else(|| format!("{name} must be bool"))
}

fn dirs_home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

fn store_path(root: &Path) -> PathBuf {
    root.join("STORE")
}
fn read_store(root: &Path) -> std::io::Result<indexmap::IndexMap<String, String>> {
    let mut items = indexmap::IndexMap::new();
    let text = match fs::read_to_string(store_path(root)) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(items),
        Err(error) => return Err(error),
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            items.insert(key.to_owned(), value.to_owned());
        }
    }
    Ok(items)
}
pub fn store_read(root: &Path, key: &str) -> std::io::Result<String> {
    Ok(read_store(root)?.get(key).cloned().unwrap_or_default())
}
pub fn store_write(root: &Path, key: &str, value: &str) -> std::io::Result<()> {
    let mut items = read_store(root)?;
    items.insert(key.to_owned(), value.replace('\n', ""));
    let contents = items
        .iter()
        .map(|(key, val)| format!("{key}:{val}"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(store_path(root), contents)
}
fn store_or_file_config(root: &Path, key: &str) -> bool {
    if root.join(key.to_uppercase()).is_file() {
        return true;
    }
    matches!(
        store_read(root, key).unwrap_or_default().as_str(),
        "True" | "1"
    )
}

async fn load_core(
    core: &mut Core,
    browser: &Arc<Browser>,
    inject_now: bool,
) -> Result<(), String> {
    log::info!("Loading themes...");
    core.themes.clear();
    core.injects.clear();
    core.ordered_injects.clear();
    let mappings = default_mappings();
    core.errors.clear();
    let mut entries: Vec<_> = fs::read_dir(&core.root)
        .map_err(|e| e.to_string())?
        .collect();
    // read_dir order depends on the filesystem; equal-priority themes must inject in a stable order.
    entries.sort_by_key(|entry| entry.as_ref().ok().map(fs::DirEntry::file_name));
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                log::warn!("Could not read theme directory entry: {error}");
                continue;
            }
        };
        let path = entry.path();
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with("cssloader-")
            || !path.is_dir()
        {
            continue;
        }
        let arena_start = core.injects.len();
        match Theme::parse(
            &path,
            &path,
            &core.root,
            &core.user,
            &mappings,
            &mut core.injects,
        ) {
            Ok(mut theme) => {
                let names: HashSet<String> = core.themes.iter().map(|x| x.name.clone()).collect();
                if names.contains(&theme.name) {
                    for suffix in 0..5 {
                        let candidate = format!("{}_{}", theme.name, suffix);
                        if !names.contains(&candidate) {
                            if theme.display_name.is_none() {
                                theme.display_name = Some(theme.name.clone());
                            }
                            theme.name = candidate;
                            break;
                        }
                    }
                }
                if core.themes.iter().any(|x| x.name == theme.name) {
                    core.injects.truncate(arena_start);
                    continue;
                }
                log::info!("Found theme {}", theme.name);
                core.themes.push(theme);
            }
            Err(error) => {
                core.injects.truncate(arena_start);
                log::warn!(
                    "Failed parsing '{}': {error}",
                    entry.file_name().to_string_lossy()
                );
                core.errors
                    .push(json!([entry.file_name().to_string_lossy(), error]));
            }
        }
    }
    let mut scores = HashMap::new();
    for index in 0..core.themes.len() {
        score_theme(core, index, &mut scores, &mut Vec::new(), 0);
    }
    core.themes
        .sort_by_key(|x| scores.get(&x.name).copied().unwrap_or(x.priority));
    core.ordered_injects = core.themes.iter().flat_map(Theme::all_inject_ids).collect();
    for (order, &id) in core.ordered_injects.iter().enumerate() {
        core.injects[id].order = order;
    }
    for index in 0..core.themes.len() {
        load_theme_config(core, browser, index, inject_now).await;
    }
    core.themes
        .sort_by(|a, b| a.get_display_name().cmp(b.get_display_name()));
    Ok(())
}

fn score_theme(
    core: &Core,
    index: usize,
    scores: &mut HashMap<String, i64>,
    stack: &mut Vec<String>,
    depth: usize,
) {
    if depth > core.themes.len() {
        return;
    }
    let name = core.themes[index].name.clone();
    if stack.contains(&name) {
        return;
    }
    scores
        .entry(name.clone())
        .or_insert(core.themes[index].priority);
    stack.push(name);
    for dependency in dependency_names(&core.themes[index].dependencies) {
        if let Some(dependency_index) = core.themes.iter().position(|x| x.name == dependency) {
            score_theme(core, dependency_index, scores, stack, depth + 1);
            *scores.entry(dependency).or_default() -= 1;
        }
    }
    stack.pop();
}

async fn load_theme_config(
    core: &mut Core,
    browser: &Arc<Browser>,
    theme_index: usize,
    inject_now: bool,
) {
    let config_path = core.themes[theme_index]
        .config_path
        .join(if core.user == "root" {
            "config_ROOT.json"
        } else {
            "config_USER.json"
        });
    let Ok(bytes) = fs::read(config_path) else {
        return;
    };
    let Ok(config) = serde_json::from_slice::<Value>(&bytes) else {
        return;
    };
    let mut active = false;
    if let Some(object) = config.as_object() {
        for (key, value) in object {
            if key == "active" && value.as_bool() == Some(true) {
                active = true;
            } else if let Some(patch_index) = core.themes[theme_index]
                .patches
                .iter()
                .position(|x| x.name == *key)
            {
                let root = core.root.clone();
                let themes = &mut core.themes;
                let injects = &mut core.injects;
                let _ =
                    themes[theme_index].patches[patch_index].set_value(value, injects, Some(&root));
            }
        }
    }
    if active {
        let _ = inject_theme(core, browser, theme_index, inject_now).await;
    }
}

async fn inject_theme(
    core: &mut Core,
    browser: &Arc<Browser>,
    theme_index: usize,
    inject_now: bool,
) -> Result<(), String> {
    let injects = core.themes[theme_index].injects.clone();
    for inject_id in injects {
        let _ = inject_one(core, browser, inject_id, inject_now).await;
    }
    let mut patch_index = 0;
    while patch_index < core.themes[theme_index].patches.len() {
        inject_patch(core, browser, theme_index, patch_index, inject_now).await?;
        patch_index += 1;
    }
    core.themes[theme_index].enabled = true;
    let user = core.user.clone();
    let _ = core.themes[theme_index].save(&user);
    Ok(())
}

async fn inject_patch(
    core: &mut Core,
    browser: &Arc<Browser>,
    theme_index: usize,
    patch_index: usize,
    inject_now: bool,
) -> Result<(), String> {
    core.themes[theme_index].patches[patch_index].check_value();
    let value = core.themes[theme_index].patches[patch_index].value.clone();
    let ids = core.themes[theme_index].patches[patch_index]
        .options
        .get(&value)
        .cloned()
        .unwrap_or_default();
    for id in ids {
        if let Err(error) = inject_one(core, browser, id, inject_now).await {
            log::warn!("{error}");
        }
    }
    Ok(())
}

async fn inject_one(
    core: &mut Core,
    browser: &Arc<Browser>,
    inject_id: usize,
    inject_now: bool,
) -> Result<(), String> {
    if !inject_now {
        core.injects[inject_id].enabled = true;
        return Ok(());
    }
    let selectors = core.injects[inject_id].selectors.clone();
    let old = core.injects[inject_id].uuids.clone();
    for selector in &selectors {
        if let Some(ids) = old.get(selector) {
            for id in ids {
                browser.remove_css(selector, id).await;
            }
        }
    }
    let css = ensure_css(core, inject_id)?;
    let mut uuids = HashMap::new();
    for selector in selectors {
        let id = uuid::Uuid::new_v4().to_string();
        browser
            .inject_css(&selector, &css, &id, core.injects[inject_id].order)
            .await;
        uuids.entry(selector).or_insert_with(Vec::new).push(id);
    }
    core.injects[inject_id].uuids = uuids;
    core.injects[inject_id].enabled = true;
    Ok(())
}

async fn remove_one(
    core: &mut Core,
    browser: &Arc<Browser>,
    inject_id: usize,
) -> Result<(), String> {
    let selectors = core.injects[inject_id].selectors.clone();
    for selector in selectors {
        let ids = core.injects[inject_id]
            .uuids
            .get(&selector)
            .cloned()
            .unwrap_or_default();
        // Page-scoped reinjects record IDs only for selectors that matched an open page.
        if ids.is_empty() {
            continue;
        }
        for id in ids {
            browser.remove_css(&selector, &id).await;
        }
        core.injects[inject_id].uuids.insert(selector, Vec::new());
    }
    core.injects[inject_id].enabled = false;
    Ok(())
}

async fn remove_patch(
    core: &mut Core,
    browser: &Arc<Browser>,
    theme_index: usize,
    patch_index: usize,
) {
    let ids = core.themes[theme_index].patches[patch_index]
        .injects
        .clone();
    for id in ids {
        let _ = remove_one(core, browser, id).await;
    }
}

async fn remove_theme(core: &mut Core, browser: &Arc<Browser>, theme_index: usize) {
    let ids = core.themes[theme_index].all_inject_ids();
    for id in ids {
        let _ = remove_one(core, browser, id).await;
    }
    core.themes[theme_index].enabled = false;
    let user = core.user.clone();
    if let Err(error) = core.themes[theme_index].save(&user) {
        log::warn!("Failed saving theme state: {error}");
    }
}

async fn enable_theme(
    core: &mut Core,
    browser: &Arc<Browser>,
    theme_index: usize,
    mut set_deps: bool,
    set_deps_value: bool,
    ignored: &[String],
    depth: usize,
) -> (bool, String) {
    if depth > core.themes.len() {
        return (true, "Success".into());
    }
    if set_deps {
        let mut dependencies = dependency_names(&core.themes[theme_index].dependencies);
        let mut ignored_next = ignored.to_vec();
        ignored_next.extend(dependencies.iter().cloned());
        if core.themes[theme_index]
            .flags
            .iter()
            .any(|x| x == FLAG_PRESET)
        {
            set_deps = false;
        }
        let mut scores = HashMap::new();
        for index in 0..core.themes.len() {
            score_theme(core, index, &mut scores, &mut Vec::new(), 0);
        }
        dependencies.sort_by_key(|name| scores.get(name).copied().unwrap_or(0));
        for dependency_name in dependencies {
            if ignored.contains(&dependency_name) {
                continue;
            }
            let Some(dependency_index) = core.themes.iter().position(|x| x.name == dependency_name)
            else {
                continue;
            };
            if set_deps_value {
                if core.themes[dependency_index].enabled {
                    remove_theme(core, browser, dependency_index).await;
                }
                let value = core.themes[theme_index]
                    .dependencies
                    .get(&dependency_name)
                    .cloned()
                    .unwrap_or(Value::Null);
                if let Some(patches) = value.as_object() {
                    for (patch_name, patch_value) in patches {
                        if let Some(patch_index) = core.themes[dependency_index]
                            .patches
                            .iter()
                            .position(|x| x.name == *patch_name)
                        {
                            let root = core.root.clone();
                            let themes = &mut core.themes;
                            let injects = &mut core.injects;
                            let _ = themes[dependency_index].patches[patch_index].set_value(
                                patch_value,
                                injects,
                                Some(&root),
                            );
                        }
                    }
                }
            }
            let _ = Box::pin(enable_theme(
                core,
                browser,
                dependency_index,
                set_deps,
                set_deps_value,
                &ignored_next,
                depth + 1,
            ))
            .await;
        }
    }
    match inject_theme(core, browser, theme_index, true).await {
        Ok(()) => (true, "Success".into()),
        Err(error) => (false, error),
    }
}

async fn disable_theme(
    core: &mut Core,
    browser: &Arc<Browser>,
    theme_index: usize,
    keep_dependencies: bool,
    depth: usize,
) -> (bool, String) {
    if depth > core.themes.len() {
        return (true, "Success".into());
    }
    remove_theme(core, browser, theme_index).await;
    if keep_dependencies {
        return (true, "Success".into());
    }
    let dependencies = dependency_names(&core.themes[theme_index].dependencies);
    for name in dependencies {
        let Some(dependency_index) = core.themes.iter().position(|x| x.name == name) else {
            continue;
        };
        let used = core.themes.iter().any(|theme| {
            theme.enabled
                && dependency_names(&theme.dependencies)
                    .iter()
                    .any(|x| x == &name)
        });
        if !used {
            let result = Box::pin(disable_theme(
                core,
                browser,
                dependency_index,
                false,
                depth + 1,
            ))
            .await;
            if !result.0 {
                return result;
            }
        }
    }
    (true, "Success".into())
}

fn ensure_css(core: &mut Core, inject_id: usize) -> Result<String, String> {
    core.injects[inject_id].load(&core.class_mappings)?;
    Ok(core.injects[inject_id].css.clone().unwrap_or_default())
}

fn update_component(
    core: &mut Core,
    theme_index: usize,
    patch_index: usize,
    component_index: usize,
) -> Result<(), String> {
    let Core {
        themes,
        injects,
        root,
        ..
    } = core;
    let component = themes[theme_index].patches[patch_index].components[component_index].clone();
    model::generate_component(&component, &mut injects[component.inject_id], Some(root))
}

fn rebuild_inject_indices(core: &mut Core) {
    let mut live = HashSet::new();
    for theme in &core.themes {
        live.extend(theme.injects.iter().copied());
        for patch in &theme.patches {
            live.extend(patch.injects.iter().copied());
        }
    }
    let old = std::mem::take(&mut core.injects);
    let mut indices = HashMap::new();
    for (old_index, inject) in old.into_iter().enumerate() {
        if live.contains(&old_index) {
            indices.insert(old_index, core.injects.len());
            core.injects.push(inject);
        }
    }
    for theme in &mut core.themes {
        for id in &mut theme.injects {
            *id = indices[id];
        }
        for patch in &mut theme.patches {
            for id in &mut patch.injects {
                *id = indices[id];
            }
            for ids in patch.options.values_mut() {
                for id in ids {
                    *id = indices[id];
                }
            }
            for component in &mut patch.components {
                component.inject_id = indices[&component.inject_id];
            }
        }
    }
    // The themes are now display-sorted; keep the surviving styles' original cascade order.
    core.ordered_injects.retain_mut(|id| {
        if let Some(&new_id) = indices.get(id) {
            *id = new_id;
            true
        } else {
            false
        }
    });
}

fn generate_preset_core(
    core: &mut Core,
    requested_name: &str,
    dependencies: Map<String, Value>,
) -> Value {
    let mut display_name = requested_name.to_owned();
    if display_name.ends_with(".profile") {
        display_name.truncate(display_name.len() - 8);
    }
    let mut name = format!("{display_name}.profile");
    if let Some(existing) = core.themes.iter().find(|x| x.name == name) {
        if !existing.flags.iter().any(|x| x == FLAG_PRESET) {
            return result(false, format!("Theme '{name}' already exists"));
        }
    } else if let Some(existing) = core.themes.iter().find(|x| x.name == display_name) {
        if existing.flags.iter().any(|x| x == FLAG_PRESET) {
            name.clone_from(&existing.name);
        } else {
            return result(false, format!("Theme '{display_name}' already exists"));
        }
    }
    let path = core.root.join(&name);
    if let Err(error) = fs::create_dir_all(&path) {
        return result(false, error.to_string());
    }
    let manifest = json!({"display_name": display_name, "name": name, "manifest_version": MAX_MANIFEST_VERSION, "flags": [FLAG_PRESET], "dependencies": dependencies});
    if let Err(error) = fs::write(path.join("theme.json"), manifest.to_string()) {
        return result(false, error.to_string());
    }
    if let Some(theme) = core.themes.iter_mut().find(|x| x.name == name) {
        log::info!("Updating dependencies for {name}");
        theme.dependencies = manifest["dependencies"].clone();
    }
    result(true, "Success")
}

async fn install_theme(
    id: &str,
    base_url: &str,
    root: &Path,
    local_themes: &[String],
    no_deps: bool,
) -> Result<(), String> {
    let base_url = ensure_slash(base_url);
    let client = reqwest::Client::builder()
        .user_agent(format!("SDH-CSSLoader/{CSS_LOADER_VER}"))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get(format!("{base_url}themes/{id}"))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if response.status() != reqwest::StatusCode::OK {
        return Err(format!("Invalid status code {}", response.status()));
    }
    let data: Value = response.json().await.map_err(|e| e.to_string())?;
    let version = data
        .get("manifestVersion")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if version > CSS_LOADER_VER {
        return Err(
            "Manifest version of themedb entry is unsupported by this version of CSS_Loader".into(),
        );
    }
    let blob_id = data
        .pointer("/download/id")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing download id".to_owned())?;
    let download_url = format!("{base_url}blobs/{blob_id}");
    log::info!("Downloading {download_url}");
    let response = client
        .get(&download_url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if response.status() != reqwest::StatusCode::OK {
        return Err(format!(
            "Got {} code from '{download_url}'",
            response.status()
        ));
    }
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    extract_deckthemes(&mut archive, root)?;
    if !no_deps && let Some(dependencies) = data.get("dependencies").and_then(Value::as_array) {
        for dependency in dependencies {
            if let (Some(name), Some(dependency_id)) = (
                dependency.get("name").and_then(Value::as_str),
                dependency.get("id").and_then(Value::as_str),
            ) && !local_themes.iter().any(|x| x == name)
                && let Err(error) = Box::pin(install_theme(
                    dependency_id,
                    &base_url,
                    root,
                    local_themes,
                    no_deps,
                ))
                .await
                && error
                    == "Manifest version of themedb entry is unsupported by this version of CSS_Loader"
            {
                return Err(error);
            }
        }
    }
    Ok(())
}

fn extract_deckthemes(
    archive: &mut zip::ZipArchive<impl Read + Seek>,
    root: &Path,
) -> Result<(), String> {
    let mut folders = HashSet::new();
    let mut result = extract_zip(archive, root, None, &mut folders);
    for folder in folders {
        result = result.and(install::remove_if_present(
            &root.join(folder).join(install::SOURCE),
        ));
    }
    result
}

fn extract_zip(
    archive: &mut zip::ZipArchive<impl Read + Seek>,
    root: &Path,
    limits: Option<(u64, usize)>,
    folders: &mut HashSet<PathBuf>,
) -> Result<(), String> {
    const MAX_MANIFEST: u64 = 1024 * 1024;
    let (mut remaining, max_entries) = limits.unwrap_or((u64::MAX, usize::MAX));
    for index in 0..archive.len() {
        if index >= max_entries {
            return Err("ZIP contains too many entries".into());
        }
        let entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let Some(relative) = entry.enclosed_name() else {
            return Err("ZIP entry escapes target directory".into());
        };
        if entry.name().split(['/', '\\']).any(|p| p == "..")
            || relative.components().any(|c| c == Component::ParentDir)
        {
            return Err("ZIP entry escapes target directory".into());
        }
        if limits.is_some()
            && relative
                .components()
                .filter(|c| *c != Component::CurDir)
                .count()
                > 32
        {
            return Err("ZIP entry path is too deep".into());
        }
        let mut components = relative.components().filter(|c| *c != Component::CurDir);
        if let Some(Component::Normal(first)) = components.next()
            && (entry.is_dir() || components.next().is_some())
            && !folders.contains(Path::new(first))
        {
            folders.insert(PathBuf::from(first));
        }
        if relative.file_name() == Some(std::ffi::OsStr::new(install::SOURCE)) {
            continue;
        }
        let manifest = limits.is_some() && relative.ends_with("theme.json");
        if manifest && entry.size() > MAX_MANIFEST {
            return Err("theme.json is too large".into());
        }
        let destination = root.join(&relative);
        let output = if entry.is_dir() {
            fs::create_dir_all(destination).map_err(|e| e.to_string())?;
            None
        } else {
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            Some(fs::File::create(destination).map_err(|e| e.to_string())?)
        };
        let Some(mut output) = output else {
            continue;
        };
        let limit = if manifest { MAX_MANIFEST } else { remaining };
        let written = std::io::copy(&mut entry.take(limit.saturating_add(1)), &mut output)
            .map_err(|e| e.to_string())?;
        if manifest && written > MAX_MANIFEST {
            return Err("theme.json is too large".into());
        }
        remaining = remaining
            .checked_sub(written)
            .ok_or("Extracted ZIP is too large")?;
    }
    Ok(())
}

fn ensure_slash(base_url: &str) -> String {
    if base_url.ends_with('/') {
        base_url.to_owned()
    } else {
        format!("{base_url}/")
    }
}

// Unlike Instant on Linux, wall time counts suspend; refresh if the clock went backwards.
fn mapping_refresh_due(last_success: Option<SystemTime>, now: SystemTime) -> bool {
    last_success
        .and_then(|last| now.duration_since(last).ok())
        .is_none_or(|elapsed| elapsed >= MAPPING_REFRESH_INTERVAL)
}

fn mapping_branch(steam: &Path, beta_override: &str) -> &'static str {
    let auto = beta_override.trim().is_empty() || matches!(beta_override, "-1" | "auto");
    if matches!(beta_override, "1" | "true")
        || (auto
            && fs::read_to_string(steam.join("package/beta"))
                .is_ok_and(|branch| branch.trim() != "steamdeck_stable"))
    {
        "beta"
    } else {
        "stable"
    }
}

fn valid_steam_version(version: &str) -> bool {
    !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit())
}

fn steam_log_version(steam: &Path) -> Option<String> {
    let log = fs::read(steam.join("logs/console_log.txt")).ok()?;
    log.rsplit(|byte| *byte == b'\n').find_map(|line| {
        let line = std::str::from_utf8(line).ok()?.strip_prefix('[')?;
        let (_, version) = line.split_once("] Client version: ")?;
        let version = version.trim();
        valid_steam_version(version).then(|| version.to_owned())
    })
}

fn cached_history(root: &Path, target: &MappingTarget) -> Result<ClassMappings, String> {
    let content = fs::read(root.join(HISTORY_CACHE)).map_err(|e| e.to_string())?;
    parse_class_mappings(&content, Some(target.key()))
}

fn save_class_mappings(
    root: &Path,
    content: &[u8],
    target: Option<&MappingTarget>,
) -> Result<ClassMappings, String> {
    let mappings = parse_class_mappings(content, target.map(MappingTarget::key))?;
    let cache = if target.is_some() {
        HISTORY_CACHE
    } else {
        LIST_CACHE
    };
    let mut candidate = tempfile::NamedTempFile::new_in(root).map_err(|e| e.to_string())?;
    candidate.write_all(content).map_err(|e| e.to_string())?;
    candidate
        .persist(root.join(cache))
        .map_err(|e| e.error.to_string())?;
    Ok(mappings)
}

impl Core {
    fn remove_unused_images(&self) {
        let live = self
            .themes
            .iter()
            .flat_map(|theme| &theme.patches)
            .flat_map(|patch| &patch.components)
            .map(|component| component.value.as_str());
        images::remove_unused_images(&self.root, live);
    }

    fn requested_target(&self) -> Option<MappingTarget> {
        let settings = read_store(&self.root).ok()?;
        if settings.get("mappings_format")?.as_str() != "2.2" {
            return None;
        }
        let beta = settings.get("beta_translations").map_or("", String::as_str);
        Some(MappingTarget {
            branch: mapping_branch(&self.steam, beta),
            version: self
                .observed_version
                .clone()
                .unwrap_or_else(|| model::LATEST_STEAM_VERSION.to_owned()),
        })
    }

    fn mapping_status(&self) -> Value {
        let source = self.mapping_source.as_ref();
        let version = source.and_then(|source| source.version.as_deref());
        let format = source.map(|_| if version.is_some() { "2.2" } else { "2.1" });
        let fallback = match (&self.mapping_target, version) {
            (Some(target), Some(active)) => {
                target.version != model::LATEST_STEAM_VERSION && active != target.version
            }
            (Some(_), None) => source.is_some(),
            (None, Some(_)) => true,
            (None, None) => false,
        };
        let last_fetch = self
            .last_mapping_fetch
            .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs());
        json!({
            "format": format,
            "version": version,
            "fallback": fallback,
            "cached": source.is_some_and(|source| source.cached),
            "last_fetch": last_fetch,
        })
    }

    fn replace_mappings(&mut self, mappings: ClassMappings, cached: bool) -> bool {
        self.mapping_source = Some(MappingSource {
            version: mappings.version,
            cached,
        });
        if self.class_mappings == mappings.classes {
            return false;
        }
        self.class_mappings = mappings.classes;
        true
    }

    fn load_cached_lists(&mut self) -> bool {
        let path = self.root.join(LIST_CACHE);
        match load_class_mappings(&path) {
            Ok(mappings) => {
                self.mapping_etag = None;
                self.replace_mappings(mappings, true)
            }
            Err(error) => {
                // `exists()` is false on metadata errors too; only a confirmed absence is info.
                if matches!(path.try_exists(), Ok(false)) {
                    log::info!("Failed to get css translations from local file");
                } else {
                    log::warn!("Failed to load css translations from local file: {error}");
                }
                false
            }
        }
    }

    fn load_cached_mappings(&mut self) {
        self.mapping_target = self.requested_target();
        self.resolve_cached_mappings();
    }

    fn refresh_cached_target(&mut self) -> bool {
        let target = self.requested_target();
        if self.mapping_target == target {
            return false;
        }
        self.mapping_target = target;
        self.resolve_cached_mappings()
    }

    fn resolve_cached_mappings(&mut self) -> bool {
        if let Some(target) = &self.mapping_target {
            match cached_history(&self.root, target) {
                Ok(mappings) => {
                    self.mapping_etag.take_if(|(url, _)| *url != HISTORY_URL);
                    return self.replace_mappings(mappings, true);
                }
                Err(error) => {
                    // The first switch to 2.2 has no cache yet; the next fetch downloads it.
                    // `exists()` is false on metadata errors too; only a confirmed absence is info.
                    if matches!(self.root.join(HISTORY_CACHE).try_exists(), Ok(false)) {
                        log::info!(
                            "No cached 2.2 mappings yet; using 2.1 lists until they download"
                        );
                    } else {
                        log::warn!("Cannot resolve cached 2.2 mappings: {error}; using 2.1 lists");
                    }
                    if let Some(source) = &mut self.mapping_source {
                        source.cached = true;
                    }
                }
            }
        }
        // A stale history ETag must not validate a map built for another client,
        // even when there isn't a cached list to replace it with.
        self.mapping_etag = None;
        self.load_cached_lists()
    }

    fn apply_mapping_response(
        &mut self,
        url: &'static str,
        content: Option<&[u8]>,
        etag: Option<String>,
    ) -> Result<bool, String> {
        // Tabs may have reattached or the branch may have changed during the request.
        let target = if url == HISTORY_URL {
            Some(self.requested_target().ok_or("2.2 mappings are disabled")?)
        } else {
            None
        };
        let mappings = if let Some(content) = content {
            save_class_mappings(&self.root, content, target.as_ref())?
        } else if self
            .mapping_etag
            .as_ref()
            .is_some_and(|(source, _)| *source == url)
            && (target.is_none() || target == self.mapping_target)
        {
            self.last_mapping_fetch = Some(SystemTime::now());
            if let Some(source) = &mut self.mapping_source {
                source.cached = false;
            }
            return Ok(false);
        } else if let Some(target) = &target {
            cached_history(&self.root, target)?
        } else {
            load_class_mappings(&self.root.join(LIST_CACHE))?
        };
        if target.is_some() {
            self.mapping_target = target;
        }
        self.last_mapping_fetch = Some(SystemTime::now());
        self.mapping_etag = etag.map(|etag| (url, etag));
        Ok(self.replace_mappings(mappings, false))
    }
}

async fn fetch_mappings_periodically(backend: Weak<Backend>) {
    loop {
        if let Some(backend) = backend.upgrade() {
            let _ = fetch_class_mappings(&backend, false).await;
        } else {
            return;
        }
        tokio::time::sleep(Duration::from_secs(60)).await;
    }
}

async fn fetch_class_mappings(backend: &Backend, force: bool) -> Result<&'static str, String> {
    let _fetch = backend.mapping_fetch.lock().await;
    let (versioned, changed, due) = {
        let mut core = backend.core.lock().await;
        let changed = core.refresh_cached_target();
        let due = force
            || core
                .mapping_source
                .as_ref()
                .is_some_and(|source| source.cached)
            || mapping_refresh_due(core.last_mapping_fetch, SystemTime::now());
        (core.mapping_target.is_some(), changed, due)
    };
    if changed {
        backend.reset().await;
    }
    if !due {
        return Ok("Mappings are up to date.");
    }
    // The short connect timeout fails fast offline; the old 8.8.8.8:53 probe failed on networks
    // that block outside DNS even when HTTPS works.
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(30))
        .build();
    let list_url = {
        let core = backend.core.lock().await;
        let beta = store_read(&core.root, "beta_translations").unwrap_or_default();
        match mapping_branch(&core.steam, &beta) {
            "beta" => "https://beallio.github.io/steamui-watch/beta.json",
            _ => "https://beallio.github.io/steamui-watch/stable.json",
        }
    };
    let outcome = match client {
        Ok(client) => fetch_mapping_feed(backend, &client, versioned, HISTORY_URL, list_url).await,
        Err(error) => Err(error.to_string()),
    };
    if let Err(error) = &outcome {
        log::warn!("Failed to fetch css translations from server [Error]: {error}");
        if let Some(source) = &mut backend.core.lock().await.mapping_source {
            source.cached = true;
        }
    }
    outcome
}

async fn fetch_mapping_feed(
    backend: &Backend,
    client: &reqwest::Client,
    versioned: bool,
    history_url: &'static str,
    list_url: &'static str,
) -> Result<&'static str, String> {
    if versioned {
        let error = match fetch_mapping_file(backend, client, history_url).await {
            Ok(()) => return Ok("Using 2.2 versioned mappings."),
            Err(error) => error,
        };
        log::warn!("Failed to load 2.2 mappings: {error}; fetching 2.1 lists");
        fetch_mapping_file(backend, client, list_url)
            .await
            .map_err(|list_error| format!("2.2: {error}; 2.1: {list_error}"))?;
        return Ok("2.2 mappings unavailable. Using the 2.1 lists instead.");
    }
    fetch_mapping_file(backend, client, list_url).await?;
    Ok("Using the 2.1 lists.")
}

async fn fetch_mapping_file(
    backend: &Backend,
    client: &reqwest::Client,
    url: &'static str,
) -> Result<(), String> {
    log::info!("Fetching CSS mappings from {url}");
    let cached_etag = backend
        .core
        .lock()
        .await
        .mapping_etag
        .as_ref()
        .filter(|(source, _)| *source == url)
        .map(|(_, etag)| etag.clone());
    let mut request = client.get(url);
    if let Some(etag) = &cached_etag {
        request = request.header(reqwest::header::IF_NONE_MATCH, etag);
    }
    let response = request.send().await.map_err(|e| e.to_string())?;
    let (content, etag) = match response.status() {
        reqwest::StatusCode::NOT_MODIFIED => {
            log::info!("CSS translations on the server are unchanged");
            (None, cached_etag)
        }
        reqwest::StatusCode::OK => {
            let etag = response
                .headers()
                .get(reqwest::header::ETAG)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            let content = response.bytes().await.map_err(|e| e.to_string())?;
            if content.iter().all(u8::is_ascii_whitespace) {
                return Err("Empty response".into());
            }
            (Some(content), etag)
        }
        status => return Err(format!("status {status}")),
    };
    let changed =
        backend
            .core
            .lock()
            .await
            .apply_mapping_response(url, content.as_deref(), etag)?;
    if content.is_some() {
        log::info!("Fetched css translations from server");
    }
    if changed {
        backend.reset().await;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    const HISTORY: &[u8] = br#"{
        "versions":{"10":"stable","20":"beta","30":["stable","beta"]},
        "module_mappings":{"C":{"name":"Menu","ids":{"10":"1","20":"1","30":"1"},
            "classname_mappings":{"Item":{"0":"seed","10":"old","20":"preview","30":"current"}}}}
    }"#;

    #[tokio::test]
    async fn disabling_server_releases_its_port() {
        let dir = tempfile::tempdir().unwrap();
        let backend = Backend::open_for_tests(dir.path().join("themes"), "test")
            .await
            .unwrap();
        let port = backend.enable_server(0).await.unwrap();
        let addr = ("127.0.0.1", port);
        assert_eq!(
            dispatch(&backend, "get_server_state", vec![])
                .await
                .unwrap(),
            json!(true)
        );
        assert!(tokio::net::TcpListener::bind(addr).await.is_err());

        dispatch_http(&backend, "disable_server", &Map::new())
            .await
            .unwrap();
        assert_eq!(
            dispatch(&backend, "get_server_state", vec![])
                .await
                .unwrap(),
            json!(false)
        );
        let _listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    }

    #[tokio::test]
    async fn reattaching_resolves_cached_history_for_the_new_client_and_branch() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("themes");
        let steam = home.path().join(".steam/steam");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(steam.join("logs")).unwrap();
        fs::create_dir_all(steam.join("package")).unwrap();
        fs::write(
            steam.join("logs/console_log.txt"),
            "[first] Client version: 30\n[latest] Client version: 10\r\n[unrelated] text",
        )
        .unwrap();
        fs::write(root.join(HISTORY_CACHE), HISTORY).unwrap();
        store_write(&root, "mappings_format", "2.2").unwrap();
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        assert_eq!(backend.core.lock().await.class_mappings["seed"], "current");

        assert!(backend.observe_steam_client(None).await);
        assert_eq!(backend.core.lock().await.class_mappings["seed"], "old");
        assert!(backend.observe_steam_client(Some("30".into())).await);
        assert_eq!(backend.core.lock().await.class_mappings["seed"], "current");
        assert!(backend.observe_steam_client(None).await);
        assert_eq!(backend.core.lock().await.class_mappings["seed"], "old");

        fs::write(steam.join("package/beta"), "steamdeck_publicbeta").unwrap();
        assert!(backend.observe_steam_client(Some("25".into())).await);
        assert_eq!(backend.core.lock().await.class_mappings["seed"], "preview");
        store_write(&root, "beta_translations", "0").unwrap();
        assert!(backend.observe_steam_client(Some("25".into())).await);
        assert_eq!(backend.core.lock().await.class_mappings["seed"], "old");
    }

    #[tokio::test]
    async fn mapping_status_tracks_cached_fallback_resolved_build_and_last_success() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        fs::create_dir(&root).unwrap();
        store_write(&root, "mappings_format", "2.2").unwrap();
        fs::write(root.join(LIST_CACHE), br#"{"id":["seed","old"]}"#).unwrap();
        let backend = Backend::open_for_tests(root, "test").await.unwrap();
        let status = dispatch_http(&backend, "get_mapping_status", &Map::new())
            .await
            .unwrap();
        assert_eq!(
            status,
            json!({"format":"2.1", "version":null, "fallback":true, "cached":true, "last_fetch":null})
        );
        let mut core = backend.core.lock().await;
        core.observed_version = Some("15".into());
        core.apply_mapping_response(HISTORY_URL, Some(HISTORY), None)
            .unwrap();
        let status = core.mapping_status();
        assert_eq!(status["format"], "2.2");
        assert_eq!(status["version"], "10");
        assert_eq!(status["fallback"], true);
        assert_eq!(status["cached"], false);
        assert!(status["last_fetch"].is_u64());

        core.observed_version = Some("10".into());
        assert!(!core.refresh_cached_target());
        let cached = core.mapping_status();
        assert_eq!(cached["fallback"], false);
        assert_eq!(cached["cached"], true);
        assert_eq!(cached["last_fetch"], status["last_fetch"]);
    }

    #[tokio::test]
    async fn not_modified_still_resolves_the_cached_file_for_a_changed_client() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        fs::create_dir(&root).unwrap();
        store_write(&root, "mappings_format", "2.2").unwrap();
        let backend = Backend::open_for_tests(root, "test").await.unwrap();
        let mut core = backend.core.lock().await;
        let etag = Some("v1".to_owned());
        core.apply_mapping_response(HISTORY_URL, Some(HISTORY), etag.clone())
            .unwrap();
        assert_eq!(core.class_mappings["seed"], "current");
        core.observed_version = Some("10".into());
        assert!(
            core.apply_mapping_response(HISTORY_URL, None, etag)
                .unwrap()
        );
        assert_eq!(core.class_mappings["seed"], "old");
    }

    #[tokio::test]
    async fn unresolvable_history_falls_back_to_lists_without_overwriting_either_cache() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        fs::create_dir(&root).unwrap();
        let lists = br#"{"id":["seed","legacy"]}"#;
        fs::write(root.join(LIST_CACHE), lists).unwrap();
        fs::write(root.join(HISTORY_CACHE), HISTORY).unwrap();
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        assert_eq!(backend.core.lock().await.class_mappings["seed"], "legacy");
        store_write(&root, "mappings_format", "2.2").unwrap();
        assert!(backend.observe_steam_client(Some("30".into())).await);
        assert_eq!(backend.core.lock().await.class_mappings["seed"], "current");
        assert!(backend.observe_steam_client(Some("5".into())).await);
        assert_eq!(backend.core.lock().await.class_mappings["seed"], "legacy");

        let mut core = backend.core.lock().await;
        let too_new = br#"{"versions":{"50":"stable"},"module_mappings":{
            "D":{"name":null,"ids":{},"classname_mappings":{"Item":{"50":"different"}}}
        }}"#;
        for invalid in [b"{broken".as_slice(), lists.as_slice(), too_new.as_slice()] {
            assert!(
                core.apply_mapping_response(HISTORY_URL, Some(invalid), None)
                    .is_err()
            );
        }
        assert_eq!(fs::read(root.join(LIST_CACHE)).unwrap(), lists);
        assert_eq!(fs::read(root.join(HISTORY_CACHE)).unwrap(), HISTORY);
    }

    #[tokio::test]
    async fn refresh_uses_the_observed_version_without_rereading_the_console_log() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("themes");
        let steam = home.path().join(".steam/steam");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(steam.join("logs")).unwrap();
        let log = steam.join("logs/console_log.txt");
        fs::write(&log, "[first] Client version: 10\n").unwrap();
        fs::write(root.join(HISTORY_CACHE), HISTORY).unwrap();
        store_write(&root, "mappings_format", "2.2").unwrap();
        let backend = Backend::open_for_tests(root, "test").await.unwrap();
        assert!(backend.observe_steam_client(None).await);
        fs::write(&log, "[next] Client version: 30\n").unwrap();
        let mut core = backend.core.lock().await;
        assert_eq!(
            core.mapping_target.as_ref().map(MappingTarget::key),
            Some(("10", "stable"))
        );
        assert!(!core.refresh_cached_target());
        assert_eq!(core.class_mappings["seed"], "old");
    }

    #[tokio::test]
    async fn failed_history_and_list_fetch_keeps_the_resolved_map_and_list_cache() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        fs::create_dir(&root).unwrap();
        let lists = br#"{"id":["seed","legacy"]}"#;
        fs::write(root.join(LIST_CACHE), lists).unwrap();
        fs::write(root.join(HISTORY_CACHE), HISTORY).unwrap();
        store_write(&root, "mappings_format", "2.2").unwrap();
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        backend.core.lock().await.mapping_etag = Some((HISTORY_URL, "history-etag".into()));
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        let error = fetch_mapping_feed(
            &backend,
            &client,
            true,
            "http://127.0.0.1:0/history",
            "http://127.0.0.1:0/list",
        )
        .await
        .unwrap_err();
        assert!(error.contains("2.2:") && error.contains("2.1:"), "{error}");
        let core = backend.core.lock().await;
        assert_eq!(core.class_mappings["seed"], "current");
        assert_eq!(
            core.mapping_etag
                .as_ref()
                .map(|(url, etag)| (*url, etag.as_str())),
            Some((HISTORY_URL, "history-etag"))
        );
        assert_eq!(fs::read(root.join(LIST_CACHE)).unwrap(), lists);
    }

    #[test]
    fn rejected_mapping_download_keeps_the_working_cache() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("css_translations.json");
        let original = br#"{"id":["old","current"]}"#;
        fs::write(&cache, original).unwrap();
        let invalid: &[&[u8]] = &[
            b"{broken",
            b"{}",
            b"[]",
            b"null",
            br#"{"id":"class"}"#,
            br#"{"id":[]}"#,
            br#"{"id":[3,"latest"]}"#,
            br#"{"id":["old",false]}"#,
        ];
        for content in invalid {
            assert!(save_class_mappings(dir.path(), content, None).is_err());
            assert_eq!(fs::read(&cache).unwrap(), original);
        }
        assert_eq!(
            load_class_mappings(&cache).unwrap().classes,
            HashMap::from([("old".to_owned(), "current".to_owned())])
        );
    }

    #[test]
    fn valid_mapping_download_replaces_the_cache_and_translations() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("css_translations.json");
        fs::write(&cache, br#"{"id":["old","previous"]}"#).unwrap();
        let updated = br#"{"id":["old","middle","latest"]}"#;
        assert_eq!(
            save_class_mappings(dir.path(), updated, None)
                .unwrap()
                .classes,
            HashMap::from([
                ("old".to_owned(), "latest".to_owned()),
                ("middle".to_owned(), "latest".to_owned()),
            ])
        );
        assert_eq!(fs::read(&cache).unwrap(), updated);
    }

    #[test]
    fn mapping_refresh_resumes_at_the_hourly_deadline() {
        let fetched = SystemTime::UNIX_EPOCH;
        assert!(mapping_refresh_due(None, fetched));
        assert!(!mapping_refresh_due(Some(fetched), fetched));
        assert!(!mapping_refresh_due(
            Some(fetched),
            fetched + MAPPING_REFRESH_INTERVAL - Duration::from_nanos(1)
        ));
        assert!(mapping_refresh_due(
            Some(fetched),
            fetched + MAPPING_REFRESH_INTERVAL
        ));
        assert!(mapping_refresh_due(
            Some(fetched),
            fetched + MAPPING_REFRESH_INTERVAL + Duration::from_secs(1)
        ));
    }

    #[test]
    fn mapping_refresh_counts_wall_time_and_handles_clock_rollback() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(2 * 60 * 60);
        let due = |last| mapping_refresh_due(Some(last), now);
        assert!(due(now - Duration::from_secs(61 * 60)));
        assert!(!due(now - Duration::from_secs(59 * 60)));
        assert!(due(now + Duration::from_secs(60)));
    }

    #[test]
    fn store_round_trips_first_colon_and_preserves_insert_order() {
        let dir = tempfile::tempdir().unwrap();
        store_write(dir.path(), "one", "a:b").unwrap();
        store_write(dir.path(), "two", "x\ny").unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("STORE")).unwrap(),
            "one:a:b\ntwo:xy"
        );
        assert_eq!(store_read(dir.path(), "one").unwrap(), "a:b");
    }

    #[tokio::test]
    async fn http_dispatch_rejects_unknown_keyword_before_dispatch() {
        let dir = tempfile::tempdir().unwrap();
        let backend = Backend::open_for_tests(dir.path().join("themes"), "test")
            .await
            .unwrap();
        let kwargs = [
            ("name".to_owned(), json!("x")),
            ("state".to_owned(), json!(true)),
            ("set_dep".to_owned(), json!(false)),
        ]
        .into_iter()
        .collect();
        let error = dispatch_http(&backend, "set_theme_state", &kwargs)
            .await
            .unwrap_err();
        assert!(error.contains("'set_dep'"), "{error}");
    }

    #[tokio::test]
    async fn reload_replaces_prior_load_errors() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        fs::create_dir_all(root.join("broken")).unwrap();
        fs::write(root.join("broken/theme.json"), r#"{"manifest_version":9}"#).unwrap();
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        assert_eq!(backend.core.lock().await.errors.len(), 1);
        fs::remove_dir_all(root.join("broken")).unwrap();
        load_core(&mut *backend.core.lock().await, &backend.browser, false)
            .await
            .unwrap();
        assert!(backend.core.lock().await.errors.is_empty());
    }

    #[tokio::test]
    async fn recursive_disable_ignores_dependency_keep_flags() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/themes");
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("themes");
        copy_tree(&fixture, &root).unwrap();
        let backend = Backend::open_for_tests(root, "test").await.unwrap();
        let mut core = backend.core.lock().await;
        let a = 0;
        let b = 1;
        let c = 2;
        core.themes[a].name = "A".into();
        core.themes[b].name = "B".into();
        core.themes[c].name = "C".into();
        core.themes[a].dependencies = json!({"B": null});
        core.themes[b].dependencies = json!({"C": null});
        core.themes[b].flags.push(FLAG_KEEP_DEPENDENCIES.into());
        core.themes[a].enabled = true;
        core.themes[b].enabled = true;
        core.themes[c].enabled = true;
        assert!(
            disable_theme(&mut core, &backend.browser, a, false, 0)
                .await
                .0
        );
        assert!(!core.themes[a].enabled && !core.themes[b].enabled && !core.themes[c].enabled);
    }

    #[tokio::test]
    async fn patch_continues_after_individual_inject_failure() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/themes");
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("themes");
        copy_tree(&fixture, &root).unwrap();
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        let mut core = backend.core.lock().await;
        let theme_index = 0;
        let make_inject = |path: PathBuf| Inject {
            path,
            order: 0,
            selectors: vec![".*".into()],
            css: None,
            enabled: false,
            uuids: HashMap::new(),
        };
        let bad = core.injects.len();
        core.injects.push(make_inject(root.join("missing.css")));
        let good = core.injects.len();
        fs::write(root.join("good.css"), "ok").unwrap();
        core.injects.push(make_inject(root.join("good.css")));
        let patch_index = core.themes[theme_index].patches.len();
        core.themes[theme_index].patches.push(model::Patch {
            name: "test".into(),
            default: "selected".into(),
            value: "selected".into(),
            kind: "dropdown".into(),
            options: [("selected".into(), vec![bad, good])].into_iter().collect(),
            injects: vec![bad, good],
            components: Vec::new(),
        });
        assert!(
            inject_patch(&mut core, &backend.browser, theme_index, patch_index, true)
                .await
                .is_ok()
        );
        assert!(core.injects[good].enabled);
    }

    #[tokio::test]
    async fn remove_skips_selectors_without_injected_styles() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/themes");
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("themes");
        copy_tree(&fixture, &root).unwrap();
        let backend = Backend::open_for_tests(root.clone(), "test").await.unwrap();
        let mut core = backend.core.lock().await;
        let inject = core.injects.len();
        core.injects.push(Inject {
            path: root.join("unused.css"),
            order: 0,
            selectors: vec!["~not-open~".into(), "~open~".into()],
            css: Some("x".into()),
            enabled: true,
            uuids: [("~open~".to_owned(), vec!["live".to_owned()])].into(),
        });
        remove_one(&mut core, &backend.browser, inject)
            .await
            .unwrap();
        assert!(!core.injects[inject].enabled);
        assert!(core.injects[inject].uuids["~open~"].is_empty());
    }
    #[test]
    fn flag_directories_do_not_enable_options() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("SERVER")).unwrap();
        fs::write(dir.path().join("WATCH"), "").unwrap();
        assert!(!store_or_file_config(dir.path(), "server"));
        assert!(store_or_file_config(dir.path(), "watch"));
    }

    #[test]
    fn deckthemes_extraction_skips_sources_and_cleans_up_on_failure() {
        let dir = tempfile::tempdir().unwrap();
        let make = |files: &[(&str, &str)]| {
            let mut bytes = std::io::Cursor::new(Vec::new());
            {
                let mut writer = zip::ZipWriter::new(&mut bytes);
                for &(name, data) in files {
                    writer
                        .start_file(name, zip::write::SimpleFileOptions::default())
                        .unwrap();
                    writer.write_all(data.as_bytes()).unwrap();
                }
                writer.finish().unwrap();
            }
            zip::ZipArchive::new(bytes).unwrap()
        };
        let root = dir.path().join("themes");
        let mut archive = make(&[("cssloader_source.json", "{}")]);
        extract_deckthemes(&mut archive, &root).unwrap();
        assert!(!root.join("cssloader_source.json").exists());
        fs::create_dir_all(root.join("Foo")).unwrap();
        fs::write(root.join("Foo/cssloader_source.json"), "{}").unwrap();
        let mut archive = make(&[("Foo/theme.css", "body {}"), ("../escape", "x")]);
        assert!(extract_deckthemes(&mut archive, &root).is_err());
        assert!(root.join("Foo/theme.css").is_file());
        assert!(!root.join("Foo/cssloader_source.json").exists());
    }

    #[test]
    fn rejects_zip_traversal() {
        let mut bytes = std::io::Cursor::new(Vec::new());
        {
            let mut archive = zip::ZipWriter::new(&mut bytes);
            archive
                .start_file("../escape", zip::write::SimpleFileOptions::default())
                .unwrap();
            archive.write_all(b"unsafe").unwrap();
            archive.finish().unwrap();
        }
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            extract_deckthemes(&mut zip::ZipArchive::new(bytes).unwrap(), dir.path()).unwrap_err(),
            "ZIP entry escapes target directory"
        );
        assert!(!dir.path().parent().unwrap().join("escape").exists());
    }
    fn copy_tree(source: &Path, destination: &Path) -> std::io::Result<()> {
        fs::create_dir_all(destination)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let target = destination.join(entry.file_name());
            if entry.path().is_dir() {
                copy_tree(&entry.path(), &target)?;
            } else {
                fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    }

    #[tokio::test]
    async fn permanent_fixtures_match_python_golden_outputs() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/themes");
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("themes");
        copy_tree(&fixture, &root).unwrap();
        let backend = Backend::open_for_tests(root.clone(), "cssfixture")
            .await
            .unwrap();
        assert_eq!(
            backend.set_theme_state("Theme Six", true, true, true).await["success"],
            true
        );
        assert_eq!(
            backend
                .set_theme_state("Theme Three", true, true, true)
                .await["success"],
            true
        );
        assert_eq!(
            backend.set_patch("Theme Two", "Density", "compact").await["success"],
            true
        );
        assert_eq!(
            backend.set_patch("Theme Three", "Enabled", "Yes").await["success"],
            true
        );
        assert_eq!(
            backend
                .set_component("Theme Nine", "Accent", "Brand", "#a1b2c3")
                .await["success"],
            true
        );
        assert_eq!(
            backend
                .set_component("Theme Nine", "Accent", "Wallpaper", "wallpaper.png")
                .await["success"],
            true
        );
        store_write(&root, "fixtureKey", "value:with:colons").unwrap();
        store_write(&root, "multiline", "line1\nline2").unwrap();
        assert_eq!(
            backend.generate_preset("Parity Profile", None).await["success"],
            true
        );

        let mut core = backend.core.lock().await;
        assert_eq!(
            core.themes
                .iter()
                .filter(|x| (1..=9).contains(&x.require))
                .map(|x| x.require)
                .collect::<HashSet<_>>(),
            (1..=9).collect()
        );
        let themes = core
            .themes
            .iter()
            .map(|theme| {
                let mut value = theme.to_dict();
                value["created"] = Value::Null;
                value["modified"] = Value::Null;
                value
            })
            .collect::<Vec<_>>();
        let mut css_by_tab = Map::new();
        for inject_id in core.ordered_injects.clone() {
            if !core.injects[inject_id].enabled {
                continue;
            }
            let css = ensure_css(&mut core, inject_id).unwrap();
            let selectors = core.injects[inject_id].selectors.clone();
            for selector in selectors {
                css_by_tab
                    .entry(selector)
                    .or_insert_with(|| Value::Array(Vec::new()))
                    .as_array_mut()
                    .unwrap()
                    .push(Value::String(css.clone()));
            }
        }
        let errors = core.errors.clone();
        drop(core);

        let golden: Value = serde_json::from_slice(
            &fs::read(
                Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/goldens/python_parity.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(Value::Array(themes), golden["themes"]);
        assert_eq!(Value::Array(errors), golden["fails"]);
        assert_eq!(Value::Object(css_by_tab), golden["css_by_tab"]);
        // Same data as the Python output; whitespace and escaping may differ.
        let parse = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        for name in [
            "version-1",
            "version-2",
            "version-3",
            "version-6",
            "version-9",
        ] {
            let path = root.join(name).join("config_USER.json");
            assert_eq!(
                parse(&fs::read_to_string(path).unwrap()),
                parse(golden["configs"][name].as_str().unwrap())
            );
        }
        assert_eq!(
            fs::read_to_string(root.join("STORE")).unwrap(),
            golden["store"].as_str().unwrap()
        );
        assert_eq!(
            parse(&fs::read_to_string(root.join("Parity Profile.profile/theme.json")).unwrap()),
            parse(golden["preset_theme_json"].as_str().unwrap())
        );
    }
}
