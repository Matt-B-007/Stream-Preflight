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
#include <QScreen>
#include <QTextStream>
#include <QUrl>

// Rust (src/gui/mod.rs): the log, and what the window runs on.
extern "C" void preflight_window_message(int32_t level, const char *text, size_t len);
extern "C" void preflight_window_info(const char *text, size_t len);

static QtMessageHandler gPrevious = nullptr;

// Everything Qt and the pages complain about goes to Preflight's log too, so
// a bug report has it. It still prints as before.
static void toLog(QtMsgType type, const QMessageLogContext &where, const QString &text)
{
    int32_t level = 0;
    if (type == QtWarningMsg) {
        level = 1;
    } else if (type == QtCriticalMsg || type == QtFatalMsg) {
        level = 2;
    }
    const QByteArray line = (where.category && qstrcmp(where.category, "default") != 0
                                 ? QByteArray(where.category) + ": "
                                 : QByteArray())
        + text.toUtf8();
    preflight_window_message(level, line.constData(), static_cast<size_t>(line.size()));
    if (gPrevious) {
        gPrevious(type, where, text);
    }
}

static const char *const kRes = ":/qt/qml/org/streampreflight/app/";

int32_t preflight_run(bool check)
{
    gPrevious = qInstallMessageHandler(toLog);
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
    // The names Theme.qml asks for. A wrong one silently falls back to a
    // system font, so say so (the window check fails on it).
    int problems = 0;
    for (const char *family : {"Inter", "JetBrains Mono", "Space Grotesk Light"}) {
        if (!QFontDatabase::families().contains(QString::fromLatin1(family))) {
            qWarning("Bundled font missing: %s", family);
            problems++;
        }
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
    QString info = QStringLiteral("Qt %1 · %2 · style %3 · text %4 pt")
                       .arg(QString::fromLatin1(qVersion()), QGuiApplication::platformName(), QQuickStyle::name())
                       .arg(QGuiApplication::font().pointSizeF());
    for (const QScreen *s : QGuiApplication::screens()) {
        info += QStringLiteral("\nScreen %1x%2 · scale %3 · %4 Hz")
                    .arg(s->size().width())
                    .arg(s->size().height())
                    .arg(s->devicePixelRatio())
                    .arg(qRound(s->refreshRate()));
    }
    const QByteArray bytes = info.toUtf8();
    preflight_window_info(bytes.constData(), static_cast<size_t>(bytes.size()));
    const int code = app.exec();
    if (check && problems > 0) {
        QTextStream(stderr) << problems << " QML problem(s)\n";
        return 2;
    }
    return code;
}
