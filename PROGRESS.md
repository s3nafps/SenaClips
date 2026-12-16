# SenaClips
Plan and status (update after each milestone)
1. Native Rust egui shell, versioned JSON, Rust media worker. FFmpeg handles streaming motion/audio and encoding. Avoid Python deployment and GPU model contention.
2. Rank peak windows, verify feed text with offline OCR, test synthetic events.
3. Render review proxies and approved social exports. Build project UI.
4. Package with NSIS, test media and installer contents. Remaining external tests require Windows and representative recordings.

Research via GitHub metadata: SocialFrag GPL3, local-shorts-ai license unconfirmed. No code copied. OpenCV Apache2, PySceneDetect BSD, Auto-Editor Unlicense cover analysis or cuts but add runtimes. Whisper.cpp and faster-whisper (MIT) need models for speech. ONNX Runtime (MIT) alone supplies no trained detector. No security audit performed.

Toolchain installed. Switched to Rust per request. Tesseract replaces unavailable OCR models. NVENC preferred with software fallback.
Analysis implemented: streaming 4 Hz motion and audio, adaptive ranking, English OCR on candidate regions, overlap suppression. Real footage calibration pending.
Rendering implemented: NVENC probe and retry, CPU, music, branding, fades, vertical and 16:9, preview, covers. Synthetic flow test added.
Native Windows UI built. Session autosave, clip thumbnails, setup probe, watch folder, trim, approval, and hardware polling implemented. Windows testing pending.
Whisper Tiny bundled. Windows-targeted speech test verified English SRT, ASS and burned captions with branding in Wine. Silent input gated, game sound false speech still possible.

Native shortcut icon and NSIS x64 install/uninstall, portable ZIP, pinned downloads, and cloud bootstrap supplied. Added manual timestamps and project-local feedback, hardware auto-decode with retry and timestamp benchmark. Baseline benchmark on one six-second synthetic recording found the 2.0 s target exactly. No conclusion on gameplay precision or recall is possible from this fixture. The benchmark does not sample peak RAM/VRAM.

Build issues encountered and resolved: added GNU support libraries to the LLVM cross-linker and generated an uninstaller file list before compiling setup. Replaced unavailable OCR model source with Tesseract. The offline speech model matches whisper.cpp's published SHA-1.

## Verification and outstanding work
| Capability | Evidence or limitation |
| --- | --- |
| Native Rust app | Release cross-build passed. Installed x64 executable launched via desktop shortcut in Wine 10. Reopened synthetic project with thumbnail, score and trim times. |
| Installer | Silent installation, both .lnk files and installed contents verified. Uninstall removed Windows shortcuts and app while retaining session. Wine left its Linux .desktop mirror. Portable ZIP integrity test passed. Unsigned. |
| Automated checks | 3/3 Linux and 4/4 Windows tests in Wine passed. Includes synthetic HUD name, timing, deduplication, silence without audio track, scoring, project roundtrip, bad media, pre-cancellation, music, six style previews, three layouts, dimensions, audio presence, montage duration, English speech sample, sidecars and branded preview. Fontconfig warnings during fixture generation did not prevent OCR. |
| NVENC | Bundled FFmpeg lists H.264 NVENC. No NVIDIA GPU on test host. CPU fallback verified. Native Windows, real GPU encoding, VRAM and game pause pending. |
| Detection | No real gameplay supplied. No reliable kill attribution, headshots, ace, clutch, rank or objective inference. OCR only checks shortlisted moments. No visual HUD calibrator. Other games share generic rules. |
| Editing | Fixed layouts and per-clip effects. No tracked crop, beat sync, intelligent replay, advanced motion effects, multiple thumbnail designs or in-app player. Music restarts per clip. |
| Speech | Whisper Tiny with silence gate. No reliable non-speech classifier, word highlighting or in-app subtitle editor. French, Arabic and Darja unvalidated. |
| Workflow | No raw Steam chunk reconstruction, automatic recovery of running jobs, generative descriptions, local LLM or extensive cache manager. Long sessions, Discord, varying HUD scales, storage stress, VFR and real A/V sync need field tests. |

Next validation needs native Windows 11 with NVIDIA drivers and labeled footage for CS2, Siege and PUBG. Compare benchmark timestamps and adjust HUD regions before claiming gameplay detection accuracy. Broader requested functionality remains unfinished.
