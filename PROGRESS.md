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
