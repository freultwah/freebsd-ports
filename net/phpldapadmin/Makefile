PORTNAME=	phpldapadmin
DISTVERSION=	2.3.13
PORTREVISION=	3
CATEGORIES=	net www
PKGNAMESUFFIX=	${PHP_PKGNAMESUFFIX}

MAINTAINER=	raivo@lehma.com
COMMENT=	PHP application to administer LDAP over the web
WWW=		https://github.com/leenooks/phpLDAPadmin/wiki

LICENSE=	GPLv2
LICENSE_FILE=	${WRKSRC}/LICENSE

USES=		cpe php:web,flavors tar:tgz
CPE_VENDOR=	phpldapadmin_project
USE_GITHUB=	yes
GH_ACCOUNT=	leenooks
GH_PROJECT=	phpLDAPadmin
# Production Composer requirements beyond the PHP base and Composer itself.
UPDATE_PHP_EXTS=	dom fileinfo iconv ldap session tokenizer
USE_PHP=	ctype filter hash mbstring openssl pcre xml
IGNORE_WITH_PHP=	82 83
RUN_DEPENDS+=	php${PHP_VER}>=8.4.1:lang/php${PHP_VER}

NO_ARCH=	yes
NO_BUILD=	yes

SUB_FILES=	pkg-message
SUB_LIST=	PKGNAME=${PKGNAME} WWWOWN=${WWWOWN} WWWGRP=${WWWGRP}

# Optional mirror directory, including a trailing slash. Without a mirror,
# prepare this archive locally with make make-deps-distfile and retain it in
# DISTDIR (also shared with Poudriere). Normal builds do not run Composer/npm.
DEPS_MASTER_SITES?=
DEPS_DISTFILE=	${PORTNAME}-${DISTVERSION}-deps.tgz

.if make(make-deps-distfile) || make(check-update-deps)
USE_PHP+=	${UPDATE_PHP_EXTS:S/$/:build/}
USES+=		nodejs:lts,build
BUILD_DEPENDS+=	npm${NODEJS_SUFFIX}>0:www/npm${NODEJS_SUFFIX} \
		${LOCALBASE}/bin/composer:devel/php-composer@${PHP_FLAVOR}
.else
USE_PHP+=	${UPDATE_PHP_EXTS}
.endif

.include <bsd.port.pre.mk>

VENDOR_PATCHES=	${FILESDIR}/extra-patch-vendor_laravel_framework_src_Illuminate_Container_Container.php \
		${FILESDIR}/extra-patch-vendor_laravel_framework_src_Illuminate_Session_FileSessionHandler.php \
		${FILESDIR}/extra-patch-vendor_laravel_framework_src_Illuminate_Support_Str.php

# Bootstrap a version update before the generated archive exists. Export the
# flag because the framework's makesum target invokes fetch in a sub-make.
.if make(makesum) && empty(DEPS_MASTER_SITES) && \
    !exists(${DISTDIR}/${DIST_SUBDIR}/${DEPS_DISTFILE})
SKIP_DEPS_DISTFILE=	yes
.export SKIP_DEPS_DISTFILE
.endif

.if !make(make-deps-distfile) && !defined(SKIP_DEPS_DISTFILE)
MASTER_SITES+=	${DEPS_MASTER_SITES:S/$/:deps/}
DISTFILES+=	${DEPS_DISTFILE}:deps
EXTRACT_ONLY=	${DISTFILE_DEFAULT}
EXTRA_PATCHES+=	${VENDOR_PATCHES}

pre-fetch:
	@if [ -z "${DEPS_MASTER_SITES}" ] && \
	    [ ! -f "${DISTDIR}/${DIST_SUBDIR}/${DEPS_DISTFILE}" ]; then \
		${ECHO_MSG} "Missing ${DEPS_DISTFILE} in DISTDIR."; \
		${ECHO_MSG} "Run make make-deps-distfile with network access first, or set DEPS_MASTER_SITES to an archive mirror."; \
		exit 1; \
	fi

post-extract:
	@${TAR} -xf ${DISTDIR}/${DIST_SUBDIR}/${DEPS_DISTFILE} -C ${WRKSRC}
.elif defined(SKIP_DEPS_DISTFILE)
pre-fetch:
	@${ECHO_MSG} "Maintainer mode: fetching source only; the generated dependency archive is excluded."
.endif

# Keep application code root-owned. Only storage and bootstrap/cache need to
# be writable by the web server. Configuration is installed with @sample.
do-install:
	@${MKDIR} ${STAGEDIR}${WWWDIR}
