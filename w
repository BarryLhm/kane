#!/bin/sh

set -eu

dir="$(realpath "$0")"
dir="${dir%/*}"
oper="${1-list}"
shift

set -x

cd "$dir/"
case "$oper" in
list)	echo add stat disable-coredump
	;;
add)	git add .
	;;
stat)	git diff --cached --stat
	;;
disable-coredump) :
	sudo sysctl kernel.core_pattern='|/bin/false'
	;;
doc)	cargo doc --no-deps
	xdg-open "http://localhost:${1-8080}/target/doc/kane"
	busybox httpd -f -p "${1-8080}"
	;;
*)	echo "$0: $oper: unknown operation"
	exit 1
	;;
esac
