//! Dialog file native, dibuka dari Rust sehingga frontend tidak pernah mengirim path file.

use std::path::{Path, PathBuf};

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::error::AppError;

pub struct FileDialog<'a> {
    pub title: &'static str,
    pub filter_name: &'static str,
    pub extension: &'static str,
    pub default_name: Option<String>,
    pub directory: Option<&'a Path>,
}

/// Dialog "Simpan sebagai". `None` bila dibatalkan. Ekstensi ditambahkan bila tidak diketik.
pub async fn save_path(app: &AppHandle, d: FileDialog<'_>) -> Result<Option<PathBuf>, AppError> {
    let ext = d.extension;
    let picked = run(app, d, |b| b.blocking_save_file()).await?;
    Ok(picked.map(|p| with_extension(p, ext)))
}

/// Dialog "Buka file". `None` bila dibatalkan.
pub async fn open_path(app: &AppHandle, d: FileDialog<'_>) -> Result<Option<PathBuf>, AppError> {
    run(app, d, |b| b.blocking_pick_file()).await
}

async fn run(
    app: &AppHandle,
    d: FileDialog<'_>,
    show: fn(tauri_plugin_dialog::FileDialogBuilder<tauri::Wry>) -> Option<FilePath>,
) -> Result<Option<PathBuf>, AppError> {
    let mut builder = app
        .dialog()
        .file()
        .set_title(d.title)
        .add_filter(d.filter_name, &[d.extension]);
    if let Some(name) = d.default_name {
        builder = builder.set_file_name(name);
    }
    if let Some(dir) = d.directory {
        builder = builder.set_directory(dir);
    }
    // blocking_* menunggu dialog di thread utama; jangan dipanggil dari thread itu.
    let picked = tauri::async_runtime::spawn_blocking(move || show(builder))
        .await
        .map_err(|e| AppError::Export(format!("Dialog file gagal: {e}")))?;
    picked
        .map(|p| {
            p.into_path()
                .map_err(|e| AppError::Validation(format!("Lokasi file tidak valid: {e}")))
        })
        .transpose()
}

/// Sebagian dialog tidak menambahkan ekstensi otomatis.
fn with_extension(path: PathBuf, ext: &str) -> PathBuf {
    let has = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext));
    if has {
        path
    } else {
        let mut s = path.into_os_string();
        s.push(format!(".{ext}"));
        PathBuf::from(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_missing_extension_only() {
        assert_eq!(
            with_extension("/tmp/laporan".into(), "pdf"),
            PathBuf::from("/tmp/laporan.pdf")
        );
        assert_eq!(
            with_extension("/tmp/laporan.PDF".into(), "pdf"),
            PathBuf::from("/tmp/laporan.PDF")
        );
        assert_eq!(
            with_extension("/tmp/laporan.v2".into(), "xlsx"),
            PathBuf::from("/tmp/laporan.v2.xlsx")
        );
    }
}
