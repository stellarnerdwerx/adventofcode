import pandas as pd

# run from the 2026 folder: python python\day01.py
df = pd.read_csv('inputs/day01.txt', header=None, names=['line'])

# part 1
counts = df['line'].value_counts()
top3 = counts.head(3)
print(top3)
print('part 1:', top3.index.to_series().prod())


# part 2
bottom3 = counts.tail(3)
print(bottom3)
print('part 2:', bottom3.index.to_series().prod())
