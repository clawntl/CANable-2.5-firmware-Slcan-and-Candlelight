#!/usr/bin/env python3
"""Converts ElmüSoft's "User & Developer Manual.htm" into the Markdown files in docs/.

usage (from the repository root, needs pandoc):
    python3 docs/convert_manual.py

Writes docs/user-manual.md, slcan.md, candlelight.md and firmware-development.md, one per
part of the manual, with a table of contents and links between the parts. Run it again after
taking a new version of the manual from upstream; don't edit the generated files by hand.
"""
import pathlib
import re
import subprocess
import sys

DOCS = pathlib.Path(__file__).resolve().parent
SRC = DOCS / "User & Developer Manual.htm"

# The four parts start at these anchors (in this order).
PARTS = [
    ("User_Manual", "user-manual.md", "User Manual"),
    ("Slcan_Manual", "slcan.md", "Application Developer Manual – Slcan"),
    ("Candlelight_Manual", "candlelight.md", "Application Developer Manual – Candlelight"),
    ("Firmware_Manual", "firmware-development.md", "Firmware Developer Manual"),
]

NOTE = ("> Converted from ElmüSoft's *User & Developer Manual* (original: "
        "[User & Developer Manual.htm](User%20%26%20Developer%20Manual.htm), online: "
        "<https://netcult.ch/elmue/CANable%20Firmware%20Update>) by `docs/convert_manual.py`. "
        "\"I\" in the text is ElmüSoft, the author of the firmware.")


def clean(html: str) -> str:
    body = html[html.index("<h1>"):html.rindex("</body>")]
    full = r"ShowFullSize\(this,\s*\d+,\s*'([^']*)'\)"
    # photo icons and "Show Full Size" buttons open an image with JavaScript: make them links
    body = re.sub(r'<img src="[Ii]mages/Photo\.png"[^>]*' + full + r'[^>]*>', r'<a href="\1">📷</a>', body)
    body = re.sub(r'<span class="Link"\s+onClick="' + full + r'">Show Full Size</span>', r'<a href="\1">Show full size</a>', body)
    body = re.sub(r'\s(?:onClick|onclick|OnClick)="[^"]*"', "", body)
    body = re.sub(r'\sstyle="cursor:pointer;"', "", body)
    body = re.sub(r'\starget="_blank"', "", body)
    body = body.replace('"Images/', '"images/').replace("'Images/", "'images/")
    body = re.sub(r'<a name="([^"]+)"></a>', r'<a id="\1"></a>', body)
    # the oosmetrics box is web-only
    body = re.sub(r'<p>\s*<div>&nbsp;</div>\s*<table border="0" cellspacing="0" cellpadding="10" '
                  r'style="border:solid 2px #007799;">.*?</table>', "", body, flags=re.S)
    body = re.sub(r'<span class="(?:Error|Red|Warn)">(.*?)</span>', r"<b>\1</b>", body, flags=re.S)
    return body


def to_markdown(html: str) -> str:
    html = re.sub(r"<h1>.*?</h1>|<h2>.*?</h2>", "", html, flags=re.S)  # replaced by our title
    r = subprocess.run(
        ["pandoc", "-f", "html-native_divs-native_spans", "-t", "gfm-raw_attribute", "--wrap=none",
         "--shift-heading-level-by=-1"],
        input=html, capture_output=True, text=True, check=True)
    md = re.sub(r'<(?:a|span) id="([^"]+)"></(?:a|span)>', r'<a name="\1"></a>', r.stdout)
    md = re.sub(r"^ \s*$", "", md, flags=re.M)
    return re.sub(r"\n{3,}", "\n\n", md).strip()


def slug(title: str) -> str:
    """GitHub's automatic id for a heading."""
    return re.sub(r"[^\w\- ]", "", title.strip().lower()).replace(" ", "-")


def contents(md: str) -> str:
    toc, anchor = [], None
    for line in md.split("\n"):
        m = re.match(r'<a name="([^"]+)"></a>$', line)
        if m:
            anchor = m.group(1)
            continue
        if not line.strip():
            continue
        if line.startswith("## "):
            toc.append(f"- [{line[3:].strip()}](#{anchor or slug(line[3:])})")
        anchor = None
    return "**Contents:**\n\n" + "\n".join(toc)


def main() -> None:
    body = clean(SRC.read_text(encoding="utf-8"))
    starts = [body.index(f'<a id="{a}"></a>') for a, _, _ in PARTS] + [len(body)]
    chunks = [body[starts[i]:starts[i + 1]] for i in range(len(PARTS))]
    chunks[0] = body[:starts[0]] + chunks[0]  # the introduction belongs to the user manual

    anchor_file = {}
    for (_, name, _), chunk in zip(PARTS, chunks):
        for a in re.findall(r'<a id="([^"]+)"></a>', chunk):
            anchor_file[a] = name
    unknown = set(re.findall(r'href="#([^"]+)"', body)) - set(anchor_file)
    if unknown:
        print("links to unknown anchors:", sorted(unknown), file=sys.stderr)

    for (_, name, title), chunk in zip(PARTS, chunks):
        md = to_markdown(chunk)

        def link(m: re.Match) -> str:
            target = anchor_file.get(m.group(2))
            if target is None or target == name:
                return m.group(0)
            return f"{m.group(1)}{target}#{m.group(2)}{m.group(3)}"

        md = re.sub(r"(\]\()#([^)\s]+)(\))", link, md)
        md = re.sub(r'(href=")#([^"]+)(")', link, md)
        (DOCS / name).write_text(f"# {title}\n\n{NOTE}\n\n{contents(md)}\n\n---\n\n{md}\n", encoding="utf-8")
        print("wrote", DOCS / name)


if __name__ == "__main__":
    main()
