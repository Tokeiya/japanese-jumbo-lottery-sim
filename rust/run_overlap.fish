#!/usr/bin/env fish

argparse 'c/count=' 'i/iteration=' h/help -- $argv
or exit 1

if set -q _flag_help
    echo "Usage: test.fish --count --iterationn"
    exit 0
end

set -l count 1
set -l iteration 1000

if set -q _flag_count
    set count $_flag_count
end

if set -q _flag_iteration
    set iteration $_flag_iteration
end

for i in (seq 1 $count)
    echo run $i
    cargo run -p driver --bin no_overlap --release -- -p {$MACHINE_ID} -i {$iteration}
    mv ./grp_100_no_overlap.tsv ./{$hostname}_{$i}_no_overlap.tsv
end
