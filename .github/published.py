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
    if page.parent.name != "site":
        for url in re.findall(r'href="([^"]+\.ewz)"', page.read_text(encoding="utf-8")):
            match = pattern.fullmatch(url)
            slug = page.parent.name
            expected_names = {f"{slug}-setup.ewz"}
            if slug != "startwiz":
                expected_names.add(f"{slug}.ewz")
            if not match or match[1] != "StartWiz" or match[3].lower() not in expected_names:
                raise SystemExit(f"Unexpected universal installer in {page}: {url}")

if not links:
    raise SystemExit("No published package links found")
ready = True
for (repo, tag), expected in sorted(links.items()):
    # A missing future version is normal between promotion and publication.
    result = subprocess.run(
        ["gh", "api", f"repos/BatchRouter/{repo}/releases/tags/{tag}"],
        capture_output=True, text=True, encoding="utf-8", timeout=45,
    )
    if result.returncode and "HTTP 404" in result.stderr:
        ready = False
        continue
    result.check_returncode()
    release = json.loads(result.stdout)
    # FileWiz, KeyWiz and ShellWiz deliberately link their public preview
    # releases. An explicitly linked tag can be read as soon as it is public.
    if release["draft"] or not release["published_at"]:
        ready = False
        continue
    missing = expected - {a["name"] for a in release["assets"] if a["state"] == "uploaded"}
    if missing:
        raise SystemExit(f"Missing linked packages for {repo} {tag}: {sorted(missing)}")
print("ready=true" if ready else "ready=false")
