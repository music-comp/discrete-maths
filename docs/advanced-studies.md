# Advanced studies

Use the project from [Getting started](getting-started.md). Each program
stands alone. Replace `src/main.rs` and run `cargo run`. Most finish quietly
when their assertions pass. Try changing one prediction before you run it.

| Musical question | Where to start |
|---|---|
| How many ways can four players split into two duos? | [Permutations](#permutations-acting-on-pairings) |
| Does every voice move the same distance in a scale step? | [Chromatic and scalar steps](#chromatic-and-scalar-steps) |
| How do I measure a move between voicings of one chord? | [Fibre origins](#choose-a-fibre-origin) |
| Can the route to G major change the bass? | [Two routes](#compare-two-routes) |
| What changes when the players return to the first chord? | [Registered returns](#compare-registered-returns) and [Four Returns](https://github.com/music-comp/discrete-maths/tree/release/0.2.x/examples/four_returns) |

## Permutations acting on pairings

Give the four players numbers from 0 to 3. Player 0 has three possible
partners. Each choice determines the other duo. There are 24 ways to
relabel the players, but only six ways to permute those three pairings.
Look for the four relabellings that leave **every** pairing unchanged.
They form the kernel of the action. If we only require the first pairing
to stay fixed, eight relabellings qualify. This is its stabiliser.

```rust
use music_comp_discrete_maths::group::{
    FiniteAction, GroupError, Permutation, PermutationGroup,
};

fn canonical(mut pairs: [[usize; 2]; 2]) -> [[usize; 2]; 2] {
    for pair in &mut pairs {
        pair.sort_unstable();
    }
    pairs.sort_unstable();
    pairs
}

fn main() -> Result<(), GroupError> {
    let pairings = [[[0, 1], [2, 3]], [[0, 2], [1, 3]], [[0, 3], [1, 2]]];
    let generators = [
        Permutation::new(vec![1, 2, 3, 0])?,
        Permutation::new(vec![1, 0, 2, 3])?,
    ];
    let group = PermutationGroup::new(4, &generators, 24)?;
    let action = FiniteAction::new(&group, 3, |g| {
        let images = pairings
            .iter()
            .map(|pairs| {
                let image = canonical(pairs.map(|pair| pair.map(|i| g.images()[i])));
                pairings
                    .iter()
                    .position(|p| *p == image)
                    .expect("a pairing")
            })
            .collect();
        Permutation::new(images).expect("relabeling is bijective")
    })?;

    assert_eq!(group.order(), 24);
    assert_eq!(action.stabilizer(0)?.len(), 8);
    assert_eq!(action.kernel().len(), 4);
    assert_eq!(action.image_size(), 6);
    let reversal = Permutation::new(vec![3, 2, 1, 0])?;
    assert!(action.kernel().contains(&reversal));
    let witness = action.witness(0, 1)?.expect("pairings are connected");
    assert_eq!(action.induced(witness).unwrap().apply(0), Some(1));
    let matches: Vec<_> = action.transporters(0, 1)?.collect();
    assert_eq!(matches.first().copied(), Some(witness));
    let mut images: Vec<_> = matches.iter().map(|g| g.images().to_vec()).collect();
    images.sort();
    assert_eq!(
        images,
        [
            vec![0, 2, 1, 3],
            vec![0, 2, 3, 1],
            vec![1, 3, 0, 2],
            vec![1, 3, 2, 0],
            vec![2, 0, 1, 3],
            vec![2, 0, 3, 1],
            vec![3, 1, 0, 2],
            vec![3, 1, 2, 0],
        ]
    );
    Ok(())
}
```

## Unreachable points

A valid point can lie outside the starting orbit. Compare an empty transporter with an invalid point.

```rust
use music_comp_discrete_maths::group::{
    FiniteAction, GroupError, Permutation, PermutationGroup,
};

fn main() -> Result<(), GroupError> {
    let swap = Permutation::new(vec![1, 0])?;
    let group = PermutationGroup::new(2, std::slice::from_ref(&swap), 2)?;
    let action = FiniteAction::new(&group, 3, |g| {
        let mut images = g.images().to_vec();
        images.push(2);
        Permutation::new(images).unwrap()
    })?;
    assert_eq!(action.transporters(0, 1)?.count(), 1);
    assert_eq!(action.transporters(0, 2)?.count(), 0);
    assert!(matches!(
        action.transporters(0, 3),
        Err(GroupError::PointOutOfRange { .. })
    ));
    Ok(())
}
```

## Chromatic and scalar steps

Compare a semitone shift with a step through a collection. Four scalar steps return each voice an octave higher.

```rust
fn main() {
    use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};

    let collection = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
    let scale = PeriodicScale::new(&collection, 48).unwrap();
    let opening = [48, 55, 62, 69];
    assert_eq!(opening.map(|x| x + 1), [49, 56, 63, 70]); // T₁
    let step = scale.map_voices(scale, &opening, 1, Some(0..=127)).unwrap();
    assert_eq!(
        step.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        [50, 57, 67, 72]
    );
    assert_eq!(
        step.iter().map(|m| m.carry).collect::<Vec<_>>(),
        [0, 0, 0, 1]
    );
    assert_eq!(
        scale
            .map_voices(scale, &opening, 4, None)
            .unwrap()
            .iter()
            .map(|m| m.coordinate)
            .collect::<Vec<_>>(),
        [60, 67, 74, 81]
    );
}
```

## Align two collections

Change the target origin to compare the sounding voices and their carries.

```rust
fn main() {
    use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};

    let a = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
    let b = CyclicSet::new(12, [0, 5, 8, 11]).unwrap();
    let source = PeriodicScale::new(&a, 48).unwrap();
    let at_c = PeriodicScale::new(&b, 48).unwrap();
    let at_b = PeriodicScale::new(&b, 47).unwrap();
    let opening = [48, 55, 62, 69];
    let up = source.map_voices(at_c, &opening, 0, None).unwrap();
    let down = source.map_voices(at_b, &opening, 0, None).unwrap();
    assert_eq!(
        up.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        [48, 56, 65, 71]
    );
    assert_eq!(
        down.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        [47, 53, 60, 68]
    );
    assert_eq!(
        down.iter().map(|m| m.carry).collect::<Vec<_>>(),
        [-1, 0, 0, 0]
    );
    let lower = down.iter().map(|m| m.coordinate).collect::<Vec<_>>();
    let next = at_b.map_voices(at_b, &lower, 1, None).unwrap();
    assert_eq!(
        next.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        [48, 56, 65, 71]
    );
    assert_eq!(
        next.iter().map(|m| m.carry).collect::<Vec<_>>(),
        [1, 0, 0, 0]
    );
}
```

## Cross a period boundary

A forward step and its reverse carry in opposite directions.

```rust
fn main() {
    use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};

    let set = CyclicSet::new(8, [0, 3, 5]).unwrap();
    let scale = PeriodicScale::new(&set, 0).unwrap();
    let forward = scale.shift(5, 1).unwrap();
    let backward = scale.shift(forward.coordinate, -1).unwrap();
    assert_eq!((forward.coordinate, forward.carry), (8, 1));
    assert_eq!((backward.coordinate, backward.carry), (5, -1));
}
```

## Choose a fibre origin

A section selects an origin. A free transitive action lets a group element describe a destination relative to that origin.

```rust
use music_comp_discrete_maths::{
    fibre::{Projection, Torsor},
    finite::CyclicSet,
    group::{FiniteAction, Permutation, PermutationGroup},
    traversal::PeriodicScale,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord = CyclicSet::new(12, [0, 5, 8, 11])?;
    let scale = PeriodicScale::new(&chord, 47)?;
    let down = [47, 53, 60, 68];
    let up = down.map(|v| scale.shift(v, 1).unwrap().coordinate);
    assert_eq!(up, [48, 56, 65, 71]);

    let mut voicings = vec![down];
    for _ in 1..4 {
        let previous = *voicings.last().unwrap();
        voicings.push(previous.map(|v| scale.shift(v, 1).unwrap().coordinate));
    }
    assert_eq!(voicings[1], up);
    let projection = Projection::new(1, vec![0; voicings.len()])?;
    let section = projection.section(&[1])?;
    let cycle = Permutation::new(vec![1, 2, 3, 0])?;
    let group = PermutationGroup::new(4, &[cycle], 4)?;
    let action = FiniteAction::new(&group, 4, Clone::clone)?;
    let torsor = Torsor::new(&projection, 0, &action)?;
    let motion = torsor.relative(section.states()[0], 3)?;
    assert_eq!(torsor.apply(1, motion)?, 3);
    assert_eq!(motion.images()[1], 3);
    assert_eq!(torsor.relative(0, 3)?.images()[0], 3);
    assert_eq!(motion.images()[0], 2);
    assert_eq!(voicings[torsor.apply(1, motion)?], voicings[3]);
    Ok(())
}
```

## Compare two routes

Play C3–E3–G3. Go straight to G major, then try arriving by way of F
major. Each chord has three voicings, numbered by their position in
its list. We choose a rule that exchanges the first two positions on
the F–G edge. The direct path lands on B2–G3–D4. The detour lands on
D3–G3–B3. Both end on G major. The different bass notes follow from
our choice of edge maps.

```rust
use music_comp_discrete_maths::{
    fibre::Projection, graph::Graph, group::Permutation, transport::Connection,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = [[48, 52, 55], [52, 55, 60], [55, 60, 64]];
    let f = [[48, 53, 57], [53, 57, 60], [57, 60, 65]];
    let g = [[47, 55, 62], [50, 55, 59], [55, 59, 62]];
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![0, 0, 0, 1, 1, 1, 2, 2, 2])?;
    let id = Permutation::identity(3);
    let swap = Permutation::new(vec![1, 0, 2])?;
    let connection = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, id.clone()),
            (1, 0, id.clone()),
            (1, 2, swap.clone()),
            (2, 1, swap),
            (0, 2, id.clone()),
            (2, 0, id),
        ],
    )?;
    let indirect = connection.lift(0, &[1, 2])?;
    let direct = connection.lift(0, &[2])?;
    assert_eq!(indirect, [0, 3, 7]);
    assert_eq!(direct, [0, 6]);
    println!(
        "{:?} -> {:?} -> {:?}",
        c[0],
        f[indirect[1] - 3],
        g[indirect[2] - 6]
    );
    println!("{:?} -> {:?}", c[0], g[direct[1] - 6]);
    assert_eq!(g[indirect[2] - 6], [50, 55, 59]);
    assert_eq!(g[direct[1] - 6], [47, 55, 62]);

    // Compare arrivals in G's coordinates, taking direct to indirect.
    let comparison = connection.compare(0, &[1, 2], &[2])?;
    assert_eq!(comparison.images(), [1, 0, 2]);
    let joined = connection.join(0, &[1], 1, &[2])?;
    assert_eq!(joined, connection.walk(0, &[1, 2])?);
    assert_eq!(connection.walk(0, &[1, 0])?, Permutation::identity(3));
    Ok(())
}
```

## Count cycles

A fundamental cycle records signed edge counts. Its boundary vanishes, and its chord coefficient reconstructs the counts.

```rust
use music_comp_discrete_maths::graph::{CycleBasis, Graph};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let basis = CycleBasis::new(&graph, Some(0))?;
    let walk = basis.walk(0)?;
    assert_eq!(walk, [0, 1, 2, 0]); // C → F → G → C
    let counts = basis.counts(walk[0], &walk[1..])?;
    assert_eq!(counts, [1, -1, 1]); // C–F, C–G, F–G
    assert_eq!(basis.boundary(&counts)?, [0, 0, 0]);
    assert_eq!(basis.coordinates(&counts)?, [1]);
    assert_eq!(basis.reconstruct(&[-2])?, [-2, 2, -2]);
    Ok(())
}
```

## Relabel a return

Tree frames make tree edges identities. A return can still exchange ranks, and its holonomy group retains its order.

```rust
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::{CycleBasis, Graph},
    group::Permutation,
    transport::Connection,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (0, 2), (1, 2)])?; // C, F, G
    let projection = Projection::new(3, vec![0, 0, 1, 1, 2, 2])?;
    let id = Permutation::identity(2);
    let swap = Permutation::new(vec![1, 0])?;
    let connection = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, swap.clone()),
            (1, 0, swap),
            (0, 2, id.clone()),
            (2, 0, id),
            (1, 2, Permutation::identity(2)),
            (2, 1, Permutation::identity(2)),
        ],
    )?;
    let basis = CycleBasis::new(&graph, Some(0))?;
    let frames = connection.tree_frames(&basis)?;
    assert_eq!(frames[1].images(), [1, 0]); // Relabel F by exchanging its ranks.
    let flat = connection.reframe(&frames)?;
    let walk = basis.walk(0)?; // C, F, G, C
    let returned = flat.loop_map(walk[0], &walk[1..])?;
    assert_eq!(returned.images(), [1, 0]);
    assert_eq!(connection.holonomy(&basis, 0, 2)?.order(), 2);
    assert_eq!(flat.holonomy(&basis, 0, 2)?.order(), 2);
    Ok(())
}
```

## Search lifted states

A directional policy tracks a register on a triangle. A return to the same base can reach a different complete state.

```rust
use music_comp_discrete_maths::{
    fibre::Projection, graph::Graph, group::Permutation, transport::Connection,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![0, 1, 2])?;
    let connection = Connection::new(
        &graph,
        &projection,
        graph.arcs().map(|(a, b)| (a, b, Permutation::identity(1))),
    )?;
    assert_eq!(connection.shortest_lift(0, 2, 3)?, Some(vec![0, 2]));

    // A directional policy makes a lap increase a caller-defined register.
    let path = connection.shortest_lift_by(
        (0, 0u8),
        (0, 1u8),
        4,
        |_, register| *register <= 1,
        |from, register, to| match (from, to) {
            (0, 1) | (1, 2) => Some(*register),
            (2, 0) => register.checked_add(1),
            _ => None,
        },
    )?;
    assert_eq!(path, Some(vec![(0, 0), (1, 0), (2, 0), (0, 1)]));
    Ok(())
}
```

## Carry an integer around a triangle

Offsets depend on the source rank. Two laps can fix the ranks while increasing the register.

```rust
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::Permutation,
    transport::{Connection, IntegerConnection},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    // The global IDs alternate between the three fibres.
    let projection = Projection::new(3, vec![0, 1, 2, 0, 1, 2])?;
    let id = Permutation::identity(2);
    let swap = Permutation::new(vec![1, 0])?;
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, id.clone()),
            (1, 0, id.clone()),
            (1, 2, id.clone()),
            (2, 1, id),
            (2, 0, swap.clone()),
            (0, 2, swap),
        ],
    )?;
    let lifted = IntegerConnection::new(
        &finite,
        [
            (0, 1, vec![0, 0]),
            (1, 0, vec![0, 0]),
            (1, 2, vec![0, 0]),
            (2, 1, vec![0, 0]),
            (2, 0, vec![0, 1]),
            (0, 2, vec![-1, 0]),
        ],
    )?;
    let lap = lifted.walk(0, &[1, 2, 0])?;
    assert_eq!(lap.permutation().images(), [1, 0]);
    assert_eq!(lap.offsets(), [0, 1]);
    let twice = lap.compose(&lap)?;
    assert_eq!(twice.permutation().images(), [0, 1]);
    assert_eq!(twice.offsets(), [1, 1]);
    assert_eq!(twice.apply(0, 7)?, (0, 8));

    // Traces use global IDs, while maps use local ranks.
    let trace = lifted.trace((0, 7), &[1, 2, 0, 1, 2, 0])?;
    assert_eq!(trace.last(), Some(&(0, 8)));
    let back = lifted.trace((0, 8), &[2, 1, 0, 2, 1, 0])?;
    assert_eq!(back.last(), Some(&(0, 7)));
    assert_eq!(twice.inverse()?.apply(0, 8)?, (0, 7));
    Ok(())
}
```

## Compare registered returns

Four laps restore the finite permutation while shifting the register. Bounded search finds the lifted return, and rebasing changes its coordinates.

```rust
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::{FiniteAction, Permutation, PermutationGroup},
    transport::{Connection, IntegerConnection},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    // Global IDs interleave the fibres. Local rank i at vertex x has ID 3*i+x.
    let projection = Projection::new(3, [0, 1, 2].repeat(4))?;
    let id = Permutation::identity(4);
    let cycle = Permutation::new(vec![1, 2, 3, 0])?;
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, id.clone()),
            (1, 0, id.clone()),
            (1, 2, id.clone()),
            (2, 1, id),
            (2, 0, cycle.clone()),
            (0, 2, cycle.inverse()),
        ],
    )?;
    let lift = IntegerConnection::new(
        &finite,
        [
            (0, 1, vec![0; 4]),
            (1, 0, vec![0; 4]),
            (1, 2, vec![0; 4]),
            (2, 1, vec![0; 4]),
            (2, 0, vec![0, 0, 0, 1]),
            (0, 2, vec![-1, 0, 0, 0]),
        ],
    )?;
    let four_laps = [1, 2, 0].repeat(4);
    let zero = lift.walk(0, &[])?;
    let four = lift.walk(0, &four_laps)?;
    assert_eq!(zero.permutation(), four.permutation());
    assert_eq!(four.offsets(), [1; 4]);
    let comparison = lift.compare(0, &four_laps, &[])?;
    assert_eq!(comparison.apply(0, 0)?, (0, 1));

    // The complete finite transporter from rank 0 to itself contains only
    // the identity in this cyclic action. It cannot distinguish the laps.
    let group = PermutationGroup::new(4, &[cycle], 4)?;
    let action = FiniteAction::new(&group, 4, Clone::clone)?;
    let witnesses: Vec<_> = action.transporters(0, 0)?.collect();
    assert_eq!(witnesses, [&Permutation::identity(4)]);

    let path = lift
        .shortest_lift_by((0, 0), (0, 1), 32, |_, k| (0..=1).contains(&k), |_, _| true)?
        .unwrap();
    assert_eq!(path.len() - 1, 12);
    assert_eq!(path.last(), Some(&(0, 1)));

    // Shift the chosen representative of rank 0 at vertex 0 by two periods.
    let shifts = vec![vec![2, 0, 0, 0], vec![0; 4], vec![0; 4]];
    let rebased = lift.rebase(&shifts)?;
    let (_, k) = rebased.step((0, -2), 1)?;
    assert_eq!(k + shifts[1][0], 0);
    Ok(())
}
```
