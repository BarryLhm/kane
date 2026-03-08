#!/bin/sh

set -eu

dir="$(realpath "$0")"
dir="${dir%/*}"
oper="${1-list}"
shift

[ "${QUIET-}" ] || set -x

cd "$dir/"
case "$oper" in
list)	echo add stat disable-coredump
	;;
add)	git add .
	;;
stat)	echo "Total lines: $(find src -name '*.rs' | xargs grep . | wc -l)"
	;;
disable-coredump) :
	sudo sysctl kernel.core_pattern='|/bin/false'
	;;
doc)	cargo doc
	xdg-open "http://localhost:${1-8080}/target/doc/kane"
	busybox httpd -f -p "${1-8080}"
	;;
*)	echo "$0: $oper: unknown operation"
	exit 1
	;;
esac
