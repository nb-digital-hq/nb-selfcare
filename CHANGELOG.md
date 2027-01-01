# Changelog

All notable changes to NB SelfCare are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.1.1] - 2027-01-01

### Security

- Updated `zbus`, used to talk to the Linux desktop (RUSTSEC-2026-0752).

## [1.1.0] - 2026-12-31

### Added

- **Experiences**, a new group in the sidebar:
  - **Guided movement:** your own workouts, four ready-made ones and short breaks, step by step with an animated figure
    that shows each exercise, counted rests and an optional workout entry at the end. In Paper Mode the figure keeps
    still in the pose that defines the exercise.
  - **Calm room:** guided breathing over drawn landscapes that change with the hour, with soft sound made by the
    application itself (no recordings, nothing downloaded).
  - **Your year:** what you did over twelve months, told without comparing or scolding, and savable as an image.
  - **Free:** its own page for quit counters, with an editor, milestones and a wave to ride out a craving.
- **Say what you ate:** “two eggs and a coffee with milk” becomes foods with their amounts, in Spanish, English and
  Portuguese. It is a fixed vocabulary, not a language model, and gives the same result on the phone.
- **Shopping and workouts on the phone:** NB SelfCare Mobile shows this week's and next week's shopping list and your
  workouts. Items ticked at the store come back ticked here.
- The weekly planner fills the gaps towards your calories and protein from recipes you can filter, and the shopping
  list groups items by aisle and counts units where that is how they are sold.
- NB Hub 1.1 integration through the removable `nb-suite` modules (suite integration contract 1.1): the NB Hub
  dashboard shows today's goals (calories, protein, water, sleep), the day ring, habits, streak and backup status;
  NB Spotlight finds foods, recipes and exercises; the Life Agenda receives preventive check-ups and the current fast.
  The dashboard can open NB SelfCare on a given section. No treatments, symptoms, journal or body data are published.
- Encrypted automatic `.nbbackup` copies with the NB SelfCare backup key that NB Hub hands over automatically once
  linked (or, as a fallback, pasted or derived from the Sovereign Key phrase, which is never stored), in a folder of your choice, on the same schedule as the automatic backup and
  keeping the five most recent. NB Hub opens them with the Sovereign Key.
- NB SelfCare announces its presence to the suite so NB Hub and the other apps can detect it; search results and
  dashboard orders use `nb-selfcare://<view>/<id>` links.
- Optional features with other suite apps, each off by default, only available while the other app is installed
  (NB Capital through its presence file) and switched off on their own if it disappears: NB Capital savings goals
  (title, progress and deadline, never amounts), NB Sound listening minutes as an optional relaxation habit (ten
  minutes a day),
  NB Capital prices in the shopping list (read-only price bridge, manual prices take priority, per-kilo prices in a
  single currency), the weekly shopping cost for the NB Capital food budget, routines, breathing and breaks for NB
  Sound music suggestions, health topics for NB Books reading suggestions and medication doses in the NB Hub agenda
  without name or dose.
- Settings → NB Hub lists the contract version and the NB Hub modules included in this copy.
- “Read” habit fed by NB Books (optional bridge, off by default and available only with NB Books on this
  computer): Health › Habits shows it marked when today's reading reaches the goal set in NB Books (10 minutes
  without one), with the minutes in its tooltip; Today counts it with the other habits, and Settings › Suite
  shows today's reading next to the bridge. A file from another day counts as no reading.

### Changed

- **Health** is now called **Care**, as on the phone. Profile, Workouts, the learning guide and the welcome screens
  were redrawn, and the first start uses the language of the system.
- The AppImage carries the eleven GStreamer plug-ins the calm room needs, so it sounds without installing anything;
  the `.deb` and `.rpm` packages declare them as dependencies.
- The macOS local network permission text names NB SelfCare in Spanish, English and Portuguese.
- One version of the local NB Hub contract: `nb-protocol` and `nb-capability` now come from the same suite export as
  `nb-suite` (1.1, `src-tauri/vendor/nb-suite`). The separate 1.0 copy (`vendor/nb-shared`) is gone, so the binary
  no longer links both versions and the shared backup schedule talks to NB Hub with the same protocol as the rest.
