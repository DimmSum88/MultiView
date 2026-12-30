//! Shared, platform-independent foundations for MultiView.
//! Native platform shells own decoding and presentation. This crate coordinates
//! media identity, layout, playback state, and resource policy.

pub mod layout;
pub mod media;
pub mod playback;

#[cfg(test)]
mod tests;
