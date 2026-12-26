"""Compare every generic lift and musical return with the original phrase endings."""
import sys
from pathlib import Path

walk = Path(sys.argv[1]).read_text().splitlines()
assert walk[0] == "228 vertices, 600 edges, 9600 directed voicing checks, cycle rank 373"
assert len(walk) == 50
for file in sys.argv[2:]:
    returns = [line for line in Path(file).read_text().splitlines() if line.startswith("Return ")]
    assert len(returns) == 5
    for lap, result in enumerate(returns):
        number, step, pitches = walk[1 + 12*lap].split(" ", 2)
        assert int(number) == lap and int(step) == (12 if lap else 0)
        assert result == f"Return {lap} {pitches}", (result, pitches)
print("All four phrase endings and initial voicing match the preserved score")
