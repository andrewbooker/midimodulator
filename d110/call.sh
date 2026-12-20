#!/bin/bash

root=${1:-66}
mode=(2 1 2 2 1 2)

notes=($root)
for n in $(seq 1 ${#mode[@]}); do
    notes+=($((${notes[n - 1]} + ${mode[n - 1]})))
done

echo "from ${notes[*]}"

tput civis
trap 'tput cnorm' EXIT

keep=6
messages=()
count=0
prev=0

while true
do
    idx=$(($RANDOM % ${#notes[@]}))
    note=${notes[idx]}
    messages+=("playing $note")
    curl "localhost:9916?note=$note"

    ((${#messages[@]} > keep)) && messages=("${messages[@]: -keep}")
    ((prev > 0)) && tput cuu "$prev" # move up over the old block
    tput ed # clear from cursor to end of screen

    printf '%s\n' "${messages[@]}"
    prev=${#messages[@]}

    sleep $((1 + $RANDOM % 3))
done

