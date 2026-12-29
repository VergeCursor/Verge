"""Collect upstream archives for the optional USB and audio helper, without executing downloads."""
import ast
import hashlib
import importlib.metadata as metadata
import json
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.request import urlopen

root = Path("target/helper-sources014")
root.mkdir(exist_ok=True, parents=True)
vendor = "https://github.com/PyAV-Org/pyav-ffmpeg"
tag = "8.1.1-2"
def fetch(url):
    with urlopen(url, timeout=100) as response:
        return response.read()

def save(entry):
    name, url, expected = entry
    try:
        dest = root / name
        data = dest.read_bytes() if dest.exists() else fetch(url)
        digest = hashlib.sha256(data).hexdigest()
        if expected and digest != expected:
            raise ValueError("source digest mismatch")
        dest.write_bytes(data)
        return f"{digest}  {name}  {url}"
    except Exception as e:
        print(name, e, flush=True)
        return None

def sources():
    for name in "certifi opack2 pmd-net-addr pmd-net-proto pmd-pytcp pygnuutils pyiosbackup pylzss pymobiledevice3 pytun-pmd3 remotezip2 av".split():
        version = metadata.version(name)
        if name == "av" and version != "17.1.0":
            raise ValueError("Update the FFmpeg recipe to match this PyAV build")
        data = json.loads(fetch(f"https://pypi.org/pypi/{name}/{version}/json"))
        src = next(x for x in data["urls"] if x["packagetype"] == "sdist")
        yield src["filename"], src["url"], src["digests"]["sha256"]
    yield f"pyav-ffmpeg-{tag}.tar.gz", f"{vendor}/archive/refs/tags/{tag}.tar.gz", None
    recipe = fetch(f"https://raw.githubusercontent.com/PyAV-Org/pyav-ffmpeg/{tag}/scripts/pkg.py")
    for node in ast.walk(ast.parse(recipe)):
        if not isinstance(node,ast.Call):
            continue
        fields = {kw.arg: kw.value.value for kw in node.keywords if isinstance(kw.value, ast.Constant)}
        if fields.get("name") in {"ffmpeg","x264","x265","lame","libvpl","opus","webp","dav1d","libsvtav1","vpx","libvmaf","amf-headers","nv-codec-headers"}:
            url = fields["source_url"].replace("http://", "https://")
            yield fields.get("source_filename",url.split("/")[-1]),url,fields["sha256"]

if __name__ == "__main__":
    with ThreadPoolExecutor(6) as pool:
        lines = list(pool.map(save, sources()))
    if None in lines:
        raise RuntimeError("Incomplete source set")
    (root/"SOURCES.txt").write_text("\n".join(sorted(lines))+"\n",encoding="utf8")
