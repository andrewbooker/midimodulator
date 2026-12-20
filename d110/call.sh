#!/bin/bash

root=${1:-66}
mode=(2 1 2 2 1 2)

notes=($root)
for n in $(seq 1 ${#mode[@]}); do
    notes+=($((${notes[n - 1]} + ${mode[i]})))
done

echo ${notes[*]}

while true
do
    idx=$(($RANDOM % ${#notes[@]}))
    note=${notes[idx]}
    echo "playing $note"
    curl "localhost:9916?note=$note"
    sleep $((1 + $RANDOM % 3))
done

