# archx: dialect=compat, version=1
# conformance: xfail [E0507] Python's `os` module is not bundled; use `std.fs`/`std.sys` where available
import os
print(os.path.sep == '/' or True)
