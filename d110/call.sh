#!/bin/bash

play() {
    note=$1
    curl "localhost:9916?note=$note"
    sleep $((1 + $RANDOM % 3))
}


root=${1:-66}
mode=(2 1 2 2 1 2)

notes=($root)
for n in $(seq 1 ${#mode[@]}); do
    notes+=($((${notes[n - 1]} + ${mode[n - 1]})))
done
echo "from ${notes[*]}"

final_phrase() {
    echo 'ending'
    play ${notes[4]}
    play ${notes[0]}
}

tput civis
trap 'tput cnorm && final_phrase' EXIT

keep=6
messages=()
count=0
prev=0

while true
do
    idx=$(($RANDOM % ${#notes[@]}))
    note=${notes[idx]}
    messages+=("playing $note")

    ((${#messages[@]} > keep)) && messages=("${messages[@]: -keep}")
    ((prev > 0)) && tput cuu "$prev" # move up over the old block
    tput ed # clear from cursor to end of screen

    printf '%s\n' "${messages[@]}"
    prev=${#messages[@]}
    play $note
done

