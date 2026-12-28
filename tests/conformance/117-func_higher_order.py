# archx: dialect=compat, version=1
def sq(x: int) -> int:
    return x * x

def odd(x: int) -> bool:
    return x % 2 == 1

def neg(x: int) -> int:
    return -x

nums = [1, 2, 3, 4, 5]
f = sq
p = odd
print(list(map(f, nums)))
print(list(filter(p, nums)))
print(list(map(lambda x: x * 10, nums)))
print(sorted(['bb', 'a', 'ccc'], key=len))
print(sorted([3, 1, 2], key=neg))
print(sorted([3, 1, 2], key=lambda v: -v))
