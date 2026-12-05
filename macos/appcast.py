#!/usr/bin/env python3
import datetime
import email.utils
import plistlib
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

version = sys.argv[1]
archive = Path("dist/EpubSync.app.zip")
info = plistlib.loads(Path("target/macos/EpubSync.app/Contents/Info.plist").read_bytes())
assert info["CFBundleShortVersionString"] == version
signature = Path("dist/signature.txt").read_text().strip()
assert re.fullmatch(r"[A-Za-z0-9+/]{86}==", signature), "invalid Ed25519 signature"

NOTES_PAGE = """<!doctype html>
<meta charset="utf-8">
<style>
  :root { color-scheme: light dark; }
  body { font: 13px/1.45 -apple-system, sans-serif; margin: 10px 14px; }
  p:first-child { margin-top: 0; }
  code { font: 12px ui-monospace, monospace; }
  footer { margin-top: 14px; opacity: 0.6; }
</style>
{notes}
<footer>Every release: <a href="https://github.com/ahacop/epubsync/blob/main/CHANGELOG.md">CHANGELOG.md</a></footer>
"""


def release_notes(version):
    lines = Path("CHANGELOG.md").read_text().splitlines()
    start = next(
        (i for i, line in enumerate(lines) if line == f"## {version}" or line.startswith(f"## {version} ")),
        None,
    )
    if start is None:
        return None
    body = []
    for line in lines[start + 1:]:
        if line.startswith("## "):
            break
        body.append(line)
    text = "\n".join(body).strip()
    if not text:
        return None
    html = subprocess.run(
        ["gh", "api", "markdown", "-f", "mode=gfm", "-f", "context=ahacop/epubsync", "-f", f"text={text}"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return NOTES_PAGE.replace("{notes}", html.strip())


ns = "http://www.andymatuschak.org/xml-namespaces/sparkle"
ET.register_namespace("sparkle", ns)
rss = ET.Element("rss", version="2.0")
channel = ET.SubElement(rss, "channel")
ET.SubElement(channel, "title").text = "EpubSync"
item = ET.SubElement(channel, "item")
ET.SubElement(item, "title").text = version
ET.SubElement(item, "pubDate").text = email.utils.format_datetime(datetime.datetime.now(datetime.timezone.utc))
ET.SubElement(item, f"{{{ns}}}minimumSystemVersion").text = info["LSMinimumSystemVersion"]
ET.SubElement(item, f"{{{ns}}}hardwareRequirements").text = "arm64"
notes = release_notes(version)
if notes:
    ET.SubElement(item, "description").text = notes
else:
    ET.SubElement(item, f"{{{ns}}}releaseNotesLink").text = f"https://github.com/ahacop/epubsync/releases/tag/v{version}"
ET.SubElement(item, "enclosure", {
    "url": f"https://github.com/ahacop/epubsync/releases/download/v{version}/EpubSync.app.zip",
    "length": str(archive.stat().st_size),
    "type": "application/octet-stream",
    f"{{{ns}}}version": info["CFBundleVersion"],
    f"{{{ns}}}shortVersionString": version,
    f"{{{ns}}}edSignature": signature,
})
ET.indent(rss)
ET.ElementTree(rss).write("dist/appcast.xml", encoding="utf-8", xml_declaration=True)
