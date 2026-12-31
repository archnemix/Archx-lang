# archx: dialect=compat, version=1
# conformance: xfail [E0402] Python's `sys.argv` list attribute is not the Archx API (`std.sys.argv()` is a function); attribute access resolves to that function value
import sys
print(len(sys.argv) > 0)
