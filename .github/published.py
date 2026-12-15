"""Gate Pages for coordinated releases without changing the offline package."""

import json
import re
import subprocess
from pathlib import Path


links = {}
pattern = re.compile(r'https://github\.com/BatchRouter/([A-Za-z]+Wiz)/releases/download/(v\d+\.\d+\.\d+)/([A-Za-z0-9._+-]+)')
for page in Path("site").rglob("*.html"):
    for repo, tag, asset in pattern.findall(page.read_text(encoding="utf-8")):
        links.setdefault((repo, tag), set()).add(asset)

if not links:
    raise SystemExit("No published package links found")
for (repo, tag), expected in sorted(links.items()):
    # A missing future version is normal between promotion and publication.
    result = subprocess.run(
        ["gh", "api", f"repos/BatchRouter/{repo}/releases/tags/{tag}"],
        capture_output=True, text=True, encoding="utf-8", timeout=45,
    )
    if result.returncode and "HTTP 404" in result.stderr:
        print("ready=false")
        raise SystemExit(0)
    result.check_returncode()
    release = json.loads(result.stdout)
    if release["draft"] or release["prerelease"]:
        print("ready=false")
        raise SystemExit(0)
    missing = expected - {a["name"] for a in release["assets"] if a["state"] == "uploaded"}
    if missing:
        raise SystemExit(f"Missing linked packages for {repo} {tag}: {sorted(missing)}")
print("ready=true")
