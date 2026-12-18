# S20 · Aperture as level of detail

See [comparative research and proposed trials](foveation.md) for Ocelot's
measured failure cases and how other systems choose detail upstream.

The same production can be encountered as a single readiness decision, a cue
graph, a signal path or a sequence of samples. Each aperture induces a level
of detail (LOD): which distinctions survive for this participant, purpose and
moment? Detail has several independent dimensions. A smaller field of interest
can require finer resolution within it.

The SDK's [limiting aperture](https://github.com/ozmalabs/ozma-sdk/blob/ab90466/spec/prose/core/fabric-assurance.md)
bounds perception, disclosure, authority, guarantees and execution. Within
those bounds the host may present less, provided it preserves the distinctions
required for the current decision. Graphic Equalisation supplies that test.
If no permitted representation suffices, withhold the decision or action.

## One fault, four views

Use the [concert reveal](production.md). A required vocal path has lost clock
lock. Keep the patch private to audio staff. Authorise the coordinator to
publish a scoped readiness result without disclosing the patch.

| Participant and decision | Detail required | Detail that can stay outside the view |
|---|---|---|
| Director: keep rehearsing? | Reveal blocked, audio owner, freshness | Device identity and sample trace |
| Stage manager: issue GO? | Inhibited cue, affected occurrence, required clearance | Unrelated tracks and private patch |
| Engineer: locate the fault? | One route, clock domain, discontinuity and sample offsets | The rest of the show and its creative assets |
| Audience: follow the performance? | Approved program and relevant access information | Backstage readiness and diagnostic data |

The engineer sees less of the production than the director and more of one
signal. Neither view is globally more detailed. Moving closer to the stage,
zooming or opening an inspector can request detail; none confers a grant.

## Acceptance walk

1. Compare a healthy path, a failed path and an expired observation. Only the
   first can satisfy the readiness prerequisite. Distinguish a known fault from
   missing evidence where the operator's recovery action differs. Readiness
   alone never grants GO.
2. Zoom from show to cue to route. Preserve subject, occurrence and revision.
   Fetch newly relevant dependencies only. Do not send hidden patch details to
   the director's client for local filtering. A summary needs its own disclosure
   permission; derive it at an authorised source.
3. Narrow the engineer's grant mid-inspection. Stop updates, invalidate affected
   views and recheck pending operations at execution. Retain separately allowed
   readiness evidence while valid. No automatic fallback to an unrestricted view.
4. Add 10,000 unrelated scene objects. With aperture and dependencies fixed,
   compare graph visits, bytes and latency against a declared budget. Then
   change the hidden clock source. The authorised summary must still invalidate.
5. Repeat for a distant stage arch. A coarse mesh may suffice for framing. A
   clearance decision needs registered measurements and uncertainty even when
   the arch occupies one pixel. Substituting visual detail cannot establish fit.

**Review question:** can the existing aperture, evidence, interface intent and
translation records explain each retained or omitted distinction and its cost?
The production owner defines the decision, the authority enforces disclosure,
and the host selects a sufficient representation. Test these responsibilities
before proposing a new LOD field. No runtime performance claim is made.