.for d in app bootstrap config database public resources routes storage templates vendor
	@cd ${WRKSRC} && ${COPYTREE_SHARE} ${d} ${STAGEDIR}${WWWDIR} \
		"-not -name .gitignore -not -name '*.orig' -not -name '*.rej'"
.endfor
.for f in artisan composer.json LICENSE README.md VERSION .env.example
	${INSTALL_DATA} ${WRKSRC}/${f} ${STAGEDIR}${WWWDIR}
.endfor
	@${RM} ${STAGEDIR}${WWWDIR}/bootstrap/cache/*.php
	@${FIND} ${STAGEDIR}${WWWDIR}/config -type f -name '*.php' \
		-exec ${MV} {} {}.sample \;
	@${FIND} ${STAGEDIR}${WWWDIR}/config -type f -name '*.sample' \
		-exec ${CHMOD} 640 {} +
	@${CHMOD} 640 ${STAGEDIR}${WWWDIR}/.env.example
	@${MKDIR} ${STAGEDIR}${WWWDIR}/templates/custom
	@${FIND} ${STAGEDIR}${WWWDIR}/storage \
		${STAGEDIR}${WWWDIR}/bootstrap/cache -type d \
		-exec ${CHMOD} 750 {} +

post-install:
	@cd ${STAGEDIR}${PREFIX} && \
		${FIND} ${WWWDIR_REL} \( -type f -o -type l \) \
			! -path '${WWWDIR_REL}/.env.example' \
			! -path '${WWWDIR_REL}/config/*.sample' | \
			${SORT} >> ${TMPPLIST}
	@${ECHO_CMD} '@sample(root,${WWWGRP},0640) ${WWWDIR_REL}/.env.example ${WWWDIR_REL}/.env' >> ${TMPPLIST}
	@cd ${STAGEDIR}${PREFIX} && \
		for f in ${WWWDIR_REL}/config/*.sample; do \
			${ECHO_CMD} "@sample(root,${WWWGRP},0640) $$f $${f%.sample}"; \
		done >> ${TMPPLIST}
	@cd ${STAGEDIR}${PREFIX} && \
		${FIND} ${WWWDIR_REL} -type d | ${SORT} -r | \
		while read d; do \
			case "$$d" in \
			${WWWDIR_REL}/storage|${WWWDIR_REL}/storage/*|${WWWDIR_REL}/bootstrap/cache) \
				${ECHO_CMD} "@dir(${WWWOWN},${WWWGRP},0750) $$d" ;; \
			*) ${ECHO_CMD} "@dir $$d" ;; \
			esac; \
		done >> ${TMPPLIST}

# No dependency targets here. This check must work on an unprepared host.
.PHONY: check-update-deps make-deps-distfile _prepare-deps
check-update-deps:
	@${SH} ${FILESDIR}/check-update-deps.sh ${PHP_VER} ${NODEJS_VERSION} \
		${_DISTDIR}/${DISTFILE_DEFAULT} ${WRKSRC:T} ${UPDATE_PHP_EXTS}

# Keep source-only checksums and patch cookies separate from normal builds.
make-deps-distfile: build-depends
	@${MKDIR} ${WRKDIR}
	@set -e; work=$$(mktemp -d "${WRKDIR}/update.XXXXXXXX"); \
		trap 'rm -rf "$$work"' EXIT; \
		${MAKE} WRKDIR="$$work/build" DISTINFO_FILE="$$work/source.distinfo" \
			SKIP_DEPS_DISTFILE=yes makesum; \
		${MAKE} check-update-deps; \
		${MAKE} WRKDIR="$$work/build" DISTINFO_FILE="$$work/source.distinfo" \
			SKIP_DEPS_DISTFILE=yes _prepare-deps; \
		${SH} ${FILESDIR}/publish-deps.sh "$$work/build/${WRKSRC:T}" \
			${_DISTDIR} ${DISTFILE_DEFAULT} ${DEPS_DISTFILE} \
			${DISTINFO_FILE} ${MAKE_CMD} ${VENDOR_PATCHES}

# Skip application scripts until the vendor patches are applied during
# ordinary port patching. Laravel discovers its packages at runtime.
_prepare-deps: patch
	@cd ${WRKSRC} && ${SETENV} ${MAKE_ENV} composer install --no-dev --no-interaction --no-progress --prefer-dist --no-scripts
	@cd ${WRKSRC} && ${SETENV} ${MAKE_ENV} npm ci --no-audit --no-fund
	@cd ${WRKSRC} && ${SETENV} ${MAKE_ENV} npm run prod

.include <bsd.port.post.mk>
