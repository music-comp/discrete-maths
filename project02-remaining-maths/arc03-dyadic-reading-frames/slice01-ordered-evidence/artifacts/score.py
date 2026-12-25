from pathlib import Path
import sys
text=Path(sys.argv[1]).read_text().splitlines()
def column(label):
    raw,=[line for line in text if line.startswith(label)]
    fields = raw[len(label):].split()
    assert len(fields)==6
    return fields
def midi(note):
    return 12*(1+int(note[-1])) + "C D EF G A B".index(note[0])+int('♯' in note)
pitches=list(zip(map(midi,column('Lower voice')),map(midi,column('Upper voice'))))
with open("from-score.log","w") as out:
    for take in "AB":
        for i,(part,(a,b)) in enumerate(zip(column('Take '+take),pitches,strict=True)):
            print('Score',take,3*i,3*i+2,"XYZ".index(part),a,b,file=out)
observed=[line for line in Path(sys.argv[2]).read_text().splitlines() if line.startswith('Score ')]
expected=Path('from-score.log').read_text().splitlines()
assert len(expected)==12 and observed==expected
print("Both takes match the original score, spans and part assignments")
