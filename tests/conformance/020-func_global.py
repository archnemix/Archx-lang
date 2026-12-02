# archx: dialect=compat, version=1
count = 0

def bump():
    global count
    count += 1

bump()
bump()
print(count)
