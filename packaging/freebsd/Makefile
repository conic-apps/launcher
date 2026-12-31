PORTNAME=	conic-launcher
DISTVERSION=	0.1.0-alpha.12
CATEGORIES=	games

MAINTAINER=	dev@conicmc.app
COMMENT=	Small, fast, and nimble Minecraft launcher
WWW=		https://conicmc.app

LICENSE=	GPLv3
LICENSE_FILE=	${WRKSRC}/LICENSE

BUILD_DEPENDS=	pkgconf>0:devel/pkgconf
LIB_DEPENDS=	libasound.so:audio/alsa-lib \
		libfontconfig.so:x11-fonts/fontconfig
RUN_DEPENDS=	ca_root_nss>0:security/ca_root_nss \
		glfw>0:graphics/glfw \
		libxkbcommon>0:x11/libxkbcommon \
		openal-soft>0:audio/openal-soft \
		vulkan-loader>0:graphics/vulkan-loader \
		wayland>0:graphics/wayland \
		xdg-utils>0:devel/xdg-utils

USES=		cargo desktop-file-utils xorg
USE_XORG=	x11 xcb xcursor xi xrender

USE_GITHUB=	yes
GH_ACCOUNT=	conic-apps
GH_PROJECT=	launcher

CARGO_BUILD_ARGS=	-p conic-launcher
CARGO_INSTALL=		no

do-install:
	${INSTALL_PROGRAM} ${CARGO_TARGET_DIR}/${CARGO_BUILD_TARGET}/release/conic-launcher \
		${STAGEDIR}${PREFIX}/bin/conic-launcher
	${MKDIR} ${STAGEDIR}${PREFIX}/share/applications \
		${STAGEDIR}${PREFIX}/share/conic-launcher \
		${STAGEDIR}${PREFIX}/share/licenses/conic-launcher
	${INSTALL_DATA} ${WRKSRC}/packaging/linux/app.conicmc.launcher.desktop \
		${STAGEDIR}${PREFIX}/share/applications/app.conicmc.launcher.desktop
	${INSTALL_DATA} ${WRKSRC}/packaging/linux/update-policy \
		${STAGEDIR}${PREFIX}/share/conic-launcher/update-policy
	${INSTALL_DATA} ${WRKSRC}/LICENSE \
		${STAGEDIR}${PREFIX}/share/licenses/conic-launcher/LICENSE
.for sz in 16 22 24 32 48 64 128 256 512
	${MKDIR} ${STAGEDIR}${PREFIX}/share/icons/hicolor/${sz}x${sz}/apps
	${INSTALL_DATA} ${WRKSRC}/packaging/linux/icons/${sz}x${sz}.png \
		${STAGEDIR}${PREFIX}/share/icons/hicolor/${sz}x${sz}/apps/conic-launcher.png
.endfor
	${MKDIR} ${STAGEDIR}${PREFIX}/share/icons/hicolor/scalable/apps
	${INSTALL_DATA} ${WRKSRC}/packaging/linux/icons/scalable.svg \
		${STAGEDIR}${PREFIX}/share/icons/hicolor/scalable/apps/conic-launcher.svg

.include <bsd.port.mk>
