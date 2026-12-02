# archx: dialect=compat, version=1
i = 0
total = 0
while i < 4:
    i += 1
    if i == 2:
        continue
    total += i
else:
    print('finished', i, total)
