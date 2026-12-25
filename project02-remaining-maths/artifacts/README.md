# When a chord is an edge

*Project02 research · discrete-maths · 25 December 2026*

[What remains in mt-rs](remaining-maths.md) · [Rust verifier](dyad-graph.rs) · [Replay](replay.sh) · [Expected output](expected.txt) · [Earlier dyad study](../../artifacts/02-dyads-and-symmetry.md)

## Read the dyad studies

1. [Dyadic reading frames in Open Tone Harmony](dyadic-reading-frames.md) develops the three agreed propositions, the overlap bound, harmony across time, two pure hexagons and the vertical and horizontal readings of Duncan’s woodwind sextet.
2. [DyadSpace as a first-class representation](dyad-space.md) describes the proposed mt-rs API and the decomposition of 600 moves into 30 fixed-dyad graphs. [Rust experiment](fixed-dyad.rs) · [All eight paths and connectivity test](fixed-dyad.txt).
3. [How long can a harmony take to come into existence?](how-long.md) gives the compositional exercise, a six-bar duet and two listening studies. [Rust check of frames, landmarks and event pairs](reading-frames.rs) · [Output](reading-frames.txt).

## Two fifths and a missing pair

Play **C G D A**, then **D A E B**. You can leave D and A sounding throughout. The first chord contributes C G, the second contributes E B. Put those two outside pairs together and you have the two fifths that anchored Duncan McGreggor’s woodwind sextet.

Now ask two different questions.

1. Can a single formal dyad connect these two parent chords? Yes. D A does.
2. Can the first parent become the second by moving one voice a semitone? No. Two pitch classes have changed.

This difference explains how a chord can be an edge in one graph and a vertex in another. **Every legal one-semitone OTH move preserves one whole formal dyad.** The converse fails, even for these two pure quintal chords.

## Three graphs, one chord vocabulary

Use pitch classes with C = 0. For a legal four-note set, put the classes in circular chromatic order $u,v,w,x$. Its two formal dyads pair opposite *positions* on that circle, $\{u,w\}$ and $\{v,x\}$. Opposite positions need not be a tritone apart. The partition survives a change of starting point. For C G D A the sorted list is C D G A, so the pairs are C G and D A.

