"""Check the documentation-only bootstrap; no Rust or network required."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
REQUIRED = (
    "README.md", "VISION.md", "ARCHITECTURE.md", "ROADMAP.md",
    "AUDIT.md", "CHANGELOG.md", "AGENTS.md", "docs/TESTS.md",
)
for name in REQUIRED:
    path = ROOT / name
    assert path.is_file() and path.read_text(encoding="utf-8").strip(), name

prompt = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
assert len(prompt) <= 8000, f"Project prompt is {len(prompt)} characters"
# Validate relative Markdown links in the required documentation.
for name in REQUIRED:
    path = ROOT / name
    content = re.sub(r"```.*?```", "", path.read_text(encoding="utf-8"), flags=re.S)
    for link in re.findall(r"\]\(([^)]+)\)", content):
        if link.startswith(("http://", "https://", "mailto:", "#")):
            continue
        target = link.split("#", 1)[0]
        if target:
            assert (path.parent / target).exists(), f"Broken link: {name}: {link}"
print(f"OK: {len(REQUIRED)} documents, local links, prompt {len(prompt)}/8000 characters")
