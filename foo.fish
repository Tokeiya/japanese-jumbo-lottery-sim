#rsync -av /repo/japanese-jumbo-lottery-sim/rust/ armdev:/home/tokeiya3/lottery/ --exclude='target/' --exclude='.idea/' --exclude='*.tsv'

if test (count $argv) -lt 2
    echo error
end

set -l scr_path $argv[1]

for arg in $argv[2..-1]
    echo $arg
    rsync -av ./{$scr_path}/ {$arg}:/home/tokeiya3/{$scr_path}/ --exclude='target/' --exclude='.idea/' --exclude='*.tsv'
end
