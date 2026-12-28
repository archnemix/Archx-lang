# archx: dialect=compat, version=1
xs = [1]
i = 5
try:
    print(xs[i])
except IndexError as e:
    print('index', e)
