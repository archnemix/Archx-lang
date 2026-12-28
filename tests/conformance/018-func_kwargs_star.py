# archx: dialect=compat, version=1
def show(**kw):
    return len(kw)

print(show(a=1, b=2))
