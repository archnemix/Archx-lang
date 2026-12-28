# archx: dialect=compat, version=1
def sq(x: int) -> int:
    return x * x

def apply(f, x):
    return f(x)

def apply_twice(f, x):
    return f(f(x))

print(sq(4))
f = sq
print(f(4), f(5))
print(apply(sq, 5))
print(apply(lambda x: x + 1, 4))
print(apply_twice(lambda x: x * 2, 3))
g = lambda x: x + 10
print(g(1))
g = sq
print(g(3))
