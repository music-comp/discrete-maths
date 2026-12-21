"""Recompute the orbit table from the stack rule without using mt-rs."""

from itertools import product
from pathlib import Path
import re

if not __debug__:
    raise RuntimeError("Enable assertions to check the orbit table")

# Build the graph directly. With three shared classes the difference
# of the two sums is exactly the signed difference of the unmatched pair.
graph = {}
for root in range(12):
    for a, b, c in product([6, 7, 8], repeat=3):
        offsets = (0, a, a + b, a + b + c)
        vertex = tuple(sorted((root + step) % 12 for step in offsets))
        if len(set(vertex)) == 4:
            graph[vertex] = set()

for source, neighbours in graph.items():
    for target in graph:
        if len(set(source) & set(target)) == 3 and (sum(source) - sum(target)) % 12 in (1, 11):
            neighbours.add(target)
assert len(graph) == 228 and sum(map(len, graph.values())) == 1200

table = Path(__file__).with_name("03-mathematics-in-mt-rs.md").read_text(encoding="utf-8")
rows = re.findall(
    r"^\| Q(\d{3}) \| (\d+) \| (\d+) \| [^|]+ \| (\d+) \| ([0-9 ]+) \|$",
    table,
    re.MULTILINE,
)
assert len(rows) == 14
seen = set()
for recipe, size, degree, rotations, steps in rows:
    a, b, c = map(int, recipe)
    pcs = sorted([0, a, (a + b) % 12, (a + b + c) % 12])
    gaps = [(pcs[(i + 1) % 4] - pcs[i]) % 12 for i in range(4)]
    orbit = {
        tuple(sorted((sign * pitch + k) % 12 for pitch in pcs))
        for k in range(12)
        for sign in [-1, 1]
    }
    assert seen.isdisjoint(orbit), recipe
    seen.update(orbit)
    assert sorted(gaps) == list(map(int, steps.split())), recipe
    assert len({tuple(gaps[i:] + gaps[:i]) for i in range(4)}) == int(rotations), recipe
    assert len(orbit) == int(size), recipe
    assert {len(graph[vertex]) for vertex in orbit} == {int(degree)}, recipe
assert seen == graph.keys()
print("Verified all 14 orbit sizes, degrees, step multisets, rotations and graph totals.")
