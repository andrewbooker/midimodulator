#!/bin/bash
set -e

tmuxCmds=("tmux")
tmuxCmds+=("new-session \"bash\"\;")
tmuxCmds+=("split-window -h \"htop\"\;")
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
