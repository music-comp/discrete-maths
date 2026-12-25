use music_comp_mt::note::Pitch;
use music_comp_mt::oth::{Dyad, DyadPair};
fn main() {
    let mut dyads = Vec::new();
    for root in 0..12 {
        for suffix in ["4 b2", "4", "4 #2", "5 b2", "5", "5 #2"] {
            let name = format!("{}[{suffix}]", Pitch::from_u8(root));
            let dyad: Dyad = name.parse().unwrap();
            println!(
                "P {name}: {:?}",
                dyad.parents().iter().map(|p| p.ascii()).collect::<Vec<_>>()
            );
            dyads.push(dyad);
        }
    }
    let mut pairs = 0;
    let mut lineages = 0;
    for &lower in &dyads {
        for &upper in &dyads {
            if let Ok(pair) = DyadPair::new(lower, upper) {
                let records = pair.lineages();
                println!(
                    "L {}: {:?}",
                    pair.ascii(),
                    records
                        .iter()
                        .map(|p| (p.shared, p.parents.map(|s| s.ascii()), p.pure_count()))
                        .collect::<Vec<_>>()
                );
                pairs += 1;
                lineages += records.len();
            }
        }
    }
    println!(
        "TOTAL oriented dyads {} pairs {pairs} lineages {lineages}",
        dyads.len()
    );
}
