#!/bin/bash -eu

cd "$(dirname "$(realpath "$0")")"

. ./lib.sh

get_list
dbg "Generating language files for: ${langs[*]}"
gen "${langs[@]}"
