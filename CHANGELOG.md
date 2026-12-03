# Changelog

All notable changes to NB SelfCare are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-02

First release of NB SelfCare.

### Added

- Twelve views grouped in the sidebar as Your day (Today, Food, Body, Care, Fasting), Plan (Kitchen, Week and
  groceries, Workouts) and Understand (Why do I feel this way?, Health folder, Learn), plus Profile and Settings.
  The top bar carries food search, the Devices drawer and quick meal logging from any view.
- Today: readiness of the day, energy ring and goals, what was logged today on both devices, the week at a glance
  with the last 30 days, journal, rest and caffeine.
- Food: offline catalog, nutrients and minerals, a deterministic parser in Spanish, English and Portuguese,
  combinations, recipes by servings, water and barcodes with Open Food Facts under consent.
- Body: weight, trend, tape measure, false-gain detector, intermediate goals and activity blocks.
- Care: treatments and doses without rewards, habits, guided active breaks, 20-20-20 eye rest, breathing and pelvic
  floor sessions with a countdown ring and desktop reminders, vital signs, digestion, check-ups, and counters to
  quit habits.
- Fasting with protocols, phases, safety checks, timer and history.
- Kitchen: recipes with per-serving figures and protein bar, filters by time of day, time, protein, difficulty and
  budget, and "What's in the fridge", which tells you what you can cook today and what is missing.
- Week and groceries: a weekly meal plan that fills the gaps and a shopping list that adds up repeated ingredients
  and subtracts what you already have.
- Workouts: a weekly routine builder for home or gym with a body balance map that warns about neglected areas.
- Why do I feel this way?: plain-language patterns from your own records, a caffeine curve against bedtime, a
  "what if I change this?" estimator and a printable life summary.
- Health folder: lab results with their history and orientative ranges, questions for the next appointment and a
  printable consultation sheet.
- Learn: posture keys and starter exercises by body area, and the basics of what you eat.
- Profile: photo and editable name, your week against the previous one, trends of up to 180 days, correctable
  history from any source, adaptive goals, health settings, manual macros, optional cycle and weekly plan.
- Live sync with NB SelfCare Mobile over the local network: pairing by QR code or text, TLS with a pinned
  certificate, revocable credentials in the keyring, stable identities, changes captured in the same transaction and
  desktop review of simultaneous changes. Both devices share the same data schema. Settings > Permissions checks
  whether the system firewall lets the phone in and asks the system to allow it when it does not.
- Suite shell shared with NB Sound, NB Books and NB Hub: collapsible sidebar, 100 themes, Material, Cupertino and
  Fluent design languages, five typefaces, interface scale and Spanish, English and Portuguese with instant
  switching.
- Integration with NB Hub: signed distribution, managed installation and shared automatic backup frequency, without
  access to health records.
- A single network gate with a master switch and consent per service; no telemetry.
- Backups to a single SQLite file compatible with the phone, with automatic backups and a copy before every restore
  and migration.
- Linux packages (`.deb`, `.rpm`, `.tar.gz` and AppImage), verified on real hardware. Packages **untested on real
  hardware** for Windows (`-setup.exe` and `.msi`) and macOS on Apple Silicon (`.dmg`); they carry no Microsoft or
  Apple signature, so Windows shows the SmartScreen warning and macOS asks you to authorize the app when you open it.
  All are signed for the updater and listed in a `SHA256SUMS` file signed with Ed25519.
