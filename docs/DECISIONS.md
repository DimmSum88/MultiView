# Architecture decisions

## ADR-001: Native platform interfaces
Windows uses WinUI 3; macOS and iOS use SwiftUI. MultiView is not a browser application or web wrapper.

## ADR-002: Shared Rust coordination core
Rust contains platform-independent media identity, layout, playback coordination, session, and resource-policy logic. Native frameworks own decoding and presentation to avoid unnecessary frame copies.

## ADR-003: Native media frameworks first
Use Media Foundation on Windows and AVFoundation/Image I/O on Apple platforms where suitable. An optional compatibility adapter may be evaluated for formats unavailable through native APIs.

## ADR-004: Optional acceleration
Native hardware decode/render paths are preferred when available. NVIDIA NVDEC and other NVIDIA-specific capabilities remain optional, runtime-detected, and independently configurable. Software fallbacks are required.

## ADR-005: Privacy by default
No telemetry, analytics, usage tracking, connection logging, diagnostics, crash reporting, or background activity logs. Media is processed locally and source files are not modified.

## ADR-006: No license selected yet
No open-source license is included. Until a license is deliberately chosen, all rights are reserved by default.
