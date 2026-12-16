#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source env.sh
bash stage.sh
cp README.md NOTICES.md dist/app/
python3 - <<'PY'
from pathlib import Path
import zipfile
app=Path('dist/app')
assert {p.name for p in app.glob('*.exe')}=={'SenaClips.exe','ffmpeg.exe','ffprobe.exe','whisper-cli.exe'}
with open('dist/uninstall.nsh','w') as f, zipfile.ZipFile('dist/SenaClips-Portable.zip','w',compression=zipfile.ZIP_DEFLATED,compresslevel=3) as z:
    for file in sorted(app.rglob('*')):
        if file.is_file():
            name=file.relative_to(app)
            print('Delete "$INSTDIR\\'+str(name).replace('/','\\')+'"',file=f)
            z.write(file,'SenaClips/'+str(name))
PY
/workspace/deps/usr/bin/makensis -V2 setup.nsi
sha256sum dist/SenaClips-Setup.exe dist/SenaClips-Portable.zip
