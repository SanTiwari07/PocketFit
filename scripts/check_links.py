"""Verify paths and case against a Git working tree without contacting external sites."""

import posixpath
import re
import subprocess
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
BASE = "/SanTiwari07/PocketFit/"
FILES = set(
    subprocess.check_output(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
        cwd=ROOT,
    )
    .decode("utf-8")
    .rstrip("\0")
    .split("\0")
)
DIRS = {p.as_posix() for f in FILES for p in Path(f).parents}
LINK = re.compile(r'\]\(([^)\s]+)\)|<(?:img|a)\b[^>]*?\b(?:src|href)="([^"]+)"')
HEADINGS = re.compile(r"^#{1,6}\s+(.+)$", re.MULTILINE)


def anchors(file):
    plain = (ROOT / file).read_text(encoding="utf-8").lower()
    return {
        re.sub(r"[^\w\- ]", "", h.strip()).replace(" ", "-")
        for h in HEADINGS.findall(plain)
    }


def main():
    internal = external = 0
    failures = []
    for file in sorted(FILES):
        if not file.endswith(".md"):
            continue
        body = (ROOT / file).read_text(encoding="utf-8")
        for item in LINK.finditer(body):
            url = next(v for v in item.groups() if v)
            link = urlsplit(url)
            path = unquote(link.path)
            if link.netloc:
                if link.netloc == "github.com" and path.startswith(
                    (BASE + "blob/main/", BASE + "tree/main/")
                ):
                    path = path.split("/main/", 1)[1].rstrip("/")
                else:
                    external += 1
                    continue
            else:
                path = (
                    posixpath.normpath(posixpath.join(posixpath.dirname(file), path))
                    if path
                    else file
                )
            internal += 1
            if path not in FILES and path not in DIRS:
                failures.append(f"{file} points outside the release to {url}")
            elif (
                link.fragment
                and path.endswith(".md")
                and unquote(link.fragment) not in anchors(path)
            ):
                failures.append(f"{file} has a missing section in {url}")
    if failures:
        raise SystemExit("\n".join(failures))
    print(
        f"Checked {internal} project paths and anchors. Skipped {external} external or runtime destinations."
    )


if __name__ == "__main__":
    main()
