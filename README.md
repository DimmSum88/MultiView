# MultiView

A privacy-first, cross-platform image and video viewer for Windows, macOS, and iOS.

MultiView is designed for viewing multiple images, animated images, and videos simultaneously in a customizable split-view workspace, with independent and synchronized playback.

## Project goals

- Native applications for Windows, macOS, and iOS.
- Flexible multi-panel layouts with independent or synchronized playback.
- Broad image, animation, and video format support.
- Native platform media frameworks and rendering APIs.
- Optional hardware acceleration with reliable software fallbacks.
- Adaptive resource management to avoid excessive memory, GPU, and thermal load.
- Local-first operation: no account, cloud dependency, telemetry, analytics, or media uploads.
- Original media is opened read-only and is never modified.

## Platform direction

| Platform | Native UI | Media / graphics foundation |
|---|---|---|
| Windows | WinUI 3 | Media Foundation, Direct3D 12 |
| macOS | SwiftUI | AVFoundation, Image I/O, Metal |
| iOS | SwiftUI | AVFoundation, Image I/O, Metal |

A shared Rust core will coordinate layouts, playback state, sessions, and resource policy. Native platform frameworks remain responsible for media decoding and presentation wherever practical.

## Hardware acceleration

Acceleration is optional and capability-detected. Native platform acceleration is preferred where suitable. Optional NVIDIA integrations on supported Windows hardware may include NVDEC and, when relevant features exist, CUDA, NVENC, and NVIDIA Optical Flow. Software and native fallbacks remain available; NVIDIA hardware is never required.

## Privacy

MultiView follows a strict zero-logging policy. No telemetry, analytics, usage tracking, connection logs, diagnostic logs, crash logs, or background activity logs are planned. Media stays on the user's device.

## Development status

**Early project setup.** The repository is being established before implementation. No release executable is available yet.

## License

No license has been added. All rights are reserved by default unless and until a license is explicitly selected.
