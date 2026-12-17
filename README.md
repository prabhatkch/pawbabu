# Pawbabu

> A tiny, cute desktop pet that reminds you of your tasks. A Readime product.

## Features
- **6 Animated SVG Pets:** Momo the Cat, Babu the Pup, Hatti the Elephant, Poko the Panda, Chiku the Mouse, and Mriga the Deer.
- **Per-Task Buddy & Reminders:** Assign a pet to each task with one-time, daily, or weekly repeats.
- **Floating Pet Window:** Transparent, frameless, always-on-top, draggable desktop pet with speech-bubble actions (**Done**, **Snooze**, **Dismiss**).
- **System Tray / Menu Bar:** Open Pawbabu, toggle Do Not Disturb, toggle sound, or quit.
- **100% Local & Private:** All tasks and settings are stored locally in JSON (`pawbabu-data.json`).

## Local Development

1. Install **Rust** (`rustup`):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
2. Install JS dependencies and run:
   ```bash
   cd products/pawbabu
   npm install
   npm run tauri dev
   ```
3. Build production installers:
   ```bash
   npm run tauri build
   ```
