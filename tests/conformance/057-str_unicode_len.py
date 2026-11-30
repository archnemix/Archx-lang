# archx: dialect=compat, version=1
s = 'héllo'
print(len(s), s[1], s.upper())
t = '日本語'
print(len(t), t[0], t[-1], t[::-1])
u = 'a🎉b🚀c'
print(len(u), u[1], u[3], u[::-1])
print('straße'.upper(), 'İSTANBUL'.lower(), 'ΟΔΥΣΣΕΥΣ'.lower())
print('ﬀ'.upper(), 'ß'.upper(), len('ﬁ'.upper()))
print('日本語'.find('語'), ord('日'), chr(26085))
print('میں'[0], len('میں'), 'ی' in 'میں')
for c in 'hé':
    print(c, ord(c))
print(f"[{'é':>4}]", f"{'日本語':.2}|")
