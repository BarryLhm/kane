#!/bin/bash -eu

cd "$(dirname "$(realpath "$0")")"

dbg() {
	echo "$@" >&2
}

use_template() {
	template="$1"
	marks=(0 $(awk '/{mark}/{print NR}END{print NR}' "$template"))
	let ++marks[-1]
	indent=(0 $(awk '/{mark}/{match($0,/^ */);print RLENGTH}' "$template"))
}

get_list() {
	local i
	langs=()
	for i in source/*.txt
	do	i="${i##*/}"
		langs+=("${i%.txt}")
	done
}

template() {
	head -"$(("${marks["$1"]}"-1))" "$template" | tail +"$(("${marks["$1"-1]}"+1))"
}

field() {
	printf '%*s' "${indent["$1"]}"
	echo "$2"
}

gen_rs() { # generated.rs
	local i
	template 1
	for i in "$@"
	do field 1 "$i,"
	done
	template 2
	for i in "$@"
	do field 2 "pub mod ${i,,};"
	done
	template 3
	for i in "$@"
	do field 3 "Self::$i => ${i,,}::gettext(msg)",
	done
	template 4
}

gen_lang() { # generated/<lang>.rs
	local lang="$1"
	template 1
	while read -r line
	do field 1 "${line%%:*} => Some(format!(${line#*: })),"
	done < "source/$i.txt"
	template 2
}

gen() {
	local i
	use_template rs.template
	gen_rs "$@" > generated.rs
	use_template lang.template
	rm -f generated/*.rs
	for i in "$@"
	do gen_lang "$i" > "generated/${i,,}.rs"
	done
}

get_list
dbg "Generating language files for: ${langs[*]}"
gen "${langs[@]}"
