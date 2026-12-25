"""Read back the exported study without relying on the writer."""
from pathlib import Path
import sys

def number(it):
    n = 0
    for byte in it:
        n = (n << 7) + (byte & 127)
        if byte < 128:
            return n
    raise ValueError("missing variable-length number")

source = Path(sys.argv[1]).read_bytes()
assert source[:14] == bytes.fromhex("4d546864000000060001000501e0")
source = source[14:]
tracks = []
for ch in range(-1, 4):
    assert source[:4] == b"MTrk"
    size = int.from_bytes(source[4:8], "big")
    it = iter(source[8:8+size])
    source = source[8+size:]
    time = 0
    events = []
    active = None
    for _ in range(100):
        time += number(it)
        key = next(it)
        if key == 255:
            tag = next(it)
            data = bytes(next(it) for _ in range(number(it)))
            if tag == 81:
                assert int.from_bytes(data, "big") == 750000
            if tag == 47:
                assert not data and not list(it) and active is None and time == 11520
                break
            continue
        assert key & 15 == ch
        note = next(it)
        if key >> 4 == 12:
            assert note == [70,71,68,73][ch]
            continue
        value = next(it)
        if key >> 4 == 11:
            assert note == 10
        elif key >> 4 == 9:
            assert active is None and value > 0
            active = (time, note)
        else:
            assert key >> 4 == 8 and active[1] == note and active[0] < time
            events.append((active[0], time, note))
            active = None
    else:
        raise ValueError("missing end marker")
    if ch >= 0:
        tracks.append(events)
assert not source
for pitches, events in zip([48,55], tracks[:2], strict=True):
    assert events == [(0,1680,pitches), (1920,5280,pitches), (5760,11280,pitches)]
times = sorted({t for part in tracks for t,_,_ in part})
assert times == [0,480,960,1920,2640,3120,3600,4320,5760,6720,7200,7680,8160,9120,9600]
played = [[pitch for part in tracks for a,b,pitch in part if a<=t<b] for t in times]
upper = [(62,69),(63,69),(64,69),
         (62,69),(62,70),(63,70),(64,70),(64,69),
         (62,69),(63,69),(64,69),(65,69),(65,70),(65,71),(66,71)]
assert played == [[48,55,a,b] for a,b in upper]
print("15 voicings, 3 sustained C–G spans, 24 beats, 18 seconds")
