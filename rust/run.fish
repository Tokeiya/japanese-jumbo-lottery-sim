#!/usr/bin/env fish

function get_env_id
    switch $hostname
        case altdev
            return 1
        case ryzen
            return 2
        case devkit
            return 3
        case dell
            return 4
        case black
            return 6
        case blue
            return 7
        case clear
            return 8
        case plastic
            return 9
        case '*'
            return 255
    end
end

argparse 'c/count=' h/help -- $argv
or exit 1

if set -q _flag_help
    echo "Usage: test.fish --count N"
    exit 0
end

set -l count 1

if set -q _flag_count
    set count $_flag_count
end

get_env_id
set -l env $status

for i in (seq 1 $count)
    echo run $i
    cargo run -p driver --bin 1_5million --release -- -b {$i} -e {$env} -y 60
    mv ./15output_players.tsv ./{$hostname}_{$i}_players.tsv
    mv ./15output_outcome.tsv ./{$hostname}_{$i}_outcome.tsv
end
