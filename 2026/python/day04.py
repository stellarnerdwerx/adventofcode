import pandas as pd

# run from the 2026 folder: python python/day04.py
df = pd.read_csv('inputs/day04.txt', header=None, names=['barcode'])

def fewest(barcode):
    pos = pd.DataFrame({'color': list(barcode)})
    pos = pos[pos['color'] != '?'].copy() # remove ?s

    # check 1 instruction, 2, 3, so on, stop when it works
    for n in range(1, len(barcode)+1):
        pos['group'] = pos.index % n
        # every group can only have one color
        if (pos.groupby('group')['color'].nunique() <= 1).all():
            return n

# part 1
df['fewest'] = df['barcode'].apply(lambda x: fewest(x))
print('part 1:', df['fewest'].sum())


# part 2
print('part 2:', fewest(''.join(df['barcode'])))
