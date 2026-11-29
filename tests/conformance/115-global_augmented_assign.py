# archx: dialect=compat, version=1
count = 0
ratio = 1.0
tag = 'x'

def bump():
    global count
    global ratio
    global tag
    count += 2
    count -= 1
    ratio += 0.5
    tag += 'y'

bump()
bump()
print(count, ratio, tag)
