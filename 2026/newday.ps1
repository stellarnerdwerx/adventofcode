# usage: .\newday.ps1 2   -> creates src\bin\day02.rs and an empty inputs\day02.txt
param([Parameter(Mandatory)][int]$Day)
$n = '{0:D2}' -f $Day
$dst = "src\bin\day$n.rs"
if (Test-Path $dst) { Write-Error "$dst already exists"; exit 1 }
(Get-Content src\bin\day01.rs -Raw) -replace 'const DAY: &str = "01";', "const DAY: &str = `"$n`";" `
    -replace 'bin day01', "bin day$n" | Set-Content $dst -NoNewline
New-Item -ItemType File "inputs\day$n.txt" -Force | Out-Null

$py = "python\day$n.py"
if (Test-Path $py) { Write-Error "$py already exists"; exit 1 }
(Get-Content python\day01.py -Raw) -replace 'day01', "day$n" | Set-Content $py -NoNewline

Write-Host "created $dst, $py and inputs\day$n.txt"
