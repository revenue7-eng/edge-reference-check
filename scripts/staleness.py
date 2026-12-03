#!/usr/bin/env python3
"""Report catalog rows whose publisher has tagged a release newer than the
revision of the row's last check.

It reads the last row of the check history on each listed page, lists the
publisher's tags with `git ls-remote` (no API, no token), and prints one line
per page. It never edits a page and never writes a verdict: a newer tag only
means the row has not been re-checked yet.

Exit codes: 0 every listed row is at the newest tag, 1 at least one row is
behind, 2 a page or a repository could not be read.
"""
import re
import subprocess
import sys

# page -> (repository, regex a tag must match to count as a release)
WATCH = {
    "docs/catalog/tactiq-os.md": ("https://github.com/revenue7-eng/tactiq-os.git", r"^v\d+\.\d+\.\d+(-rc\d+)?$"),
    "docs/catalog/kairos.md": ("https://github.com/kairos-io/kairos.git", r"^v\d+\.\d+\.\d+$"),
    "docs/catalog/talos-linux.md": ("https://github.com/siderolabs/talos.git", r"^v\d+\.\d+\.\d+$"),
}


def key(tag):
    return tuple(int(n) for n in re.findall(r"\d+", tag))


def last_checked(path):
    rows = [l for l in open(path, encoding="utf-8") if re.match(r"^\| `[^`]+` \| \d{4}-\d{2}-\d{2} \|", l)]
    if not rows:
        return None
    return re.match(r"^\| `([^`]+)`", rows[-1]).group(1)


def newest(repo, pattern):
    out = subprocess.run(["git", "ls-remote", "--tags", "--refs", repo],
                         capture_output=True, text=True, timeout=120)
    if out.returncode != 0:
        return None
    tags = [l.split("refs/tags/")[1] for l in out.stdout.splitlines() if "refs/tags/" in l]
    tags = [t for t in tags if re.match(pattern, t)]
    return max(tags, key=key) if tags else None


def main():
    status = 0
    for page, (repo, pattern) in WATCH.items():
        try:
            pinned = last_checked(page)
        except OSError:
            pinned = None
        latest = newest(repo, pattern)
        if pinned is None or latest is None:
            print(f"UNREADABLE  {page}  pinned={pinned}  newest={latest}")
            status = max(status, 2)
        elif key(latest) > key(pinned):
            print(f"BEHIND      {page}  checked {pinned}, newest tag {latest}")
            status = max(status, 1)
        else:
            print(f"CURRENT     {page}  checked {pinned}")
    return status


if __name__ == "__main__":
    sys.exit(main())
