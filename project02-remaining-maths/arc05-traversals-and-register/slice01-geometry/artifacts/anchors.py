"""Require all existing guide links to declarations to retain their original targets."""
from pathlib import Path
import re
import sys

def linked_declarations(root):
    guides = Path(root) / "docs/skills/library/guides"
    symbols = {}
    for page in sorted(guides.glob("*.md")):
        for label,ref,num in re.findall(r"\[([^\]]+)\]\(([^)#]*\.rs)#L(\d+)\)",page.read_text()):
            source = page.parent/ref
            line = source.read_text().splitlines()[int(num)-1]
            match = re.match(r"\s*(?:pub(?:\([^)]+\))?\s+)?(?:const\s+)?(fn|enum|struct|trait|mod|type)\s+(\w+)",line)
            if match:
                symbols[page.name, label, ref] = match.groups()
    return symbols

before, after = map(linked_declarations,sys.argv[1:])
assert len(before) >= 40
for key, item in before.items():
    assert after.get(key)==item,(key,item,after.get(key))
print("Preserved",len(before),"guide declarations including methods and types")
