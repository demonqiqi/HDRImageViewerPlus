//! The preferences, photo library and single-instance marker share this location.
use std::path::{Path, PathBuf};

fn beside_executable(exe: &Path) -> PathBuf {
    exe.with_file_name("config").join("viewer.ini")
}

pub(crate) fn settings_path() -> Option<PathBuf> {
    // Preserve upstream's explicit directory override for isolated test runs.
    if let Some(dir) = std::env::var_os("HDR_VIEWER_SETTINGS_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir).join("viewer.ini"));
    }
    std::env::current_exe()
        .ok()
        .map(|exe| beside_executable(&exe))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_and_library_follow_the_executable() {
        let exe = Path::new(r"D:\图片工具\HDR Viewer\HDRImageViewerPlus.exe");
        let settings = beside_executable(exe);
        assert_eq!(
            settings,
            Path::new(r"D:\图片工具\HDR Viewer\config\viewer.ini")
        );
        assert_eq!(
            settings.with_file_name("library-v1"),
            Path::new(r"D:\图片工具\HDR Viewer\config\library-v1")
        );
    }
}
