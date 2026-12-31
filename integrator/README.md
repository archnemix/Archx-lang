<!-- Access policy for the integrator agent's working folder. -->

# `integrator/` — Main (Integrator) AI Working Folder

**This folder belongs to the main/integrator AI only** (the agent owning branch
`arena/2980ada0-archx-lang`, see [`docs/MULTI_AGENT_WORKFLOW.md`](../docs/MULTI_AGENT_WORKFLOW.md)).

Rules for everyone else:

- **Builder AIs and any other agent: do not touch this folder.** Do not edit, move, rename,
  delete, or commit files here — not even to "fix" or tidy them. If the integrator wants your
  input on something here, they will copy the relevant part into your handoff prompt.
- Reading is allowed only when the integrator or the repo owner explicitly points you at a
  file. When not pointed here, ignore this folder entirely.
- The owner may ask the integrator to share/deriving anything from here at any time.

What lives here:

| File | Purpose |
|---|---|
| [`ROADMAP.md`](ROADMAP.md) | The integrator's own roadmap: every implemented feature inventoried, manual-test checklists, user-docs plan, and the optimisation queue — worked subsystem by subsystem. |
| `manual-tests/` | Manual test programs (`.archx.lang` + expected output) written by the integrator while personally verifying each feature behaves as documented. Promoted into the real test suites (`tests/`) once verified. |

Everything here is committed and pushed with the integrator branch, like the rest of the repo.
