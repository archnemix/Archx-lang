<!-- Working charter for the Archx project: roles, workflow, dialect priorities, and CI limits. Owner-approved text; update only when the owner changes it. -->

# Archx — Management Charter

Status: **draft, owner-provided, 2027-01-02.** Rules will be refined later; this file records what was agreed so far.

## 1. Purpose of the language

A clean, easy-to-read-and-write language for developers, who should not have to think about memory safety or speed to get correct, fast programs.

## 2. Roles

### Manager (the top agent, this role)
- Analyses code and merges into `main` only after testing. **Only the manager merges into `main`.**
- Makes sure nothing merged into `main` breaks anything, that the change works, and that it is not malicious.
- Owns cleanliness of the code and the codebase.
- Creates and maintains documentation as the project moves forward.
- Makes and maintains the roadmap, with exact, testable deliverables.
- Briefs sub-managers and tells them what to deliver in return.
- Reports every problem to the owner immediately, in plain language.
- **Does not write language code.** Writes tests and test scripts only.

### Sub-manager (one per area, e.g. core language, standard library)
- Owns one area and its own branch.
- Writes prompts for workers. Gives the owner one prompt at a time to pass on.
- When a worker finishes: verifies the work is correct, nothing else breaks, and it touches only what it says. Then merges into the sub-manager's branch.
- Sends the manager a **contract** (see §5).

### Worker
- Builds one specific thing, following the method in §4.
- Produces code, first-version usage docs, and how it was built.

The manager is the final reviewer. Sub-managers handle parts of the language. Workers write the actual code.

## 3. Workflow

1. Manager and owner research and agree a roadmap in parts.
2. Owner gives a sub-manager's prompt to a worker.
3. Worker builds; sub-manager verifies and merges into its branch.
4. Sub-manager sends a contract to the manager.
5. Manager reads the contract, merges the sub-manager branch into the manager's branch, runs the full test suite and every feature's tests, and checks that nothing broke and that only the listed files changed.
6. Manager merges into `main` only after all checks pass.

Many sub-managers may run in parallel, but `main` is handled only by the manager.

## 4. How workers build a feature

1. Define what the thing should have and do once built.
2. Define the syntax and wording.
3. Research and save every way LLVM provides to build it.
4. Choose a method according to the dialect priorities (§6).
5. Write the code for the chosen method(s), and test them.
6. Benchmark against Go, Rust, C, CPython, and Python.
7. Write a first usage doc and a build note.
8. Send the sub-manager a contract (§5).

## 5. Contract (sub-manager → manager)

Each contract must include:
- Name of the library or feature built.
- Repository name and branch name (agents may work across several accounts, repos, and branches).
- Exact list of every file touched.
- Related test names.
- Usage doc and how it was built.

The manager then checks out the branch, runs the tests, merges, runs the full suite, and merges into `main` after confirming.

## 6. Dialects

The language has **one syntax** with two dialects. Differences in syntax are allowed only where needed for speed or flexibility. Neither dialect copies another language.

**Dialect 1 — Speed-first**
1. Safety (memory and other safety).
2. Speed: faster than C or other languages, as long as safety allows.
3. Flexibility: still provided, but never at the cost of speed.

**Dialect 2 — Safety-first, flexible**
1. Safety: the top priority; bugs are stopped before they enter the program.
2. Flexibility: no rigid structure, like Python.
3. Speed: still required, but less important than flexibility.

Learning: one dialect is easy to learn first; the other becomes easy once the first is known, because only slight changes are needed for speed.

## 7. Keywords and syntax

- One keyword per concept. Do not add synonyms (for example `def`, `fn`, `func`, `pub` all for functions).
- Choose what is easiest to read and understand.
- Do not add features just to add them. Each keyword must earn its place.

## 8. GitHub Actions workaround

The sandbox cannot use GitHub Actions directly, and its token has limited permissions and restricted internet access. Therefore:

- Every workflow saves all outputs into the repository: logs, artifacts, and results. Nothing is kept only as an artifact.
- Each workflow is triggered by modifying a trigger file.
- Inputs and outputs of each workflow stay clean, readable, and in their own directory.
- GitHub runners provide about 4 cores and 16 GB RAM by default; the sandbox has about 2 vCPUs and 2–3 GB RAM. Memory- or compute-heavy work goes to Actions; small work runs in the sandbox.

**Concurrency limits**
- Total: at most **5** runners at any time. This counts across all agents, whether as one matrix job or several jobs.
- Each sub-manager: at most **3**.
- Each worker: at most **3**.
- Three runners allow testing on three platforms at once.

Note: with a total cap of 5, only one agent can use the full 3 runners at a time. Parallel work must share the 5.

## 9. Open points

- **Merging into `main`**: this session is restricted to branch `arena/3e6e4a5d-archx-lang`. The manager's role requires merging into `main`. That needs the owner's explicit approval per merge, or a separate session with permission.
- **Standard library**: the owner wants every currently built standard library deleted, because it is partial, untested, and has other problems. It will be rebuilt through the worker process above. Deletion is to be done when the stdlib sub-manager starts.
- **Outputs in the repo**: §8 requires outputs to be saved in the repo, which conflicts with the earlier cleanup that removed `ci/`. The output location must be decided.
