# Changelog

All notable changes to DenseKick will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial release: DenseKick VST3/CLAP/Standalone kick synthesizer
- Dense-Armor safety primitives: HealthMonitor, SafetyGuard (DC block, soft clip, anomaly detection)
- 8 factory presets: 808, 909, Acoustic, Hard, Soft, Long, Clicky, Sub
- MIDI note-on triggering with pitch tracking and velocity sensitivity
- Real-time parameter automation support
- Vizia-based GUI with safety monitor display
- GitHub Actions CI for Linux/Windows/macOS
- Dependabot for automated dependency updates

### Changed
- Fixed Ubuntu 24.04 build: libwebkit2gtk-4.1-dev
- Added lint job (clippy + fmt) to CI

## [0.1.0] - 2024-XX-XX
- Initial release