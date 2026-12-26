//! Rebuild the original score directly from transport.rs output, preserving every byte.
use std::{env, fs, path::Path};
fn variable(mut n: u32) -> Vec<u8> {
    let mut bytes = vec![(n & 127) as u8];
    while n > 127 {
        n >>= 7;
        bytes.push(128 | (n & 127) as u8);
    }
    bytes.reverse();
    bytes
}
fn chunk(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
    [
        id.as_slice(),
        &u32::try_from(body.len()).unwrap().to_be_bytes(),
        body,
    ]
    .concat()
}
fn meta(tag: u8, payload: &[u8]) -> Vec<u8> {
    [
        &[255, tag][..],
        &variable(payload.len().try_into().unwrap()),
        payload,
    ]
    .concat()
}
fn track(mut events: Vec<(u32, Vec<u8>)>, end: u32) -> Vec<u8> {
    events.push((end, meta(47, &[])));
    let mut body = vec![];
    let mut prev = 0;
    for (at, data) in events {
        body.extend(variable(at.checked_sub(prev).unwrap()));
        body.extend(data);
        prev = at;
    }
    chunk(b"MTrk", &body)
}
fn main() {
    let [folder, original]: [String; 2] =
        env::args().skip(1).collect::<Vec<_>>().try_into().unwrap();
    let path = Path::new(&folder);
    choices(path);
    let walk = fs::read_to_string(path.join("walk.out")).unwrap();
    assert_eq!(
        walk,
        fs::read_to_string(Path::new(&original).join("walk.txt")).unwrap()
    );
    let rows: Vec<[u8; 4]> = walk
        .lines()
        .skip(1)
        .map(|line| {
            line.split_once('[')
                .unwrap()
                .1
                .split_once(']')
                .unwrap()
                .0
                .split(", ")
                .map(|v| v.parse::<u8>().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    assert_eq!(rows.len(), 49);
    for w in rows.windows(2) {
        assert_eq!(
            w[0].iter()
                .zip(w[1])
                .map(|(&a, b)| u32::from(a.abs_diff(b)))
                .sum::<u32>(),
            1
        );
    }
    let report = fs::read_to_string(path.join("geometry.out")).unwrap();
    let returns: Vec<_> = report
        .lines()
        .filter(|l| l.starts_with("Return "))
        .collect();
    assert_eq!(returns.len(), 5);
    for (lap, text) in returns.iter().enumerate() {
        let row = walk
            .lines()
            .nth(1 + lap * 12)
            .unwrap()
            .splitn(3, ' ')
            .nth(2)
            .unwrap();
        assert_eq!(**text, format!("Return {lap} {row}"));
    }
    let at = |i: usize| ((i / 12 * 16 + i % 12) * 480) as u32;
    let end = at(48) + 1920;
    let mut score = chunk(b"MThd", &[0, 1, 0, 5, 1, 224]);
    let mut events = vec![
        (0, meta(3, b"OTH - Four returns")),
        (0, meta(81, &[7, 161, 32])),
        (0, meta(88, &[4, 2, 24, 8])),
    ];
    for (i, label) in ["C <5>", "C <5> / D", "C <5> / G", "C <5> / A", "C <5> +8va"]
        .iter()
        .enumerate()
    {
        events.push((at(12 * i), meta(6, label.as_bytes())));
    }
    score.extend(track(events, end));
    for (voice, (name, program, velocity)) in [
        ("Bassoon", 70, 78),
        ("Clarinet", 71, 70),
        ("Oboe", 68, 62),
        ("Flute", 73, 68),
    ]
    .into_iter()
    .enumerate()
    {
        let ch = voice as u8;
        let mut events = vec![(0, meta(3, name.as_bytes())), (0, vec![192 + ch, program])];
        let mut last = None;
        let mut attacks = 0;
        for (i, row) in rows.iter().enumerate() {
            let p = row[voice];
            if last == Some(p) {
                continue;
            }
            if let Some(old) = last {
                events.push((at(i), vec![128 + ch, old, 0]));
            }
            events.push((at(i), vec![144 + ch, p, velocity]));
            last = Some(p);
            attacks += 1;
        }
        assert_eq!(attacks, 13);
        events.push((end, vec![128 + ch, last.unwrap(), 0]));
        score.extend(track(events, end));
    }
    assert_eq!(
        score,
        fs::read(Path::new(&original).join("Four-returns.mid")).unwrap()
    );
    fs::write(path.join("Four-returns.mid"), score).unwrap();
    println!("Four Returns exact. 49 voicings, 5 landmarks, 52 attacks.");
}
// The first two equal-cost solutions differ only at the second oboe pitch.
fn choices(folder: &Path) {
    let text = fs::read_to_string(folder.join("choices.out")).unwrap();
    let line = text
        .lines()
        .find(|l| l.starts_with("Both [69, 72, 74, 79, 81] 8 Ok("))
        .unwrap();
    let melody = [69, 72, 74, 79, 81];
    let mut paths = Vec::new();
    for path in line.split("Harmonization { chords: ").skip(1).take(2) {
        let rows: Vec<[u8; 4]> = path
            .split("pitches: [")
            .skip(1)
            .map(|s| {
                s.split_once(']')
                    .unwrap()
                    .0
                    .split(", ")
                    .map(|i| i.parse::<u8>().unwrap())
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            })
            .collect();
        assert_eq!(rows.iter().map(|r| r[3]).collect::<Vec<_>>(), melody);
        let costs: Vec<u32> = rows
            .windows(2)
            .map(|w| {
                w[0].iter()
                    .zip(w[1])
                    .map(|(&x, y)| u32::from(x.abs_diff(y)))
                    .sum()
            })
            .collect();
        assert_eq!(costs.iter().sum::<u32>(), 22);
        assert!(path.contains(&format!(
            "per_step_movements: {costs:?}, total_movement: 22"
        )));
        println!("Take {} {rows:?}, movements {costs:?}", paths.len() + 1);
        paths.push(rows);
    }
    assert_eq!(paths[0][1][2], 65);
    assert_eq!(paths[1][1][2], 66);
    let mut changed = paths[0].clone();
    changed[1][2] = 66;
    assert_eq!(changed, paths[1]);
    let end = 22 * 480;
    let mut score = chunk(b"MThd", &[0, 1, 0, 5, 1, 224]);
    score.extend(track(
        vec![
            (0, meta(3, b"When F moves")),
            (0, meta(81, &[11, 113, 176])),
            (0, meta(6, b"Late")),
            (12 * 480, meta(6, b"Early")),
        ],
        end,
    ));
    for (v, (label, program, velocity)) in [
        ("Bassoon", 70, 60),
        ("Clarinet", 71, 57),
        ("Oboe", 68, 76),
        ("Flute", 73, 66),
    ]
    .into_iter()
    .enumerate()
    {
        let c = v as u8;
        let mut events = vec![(0, meta(3, label.as_bytes())), (0, vec![192 + c, program])];
        for (phrase, rows) in paths.iter().enumerate() {
            let start = phrase as u32 * 12 * 480;
            let mut last = None;
            for (i, row) in rows.iter().enumerate() {
                let tick = start + i as u32 * 960;
                let p = row[v];
                if Some(p) == last {
                    continue;
                }
                if let Some(old) = last {
                    events.push((tick, vec![128 + c, old, 0]));
                }
                events.push((tick, vec![144 + c, p, velocity]));
                last = Some(p);
            }
            events.push((start + 5 * 960, vec![128 + c, last.unwrap(), 0]));
        }
        score.extend(track(events, end));
    }
    fs::write(folder.join("When-F-moves.mid"), score).unwrap();
}
