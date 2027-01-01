# archx: dialect=compat, version=1
# conformance: xfail [E0402] deliberate contract: `std.sys.argv()` is the Archx API; Python's `sys.argv` list attribute is intentionally unsupported
import sys
print(len(sys.argv) > 0)
