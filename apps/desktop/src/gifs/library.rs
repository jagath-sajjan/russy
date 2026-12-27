//! User-selected bookmarks. The originals are never copied, moved or removed.
//! Keep paths in the local OS profile, separate from Matrix and appearance.
use super::*;
use directories::ProjectDirs;
use std::{
    io::{ErrorKind, Write},
    path::Path,
};
use tokio::{fs, io::AsyncReadExt};

const MAX: usize = 128;
const MAX_INDEX: u64 = 512 * 1024;
const FULL: &str = "My GIFs holds up to 128 files. Remove a shortcut to add another.";
const READ: &str = "Could not open your local GIF list.";
const WRITE: &str = "Could not save your local GIF list.";

pub fn index() -> Outcome<PathBuf> {
    Ok(ProjectDirs::from("org", "Russy", "Russy")
        .ok_or(READ)?
        .data_local_dir()
        .join("gif-bookmarks.json"))
}

fn permitted(path: &Path) -> bool {
    path.is_absolute()
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("gif"))
}

pub async fn load(index: &Path) -> Outcome<Vec<PathBuf>> {
    let file = match fs::File::open(index).await {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        _ => return Err(READ),
    };
    let mut bytes = vec![];
    file.take(MAX_INDEX + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| READ)?;
    if bytes.len() as u64 > MAX_INDEX {
        return Err(READ);
    }
    let files: Vec<PathBuf> = serde_json::from_slice(&bytes).map_err(|_| READ)?;
    if files.len() > MAX || !files.iter().all(|p| permitted(p)) {
        return Err(READ);
    }
    Ok(files)
}

async fn save(index: &Path, list: Vec<PathBuf>) -> Outcome<Vec<PathBuf>> {
    let data = serde_json::to_vec(&list).map_err(|_| WRITE)?;
    if data.len() as u64 > MAX_INDEX {
        return Err(FULL);
    }
    let parent = index.parent().ok_or(WRITE)?;
    fs::create_dir_all(parent).await.map_err(|_| WRITE)?;
    let index = index.to_owned();
    tokio::task::spawn_blocking(move || {
        let mut temp =
            tempfile::NamedTempFile::new_in(index.parent().ok_or(WRITE)?).map_err(|_| WRITE)?;
        temp.write_all(&data).map_err(|_| WRITE)?;
        temp.persist(&index).map_err(|_| WRITE)?;
        Ok(list)
    })
    .await
    .map_err(|_| WRITE)?
}

pub async fn remove(index: &Path, path: &Path) -> Outcome<Vec<PathBuf>> {
    let mut items = load(index).await?;
    items.retain(|entry| entry != path);
    save(index, items).await
}

pub async fn choose() -> Outcome<Vec<PathBuf>> {
    let index = index()?;
    let Some(files) = rfd::AsyncFileDialog::new()
        .set_title("Add shortcuts to My GIFs")
        .add_filter("GIF images", &["gif"])
        .pick_files()
        .await
    else {
        return load(&index).await;
    };
    let paths = files
        .into_iter()
        .map(|file| file.path().to_owned())
        .collect();
    add(&index, paths).await
}

async fn add(index: &Path, paths: Vec<PathBuf>) -> Outcome<Vec<PathBuf>> {
    let mut items = load(index).await?;
    if paths.len() > MAX {
        return Err(FULL);
    }
    for path in paths.into_iter().rev() {
        if !permitted(&path) || !regular(&path).await {
            return Err("Choose regular GIF files up to 20 MiB.");
        }
        let mut file = fs::File::open(&path)
            .await
            .map_err(|_| "File unavailable.")?;
        let mut signature = [0; 6];
        if file.read_exact(&mut signature).await.is_err() || !media::is_gif(&signature) {
            return Err("Choose a valid GIF image.");
        }
        items.retain(|entry| *entry != path);
        if items.len() >= MAX {
            return Err(FULL);
        }
        items.insert(0, path);
    }
    save(index, items).await
}

async fn regular(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .await
        .is_ok_and(|meta| meta.is_file() && meta.len() <= media::LIMIT)
}
pub async fn read(path: PathBuf) -> Outcome<Arc<Vec<u8>>> {
    if !permitted(&path) || !regular(&path).await {
        return Err("File unavailable. Add it again if it moved.");
    }
    let (_, data) = media::read(path).await?;
    if !media::is_gif(&data) {
        return Err("File is no longer a GIF.");
    }
    Ok(Arc::new(data))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn bookmarks_survive_restart_without_modifying_originals() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("index.json");
        let source = dir.path().join("wave.GIF");
        let bytes = include_bytes!("../../assets/gifs/hi.gif");
        fs::write(&source, bytes).await.unwrap();
        assert!(load(&db).await.unwrap().is_empty());
        add(&db, vec![source.clone(), source.clone()])
            .await
            .unwrap();
        assert_eq!(load(&db).await.unwrap(), vec![source.clone()]);
        assert_eq!(read(source.clone()).await.unwrap().as_slice(), bytes);
        assert!(remove(&db, &source).await.unwrap().is_empty());
        assert_eq!(fs::read(&source).await.unwrap(), bytes);
        fs::write(&source, b"not a GIF").await.unwrap();
        assert!(add(&db, vec![source]).await.is_err());
        assert!(load(&db).await.unwrap().is_empty());
    }
}
