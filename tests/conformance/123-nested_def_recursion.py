# archx: dialect=compat, version=1
def fact_outer(n):
    def fact(k):
        if k <= 1:
            return 1
        return k * fact(k - 1)
    return fact(n)

def make_fact():
    def fact(k):
        if k <= 1:
            return 1
        return k * fact(k - 1)
    return fact

def make_levels(a):
    def mid(b):
        def inner(c):
            return a * 100 + b * 10 + c
        return inner
    return mid

print(fact_outer(6))
f = make_fact()
print(f(5))
print(make_levels(1)(2)(3))
