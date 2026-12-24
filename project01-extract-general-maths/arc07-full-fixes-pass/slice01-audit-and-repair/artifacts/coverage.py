"""Check graph coverage per object and with both object orders, on a retained mt-rs profile."""
from pathlib import Path
import subprocess, sys, json, os
r = Path(sys.argv[1]).resolve()
objects = sorted(f for f in (r/'debug/deps').iterdir() if f.is_file() and not f.suffix and os.access(f, os.X_OK))
assert objects
tool = Path(subprocess.check_output(['rustc', '--print', 'sysroot'], text=True).strip())
llvm, = tool.glob('lib/rustlib/*/bin/llvm-cov')
print(r, len(objects), llvm)
def report(files,label):
    cmd=[str(llvm),'export','-instr-profile='+str(r/'mt.profdata')]
    for f in files:
        cmd.extend(['-object',str(f)])
    if len(files)>1: cmd.extend(['--dump','--num-threads=1'])
    data=subprocess.run(cmd,capture_output=True,check=True)
    err=data.stderr.decode().splitlines()
    d=json.loads(data.stdout[data.stdout.index(b'{"data"'):])['data'][0]
    graphs=[f for f in d['files'] if f['filename'].endswith('/src/graph.rs')]
    for graph in graphs:
        seg=[(s[1],s[2]) for s in graph['segments'] if s[0]==147]
        line=graph['summary']['lines']
        print(label, line['count'],line['covered'],seg)
        for f in d['functions']:
            if any(p.endswith('/src/graph.rs') for p in f['filenames']) and any(x[:2]==[147,37] for x in f['regions']):
                print('predicate',f['name'],f['count'])
    if len(files)>1:
        print('diagnostics',len(err),[x[:180] for x in err[:4]],'graph-specific',[x[:180] for x in err if 'graph' in x])
for f in objects:
    report([f],f.name)
report(objects,'sorted')
report(list(reversed(objects)),'reversed')
