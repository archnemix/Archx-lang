# archx: dialect=compat, version=1
def echo():
    x = yield "ready"
    print("got", x)
    y = yield from relay()
    print("relay", y)
    yield x

def relay():
    a = yield 5
    yield a + 1
    return "ret"

def fib():
    a = 0
    b = 1
    while True:
        yield a
        a, b = b, a + b

g = echo()
print(next(g))
print(g.send(42))
print(g.send(7))
print(g.__next__())
print(next(g, "end"))
print(next(g, "end2"))
f = fib()
out = []
i = 0
while i < 8:
    out.append(next(f))
    i += 1
print(out)
