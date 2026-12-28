# archx: dialect=compat, version=1
def hold_text(s):
    yield "start"
    yield s
    yield s + "!"
    yield len(s)

def hold_list(xs):
    yield 0
    xs.append(99)
    yield len(xs)
    yield xs

def temp():
    return "temporary"

def many_locals(n):
    acc = []
    i = 0
    while i < n:
        name = "item" + str(i)
        acc.append(name)
        yield name
        i += 1
    yield len(acc)

def nested_ret():
    r = yield from sub()
    yield r

def sub():
    yield "a"
    return 7

print(list(hold_text(temp())))
print(list(hold_text("hello")))
r = list(hold_list([1, 2]))
print(r[0], r[1], r[2])
print(list(many_locals(5)))
print(list(nested_ret()))
