use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
    time::UNIX_EPOCH,
};

static CLASS_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\.[_a-zA-Z]+[_a-zA-Z0-9-]*)").unwrap());
static CLASS_ATTR_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(\[class[*^|~]=\"[_a-zA-Z0-9-]*\"\])"#).unwrap());

pub const CSS_LOADER_VER: u64 = 9;
pub const FLAG_KEEP_DEPENDENCIES: &str = "KEEP_DEPENDENCIES";
pub const FLAG_PRESET: &str = "PRESET";

#[derive(Clone, Debug)]
pub struct Inject {
    pub path: PathBuf,
    pub order: usize,
    pub selectors: Vec<String>,
    pub css: Option<String>,
    pub enabled: bool,
    pub uuids: HashMap<String, Vec<String>>,
}

impl Inject {
    fn new(path: PathBuf, selectors: Vec<String>, inline_css: Option<String>) -> Self {
        let uuids = selectors.iter().map(|x| (x.clone(), Vec::new())).collect();
        Self {
            path,
            order: 0,
            selectors,
            css: inline_css,
            enabled: false,
            uuids,
        }
    }

    pub fn load(&mut self, mappings: &HashMap<String, String>) -> Result<(), String> {
        if self.css.is_some() {
            return Ok(());
        }
        // Python reads CSS in text mode, which turns \r\n and lone \r into \n.
        let source = fs::read_to_string(&self.path)
            .map_err(|e| e.to_string())?
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        let css = CLASS_PATTERN.replace_all(&source, |captures: &regex::Captures<'_>| {
            let token = &captures[0][1..];
            mappings
                .get(token)
                .map(|x| format!(".{x}"))
                .unwrap_or_else(|| captures[0].to_owned())
        });
        let css = CLASS_ATTR_PATTERN
            .replace_all(&css, |captures: &regex::Captures<'_>| {
                let matched = &captures[0];
                let token = &matched[9..matched.len() - 2];
                mappings
                    .get(token)
                    .map(|replacement| {
                        format!(
                            "{}{}{}",
                            &matched[..9],
                            replacement,
                            &matched[matched.len() - 2..]
                        )
                    })
                    .unwrap_or_else(|| matched.to_owned())
            })
            .into_owned();
        self.css = Some(css);
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Component {
    pub name: String,
    pub kind: String,
    pub on: String,
    pub value: String,
    pub css_variable: String,
    pub inject_id: usize,
}

impl Component {
    pub fn to_dict(&self) -> Value {
        json!({"name": self.name, "type": self.kind, "on": self.on, "value": self.value})
    }
}

#[derive(Clone, Debug)]
pub struct Patch {
    pub name: String,
    pub default: String,
    pub value: String,
    pub kind: String,
    pub options: IndexMap<String, Vec<usize>>,
    pub injects: Vec<usize>,
    pub components: Vec<Component>,
}

impl Patch {
    pub fn get_value(&self) -> Value {
        if self.components.is_empty() {
            Value::String(self.value.clone())
        } else {
            let mut components = Map::new();
            for component in &self.components {
                components.insert(
                    component.name.clone(),
                    Value::String(component.value.clone()),
                );
            }
            json!({"value": self.value, "components": components})
        }
    }

    pub fn to_dict(&self) -> Value {
        json!({
            "name": self.name,
            "default": self.default,
            "value": self.value,
            "options": self.options.keys().cloned().collect::<Vec<_>>(),
            "type": self.kind,
            "components": self.components.iter().map(Component::to_dict).collect::<Vec<_>>()
        })
    }

    pub fn check_value(&mut self) {
        if !self.options.contains_key(&self.value) {
            self.value.clone_from(&self.default);
        }
        if !["dropdown", "checkbox", "slider", "none"].contains(&self.kind.as_str()) {
            self.kind = "dropdown".to_owned();
        }
        if self.kind == "checkbox"
            && !(self.options.contains_key("No") && self.options.contains_key("Yes"))
        {
            self.kind = "dropdown".to_owned();
        }
    }

    pub fn set_value(
        &mut self,
        value: &Value,
        arena: &mut [Inject],
        root: Option<&Path>,
    ) -> Result<(), String> {
        if let Some(text) = value.as_str() {
            self.value = text.to_owned();
            return Ok(());
        }
        if let Some(object) = value.as_object() {
            if let Some(text) = object.get("value").and_then(Value::as_str) {
                self.value = text.to_owned();
            }
            if let Some(components) = object.get("components") {
                let components = components.as_object().ok_or_else(|| "???".to_owned())?;
                for component in &mut self.components {
                    if let Some(value) = components.get(&component.name).and_then(Value::as_str) {
                        component.value = value.to_owned();
                        let injector = &mut arena[component.inject_id];
                        let _ = generate_component(component, injector, root);
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub theme_path: PathBuf,
    pub source: Option<Value>,
    pub config_path: PathBuf,
    pub name: String,
    pub display_name: Option<String>,
    pub id: String,
    pub version: String,
    pub author: String,
    pub require: u64,
    pub flags: Vec<String>,
    pub tab_mappings: IndexMap<String, Vec<String>>,
    pub dependencies: Value,
    pub bundled: bool,
    pub enabled: bool,
    pub priority: i64,
    pub created: Option<f64>,
    pub modified: Option<f64>,
    pub injects: Vec<usize>,
    pub patches: Vec<Patch>,
}

impl Theme {
    pub fn parse(
        theme_path: &Path,
        config_path: &Path,
        theme_root: &Path,
        user: &str,
        mappings: &IndexMap<String, Vec<String>>,
        arena: &mut Vec<Inject>,
    ) -> Result<Self, String> {
        let mut priority = 0;
        if let Ok(text) = fs::read_to_string(theme_path.join("PRIORITY")) {
            priority = text
                .lines()
                .next()
                .unwrap_or_default()
                .trim()
                .parse()
                .unwrap_or(0);
        }
        let config_name = if user == "root" {
            "config_ROOT.json"
        } else {
            "config_USER.json"
        };
        let config_file = config_path.join(config_name);
        let modified = metadata_time(&config_file);
        let manifest_file = theme_path.join("theme.json");
        let manifest_time = metadata_time(&manifest_file);
        let manifest = match fs::read(&manifest_file) {
            Ok(bytes) => Some(serde_json::from_slice::<Value>(&bytes).map_err(|e| e.to_string())?)
                .filter(|x| !x.is_null()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.to_string()),
        };
        let mut theme = Self {
            theme_path: theme_path.to_path_buf(),
            source: fs::read(theme_path.join("cssloader_source.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
                .filter(|source| {
                    matches!(source["kind"].as_str(), Some("link" | "zip" | "store"))
                        && ["location", "id", "label", "version"]
                            .iter()
                            .all(|key| source[*key].is_string())
                }),
            config_path: config_path.to_path_buf(),
            name: String::new(),
            display_name: None,
            id: String::new(),
            version: "v1.0".into(),
            author: String::new(),
            require: 1,
            flags: Vec::new(),
            tab_mappings: IndexMap::new(),
            dependencies: json!({}),
            bundled: theme_path != config_path,
            enabled: false,
            priority,
            created: manifest_time,
            modified,
            injects: Vec::new(),
            patches: Vec::new(),
        };
        let Some(manifest) = manifest else {
            if theme_path.join("theme.css").exists() {
                theme.name = basename(theme_path);
                theme.id.clone_from(&theme.name);
                theme.dependencies = json!([]);
                let id = add_file_inject(
                    arena,
                    theme_path.join("theme.css"),
                    vec![".*".into()],
                    mappings,
                    &theme.tab_mappings,
                )?;
                theme.injects.push(id);
                return Ok(theme);
            }
            let sfp_files = [
                (
                    "libraryroot.custom.css",
                    vec![
                        "desktop".into(),
                        "desktopoverlay".into(),
                        "desktopcontextmenu".into(),
                    ],
                ),
                (
                    "bigpicture.custom.css",
                    vec!["bigpicture".into(), "bigpictureoverlay".into()],
                ),
                ("friends.custom.css", vec!["desktopchat".into()]),
                ("webkit.css", vec!["store".into()]),
            ];
            for (filename, tabs) in sfp_files {
                let file = theme_path.join(filename);
                if file.exists() {
                    let id = add_file_inject(arena, file, tabs, mappings, &theme.tab_mappings)?;
                    theme.injects.push(id);
                }
            }
            if theme.injects.is_empty() {
                return Err("Folder does not look like a theme?".into());
            }
            theme.name = basename(theme_path);
            theme.id.clone_from(&theme.name);
            theme.dependencies = json!([]);
            return Ok(theme);
        };

        theme.name = required_string(&manifest, "name")?;
        theme.display_name = manifest
            .get("display_name")
            .and_then(Value::as_str)
            .map(str::to_owned);
        theme.id = manifest
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or(&theme.name)
            .to_owned();
        theme.version = manifest
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or("v1.0")
            .to_owned();
        theme.author = manifest
            .get("author")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        theme.require = match manifest.get("manifest_version") {
            None => 1,
            Some(Value::Number(n)) => n
                .as_u64()
                .ok_or_else(|| "invalid literal for int()".to_owned())?,
            Some(Value::String(s)) => s
                .parse::<u64>()
                .map_err(|_| format!("invalid literal for int() with base 10: '{s}'"))?,
            Some(_) => {
                return Err(
                    "int() argument must be a string, a bytes-like object or a real number".into(),
                );
            }
        };
        if theme.require > CSS_LOADER_VER {
            return Err(format!(
                "A newer version of the CssLoader is required to load this theme (Read manifest version {} but only up to {} is supported)",
                theme.require, CSS_LOADER_VER
            ));
        }
        if let Some(flags) = manifest.get("flags") {
            let flags = flags
                .as_array()
                .ok_or_else(|| "'NoneType' object is not iterable".to_owned())?;
            theme.flags = flags
                .iter()
                .map(|x| {
                    x.as_str()
                        .ok_or_else(|| "'NoneType' object has no attribute 'upper'".to_owned())
                        .map(str::to_uppercase)
                })
                .collect::<Result<_, _>>()?;
        }
        if let Some(tabs) = manifest.get("tabs").and_then(Value::as_object) {
            for (name, values) in tabs {
                let values = values
                    .as_array()
                    .ok_or_else(|| format!("'{}' object is not iterable", python_type(values)))?;
                theme.tab_mappings.insert(
                    name.clone(),
                    values
                        .iter()
                        .map(|x| x.as_str().unwrap_or_default().to_owned())
                        .collect(),
                );
            }
        }
        theme.dependencies = manifest
            .get("dependencies")
            .cloned()
            .unwrap_or_else(|| json!({}));

        if let Some(inject) = manifest.get("inject") {
            let entries = inject
                .as_object()
                .ok_or_else(|| "'NoneType' object is not iterable".to_owned())?;
            for (key, tabs) in entries {
                let tabs = string_list(tabs)?;
                if key.starts_with("--") {
                    let value = tabs.first().cloned().unwrap_or_default();
                    let selectors = expand_tabs(
                        tabs.get(1..).unwrap_or_default(),
                        &theme.tab_mappings,
                        mappings,
                    )?;
                    let css = format!(":root {{ {key}: {value}; }}");
                    let id = add_inline_inject(arena, selectors, css);
                    theme.injects.push(id);
                } else {
                    let id = add_file_inject(
                        arena,
                        theme_path.join(key),
                        tabs,
                        mappings,
                        &theme.tab_mappings,
                    )?;
                    theme.injects.push(id);
                }
            }
        }
        if let Some(patches) = manifest.get("patches") {
            let patch_obj = patches
                .as_object()
                .ok_or_else(|| "'NoneType' object is not iterable".to_owned())?;
            for (name, data) in patch_obj {
                theme.patches.push(parse_patch(
                    &theme, name, data, theme_root, mappings, arena,
                )?);
            }
        }
        Ok(theme)
    }

    pub fn get_display_name(&self) -> &str {
        self.display_name.as_deref().unwrap_or(&self.name)
    }

    pub fn to_dict(&self) -> Value {
        let dependencies = dependency_names(&self.dependencies);
        let mut data = json!({
            "id": self.id, "name": self.name, "display_name": self.get_display_name(),
            "version": self.version, "author": self.author, "enabled": self.enabled,
            "patches": self.patches.iter().map(Patch::to_dict).collect::<Vec<_>>(),
            "bundled": self.bundled, "require": self.require, "dependencies": dependencies,
            "flags": self.flags, "created": self.created, "modified": self.modified
        });
        if let Some(source) = &self.source {
            data["source"] = source.clone();
        }
        data
    }

    pub fn config_value(&self) -> Value {
        let mut config = Map::new();
        config.insert("active".into(), Value::Bool(self.enabled));
        for patch in &self.patches {
            config.insert(patch.name.clone(), patch.get_value());
        }
        Value::Object(config)
    }

    pub fn save(&mut self, user: &str) -> Result<(), String> {
        fs::create_dir_all(&self.config_path).map_err(|e| e.to_string())?;
        let file = self.config_path.join(if user == "root" {
            "config_ROOT.json"
        } else {
            "config_USER.json"
        });
        fs::write(&file, self.config_value().to_string()).map_err(|e| e.to_string())?;
        self.modified = Some(now_seconds());
        Ok(())
    }

    pub fn all_inject_ids(&self) -> Vec<usize> {
        let mut ids = self.injects.clone();
        for patch in &self.patches {
            ids.extend(patch.injects.iter().copied());
        }
        ids
    }
}

fn parse_patch(
    theme: &Theme,
    name: &str,
    data: &Value,
    root: &Path,
    mappings: &IndexMap<String, Vec<String>>,
    arena: &mut Vec<Inject>,
) -> Result<Patch, String> {
    let object = data
        .as_object()
        .ok_or_else(|| "'NoneType' object is not iterable".to_owned())?;
    let default = object
        .get("default")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let version_two = object.contains_key("values");
    let mut option_data: IndexMap<String, Value> = IndexMap::new();
    if version_two {
        let values = object
            .get("values")
            .and_then(Value::as_object)
            .ok_or_else(|| "'NoneType' object is not iterable".to_owned())?;
        for (key, value) in values {
            option_data.insert(key.clone(), value.clone());
        }
    } else {
        for (key, value) in object {
            if key != "default" {
                option_data.insert(key.clone(), value.clone());
            }
        }
    }
    if option_data.is_empty() {
        return Err(format!(
            "In patch '{name}' there is less than 1 value present"
        ));
    }
    let default = default.unwrap_or_else(|| option_data.keys().next().cloned().unwrap_or_default());
    if !option_data.contains_key(&default) {
        return Err(format!(
            "In patch '{name}', '{default}' does not exist as a patch option"
        ));
    }
    let kind = object
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("dropdown")
        .to_owned();
    let mut patch = Patch {
        name: name.to_owned(),
        default: default.clone(),
        value: default,
        kind,
        options: IndexMap::new(),
        injects: Vec::new(),
        components: Vec::new(),
    };
    for (option, inject_data) in option_data {
        let entries = inject_data
            .as_object()
            .ok_or_else(|| "'NoneType' object is not iterable".to_owned())?;
        let mut ids = Vec::new();
        for (key, tabs) in entries {
            let tabs = string_list(tabs)?;
            let id = if key.starts_with("--") {
                let value = tabs.first().cloned().unwrap_or_default();
                add_inline_inject(
                    arena,
                    expand_tabs(
                        tabs.get(1..).unwrap_or_default(),
                        &theme.tab_mappings,
                        mappings,
                    )?,
                    format!(":root {{ {key}: {value}; }}"),
                )
            } else {
                add_file_inject(
                    arena,
                    theme.theme_path.join(key),
                    tabs,
                    mappings,
                    &theme.tab_mappings,
                )?
            };
            ids.push(id);
        }
        patch.injects.extend(ids.iter().copied());
        patch.options.insert(option, ids);
    }
    if let Some(components) = object.get("components") {
        let components = components
            .as_array()
            .ok_or_else(|| "'NoneType' object is not iterable".to_owned())?;
        for source in components {
            let name = required_string(source, "name")?;
            let kind = required_string(source, "type")?;
            if kind != "color-picker" && kind != "image-picker" {
                return Err(format!("Unknown component type '{kind}'"));
            }
            let mut default = required_string(source, "default")?;
            if kind == "color-picker" && !valid_color(&default) {
                default = "#FFFFFF".into();
            }
            if kind == "image-picker" {
                validate_image(&default, root)?;
            }
            let on = required_string(source, "on")?;
            if !patch.options.contains_key(&on) {
                return Err("Component references non-existent value".into());
            }
            let mut variable = required_string(source, "css_variable")?;
            if !variable.starts_with("--") {
                variable = format!("--{variable}");
            }
            let tabs = string_list(source.get("tabs").ok_or_else(|| "'tabs'".to_owned())?)?;
            let selectors = expand_tabs(&tabs, &theme.tab_mappings, mappings)?;
            let inject_id = add_inline_inject(arena, selectors, String::new());
            let component = Component {
                name,
                kind,
                on: on.clone(),
                value: default,
                css_variable: variable,
                inject_id,
            };
            let _ = generate_component(&component, &mut arena[inject_id], Some(root));
            patch.options.get_mut(&on).unwrap().push(inject_id);
            patch.components.push(component);
            patch.injects.push(inject_id);
        }
    }
    patch.check_value();
    Ok(patch)
}

pub(crate) fn generate_component(
    component: &Component,
    inject: &mut Inject,
    root: Option<&Path>,
) -> Result<(), String> {
    if component.css_variable.contains(';') || component.value.contains(';') {
        return Err("???".into());
    }
    let css = if component.kind == "color-picker" {
        let rgb = if component.value.starts_with('#') {
            parse_hex_rgb(&component.value)
        } else if (component.value.starts_with("hsla(") || component.value.starts_with("hsl("))
            && component.value.ends_with(')')
        {
            parse_hsl(&component.value)
        } else {
            None
        };
        if let Some((r, g, b)) = rgb {
            format!(
                ":root {{ {}: {}; {}_r: {}; {}_g: {}; {}_b: {}; {}_rgb: {}, {}, {}; }}",
                component.css_variable,
                component.value,
                component.css_variable,
                r,
                component.css_variable,
                g,
                component.css_variable,
                b,
                component.css_variable,
                r,
                g,
                b
            )
        } else {
            format!(
                ":root {{ {}: {}; }}",
                component.css_variable, component.value
            )
        }
    } else {
        if let Some(root) = root {
            validate_image(&component.value, root)?;
        }
        let value = component.value.replace(' ', "%20").replace('\\', "/");
        format!(
            ":root {{ {}: url(/themes_custom/{}) }}",
            component.css_variable, value
        )
    };
    inject.css = Some(css);
    Ok(())
}

fn parse_hex_rgb(value: &str) -> Option<(i32, i32, i32)> {
    let digits = value.strip_prefix('#')?;
    if ![3, 4, 6, 8].contains(&digits.len()) || !digits.chars().all(|x| x.is_ascii_hexdigit()) {
        return None;
    }
    if digits.len() < 6 {
        Some((
            i32::from_str_radix(&digits[0..1], 16).ok()? * 17,
            i32::from_str_radix(&digits[1..2], 16).ok()? * 17,
            i32::from_str_radix(&digits[2..3], 16).ok()? * 17,
        ))
    } else {
        Some((
            i32::from_str_radix(&digits[0..2], 16).ok()?,
            i32::from_str_radix(&digits[2..4], 16).ok()?,
            i32::from_str_radix(&digits[4..6], 16).ok()?,
        ))
    }
}

fn parse_hsl(value: &str) -> Option<(i32, i32, i32)> {
    let inside = value.get(value.find('(')? + 1..value.len().checked_sub(1)?)?;
    let parts: Vec<_> = inside.split(',').collect();
    if parts.len() < 3 {
        return None;
    }
    let h: f64 = parts[0].trim().parse().ok()?;
    let s: f64 = parts[1].trim().strip_suffix('%')?.parse::<f64>().ok()? / 100.0;
    let l: f64 = parts[2].trim().strip_suffix('%')?.parse::<f64>().ok()? / 100.0;
    let h = h / 360.0;
    if s == 0.0 {
        let gray = (l * 255.0) as i32;
        return Some((gray, gray, gray));
    }
    let m2 = if l <= 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let m1 = 2.0 * l - m2;
    let mask = |mut hue: f64| -> f64 {
        hue = hue.rem_euclid(1.0);
        if hue < 1.0 / 6.0 {
            m1 + (m2 - m1) * hue * 6.0
        } else if hue < 0.5 {
            m2
        } else if hue < 2.0 / 3.0 {
            m1 + (m2 - m1) * (2.0 / 3.0 - hue) * 6.0
        } else {
            m1
        }
    };
    Some((
        (mask(h + 1.0 / 3.0) * 255.0) as i32,
        (mask(h) * 255.0) as i32,
        (mask(h - 1.0 / 3.0) * 255.0) as i32,
    ))
}

fn expand_tabs_inner(
    tabs: &[String],
    theme_tabs: &IndexMap<String, Vec<String>>,
    mapping: &IndexMap<String, Vec<String>>,
    stack: &mut Vec<String>,
    result: &mut Vec<String>,
    visited: &mut usize,
) -> Result<(), String> {
    let actual = if tabs.is_empty() {
        theme_tabs.get("default").map(Vec::as_slice).unwrap_or(&[])
    } else {
        tabs
    };
    for tab in actual {
        *visited += 1;
        if *visited > 10_000 {
            return Err("Too many tab names".into());
        }
        if let Some(children) = theme_tabs.get(tab).or_else(|| mapping.get(tab)) {
            if stack.len() >= 32 {
                return Err("Tab aliases are nested too deeply".into());
            }
            if stack.contains(tab) {
                return Err(format!(
                    "Cyclic tab alias: {}",
                    stack
                        .iter()
                        .chain(std::iter::once(tab))
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" -> ")
                ));
            }
            stack.push(tab.clone());
            expand_tabs_inner(children, theme_tabs, mapping, stack, result, visited)?;
            stack.pop();
        } else {
            result.push(tab.clone());
        }
    }
    Ok(())
}

pub fn expand_tabs(
    tabs: &[String],
    theme_tabs: &IndexMap<String, Vec<String>>,
    mapping: &IndexMap<String, Vec<String>>,
) -> Result<Vec<String>, String> {
    let mut result = Vec::new();
    let mut stack = Vec::new();
    expand_tabs_inner(tabs, theme_tabs, mapping, &mut stack, &mut result, &mut 0)?;
    Ok(result)
}

fn valid_color(value: &str) -> bool {
    value.starts_with('#')
        && [4, 5, 7, 9].contains(&value.len())
        && value[1..].chars().all(|x| x.is_ascii_hexdigit())
}

fn validate_image(value: &str, root: &Path) -> Result<(), String> {
    if value.trim().starts_with('/') {
        return Err("Image Picker path cannot be absolute".into());
    }
    if value.split('/').any(|x| x.trim() == "..") {
        return Err("Going back in a relative path is not allowed".into());
    }
    if !root.join(value).exists() {
        return Err("Image Picker specified image does not exist".into());
    }
    Ok(())
}

fn add_file_inject(
    arena: &mut Vec<Inject>,
    path: PathBuf,
    tabs: Vec<String>,
    mapping: &IndexMap<String, Vec<String>>,
    theme_tabs: &IndexMap<String, Vec<String>>,
) -> Result<usize, String> {
    let selectors = expand_tabs(&tabs, theme_tabs, mapping)?;
    let inject = Inject::new(path, selectors, None);
    let id = arena.len();
    arena.push(inject);
    Ok(id)
}

fn add_inline_inject(arena: &mut Vec<Inject>, selectors: Vec<String>, css: String) -> usize {
    let id = arena.len();
    arena.push(Inject::new(PathBuf::new(), selectors, Some(css)));
    id
}

pub fn default_mappings() -> IndexMap<String, Vec<String>> {
    [
        ("desktop", vec!["Steam|SteamLibraryWindow"]),
        ("desktopchat", vec!["!friendsui-container"]),
        (
            "desktoppopup",
            vec![
                "OverlayBrowser_Browser",
                "SP Overlay:.*",
                "notificationtoasts_.*",
                "SteamBrowser_Find",
                "OverlayTab\\d+_Find",
                "!ModalDialogPopup",
                "!FullModalOverlay",
            ],
        ),
        ("desktopoverlay", vec!["desktoppopup"]),
        ("desktopcontextmenu", vec![".*Menu", ".*Supernav"]),
        (
            "bigpicture",
            vec!["~Valve Steam Gamepad/default~", "~Valve%20Steam%20Gamepad~"],
        ),
        ("bigpictureoverlay", vec!["QuickAccess", "MainMenu"]),
        (
            "store",
            vec![
                "~https://store.steampowered.com~",
                "~https://steamcommunity.com~",
            ],
        ),
        ("SP", vec!["bigpicture"]),
        ("Steam Big Picture Mode", vec!["bigpicture"]),
        ("MainMenu", vec!["MainMenu.*"]),
        ("MainMenu_.*", vec!["MainMenu"]),
        ("QuickAccess", vec!["QuickAccess.*"]),
        ("QuickAccess_.*", vec!["QuickAccess"]),
        ("Steam", vec!["desktop"]),
        ("SteamLibraryWindow", vec!["desktop"]),
        ("All", vec!["bigpicture", "bigpictureoverlay"]),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.into_iter().map(str::to_owned).collect()))
    .collect()
}

pub(crate) const LATEST_STEAM_VERSION: &str = "99999999999999";

pub struct ClassMappings {
    pub classes: HashMap<String, String>,
    pub version: Option<String>,
}

pub fn load_class_mappings(path: &Path) -> Result<ClassMappings, String> {
    parse_class_mappings(&fs::read(path).map_err(|e| e.to_string())?, None)
}

pub(crate) fn parse_class_mappings(
    content: &[u8],
    versioned_for: Option<(&str, &str)>,
) -> Result<ClassMappings, String> {
    let value: Value = serde_json::from_slice(content).map_err(|e| e.to_string())?;
    let object = value
        .as_object()
        .ok_or_else(|| "CSS translations are not a JSON object".to_owned())?;
    if object.contains_key("versions") && object.contains_key("module_mappings") {
        let (version, branch) = versioned_for.unwrap_or((LATEST_STEAM_VERSION, "stable"));
        return resolve_versioned_mappings(&value, version, branch);
    }
    if versioned_for.is_some() {
        return Err("Expected a 2.2 mapping history".into());
    }
    if object.is_empty() {
        return Err("CSS translations are empty".to_owned());
    }
    let mut result = HashMap::new();
    for (uid, versions) in object {
        let values = versions
            .as_array()
            .ok_or_else(|| format!("CSS translation '{uid}' is not a list"))?;
        let latest = values
            .last()
            .and_then(Value::as_str)
            .ok_or_else(|| format!("CSS translation '{uid}' has no latest mapping"))?;
        for old in values.iter().take(values.len().saturating_sub(1)) {
            let old = old
                .as_str()
                .ok_or_else(|| format!("CSS translation '{uid}' contains a non-string class"))?;
            result.insert(old.to_owned(), latest.to_owned());
        }
    }
    Ok(ClassMappings {
        classes: result,
        version: None,
    })
}

fn closest<'a>(
    history: &'a Map<String, Value>,
    same_branch: &HashMap<&str, i64>,
    target: &str,
) -> Option<(&'a String, &'a Value)> {
    if let Some(exact) = history.get_key_value(target) {
        return Some(exact);
    }
    let target = target.parse::<i64>().ok()?;
    // A single pass gives the first entry of a stable descending numeric sort.
    history
        .iter()
        .rev()
        .filter_map(|entry| Some((*same_branch.get(entry.0.as_str())?, entry)))
        .filter(|(version, _)| *version < target)
        .max_by_key(|(version, _)| *version)
        .map(|(_, entry)| entry)
}

fn resolve_versioned_mappings(
    value: &Value,
    client_version: &str,
    branch: &str,
) -> Result<ClassMappings, String> {
    let versions = value["versions"]
        .as_object()
        .ok_or("CSS mapping versions must be an object")?;
    let mut same_branch = HashMap::new();
    for (key, branches) in versions {
        let Ok(number) = key.parse::<i64>() else {
            continue;
        };
        let same = match branches {
            Value::String(name) => name.contains(branch),
            Value::Array(names) if names.iter().all(Value::is_string) => {
                names.iter().any(|name| name == branch)
            }
            _ => return Err(format!("Invalid branches for Steam version '{key}'")),
        };
        if same {
            same_branch.insert(key.as_str(), number);
        }
    }
    let client_version = if client_version.is_empty() {
        LATEST_STEAM_VERSION
    } else {
        client_version
    };
    let (root, _) = closest(versions, &same_branch, client_version)
        .ok_or_else(|| format!("No mappings for Steam {client_version} ({branch})"))?;
    let modules = value["module_mappings"]
        .as_object()
        .ok_or("CSS module mappings must be an object")?;
    let mut result = HashMap::new();
    let mut protected = HashSet::new();
    // Encounter order matters: later properties and modules own duplicate aliases.
    for (chain, module) in modules {
        let name = match &module["name"] {
            Value::String(name) => Some(name).filter(|name| !name.is_empty()),
            Value::Null => None,
            _ => return Err(format!("Invalid name for CSS module '{chain}'")),
        };
        let current = module["ids"]
            .as_object()
            .ok_or_else(|| format!("Invalid IDs for CSS module '{chain}'"))?
            .contains_key(root);
        let properties = module["classname_mappings"]
            .as_object()
            .ok_or_else(|| format!("Invalid properties for CSS module '{chain}'"))?;
        for (prop, history) in properties {
            let history = history
                .as_object()
                .ok_or_else(|| format!("Invalid history for '{chain}_{prop}'"))?;
            let target = closest(history, &same_branch, root)
                .map(|(_, value)| value)
                .or_else(|| history.values().next_back())
                .and_then(Value::as_str)
                .ok_or_else(|| format!("Missing target for '{chain}_{prop}'"))?;
            for class in history.values() {
                let alias = class
                    .as_str()
                    .ok_or_else(|| format!("Non-string class for '{chain}_{prop}'"))?;
                if alias != target {
                    result.insert(alias.to_owned(), target.to_owned());
                }
            }
            if let Some(name) = name {
                result.insert(format!("{name}_{prop}"), target.to_owned());
            }
            result.insert(format!("_{chain}_{prop}"), target.to_owned());
            if current
                && !target.is_empty()
                && !target.as_bytes()[0].is_ascii_digit()
                && !target.contains(' ')
            {
                protected.insert(target);
            }
        }
    }
    if result.is_empty() {
        return Err("CSS mapping history is empty".into());
    }
    if let Some(literals) = value.get("literals") {
        let literals = literals
            .as_object()
            .ok_or("CSS mapping literals must be an object")?;
        let classes = if same_branch.contains_key(root.as_str()) {
            literals.get(&format!("{root}.{branch}"))
        } else {
            // An exact root can be a build of the other branch only; use that build's list.
            ["stable", "beta"]
                .iter()
                .find_map(|other| literals.get(&format!("{root}.{other}")))
        };
        if let Some(classes) = classes {
            for class in classes.as_array().ok_or("Invalid CSS mapping literals")? {
                protected.insert(class.as_str().ok_or("Invalid CSS mapping literal")?);
            }
        }
    }
    for class in protected {
        result.remove(class);
    }
    Ok(ClassMappings {
        classes: result,
        version: Some(root.clone()),
    })
}

/// Maps each current Steam class hash to the name theme authors write, such as `gamepadui_BasicUiRoot`.
/// Prefers `module_Name`; otherwise the shortest old name that does not start with `_`.
pub fn readable_class_names(mappings: &HashMap<String, String>) -> HashMap<String, String> {
    fn rank(name: &str) -> (bool, usize, &str) {
        let module_name = name.split_once('_').is_some_and(|(module, class)| {
            !module.is_empty()
                && module
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                && !class.is_empty()
                && !class.contains('_')
        });
        (!module_name, name.len(), name)
    }
    let mut result: HashMap<String, String> = HashMap::new();
    for (old, hash) in mappings {
        if old.starts_with('_') || old == hash {
            continue;
        }
        match result.get(hash) {
            Some(best) if rank(best) <= rank(old) => {}
            _ => {
                result.insert(hash.clone(), old.clone());
            }
        }
    }
    result
}

pub fn dependency_names(dependencies: &Value) -> Vec<String> {
    match dependencies {
        Value::Object(values) => values.keys().cloned().collect(),
        Value::Array(values) => values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        Value::String(value) => value.chars().map(|x| x.to_string()).collect(),
        _ => Vec::new(),
    }
}

fn required_string(value: &Value, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("'{key}'"))
}
fn string_list(value: &Value) -> Result<Vec<String>, String> {
    let values = value
        .as_array()
        .ok_or_else(|| format!("'{}' object is not iterable", python_type(value)))?;
    values
        .iter()
        .map(|x| {
            x.as_str()
                .map(str::to_owned)
                .ok_or_else(|| "expected string".into())
        })
        .collect()
}
fn python_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}
fn basename(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn metadata_time(path: &Path) -> Option<f64> {
    let time = fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?;
    Some(time.as_secs_f64())
}
pub fn now_seconds() -> f64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_class_names_prefer_module_name() {
        let mappings: HashMap<String, String> = [
            ("_T8kX7Odg_Error", "RIhu1Bjuhgs-"),
            ("broadcastsettings_Error_2uics", "RIhu1Bjuhgs-"),
            ("broadcastsettings_Error_", "RIhu1Bjuhgs-"),
            ("broadcastsettings_Error", "RIhu1Bjuhgs-"),
            ("Error", "RIhu1Bjuhgs-"),
            ("_2uics0eUp59Ojh_Pg23Ks8", "RIhu1Bjuhgs-"),
            ("_onlyhash", "x1"),
            ("Plain", "x2"),
            ("LongerPlain", "x2"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect();
        let names = readable_class_names(&mappings);
        assert_eq!(names["RIhu1Bjuhgs-"], "broadcastsettings_Error");
        assert_eq!(names["x2"], "Plain");
        assert!(!names.contains_key("x1"));
    }

    #[test]
    fn versioned_mappings_prefer_exact_even_on_the_other_branch() {
        let file = json!({
            "versions": {"9": "stable", "10": ["beta"], "12": ["stable", "beta"]},
            "module_mappings": {"C": {"name": "Menu", "ids": {"10": "42"},
                "classname_mappings": {"Item": {"0": "seed", "9": "old", "10": "other", "12": "new"}}}}
        });
        let mappings = resolve_versioned_mappings(&file, "10", "stable")
            .unwrap()
            .classes;
        assert_eq!(mappings["seed"], "other");
        assert_eq!(mappings["Menu_Item"], "other");
        assert_eq!(mappings["_C_Item"], "other");
        assert_eq!(mappings["new"], "other");
        assert!(!mappings.contains_key("other"));
    }

    #[test]
    fn versioned_mappings_select_the_newest_older_same_branch_root_and_property() {
        let file = json!({
            "versions": {"12": "stable", "9": "stable", "14": "stable", "11": "beta",
                         "13": "beta", "unknown": "stable", "8": "stable"},
            "module_mappings": {"C": {"name": null, "ids": {}, "classname_mappings": {
                "Root": {"9": "nine", "12": "twelve", "13": "thirteen", "14": "fourteen"},
                "Older": {"9": "nine", "11": "eleven", "8": "eight", "abc": "seed"},
                "Last": {"14": "future", "0": "last-in-file"}
            }}}
        });
        let mappings = resolve_versioned_mappings(&file, "012", "stable")
            .unwrap()
            .classes;
        assert_eq!(mappings["_C_Root"], "nine");
        let mappings = resolve_versioned_mappings(&file, "12", "stable")
            .unwrap()
            .classes;
        assert_eq!(mappings["_C_Older"], "nine");
        assert_eq!(mappings["seed"], "nine");
        assert_eq!(mappings["_C_Last"], "last-in-file");
        assert!(resolve_versioned_mappings(&file, "7", "stable").is_err());
    }

    #[test]
    fn mapping_format_detection_and_sentinel_match_the_latest_lists() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mappings.json");
        fs::write(&path, br#"{"id":["seed","old","_C_Item","latest"]}"#).unwrap();
        let lists = load_class_mappings(&path).unwrap().classes;
        fs::write(
            &path,
            br#"{"versions":{"9":"stable","12":["stable"],"15":["beta"]},
                "module_mappings":{"C":{"name":null,"ids":{},
                "classname_mappings":{"Item":{"0":"seed","9":"old","12":"latest"}}}}}"#,
        )
        .unwrap();
        assert_eq!(load_class_mappings(&path).unwrap().classes, lists);
    }

    #[test]
    fn later_aliases_win_but_literals_and_current_classes_are_protected() {
        let file = json!({
            "versions": {"10": ["beta", "stable"]},
            "literals": {"10.stable": ["literal"], "10.beta": ["shared"]},
            "module_mappings": {
                "Z": {"name": "Menu", "ids": {"10": "1"}, "classname_mappings": {
                    "Current": {"10": "live", "0": "shared"},
                    "Size": {"10": "42px"}, "Compound": {"10": "two classes"}
                }},
                "B": {"name": null, "ids": {"9": "2"}, "classname_mappings": {
                    "Old": {"10": "retired"}
                }},
                "A": {"name": null, "ids": {}, "classname_mappings": {
                    "Z": {"0": "shared", "10": "middle"},
                    "A": {"0": "shared", "1": "live", "2": "literal", "3": "retired",
                          "4": "42px", "5": "two classes", "10": "last"}
                }}
            }
        });
        let mappings = resolve_versioned_mappings(&file, "11", "stable")
            .unwrap()
            .classes;
        assert_eq!(mappings["shared"], "last");
        assert_eq!(mappings["retired"], "last");
        assert_eq!(mappings["42px"], "last");
        assert_eq!(mappings["two classes"], "last");
        assert!(!mappings.contains_key("literal"));
        assert!(!mappings.contains_key("live"));
    }

    #[test]
    fn forced_branch_uses_the_exact_root_builds_literals() {
        let file = json!({
            "versions": {"20": ["beta"], "100": ["stable"]},
            "literals": {"20.beta": ["plain20"], "100.stable": ["plain100"]},
            "module_mappings": {"C": {"name": null, "ids": {}, "classname_mappings": {
                "Title": {"0": "plain20", "1": "plain100", "20": "b", "100": "s"}
            }}}
        });
        let forced_stable = resolve_versioned_mappings(&file, "20", "stable")
            .unwrap()
            .classes;
        assert!(!forced_stable.contains_key("plain20"));
        assert_eq!(forced_stable["plain100"], "b");
        let forced_beta = resolve_versioned_mappings(&file, "100", "beta")
            .unwrap()
            .classes;
        assert!(!forced_beta.contains_key("plain100"));
        assert_eq!(forced_beta["plain20"], "s");
    }

    #[test]
    fn limits_nested_and_empty_tab_aliases() {
        let aliases: IndexMap<String, Vec<String>> = (0..33)
            .map(|i| (i.to_string(), vec![(i + 1).to_string()]))
            .collect();
        let expand = |tabs: &[String]| expand_tabs(tabs, &IndexMap::new(), &aliases);
        assert_eq!(expand(&["1".into()]).unwrap(), vec!["33".to_owned()]);
        assert!(expand(&["0".into()]).is_err());

        let empty: IndexMap<String, Vec<String>> =
            IndexMap::from([("empty".to_owned(), Vec::new())]);
        let tabs = vec!["empty".into(); 10_001];
        let result = expand_tabs(&tabs[..10_000], &empty, &aliases).unwrap();
        assert!(result.is_empty());
        assert!(expand_tabs(&tabs, &empty, &aliases).is_err());
    }

    #[test]
    fn rejects_cyclic_tab_aliases() {
        let aliases = [("desktop", vec!["desktop"])]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.into_iter().map(str::to_owned).collect()))
            .collect();
        assert!(
            expand_tabs(&["desktop".into()], &IndexMap::new(), &aliases)
                .unwrap_err()
                .contains("Cyclic tab alias")
        );
    }

    #[test]
    fn hex_rgb_expands_short_channels_and_ignores_alpha() {
        assert_eq!(parse_hex_rgb("#fff"), Some((255, 255, 255)));
        assert_eq!(parse_hex_rgb("#808080"), Some((128, 128, 128)));
        assert_eq!(parse_hex_rgb("#0f08"), Some((0, 255, 0)));
    }

    #[test]
    fn hsl_uses_the_same_channel_scale_for_gray_and_color() {
        assert_eq!(parse_hsl("hsl(0, 0%, 50%)"), Some((127, 127, 127)));
        assert_eq!(parse_hsl("hsl(120, 100%, 50%)"), Some((0, 255, 0)));
    }

    #[test]
    fn negative_hue_wraps_and_fractional_hsl_parses() {
        assert_eq!(parse_hsl("hsl(0, 50%, 50%)"), Some((191, 63, 63)));
        assert!(parse_hsl("hsl(180, 50.5%, 40%)").is_some());
    }

    #[test]
    fn class_mapping_preserves_css_escapes_and_backticks() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("icons.css");
        let css = r#".Old[class*="Old"]::before { content: "\f101"; } /* ` */"#;
        fs::write(&path, css).unwrap();
        let mut inject = Inject::new(path, vec!["desktop".into()], None);
        inject
            .load(&HashMap::from([("Old".into(), "New".into())]))
            .unwrap();
        assert_eq!(inject.css.unwrap(), css.replace("Old", "New"));
    }

    #[test]
    fn css_line_endings_match_python_text_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("crlf.css");
        fs::write(&path, "a {\r\n  color: red;\r}\r\n").unwrap();
        let mut inject = Inject::new(path, vec!["desktop".into()], None);
        inject.load(&HashMap::new()).unwrap();
        assert_eq!(inject.css.as_deref(), Some("a {\n  color: red;\n}\n"));
    }
}