The [earlier study](../../artifacts/02-dyads-and-symmetry.md#make-the-dyads-the-vertices) established this pairing, constructed the dyad graph and counted the possible sources of the sextet’s fifths. It left the relationship to one-semitone motion open. The new check compares every pair of legal chords and reproduces the complete ordered lineage search through the graph API.

| Graph | What a vertex represents | What an edge means | Vertices | Edges |
|---|---|---|---:|---:|
| Dyad graph $D$ | One unordered formal dyad | The two dyads form a legal chord in its formal pairing | 30 | 228 |
| Line graph $L(D)$ | One edge of $D$, hence one legal chord | Two distinct chords share a formal dyad | 228 | 3,294 |
| OTH base graph $B$ | One legal four-class chord | Three common pitch classes, with the remaining voice moving a semitone | 228 | 600 |

In $D$, the union of the endpoints recovers the chord. Every legal set has one formal partition, and two different sets cannot have the same union. This gives the bijection $E(D)\cong V(B)$, including sets with multiple generating stacks. Pitch spelling, register, ordering within a dyad and choice of bass all require additional information.

~~~text
Dyad graph D          [C G] ── C⟨5⟩ ── [D A] ── D⟨5⟩ ── [E B]

Line graph L(D)              C⟨5⟩ ───────────── D⟨5⟩
                                  shared D A

Base graph B                 C⟨5⟩               D⟨5⟩
                                no direct edge
~~~

### Why the inclusion holds

Suppose two legal chords are adjacent in $B$. Move the changed point one semitone into the vacant neighbouring pitch class. No point can pass another on the pitch-class circle. This remains true across B and C, where sorting from zero can rotate the list. The opposite-rank pairing therefore travels with the four points. The moved point belongs to one pair. The other pair survives intact.

So these two chords are incident edges in $D$, hence adjacent vertices in $L(D)$. The opening example proves the inclusion is strict. Under the vertex identification above,

$$
\boxed{V(B)=V(L(D)),\qquad E(B)\subsetneq E(L(D)).}
$$

Equivalently, $B$ is a **proper spanning subgraph** of $L(D)$. For an exact reconstruction, write two incident dyad edges as $H-X$ and $H-Y$. Keep their line-graph edge precisely when $X$ and $Y$ share one pitch class and their two unmatched classes are a semitone apart modulo 12. This is the base adjacency rule applied to the two moving dyads. For example, C G ∣ D A becomes C G ∣ D B♭ by moving A to B♭. Both chords are legal, with successive stack gaps 7,7,7 and 7,7,8.

### Counting two ways

| Dyad interval class | Vertices | Degree | Pairs of incident edges |
|---|---:|---:|---:|
| 4 | 12 | 13 | 936 |
| 5 | 12 | 16 | 1,440 |
| 6 | 6 | 18 | 918 |
| Total | **30** | | **3,294** |

The degree sum is 456, twice the 228 edges. Each dyad of degree $d$ supplies $\binom{d}{2}$ incident edge pairs. Distinct edges of this simple graph share at most one endpoint, so the last column needs no correction for double counting.

The Rust verifier also examines $\binom{228}{2}=25{,}878$ unordered pairs of chords directly. It counts 3,294 pairs sharing a dyad, 600 accepted by [mt-rs adjacency](https://github.com/music-comp/mt-rs/blob/e0481968d9b093d381e169a0305c89e002a05259/crates/mt/src/quintal/base_space.rs#L25), and **600 satisfying both**. The 2,694 additional line-graph edges preserve a dyad without qualifying as one OTH move.

## Two borrowed dyads and their possible parents

Take $X=$ E B and $Y=$ C G. A lineage is a two-edge walk $X-H-Y$ in $D$. The common neighbour $H$ completes each dyad to a formal chord. Removing $H$ from both parents leaves the borrowed pair. In this example their union gives the pitch classes of Cmaj7. That collection falls outside the 228 legal OTH sets.

Here are all seven possibilities in the order returned by the library. Each parent symbol denotes the selected quintal traversal. The middle dyad is unordered. Sharps label pitch classes consistently with the verifier.

| Shared dyad | Parent of E B | Parent of C G | Pure parents |
|---|---|---|---:|
| **D A** | **D⟨5⟩** | **C⟨5⟩** | **2** |
| C♯ G♯ | C♯⟨5 ♯3 ♯4⟩ | C⟨5 ♭3 ♭4⟩ | 0 |
| C♯ A | C♯⟨5 ♯2 ♯3 ♯4⟩ | C⟨5 ♭3⟩ | 0 |
| D G♯ | D⟨5 ♭2⟩ | C⟨5 ♭4⟩ | 0 |
| D A♯ | D⟨5 ♯2⟩ | C⟨5 ♯4⟩ | 0 |
| D♯ A | D♯⟨5 ♭2 ♭3 ♭4⟩ | C⟨5 ♯3⟩ | 0 |
| D♯ A♯ | D♯⟨5 ♭3 ♭4⟩ | C⟨5 ♯3 ♯4⟩ | 0 |

Only D A yields two unaltered fifth stacks. This identifies a possible derivation. The composer’s choice to borrow dyads independently leaves room for other sources. The table makes no claim about what the listener hears.

### The complete comparison

Each pitch class has five potential dyad partners at directed distances 4 through 8. Among the 30 unordered dyads, $\binom{30}{2}-12\binom{5}{2}=315$ unordered pairs have no pitch in common. The earlier study divides these into 228 formal pairings, 48 alternative pairings of legal sets and 39 unions outside the catalogue.

The probe takes both orders of those pairs. For each endpoint it uses ascending pitch-class order and the library’s default spelling. It calls [Graph::two_step_walks](https://github.com/music-comp/discrete-maths/blob/2f32bf25ec4bca03190626ffd6351d9b56ad703f/src/graph.rs#L158) and selects walks ending at the second dyad. For each middle dyad it looks up both parent symbols, counts pure fifth stacks and orders the answers by decreasing purity, then increasing middle pair. It compares the **entire ordered list**, including both symbols, against [DyadPair::lineages](https://github.com/music-comp/mt-rs/blob/e0481968d9b093d381e169a0305c89e002a05259/crates/mt/src/oth/dyad.rs#L193).

| Observed across this catalogue | Count |
|---|---:|
| Ordered disjoint endpoint pairs | 630 |
| Ordered lineage records across those pairs | 4,260 |
| Pairs with no common neighbour | 0 |
| Ordered list mismatches | 0 |

Thus **every disjoint pair in this catalogue has a common neighbour**, even when its union admits no OTH stack. This finite result concerns the 30 formal dyad vertices. It says nothing about arbitrary intervals, every spelling or every register. Count a reversed endpoint pair separately. A two-step walk can matter even where a direct edge exists, so a shortest-path query alone would miss valid answers.

The probe shares the library’s catalogue, canonical stack selection and symbol conversion. It independently computes the adjacency overlap and reconstructs the lineage query through the general graph API. The [mt-rs regression](https://github.com/music-comp/mt-rs/blob/e0481968d9b093d381e169a0305c89e002a05259/crates/mt/tests/oth/dyads.rs#L132) provides a complementary check by deriving pairs from actual stacks instead of opposite ranks.

## Reproduce the result

The [Rust file](dyad-graph.rs) is the original combined probe formatted with rustfmt. The [transcript](expected.txt) came from the original executable. The assertions catch differences in lineage contents and order. The [replay script](replay.sh) also compares every printed count and the seven sextet readings with the transcript.

Use Bash, Git, tar, diff, Cargo and rustc. Both local repositories must contain the commits below. Their checked-out branches can differ. From the planning worktree root, with the usual sibling clones, run

~~~bash
cd project02-remaining-maths/artifacts
dm="$HOME/lab/music-comp/discrete-maths"
mt="$HOME/lab/music-comp/mt-rs"
bash replay.sh "$dm" "$mt"
~~~

The script exports immutable trees into a fresh temporary directory, builds the locked mt-rs library with a private Cargo override for the unpublished provider, compiles the probe and retains the observed output in the printed directory. It fetches registry dependencies by default. An existing complete Cargo cache can seed a private offline run.

~~~bash
REPLAY_CACHE="$HOME/.cargo" RUSTUP_TOOLCHAIN=stable bash replay.sh "$dm" "$mt"
~~~

| Input | Revision |
|---|---|
| [discrete-maths](https://github.com/music-comp/discrete-maths/tree/2f32bf25ec4bca03190626ffd6351d9b56ad703f) | 2f32bf25ec4bca03190626ffd6351d9b56ad703f |
| [mt-rs](https://github.com/music-comp/mt-rs/tree/e0481968d9b093d381e169a0305c89e002a05259) | e0481968d9b093d381e169a0305c89e002a05259 |

On 25 December 2026, Rust 1.95.0 stable with a copied offline cache and Rust 1.91.0 with a fresh home both reproduced the full transcript. This is a local research replay. No library API or production code changed.

The same replay now compiles all three probes with warnings treated as errors. It compares each transcript byte for byte and stops on any disagreement. [fixed-dyad.rs](fixed-dyad.rs) preserves the original fixed-pair exploration formatted with rustfmt. Its [output](fixed-dyad.txt) lists sorted pitch classes with C = 0 and includes the endpoints in the isolation test. [reading-frames.rs](reading-frames.rs) checks the new examples against the same pinned catalogue. Its [output](reading-frames.txt) numbers the six musical events from 1. The extended replay passed locally with Rust 1.91.0 using a private offline cache.
