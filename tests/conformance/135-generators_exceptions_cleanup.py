# archx: dialect=compat, version=1
def boom():
    yield 1
    raise ValueError("bad")

def catches_inside():
    try:
        yield 1
        raise ValueError("inner")
    except ValueError:
        yield 2
    yield 3

def cleanup():
    try:
        yield "a"
        yield "b"
    finally:
        print("cleanup-done")

def sub_boom():
    yield 10
    raise RuntimeError("subfail")

def outer_boom():
    yield - 1
    yield from sub_boom()

def ret_finally():
    try:
        yield 1
        return
    finally:
        print("fin-finally")

b = boom()
print(next(b))
try:
    next(b)
except ValueError as e:
    print("caught", e)

print(list(catches_inside()))
print(list(cleanup()))
try:
    print(list(outer_boom()))
except RuntimeError as e:
    print("outer-caught", e)

try:
    for x in boom():
        print("x", x)
except ValueError as e:
    print("loop-caught", e)

def one():
    yield 7

g = one()
next(g)
next(g, None)
try:
    next(g)
except StopIteration:
    print("stop-caught")

print(list(ret_finally()))
