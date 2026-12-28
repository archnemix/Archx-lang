# archx: dialect=compat, version=1
# AX-066: dict insertion-order preservation across deletion/pop/reinsert and set.pop.
d = {'a': 1, 'b': 2, 'c': 3, 'd': 4}
del d['b']
print(d, list(d.keys()), list(d.values()), list(d.items()))
d['e'] = 5
d['a'] = 10
print(d)
print(d.pop('c'), d)
d['c'] = 30
print(d)
for k in d:
    print(k, d[k])
d2 = {'x': 1, 'y': 2, 'z': 3}
del d2['x']
d2['x'] = 4
print(d2, list(d2))
del d2['y']
d2['y'] = 5
print(d2)
try:
    del d2['missing']
except KeyError:
    print('missing-key')
nums = {10: 'a', 20: 'b', 30: 'c', 40: 'd', 50: 'e'}
del nums[20]
del nums[40]
nums[20] = 'bb'
print(nums, list(nums.keys()))
# Variant where values are heap strings and keys are heap strings.
hd = {'long-key-one-123456': 'one', 'long-key-two-123456': 'two', 'long-key-three-123456': 'three'}
del hd['long-key-two-123456']
hd['long-key-two-123456'] = 'TWO'
print(hd)
s = {1, 2, 3, 4, 5}
s.remove(2)
s.discard(4)
print(len(s), 2 in s, 4 in s, 1 in s, 5 in s)
s.add(2)
p1 = s.pop()
print(p1 in {1, 2, 3, 5}, len(s), p1 not in s)
p2 = s.pop()
print(p2 in {1, 2, 3, 5}, len(s), p2 != p1)
s3 = {7}
print(s3.pop(), len(s3))
try:
    s3.pop()
except KeyError:
    print('empty-set')
s4 = set()
try:
    s4.pop()
except KeyError:
    print('empty-set-ctor')
s4.add(9)
print(s4.pop(), len(s4))
