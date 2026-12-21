# 3 · A mathematical inventory of mt-rs

[The Algebra and Geometry of Harmony](README.md) · Source survey · 21 December 2026

How much mathematics is there, where did it come from, and which parts could serve other musical systems? We inspected [main at f56c915](https://github.com/music-comp/mt-rs/tree/f56c915b2afe715f7f21c0fb4fca24e4669d2d60), whose only change from [0.7.2 at df9fab8](https://github.com/music-comp/mt-rs/tree/df9fab8e69cd0fbfac0f8b19b6918215a60b3fcb) is a README badge. Links below use the release. These findings describe that snapshot.

## How much?

| Core module | Approximate lines | Principal work |
|---|---:|---|
| quintal | 2,164 | Finite actions, graphs, metrics, fibres, modes |
| quartal | 632 | Dual traversal, predecessor cycles, voicings |
| harmonize | 531 | Layered candidate search, dynamic programming |
| oth | 431 | Names, identification and representations |
| set_class | 183 | Pitch sets and equivalence classes |
| voice_leading | 129 | Distance and assignment |
| neo_riemannian | 50 | Transformations of triads |
| **Selected modules** | **4,120** | **58.1%** |
| **All library source** | **7,089** | **100%** |

The first two rows plus `oth` give 3,227 lines, or 45.5%. These are module sizes. They include traits, errors, serialization and notation, and miss mathematics in other modules. They cannot measure mathematical originality or predict how much code will move.

Reproduce from the mt-rs root. The heuristic stops at the first conventional in-file tests module in each Rust file. Standalone integration tests, examples and the CLI lie outside the count.

```sh
git rev-parse HEAD
git diff --stat 0.7.2 f56c915
cargo tree --offline --locked --workspace --all-features --edges normal,build
cargo tree --offline --locked -p music-comp-mt --all-features --edges normal,build --depth 1
python3 - <<'PY'
from collections import Counter
from pathlib import Path
import re
root = Path('crates/mt/src')
counts = Counter()
for path in root.rglob('*.rs'):
    source = re.split(r'#\[cfg\(test\)\]\s*mod tests\b', path.read_text())[0]
    counts[path.relative_to(root).parts[0]] += sum(
        bool(line.strip()) and not line.lstrip().startswith('//')
        for line in source.splitlines())
print(counts, sum(counts.values()))
PY
```

Omit `--offline` on a machine that needs to fetch locked packages.

## Whose implementation?

The [core manifest](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/Cargo.toml) lists `regex`, `strum`, `strum_macros` and `thiserror`, plus optional `serde`. The [CLI](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt-cli/Cargo.toml) adds `clap` and JSON handling. The library uses `midly` and `serde_json` in development. The resolved normal/build graph has **zero specialist mathematics packages**. Rust supplies integers, ordering, sorting, arrays, maps, sets, queues and other primitives. The musical algorithms and the graph and optimisation routines identified here live in the repository.

Local implementation, authorship and mathematical invention are separate questions. The [README](https://github.com/music-comp/mt-rs/blob/0.7.2/README.md) credits Ozan Kaşıkçı's [rust-music-theory](https://github.com/ozankasikci/rust-music-theory). The current manifests list both Ozan Kaşıkçı and Duncan McGreggor. No line-by-line attribution percentage follows from Cargo. Follow renames through the crate relocation (`cc84e27`) and inspect original commits and licences before moving code. Preserve credit for the music theory and algorithms independently of software authorship.

## An atlas of the mathematics

The broad subject is *applied discrete mathematics*. Mathematical music theory is the academic home. Computational music theory describes the practice. The [Society for Mathematics and Computation in Music](https://www.smcm-net.info/) brings those perspectives together. Some underlying theories extend far beyond the discrete cases used here.

| Field | Status at 0.7.2 | What supports the claim |
|---|---|---|
| Modular arithmetic | Implemented | Pitch classes, interval complements, transpositions |
| Finite sets | Implemented | Deduplication, intersection, containment, canonical representatives |
| Combinatorics | Implemented | Combinations, permutations, step multisets, path counts |
| Group theory | Concrete actions implemented | T/I, orbit classification, PLR and cyclic inversion |
| Graph theory | Implemented | Adjacency, connectivity, distances, geodesics, centrality |
| Metric geometry | Implemented | Physical voice displacement and graph distance |
| Optimal transport | A special case | Equal-weight one-dimensional assignment |
| Dynamic programming | Implemented | Top-K minimum-movement harmonisations |
| Fibre geometry | Concrete projection and vertical maps | Chord-scale cycles and reversal |
| Algebraic topology | Structure available for analysis | Connected graph with cycle rank 373 |
| Discrete connections | External experiment | 9,600 checks of a chosen edge rule |
| Gauge theory | Interpretation of that experiment | Local frame changes and invariant loop offsets |
| Category theory | Proposed formulation | Path groupoid acting on finite fibres |

### Modular arithmetic, finite sets and actions

[PitchClassSet](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/set_class/mod.rs) uses a sorted set of residues. Normal ordering, prime form and interval-class vectors answer different questions. Transposition moves a collection as a unit. Prime form chooses a representative under transposition and inversion. An interval vector counts unordered pairs by interval class 1 through 6. It can lose information. The [Forte lookup](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/set_class/forte.rs) covers three- and four-note sets. A generic algorithm and a published naming catalogue need distinct ownership.

The [T/I code](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/group.rs) uses $T_n(x)=x+n$ and $I_n(x)=n-x$ modulo 12. Transpositions form $C_{12}$. Including reflection gives $D_{12}$ of order 24. Each operation acts pointwise and the resulting set is sorted. An orbit has $24/|\operatorname{Stab}(S)|$ elements.

The [orbit catalogue](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/orbit.rs) and [mode routines](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/modes.rs) agree on this partition. The final column is the sorted multiset of **chord-scale steps**, with multiplicity. It forgets cyclic order.

| Orbit | Size | Degree | Forte | Rotations | Step multiset |
|---|---:|---:|---|---:|---|
| Q777 | 12 | 8 | 4-23 | 4 | 2 2 3 5 |
| Q767 | 12 | 4 | 4-8 | 4 | 1 1 4 6 |
| Q787 | 12 | 8 | 4-26 | 4 | 2 3 3 4 |
| Q676 | 6 | 4 | 4-9 | 2 | 1 1 5 5 |
| Q686 | 6 | 8 | 4-25 | 2 | 2 2 4 4 |
| Q878 | 12 | 4 | 4-17 | 4 | 1 3 3 5 |
| Q868 | 12 | 4 | 4-21 | 4 | 2 2 2 6 |
| Q776 | 24 | 5 | 4-16 | 4 | 1 2 4 5 |
| Q877 | 24 | 6 | 4-22 | 4 | 2 2 3 5 |
| Q867 | 24 | 4 | 4-Z15 | 4 | 1 2 3 6 |
| Q876 | 24 | 5 | 4-18 | 4 | 1 3 3 5 |
| Q788 | 24 | 4 | 4-19 | 4 | 1 3 4 4 |
| Q786 | 24 | 6 | 4-27 | 4 | 2 3 3 4 |
| Q688 | 12 | 6 | 4-24 | 4 | 2 2 4 4 |

Two size-six orbits, six size-twelve orbits and six size-24 orbits yield 228 sets. Distinct rotations counted within the 14 representatives total 52. The four provisional step vocabularies concern semitones, tritone steps, all-even steps and the remaining shapes without semitones. There are four pairs with identical multisets. They are Q777/Q877, Q787/Q786, Q686/Q688 and Q878/Q876. The [independent table check](check-orbits.py) reconstructs these rows from the three step digits and the legal graph, without calling the library. Keep cyclic data for classification. The mode count is different from the number of bass choices, which stays four even for a periodic step pattern.

[Neo-Riemannian P, L and R](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/neo_riemannian/mod.rs) act on major and minor triads. C major maps to C minor, E minor and A minor respectively. These involutions inspired work on four-note transformations. The library restricts the actual PLR API to triads. The $S_4$ assignment space, $D_4$ pairing stabiliser and $C_4$ inversion classes are different actions, as [the dyad proof](02-dyads-and-symmetry.md) explains.

### The graph and its metrics

The [base graph](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/base_space.rs) filters $\binom{12}{4}=495$ quartets to 228 sets admitting a legal traversal. An edge preserves three classes and moves the other by one semitone modulo 12. Its 600 edges give degree sum 1,200, mean degree $100/19$, a single connected component, diameter 8 and a 54-vertex centre. The [finite probe](check-harmony.rs) and [transport experiment](four-returns/transport.rs) compute the numerical results.

- [BFS and distance](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/distance.rs) give the minimum edge count. Eccentricity is the farthest distance from a vertex. Diameter maximises eccentricity, and the centre minimises it.
- [Geodesics](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/geodesics.rs) record **all** shortest parents. For source $s$, initialise $\sigma(s)=1$. Sum parent counts at each subsequent distance. This counts shortest paths without listing them. A candidate $v$ lies on some shortest path when $d(s,v)+d(v,t)=d(s,t)$. Exclude endpoints for strictly intermediate chords.
- [Brandes betweenness](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/centrality.rs) apportions credit over tied paths. For each vertex sum $\sigma_{st}(v)/\sigma_{st}$ over unordered endpoint pairs excluding $v$ and divide by $\binom{227}{2}$. The maximum is approximately 0.045638334. The six Q686 vertices are called saddles. This statistic has a different meaning from the proposed central role of **dyads**.
- [Functional regions](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/functional.rs) assign Summit, Plateau, Slope, Valley, Saddle, Precipice and Narrows and describe Cadence and Departure. These musical interpretations are encoded classifications. They do not constitute a Morse-theoretic construction or listening evidence.

### Assignment and optimisation

Given registered pitches $x,y$, physical displacement costs $\sum_i |x_i-y_i|$. If assignment is free, minimise that sum over permutations of $y$. This distinction matters for a score with named instrumental lines. In one dimension an uncrossing argument proves that matching sorted lists is optimal. For $a\le b$ and $c\le d$,

$$
|a-c|+|b-d|\le |a-d|+|b-c|.
$$

Repeatedly un-cross a matching to reach rank order. The [general routine](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/voice_leading/mod.rs) sorts in $O(n\log n)$. The [four-voice routine](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/voice_leading/min_l1.rs) explicitly compares 24 assignments. For $n>0$ equal masses normalised to total one, this minimum divided by $n$ is the one-dimensional Wasserstein-1 distance. These pitches are on a line. Circular pitch distance would change the problem.

[Top-K Viterbi](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/harmonize/viterbi.rs) treats each melody position as a layer of candidate voicings. For every candidate retain the $K$ smallest sums of previous cost and current assignment distance, with backpointers. End by ranking across the final layer and reconstructing the winners. This is min-plus dynamic programming. Costs are deterministic. Transitions can skip multiple base edges. Equal-cost answers follow the library's colexicographic candidate order. Enumeration allows up to 76 candidates per family at a position before register filtering. A general path routine must preserve the tie rule and the distinct meanings of a voice and a pitch.

### Other mathematics, including inherited modules

A survey confined to `quintal` would miss much of the extraction opportunity. Start the next pass at the [complete library tree](https://github.com/music-comp/mt-rs/tree/0.7.2/crates/mt/src).

| Source areas | Look for reusable operations | Preserve as musical decisions |
|---|---|---|
| note, interval | Euclidean residues, signed coordinates, wrap counts, checked translation, complements | Letter and accidental, staff position, interval quality, scientific octave and MIDI domain |
| scale, chord | Prefix sums of steps, rotations, finite patterns, ordered subsets | Mode, chord quality, naming and legal construction |
| set_class, analysis, harmony | Canonicalisation, incidence, intersections, relative offsets, pattern matching | Forte tables, key and harmonic interpretations |
| counterpoint, figured_bass | Ordered pairs, relative direction, signed differences and interval classes | Species rules, dissonance policy, figures and spelling |
| quartal, quintal, oth | Finite actions, reversal, cyclic maps, graph metrics | OTH legality, preferred representatives, dual spelling, notation |
| voice_leading, harmonize | Assignment costs, bounded dynamic programming, reconstruction | Instrument, melody, register, ranking and output conventions |

These are candidates for inspection, not an attribution of every listed operation to every file. The [library direction](06-library-direction.md) describes how to separate the reusable mathematics while keeping the musical API intact.
