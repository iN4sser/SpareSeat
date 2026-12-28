# Third-party work

SpareSeat is MIT licensed. It stands on the work below.

## Inside the app

| Work | Used for | License |
| --- | --- | --- |
| [whisper.cpp](https://github.com/ggml-org/whisper.cpp) through [whisper-rs](https://codeberg.org/tazz4843/whisper-rs) | Speech to text | MIT, Unlicense |
| [Tauri](https://tauri.app) | Desktop window, installers and updates | MIT or Apache-2.0 |
| [Leptos](https://leptos.dev) | Interface | MIT |
| [Symphonia](https://github.com/pdeljanov/Symphonia) | Reading sound from recordings | MPL-2.0 |
| [Mediabunny](https://mediabunny.dev) 1.66.8, unchanged in `crates/engine/src/page/mediabunny.js` | Making videos smaller | MPL-2.0 |
| [IBM Plex Sans Arabic](https://github.com/IBM/plex) | Font, with its license in `ui/fonts/OFL.txt` | OFL-1.1 |

Every other Rust library is listed with its exact version in `Cargo.lock`.

[Vexa](https://github.com/Vexa-ai/vexa) (Apache-2.0) was a helpful reference for how the meeting pages are built. No code was copied from it.

## Downloaded only when you ask

The Whisper speech models by OpenAI (MIT) come from [Hugging Face](https://huggingface.co/ggerganov/whisper.cpp), in the form made for whisper.cpp. Each file is checked after the download.

## Used on your computer

Chrome, Edge, Brave or Chromium opens the meetings. SpareSeat does not include or change them.

`crates/engine/tests/pages/speech.wav` is a short part of a 1961 speech by John F. Kennedy, in the public domain, from the samples of whisper.cpp.

Teams, Google Meet and Zoom are trademarks of their owners. SpareSeat is not connected with them.
