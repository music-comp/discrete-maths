use midly::{MidiMessage, Smf,TrackEventKind};
fn main(){
let midi=Smf::parse(include_bytes!("../../Four-returns.mid")).unwrap();
assert_eq!(midi.tracks.len(),5);
let rows:Vec<Vec<u8>>=include_str!("../../walk.txt").lines().skip(1).map(|l|l.split_once('[').unwrap().1.split_once(']').unwrap().0.split(", ").map(|v|v.parse().unwrap()).collect()).collect();
for (ch,tr) in midi.tracks.iter().skip(1).enumerate(){
let mut tick=0;
let mut active=None;
let mut pitches=Vec::new();
for e in tr{
tick+=e.delta.as_int();
if let TrackEventKind::Midi{channel,message}=e.kind{
assert_eq!(channel.as_int() as usize,ch);
match message{
MidiMessage::NoteOn{key,vel}=>{assert_ne!(vel.as_int(),0);assert!(active.replace(key.as_int()).is_none());pitches.push((tick,key.as_int()));},
MidiMessage::NoteOff{key,..}=>{assert_eq!(active.take(),Some(key.as_int()));},
_=>{}
}
}
}
let expected:Vec<_>=rows.iter().enumerate().filter(|(i,row)|*i==0||rows[i-1][ch]!=row[ch]).map(|(i,row)|(((i/12*16+i%12)*480)as u32,row[ch])).collect();
assert_eq!(pitches,expected);
assert!(active.is_none());
assert_eq!(tick,68*480);
println!("voice {} — {} note attacks, all matched",ch+1,pitches.len());
}
}
