from itertools import combinations, permutations

# run from the 2026 folder: python python/day03.py
grid = open('inputs/day03.txt').read().strip().splitlines()

# same as galaxies from 2023 day 11
trees = set((row, col) for row, line in enumerate(grid)
            for col, char in enumerate(line) if char == '#')

# part 1
total = 0
for row, line in enumerate(grid):
    cols = [col for col, char in enumerate(line) if char == '#']
    # like 2020 day 1
    for left, right in combinations(cols, 2):
        size = right - left
        if (row + size, left) in trees and (row + size, right) in trees:
            total += 1
print('part 1:', total)


# part 2
total = 0
# permutations = a -> b and b -> a
for (r1, c1), (r2, c2) in permutations(trees, 2):
    dr, dc = r2 - r1, c2 - c1
    # turn the edge 90 degrees
    if (r1 + dc, c1 - dr) in trees and (r2 + dc, c2 - dr) in trees:
        total += 1
print('part 2:', total // 4)
