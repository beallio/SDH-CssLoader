use ring::digest::{Context, SHA256};
use std::{
    fmt::Write as _,
    fs,
    io::{self, ErrorKind, Read, Write},
    os::unix::fs::PermissionsExt,
    path::{Component, Path},
};
use tempfile::NamedTempFile;

pub const IMAGE_DIR: &str = "cssloader-images";
const MAX_BYTES: u64 = 64 * 1024 * 1024;
const EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "avif", "gif", "svg"];

pub fn import_image(root: &Path, source: &Path) -> Result<String, String> {
    let extension = source
        .extension()
        .and_then(|s| s.to_str())
        .and_then(|s| EXTENSIONS.iter().find(|ext| ext.eq_ignore_ascii_case(s)))
        .ok_or("Select a supported picture file")?;
    if let Ok(relative) = source.strip_prefix(root)
        && (relative.parent() == Some(Path::new(""))
            || relative.parent() == Some(Path::new(IMAGE_DIR)))
        && !source.components().any(|c| c == Component::ParentDir)
    {
        return relative
            .to_str()
            .map(str::to_owned)
            .ok_or_else(|| "Invalid picture path".to_owned());
    }
    copy_image(root, source, extension).map_err(|e| e.to_string())
}

fn copy_image(root: &Path, source: &Path, extension: &str) -> io::Result<String> {
    let metadata = source.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::other("Select a regular file"));
    }
    let mut input = fs::File::open(source)?;
    let folder = root.join(IMAGE_DIR);
    if let Err(e) = fs::create_dir(&folder)
        && (e.kind() != ErrorKind::AlreadyExists || !folder.symlink_metadata()?.is_dir())
    {
        return Err(e);
    }
    let mut temp = NamedTempFile::new_in(&folder)?;
    let mut hash = Context::new(&SHA256);
    let mut buffer = [0; 64 * 1024];
    let mut size = 0;
    loop {
        let count = input.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        size += count as u64;
        if size > MAX_BYTES {
            return Err(io::Error::other("Pictures must be 64 MiB or smaller"));
        }
        hash.update(&buffer[..count]);
        temp.write_all(&buffer[..count])?;
    }
    let mut relative = format!("{IMAGE_DIR}/");
    for byte in hash.finish().as_ref() {
        write!(relative, "{byte:02x}").unwrap();
    }
    write!(relative, ".{extension}").unwrap();
    let target = root.join(&relative);
    temp.as_file()
        .set_permissions(fs::Permissions::from_mode(0o644))?;
    if let Err(e) = temp.persist_noclobber(&target)
        && (e.error.kind() != ErrorKind::AlreadyExists || !target.symlink_metadata()?.is_file())
    {
        return Err(e.error);
    }
    Ok(relative)
}

pub fn remove_unused_images<'a>(root: &Path, live: impl Iterator<Item = &'a str>) {
    if let Err(error) = clean_images(root, live) {
        log::warn!("Could not clean up theme pictures: {error}");
    }
}

