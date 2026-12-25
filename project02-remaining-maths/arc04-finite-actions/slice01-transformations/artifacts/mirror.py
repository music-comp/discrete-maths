"""Score the two halves from the verified public Rust client and read back the MIDI."""
from pathlib import Path
import struct
import sys

rows = [list(map(int, line.split()[1:])) for line in Path(sys.argv[1]).read_text().splitlines()
        if line.startswith("Mirror ")]
assert [r[0] for r in rows] == list(range(8))
bars = [r[1:] for r in rows]
assert bars[4:] == [[117-x for x in bar] for bar in bars[:4]]
assert list(map(len, bars[:4])) == [4, 5, 3, 3]
# 60 bpm, 3/4. Two bassoons, two horns, two clarinets. Wind players
# trade lines under reflection. A single tied note crosses each bar line
# where its voice continues into the following sonority.
programs = [70,70,60,60,71,71]
events = []
for half in range(2):
    start = 12 * half
    def hold(voice, bar, pos, onset, cut, velocity):
        pitch = bars[4*half + bar][pos]
        player = 5-voice if half else voice
        for time, vel in [(onset,velocity), (cut,0)]:
            events.append((round(480*(start+time)),player,pitch,vel))
    hold(0,0,0,0,11.6,58)       # C / A
    hold(2,0,1,0.5,8.9,54)      # G / D
    hold(3,0,2,1,5.9,56)        # D / G
    hold(5,0,3,1.5,5.9,52)      # A / C
    hold(4,1,4,3,11.6,64)       # E / F
    hold(2,3,1,9,11.6,57)       # A / C
events.sort()
for i,bar in enumerate(bars):
    actual = {}
    for time,ch,n,v in events:
        if time > 480*(3*i+2): break
        if v: actual[ch] = n
        else: assert actual.pop(ch) == n
    assert sorted(actual.values()) == sorted(bar)
def varint(x):
    out = [x & 127]
    while x > 127:
        x >>= 7
        out.insert(0,128 | (x & 127))
    return bytes(out)
def track(messages):
    data = b""
    tick = 0
    for time, msg in messages:
        data += varint(time-tick) + msg
        tick = time
    data += varint(24*480-tick) + b"\xff\x2f\x00"
    return b"MTrk"+struct.pack(">I",len(data))+data
header = bytes.fromhex("4d546864000000060001000701e0")
tempo = track([(0,bytes.fromhex("ff51030f4240")),(0,bytes.fromhex("ff580403021808"))])
output = header + tempo
for channel,program in enumerate(programs):
    output += track([(0,bytes([192+channel,program]))]+[
        (t,bytes([144+ch,n,v])) for t,ch,n,v in events if ch==channel])
path = Path("two-thirds.mid")
path.write_bytes(output)
data = path.read_bytes()
assert data.startswith(header+tempo)
data = data[len(header+tempo):]
decoded = []
for ch,program in enumerate(programs):
    assert data[:4] == b"MTrk"
    size = int.from_bytes(data[4:8],"big")
    stream = iter(data[8:8+size])
    data = data[8+size:]
    assert bytes(next(stream) for _ in range(3)) == bytes([0,192+ch,program])
    tick = 0
    while True:
        delta = 0
        while True:
            x = next(stream)
            delta = 128*delta + x%128
            if x<128: break
        tick += delta
        status = next(stream)
        if status == 255:
            assert bytes(stream) == b"\x2f\x00" and tick==24*480
            break
        assert status == 144+ch
        decoded.append((tick,ch,next(stream),next(stream)))
assert sorted(decoded)==events and not data
Path("mirror-events.txt").write_text("".join("%d %d %d %d\n"%e for e in sorted(decoded)))
print("Eight reflected bars, twelve attacks and six wind parts verified")
