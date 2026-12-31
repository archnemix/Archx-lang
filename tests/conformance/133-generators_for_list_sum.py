# archx: dialect=compat, version=1
def squares(n):
    for i in range(n):
        if i % 2 == 0:
            yield i * i
        else:
            yield - i

def floats():
    yield 1.5
    yield 2.5
    yield 3.0

def weight(x):
    yield x
    yield x * 2

print(list(squares(5)))
print(sum(squares(6)))
print(sum(squares(6), 100))
print(list(floats()), sum(floats()))
xs = list(squares(5))
print(xs, len(xs), xs[0], xs[-1], xs)
total = 0
for x in squares(4):
    if x < 0:
        break
    total += x
else:
    total = -1
print(total)
for x in squares(4):
    if x > 0:
        break
else:
    print("no-break")
print(x)
s = 0
for v in weight(3):
    if v == 3:
        continue
    s += v
else:
    print("for-else", s)
print([x * 2 for x in range(4)])
