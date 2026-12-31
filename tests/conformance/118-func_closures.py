# archx: dialect=compat, version=1
def make_adder(n):
    return lambda x: x + n

def make_greeter(prefix):
    return lambda s: prefix + s

def apply(f, x):
    return f(x)

add5 = make_adder(5)
print(add5(7))
print(apply(add5, 10))
greet = make_greeter("hello-")
print(greet("world"))
bump = 10
add_bump = lambda x: x + bump
print(add_bump(5))
pair = lambda a: lambda b: a * 10 + b
print(pair(3)(4))
