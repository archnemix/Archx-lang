# archx: dialect=compat, version=1
d = {}
try:
    print(d['missing'])
except KeyError as e:
    print('key', e)
