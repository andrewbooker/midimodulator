#!/bin/bash
set -e
if [ -z "$(which cargo)" ]
then
    sudo apt install -y pkg-config
    sudo apt install -y rustc
    sudo apt install -y cargo
    sudo apt install -y libsensors5
fi
echo 'compiling server'
cargo build

tmuxCmds=("tmux")
tmuxCmds+=("new-session \"bash\"\;")
tmuxCmds+=("split-window -h -l '60%' \"htop\"\;")
tmuxCmds+=("select-pane -t 1 \; split-window -v -l '82%' \"bash\"\;")

player="./call.sh"
synthServer="cargo run"


tmuxCmds+=("send-keys -t 0 \"$synthServer\" ENTER \;")
tmuxCmds+=("send-keys -t 2 \"$player\" ENTER \;")
tmuxCmds+=("select-pane -t 2")

script=$(mktemp)
trap "rm $script" EXIT
echo "${tmuxCmds[@]}" > $script
chmod +x $script
$script
