"""Write a four-part study from three paths checked by the Rust client."""
import json
import struct
import sys
from pathlib import Path

def variable(number):
    digits = [number & 127]
    while number > 127:
        number >>= 7
        digits.insert(0, (number & 127) | 128)
    return bytes(digits)

def chunk(tag, data):
    return tag + struct.pack(">I", len(data)) + data

def track(events, end):
    data = bytearray()
    last = 0
    for tick, event in sorted(events, key=lambda e: e[0]):
        data.extend(variable(tick - last) + event)
        last = tick
    return chunk(b"MTrk", data + variable(end - last) + b"\xff\x2f\x00")

def label(name, tag=3):
    return bytes([255, tag]) + variable(len(name)) + name.encode("ascii")

lines = Path(sys.argv[1]).read_text().splitlines()
paths = [json.loads(line[6:]) for line in lines if line.startswith("Route ")]
assert [len(p) for p in paths] == [3, 5, 7]
ppq = 480
end = 24 * ppq
score = bytearray(chunk(b"MThd", struct.pack(">HHH", 1, 5, ppq)))
conductor = [(0, label("Where the voices meet")), (0, b"\xff\x51\x03\x0b\x71\xb0"),
             (0, b"\xff\x58\x04\x04\x02\x18\x08")]
phrases = [(0, "Shortest", [1, 1, 1.5]),
           (4, "Around E-flat A", [1.5, 1, 1, 1.5, 2]),
           (12, "Through F B-flat", [2, 1, 1, 1, 2, 1, 3.5])]
for start, title, _ in phrases:
    conductor.append((start * ppq, label(title, 6)))
score.extend(track(conductor, end))
for ch, (name, program, pan, velocity) in enumerate([
    ("Bassoon", 70, 45, 56), ("Clarinet", 71, 78, 49),
    ("Oboe", 68, 55, 61), ("Flute", 73, 72, 69)
]):
    events = [(0, label(name)), (0, bytes([192 + ch, program])), (0, bytes([176 + ch, 10, pan]))]
    for phrase, ((start, _, durations), path) in enumerate(zip(phrases, paths, strict=True)):
        tick = ppq * start
        prev = None
        for (a, b), duration in zip(path, durations, strict=True):
            note = [48, 55, 60+a, 60+b][ch]
            if note != prev:
                if prev is not None:
                    assert abs(note - prev) == 1
                    events.append((tick, bytes([128 + ch, prev, 0])))
                events.append((tick, bytes([144 + ch, note, velocity + 3 * phrase])))
                prev = note
            tick += int(ppq * duration)
        events.append((tick, bytes([128 + ch, prev, 0])))
    score.extend(track(events, end))
Path(sys.argv[2]).write_bytes(score)
