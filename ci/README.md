<!-- Directory overview for `ci/`: the only place CI writes its results; inputs are the trigger file and the workflow. -->

# `ci/`

Results of GitHub Actions runs, committed back by the workflow (`.github/workflows/ci.yml`).

- `trigger` — touch this file (change its content) to start a run.
- Results are written here by the workflow; nothing is kept only as an Actions artifact.

Earlier result folders were removed on 2027-01-02 to keep this directory clean.
