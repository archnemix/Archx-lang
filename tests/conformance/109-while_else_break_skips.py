# archx: dialect=compat, version=1
n = 0
while n < 10:
    n += 1
    if n == 3:
        break
else:
    print('no break')
print('done', n)
n = 0
while n < 3:
    n += 1
else:
    print('completed', n)
