#!/bin/bash -eu

cd "$(dirname "$(realpath "$0")")"

marks=($(awk '/{mark}/{print NR}' generated.rs.template))
indent=($(awk '/{mark}/{match($0,/^ */);print RLENGTH}' generated.rs.template))

get_list() {
	local i
	for i in source/*.txt
	do	i="${i##*/}"
		echo "${i%.txt}"
	done
}

template() {
	head -"$(("${marks["$1"]}"-1))" generated.rs.template | tail +"$(("${marks["$1"-1]}"+1))"
}

field() {
	printf '%*s' "${indent["$1"]}"
	echo "$2"
}

gen() {
	local i line_match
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

gen $(get_list) > generated.rs
rustfmt generated.rs

