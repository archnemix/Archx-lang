# archx: dialect=compat, version=1
def f(a, b=2):
    return a + b

dok = {"b": 4}
print(f(1, **dok))
ddup = {"a": 9}
try:
    print(f(1, **ddup))
except TypeError:
    print("dup")
dun = {"z": 1}
try:
    print(f(1, **dun))
except TypeError:
    print("unexpected")
xs = []
try:
    print(f(*xs))
except TypeError:
    print("missing")
d1 = {"x": 1}
d2 = {"y": 2}
print(sorted([d1["x"] + d2["y"]]))
