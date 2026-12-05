# archx: dialect=compat, version=1
t = 1
if True:
    t += 0.5
print(t)
s = 0.0
for x in [1.5, 2.5]:
    s += x
print(s)
