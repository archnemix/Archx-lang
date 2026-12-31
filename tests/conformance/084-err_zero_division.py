# archx: dialect=compat, version=1
try:
    print(1 / 0)
except ZeroDivisionError as e:
    print('zero', e)
