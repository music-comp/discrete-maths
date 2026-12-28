# Project05 · CDC retrospective

28 December 2026 · Sol, assigned CDC (`sol5accept`) · Edited for readability by the coordinator. This covers planning `24ff72e` through my review of release `5b3152b` and D3 `7b48ba9`. I read the three child retrospectives and independently ran the new client in both profiles of both package and compiler pairs. The coordinator and fresh reviewer report the wider checks separately.

All three arcs suggested controls that distinguish plausible wrong implementations. Arc01 identified why two ranks cannot settle product order. Arc02 recommended applying a noncommuting comparison to an actual arrival. Arc03 separated allowed overflow from blocked moves and finite goals from registered goals. In the new client the three-rank comparison consumes B’s arrival, and the same checked step drives registered search. The witness passes through its induced action to the goal’s fibre.

My first review found generic `is_err` assertions and a separate overflowing step insufficient. CC added exact errors and paired a permitted overflowing move with the blocked case in search. These changes strengthened the client. My own TL14 probe initially failed to compile because of an ambiguous integer literal. I specified `i32` and all four compiler and profile combinations passed. Neither issue required a production change.

The two actual callers clarified DM-09. Exact origin alignment and relative carry differ from fixed-anchor floating-point realisation and absolute periods. Both use Euclidean division. The portable probe lets us check this distinction on the two selected revisions.

Keep the final client digest, run the minimum compiler early as CC did here, and carry the exact-error and noncommuting controls into Project11. Repeat both periodic checks when acoustics and the release share a revision. This single review cannot establish the effectiveness of the workflow in general.
