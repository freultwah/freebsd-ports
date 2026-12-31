#!/bin/sh
set -eu

phpver=$1 nodever=$2 source=$3 root=$4
shift 4
export COMPOSER_DISABLE_NETWORK=1
failed=0
require_tool() {
	if ! "$1" --version >/dev/null 2>&1; then
		echo "Missing or unusable $1 (install $2)" >&2
		failed=1
	fi
}

require_tool php "lang/php$phpver with CLI"
require_tool composer "devel/php-composer@php$phpver"
require_tool node "www/node$nodever"
require_tool npm "www/npm-node$nodever"
if command -v php >/dev/null; then
	if [ "$(php -r 'echo PHP_MAJOR_VERSION.PHP_MINOR_VERSION;')" != "$phpver" ]; then
		echo "PHP CLI must match FLAVOR=php$phpver" >&2
		failed=1
	fi
	for ext in "$@"; do
		if ! php -r 'exit(extension_loaded($argv[1]) ? 0 : 1);' "$ext"; then
			echo "Missing PHP extension (install or enable php$phpver-$ext)" >&2
			failed=1
		fi
	done
	if ! command -v unzip >/dev/null && ! php -r 'exit(extension_loaded("zip") ? 0 : 1);'; then
		echo "Install unzip or php$phpver-zip" >&2
		failed=1
	fi
fi
if command -v node >/dev/null && [ "$(node -p 'process.versions.node.split(".")[0]')" != "$nodever" ]; then
	echo "Expected www/node$nodever" >&2
	failed=1
fi
[ "$failed" -eq 0 ] || exit 1

if [ ! -f "$source" ]; then
	echo "Host tools OK. Skipping Composer lock check until $source is cached."
	exit 0
fi
tmp=$(mktemp -d -t pla-check)
trap 'rm -rf "$tmp"' EXIT
tar -xf "$source" -C "$tmp" "$root/composer.json" "$root/composer.lock"
composer --no-plugins --no-interaction --working-dir="$tmp/$root" check-platform-reqs --lock --no-dev
