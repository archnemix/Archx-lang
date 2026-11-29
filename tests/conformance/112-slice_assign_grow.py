# archx: dialect=compat, version=1
xs = [1, 2, 3]
xs[1:2] = [7, 8, 9]
print(xs)
xs[:0] = [0]
print(xs)
xs[6:] = [10, 11]
print(xs)
