from pathlib import Path
import re, sys
root=Path(sys.argv[1])
for name,file,marker in [
 ('provider-readme',root/'dm/README.md','induced_subgraph'),
 ('held-readme',root/'mt/README.md','let held = space.holding(cg);'),
 ('held-guide',root/'mt/docs/skills/library/guides/05-oth-sets-and-stacks.md','let held = space.holding(cg);')]:
 blocks=[b for b in re.findall(r'^```rust\n(.*?)^```', file.read_text(), re.M|re.S) if marker in b]
 assert len(blocks)==1,(file,len(blocks))
 code=blocks[0]
 if 'fn main(' not in code: code='fn main() {\n'+code+'\n}\n'
 target=root/'client/src/bin'/f'{name}.rs';target.parent.mkdir(parents=True,exist_ok=True);target.write_text(code)
