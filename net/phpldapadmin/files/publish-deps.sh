#!/bin/sh
# Stage both files on their destination filesystems before replacing either.
set -eu
set -o pipefail
src=$1 cache=$2 source=$3 deps=$4 info=$5 make=$6
shift 6
stage=$(mktemp -d "$cache/.pla.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
next=$(mktemp "$info.XXXXXXXX")
trap 'rm -rf "$stage"; rm -f "$next"' EXIT
export LC_ALL=C

(
	cd "$src"
	find vendor public -print0 | sort -z |
		tar --no-recursion --null --uid 0 --gid 0 --uname root --gname wheel \
			--mtime '@0' -cf - -T - | gzip -n > "$stage/$deps"
)
mkdir "$stage/check"
tar -xf "$stage/$deps" -C "$stage/check"
(
	cd "$stage/check"
	for file in vendor/autoload.php vendor/composer/installed.json \
	    public/mix-manifest.json public/css/app.css public/js/app.js \
	    public/js/manifest.js public/js/vendor.js; do
		if [ ! -s "$file" ]; then
			echo "Missing or empty archive member: $file" >&2
			exit 1
		fi
	done
	for file in "$@"; do
		echo "Checking ${file##*/}"
		patch --quiet --dry-run --forward -F 0 -p0 < "$file"
	done
)

# Let the ports framework calculate checksums using the real filenames.
cp "$cache/$source" "$stage/$source"
if [ -f "$info" ]; then
	cp "$info" "$next"
fi
"$make" DISTDIR="$stage" DIST_SUBDIR= WRKDIR="$stage/work" DISTINFO_FILE="$next" makesum
for file in "$source" "$deps"; do
	grep -Fxq "SHA256 ($file) = $(sha256 -q "$stage/$file")" "$next"
	grep -Fxq "SIZE ($file) = $(stat -f %z "$stage/$file")" "$next"
done
chmod 644 "$next" "$stage/$deps"

# Two renames cannot be atomic as a pair. Keep the old archive for rollback.
if [ -f "$cache/$deps" ]; then
	ln "$cache/$deps" "$stage/previous"
fi
trap '' HUP INT TERM
mv -f "$stage/$deps" "$cache/$deps"
if ! mv -f "$next" "$info"; then
	if [ -f "$stage/previous" ]; then
		mv -f "$stage/previous" "$cache/$deps"
	else
		rm -f "$cache/$deps"
	fi
	exit 1
fi
echo "Created $cache/$deps and refreshed $info."
