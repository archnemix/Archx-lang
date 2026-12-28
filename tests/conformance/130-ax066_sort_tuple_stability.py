# archx: dialect=compat, version=1
# AX-066: lexicographic tuple sorting, tuple keys and sort stability.
xs = [(1, 'a'), (0, 'b'), (1, 'c'), (0, 'd'), (1, 'e')]
xs.sort()
print(xs)
rs = [(1, 'x'), (0, 'y'), (1, 'z'), (0, 'w')]
rs.sort(reverse=True)
print(rs)
nested = [((1, 2), 'a'), ((1, 1), 'b'), ((1, 2), 'c'), ((0, 9), 'd')]
nested.sort()
print(nested)
lists = [[2, 1], [1, 9], [2, 0], [1, 3]]
lists.sort()
print(lists)
pairs = [('b', 2), ('a', 3), ('b', 1), ('a', 2), ('b', 0)]
print(sorted(pairs, key=lambda t: t[0]))
print(sorted(pairs, key=lambda t: t[0], reverse=True))
print(sorted(pairs, key=lambda t: (t[0], t[1])))
print(sorted(pairs, key=lambda t: (t[1], t[0]), reverse=True))
pairs.sort(key=lambda t: t[0])
print(pairs)
# Equal tuple keys must keep their original record order (stability), also with reverse=True.
records = [('k', 1), ('k', 2), ('j', 3), ('k', 4), ('j', 5), ('k', 6)]
print(sorted(records, key=lambda r: (r[0],)))
print(sorted(records, key=lambda r: (r[0],), reverse=True))
# Large enough to exercise the merge passes (> 16 records).
big = [(i % 3, i % 5, i) for i in range(40)]
print(sorted(big, key=lambda t: (t[0], t[1]))[:12])
print(sorted(big, key=lambda t: (t[0], t[1]), reverse=True)[:12])
big.sort()
print(big[:8], big[-4:])
bools = [True, False, True, False, False]
print(sorted(bools))
bools.sort(key=lambda b: b)
print(bools)
strs = ['bb', 'a', 'ccc', 'dd', 'e']
print(sorted(strs, key=lambda s: s))
print(sorted(strs, key=lambda s: s + '!', reverse=True))
