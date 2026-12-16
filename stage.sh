#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source env.sh
cargo build --locked --release --target x86_64-pc-windows-gnu
mkdir -p dist/app/tessdata
cp target/x86_64-pc-windows-gnu/release/senaclips.exe dist/app/SenaClips.exe
cd dist/app
d=/workspace/deps
get(){
 if [[ ! -f "$d/$1" ]]; then curl -fsSL "$3" -o "$d/$1"; fi
 echo "$2  $d/$1" | sha256sum -c
}
get ffmpeg-9.1-essentials_build.zip b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip
get tess.zip 202d82fc7c7d8384df7da57206d5e1f456ccdabd648c46e67cdfaa3a911d4795 https://api.nuget.org/v3-flatcontainer/tesseract/5.2.0/tesseract.5.2.0.nupkg
get eng.traineddata 7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2 https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/main/eng.traineddata
get vc.zip 89f70d1a37bb64164cdb09d02dd82d6b1400e1310be2995b4ed5a9f23efe2222 https://files.pythonhosted.org/packages/98/33/be9ef68901200813fc174a06758b4ae48ca4eb58fa783280dd879d5fd048/msvc_runtime-14.51.36231-cp312-cp312-win_amd64.whl
unzip -jo "$d/ffmpeg-9.1-essentials_build.zip" '*/bin/ffmpeg.exe' '*/bin/ffprobe.exe' '*/LICENSE' '*/README.txt'
unzip -jo "$d/tess.zip" 'x64/*.dll'
unzip -jo "$d/vc.zip" '*/Scripts/vcruntime140.dll' '*/Scripts/vcruntime140_1.dll' '*/Scripts/msvcp140.dll'
cp "$d/eng.traineddata" tessdata/
cp /usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf font.ttf
cp /usr/share/doc/fonts-dejavu-core/copyright FONT-LICENSE.txt
cp /usr/share/common-licenses/Apache-2.0 APACHE.txt
get whisper.zip ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip
get ggml-tiny.bin be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21 https://raw.githubusercontent.com/Macoron/whisper.unity/HEAD/Assets/StreamingAssets/Whisper/ggml-tiny.bin
unzip -jo "$d/whisper.zip" 'Release/whisper-cli.exe' 'Release/whisper.dll' 'Release/ggml*.dll'
unzip -jo "$d/vc.zip" '*/Scripts/vcomp140.dll'
cp "$d/ggml-tiny.bin" .
cp ../../licenses/* .
