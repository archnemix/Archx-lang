<!-- Directory overview for `tests/leakcheck/`: the C live-block tracker used by the leak-gate test. -->

# `tests/leakcheck/`

`leakcheck.c` is the dependency-free allocator wrapper that `tests/cli.rs` (`leakcheck_tracker_reports_leaks`) links against an Archx-emitted module to prove that a leaked block is reported.
