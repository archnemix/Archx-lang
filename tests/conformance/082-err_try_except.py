# archx: dialect=compat, version=1
try:
    raise ValueError('caught')
except ValueError as e:
    print(e)
