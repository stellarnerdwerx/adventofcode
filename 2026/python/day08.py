import pandas as pd
from math import isqrt

# run from the 2026 folder: python python\day08.py
lines = open('inputs/day08.txt').read().strip().splitlines()

seed = lines[0].split()[-1]
start = int(lines[1].split()[-1])
length = int(lines[2].split()[-1])

# every letter came from an earlier letter, so follow it back
def letter(p):
    if p <= len(seed):
        return seed[p-1]

    # the string is len(seed) + step*(step+1)/2 long after each step, which step added this position? 
    for step in range(1, p):
        if len(seed) + step * (step+1) // 2>=p:
            break

    # how far into that step's copied letters
    j = p - (len(seed) + (step-1) * step // 2)

    # position j was copied from position 2*step - j
    return letter(2*step - j)

# part 1
df = pd.DataFrame({'pos': range(start, start + length)})
df['letter'] = df['pos'].apply(letter)
print('part 1:', ''.join(df['letter']))


# part 2
# counting steps one by one is too slow now, square root to jump
def letter2(p):
    if p <= len(seed):
        return seed[p-1]

    need = p - len(seed)
    # solve for N in N(N+1)/2 = need
    step = (isqrt(8*need + 1) - 1) // 2
    if step*(step+1) // 2<need:
        step+=1

    j = p - (len(seed) + (step-1) * step // 2)
    return letter2(2*step - j)

df = pd.DataFrame({'pos': range(start + 100000000000000, start + 100000000000000 + length)})
df['letter'] = df['pos'].apply(letter2)
print('part 2:', ''.join(df['letter']))
