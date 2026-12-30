use std::path::PathBuf;

/// Media categories supported by a workspace panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    StillImage,
    AnimatedImage,
    Video,
}

/// A local reference only; this type never copies or modifies the source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaSource {
    pub id: String,
    pub path: PathBuf,
    pub kind: MediaKind,
}
