/// Stable identifier for a workspace panel.
pub type PanelId = u64;

/// A panel rectangle expressed in normalized workspace coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalizedRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Placement of one panel in the workspace.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanelPlacement {
    pub panel_id: PanelId,
    pub bounds: NormalizedRect,
}
