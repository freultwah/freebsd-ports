# Updating net/phpldapadmin

Prepare the dependency archive on the maintenance host. Poudriere uses that
archive to package the application. The host needs neither a phpLDAPadmin
installation nor an LDAP service.

## Check the host

Run these commands from the overlay port directory.

```sh
make check-update-deps
make -V BUILD_DEPENDS make-deps-distfile
make -V DISTDIR -V DEPS_DISTFILE
```

The first command checks the CLI tools and PHP extensions without installing
packages, fetching sources or changing distinfo. When the release tarball is
cached, it also checks the production Composer lock file offline. The other
commands print metadata only.

For PHP 8.6 and Node.js 26, the host ports are listed below. Use the versions
reported by make when the defaults change.

```text
lang/php86                 # CLI enabled
devel/php-composer@php86
textproc/php86-dom
sysutils/php86-fileinfo
converters/php86-iconv
net/php86-ldap
www/php86-session
devel/php86-tokenizer
www/node26
www/npm-node26
```

FreeBSD base unzip handles ZIP extraction. The PHP zip extension also works.
If Composer reports new requirements, review the upstream lock file and adjust
UPDATE_PHP_EXTS and the runtime dependencies as needed.

## Prepare a release

1. Set DISTVERSION in Makefile and remove PORTREVISION for a new upstream
   release. Review upstream changes to both lock files and the asset build.
2. Run `make check-update-deps`. A skipped lock check is expected before the
   new source is cached.
3. Run `make make-deps-distfile` with network access. This target can install
   missing build dependencies. It fetches the source, repeats the host check,
   applies the application patches in a fresh work directory, installs locked
   production Composer dependencies without application scripts, and runs
   `npm ci` and `npm run prod`. No preliminary `make makesum` is needed.
4. Review `git diff -- Makefile distinfo files`. Verify that distinfo lists
   both the GitHub source and the dependency archive. A standalone
   `make makesum` can write source-only checksums when the archive is missing.
5. Keep the exact generated archive in the shared cache. On this host DISTDIR
   and Poudriere's DISTFILES_CACHE are both /usr/ports/distfiles. For a separate
   builder, copy the archive or set DEPS_MASTER_SITES to a mirror directory
   with a trailing slash. Keep generated files out of Git.
6. Validate the package in Poudriere using the overlay and intended PHP flavor.
   For example, substitute the configured jail, tree and overlay names in
   `poudriere testport -j JAIL -p TREE -O OVERLAY -o net/phpldapadmin@php86`.
   Test application behavior on the deployment or test server.

## If preparation fails

The helper checks the archived assets and dry-runs VENDOR_PATCHES with zero
fuzz before publishing. The archive contains unpatched vendor files. Ordinary
port patching applies the fixes. If Laravel changes, review the affected code,
refresh the patch or remove an upstreamed fix from both files/ and
VENDOR_PATCHES, then rerun the helper.

The helper stages the archive and distinfo separately and replaces each by
rename. It restores the previous archive if the distinfo rename fails. Avoid
running simultaneous updates or starting a Poudriere build during publication.
After a machine failure between renames, verify both files against distinfo
before building.
