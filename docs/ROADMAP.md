# Development roadmap

## Phase 1 — Project foundation
- [x] Create GitHub repository.
- [x] Establish initial repository documentation and Rust workspace.
- [x] Add cross-platform Rust CI.
- [ ] Define shared media, layout, playback, and resource-management contracts.
- [ ] Establish native app project shells for Windows, macOS, and iOS.

## Phase 2 — First usable Windows build
- [ ] Native WinUI 3 application shell.
- [ ] Multi-panel workspace and layout presets.
- [ ] Open multiple local images and videos.
- [ ] Independent playback, mute-by-default audio, and transport controls.
- [ ] Produce and verify a working Windows executable.

## Phase 3 — Playback and media breadth
- [ ] Synchronized playback and timeline controls.
- [ ] A–B looping, repeat, and playback speed.
- [ ] Animated image support.
- [ ] Expand image/container/codec compatibility.
- [ ] Adaptive decoder and memory budgeting.

## Phase 4 — Apple platforms
- [ ] Native macOS SwiftUI application using AVFoundation and Metal.
- [ ] Native iOS SwiftUI application using AVFoundation and Metal.
- [ ] Photos and Files import on iOS.

## Phase 5 — Optimization and release readiness
- [ ] Optional hardware acceleration and software fallbacks.
- [ ] Session persistence.
- [ ] Security, privacy, and dependency audits.
- [ ] Performance and thermal qualification on real devices.
- [ ] Installer and uninstaller after core development is complete.

## Release principles
- No telemetry, analytics, tracking, or background diagnostic logging.
- Media remains local; source files are never modified.
- Hardware acceleration is optional and independently configurable.
- Avoid eager decoding and unbounded memory/VRAM use.
