<p align="center"><img src="docs/images/banner-en.png" alt="SpareSeat: send a guest to your meeting, get every word back"></p>

<p align="center">
  <a href="https://github.com/iN4sser/SpareSeat/releases/latest"><b>Download</b></a> ·
  <a href="docs/en.md">Tutorial</a> ·
  <a href="https://in4sser.github.io/SpareSeat/">Website</a> ·
  <a href="README.ar.md">العربية</a>
</p>

SpareSeat is a desktop app that joins your Microsoft Teams, Google Meet or Zoom meeting as its own guest, records it, and writes down what was said. Everything happens on your own computer. It needs no API key and no account, and it is free.

It is written in Rust, runs on Windows, macOS and Linux, and speaks English, Arabic, Portuguese, Spanish, French and German.

<p align="center"><img src="docs/images/en-live.webp" width="800" alt="SpareSeat recording a meeting while the words appear"></p>

## Get it

You also need Chrome, Edge, Brave or Chromium. The guest opens the meeting there, but you see it inside SpareSeat, without a browser window.

| System | File to download | First time you open it |
| --- | --- | --- |
| **Windows** 10 and 11 | `...x64-setup.exe` | If SmartScreen appears, choose *More info*, then *Run anyway* |
| **macOS** 12 or newer, Apple and Intel | `...universal.dmg` | Open it once, then go to *System Settings, Privacy & Security* and choose *Open Anyway* |
| **Linux**, Ubuntu 24.04 or newer | `...amd64.AppImage` or `...amd64.deb` | Allow the AppImage to run as a program |

