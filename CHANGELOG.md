# Changelog

All notable changes to NB SelfCare are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-11

First release of NB SelfCare.

### Added

- Five core workspaces grouped cleanly in the sidebar as Your day (Today, Nutrition, Body, Health) and Understand
  (Insights), plus Profile and Settings at the foot. Contextual search adapts to food, recipes or exercises from the
  top bar, alongside the Devices drawer and quick meal logging from any view.
- Today: 2-column command board with semantic daily readiness ring and inline factor breakdown, energy ring with macro
  bars, quick actions (including quick weigh-in, journal and rest), live timeline of today's records and header
  fasting pill.
- Nutrition: tabs for Diary, Nutrition (nutrients, suggested menu and remaining gaps), Kitchen (recipes by servings,
  filters and "What you have at home" side panel) and Plan & groceries (weekly 7-column planner with automatic gap
  filling and inline priced grocery list).
- Body: tabs for Weight & measurements (interactive chart against goal and trend, tape measure, false-gain detector and
  activity blocks), Routines (weekly Studio with side-by-side blocks, inline exercise catalog and interactive
  push/pull anatomical map) and Fasting (protocols, phases, safety checks, live timer and history).
- Health: tabs for Daily care (treatments and doses without rewards, habits, guided breaks, 20-20-20 eye rest,
  breathing, pelvic floor sessions, vital signs, digestion Bristol scale and quit counters) and Health folder (lab
  results with orientative range bars, questions and consultation sheet PDF).
- Insights: tabs for Patterns & simulators (plain-language findings, sleep-vs-caffeine patterns, caffeine decay curve
  and what-if estimator + life summary PDF), Trends & history (week-over-week comparison, 180-day charts, full filterable
  history and journal) and Body & food guide (anatomical posture map + starter exercises + nutrition basics).
- Profile: identity banner with custom photo, editable targets, health settings, manual macros, optional cycle, weekly
  reference plan and History importer (XML/CSV/JSON with preview and deduplication).
- Live sync with NB SelfCare Mobile over the local network: pairing by QR code or text, TLS with a pinned
  certificate, revocable credentials in the keyring, stable identities, changes captured in the same transaction and
  desktop review of simultaneous changes; when the phone keeps the desktop version, the review closes on both devices. Both devices share the same data schema. Settings > Permissions checks
  whether the system firewall lets the phone in and asks the system to allow it when it does not.
- Suite shell shared with NB Sound, NB Books and NB Hub: collapsible sidebar, 100 themes, Tonal, Soft and
  Crisp design languages, five typefaces, interface scale and Spanish, English and Portuguese with instant
  switching.
- Integration with NB Hub: signed distribution, managed installation and shared automatic backup frequency, without
  access to health records.
- NB Hub stays running in the background while NB SelfCare is open and is restarted if it stops, unless it was
  closed from its own menu. Without NB Hub installed, NB SelfCare works on its own.
- A single network gate with a master switch and consent per service; no telemetry.
- Backups to a single SQLite file compatible with the phone, with automatic backups and a copy before every restore
  and migration.
- Linux packages (`.deb`, `.rpm`, `.tar.gz` and AppImage), verified on real hardware. Packages **untested on real
  hardware** for Windows (`-setup.exe` and `.msi`) and macOS on Apple Silicon (`.dmg`); they carry no Microsoft or
  Apple signature, so Windows shows the SmartScreen warning and macOS asks you to authorize the app when you open it.
  All are signed for the updater and listed in a `SHA256SUMS` file signed with Ed25519.
