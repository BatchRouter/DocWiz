"""Build the online Pages artifact from the analytics-free offline site."""

import argparse
from pathlib import Path
import shutil


DEPLOY = Path(__file__).resolve().parent
SITE = DEPLOY.parent / "site"
ASSETS = ("wiz-analytics.js", "wiz-analytics.css")
MEASUREMENT_ID = "G-6HKJ3SD5HG"


def stage_pages(destination: Path) -> None:
    if destination == SITE or SITE in destination.parents:
        raise ValueError("The Pages staging directory must be outside site/.")

    shutil.copytree(SITE, destination)
    for asset in ASSETS:
        shutil.copyfile(DEPLOY / "analytics" / asset, destination / "assets" / asset)

    for page in destination.rglob("*.html"):
        relative = page.relative_to(destination)
        if relative.parts[0] == "privacy":
            continue
        html = page.read_text(encoding="utf-8")
        if html.count("</head>") != 1 or any(asset in html for asset in ASSETS):
            raise ValueError(f"Expected an untagged HTML head in {relative.as_posix()}.")

        # The missing page is shown at any depth, so its paths start at the site.
        if relative.as_posix() == "404.html":
            assets = "/DocWiz/assets/"
        else:
            assets = "../" * len(relative.parent.parts) + "assets/"
        tags = (
            f'  <link rel="stylesheet" href="{assets}wiz-analytics.css">\n'
            f'  <script src="{assets}wiz-analytics.js" data-measurement-id='
            f'"{MEASUREMENT_ID}" defer></script>\n'
        )
        page.write_text(html.replace("</head>", tags + "</head>"), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path, help="Fresh staging directory for Pages")
    stage_pages(parser.parse_args().destination.resolve())
