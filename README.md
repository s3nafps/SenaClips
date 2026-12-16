<div align="center">

<img src="icon.png" width="82" alt="SenaClips logo">

# SenaClips

**Turn a long gameplay recording into a shortlist of moments worth sharing.**

Windows 11 x64 · Native Rust desktop app · Offline editing

[**Download Setup**](https://github.com/s3nafps/SenaClips/releases/download/v0.1.0/SenaClips-Setup.exe) &nbsp; • &nbsp; [**Download Portable**](https://github.com/s3nafps/SenaClips/releases/download/v0.1.0/SenaClips-Portable.zip) &nbsp; • &nbsp; [Release notes](https://github.com/s3nafps/SenaClips/releases/tag/v0.1.0)

</div>

Drop in a recording, choose a game and let SenaClips rank the action. Review the suggested cuts, adjust the timing and export a vertical clip, a YouTube montage or both. Video, text recognition and speech transcription stay on your PC.

![SenaClips review workspace showing a scored moment, adjustable in and out points, and vertical and montage export options](docs/screenshots/review.png)

*The review screen with a synthetic test recording. The detected name contributes to the score. It doesn't establish who won a fight.*

## Choose a Windows download

| Version | Best for | How to start |
| --- | --- | --- |
| [Setup EXE](https://github.com/s3nafps/SenaClips/releases/download/v0.1.0/SenaClips-Setup.exe) · 158 MiB | Everyday use | Run the installer, then open **SenaClips** from the desktop or Start menu. |
| [Portable ZIP](https://github.com/s3nafps/SenaClips/releases/download/v0.1.0/SenaClips-Portable.zip) · 163 MiB | Trying the app without installing | Extract the entire ZIP into a writable folder and run **SenaClips.exe**. Keep the files together. |

Both editions include FFmpeg, FFprobe, English Tesseract OCR and the multilingual Whisper Tiny model. You need a working OpenGL graphics driver. NVIDIA encoding is optional. Both editions save session data under `%LOCALAPPDATA%\SenaClipsData`.

**This first build is unsigned.** Windows may show a publisher warning. Compare the SHA-256 of your download with [SHA256SUMS.txt](https://github.com/s3nafps/SenaClips/releases/download/v0.1.0/SHA256SUMS.txt). In PowerShell, run the following from your downloads folder.

```powershell
Get-FileHash .\SenaClips-Setup.exe -Algorithm SHA256
# For the portable edition
Get-FileHash .\SenaClips-Portable.zip -Algorithm SHA256
```

## Make your first highlight

1. **Set up your workspace.** Choose an export folder with room for video. Enter your player name and any aliases, separated by commas. Leave **Prefer NVIDIA NVENC** selected to try hardware encoding with automatic CPU fallback.
2. **Import finished recordings.** Drag in an MP4, MKV, MOV, AVI, WebM, M4V or TS file. For Steam Game Recording, export an MP4 first. Use **Use full clips** if you already have short highlights.
3. **Pick a format.** For TikTok, Shorts and Reels, choose 9:16. **Full HUD** preserves the edges over a blurred or black background. **Center crop** fills the frame but can cut off the feed. Select 16:9 for a montage or individual landscape clips.
4. **Generate and review.** Click **Generate Highlights**. Preview a suggestion in your default player, drag **In** and **Out** to trim it, and uncheck anything you want to skip. To add a missed moment, enter the time in seconds and click **+** beside the recording.
5. **Export selected videos.** The output folder contains H.264/AAC MP4s at 30 or 60 fps, JPEG covers and a draft post. Use **Save as** to keep a project. Keep the original recordings in place so the project can reopen them.

<details open>
<summary><strong>First launch and encoder check</strong></summary>

![First-run setup with CPU encoder test, game selection, player name, free space and output folder](docs/screenshots/setup.png)

*Both screenshots show the Windows build running under Wine. The test machine used CPU encoding.*

</details>

## How the ranking works

SenaClips samples motion and audio four times per second, looks for peaks against nearby activity and checks selected frames for HUD text. Counter-Strike 2 and Rainbow Six Siege use upper-right regions. PUBG uses a lower central region. Suggestions that overlap are filtered out.

A score of 90 means the moment ranked highly for its signals. It does **not** mean a 90% chance of a kill. Camera cuts, loud teammates and deaths can also trigger a suggestion. If a recording is quiet, lower the minimum score under **Detection & performance**. Rate results to adjust future scores and clip lengths in that project.

For captions, select a voice track under **Speech & audio track** and enable Whisper. You can burn captions into the video or keep SRT and ASS files. Check the transcript before posting, especially over game audio.

## Tested scope

The Windows build passed four integration tests under Wine, including synthetic detection, rendering and English transcription. Installation, shortcut launch and removal were also checked under Wine. Native Windows 11, physical NVIDIA hardware and real-match detection accuracy remain unverified. See the [test report and feature limits](PROGRESS.md).

## Build and contribute

The desktop UI uses Rust and egui. The media worker can be tested on Linux. Packaging scripts target Debian x64 with the checkout at `/workspace/SenaClips`. They download toolchains and media dependencies during the build.

```bash
cd /workspace/SenaClips
bash bootstrap.sh
source env.sh
cargo test --locked
bash package.sh
```

Find the installer and portable ZIP in `dist/`. For a useful detection report, include your game, recording resolution, HUD scale and the timestamps you expected SenaClips to find.

[User guide and troubleshooting](docs/guide.md) · [Third-party notices](NOTICES.md) · [Report an issue](https://github.com/s3nafps/SenaClips/issues)
