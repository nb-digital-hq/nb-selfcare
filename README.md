# NB SelfCare

<p align="center">
  <img src="docs/assets/branding/NB_SelfCare.svg" alt="NB SelfCare" width="112" height="112">
</p>

<p align="center">
  <strong>Your health, your week and your habits in one place. On your own devices, and nowhere else.</strong>
</p>

<p align="center">
  <img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-blue.svg">
  <img alt="Version 1.0" src="https://img.shields.io/badge/version-1.0-informational.svg">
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
| **Today** | Readiness, energy and goals, what was logged today on either device, the week at a glance and quick entry with Ctrl + K |
| **Food** | Offline catalogue, nutrients, suggested daily menu, weekly calorie bank, vitamins and processing level, meals typed in plain words, combinations, recipes by servings and barcode lookup with consent |
| **Body** | Weight, trend, the 13 body composition readings of a smart scale, tape measurements and activity blocks |
| **Care** | Treatments and doses (never rewarded), habits, guided breaks and 20-20-20 eye rest, vital signs, symptoms, check-ups and quit counters |
| **Fasting** | Protocols, safety checks, timer, phases, gentle guide to break the fast, weekly plan and history |
| **Kitchen** | Recipe catalogue with numbers per serving, "what's in the fridge" ranking and a large step-by-step cooking mode with parallel timers |
| **Week and groceries** | Weekly meal plan and an automatic shopping list with estimated cost, ready to take to the phone |
| **Workouts** | Weekly routines from a public-domain catalogue of more than 800 exercises, with a body map that flags imbalances |
| **Understand** | Plain-language cause and effect from your own records, caffeine curve, a simple simulator and a life summary PDF |
| **Health folder** | Lab results with guide ranges, questions for your appointment and a one-page PDF for the doctor |
| **Learn** | Posture tips by body area and no-hype food facts |
| **Import** | Standard health XML exports, activity CSV and generic JSON, with preview and no duplicates |
| **Profile** | Your week against the previous one, trends up to 180 days, descriptive patterns, a correctable history, goals, cycle tracking and a printable summary |
| **Devices** | Live sync with NB SelfCare Mobile over your local network: QR pairing, pinned certificate, review of simultaneous edits and a firewall check in Settings > Permissions |
| **Interface** | Spanish, English and Portuguese, switched instantly; the 100 suite themes including Paper Mode, three interface styles, five typefaces and interface scaling |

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

[![NB SelfCare in under a minute](docs/assets/screenshots/demo-poster.webp)](docs/assets/video/nb-selfcare-demo.mp4)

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

| Settings |  |  |
|---|---|---|
| ![Settings: appearance, language and themes](docs/assets/screenshots/settings.webp) |  |  |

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
