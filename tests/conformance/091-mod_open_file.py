# archx: dialect=compat, version=1
# conformance: xfail [E0502] the Python `open()` builtin is not implemented; use `std.fs` file APIs
open('archx_probe.txt', 'w')
print('written')
