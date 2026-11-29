# archx: dialect=compat, version=1
xs = [1, 2, 3, 4]
xs[1:3] = xs[:2]
print(xs)
xs[:] = [9]
print(xs)
xs[:] = []
print(xs)
