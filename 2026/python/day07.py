import pandas as pd
import networkx as nx
import numpy as np

# run from the 2026 folder: python python/day07.py
with open('inputs/day07.txt', 'r') as file:
    content = file.read().strip()

df = pd.DataFrame(content.split('\n'), columns=['input'])
df['words'] = df['input'].apply(lambda x: x.split())
df['name'] = df['words'].apply(lambda w: w[0])
df['kind'] = df['words'].apply(lambda w: w[2] if w[2] in ['at', 'between'] else 'from')

# which locations each one needs
def get_needs(w):
    if w[2] == 'at':
        return []
    if w[2] == 'between':
        return [w[3], w[5]]
    return [w[4]]

# coordinates for 'at', the move for 'from'
def get_nums(w):
    if w[2] == 'at':
        return [int(n) for n in w[3].split(',')]
    if w[2] == 'between':
        return []
    return [int(n) for n in w[2].split(',')]

df['needs'] = df['words'].apply(lambda w: get_needs(w))
df['nums'] = df['words'].apply(lambda w: get_nums(w))
rules = df.set_index('name')

G = nx.DiGraph()
for ix, row in df.iterrows():
    G.add_node(row['name'])
    for n in row['needs']:
        G.add_edge(n, row['name'])

def locate(target):
    # ancestors = everything that leads to it
    need = nx.ancestors(G, target)
    need.add(target)

    # topological order = everything comes after the things it needs (no cycles or would break)
    spot = {}
    for name in nx.topological_sort(G.subgraph(need)):
        row = rules.loc[name]
        if row['kind'] == 'at':
            x, y = row['nums']
            spot[name] = (x, y)
        elif row['kind'] == 'from':
            x, y = spot[row['needs'][0]]
            dx, dy = row['nums']
            spot[name] = (x + dx, y + dy)
        else:
            x1, y1 = spot[row['needs'][0]]
            x2, y2 = spot[row['needs'][1]]
            spot[name] = ((x1 + x2) // 2, (y1 + y2) // 2)
    return spot[target]

# part 1
x, y = locate('SHOVEL')
print('part 1:', f'{x},{y}')


# part 2
# X needs clues combined - have to solve equations
# should have done this from the get-go *grumbles*
names = list(G.nodes)
col = {n: i for i, n in enumerate(names)}

eq = np.zeros((len(df), len(names)))
bx = np.zeros(len(df))
by = np.zeros(len(df))
for ix, row in df.iterrows():
    if row['kind'] == 'at':
        eq[ix, col[row['name']]] = 1
        bx[ix], by[ix] = row['nums']
    elif row['kind'] == 'from':
        eq[ix, col[row['name']]] = 1
        eq[ix, col[row['needs'][0]]] -= 1
        bx[ix], by[ix] = row['nums']
    else:
        eq[ix, col[row['name']]] = 2
        eq[ix, col[row['needs'][0]]] -= 1
        eq[ix, col[row['needs'][1]]] -= 1

# least squares ftw
xs = np.linalg.lstsq(eq, bx, rcond=None)[0]
ys = np.linalg.lstsq(eq, by, rcond=None)[0]
x, y = round(xs[col['X']]), round(ys[col['X']])
print('part 2:', f'{x},{y}')
