import pandas as pd

# run from the 2026 folder: python python\day02.py
text = open('inputs/day02.txt').read().strip()
df = pd.DataFrame({'color': list(text)})

# part 1
order = 'roygbv'
df['pos'] = df['color'].apply(order.index)
df['prev'] = df['pos'].shift(fill_value=0)
df['dist'] = (df['pos'] - df['prev']) % 6
df.loc[df['dist'] == 0, 'dist'] = 6
print('part 1:', df['dist'].sum())


# part 2
counts = df['color'].value_counts()
pos = 0
total = 0
for i in range(len(df)):
    best_dist = 0
    for color in counts.index:
        if counts[color] == 0:
            continue
        dist = (order.index(color) - pos) % 6
        if dist == 0:
            dist = 6
        if dist > best_dist:
            best_dist = dist
            best_color = color
    total += best_dist
    counts[best_color] -= 1
    pos = order.index(best_color)
print('part 2:', total)
