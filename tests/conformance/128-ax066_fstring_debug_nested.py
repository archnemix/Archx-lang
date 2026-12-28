# archx: dialect=compat, version=1
# AX-066: f-string debug `=`, conversions, nested f-strings and dynamic format specs.
x = 42
name = 'ada'
d = {'k': 7}
dd = {'a': {'b': 9}}
w = 6
p = 2
print(f'{x=}')
print(f'{x = }')
print(f'{x=:>8}')
print(f'{x=:08d}')
print(f'{name=}')
print(f'{name = !s}')
print(f'{name=!r}')
print(f'{x + 1=}')
print(f'{d["k"]=}')
print(f'{name!r:>8}')
print(f'{name:>8s}')
print(f'{name:.2}')
print(f"{f'{x}'}")
print(f"{f'{name:>6}'}")
print(f"{f'{dd[chr(97)][chr(98)]:>4}'}")
print(f'{name:>{w}}')
print(f'{x:0{w}d}')
print(f'{name:>{w}.{p}}')
print(f'{x:^{w}}')
print(f'{name:*^{w}}')
print(f'{1.5=:.2f}')
print(f'{d=}')
print(f'{[1, 2, 3]=}')
print(f'{("a", 1)=}')
