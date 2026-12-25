"""Classify llvm-cov's hash warnings in a retained native coverage build."""
from pathlib import Path
import os
import subprocess
import sys

target = Path(sys.argv[1]).resolve()
profile, = target.glob("*.profdata")
objects = sorted(p for p in (target / "debug/deps").iterdir()
                 if p.is_file() and not p.suffix and os.access(p, os.X_OK))
assert objects
sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
llvm, = sysroot.glob("lib/rustlib/*/bin/llvm-cov")
args = [str(llvm), "export", "-instr-profile=" + str(profile), "--dump", "--num-threads=1"]
for item in objects:
    args.extend(["-object", str(item)])
result = subprocess.run(args, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, check=True)
print(profile.name, len(objects), "executables")
print(result.stderr.decode())
