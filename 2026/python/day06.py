import pandas as pd
import networkx as nx
from itertools import product

df = pd.read_csv('inputs/day06.txt', sep='-', header=None, names=['light', 'conn'], dtype=str)
df['conn'] = df['conn'].apply(lambda x: x.split(','))

G = nx.Graph()
for ix, row in df.iterrows():
    for c in row['conn']:
        G.add_edge(row['light'], c)

# part 1
print('part 1:', nx.center(G)[0])


# part 2
targets = {'1': (47, 30), '2': (29, 59), '3': (56, 35)}

# corners have 2 edges
corners = [n for n, d in G.degree if d == 2]

# steps from corner A
A = corners[0]
steps_A = nx.single_source_shortest_path_length(G, A)
side = max(steps_A.values()) // 2

# corner next to A
B = [c for c in corners if steps_A[c] == side][0]
steps_B = nx.single_source_shortest_path_length(G, B)

pos = pd.DataFrame({'light': list(G)})
pos['row'] = pos['light'].apply(lambda x: (steps_A[x] + steps_B[x] - side) // 2)
pos['col'] = pos['light'].apply(lambda x: (steps_A[x] - steps_B[x] + side) // 2)
pos = pos.set_index('light')

# do we need to orient it?
def orient(light, flip_r, flip_c, swap):
    r, c = pos.loc[light, 'row'], pos.loc[light, 'col']
    if swap:
        r, c = c, r
    return (flip_r * r, flip_c * c)

for flip_r, flip_c, swap in product([1, -1], [1, -1], [False, True]):
    # move grid so light 1 is correct
    r1, c1 = orient('1', flip_r, flip_c, swap)
    shift = (targets['1'][0] - r1, targets['1'][1] - c1)

    # check fit
    fits = True
    for light in ['2', '3']:
        r, c = orient(light, flip_r, flip_c, swap)
        if (r + shift[0], c + shift[1]) != targets[light]:
            fits = False

    if fits:
        r, c = orient('2026', flip_r, flip_c, swap)
        print('part 2:', f'{r + shift[0]},{c + shift[1]}')
