# archx: dialect=compat, version=1
def best(a, b=10, *args, scale=1, **kw):
    t = a + b + scale
    for x in args:
        t += x
    return t + len(kw)

def show_args(*args):
    print(*args)
    print(*args, sep="-", end="!\n")

xs = [1, 2, 3]
print(best(1), best(1, 2, 3, 4, scale=5, x=6))
print(best(*xs))
d = {"a": 7, "scale": 2, "k": 9}
print(best(**d))
print(best(1, *[2, 3], **{"scale": 4, "z": 5}))
show_args("a", "b", 3)
