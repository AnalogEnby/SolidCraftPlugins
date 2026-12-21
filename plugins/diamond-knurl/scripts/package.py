#!/usr/bin/env python3
import hashlib,json,pathlib,zipfile
root=pathlib.Path(__file__).resolve().parents[1]
m=json.loads((root/"plugin.json").read_text())
out=root/"dist"/f'{m["id"]}-{m["version"]}.zip'
with zipfile.ZipFile(out,"w",zipfile.ZIP_DEFLATED) as z:
    for name in ("plugin.json","plugin.wasm"):
        p=root/"dist"/"package"/name
        if not p.is_file(): raise SystemExit(f"Missing package file: {p}")
        z.write(p,name)
with zipfile.ZipFile(out) as z:
    assert z.testzip() is None
    assert sum(pathlib.PurePosixPath(n).name=="plugin.json" for n in z.namelist())==1
(out.with_suffix(out.suffix+".sha256")).write_text(hashlib.sha256(out.read_bytes()).hexdigest()+"  "+out.name+"\n")
print(out)
