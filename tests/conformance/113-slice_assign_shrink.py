# archx: dialect=compat, version=1
xs = [1, 2, 3, 4, 5]
xs[1:4] = [0]
print(xs)
ys = [1, 2, 3]
ys[1:] = []
print(ys)