All of them are on the [releases page](https://github.com/iN4sser/SpareSeat/releases/latest). The warnings appear because this free project has no paid publisher certificate.

## Start in two minutes

1. Open SpareSeat, download the speech model it suggests and name your guest. You do this once.
2. Paste the meeting link and press **Join and record**.
3. Let the guest in when it knocks. The words appear while people talk.
4. Press **Stop and leave**, or just end the meeting. The files are in *Documents/SpareSeat*.

The [tutorial](docs/en.md) shows each step with pictures: [العربية](docs/ar.md), [Português](docs/pt.md), [Español](docs/es.md), [Français](docs/fr.md), [Deutsch](docs/de.md).

## What it does

| | |
| --- | --- |
| **Joins for you** | Teams, Google Meet and Zoom, from a link or a whole invitation, now or at a time you choose |
| **Records** | Video and sound, sound only, or text only. 720p to 4K, MP4 or WebM |
| **Writes it down** | With a Whisper speech model on your computer, or from the meeting's own captions. 30 languages to choose from, or found out by itself. Can translate to English |
| **Knows who spoke** | Speaker names come from the person the meeting page marks as speaking, or from its captions |
| **Records your screen** | For a meeting you are in yourself, in any app, with your microphone if you like |
| **Opens old recordings** | MP4, MOV, M4A, MP3, WAV, FLAC, and transcripts from Teams or Zoom (VTT, SRT) |
| **Keeps it in order** | Search every meeting, correct words, rename a speaker everywhere, rename a meeting with its files, write the text again with a better model |
| **Shares it** | Hands the recording, the text or both to another app through the Windows or macOS share window. On Linux the folder opens with the files. Nothing is uploaded by SpareSeat |
| **Compresses the video** | Makes a much smaller copy on your computer, shows both sizes, and keeps the original unless you replace it |
| **Saves the text** | TXT, Markdown, SRT, VTT, HTML and JSON |

## Settings

| Page | What you can change |
| --- | --- |
| **Guest** | Name, profile picture, whether the picture is shown, joining with an account |
| **Joining and leaving** | Which browser, how long to wait in the lobby, when to leave if alone or silent, the longest recording, hearing the meeting on this computer |
| **Recording** | What to keep, picture size, pictures per second, file type, microphone |
| **Text** | On or off, computer or captions, speaker names, speech model, spoken language, translation, names and words to expect, processor cores |
| **Files** | Folder, file name from `{date}`, `{time}`, `{title}` and `{platform}`, a folder for each meeting, text formats, times beside the text, keeping the sound |
| **App** | Language, dark or light, notifications, updates, restore everything |

<p align="center"><img src="docs/images/en-meeting.webp" width="49%" alt="A finished meeting with its video and text"> <img src="docs/images/ar-home.webp" width="49%" alt="The same app in Arabic"></p>

## Which speech model

| Model | Download | Good for |
| --- | --- | --- |
| Tiny | 77 MB | A quick try |
| Basic | 147 MB | Clear English on an older computer |
| Small | 487 MB | Most languages |
| Fast large | 574 MB | The best choice for Arabic, on a newer computer |
| Medium | 1.5 GB | More accurate than Small, and slower |
| Large | 1.1 GB | The most accurate and the slowest |

SpareSeat marks the one that suits your computer. If the computer is slower than the talking, the recording is not affected and the text is finished after the meeting.

## What it cannot do

- **The host decides.** SpareSeat knocks like any guest. If nobody lets it in, it cannot record.
- **Some meetings refuse guests or helper apps.** This is common with Zoom, and with Google Meet when the organizer only allows signed-in people. SpareSeat tells you, and does not try to get around it. Join with an account from the settings, or join yourself and use **Record my screen**.
- **The pages of Teams, Meet and Zoom change.** If a button moves, SpareSeat asks for your help in the picture of the meeting, and recording starts by itself once you are in. Please [report it](https://github.com/iN4sser/SpareSeat/issues).
- **The computer has to stay awake** and SpareSeat open, also for a reserved seat.
- **Speech models make mistakes**, above all with several people talking at once. Check the text before you rely on it.

## Tell people that you record

Many countries require everyone to agree before a conversation is recorded, and your company may have its own rules. That is why the guest's name always ends in "recording" and its picture has a red light. This cannot be turned off. It does not replace asking.

Zoom, Google and Microsoft have terms for automated guests, and a host or company can forbid them. Use SpareSeat in meetings where you are allowed to.

## Updates

When a new version is published here, SpareSeat finds it as it opens, shows what changed, and updates itself with one click. It never does so during a recording. Every update is checked against a signing key first. The `.deb` package opens the download page instead. You can turn the check off in the settings.

## Privacy

Recordings, text and settings stay on your computer. SpareSeat goes online for three things: the meeting itself, the speech model (from Hugging Face, checked after the download), and looking for updates on GitHub. It collects nothing about you. If you sign in to an account, the browser keeps that sign-in in SpareSeat's own profile, apart from your normal one, and *Forget all accounts* removes it.

## Build it yourself

You need [Rust](https://rustup.rs), CMake, Clang, and the [system packages for Tauri](https://tauri.app/start/prerequisites/). On Ubuntu, `.github/linux-packages.sh` installs what is missing.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli --locked
cd app
cargo tauri dev      # try it
cargo tauri build --config tauri.trial.json    # make an installer
```

On Windows, set these two first in PowerShell, or the text will be written very slowly:

```powershell
$env:CMAKE_C_FLAGS_RELEASE = '/MD /O2 /Ob2 /DNDEBUG'
$env:CMAKE_CXX_FLAGS_RELEASE = '/MD /O2 /Ob2 /DNDEBUG'
```

| Folder | What is in it |
| --- | --- |
| `app` | The window, its commands and the updater (Tauri) |
| `ui` | The interface (Leptos, WebAssembly) |
| `crates/engine` | Joining, recording, speech to text, files |
| `crates/shared` | Settings and every text in the six languages |
| `docs` | The tutorials and the website |

`cargo test` runs the quick tests. This one sends the guest to practice meetings in a real browser:

```sh
SPARESEAT_HOME=/tmp/spareseat cargo test --release -p spareseat-engine --test meetings -- --ignored --nocapture --test-threads 1
```

To publish a version, change it in `Cargo.toml`, add a section to `CHANGELOG.md`, and run the *Release* workflow with the box ticked.

## Credits

SpareSeat relies on whisper.cpp, Tauri, Leptos and other open work listed in [THIRD_PARTY.md](THIRD_PARTY.md). It is not connected with Microsoft, Google or Zoom.

[MIT license](LICENSE) © 2026 Nasser Alrayes
