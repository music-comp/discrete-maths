# Original README lesson decisions

The source is the [README at 39fe0a5](https://github.com/music-comp/discrete-maths/blob/39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b/README.md). Line numbers identify each original fence. The advanced studies are linked from the README and included in the package. API contracts and edge cases stay with their definitions.

| Original heading and fence | Learning goal | Destination and decision |
|---|---|---|
| Finite choices and tied maxima, 19 | Count row incidence and retain tied maxima | `choice` contracts and `tests/choice.rs`; remove inline assertions. |
| Notes in order and as a set, 42 | Compare ordered fifths and sorted cyclic gaps | `cyclic` rustdoc and the getting-started cycle; retain the gap distinction in `forward_gap` and `cyclic_gaps`. |
| A rhythm on sixteen pulses, 56 | Reconstruct a rotated traversal | `points_from_gaps` rustdoc gives the pulse example. |
| Exclusive starts and rotations, 71 | Compute checked exclusive starts and overflow | `sequence::exclusive_prefix_sums` contract and `tests/sequence.rs`. |
| Exclusive starts and rotations, 84 | Deduplicate rotated words | Standard slice rotation and `BTreeSet` suffice; retain the distinction in the historical README, omit a crate lesson. |
| Zero distance and a complete turn, 105 | Distinguish zero distance from a positive full gap | `forward_distance` and `forward_gap` rustdoc. |
| Signed translation and carry, 122 | Track signed period crossings | Getting-started guide and `translate_with_carry` rustdoc. |
| Signed translation and carry, 134 | Separate written octave and sounding register | `translate_with_carry` rustdoc spelling examples. |
| Finite sets on a circle, 151 | Translate, reflect and find containing templates | `finite` contracts and `tests/finite.rs`; preserve the set and period distinctions there. |
| Enumerating and exchanging points, 181 | Count subsets and identify one exchange | `finite` contracts and `tests/finite.rs`. |
| Ordered traversals, 195 | Integrate and difference an ordered word | `traversal` contracts and `tests/traversal.rs`. |
| Directed full visits and ordered lifts, 209 | Find directed visits without collecting all paths | `DirectedPaths` contract and traversal tests. |
| Directed full visits and ordered lifts, 220 | Lift ordered coordinates and project residues | `geometry` contracts and `tests/geometry.rs`. |
| Indexed graphs, 236 | Inspect neighbours, distances and shortest paths | `graph` contracts and `tests/graph.rs`. |
| Indexed graphs, 252 | Restrict a graph and find separators | `Graph::induced_subgraph` and separator contracts, with `tests/induced.rs`. |
| Assignment and ranked routes, 285 | Compare positional and optimal pairing and rank routes | `optimisation` rustdoc and `tests/optimisation.rs`. |
| Finite frames and cyclic positions, 310 | Partition a finite frame and enumerate cyclic orbits | `finite_groups` and `index_orbits` contracts and tests. |
| Signed distances and finite actions, 327 | Choose half-turn sign and compose partial operations | `centred_distance` rustdoc and `finite` contracts and tests. |
| Computing symmetries of dyad pairings, 348 | Distinguish relabelings, induced maps, stabilizers and kernels | Advanced studies, Permutations acting on pairings. |
| Computing symmetries of dyad pairings, 403 | Distinguish unreachable and invalid action points | Advanced studies, Unreachable points. |
| Chromatic and scalar motion, 448 | Compare fixed semitone motion and collection steps | Advanced studies, Chromatic and scalar steps. |
| Choosing an alignment, 471 | Compare target origins and voice carries | Advanced studies, Align two collections. |
| Choosing an alignment, 494 | Cross a period in both directions | Advanced studies, Cross a period boundary. |
| Choosing an origin above a chord, 528 | Describe a fibre state relative to a section | Advanced studies, Choose a fibre origin. |
| Two routes to G major, 584 | Compare direct and indirect rank transport | Advanced studies, Compare two routes. Four Returns provides the larger recorded application. |
| Counting returns along a chord map, 636 | Recover signed edge counts from cycle coordinates | Advanced studies, Count cycles. |
| Relabelling a return, 664 | See tree frames and invariant holonomy | Advanced studies, Relabel a return. |
| Find a shortest lifted route, 705 | Search complete states and distinguish a search limit | Advanced studies, Search lifted states. |
| Four Returns, 744 | Replay the recorded walk and check the graph | Link to `examples/four_returns`, run `cargo run --example four_returns` from a checkout. Preserve its catalogue and score assets. |
| Carry an integer around a triangle, 816 | Track rank-dependent integer offsets across laps | Advanced studies, Carry an integer around a triangle. |
| Compare and find a registered return, 867 | Compare four laps, search and rebase | Advanced studies, Compare registered returns. |
| Positive multiples and exact ratios, 947 | Contrast floating products with exact octave reduction | `ratio` rustdoc and `tests/ratios.rs`. |
| Logarithmic distances and equal divisions, 973 | Find the closest represented logarithmic level | `logarithmic` rustdoc and `tests/logarithmic.rs`. |
| Explicit periodic grids, 1001 | Locate a degree and signed period in an unequal grid | `PeriodicGrid` rustdoc and `tests/logarithmic.rs`. |

The historical README also contains explanatory prose between fences. Its longer algorithm and complexity details belong with the corresponding API contracts. Attribution remains in `NOTICE.md`, including the historical witnesses. The original MIT notice is preserved there.