fn clean_images<'a>(root: &Path, live: impl Iterator<Item = &'a str>) -> io::Result<()> {
    let folder = root.join(IMAGE_DIR);
    match folder.symlink_metadata() {
        Ok(meta) if meta.is_dir() => (),
        Ok(_) => return Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    }
    let mut unused = Vec::new();
    for entry in fs::read_dir(&folder)? {
        let entry = entry?;
        if let Ok(name) = entry.file_name().into_string()
            && let Some((hash, ext)) = name.split_once('.')
            && hash.len() == 64
            && hash.bytes().all(|c| c.is_ascii_hexdigit())
            && EXTENSIONS.contains(&ext)
            && entry.file_type()?.is_file()
        {
            unused.push(name);
        }
    }
    for value in live {
        unused.retain(|name| !value.contains(name));
    }
    if unused.is_empty() {
        return Ok(());
    }
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if path == folder {
            continue;
        }
        match path.metadata() {
            Ok(meta) if meta.is_dir() => (),
            Ok(_) => continue,
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        }
        for file in ["theme.json", "config_USER.json", "config_ROOT.json"] {
            match fs::read_to_string(path.join(file)) {
                Ok(text) => unused.retain(|name| !text.contains(name)),
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            }
            if unused.is_empty() {
                return Ok(());
            }
        }
    }
    for name in unused {
        fs::remove_file(folder.join(name))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    #[test]
    fn copies_once_and_normalizes_extension() {
        let root = tempfile::tempdir().unwrap();
        let source = tempfile::tempdir().unwrap();
        let path = source.path().join("photo.JPG");
        fs::write(&path, b"abc").unwrap();
        let relative = import_image(root.path(), &path).unwrap();
        assert_eq!(
            relative,
            "cssloader-images/ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad.jpg"
        );
        let copy = root.path().join(&relative);
        assert_eq!(fs::read(&copy).unwrap(), b"abc");
        let meta = copy.metadata().unwrap();
        assert_eq!(meta.mode() & 0o777, 0o644);
        assert_eq!(import_image(root.path(), &path).unwrap(), relative);
        assert_eq!(copy.metadata().unwrap().ino(), meta.ino());
    }

    #[test]
    fn only_reuses_paths_inside_root_without_parent_components() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("photo.PNG"), b"inside").unwrap();
        assert_eq!(
            import_image(&root, &root.join("photo.PNG")).unwrap(),
            "photo.PNG"
        );
        assert!(!root.join(IMAGE_DIR).exists());
        fs::write(dir.path().join("photo.png"), b"outside").unwrap();
        let relative = import_image(&root, &root.join("../photo.png")).unwrap();
        assert!(Path::new(&relative).starts_with(IMAGE_DIR));
        assert_eq!(fs::read(root.join(relative)).unwrap(), b"outside");
    }

    #[test]
    fn picture_survives_theme_replacement() {
        let root = tempfile::tempdir().unwrap();
        let theme = root.path().join("Example");
        fs::create_dir(&theme).unwrap();
        let path = theme.join("photo.png");
        fs::write(&path, b"photo").unwrap();
        let relative = import_image(root.path(), &path).unwrap();
        fs::remove_dir_all(theme).unwrap();
        let copy = root.path().join(&relative);
        assert_eq!(fs::read(&copy).unwrap(), b"photo");
        assert_eq!(import_image(root.path(), &copy).unwrap(), relative);
    }

    #[test]
    fn rejects_non_images_and_directories() {
        let root = tempfile::tempdir().unwrap();
        let source = tempfile::tempdir().unwrap();
        for dir in [root.path(), source.path()] {
            let path = dir.join("file.txt");
            fs::write(&path, b"text").unwrap();
            assert!(import_image(root.path(), &path).is_err());
        }
        let folder = source.path().join("folder.png");
        fs::create_dir(&folder).unwrap();
        assert!(import_image(root.path(), &folder).is_err());
    }

    #[test]
    fn cleanup_checks_live_values_configs_and_presets_before_deleting() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("themes");
        let theme = root.join("Theme");
        let preset = root.join("Preset");
        fs::create_dir_all(&theme).unwrap();
        fs::create_dir(&preset).unwrap();
        let [live, user, system, saved, unused] = [0, 1, 2, 3, 4].map(|i| {
            let path = dir.path().join("photo.png");
            fs::write(&path, [i]).unwrap();
            import_image(&root, &path).unwrap()
        });
        fs::write(theme.join("config_USER.json"), format!(r#"["{user}"]"#)).unwrap();
        fs::write(theme.join("config_ROOT.json"), format!(r#"["{system}"]"#)).unwrap();
        fs::write(preset.join("theme.json"), format!(r#"["{saved}"]"#)).unwrap();
        let invalid = preset.join("config_USER.json");
        fs::create_dir(&invalid).unwrap();
        remove_unused_images(&root, std::iter::once(live.as_str()));
        assert!(root.join(&unused).exists());
        fs::remove_dir(invalid).unwrap();
        remove_unused_images(&root, std::iter::once(live.as_str()));
        for name in [live, user, system, saved] {
            assert!(root.join(name).exists());
        }
        assert!(!root.join(unused).exists());
    }
}
