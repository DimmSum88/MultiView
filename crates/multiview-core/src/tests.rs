use crate::layout::{NormalizedRect, PanelPlacement};
use crate::media::MediaKind;
use crate::playback::{PlaybackMode, PlaybackStatus};

#[test]
fn playback_defaults_to_independent_and_paused() {
    assert_eq!(PlaybackMode::default(), PlaybackMode::Independent);
    assert_eq!(PlaybackStatus::default(), PlaybackStatus::Paused);
}

#[test]
fn panel_placement_preserves_normalized_bounds() {
    let placement = PanelPlacement {
        panel_id: 7,
        bounds: NormalizedRect {
            x: 0.0,
            y: 0.0,
            width: 0.5,
            height: 1.0,
        },
    };
    assert_eq!(placement.panel_id, 7);
    assert_eq!(placement.bounds.width, 0.5);
}

#[test]
fn media_kinds_cover_still_animated_and_video() {
    assert_ne!(MediaKind::StillImage, MediaKind::AnimatedImage);
    assert_ne!(MediaKind::AnimatedImage, MediaKind::Video);
}
