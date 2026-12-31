# NB SelfCare

<p align="center">
  <img src="docs/assets/branding/NB_SelfCare.svg" alt="NB SelfCare" width="112" height="112">
</p>

<p align="center">
  <strong>Your health, your week and your habits in one place. On your own devices, and nowhere else.</strong>
</p>

<p align="center">
  <img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-blue.svg">
  <img alt="Version 1.1" src="https://img.shields.io/badge/version-1.1-informational.svg">
  <img alt="Platforms: Linux, Windows, macOS" src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey.svg">
  <img alt="Built with Rust and Tauri 2" src="https://img.shields.io/badge/Rust%20%2B%20Tauri%202-runtime-orange.svg">
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte%205-interface-ff3e00.svg">
  <img alt="Zero telemetry" src="https://img.shields.io/badge/telemetry-none-success.svg">
</p>

<p align="center">
  <strong>English</strong> · <a href="README.es.md">Español</a>
</p>

---

## TL;DR

NB SelfCare is a free, open-source desktop app for everyday self-care: food, body measurements, habits, treatments,
fasting and guided breaks. Your phone captures the day with NB SelfCare Mobile; the desktop gathers both devices over
your local network and gives you room to look back: your week against the last, trends over months, patterns between
habits and a history you can correct. It works **fully offline**, needs **no account**, and sends **nothing**
anywhere unless you switch on a specific service. It is part of the NB Digital suite.

## Features

| Area | What you get |
|---|---|
| **Today** | Daily readiness ring with inline sleep/pulse/activity factors, energy ring with macro bars, quick actions, live timeline and Ctrl + K quick entry |
| **Nutrition** | Four integrated tabs: daily food diary, offline nutrients & minerals (with natural-language parser and consent-based barcode lookup), Kitchen recipe catalogue (step-by-step cooking mode with timers + "What you have at home") and Plan & groceries (7-column planner + priced shopping list) |
| **Body** | Weight, interactive goal-vs-trend chart, smart-scale composition readings, tape measurements, activity blocks, weekly workout Studio with push/pull anatomical map, and fasting timer/phases |
| **Experiences** | Guided movement with an animated figure for your workouts and breaks, a calm room with breathing and synthesised sound, Your year, and Free, guilt-free quit counters |
| **Care** | Daily care (treatments and doses never rewarded, habits, guided breaks, 20-20-20 eye rest, vital signs, digestion Bristol scale and quit counters) and Health folder (lab results with orientative bars, questions and consultation sheet PDF) |
| **Insights** | Patterns & simulators (plain-language findings, caffeine curve, "what if" estimator and life summary PDF), Trends & history (week-over-week comparison, 180-day trends, history and journal), and Body & food guide |
| **Profile** | Identity banner with custom photo, editable targets, health settings, manual macros, optional cycle, weekly reference plan and History importer (XML/CSV/JSON with preview and no duplicates) |
| **Devices** | Live sync with NB SelfCare Mobile over your local network: QR pairing, pinned certificate, review of simultaneous edits and a firewall check in Settings > Permissions |
| **NB Digital suite** | With NB Hub: dashboard with the day's goals and streak, Spotlight search, Life Agenda and encrypted `.nbbackup` copies with the Sovereign Key. Optional bridges, off by default, with NB Capital, NB Sound and NB Books (including the “Read” habit fed by your reading today) |
| **Interface** | Spanish, English and Portuguese, switched instantly; the 100 suite themes including Paper Mode, three design languages (Tonal, Soft and Crisp), five typefaces and interface scaling |

NB SelfCare is not a medical device. Health formulas and ranges are estimates for self-care, not diagnoses or prescriptions.

## Privacy guarantees

Enforced by code and by automated checks, not by promises. The full statement is in [PRIVACY.md](PRIVACY.md).

* **Zero telemetry.** No analytics, no crash reporting, no usage tracking. Logs stay on your disk and never contain
  names, paths, journal text or treatments.
* **One network gate.** Every outgoing connection passes through a single module with a global switch and per-service
  consent; any network client outside it fails the build checks.
* **Your devices only.** The phone link stays on your local network, encrypted with a pinned certificate. There is no
  cloud and no account.
* **Your secrets in your keyring.** The link identity and paired phones live in the operating system's keyring.

## Architecture at a glance

