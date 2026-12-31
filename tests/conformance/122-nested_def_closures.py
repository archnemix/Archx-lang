# archx: dialect=compat, version=1
def outer(x):
    def inner():
        return x + 1
    return inner()

def make_adder(n):
    def add(x):
        return x + n
    return add

def make_greeter(prefix):
    def greet(name):
        return prefix + name
    return greet

def direct_capture(x):
    def inner(y):
        return x + y
    x = 10
    return inner(1)

print(outer(5))
add5 = make_adder(5)
print(add5(7))
print(make_adder(10)(3))
print(make_greeter("hello-")(("world")))
print(direct_capture(1))
