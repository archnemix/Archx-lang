# archx: dialect=compat, version=1
words = ['a', 'b', 'c']
del words[0]
print(words)
words.append('d')
del words[-1]
print(words)