```mermaid
flowchart LR
  UI["Interface<br/>SvelteKit 2 + Svelte 5<br/>Material 3"] -- "typed bridge<br/>(generated types)" --> RT["Runtime<br/>Rust + Tauri 2"]
  RT --> DB[("SQLite (WAL)<br/>schema shared with mobile")]
  RT --> SYNC["Phone link<br/>local network, TLS"]
  RT --> NET{{"net.rs<br/>single network gate"}}
  NET -. "only with consent" .-> WEB(("Internet"))
```

More detail in [docs/architecture](docs/architecture/README.md) (Spanish).

## Screenshots and video

[![A tour of NB SelfCare](docs/assets/screenshots/demo-poster.webp)](docs/assets/video/nb-selfcare-demo.mp4)

*A short tour recorded from the real application ([MP4](docs/assets/video/nb-selfcare-demo.mp4)).*

| Today | Food | Body |
|---|---|---|
| ![Today: readiness, energy, the phone and the week](docs/assets/screenshots/today.webp) | ![Food: totals, records and nutrients](docs/assets/screenshots/food.webp) | ![Body: weight, trend and activity](docs/assets/screenshots/body.webp) |

| Care | Fasting | Kitchen |
|---|---|---|
| ![Care: breaks, treatments and habits](docs/assets/screenshots/care.webp) | ![Fasting: duration and history](docs/assets/screenshots/fasting.webp) | ![Kitchen: recipes by time of day and protein](docs/assets/screenshots/kitchen.webp) |

| Week and groceries | Workouts | Why do I feel this way? |
|---|---|---|
| ![Weekly meal plan and shopping list](docs/assets/screenshots/week.webp) | ![Weekly routine builder with body balance](docs/assets/screenshots/routines.webp) | ![Patterns, caffeine curve and estimator](docs/assets/screenshots/why.webp) |

| Health folder | Learn | Profile |
|---|---|---|
| ![Lab results and questions for the next appointment](docs/assets/screenshots/medical-folder.webp) | ![Posture and starter exercises](docs/assets/screenshots/learn.webp) | ![Profile: photo, name, week and trends](docs/assets/screenshots/profile.webp) |

| Guided movement | Calm room | Your year |
|---|---|---|
| ![A figure shows each exercise of the workout](docs/assets/screenshots/session.webp) | ![Calm room: breathing over a drawn landscape](docs/assets/screenshots/calm.webp) | ![Your year: every day with something for yourself](docs/assets/screenshots/year.webp) |

| Free | Movement | Settings |
|---|---|---|
| ![Free: a quit counter with its milestones](docs/assets/screenshots/free.webp) | ![Movement: workouts and short breaks](docs/assets/screenshots/movement.webp) | ![Settings: appearance, language and themes](docs/assets/screenshots/settings.webp) |

The names and records in these images were generated for the demonstration; they belong to no one.

## Quick install

Download the package for your system from the [release page](https://github.com/nb-digital-hq/nb-selfcare/releases)
and verify it against `SHA256SUMS` and its Ed25519 signature `SHA256SUMS.sig`
([how](docs/developer/releases.md#verificar-una-descarga)).

| System | Package |
|---|---|
| Debian, Ubuntu and derivatives | `.deb` |
| Fedora, openSUSE and derivatives | `.rpm` |
| Arch and any other distribution | `.tar.gz` (uses the system WebKitGTK) |
| Portable, no installation | AppImage |
| Windows 10 and 11 | `-setup.exe` or `.msi` |
| macOS on Apple Silicon | `.dmg` |

Linux is the verified platform. Windows and macOS are published **untested on real hardware**. They carry no
Microsoft or Apple signature, so Windows shows a SmartScreen warning and macOS asks you to allow the app the first
time. Reports from those platforms are welcome.

To build from source:

```bash
pnpm install && pnpm build
pnpm tauri dev
```

Requirements and details: [developer setup](docs/developer/setup.md) (Spanish).

## Documentation

| If you want to... | Read |
|---|---|
| Use the application | [User guide](docs/user/README.md) |
| Understand how it is built | [Architecture](docs/architecture/README.md) |
| Know why it is built this way | [ADR](docs/adr/README.md) |
| Evaluate it for an institution | [Institution](docs/institution/README.md) |
| Contribute | [CONTRIBUTING.md](CONTRIBUTING.md) and [developer guide](docs/developer/README.md) |
| Work on it with an AI agent | [AGENTS.md](AGENTS.md) |

## Licence

NB SelfCare is released under the Apache License 2.0. See [LICENSE](LICENSE), [NOTICE](NOTICE) and
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). "NB", "NB Digital" and "NB SelfCare" are trademarks of NB Digital
([TRADEMARKS.md](TRADEMARKS.md)).
