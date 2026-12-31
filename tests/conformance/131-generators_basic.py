# archx: dialect=compat, version=1
def count(n):
    i = 0
    while i < n:
        yield i
        i += 1

def pairs():
    yield 10
    yield 20
    yield 30

def empty():
    if False:
        yield 1

g = count(4)
print(next(g), next(g), next(g), next(g))
print(next(g, "done"), next(g, "still"))
print(list(pairs()), list(empty()))
