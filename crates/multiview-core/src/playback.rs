/// Playback policy for a multi-panel workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlaybackMode {
    /// Each panel is controlled independently.
    #[default]
    Independent,
    /// Panels seek to a common timeline position.
    PositionSynchronized,
    /// Panels receive a coordinated start command.
    StartSynchronized,
}

/// Descriptive playback state; native adapters perform actual playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlaybackStatus {
    #[default]
    Paused,
    Playing,
}
