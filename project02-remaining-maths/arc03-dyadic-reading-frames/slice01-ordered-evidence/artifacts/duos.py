"""Render the two checked timbre assignments as deterministic type-1 MIDI."""
import struct
import sys
from pathlib import Path

def vlq(num):
    out = [num & 127]
    while num > 127:
        num >>= 7
        out.insert(0, 128 | (num & 127))
    return bytes(out)

def chunk(name, content):
    return name + struct.pack(">I",len(content)) + content

def track(events):
    payload = bytearray()
    last = 0
    for tick, data in events:
        payload.extend(vlq(tick-last)+data)
        last = tick
    payload.extend(vlq(18*480-last)+b"\xff\x2f\x00")
    return chunk(b"MTrk",payload)

def title(text):
    return bytes((255,3,len(text))) + text.encode("ascii")

def read_score(data):
    # Decode the emitted MIDI, checking every event and every track endpoint.
    assert data[:14] == bytes.fromhex("4d546864000000060001000701e0")
    data = data[14:]
    notes = []
    for ch in range(-1,6):
        assert data[:4] == b"MTrk"
        n = int.from_bytes(data[4:8],"big")
        stream = iter(data[8:8+n])
        data = data[8+n:]
        tick = 0
        active = None
        for _ in range(30):
            delta = 0
            while True:
                x=next(stream)
                delta=delta*128+(x&127)
                if x<128:
                    break
            tick += delta
            status=next(stream)
            key=next(stream)
            if status==255:
                payload=bytes(next(stream) for _ in range(next(stream)))
                if key==47:
                    assert not payload and not list(stream) and tick==8640 and active is None
                    break
                if key==81:
                    assert int.from_bytes(payload,"big")==1000000
                if key==88:
                    assert payload[:2]==bytes([3,2])
            elif status==192+ch:
                assert key==[70,71,60][ch//2]
            elif status==144+ch:
                assert active is None and next(stream)==62
                active=(tick,key)
            else:
                assert status==128+ch and active[1]==key and next(stream)==0
                notes.append((active[0],tick,ch,key))
                active=None
        else:
            raise ValueError("missing track end")
    assert not data
    return sorted(notes)

text=Path(sys.argv[1]).read_text().splitlines()
pitches=[(48,55),(55,62),(57,64),(52,59),(59,66),(50,57)]
for name,parts in [("A",[0,1,2,1,2,0]),("B",[1,1,2,0,2,0])]:
    rows=[tuple(map(int,l.split()[2:])) for l in text if l.startswith("Score "+name+" ")]
    assert rows==[(3*i,3*i+2,p,*pair) for i,(p,pair) in enumerate(zip(parts,pitches,strict=True))]
    data=bytearray(chunk(b"MThd",struct.pack(">HHH",1,7,480)))
    data.extend(track([(0,title("How long? Take "+name)),(0,bytes.fromhex("ff51030f4240")),(0,bytes.fromhex("ff580403021808"))]))
    for ch,programme in enumerate([70,70,71,71,60,60]):
        label=["Bassoon","Clarinet","Horn"][ch//2]+" "+str(1+ch%2)
        events=[(0,title(label)),(0,bytes([192+ch,programme]))]
        for start,end,part,lo,hi in rows:
            if ch//2==part:
                pitch=(lo,hi)[ch%2]
                events.extend([(480*start,bytes([144+ch,pitch,62])),(480*end,bytes([128+ch,pitch,0]))])
        data.extend(track(events))
    path=Path("take-"+name.lower()+".mid")
    path.write_bytes(data)
    expected=[(1440*i,1440*i+960,2*parts[i]+voice,note) for i,pair in enumerate(pitches) for voice,note in enumerate(pair)]
    assert read_score(path.read_bytes())==expected
    print(name, "12 notes in six non-overlapping pairs, bpm 60, 3/4, 18 seconds")
