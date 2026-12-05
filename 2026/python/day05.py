import networkx as nx
from itertools import product

# run from the 2026 folder: python python/day05.py
text = open('inputs/day05.txt').read().strip()
buttons = text.replace('[', '').replace(']', '').split()

def press(value, button):
    if button == 'oct':
        return int(oct(value)[2:])
    if button == 'bksp':
        return value // 10
    if button[0] == '*':
        return value * int(button[1:])
    if button[0] == '/':
        return value // int(button[1:])
    if '->' in button:
        a, b = button.split('->')
        return int(str(value).replace(a, b))
    # plain number: append it (or replace 0)
    if value == 0:
        return int(button)
    return int(str(value) + button)


# part 1
out = []
for n in range(4):
    for presses in product(buttons, repeat=n):
        value = 0
        for button in presses:
            value = press(value, button)
        out.append(value)
print('part 1:', sum(set(out)))


# part 2
G = nx.DiGraph()
for value in range(10000):
    for button in buttons:
        result = press(value, button)
        if result <= 9999:
            G.add_edge(value, result)

print('part 2:', sum(nx.descendants(G, 0)))
