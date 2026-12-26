"""Check the effect of transposition on the two existing quartal selection rules."""
from collections import Counter
from itertools import combinations, permutations
from pathlib import Path
import re
import sys


def transpose(points, offset):
    return tuple((p + offset) % 12 for p in points)


def first(points, intervals):
    for word in permutations(points):
        if all((b - a) % 12 in intervals for a, b in zip(word, word[1:])):
            return word
    return None


def read_answers(path):
    answers = {}
    for line in Path(path).read_text().splitlines():
        if not line.startswith("PcChord "):
            continue
        points, *answers_for_set = [
            tuple(map(int, row.split(", ")))
            for row in re.findall(r"\[([0-9, ]+)\]", line)
        ]
        assert points not in answers
        answers[points] = answers_for_set
    return answers


answers = read_answers(sys.argv[1])
assert len(answers) == 495
total = Counter()
different = Counter()
for points in combinations(range(12), 4):
    quintal = first(points, {6, 7, 8})
    quartal = first(points, {4, 5, 6})
    if quintal is None:
        assert quartal is None and not answers[points]
        continue
    dual = quintal[::-1]
    assert answers[points] == [quintal, quartal, dual]
    orbit = min(tuple(sorted(transpose(points, t))) for t in range(12))
    total[orbit] += 1
    if quartal != dual:
        different[orbit] += 1

report = [(k, different[k], total[k]) for k in sorted(different)]
assert sum(total.values()) == 228
assert report == [
    ((0, 1, 6, 7), 5, 6),
    ((0, 2, 4, 8), 4, 12),
    ((0, 2, 6, 8), 4, 6),
]
for orbit, n, size in report:
    print(orbit, n, "different of", size)

original = (0, 1, 6, 7)
moved = tuple(sorted(transpose(original, 5)))
q5, q4, dual = answers[original]
assert q4 != dual
assert answers[moved] == [transpose(q5, 5), transpose(dual, 5), transpose(dual, 5)]
assert transpose(q4, 5) != answers[moved][1]
print(original, answers[original])
print(moved, answers[moved])
