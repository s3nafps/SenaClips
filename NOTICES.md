# Third-party components for this personal build
- FFmpeg and FFprobe 9.1 essentials from GyanD/codexffmpeg, GPLv3. See LICENSE and README.txt for licenses, build information and sources. https://github.com/GyanD/codexffmpeg/releases/tag/9.1 and https://ffmpeg.org/releases/
- Tesseract 5.2 and tessdata_fast English, Apache 2.0 (APACHE.txt). Native binaries from https://www.nuget.org/packages/Tesseract/5.2.0 including Leptonica 1.82, BSD-style license at http://www.leptonica.org/about-the-license.html
- whisper.cpp b5907 and ggml, MIT. Whisper Tiny weights from OpenAI (MIT), verified against the upstream ggml hash. See bundled licenses.
- DejaVu Sans Bold, see FONT-LICENSE.txt. VC runtime DLLs are Microsoft components from the msvc-runtime wheel, subject to Microsoft redistribution terms.
- Rust dependencies are pinned in Cargo.lock. egui and eframe are MIT or Apache 2.0. NSIS is zlib/libpng licensed with separately licensed components.
- This package is for personal use. Before redistributing, review every dependency license, supply corresponding GPL sources, and confirm Microsoft runtime redistribution rights.
