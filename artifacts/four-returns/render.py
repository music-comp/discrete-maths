from pathlib import Path
import re,struct
rows=[tuple(map(int,re.search(r'\[(.*?)\]',s)[1].split(', '))) for s in Path('walk.txt').read_text().splitlines()[1:]]
assert len(rows)==49
assert all(sum(abs(x-y) for x,y in zip(a,b))==1 for a,b in zip(rows,rows[1:]))
def vlq(x):
    data=[x&127]
    while x>127:
        x>>=7
        data.append(128|(x&127))
    return bytes(reversed(data))
def chunk(kind,b):
    return kind+struct.pack('>I',len(b))+b
def meta(kind,data):
    return bytes([255,kind])+vlq(len(data))+data
def track(events):
    buf=b''
    prev=0
    for tick,data in events+[(end,meta(47,b''))]:
        assert tick>=prev
        buf+=vlq(tick-prev)+data
        prev=tick
    return chunk(b'MTrk',buf)
# A four-bar phrase in 4/4. Hold the return a little longer each time.
ticks=[(i//12*16+i%12)*480 for i in range(49)]
end=ticks[-1]+4*480
labels=['C <5>','C <5> / D','C <5> / G','C <5> / A','C <5> +8va']
b=chunk(b'MThd',struct.pack('>HHH',1,5,480))
b+=track([(0,meta(3,b'OTH - Four returns')),(0,meta(81,(500000).to_bytes(3,'big'))),(0,meta(88,bytes([4,2,24,8])))]+[(ticks[12*i],meta(6,s.encode())) for i,s in enumerate(labels)])
for ch,name,program in [(0,'Bassoon',70),(1,'Clarinet',71),(2,'Oboe',68),(3,'Flute',73)]:
    events=[(0,meta(3,name.encode())),(0,bytes([192+ch,program]))]
    last=None
    for tick,row in zip(ticks,rows):
        pitch=row[ch]
        if pitch==last: continue
        if last is not None:events.append((tick,bytes([128+ch,last,0])))
        events.append((tick,bytes([144+ch,pitch,[78,70,62,68][ch]])))
        last=pitch
    events.append((end,bytes([128+ch,last,0])))
    b+=track(events)
Path('Four-returns.mid').write_bytes(b)
