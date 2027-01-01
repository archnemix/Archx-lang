# archx: dialect=compat, version=1
# conformance: xfail [E0502] deliberate contract: `open()` is not bundled; use `std.fs` file APIs
open('archx_probe.txt', 'w')
print('written')
