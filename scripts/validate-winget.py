"""Validate the manifests on hosted runners without an installed winget.exe."""
import json
import os
from pathlib import Path
from urllib.request import urlopen

import jsonschema
import yaml

version = os.environ["RELEASE_TAG"].removeprefix("v")
folder = Path("target/winget") / version
schema_url = (
    "https://raw.githubusercontent.com/microsoft/winget-cli/"
    "e83fda9e19f52f1fc302935f7338bb6f0444d4d1/schemas/JSON/manifests/v1.28.0"
)
for kind, suffix in [("version", ""), ("installer", ".installer"), ("defaultLocale", ".locale.en-US")]:
    file = folder / f"Jisakai.VergeCursor{suffix}.yaml"
    data = yaml.safe_load(file.read_text(encoding="utf-8"))
    if data["PackageIdentifier"] != "Jisakai.VergeCursor" or data["PackageVersion"] != version:
        raise ValueError(f"Unexpected identity in {file}")
    with urlopen(f"{schema_url}/manifest.{kind}.1.28.0.json", timeout=30) as response:
        jsonschema.validate(data, json.load(response))
    print(f"Validated {file.name}")
