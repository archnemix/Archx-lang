# archx: dialect=compat, version=1
def kwonly(*, a, b=2):
    return a * 100 + b

def fwd(*args, **kw):
    return kwonly(*args, **kw)

print(kwonly(a=3), kwonly(a=3, b=9))
print(fwd(a=4), fwd(a=4, b=5))
