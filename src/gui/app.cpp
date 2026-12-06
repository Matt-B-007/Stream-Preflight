// SPDX-License-Identifier: GPL-3.0-or-later
// The Qt side of starting up: the application object, the bundled fonts, the
// window icon, the KDE look when it's installed, then the QML window.

#include "stream-preflight/src/gui/app.h"

#include <QApplication>
#include <QDir>
#include <QFontDatabase>
#include <QIcon>
#include <QLibraryInfo>
#include <QQmlApplicationEngine>
#include <QQuickStyle>
#include <QQmlError>
#include <QTextStream>
#include <QUrl>

static const char *const kRes = ":/qt/qml/org/streampreflight/app/";

int32_t preflight_run(bool check)
{
    static int argc = 1;
    static char name[] = "stream-preflight";
    static char *argv[] = {name, nullptr};
    QApplication app(argc, argv);
    QApplication::setApplicationName(QStringLiteral("stream-preflight"));
    QApplication::setApplicationDisplayName(QStringLiteral("Stream Preflight"));
    QApplication::setOrganizationName(QStringLiteral("stream-preflight"));
    QApplication::setDesktopFileName(QStringLiteral("stream-preflight"));
    QApplication::setWindowIcon(QIcon(QString::fromLatin1(kRes) + QStringLiteral("assets/icon/icon-256.png")));
    for (const char *f : {"assets/fonts/Inter-Regular.ttf", "assets/fonts/JetBrainsMono-Regular.ttf",
                          "assets/fonts/SpaceGrotesk-SemiBold.ttf"}) {
        QFontDatabase::addApplicationFont(QString::fromLatin1(kRes) + QString::fromLatin1(f));
    }
    // KDE's own look for buttons, boxes and menus when it's installed
    // (qqc2-desktop-style); a plain Qt look otherwise.
    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE")) {
        bool kde = false;
        for (const QString &p : QQmlApplicationEngine().importPathList()) {
            if (QDir(p + QStringLiteral("/org/kde/desktop")).exists()) {
                kde = true;
                break;
            }
        }
        QQuickStyle::setStyle(kde ? QStringLiteral("org.kde.desktop") : QStringLiteral("Fusion"));
    }
    QQmlApplicationEngine engine;
    // The checks count every QML warning: a binding to a missing field, a
    // wrong type, a component that doesn't load.
    int problems = 0;
    if (check) {
        QObject::connect(&engine, &QQmlApplicationEngine::warnings, [&problems](const QList<QQmlError> &list) {
            for (const QQmlError &e : list) {
                problems++;
                QTextStream(stderr) << "QML: " << e.toString() << "\n";
            }
        });
        engine.setInitialProperties({{QStringLiteral("checkMode"), true}});
    }
    engine.load(QUrl(QStringLiteral("qrc:/qt/qml/org/streampreflight/app/qml/Main.qml")));
    if (engine.rootObjects().isEmpty()) {
        return 1;
    }
    const int code = app.exec();
    if (check && problems > 0) {
        QTextStream(stderr) << problems << " QML problem(s)\n";
        return 2;
    }
    return code;
}
