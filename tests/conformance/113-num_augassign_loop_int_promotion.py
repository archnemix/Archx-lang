# archx: dialect=compat, version=1
# conformance: xfail [E0402] `+=` with a float right-hand side on an int bound before the loop is a compile error (E0402): the promotion cannot be applied per-iteration, so Archx rejects it and asks for an explicit float binding (`s = 0.0`)
s = 0
for x in [1.5, 2.5]:
    s += x
print(s)
