# archx: dialect=compat, version=1
# conformance: xfail [E0507] deliberate contract: `os` is not bundled; use `std.fs`/`std.sys` instead
import os
print(os.path.sep == '/' or True)
