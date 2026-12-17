use std::ffi::{CString, CStr};
use std::path::{Component, Path, PathBuf};

pub(crate) type RarString = CString;
pub(crate) type RarStr = CStr;

pub(crate) fn construct<P: AsRef<std::path::Path>>(path: P) -> RarString {
    CString::new(path.as_ref().as_os_str().as_encoded_bytes()).unwrap()
}

pub(crate) fn process_file(
    handle: *const unrar_ng_sys::Handle,
    operation: i32,
    dest_path: Option<&RarStr>,
    dest_name: Option<&RarStr>,
) -> i32 {
    unsafe {
        unrar_ng_sys::RARProcessFile(
            handle,
            operation,
            dest_path.map(|path| path.as_ptr().cast()).unwrap_or(std::ptr::null()),
            dest_name.map(|file| file.as_ptr().cast()).unwrap_or(std::ptr::null()),
        )
    }
}

/// Returns None when a folder below base is a symlink.
pub(crate) fn preprocess_extract(
    base: Option<&Path>,
    filename: &Path,
) -> Option<(Option<RarString>, Option<RarString>)> {
    // drop root and .. parts like UnRAR does so the entry stays inside base
    let filename: PathBuf = filename
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .collect();
    // UnRAR resolves hard link targets against DestPath, so pass the base too
    let base = base.unwrap_or(".".as_ref());
    // UnRAR skips its symlink checks for a full DestName, so a symlinked folder would lead outside base
    let mut dir = base.to_path_buf();
    for part in filename.parent().into_iter().flat_map(Path::components) {
        dir.push(part);
        if dir.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
            return None;
        }
    }
    Some((Some(construct(base)), Some(construct(base.join(filename)))))
}

pub(crate) fn extract_all(
    handle: *const unrar_ng_sys::Handle,
    dest_path: &RarStr,
) -> i32 {
    unsafe {
        unrar_ng_sys::RARExtractAll(
            handle,
            dest_path.as_ptr().cast(),
        )
    }
}