- The suite export is versioned in the repository (`.gitignore` used to leave it out, so a clean clone did not build),
  and its internal dependencies carry an exact version, so `cargo deny` no longer reports wildcards.
- Four RUSTSEC exceptions the advisory database no longer reports were removed from `deny.toml`.

### Fixed

- The estimated length of a workout matches the guided session, on both devices.
- Ticking several shopping items quickly no longer drops any of them.
- A quit counter started on an earlier date shows the right day at once, and creating one turns on its section in Care.
- Today's records and the history show local time for entries that arrive in another time zone.
- Every destination in the sidebar stays in view in a short window or with a larger interface.
- The welcome screen shows the whole label of every field.
- Interface polish found in a full review of every view:
  - the number inside a ring (energy, fasting) shrinks to fit instead of touching the stroke;
  - the “⋯” menu stays next to its food, question or record instead of dropping to its own line;
  - the selected Kitchen filter is highlighted (it looked like the unselected ones in dark themes);
  - weight chart axis, milestones and health records show readable dates (“25 Sep 2026”), not `2026-09-25`;
  - long treatment names in Today's doses no longer break letter by letter;
  - the What-if simulator selectors show their full label and value;
  - “Your week” keeps the space before “· to review”;
  - percentages follow each language (“25%” in English and Portuguese, “25 %” in Spanish);
  - Settings › Desktop alerts and Privacy & network have a section title like the others, with aligned
    weekdays and time fields the same height as the selectors.
- If the data folder or the database cannot be opened, NB SelfCare shows a dialog with the error code (in the
  session's language) and exits, instead of closing without a word.
- The switches for features with other suite apps could not be turned on: saving them was refused with
  `PATH_NOT_ALLOWED` because the preferences allowlist did not include them. They are accepted now, only as on or
  off.
- Settings › NB Hub lists those switches as rows again (text on the left, switch on the right, the “requires” note
  under its own row); a global `label` rule had stacked each one in a centred column.
- Nothing typed is lost any more:
  - the drawers in Health stay open while the phone syncs or the window regains focus; only their own save closes them;
  - Profile keeps the fields being edited when the data is read again, and “Set manual targets” starts from the
    targets in force instead of fixed numbers that replaced them on saving;
  - saving a night's rest again keeps its wake-up time, and minutes coming from the phone no longer block the form
    (nor do a weekly pace of -0.25 kg or a water goal of 2450 ml in Profile);
  - leaving a workout with unsaved changes asks first, and sending or exporting it includes them;
  - kitchen timers keep running when another recipe or section is opened, finish on time with the window hidden and
    say which recipe they belong to;
  - a long dose written on the phone is no longer cut to 40 characters when edited here.
- Dates and times: correcting the start of a fast longer than a day asks for the day too (it used to lose 24 hours);
  fasts, caffeine and quit counters measure real time across daylight saving changes; a birth date on a day without
  midnight no longer moves to the day before; the age changes on the birthday itself; and the food diary, Today's
  records and the history move on to the new day when the application stays open overnight.
- Figures: “25.000” per kilo is read as twenty-five thousand in the shopping list (it was saved as 25), prices up to
  one million are accepted and an unreadable one says so; the 30-day weight change no longer compares with a weigh-in
  from months ago; the weight goal is marked as reached when the trend goes past it; the luteal-phase allowance
  belongs to the day being viewed.
- Vital signs: oxygen between 92 and 94 % is described as below the reference (it said “elevated”), and a high
  systolic reading is not described as low because of its diastolic value.
- The well-being questionnaire starts unanswered, as on the phone, and is saved only when the five questions have an
  answer.
- Quick entry asks before saving a weight far from the trend, like Today and Body, suggests the same meal for each
  hour as the rest of the application and clears the amount when switching between water and weight.
- All fourteen quit counters of the phone have their name here (ten appeared as “Free, at your own pace”) and can be
  started from the computer, “Check
  milestone” says whether there is one, check-ups read as a sentence with their next date, paused treatments say
  “paused”, and symptoms typed in one's own words on the phone show those words.

### Security

- Updated `zbus`, `zvariant` and `curve25519-dalek`, which had published vulnerabilities.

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
