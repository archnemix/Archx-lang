# archx: dialect=compat, version=1
def f():
    raise ValueError('boom')

try:
    f()
except ValueError as e:
    print('caught', e)
