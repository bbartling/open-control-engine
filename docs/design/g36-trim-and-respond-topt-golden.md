# G36 TrimAndRespond 9.5 vs 9.6 at t = 2160 s and OptimalStart negative start

## TrimAndRespond respond step at t = 2160 s

On the standalone `trim_and_respond_have_hol_false` fixture, with five requests at t = 2160 s and
the device delay elapsed, the previous setpoint is 10.1 at t = 2100 s (both references agree).

The pinned `Buildings/Controls/OBC/ASHRAE/G36/Generic/TrimAndRespond.mo` graph forms
`add2 = triAmo + clamped_respond` and applies it whenever requests exceed `numIgnReq`. G36 prose
describes trim **and** respond in the same sample. With `triAmo = 0.1`, `numIgnReq = 2`, and five
requests, the graph value is 10.1 + 0.1 + (5 − 2)·(−0.2) = **9.6**.

The OCE golden-gen reference and engine output at 2160 s are **9.5** (respond contribution only, no
trim on that step). OpenModelica **1.27.2** execution on the flattened fixture graph reproduces OCE
**9.5**, not 9.6. Treat this as an OCE/graph execution choice pinned by the determinism golden and
OMC cross-check, not as a loader or fixture typo. The hand-derived golden-gen rule text in
`setpoint.prov.json` still narrates the trim+respond sum (9.6 at 2280 s in the prose timeline);
the committed CSV matches the engine at 9.5 through 2220 s.

## OptimalStart negative simulation start

The same OptimalStart cooling fixture matches LBNL **101/101** when the validation plant starts at
t = 0. With t₀ = −691200 s (cooling) or t₀ = −172800 s (heating), `tOpt` diverges while `optOn`
largely tracks (37/101 and 67/101 respectively on `tOpt`, 98/101 and 99/101 on `optOn` in the
2026-12-01 parity pass). Misses cluster where `tOpt` remains at `tOptMax` after Dymola has left the
cap. Investigation targets: `CDL.Logical.Pre` under HostTick vs Modelica event iteration, and
discrete sample origin with t ≪ 0. Conformance tests record the baseline match counts without
failing CI on the incomplete `tOpt` oracle until semantics are fixed or registered as known
divergence.