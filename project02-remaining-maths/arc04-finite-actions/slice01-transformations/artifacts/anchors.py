"""Resolve the affected guides' source anchors, including the Orbit type."""
from pathlib import Path
import re
import sys

guides = Path(sys.argv[1]) / "docs/skills/library/guides"
expected = {
    "quintal/orbit.rs": {"classify_orbit", "Orbit"},
    "quintal/verification.rs": {"fiber_class", "verify_fiber_classes", "verify_universal_l1_law"},
    "quartal/verification.rs": {"verify_quartal_universal_l1_law"},
}
seen = {path: set() for path in expected}
for prefix in ("06-", "07-"):
    page, = guides.glob(prefix + "*.md")
    for ref, num in re.findall(r"\]\(([^)#]*\.rs)#L(\d+)\)", page.read_text()):
        key = ref.split("/src/")[-1]
        if key in seen:
            line = (guides/ref).read_text().splitlines()[int(num)-1]
            match = re.match(r"pub (?:fn|enum) (\w+)", line)
            assert match and match[1] in expected[key], (ref, num, line)
            seen[key].add(match[1])
assert seen == expected, seen
print("Six affected declarations verified in guides 06 and 07")
