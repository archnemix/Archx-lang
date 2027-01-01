# archx: dialect=compat, version=1
def stats(xs):
    lo = min(xs)
    hi = max(xs)
    return lo, hi

lo, hi = stats([3, 9, 1])
print(lo, hi)
