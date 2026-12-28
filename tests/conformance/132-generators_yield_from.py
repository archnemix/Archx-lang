# archx: dialect=compat, version=1
def leaf(n):
    i = 0
    while i < n:
        yield i
        i += 1

def mid(n):
    yield - 1
    yield from leaf(n)
    yield - 2

def top(n):
    yield 100
    yield from mid(n)
    yield 200

def with_return():
    v = yield from sub()
    yield v * 2
    return v + 1

def sub():
    yield 1
    yield 2
    return 42

def literals():
    yield from [1, 2]
    yield from "ab"
    yield from {"k"}
    yield from range(3)

print(list(top(3)))
print(list(with_return()))
print(list(literals()))
print(sum(top(4)))
