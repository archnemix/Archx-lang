# archx: dialect=compat, version=1
# conformance: xfail [C0001] deliberate contract (AX-060): `type(x)` prints the bare Archx type name (`int`), not CPython's `<class 'int'>`
print(type(1), type(1.0), type('s'), type([]), type({}), type(True))
